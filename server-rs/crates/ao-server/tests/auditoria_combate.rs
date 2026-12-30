//! Auditoría 1 (docs-migracion/AUDITORIA-1.md): recorrido de lo que un jugador nota
//! primero —equipar, pelear contra un NPC, subir de nivel, morir y resucitar— sobre el
//! mundo real cargado desde `Servidor/`, con valores concretos del VB6.

use std::path::PathBuf;

use ao_data::consts::{class, obj_type as ot};
use ao_data::maps::WorldPos;
use ao_game::inv::Obj;
use ao_game::tcp::{I_CABEZA_MUERTO, I_CUERPO_MUERTO, NINGUN_ARMA};
use ao_game::world::World;
use ao_server::config::Config;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Servidor")
}

fn mundo() -> World {
    use std::sync::atomic::{AtomicU32, Ordering};
    static N: AtomicU32 = AtomicU32::new(0);
    let n = N.fetch_add(1, Ordering::SeqCst);
    let save = std::env::temp_dir().join(format!("coverao-auditoria-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&save);
    let toml = format!(
        "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n",
        data_dir(),
        save
    );
    let cfg = Config::from_toml(&toml).unwrap();
    ao_server::build_world(&cfg).unwrap()
}

/// Primer mapa inseguro con un tile libre.
fn lugar(w: &World) -> WorldPos {
    for m in 1..=w.num_maps() {
        if !w.map_info(m).unwrap().pk {
            continue;
        }
        for y in 30..70 {
            for x in 30..70 {
                if w.legal_pos(m, x, y, false, true).unwrap_or(false) {
                    return WorldPos { map: m, x, y };
                }
            }
        }
    }
    panic!("no hay mapa inseguro con lugar libre");
}

/// Guerrero humano nivel 1 con atributos 18, en el mapa con su char creado.
fn guerrero(w: &mut World) -> i16 {
    let p = lugar(w);
    let ui = 1i16;
    {
        let u = &mut w.users[ui as usize];
        u.flags.user_logged = true;
        u.name = "Auditor".into();
        u.pos = p;
        u.clase = class::GUERRERO as i32;
        u.raza = 1;
        u.genero = 1;
        u.flags.privilegios = 1;
        u.ch.body = 1;
        u.ch.head = 1;
        u.orig_char.head = 1;
        u.ch.weapon_anim = NINGUN_ARMA;
        u.stats.elv = 1;
        u.stats.elu = 300;
        u.stats.exp = 0.0;
        u.stats.max_hp = 20;
        u.stats.min_hp = 20;
        u.stats.max_sta = 40;
        u.stats.min_sta = 40;
        u.stats.min_agu = 100;
        u.stats.max_agu = 100;
        u.stats.min_ham = 100;
        u.stats.max_ham = 100;
        for a in u.stats.user_atributos.iter_mut() {
            *a = 18;
        }
        u.stats.user_atributos_backup = u.stats.user_atributos;
    }
    if w.last_user < ui {
        w.last_user = ui;
    }
    w.make_user_char(true, p.map, ui, p.map, p.x, p.y).unwrap();
    ui
}

#[test]
fn equipar_y_desequipar_arma() {
    // InvUsuario.bas EquiparInvItem (Case eOBJType.otWeapon) / Desequipar.
    let mut w = mundo();
    let ui = guerrero(&mut w);
    let n = w.data.objs.objs.len() as i16;
    let mut equipada = None;
    for oi in 1..=n {
        let Ok(o) = w.obj(oi) else { continue };
        if o.obj_type != ot::OT_WEAPON || o.min_elv != 0 || o.newbie != 0 || o.weapon_anim <= 0 {
            continue;
        }
        let anim = o.weapon_anim;
        let u = &mut w.users[ui as usize];
        u.invent.object[0].obj_index = 0;
        u.invent.object[0].amount = 0;
        u.invent.object[0].equipped = 0;
        u.invent.nro_items = 0;
        assert!(w.meter_item_en_inventario(
            ui,
            Obj {
                amount: 1,
                obj_index: oi
            }
        ));
        w.equipar_inv_item(ui, 1);
        if w.users[ui as usize].invent.weapon_eqp_obj_index == oi {
            equipada = Some((oi, anim));
            break;
        }
    }
    let (oi, anim) = equipada.expect("ningún arma equipable en Obj.dat");
    let u = &w.users[ui as usize];
    assert_eq!(u.invent.weapon_eqp_slot, 1);
    assert_eq!(u.invent.object[0].equipped, 1);
    assert_eq!(u.ch.weapon_anim, anim);
    assert_eq!(u.invent.object[0].obj_index, oi);

    // Usarla de nuevo la desequipa (If .Equipped Then Desequipar: Exit Sub).
    w.equipar_inv_item(ui, 1);
    let u = &w.users[ui as usize];
    assert_eq!(u.invent.weapon_eqp_obj_index, 0);
    assert_eq!(u.invent.weapon_eqp_slot, 0);
    assert_eq!(u.invent.object[0].equipped, 0);
    assert_eq!(u.ch.weapon_anim, NINGUN_ARMA);
}

#[test]
fn matar_npc_da_experiencia_y_sube_dos_niveles() {
    // SistemaCombate.bas CalcularDarExp: ExpaDar = CLng(ElDaño * (GiveEXP / MaxHP)) topeado
    // por ExpCount. Con MaxHP 10 y GiveEXP/ExpCount 1000 se reparten exactamente 1000.
    // Modulo_UsUaRiOs.bas CheckUserLevel: ELU 300 → nivel 2 (exp 700, ELU = CLng(300*1.4) = 420)
    // → nivel 3 (exp 280, ELU = CLng(420*1.4) = 588).
    let mut w = mundo();
    let ui = guerrero(&mut w);
    let pos = w.users[ui as usize].pos;
    let ni = w.spawn_npc(80, pos, false, false).unwrap();
    assert!(ni > 0);
    {
        let n = &mut w.npcs[ni as usize];
        n.stats.max_hp = 10;
        n.stats.min_hp = 10;
        n.stats.def = 0;
        n.give_exp = 1000;
        n.flags.exp_count = 1000;
        n.give_gld = 0;
        n.maestro_user = 0;
    }
    let max_hp_antes = w.users[ui as usize].stats.max_hp;
    let mut golpes = 0;
    while w.npcs[ni as usize].flags.npc_active && w.npcs[ni as usize].numero == 80 && golpes < 500 {
        // Si el NPC respawneó en el mismo índice, ya no tiene MaxHP 10.
        if w.npcs[ni as usize].stats.max_hp != 10 {
            break;
        }
        w.user_dano_npc(ui, ni).unwrap();
        golpes += 1;
    }
    assert!(golpes < 500, "el NPC no murió");
    let u = &w.users[ui as usize];
    assert_eq!(u.stats.npcs_muertos, 1);
    assert_eq!(u.stats.elv, 3);
    assert_eq!(u.stats.elu, 588);
    assert_eq!(u.stats.exp, 280.0);
    assert!(
        u.stats.max_hp > max_hp_antes,
        "no subió la vida al pasar de nivel"
    );
    assert_eq!(u.flags.target_npc, 0);

    // Modulo_UsUaRiOs.bas:589 — LogDesarrollo(.name & " paso a nivel " & ELV & " gano HP: " ...)
    // en logs\desarrollo<Mes><Año>.log (D-029).
    let logs = w.paths.save("logs");
    let mut texto = String::new();
    for e in std::fs::read_dir(&logs)
        .expect("sin carpeta logs")
        .flatten()
    {
        let n = e.file_name().to_string_lossy().to_string();
        if n.starts_with("desarrollo") {
            texto.push_str(&String::from_utf8_lossy(&std::fs::read(e.path()).unwrap()));
        }
    }
    assert!(
        texto.contains("Auditor paso a nivel 2 gano HP: "),
        "log: {texto}"
    );
    assert!(
        texto.contains("Auditor paso a nivel 3 gano HP: "),
        "log: {texto}"
    );
}

#[test]
fn morir_y_resucitar() {
    // Modulo_UsUaRiOs.bas UserDie: MinHP = 0, Muerto = 1, cuerpo/cabeza de fantasma.
    // RevivirUsuario + DoResucitar (5000 ms) + DarVida: MinHP = Constitución (topeado por MaxHP).
    let mut w = mundo();
    let ui = guerrero(&mut w);
    w.users[ui as usize].stats.min_hp = 1;
    w.user_die(ui);
    {
        let u = &w.users[ui as usize];
        assert_eq!(u.flags.muerto, 1);
        assert_eq!(u.stats.min_hp, 0);
        assert_eq!(u.stats.min_sta, 0);
        assert_eq!(u.ch.body, I_CUERPO_MUERTO);
        assert_eq!(u.ch.head, I_CABEZA_MUERTO);
        assert!(u.flags.seguro_resu);
    }

    w.revivir_usuario(ui);
    assert!(w.users[ui as usize].flags.resucitando);
    // Antes de los 5 s no pasa nada.
    w.do_resucitar(ui).unwrap();
    assert_eq!(w.users[ui as usize].flags.muerto, 1);
    let t = w.tactual();
    w.users[ui as usize].counters.intervalo_revive = t - 5000;
    w.do_resucitar(ui).unwrap();
    let u = &w.users[ui as usize];
    assert_eq!(u.flags.muerto, 0);
    assert!(!u.flags.resucitando);
    assert_eq!(u.stats.min_hp, 18); // Constitución 18 < MaxHP 20
    assert_eq!(u.ch.head, 1);
}

#[test]
fn npc_mata_al_usuario() {
    // SistemaCombate.bas NpcDaño: con MinHP <= 0 llama a UserDie.
    let mut w = mundo();
    let ui = guerrero(&mut w);
    let pos = w.users[ui as usize].pos;
    let ni = w.spawn_npc(80, pos, false, false).unwrap();
    {
        let n = &mut w.npcs[ni as usize];
        n.stats.min_hit = 50;
        n.stats.max_hit = 50;
    }
    w.npc_dano(ni, ui).unwrap();
    let u = &w.users[ui as usize];
    assert_eq!(u.flags.muerto, 1);
    assert_eq!(u.stats.min_hp, 0);
    assert_eq!(u.ch.body, I_CUERPO_MUERTO);
}

#[test]
fn contar_muerte_desborda_como_integer() {
    // Modulo_UsUaRiOs.bas:1297 — `.Faccion.ArmadaMatados = .Faccion.ArmadaMatados + 1` con
    // ArmadaMatados As Integer (Declares.bas:1149) y sin On Error: en 32767 da error 6.
    let mut w = mundo();
    let atacante = guerrero(&mut w);
    let muerto = 2i16;
    {
        let p = w.users[atacante as usize].pos;
        let u = &mut w.users[muerto as usize];
        u.flags.user_logged = true;
        u.name = "Armada".into();
        u.pos = WorldPos {
            map: p.map,
            x: p.x + 1,
            y: p.y,
        };
        u.stats.elv = 40; // no newbie
        u.faccion.armada_real = 1;
    }
    w.last_user = w.last_user.max(muerto);
    w.users[atacante as usize].faccion.armada_matados = 32766;
    w.contar_muerte(muerto, atacante).unwrap();
    assert_eq!(w.users[atacante as usize].faccion.armada_matados, 32767);
    assert!(w.contar_muerte(muerto, atacante).is_err());
    assert_eq!(w.users[atacante as usize].faccion.armada_matados, 32767);
}

/// D-067: mago con Constitución 6 (mínimo de la creación: cada atributo arranca en 6).
/// VB6: Promedio = ModVida(Mago)=7 - (21-6)*0.5 = -0.5 → aumentos +1, 0, -1, -2
/// (Modulo_UsUaRiOs.bas:412-430): la vida máxima baja al subir de nivel.
fn mago_con_baja(w: &mut World) -> i16 {
    let ui = guerrero(w);
    let u = &mut w.users[ui as usize];
    u.clase = class::MAGO as i32;
    u.stats.user_atributos[4] = 6; // Constitución
    u.stats.user_atributos_backup = u.stats.user_atributos;
    ui
}

#[test]
fn mago_con_constitucion_baja_no_pierde_vida_al_subir() {
    let mut w = mundo();
    assert_eq!(
        w.opts.vida_minima_por_nivel, 1,
        "server.toml por defecto activa D-067"
    );
    let ui = mago_con_baja(&mut w);
    for _ in 0..30 {
        let antes = w.users[ui as usize].stats.max_hp;
        let elu = w.users[ui as usize].stats.elu;
        w.users[ui as usize].stats.exp = elu as f64;
        w.check_user_level(ui);
        let u = &w.users[ui as usize];
        assert!(
            u.stats.max_hp > antes,
            "nivel {}: {} -> {}",
            u.stats.elv,
            antes,
            u.stats.max_hp
        );
        assert_eq!(u.stats.min_hp, u.stats.max_hp);
    }
}

#[test]
fn mago_con_constitucion_baja_fiel_al_vb6_pierde_vida() {
    let mut w = mundo();
    w.opts.vida_minima_por_nivel = 0;
    w.opts.constitucion_minima_vida = 0;
    let ui = mago_con_baja(&mut w);
    let inicio = w.users[ui as usize].stats.max_hp;
    for _ in 0..40 {
        let elu = w.users[ui as usize].stats.elu;
        w.users[ui as usize].stats.exp = elu as f64;
        w.check_user_level(ui);
    }
    // Promedio -0.5 por nivel: tras 40 niveles la vida máxima quedó por debajo de la inicial.
    assert!(w.users[ui as usize].stats.max_hp < inicio);
}

#[test]
fn reparar_vida_maxima_negativa_al_entrar() {
    let mut w = mundo();
    let ui = mago_con_baja(&mut w);
    {
        let u = &mut w.users[ui as usize];
        u.stats.elv = 30;
        u.stats.max_hp = -1;
        u.stats.min_hp = -1;
    }
    w.reparar_vida_maxima(ui);
    let u = &w.users[ui as usize];
    assert_eq!(u.stats.max_hp, 15 + 29);
    assert_eq!(u.stats.min_hp, 15 + 29);
    // Muerto: la vida actual queda en 0 hasta que lo resuciten.
    let u = &mut w.users[ui as usize];
    u.flags.muerto = 1;
    u.stats.max_hp = 3;
    u.stats.min_hp = 0;
    w.reparar_vida_maxima(ui);
    assert_eq!(w.users[ui as usize].stats.max_hp, 44);
    assert_eq!(w.users[ui as usize].stats.min_hp, 0);
}

/// D-078: el clic sobre la cabeza del sacerdote (baldosa de arriba) resucita, otro clic no
/// reinicia la espera de 5 s y revive con la vida llena. Fiel al VB6 (opción apagada): sólo la
/// baldosa exacta y `MinHP = Constitución` (Acciones.bas:102-117, Modulo_UsUaRiOs.bas:86-104).
#[test]
fn resucitar_con_el_sacerdote() {
    let mut w = mundo();
    assert!(w.opts.corregir_resucitar);
    let ni = (1..=w.last_npc)
        .find(|&i| {
            let n = &w.npcs[i as usize];
            n.npc_type == ao_data::consts::npc_type::REVIVIDOR as i32
                && n.pos.map > 0
                && w.legal_pos(n.pos.map, n.pos.x + 2, n.pos.y, false, true).unwrap_or(false)
        })
        .expect("un sacerdote con lugar libre al lado");
    let np = w.npcs[ni as usize].pos;
    let ui = guerrero(&mut w);
    w.warp_user_char(ui, np.map, np.x + 2, np.y, false).unwrap();
    w.user_die(ui);
    assert_eq!(w.users[ui as usize].flags.muerto, 1);

    // Clic en la cabeza (una baldosa arriba del NPC).
    w.accion(ui, np.map, np.x, np.y - 1).unwrap();
    assert_eq!(w.users[ui as usize].flags.target_npc, ni);
    assert!(w.users[ui as usize].flags.resucitando);
    let t0 = w.users[ui as usize].counters.intervalo_revive;
    let t = w.tactual();
    w.users[ui as usize].counters.intervalo_revive = t - 4000;
    // Otro clic: la espera sigue corriendo.
    w.accion(ui, np.map, np.x, np.y).unwrap();
    assert_eq!(w.users[ui as usize].counters.intervalo_revive, t - 4000);
    assert_ne!(t0, 0);
    w.users[ui as usize].counters.intervalo_revive = t - 5000;
    w.do_resucitar(ui).unwrap();
    let u = &w.users[ui as usize];
    assert_eq!(u.flags.muerto, 0);
    assert_eq!(u.stats.min_hp, u.stats.max_hp);

    // Fiel al VB6: la cabeza no cuenta.
    w.opts.corregir_resucitar = false;
    w.user_die(ui);
    w.accion(ui, np.map, np.x, np.y - 1).unwrap();
    assert!(!w.users[ui as usize].flags.resucitando);
}

/// D-648: el que se va mientras lo resucita un sacerdote no le deja la resurrección al siguiente en su lugar.
#[test]
fn la_resurreccion_no_la_hereda_otro() {
    let mut w = mundo();
    let ui = guerrero(&mut w);
    w.users[ui as usize].flags.resucitando = true;
    w.users[ui as usize].flags.resucitar_completo = true;
    w.reset_user_slot(ui);
    let f = &w.users[ui as usize].flags;
    assert!(!f.resucitando && !f.resucitar_completo);
    // Ni sigue de una muerte a la otra.
    let ui = guerrero(&mut w);
    w.users[ui as usize].flags.resucitando = true;
    w.users[ui as usize].flags.resucitar_completo = true;
    let t = w.tactual();
    w.users[ui as usize].counters.intervalo_revive = t - 6000;
    w.user_die(ui);
    w.do_resucitar(ui).unwrap();
    assert_eq!(w.users[ui as usize].flags.muerto, 1);
}

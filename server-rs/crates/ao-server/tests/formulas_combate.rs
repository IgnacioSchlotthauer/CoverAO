//! Paso 1.2 del plan de combate (docs-migracion/PLAN-COMBATE.md): cada fórmula de pelea contra
//! el VB6 (`Servidor/Codigo/*.bas`, `archivo:línea`), con valores concretos calculados siguiendo
//! el código original al pie de la letra.
//!
//! Mundo real (`Servidor/` sin `datos-editados/`) con las opciones del VB6 (`GameOptions::default`)
//! salvo donde el test dice otra cosa. Los objetos, NPCs y hechizos de prueba se arman a mano con
//! golpes fijos (`MinHIT = MaxHIT`) para que el número esperado no dependa del azar; donde el VB6
//! tira dados (`RandomNumber`), el test elige la semilla del `Rnd` (LCG de VB6) para forzar la
//! tirada que quiere y así fija la probabilidad exacta (acierta con la tirada `P`, falla con `P+1`).

use std::path::PathBuf;

use ao_data::consts::{class, obj_type as ot, player_type, skill};
use ao_data::maps::WorldPos;
use ao_data::objs::ObjData;
use ao_data::spells::Hechizo;
use ao_game::world::{GameOptions, World};
use ao_server::config::Config;
use vb6compat::num::{cint, clng};
use vb6compat::rnd::VbRng;

// ------------------------------------------------------------------ armado

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Servidor")
}

fn mundo() -> World {
    use std::sync::atomic::{AtomicU32, Ordering};
    static N: AtomicU32 = AtomicU32::new(0);
    let n = N.fetch_add(1, Ordering::SeqCst);
    let save = std::env::temp_dir().join(format!("coverao-formulas-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&save);
    let toml = format!(
        "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n",
        data_dir(),
        save
    );
    let cfg = Config::from_toml(&toml).unwrap();
    let mut w = ao_server::build_world(&cfg).unwrap();
    // Reglas del VB6: ninguna opción `[compat]` que cambie fórmulas.
    w.opts = GameOptions {
        limite_conexiones_ip: false,
        ..GameOptions::default()
    };
    w.ticks = Box::new(|| 10_000_000);
    w
}

/// Dos baldosas libres contiguas (x, x+1) en un mapa inseguro, sin trigger.
fn lugar(w: &World) -> (WorldPos, WorldPos) {
    for m in 1..=w.num_maps() {
        if !w.map_info(m).unwrap().pk {
            continue;
        }
        for y in 30..70 {
            for x in 30..70 {
                let ok = |x: i16| {
                    w.legal_pos(m, x, y, false, true).unwrap_or(false)
                        && w.tile(m, x, y).unwrap().trigger == 0
                };
                if ok(x) && ok(x + 1) {
                    return (WorldPos { map: m, x, y }, WorldPos { map: m, x: x + 1, y });
                }
            }
        }
    }
    panic!("no hay mapa inseguro con lugar libre");
}

/// Personaje logueado en la conexión `conn` (slot que da `accept`), nivel 1, atributos 18,
/// todas las skills en 50 (por encima del tope de nivel 1, así `SubirSkill` no tira dados:
/// Modulo_UsUaRiOs.bas:1053, :1062), sin hambre ni sed.
fn pj(w: &mut World, conn: i32, clase: u8, p: WorldPos) -> i16 {
    assert!(w.accept(conn, &format!("10.9.0.{conn}")));
    let ui = w.sock_slots[&conn];
    {
        let u = &mut w.users[ui as usize];
        u.flags.user_logged = true;
        u.name = format!("Formula{conn}");
        u.pos = p;
        u.clase = clase as i32;
        u.raza = 1;
        u.genero = 1;
        u.flags.privilegios = player_type::USER;
        u.flags.modo_combate = true;
        u.flags.seguro = false;
        u.ch.body = 1;
        u.ch.head = 1;
        u.orig_char.head = 1;
        u.stats.elv = 1;
        u.stats.elu = 2_000_000_000;
        u.stats.exp = 0.0;
        u.stats.max_hp = 500;
        u.stats.min_hp = 500;
        u.stats.max_sta = 100;
        u.stats.min_sta = 100;
        u.stats.max_man = 500;
        u.stats.min_man = 500;
        u.stats.min_agu = 100;
        u.stats.max_agu = 100;
        u.stats.min_ham = 100;
        u.stats.max_ham = 100;
        u.stats.min_hit = 1;
        u.stats.max_hit = 1;
        u.stats.user_atributos = [18; 5];
        u.stats.user_atributos_backup = u.stats.user_atributos;
        u.stats.user_skills = [50; 27];
    }
    if w.last_user < ui {
        w.last_user = ui;
    }
    w.make_user_char(true, p.map, ui, p.map, p.x, p.y).unwrap();
    ui
}

/// Objeto nuevo al final de `obj.dat`.
fn objeto(w: &mut World, tipo: i32, f: impl FnOnce(&mut ObjData)) -> i16 {
    let mut o = ObjData {
        name: "Prueba".into(),
        obj_type: tipo,
        ..Default::default()
    };
    f(&mut o);
    w.data.objs.objs.push(o);
    w.data.objs.objs.len() as i16
}

/// Hechizo nuevo al final de `Hechizos.dat`, puesto en el slot 1 de `ui` y seleccionado.
fn hechizo(w: &mut World, ui: i16, f: impl FnOnce(&mut Hechizo)) -> i16 {
    let mut h = Hechizo {
        nombre: "Prueba".into(),
        ..Default::default()
    };
    f(&mut h);
    w.data.spells.spells.push(h);
    let i = w.data.spells.spells.len() as i16;
    let u = &mut w.users[ui as usize];
    u.stats.user_hechizos[0] = i;
    u.flags.hechizo = 1;
    i
}

/// NPC hostil con vida de sobra, sin defensa ni experiencia (se ajusta en cada test).
fn criatura(w: &mut World, p: WorldPos) -> i16 {
    let ni = w.spawn_npc(80, p, false, false).unwrap();
    assert!(ni > 0);
    let n = &mut w.npcs[ni as usize];
    n.attackable = 1;
    n.hostile = 1;
    n.npc_type = 0;
    n.maestro_user = 0;
    n.stats.max_hp = 10_000;
    n.stats.min_hp = 10_000;
    n.stats.def = 0;
    n.stats.def_m = 0;
    n.give_exp = 0;
    n.flags.exp_count = 0;
    n.poder_ataque = 0;
    n.poder_evasion = 0;
    n.can_attack = 1;
    ni
}

/// Semilla de `Rnd` con la que el primer `RandomNumber(lo, hi)` da `v` (después de `antes`
/// tiradas `RandomNumber(1, 1)` que el código consume primero).
fn semilla(antes: usize, lo: i32, hi: i32, v: i32) -> VbRng {
    for s in 0..0x100_0000u32 {
        let mut r = VbRng::with_seed(s);
        for _ in 0..antes {
            r.random_number(1, 1);
        }
        if r.random_number(lo, hi) == v {
            return VbRng::with_seed(s);
        }
    }
    panic!("sin semilla para {v}");
}

fn equipar_arma(w: &mut World, ui: i16, oi: i16) {
    w.users[ui as usize].invent.weapon_eqp_obj_index = oi;
}

fn hp(w: &World, ui: i16) -> i16 {
    w.users[ui as usize].stats.min_hp
}

// ------------------------------------------------------------------ poder de ataque y evasión

/// SistemaCombate.bas:58-130 con los modificadores reales de `Dat/Balance.dat` (`LoadBalance`,
/// FileIO.bas:605-617).
#[test]
fn poder_de_ataque_y_evasion_con_balance_dat() {
    let mut w = mundo();
    let (p, _) = lugar(&w);
    let g = pj(&mut w, 1, class::GUERRERO, p);
    {
        let u = &mut w.users[g as usize];
        u.stats.elv = 20;
        u.stats.user_skills[(skill::TACTICAS - 1) as usize] = 50;
        u.stats.user_skills[(skill::DEFENSA_ESCUDOS - 1) as usize] = 40;
    }
    // PoderEvasion (:62-68): lTemp = CLng((50 + 50/33*18) * 0.6) = CLng(46.36) = 46;
    // + 2.5 * MaximoInt(20-12, 0) = 20 → 66.
    assert_eq!(w.user_poder_evasion(g).unwrap(), 66);
    // PoderEvasionEscudo (:58-59): CLng(40 * 0.6 / 2) = 12 (usa ModClase.Evasion, no .Escudo).
    assert_eq!(w.user_poder_evasion_escudo(g).unwrap(), 12);

    // Mago: Evasion 0.2 → CLng(77.27 * 0.2) = CLng(15.45) = 15; + 20 = 35.
    w.users[g as usize].clase = class::MAGO as i32;
    assert_eq!(w.user_poder_evasion(g).unwrap(), 35);
    // Mago con escudo: CLng(40 * 0.2 / 2) = 4.
    assert_eq!(w.user_poder_evasion_escudo(g).unwrap(), 4);

    // PoderAtaqueArma/Proyectil/Wrestling (:72-122) con los mods de Balance.dat.
    let b = w.data.balance.clone();
    use ao_game::combate::poder_ataque;
    // Guerrero, Armas 70, Agi 18, ELV 20: CLng((70 + 2*18) * 1) = 106; + 20 = 126.
    let m = b.mod_clase(class::GUERRERO);
    assert_eq!(poder_ataque(70, 18, 20, m.ataque_armas).unwrap(), 126);
    // Paladín, Armas 95: CLng((95 + 3*18) * 0.95) = CLng(141.55) = 142; + 20 = 162.
    let m = b.mod_clase(class::PALADIN);
    assert_eq!(poder_ataque(95, 18, 20, m.ataque_armas).unwrap(), 162);
    // Cazador, Proyectiles 100, Agi 20, ELV 13: (100 + 60) * 1 = 160; + 2.5 = 162.5 → 162
    // (CLng bancario).
    let m = b.mod_clase(class::CAZADOR);
    assert_eq!(poder_ataque(100, 20, 13, m.ataque_proyectiles).unwrap(), 162);
    // Bardo sin arma: Artes 40 con AtaqueArmas 0.7 (no hay mod de wrestling, :112-122):
    // CLng((40 + 18) * 0.7) = CLng(40.6) = 41.
    let m = b.mod_clase(class::BARDO);
    assert_eq!(poder_ataque(40, 18, 1, m.ataque_armas).unwrap(), 41);
    // Mercenario y Sastre no figuran en Balance.dat ⇒ todos sus mods valen 0 (val("") = 0).
    assert_eq!(b.mod_clase(class::MERCENARIO).ataque_armas, 0.0);
    assert_eq!(b.mod_clase(class::MERCENARIO).dano_armas, 0.0);
}

/// `UserImpactoNpc` (SistemaCombate.bas:126-157): la chance es
/// `MaximoInt(10, MinimoInt(90, 50 + (PoderAtaque - Npc.PoderEvasion) * 0.4))` y acierta si
/// `RandomNumber(1, 100) <= ProbExito`. Se fija la tirada para comprobar el número exacto.
#[test]
fn chance_de_golpe_usuario_contra_npc() {
    let mut w = mundo();
    let (p, q) = lugar(&w);
    let ui = pj(&mut w, 1, class::GUERRERO, p);
    let ni = criatura(&mut w, q);
    {
        let u = &mut w.users[ui as usize];
        u.stats.elv = 20;
        u.stats.user_skills[(skill::ARMAS - 1) as usize] = 70;
    }
    let espada = objeto(&mut w, ot::OT_WEAPON, |o| {
        o.min_hit = 1;
        o.max_hit = 1;
    });
    equipar_arma(&mut w, ui, espada);
    // PoderAtaqueArma = 126 (ver arriba); NPC PoderEvasion 101:
    // 50 + 25 * 0.4 = 60 → ProbExito 60.
    w.npcs[ni as usize].poder_evasion = 101;
    w.rng = semilla(0, 1, 100, 60);
    assert!(w.user_impacto_npc(ui, ni).unwrap());
    w.rng = semilla(0, 1, 100, 61);
    assert!(!w.user_impacto_npc(ui, ni).unwrap());

    // Arco (proyectil = 1): usa Proyectiles y AtaqueProyectiles 0.8 del Guerrero.
    // Proyectiles 50: CLng((50 + 18) * 0.8) = CLng(54.4) = 54; + 20 = 74.
    // 50 + (74 - 101) * 0.4 = 39.2 → 39.
    let arco = objeto(&mut w, ot::OT_WEAPON, |o| o.proyectil = 1);
    equipar_arma(&mut w, ui, arco);
    w.rng = semilla(0, 1, 100, 39);
    assert!(w.user_impacto_npc(ui, ni).unwrap());
    w.rng = semilla(0, 1, 100, 40);
    assert!(!w.user_impacto_npc(ui, ni).unwrap());

    // Sin arma: Artes 50 con AtaqueArmas 1 → (50 + 18) + 20 = 88; 50 + (-13) * 0.4 = 44.8 → 45.
    equipar_arma(&mut w, ui, 0);
    w.rng = semilla(0, 1, 100, 45);
    assert!(w.user_impacto_npc(ui, ni).unwrap());
    w.rng = semilla(0, 1, 100, 46);
    assert!(!w.user_impacto_npc(ui, ni).unwrap());

    // Topes: evasión enorme ⇒ 10 %; un GM siempre 95 % (:150-152).
    w.npcs[ni as usize].poder_evasion = 5000;
    w.rng = semilla(0, 1, 100, 10);
    assert!(w.user_impacto_npc(ui, ni).unwrap());
    w.rng = semilla(0, 1, 100, 11);
    assert!(!w.user_impacto_npc(ui, ni).unwrap());
    w.users[ui as usize].flags.privilegios = player_type::CONSEJERO;
    w.rng = semilla(0, 1, 100, 95);
    assert!(w.user_impacto_npc(ui, ni).unwrap());
    w.rng = semilla(0, 1, 100, 96);
    assert!(!w.user_impacto_npc(ui, ni).unwrap());
}

/// `NpcImpacto` (SistemaCombate.bas:159-206): evasión del usuario + escudo; si falla y tiene
/// escudo, segunda tirada de rechazo `MaximoInt(10, MinimoInt(90, 100*Def/(Def+Tac)))` que sólo
/// suena y sube la skill (el golpe ya había fallado).
#[test]
fn chance_de_golpe_npc_contra_usuario_y_escudo() {
    let mut w = mundo();
    let (p, q) = lugar(&w);
    let ui = pj(&mut w, 1, class::GUERRERO, p);
    let ni = criatura(&mut w, q);
    {
        let u = &mut w.users[ui as usize];
        u.stats.elv = 20;
        u.stats.user_skills[(skill::TACTICAS - 1) as usize] = 50;
        u.stats.user_skills[(skill::DEFENSA_ESCUDOS - 1) as usize] = 40;
    }
    // Evasión 66 (sin escudo). NPC PoderAtaque 100: 50 + 34 * 0.4 = 63.6 → 64.
    w.npcs[ni as usize].poder_ataque = 100;
    w.rng = semilla(0, 1, 100, 64);
    assert!(w.npc_impacto(ni, ui).unwrap());
    w.rng = semilla(0, 1, 100, 65);
    assert!(!w.npc_impacto(ni, ui).unwrap());
    // Con escudo: 66 + 12 = 78; 50 + 22 * 0.4 = 58.8 → 59.
    let escudo = objeto(&mut w, ot::OT_ESCUDO, |_| {});
    w.users[ui as usize].invent.escudo_eqp_obj_index = escudo;
    w.rng = semilla(0, 1, 100, 59);
    assert!(w.npc_impacto(ni, ui).unwrap());
    // Falla con 60 y tira el rechazo: 100*40/90 = 44.4 → 44. La segunda tirada se consume
    // (con hambre, `SubirSkill` no tira dados: Modulo_UsUaRiOs.bas:1053).
    w.users[ui as usize].flags.hambre = 1;
    let mut r = semilla(0, 1, 100, 60);
    w.rng = r.clone();
    assert!(!w.npc_impacto(ni, ui).unwrap());
    r.random_number(1, 100);
    r.random_number(1, 100);
    assert_eq!(w.rng.seed(), r.seed(), "falta la tirada de rechazo");
}

/// `UsuarioImpacto` (SistemaCombate.bas:814-876): como `NpcImpacto` con el poder de ataque del
/// atacante; sin bonificación de GM y sin guarda de división por cero.
#[test]
fn chance_de_golpe_entre_usuarios() {
    let mut w = mundo();
    let (p, q) = lugar(&w);
    let a = pj(&mut w, 1, class::GUERRERO, p);
    let v = pj(&mut w, 2, class::MAGO, q);
    {
        let u = &mut w.users[a as usize];
        u.stats.elv = 20;
        u.stats.user_skills[(skill::ARMAS - 1) as usize] = 70;
    }
    let espada = objeto(&mut w, ot::OT_WEAPON, |o| {
        o.min_hit = 1;
        o.max_hit = 1;
    });
    equipar_arma(&mut w, a, espada);
    // Víctima maga nivel 1, Tácticas 50, Agi 18: CLng(77.27 * 0.2) = 15, + 0 = 15.
    // Atacante 126: 50 + 111 * 0.4 = 94.4 → 90 (tope).
    w.rng = semilla(0, 1, 100, 90);
    assert!(w.usuario_impacto(a, v).unwrap());
    w.rng = semilla(0, 1, 100, 91);
    assert!(!w.usuario_impacto(a, v).unwrap());
    // Víctima con Tácticas 100 y Agi 35, nivel 40: CLng((100 + 100/33*35) * 0.2) =
    // CLng(41.21) = 41; + 2.5 * 28 = 70 → 111. 50 + 15 * 0.4 = 56.
    {
        let u = &mut w.users[v as usize];
        u.stats.elv = 40;
        u.stats.user_skills[(skill::TACTICAS - 1) as usize] = 100;
        u.stats.user_atributos[1] = 35;
    }
    w.rng = semilla(0, 1, 100, 56);
    assert!(w.usuario_impacto(a, v).unwrap());
    w.rng = semilla(0, 1, 100, 57);
    assert!(!w.usuario_impacto(a, v).unwrap());
    // ⚠ VB6 :861: con escudo y Defensa = Tácticas = 0, un golpe fallado divide 0/0 (error 6).
    {
        let u = &mut w.users[v as usize];
        u.stats.user_skills[(skill::TACTICAS - 1) as usize] = 0;
        u.stats.user_skills[(skill::DEFENSA_ESCUDOS - 1) as usize] = 0;
    }
    let escudo = objeto(&mut w, ot::OT_ESCUDO, |_| {});
    w.users[v as usize].invent.escudo_eqp_obj_index = escudo;
    w.rng = semilla(0, 1, 100, 100);
    assert!(w.usuario_impacto(a, v).is_err());
}

// ------------------------------------------------------------------ daño físico

/// `CalcularDaño` (SistemaCombate.bas:209-299):
/// `(3*DañoArma + (DañoMaxArma/5) * MaximoInt(0, Fue-15) + DañoUsuario) * ModifClase`, con
/// `ModifClase As Single` (:213): el Double de Balance.dat se trunca a Single.
#[test]
fn dano_cuerpo_a_cuerpo_y_a_distancia() {
    let mut w = mundo();
    let (p, q) = lugar(&w);
    let ui = pj(&mut w, 1, class::PALADIN, p);
    let ni = criatura(&mut w, q);
    let fijo = |w: &mut World, ui: i16, fue: u8, min_hit: i16| {
        let u = &mut w.users[ui as usize];
        u.stats.user_atributos[0] = fue;
        u.stats.min_hit = min_hit;
        u.stats.max_hit = min_hit;
    };
    let arma5 = objeto(&mut w, ot::OT_WEAPON, |o| {
        o.min_hit = 5;
        o.max_hit = 5;
    });
    equipar_arma(&mut w, ui, arma5);
    // Paladín (DañoArmas 0.925): (15 + 0 + 5) * 0.925 = 18.5. En Double daría CLng(18.5) = 18;
    // con Single 0.92500001… da 18.5000002 → 19.
    fijo(&mut w, ui, 15, 5);
    assert_eq!(w.calcular_dano(ui, ni).unwrap(), 19);
    // Guerrero (1.1): arma 4 → (12 + 0 + 3) * 1.1f32 = 16.5000004 → 17 (en Double, 16).
    let arma4 = objeto(&mut w, ot::OT_WEAPON, |o| {
        o.min_hit = 4;
        o.max_hit = 4;
    });
    w.users[ui as usize].clase = class::GUERRERO as i32;
    equipar_arma(&mut w, ui, arma4);
    fijo(&mut w, ui, 15, 3);
    assert_eq!(w.calcular_dano(ui, ni).unwrap(), 17);
    // Fuerza: arma 10 (máx 12), Fue 20: (30 + 12/5 * 5 + 5) * 1.1 = 47 * 1.1 = 51.7 → 52.
    let arma10 = objeto(&mut w, ot::OT_WEAPON, |o| {
        o.min_hit = 10;
        o.max_hit = 10;
    });
    let a12 = &mut w.data.objs.objs[arma10 as usize - 1];
    a12.max_hit = 12;
    // MinHIT 10 / MaxHIT 12: el dado sale de 10..12; se fija con la semilla.
    equipar_arma(&mut w, ui, arma10);
    fijo(&mut w, ui, 20, 5);
    w.rng = semilla(0, 10, 12, 10);
    assert_eq!(w.calcular_dano(ui, ni).unwrap(), 52);
    w.rng = semilla(0, 10, 12, 12);
    // (36 + 12 + 5) * 1.1 = 58.3 → 58.
    assert_eq!(w.calcular_dano(ui, ni).unwrap(), 58);

    // Arco con flechas (:227-237): DañoArma = arco + flecha, DañoMaxArma = sólo el arco
    // ("For some reason this isn't done"). Cazador (DañoProyectiles 1.1), arco 2, flecha 3,
    // Fue 20, golpe 4: (3*5 + 2/5*5 + 4) * 1.1 = 21 * 1.1 = 23.1 → 23.
    w.users[ui as usize].clase = class::CAZADOR as i32;
    let arco = objeto(&mut w, ot::OT_WEAPON, |o| {
        o.proyectil = 1;
        o.municion = 1;
        o.min_hit = 2;
        o.max_hit = 2;
    });
    let flecha = objeto(&mut w, ot::OT_FLECHAS, |o| {
        o.min_hit = 3;
        o.max_hit = 3;
    });
    equipar_arma(&mut w, ui, arco);
    w.users[ui as usize].invent.municion_eqp_obj_index = flecha;
    fijo(&mut w, ui, 20, 4);
    assert_eq!(w.calcular_dano(ui, ni).unwrap(), 23);
    // Contra un usuario (NpcIndex = 0, :256-266) es igual.
    assert_eq!(w.calcular_dano(ui, 0).unwrap(), 23);

    // Sin arma (:280-289): DañoWrestling; nudillos + RandomNumber(1, 3) y DañoMaxArma + 3.
    // Bardo (1.7), nudillos 4, Fue 18, golpe 2, dado de wrestling 2:
    // (3*(4+2) + (4+3)/5 * 3 + 2) * 1.7f32 = 24.2 * 1.70000005 = 41.14 → 41.
    w.users[ui as usize].clase = class::BARDO as i32;
    equipar_arma(&mut w, ui, 0);
    let nudi = objeto(&mut w, ot::OT_NUDILLOS, |o| {
        o.min_hit = 4;
        o.max_hit = 4;
    });
    w.users[ui as usize].invent.nudi_eqp_index = nudi;
    fijo(&mut w, ui, 18, 2);
    w.rng = semilla(1, 1, 3, 2);
    assert_eq!(w.calcular_dano(ui, ni).unwrap(), 41);
    // Sin nudillos ni arma, dado 3: (9 + 3/5*3 + 2) * 1.7 = 12.8 * 1.7 = 21.76 → 22.
    w.users[ui as usize].invent.nudi_eqp_index = 0;
    w.rng = semilla(0, 1, 3, 3);
    assert_eq!(w.calcular_dano(ui, ni).unwrap(), 22);

    // Mercenario: ModClase 0 (no está en Balance.dat) ⇒ todo golpe hace 0.
    w.users[ui as usize].clase = class::MERCENARIO as i32;
    equipar_arma(&mut w, ui, arma5);
    assert_eq!(w.calcular_dano(ui, ni).unwrap(), 0);
}

/// Espada Mata Dragones (`EspadaMataDragonesIndex = 402`, Declares.bas:162; SistemaCombate.bas
/// :241-248 y :270-273): daño 1 salvo contra un dragón.
#[test]
fn espada_mata_dragones() {
    let mut w = mundo();
    let (p, q) = lugar(&w);
    let ui = pj(&mut w, 1, class::GUERRERO, p);
    let ni = criatura(&mut w, q);
    {
        let o = &mut w.data.objs.objs[401];
        o.obj_type = ot::OT_WEAPON;
        o.proyectil = 0;
        o.min_hit = 30;
        o.max_hit = 30;
    }
    equipar_arma(&mut w, ui, 402);
    {
        let u = &mut w.users[ui as usize];
        u.stats.user_atributos[0] = 20;
        u.stats.min_hit = 5;
        u.stats.max_hit = 5;
    }
    // No dragón: DañoArma = DañoMaxArma = 1 → (3 + 1/5*5 + 5) * 1.1 = 9.9 → 10.
    assert_eq!(w.calcular_dano(ui, ni).unwrap(), 10);
    // Contra usuarios también 1 (:270-273).
    assert_eq!(w.calcular_dano(ui, 0).unwrap(), 10);
    // Dragón (NPCtype 6): (90 + 30/5*5 + 5) * 1.1 = 125 * 1.1 = 137.5 → 138 (137.50000298 en
    // Single).
    w.npcs[ni as usize].npc_type = ao_data::consts::npc_type::DRAGON as i32;
    assert_eq!(w.calcular_dano(ui, ni).unwrap(), 138);
}

/// `UserDañoNpc` (SistemaCombate.bas:302-336): + barco + montura − DEF del NPC, piso 0; la
/// experiencia (`CalcularDarExp`, :1352-1378) se calcula antes de restar la vida.
#[test]
fn dano_usuario_contra_npc_y_experiencia() {
    let mut w = mundo();
    let (p, q) = lugar(&w);
    let ui = pj(&mut w, 1, class::GUERRERO, p);
    let ni = criatura(&mut w, q);
    let arma = objeto(&mut w, ot::OT_WEAPON, |o| {
        o.min_hit = 10;
        o.max_hit = 10;
    });
    equipar_arma(&mut w, ui, arma);
    {
        let u = &mut w.users[ui as usize];
        u.stats.user_atributos[0] = 15;
        u.stats.min_hit = 5;
        u.stats.max_hit = 5;
    }
    {
        let n = &mut w.npcs[ni as usize];
        n.stats.def = 7;
        n.give_exp = 1000;
        n.flags.exp_count = 1000;
    }
    // (30 + 5) * 1.1f32 = 38.5000008 → 39; − 7 = 32. Exp: CLng(32 * (1000/10000)) = CLng(3.2) = 3.
    w.user_dano_npc(ui, ni).unwrap();
    assert_eq!(w.npcs[ni as usize].stats.min_hp, 10_000 - 32);
    assert_eq!(w.users[ui as usize].stats.exp, 3.0);
    assert_eq!(w.npcs[ni as usize].flags.exp_count, 997);

    // Navegando con barco 2-2 y montado con montura 3-3 (MinHIT/MaxHIT de la montura: el VB6
    // no los lee de obj.dat, FileIO.bas:796-800, así que con datos reales suma 0).
    let barco = objeto(&mut w, ot::OT_BARCOS, |o| {
        o.min_hit = 2;
        o.max_hit = 2;
    });
    let montura = objeto(&mut w, ot::OT_MONTURAS, |o| {
        o.min_hit = 3;
        o.max_hit = 3;
    });
    {
        let u = &mut w.users[ui as usize];
        u.flags.navegando = 1;
        u.invent.barco_obj_index = barco;
        u.flags.montando = 1;
        u.invent.montura_obj_index = montura;
    }
    w.user_dano_npc(ui, ni).unwrap();
    // 39 + 2 + 3 − 7 = 37.
    assert_eq!(w.npcs[ni as usize].stats.min_hp, 10_000 - 32 - 37);

    // DEF mayor que el golpe ⇒ 0 (:318-319).
    w.npcs[ni as usize].stats.def = 500;
    w.user_dano_npc(ui, ni).unwrap();
    assert_eq!(w.npcs[ni as usize].stats.min_hp, 10_000 - 32 - 37);

    // CalcularDarExp: el daño se recorta a la vida que le queda y el pozo ExpCount se agota.
    // 30 de vida, golpe 44 (39+2+3): CLng(30 * 0.1) = 3; luego ExpCount (2) < 3 ⇒ da 2.
    {
        let n = &mut w.npcs[ni as usize];
        n.stats.def = 0;
        n.stats.min_hp = 30;
        n.flags.exp_count = 2;
    }
    let exp = w.users[ui as usize].stats.exp;
    w.calcular_dar_exp(ui, ni, 44).unwrap();
    assert_eq!(w.users[ui as usize].stats.exp, exp + 2.0);
    assert_eq!(w.npcs[ni as usize].flags.exp_count, 0);
}

/// `NpcDaño` (SistemaCombate.bas:365-422): golpe del NPC − (casco en la cabeza | armadura
/// [+ escudo] en el cuerpo) − barco − montura, mínimo 1; los GMs no pierden vida.
/// Orden de dados: golpe, [barco], [montura], lugar (1 = cabeza, 2..6 cuerpo), absorción.
#[test]
fn dano_npc_contra_usuario_por_parte_del_cuerpo() {
    let mut w = mundo();
    let (p, q) = lugar(&w);
    let ui = pj(&mut w, 1, class::GUERRERO, p);
    let ni = criatura(&mut w, q);
    {
        let n = &mut w.npcs[ni as usize];
        n.stats.min_hit = 30;
        n.stats.max_hit = 30;
    }
    let casco = objeto(&mut w, ot::OT_CASCO, |o| {
        o.min_def = 5;
        o.max_def = 5;
    });
    let armadura = objeto(&mut w, ot::OT_ARMADURA, |o| {
        o.min_def = 10;
        o.max_def = 10;
    });
    let escudo = objeto(&mut w, ot::OT_ESCUDO, |o| {
        o.min_def = 3;
        o.max_def = 3;
    });
    {
        let inv = &mut w.users[ui as usize].invent;
        inv.casco_eqp_obj_index = casco;
        inv.armour_eqp_obj_index = armadura;
        inv.escudo_eqp_obj_index = escudo;
    }
    // Cabeza: 30 − 5 = 25.
    w.rng = semilla(1, 1, 6, 1);
    w.npc_dano(ni, ui).unwrap();
    assert_eq!(hp(&w, ui), 500 - 25);
    // Cuerpo: armadura + escudo en un solo dado: 30 − (10 + 3) = 17.
    w.rng = semilla(1, 1, 6, 4);
    w.npc_dano(ni, ui).unwrap();
    assert_eq!(hp(&w, ui), 475 - 17);
    // Escudo sin armadura no cuenta (:396-406): cuerpo sin armadura recibe los 30.
    w.users[ui as usize].invent.armour_eqp_obj_index = 0;
    w.rng = semilla(1, 1, 6, 2);
    w.npc_dano(ni, ui).unwrap();
    assert_eq!(hp(&w, ui), 458 - 30);
    // Mínimo 1 (:412).
    w.data.objs.objs[casco as usize - 1].min_def = 99;
    w.data.objs.objs[casco as usize - 1].max_def = 99;
    w.rng = semilla(1, 1, 6, 1);
    w.npc_dano(ni, ui).unwrap();
    assert_eq!(hp(&w, ui), 428 - 1);
    // GM (sin el bit User, :422): no pierde vida.
    w.users[ui as usize].flags.privilegios = player_type::CONSEJERO;
    w.npc_dano(ni, ui).unwrap();
    assert_eq!(hp(&w, ui), 427);
}

/// `UserDañoUser` (SistemaCombate.bas:915-996). Rarezas del VB6 que se replican: el `Refuerzo`
/// del arma se resta dos veces de la absorción (:961-962, :978-979); sin casco (cabeza) o sin
/// armadura (cuerpo) no se resta nada; `If daño < 0 Then daño = 1` deja el 0 en 0.
#[test]
fn dano_entre_usuarios_refuerzo_y_absorcion() {
    let mut w = mundo();
    let (p, q) = lugar(&w);
    let a = pj(&mut w, 1, class::GUERRERO, p);
    let v = pj(&mut w, 2, class::GUERRERO, q);
    let arma = objeto(&mut w, ot::OT_WEAPON, |o| {
        o.min_hit = 10;
        o.max_hit = 10;
        o.refuerzo = 2;
    });
    equipar_arma(&mut w, a, arma);
    {
        let u = &mut w.users[a as usize];
        u.stats.user_atributos[0] = 15;
        u.stats.min_hit = 5;
        u.stats.max_hit = 5;
    }
    let armadura = objeto(&mut w, ot::OT_ARMADURA, |o| {
        o.min_def = 6;
        o.max_def = 6;
    });
    w.users[v as usize].invent.armour_eqp_obj_index = armadura;
    // Golpe 39 (ver arriba). Cuerpo con armadura 6, Refuerzo 2: absorbido = 6 + 0 − 2 + 0 − 2
    // = 2 → 37. Dados: golpe del arma, golpe propio, lugar, absorción.
    w.rng = semilla(2, 1, 6, 3);
    w.user_dano_user(a, v).unwrap();
    assert_eq!(hp(&w, v), 500 - 37);
    // Cabeza sin casco: daño completo, 39.
    w.rng = semilla(2, 1, 6, 1);
    w.user_dano_user(a, v).unwrap();
    assert_eq!(hp(&w, v), 463 - 39);
    // Absorción que iguala el golpe: 43 − 4 = 39 ⇒ 39 − 39 = 0 y queda 0.
    w.data.objs.objs[armadura as usize - 1].min_def = 43;
    w.data.objs.objs[armadura as usize - 1].max_def = 43;
    w.rng = semilla(2, 1, 6, 5);
    w.user_dano_user(a, v).unwrap();
    assert_eq!(hp(&w, v), 424);
    // Absorción mayor: negativo ⇒ 1.
    w.data.objs.objs[armadura as usize - 1].min_def = 60;
    w.data.objs.objs[armadura as usize - 1].max_def = 60;
    w.rng = semilla(2, 1, 6, 6);
    w.user_dano_user(a, v).unwrap();
    assert_eq!(hp(&w, v), 423);

    // D-261 (`hechizo_defensa`) sólo cambia el daño con una defensa de hechizo activa: sin ella
    // el 0 sigue siendo 0 (antes de D-310 pasaba a 1).
    w.opts.hechizo_defensa = true;
    w.data.objs.objs[armadura as usize - 1].min_def = 43;
    w.data.objs.objs[armadura as usize - 1].max_def = 43;
    w.rng = semilla(2, 1, 6, 5);
    w.user_dano_user(a, v).unwrap();
    assert_eq!(hp(&w, v), 423);
    // Con la defensa +10 activa: 39 − 2 (armadura 6) = 37; − 10 = 27.
    w.data.objs.objs[armadura as usize - 1].min_def = 6;
    w.data.objs.objs[armadura as usize - 1].max_def = 6;
    w.users[v as usize].flags.def_hechizo = 10;
    w.rng = semilla(2, 1, 6, 5);
    w.user_dano_user(a, v).unwrap();
    assert_eq!(hp(&w, v), 423 - 27);
}

/// `DoApuñalar` (Trabajo.bas:1169-1218): `Suerte = Int(polinomio(skill))`, acierta con
/// `RandomNumber(0, 100) < Suerte`; contra usuarios `Round(daño * 1.4)` (Asesino) o `* 1.5`,
/// contra NPC `Int(daño * 2)`.
#[test]
fn apunalar() {
    let mut w = mundo();
    let (p, q) = lugar(&w);
    let a = pj(&mut w, 1, class::ASESINO, p);
    let v = pj(&mut w, 2, class::GUERRERO, q);
    w.users[a as usize].stats.user_skills[(skill::APUNALAR - 1) as usize] = 100;
    // Asesino 100: ((0.003 − 0.002)*100 + 0.098)*100 + 4.25 = 24.05 → 24. Acierta con 23.
    w.rng = semilla(0, 0, 100, 23);
    w.do_apunalar(a, 0, v, 40).unwrap();
    // Round(40 * 1.4) = 56.
    assert_eq!(hp(&w, v), 500 - 56);
    w.rng = semilla(0, 0, 100, 24);
    w.do_apunalar(a, 0, v, 40).unwrap();
    assert_eq!(hp(&w, v), 444);
    // Otra clase con 100: Int(0.0361*100 + 4.39) = 8; Round(35 * 1.5) = Round(52.5) = 52
    // (bancario).
    w.users[a as usize].clase = class::GUERRERO as i32;
    w.rng = semilla(0, 0, 100, 7);
    w.do_apunalar(a, 0, v, 35).unwrap();
    assert_eq!(hp(&w, v), 444 - 52);
    w.rng = semilla(0, 0, 100, 8);
    w.do_apunalar(a, 0, v, 35).unwrap();
    assert_eq!(hp(&w, v), 392);
    // D-575: con `apunalada_suave`, entre un 70 y un 90 % del golpe para todas las clases.
    w.opts.apunalada_suave = true;
    for clase in [class::ASESINO, class::GUERRERO] {
        w.users[a as usize].clase = clase as i32;
        let mut sumas = Vec::new();
        while sumas.len() < 300 {
            w.users[v as usize].stats.min_hp = 500;
            w.do_apunalar(a, 0, v, 100).unwrap();
            if hp(&w, v) < 500 {
                sumas.push(500 - hp(&w, v));
            }
        }
        assert_eq!((sumas.iter().min(), sumas.iter().max()), (Some(&70), Some(&90)));
    }
    w.opts.apunalada_suave = false;
    w.users[a as usize].clase = class::GUERRERO as i32;
    // Clérigo 100: ((0.0003 + 0.0006)*100 + 0.0107)*100 + 4.93 = 15.0 → 15; Bardo: 12.
    assert_eq!(ao_game::combate::suerte_apunalar(class::CLERIGO as i32, 100).unwrap(), 15);
    assert_eq!(ao_game::combate::suerte_apunalar(class::BARDO as i32, 100).unwrap(), 12);
    // Contra NPC: el doble y la experiencia de ese doble, con la vida que quedó (:1210-1214).
    let ni = criatura(&mut w, WorldPos { x: q.x, y: q.y + 1, ..q });
    {
        let n = &mut w.npcs[ni as usize];
        n.give_exp = 1000;
        n.flags.exp_count = 1000;
    }
    w.rng = semilla(0, 0, 100, 0);
    w.do_apunalar(a, ni, 0, 40).unwrap();
    assert_eq!(w.npcs[ni as usize].stats.min_hp, 10_000 - 80);
    // CLng(80 * 1000/10000) = 8.
    assert_eq!(w.users[a as usize].stats.exp, 8.0);
}

/// `UsuarioAtacaNpc` (SistemaCombate.bas:716-722): tras un golpe, `RandomNumber(0, 100) <
/// Artes / 4` paraliza al NPC `IntervaloParalizado` (con cualquier arma, sin mirar
/// `AfectaParalisis`).
#[test]
fn golpe_paralizante_de_artes_marciales() {
    let mut w = mundo();
    let (p, q) = lugar(&w);
    let ui = pj(&mut w, 1, class::GUERRERO, p);
    let ni = criatura(&mut w, q);
    w.users[ui as usize].stats.user_skills[(skill::ARTES - 1) as usize] = 50;
    w.npcs[ni as usize].flags.afecta_paralisis = 1;
    // Mirando al NPC (este). Dados: stamina (no: se llama directo), impacto, daño (arma 0:
    // wrestling 1..3, golpe propio), parálisis.
    // Artes 50 ⇒ 12.5: la tirada 12 paraliza, la 13 no.
    let mut r;
    let mut s = 0u32;
    loop {
        r = VbRng::with_seed(s);
        let imp = r.random_number(1, 100);
        r.random_number(1, 3);
        r.random_number(1, 1);
        if imp <= 10 && r.random_number(0, 100) == 12 {
            break;
        }
        s += 1;
    }
    w.npcs[ni as usize].poder_evasion = 5000; // chance 10 %
    w.rng = VbRng::with_seed(s);
    w.usuario_ataca_npc(ui, ni).unwrap();
    let iv = w.data.server_ini.intervalos.intervalo_paralizado;
    assert_eq!(w.npcs[ni as usize].flags.paralizado, 1);
    assert_eq!(w.npcs[ni as usize].contadores.paralisis, iv);
}

/// D-411 (regla del dueño): con nudillos todos pueden paralizar y el Bardo más que el resto.
/// V0.9 `GolpeParalizaUsuario`/`GolpeParalizaNPC` (V09/SistemaCombate.bas:2204-2320):
/// `Artes × 0,2 + nivel × 0,66` sobre 500, el Bardo sobre 300. Con 100 y nivel 50: 53, es
/// decir 10,6 % y 17,7 %. Parálisis de `IntervaloParalizado / 2` y 2 s más sin repetir; el
/// anillo antiparálisis y `AfectaParalisis` la rechazan; sin nudillos o sin la opción, nada.
#[test]
fn nudillos_paralizan_y_el_bardo_mas() {
    let mut w = mundo();
    let (p, q) = lugar(&w);
    let a = pj(&mut w, 1, class::GUERRERO, p);
    let v = pj(&mut w, 2, class::GUERRERO, q);
    let nudi = objeto(&mut w, ot::OT_NUDILLOS, |o| {
        o.min_hit = 4;
        o.max_hit = 4;
    });
    {
        let u = &mut w.users[a as usize];
        u.stats.user_skills[(skill::ARTES - 1) as usize] = 100;
        u.stats.elv = 50;
        u.invent.nudi_eqp_index = nudi;
    }
    let tasa = |w: &mut World, n: u32| {
        let mut k = 0;
        for _ in 0..n {
            let u = &mut w.users[v as usize];
            u.flags.paralizado = 0;
            u.flags.golpe_paraliza_hasta = 0;
            w.nudillos_paralizan_usuario(a, v).unwrap();
            k += w.users[v as usize].flags.paralizado as u32;
        }
        k as f64 / n as f64
    };
    w.rng = VbRng::with_seed(7);
    assert_eq!(tasa(&mut w, 2000), 0.0, "sin la opción");
    w.opts.nudillos_paralizan = true;
    let guerrero = tasa(&mut w, 20_000);
    assert!((guerrero - 0.106).abs() < 0.01, "{guerrero}");
    w.users[a as usize].clase = class::BARDO as i32;
    let bardo = tasa(&mut w, 20_000);
    assert!((bardo - 53.0 / 300.0).abs() < 0.012, "{bardo}");
    // Sin nudillos (a mano limpia o con arma) no.
    w.users[a as usize].invent.nudi_eqp_index = 0;
    assert_eq!(tasa(&mut w, 2000), 0.0);
    w.users[a as usize].invent.nudi_eqp_index = nudi;

    // Duración y espera: hasta 2 s después de terminar no vuelve a paralizar.
    let iv = w.data.server_ini.intervalos.intervalo_paralizado;
    while w.users[v as usize].flags.paralizado == 0 {
        w.nudillos_paralizan_usuario(a, v).unwrap();
    }
    assert_eq!(w.users[v as usize].counters.paralisis, cint(iv as f64 / 2.0).unwrap());
    let hasta = w.users[v as usize].flags.golpe_paraliza_hasta;
    assert_eq!(hasta, 10_000_000 + (iv as u32 / 2) * 40 + 2000);
    w.users[v as usize].flags.paralizado = 0;
    for _ in 0..500 {
        w.nudillos_paralizan_usuario(a, v).unwrap();
    }
    assert_eq!(w.users[v as usize].flags.paralizado, 0, "en la espera");
    // El anillo antiparálisis la rechaza.
    w.users[v as usize].flags.golpe_paraliza_hasta = 0;
    w.users[v as usize].invent.anillo_eqp_obj_index = 700;
    assert_eq!(tasa(&mut w, 2000), 0.0);

    // NPC: misma probabilidad, 10 s en tics de IA, y los inmunes no.
    let ni = criatura(&mut w, WorldPos { x: q.x, y: q.y + 1, ..q });
    let mut k = 0;
    for _ in 0..20_000 {
        let n = &mut w.npcs[ni as usize];
        n.flags.paralizado = 0;
        n.flags.golpe_paraliza_hasta = 0;
        w.nudillos_paralizan_npc(a, ni);
        k += w.npcs[ni as usize].flags.paralizado as u32;
    }
    let npc = k as f64 / 20_000.0;
    assert!((npc - 53.0 / 300.0).abs() < 0.012, "{npc}");
    let ai = w.data.server_ini.intervalos.timer_ai;
    assert_eq!(w.npcs[ni as usize].contadores.paralisis as i32, (iv as i32 / 2 * 40) / ai);
    w.npcs[ni as usize].flags.afecta_paralisis = 1;
    for _ in 0..2000 {
        let n = &mut w.npcs[ni as usize];
        n.flags.paralizado = 0;
        n.flags.golpe_paraliza_hasta = 0;
        w.nudillos_paralizan_npc(a, ni);
        assert_eq!(w.npcs[ni as usize].flags.paralizado, 0);
    }
}

/// Los golpes que se avisaron a los atacantes: `(conexión, parte del cuerpo, daño)`.
fn golpes(w: &mut World) -> Vec<(i32, u8, i16)> {
    use ao_protocol::{Reader, ServerPacket};
    let mut v = vec![];
    for c in w.take_outbox() {
        if let ao_game::world::NetCmd::Send(k, b) = c {
            let mut r = Reader::new(&b);
            while let Ok(Some(x)) = ServerPacket::decode(&mut r) {
                if let ServerPacket::UserHittedUser { target, damage, .. } = x {
                    v.push((k, target, damage));
                }
            }
        }
    }
    v
}

/// D-594 (regla del dueño, en lugar del golpe crítico de D-572): el golpe entre jugadores hace más en la cabeza y menos en
/// las piernas, según el daño del arma, y en promedio lo mismo que antes.
#[test]
fn el_golpe_hace_mas_en_la_cabeza_y_menos_en_las_piernas() {
    use ao_game::combate::porciento_por_parte;
    // Cabeza, piernas, brazos y torso (`PartesCuerpo`, Declares.bas:259).
    assert_eq!((1..=6).map(porciento_por_parte).collect::<Vec<_>>(), [130, 88, 88, 94, 94, 106]);
    assert_eq!((1..=6).map(porciento_por_parte).sum::<i32>(), 600);
    let mut w = mundo();
    let (p, q) = lugar(&w);
    let a = pj(&mut w, 1, class::GUERRERO, p);
    let v = pj(&mut w, 2, class::MAGO, q);
    // Siempre 200 de daño y nada que lo pare.
    let espada = objeto(&mut w, ot::OT_WEAPON, |o| (o.min_hit, o.max_hit) = (20, 20));
    w.users[a as usize].invent.weapon_eqp_obj_index = espada;
    let medir = |w: &mut World| {
        w.rng = VbRng::with_seed(11);
        let mut por = [(0i64, 0i64); 7];
        for _ in 0..6_000 {
            w.users[v as usize].stats.min_hp = 30_000;
            w.user_dano_user(a, v).unwrap();
            w.flush_buffer(a);
            for (c, parte, dano) in golpes(w) {
                if c == 1 {
                    por[parte as usize].0 += dano as i64;
                    por[parte as usize].1 += 1;
                }
            }
        }
        por
    };
    let prom = |x: (i64, i64)| x.0 as f64 / x.1 as f64;
    let total = |t: &[(i64, i64); 7]| t.iter().map(|x| x.0).sum::<i64>() as f64 / t.iter().map(|x| x.1).sum::<i64>() as f64;
    let sin = medir(&mut w);
    w.opts.dano_por_parte = true;
    let con = medir(&mut w);
    assert!((total(&con) / total(&sin) - 1.0).abs() < 0.03, "{} {}", total(&sin), total(&con));
    for (k, x) in (1..=6).zip([1.30, 0.88, 0.88, 0.94, 0.94, 1.06]) {
        let r = prom(con[k]) / total(&sin);
        assert!((r - x).abs() < 0.05, "parte {k}: {r}");
    }
}

/// Experiencia en el muñeco de entrenamiento (`UsuarioAtacaPuesto`, SistemaCombate.bas:626-694):
/// `ExpaDar = daño * 1.58396226415094 * 200` asignado a Long.
#[test]
fn experiencia_del_puesto_de_entrenamiento() {
    let mut w = mundo();
    let (p, _) = lugar(&w);
    let ui = pj(&mut w, 1, class::GUERRERO, p);
    let arma = objeto(&mut w, ot::OT_WEAPON, |o| {
        o.min_hit = 4;
        o.max_hit = 4;
    });
    equipar_arma(&mut w, ui, arma);
    {
        let u = &mut w.users[ui as usize];
        u.stats.user_atributos[0] = 15;
        u.stats.min_hit = 3;
        u.stats.max_hit = 3;
        u.stats.user_skills[(skill::ARMAS - 1) as usize] = 10;
    }
    // PoderAtaque = CLng(10 * 1) = 10; ProbExito = 50 + 10 * 0.4 = 54. Golpe 17 (ver
    // dano_cuerpo_a_cuerpo). Exp = CLng(17 * 316.792452830188) = CLng(5385.47) = 5385.
    w.rng = semilla(0, 1, 100, 54);
    w.usuario_ataca_puesto(ui).unwrap();
    assert_eq!(w.users[ui as usize].stats.exp, 5385.0);
    w.rng = semilla(0, 1, 100, 55);
    w.usuario_ataca_puesto(ui).unwrap();
    assert_eq!(w.users[ui as usize].stats.exp, 5385.0);
}

// ------------------------------------------------------------------ veneno

/// Veneno: arma `Envenena = 1` (`UserEnvenena`, SistemaCombate.bas:1421-1435, `< 60`), NPC con
/// `Veneno = 1` (`NpcEnvenenarUser`, MODULO_NPCs.bas:601-608, `< 30`) y el daño por intervalo
/// (`EfectoVeneno`, General.bas:1110-1124: `RandomNumber(1, 5)` cada `IntervaloVeneno`).
#[test]
fn veneno() {
    let mut w = mundo();
    let (p, q) = lugar(&w);
    let a = pj(&mut w, 1, class::GUERRERO, p);
    let v = pj(&mut w, 2, class::GUERRERO, q);
    let daga = objeto(&mut w, ot::OT_WEAPON, |o| o.envenena = 1);
    equipar_arma(&mut w, a, daga);
    w.rng = semilla(0, 1, 100, 60);
    w.user_envenena(a, v).unwrap();
    assert_eq!(w.users[v as usize].flags.envenenado, 0);
    w.rng = semilla(0, 1, 100, 59);
    w.user_envenena(a, v).unwrap();
    assert_eq!(w.users[v as usize].flags.envenenado, 1);
    // Arco: mira la munición, no el arco.
    w.users[v as usize].flags.envenenado = 0;
    let arco = objeto(&mut w, ot::OT_WEAPON, |o| o.proyectil = 1);
    let flecha = objeto(&mut w, ot::OT_FLECHAS, |o| o.envenena = 1);
    equipar_arma(&mut w, a, arco);
    w.users[a as usize].invent.municion_eqp_obj_index = flecha;
    w.rng = semilla(0, 1, 100, 1);
    w.user_envenena(a, v).unwrap();
    assert_eq!(w.users[v as usize].flags.envenenado, 1);

    w.users[v as usize].flags.envenenado = 0;
    w.rng = semilla(0, 1, 100, 30);
    w.npc_envenenar_user(v, 1);
    assert_eq!(w.users[v as usize].flags.envenenado, 0);
    w.rng = semilla(0, 1, 100, 29);
    w.npc_envenenar_user(v, 1);
    assert_eq!(w.users[v as usize].flags.envenenado, 1);

    let iv = w.data.server_ini.intervalos.intervalo_veneno;
    w.users[v as usize].counters.veneno = iv - 1;
    w.efecto_veneno(v).unwrap();
    assert_eq!(hp(&w, v), 500);
    w.rng = semilla(0, 1, 5, 4);
    w.efecto_veneno(v).unwrap();
    assert_eq!(hp(&w, v), 496);
    assert_eq!(w.users[v as usize].counters.veneno, 0);
}

// ------------------------------------------------------------------ magia

/// `HechizoPropNPC` (modHechizos.bas:1138-1182): `daño + Porcentaje(daño, 3*ELV)`; con arma
/// `+ StaffDamageBonus` o `−10 %` si no tiene; sin arma `−20 %` (para todas las clases: el
/// chequeo de Mago está comentado); laúd/flauta `× 1.04`; `− DEFm` del NPC; la experiencia se
/// calcula después de restar la vida (:1175-1177).
#[test]
fn dano_magico_contra_npc() {
    let mut w = mundo();
    let (p, q) = lugar(&w);
    let ui = pj(&mut w, 1, class::GUERRERO, p);
    let ni = criatura(&mut w, q);
    w.users[ui as usize].stats.elv = 20;
    let h = hechizo(&mut w, ui, |h| {
        h.tipo = 1;
        h.sube_h_p = 2;
        h.min_h_p = 50;
        h.max_h_p = 50;
    });
    let mut b = false;
    // 50 + Porcentaje(50, 60) = 50 + 30 = 80; sin arma: 80 − 16 = 64.
    w.hechizo_prop_npc(h, ni, ui, &mut b).unwrap();
    assert!(b);
    assert_eq!(w.npcs[ni as usize].stats.min_hp, 10_000 - 64);
    // Arma sin bonus: 80 − 8 = 72.
    let espada = objeto(&mut w, ot::OT_WEAPON, |_| {});
    equipar_arma(&mut w, ui, espada);
    w.hechizo_prop_npc(h, ni, ui, &mut b).unwrap();
    assert_eq!(w.npcs[ni as usize].stats.min_hp, 9936 - 72);
    // Báculo con StaffDamageBonus 15 (en obj.dat es `CuantoAumento`, FileIO.bas:761-762):
    // 80 + 15 = 95; con laúd (anillo 696): CLng(95 * 1.04) = CLng(98.8) = 99; DEFm 10 ⇒ 89.
    let baculo = objeto(&mut w, ot::OT_WEAPON, |o| o.staff_damage_bonus = 15);
    equipar_arma(&mut w, ui, baculo);
    w.users[ui as usize].invent.anillo_eqp_obj_index = 696;
    w.npcs[ni as usize].stats.def_m = 10;
    w.hechizo_prop_npc(h, ni, ui, &mut b).unwrap();
    assert_eq!(w.npcs[ni as usize].stats.min_hp, 9864 - 89);
    // Experiencia: `CalcularDarExp` corre *después* de restar la vida (el golpe físico la
    // calcula antes), así que el daño se recorta a la vida que quedó.
    {
        let n = &mut w.npcs[ni as usize];
        n.stats.max_hp = 100;
        n.stats.min_hp = 100;
        n.give_exp = 1000;
        n.flags.exp_count = 1000;
    }
    // 100 − 89 = 11 de vida; ElDaño 89 > 11 ⇒ 11; CLng(11 * 10) = 110.
    w.hechizo_prop_npc(h, ni, ui, &mut b).unwrap();
    assert_eq!(w.npcs[ni as usize].stats.min_hp, 11);
    assert_eq!(w.users[ui as usize].stats.exp, 110.0);

    // Curación (SubeHP = 1, :1127-1136): 30 + Porcentaje(30, 60) = 30 + 18 = 48.
    let c = hechizo(&mut w, ui, |h| {
        h.tipo = 1;
        h.sube_h_p = 1;
        h.min_h_p = 30;
        h.max_h_p = 30;
    });
    w.hechizo_prop_npc(c, ni, ui, &mut b).unwrap();
    assert_eq!(w.npcs[ni as usize].stats.min_hp, 59);
}

/// `HechizoPropUsuario` (modHechizos.bas:1494-1559): `daño + Porcentaje(daño, 2*ELV)`; Mago con
/// `StaffAffected`: con arma `daño * (StaffDamageBonus + 70) / 100`, sin arma `× 0.7`; laúd
/// `× 1.04`; `− RandomNumber(DefensaMagicaMin, Max)` del casco y del anillo de la víctima;
/// `+ DañoMagico` del arma de la víctima (sic); piso 0.
#[test]
fn dano_magico_entre_usuarios() {
    let mut w = mundo();
    let (p, q) = lugar(&w);
    let a = pj(&mut w, 1, class::MAGO, p);
    let v = pj(&mut w, 2, class::GUERRERO, q);
    w.users[a as usize].stats.elv = 25;
    w.users[a as usize].flags.target_user = v;
    hechizo(&mut w, a, |h| {
        h.tipo = 1;
        h.sube_h_p = 2;
        h.min_h_p = 40;
        h.max_h_p = 40;
        h.staff_affected = true;
    });
    let mut b = false;
    // 40 + Porcentaje(40, 50) = 60; Mago sin arma: CLng(60 * 0.7) = 42.
    w.hechizo_prop_usuario(a, &mut b).unwrap();
    assert!(b);
    assert_eq!(hp(&w, v), 500 - 42);
    // Báculo +15: CLng(60 * 85 / 100) = 51.
    let baculo = objeto(&mut w, ot::OT_WEAPON, |o| o.staff_damage_bonus = 15);
    equipar_arma(&mut w, a, baculo);
    w.hechizo_prop_usuario(a, &mut b).unwrap();
    assert_eq!(hp(&w, v), 458 - 51);
    // Víctima con casco DM 5-5, anillo DM 3-3 y un arma con DañoMagico 4 (`CuantoAumenta`,
    // FileIO.bas:890): 51 − 5 − 3 + 4 = 47.
    let casco = objeto(&mut w, ot::OT_CASCO, |o| {
        o.defensa_magica_min = 5;
        o.defensa_magica_max = 5;
    });
    let anillo = objeto(&mut w, ot::OT_ANILLO, |o| {
        o.defensa_magica_min = 3;
        o.defensa_magica_max = 3;
    });
    let espada = objeto(&mut w, ot::OT_WEAPON, |o| o.dano_magico = 4);
    {
        let inv = &mut w.users[v as usize].invent;
        inv.casco_eqp_obj_index = casco;
        inv.anillo_eqp_obj_index = anillo;
        inv.weapon_eqp_obj_index = espada;
    }
    w.hechizo_prop_usuario(a, &mut b).unwrap();
    assert_eq!(hp(&w, v), 407 - 47);
    // Clérigo (no Mago): sin efecto de báculo; laúd 1.04: CLng(60 * 1.04) = CLng(62.4) = 62;
    // 62 − 8 + 4 = 58.
    w.users[a as usize].clase = class::CLERIGO as i32;
    w.users[a as usize].invent.anillo_eqp_obj_index = 696;
    w.hechizo_prop_usuario(a, &mut b).unwrap();
    assert_eq!(hp(&w, v), 360 - 58);
    // Piso 0: defensa mágica enorme.
    w.data.objs.objs[casco as usize - 1].defensa_magica_min = 200;
    w.data.objs.objs[casco as usize - 1].defensa_magica_max = 200;
    w.hechizo_prop_usuario(a, &mut b).unwrap();
    assert_eq!(hp(&w, v), 302);

    // Curación (:1475-1482): 3*ELV % del lanzador: 30 + Porcentaje(30, 75) = 30 + CLng(22.5)
    // = 30 + 22 = 52.
    hechizo(&mut w, a, |h| {
        h.tipo = 1;
        h.sube_h_p = 1;
        h.min_h_p = 30;
        h.max_h_p = 30;
    });
    w.hechizo_prop_usuario(a, &mut b).unwrap();
    assert_eq!(hp(&w, v), 354);
}

/// `NpcLanzaSpellSobreUser` (modHechizos.bas:36-148): daño sin nivel, − defensa mágica de casco
/// y anillo, piso 0; parálisis `IntervaloParalizado` (anillo 700 inmune); estupidez con
/// `IntervaloInvisible` (no `IntervaloParalizado` como la de los usuarios).
#[test]
fn hechizos_de_npc_contra_usuario() {
    let mut w = mundo();
    let (p, q) = lugar(&w);
    let ui = pj(&mut w, 1, class::GUERRERO, p);
    let ni = criatura(&mut w, q);
    w.data.server_ini.intervalos.intervalo_paralizado = 300;
    w.data.server_ini.intervalos.intervalo_invisible = 400;
    let casco = objeto(&mut w, ot::OT_CASCO, |o| {
        o.defensa_magica_min = 5;
        o.defensa_magica_max = 5;
    });
    let anillo = objeto(&mut w, ot::OT_ANILLO, |o| {
        o.defensa_magica_min = 2;
        o.defensa_magica_max = 2;
    });
    {
        let inv = &mut w.users[ui as usize].invent;
        inv.casco_eqp_obj_index = casco;
        inv.anillo_eqp_obj_index = anillo;
    }
    let dano = hechizo(&mut w, ui, |h| {
        h.sube_h_p = 2;
        h.min_h_p = 60;
        h.max_h_p = 60;
    });
    w.npc_lanza_spell_sobre_user(ni, ui, dano).unwrap();
    assert_eq!(hp(&w, ui), 500 - 53);
    // SubeHP = 1: cura (aunque el mensaje diga "te ha quitado").
    let cura = hechizo(&mut w, ui, |h| {
        h.sube_h_p = 1;
        h.min_h_p = 20;
        h.max_h_p = 20;
    });
    w.npcs[ni as usize].can_attack = 1;
    w.npc_lanza_spell_sobre_user(ni, ui, cura).unwrap();
    assert_eq!(hp(&w, ui), 467);
    let para = hechizo(&mut w, ui, |h| h.paraliza = 1);
    w.npcs[ni as usize].can_attack = 1;
    w.npc_lanza_spell_sobre_user(ni, ui, para).unwrap();
    assert_eq!(w.users[ui as usize].flags.paralizado, 1);
    assert_eq!(w.users[ui as usize].counters.paralisis, 300);
    let tonto = hechizo(&mut w, ui, |h| h.estupidez = 1);
    w.npcs[ni as usize].can_attack = 1;
    w.npc_lanza_spell_sobre_user(ni, ui, tonto).unwrap();
    assert_eq!(w.users[ui as usize].flags.estupidez, 1);
    assert_eq!(w.users[ui as usize].counters.ceguera, 400);
    // Anillo 700 (SUPERANILLO, modHechizos.bas:34): no se paraliza.
    w.users[ui as usize].flags.paralizado = 0;
    w.users[ui as usize].invent.anillo_eqp_obj_index = 700;
    w.npcs[ni as usize].can_attack = 1;
    w.npc_lanza_spell_sobre_user(ni, ui, para).unwrap();
    assert_eq!(w.users[ui as usize].flags.paralizado, 0);
}

/// `HechizoEstadoUsuario` / `HechizoEstadoNPC` (modHechizos.bas:739-769, 935-972, 1031-1112):
/// parálisis e inmovilización `IntervaloParalizado`, ceguera `IntervaloParalizado / 3` (CInt),
/// estupidez `IntervaloParalizado`; el anillo 700 evita la parálisis pero cobra el hechizo.
#[test]
fn duraciones_de_paralisis_ceguera_y_estupidez() {
    let mut w = mundo();
    let (p, q) = lugar(&w);
    let a = pj(&mut w, 1, class::MAGO, p);
    let v = pj(&mut w, 2, class::GUERRERO, q);
    w.data.server_ini.intervalos.intervalo_paralizado = 500;
    w.users[a as usize].flags.target_user = v;
    let mut b = false;
    hechizo(&mut w, a, |h| {
        h.tipo = 2;
        h.inmoviliza = 1;
    });
    w.hechizo_estado_usuario(a, &mut b).unwrap();
    assert!(b);
    let f = &w.users[v as usize];
    assert_eq!((f.flags.paralizado, f.flags.inmovilizado, f.counters.paralisis), (1, 1, 500));
    // Ceguera: CInt(500 / 3) = CInt(166.67) = 167.
    hechizo(&mut w, a, |h| {
        h.tipo = 2;
        h.ceguera = 1;
    });
    w.hechizo_estado_usuario(a, &mut b).unwrap();
    assert_eq!(w.users[v as usize].counters.ceguera, 167);
    // Estupidez: comparte el contador de la ceguera, con IntervaloParalizado.
    hechizo(&mut w, a, |h| {
        h.tipo = 2;
        h.estupidez = 1;
    });
    w.hechizo_estado_usuario(a, &mut b).unwrap();
    assert_eq!(w.users[v as usize].counters.ceguera, 500);
    // Anillo 700: b = True (se cobra) y no paraliza.
    {
        let u = &mut w.users[v as usize];
        u.flags.paralizado = 0;
        u.flags.inmovilizado = 0;
        u.invent.anillo_eqp_obj_index = 700;
    }
    hechizo(&mut w, a, |h| {
        h.tipo = 2;
        h.paraliza = 1;
    });
    b = false;
    w.hechizo_estado_usuario(a, &mut b).unwrap();
    assert!(b);
    assert_eq!(w.users[v as usize].flags.paralizado, 0);

    // NPC: Paralizar deja Inmovilizado 0 y el contador en IntervaloParalizado; un NPC con
    // AfectaParalisis ≠ 0 es inmune (la bandera está al revés, :1031-1048).
    let ni = criatura(&mut w, WorldPos { x: q.x, y: q.y + 1, ..q });
    let hp_ = hechizo(&mut w, a, |h| {
        h.tipo = 2;
        h.paraliza = 1;
    });
    b = false;
    w.hechizo_estado_npc(ni, hp_, &mut b, a).unwrap();
    assert!(b);
    assert_eq!(w.npcs[ni as usize].flags.paralizado, 1);
    assert_eq!(w.npcs[ni as usize].contadores.paralisis, 500);
    w.npcs[ni as usize].flags.paralizado = 0;
    w.npcs[ni as usize].flags.afecta_paralisis = 1;
    b = false;
    w.hechizo_estado_npc(ni, hp_, &mut b, a).unwrap();
    assert!(!b);
    assert_eq!(w.npcs[ni as usize].flags.paralizado, 0);
}

/// Requisitos y costo: `PuedeLanzar` (modHechizos.bas:239-303) y el cobro de `HandleHechizoNPC`
/// (:500-513): Magia ≥ MinSkill, MinSta ≥ StaRequerido, MinMAN ≥ ManaRequerido; druida con la
/// flauta (anillo 208) paga la mitad de los de mimetismo (`MinMAN − ManaReq * 0.5`, CInt).
#[test]
fn requisitos_y_costo_de_mana() {
    let mut w = mundo();
    let (p, q) = lugar(&w);
    let ui = pj(&mut w, 1, class::DRUIDA, p);
    let ni = criatura(&mut w, q);
    let h = hechizo(&mut w, ui, |h| {
        h.tipo = 1;
        h.sube_h_p = 1;
        h.min_h_p = 1;
        h.max_h_p = 1;
        h.min_skill = 60;
        h.mana_requerido = 35;
        h.sta_requerido = 10;
        h.mimetiza = 1;
    });
    {
        let u = &mut w.users[ui as usize];
        u.stats.user_skills[(skill::MAGIA - 1) as usize] = 59;
        u.stats.min_man = 100;
    }
    assert!(!w.puede_lanzar(ui, h).unwrap());
    w.users[ui as usize].stats.user_skills[(skill::MAGIA - 1) as usize] = 60;
    assert!(w.puede_lanzar(ui, h).unwrap());
    w.users[ui as usize].stats.min_sta = 9;
    assert!(!w.puede_lanzar(ui, h).unwrap());
    w.users[ui as usize].stats.min_sta = 100;
    w.users[ui as usize].stats.min_man = 34;
    assert!(!w.puede_lanzar(ui, h).unwrap());
    // ⚠ :254-260: con NeedAnillo y un anillo de menos poder, True sin mirar maná ni skill.
    w.data.spells.spells[h as usize - 1].need_anillo = 5;
    let anillo = objeto(&mut w, ot::OT_ANILLO, |o| o.anillo_power = 1);
    w.users[ui as usize].invent.anillo_eqp_obj_index = anillo;
    assert!(w.puede_lanzar(ui, h).unwrap());
    w.data.spells.spells[h as usize - 1].need_anillo = 0;

    // Cobro: 100 − 35 = 65 de maná, 100 − 10 = 90 de energía.
    w.users[ui as usize].invent.anillo_eqp_obj_index = 0;
    w.users[ui as usize].stats.min_man = 100;
    w.users[ui as usize].flags.target_npc = ni;
    w.handle_hechizo_npc(ui, h).unwrap();
    assert_eq!(w.users[ui as usize].stats.min_man, 65);
    assert_eq!(w.users[ui as usize].stats.min_sta, 90);
    // Druida con la flauta y mimetismo: CInt(100 − 17.5) = CInt(82.5) = 82 (bancario).
    w.users[ui as usize].invent.anillo_eqp_obj_index = 208;
    w.users[ui as usize].stats.min_man = 100;
    w.users[ui as usize].flags.target_npc = ni;
    w.handle_hechizo_npc(ui, h).unwrap();
    assert_eq!(w.users[ui as usize].stats.min_man, 82);
}

// ------------------------------------------------------------------ niveles y PvP

/// `CheckUserLevel` (Modulo_UsUaRiOs.bas:385-572) con Balance.dat del VB6: vida
/// `Promedio = ModVida − (21 − Con) * 0.5` con la distribución, golpe, energía y maná por clase,
/// `ELU * 1.4` hasta nivel 14.
#[test]
fn subida_de_nivel_por_clase() {
    let mut w = mundo();
    let (p, q) = lugar(&w);
    let g = pj(&mut w, 1, class::GUERRERO, p);
    {
        let u = &mut w.users[g as usize];
        u.stats.elu = 300;
        u.stats.exp = 300.0;
        u.stats.max_hp = 30;
        u.stats.max_sta = 40;
        u.stats.max_man = 0;
        u.stats.min_hit = 1;
        u.stats.max_hit = 2;
        u.stats.user_atributos[4] = 18;
    }
    // Guerrero: ModVida (Balance.dat) − (21 − 18) * 0.5. aux = RandomNumber(0, 100) <= 25 ⇒
    // la primera franja (⚠ DistVida(1) usa DistribucionSemienteraVida(1), :445).
    let mv = w.data.balance.mod_vida[class::GUERRERO as usize - 1];
    let prom = mv - 1.5;
    w.rng = semilla(0, 0, 100, 10);
    w.check_user_level(g);
    let u = &w.users[g as usize];
    let esperado = if prom - prom.floor() == 0.5 {
        cint(prom + 1.5).unwrap()
    } else {
        cint(prom + 2.0).unwrap()
    };
    assert_eq!(u.stats.elv, 2);
    assert_eq!(u.stats.max_hp, 30 + esperado);
    assert_eq!(u.stats.min_hp, u.stats.max_hp);
    // Golpe +3 (nivel ≤ 35), energía +15 (AumentoSTDef), maná 0, ELU CLng(300 * 1.4) = 420.
    assert_eq!((u.stats.min_hit, u.stats.max_hit), (4, 5));
    assert_eq!(u.stats.max_sta, 55);
    assert_eq!(u.stats.max_man, 0);
    assert_eq!(u.stats.elu, 420);
    assert_eq!(u.stats.skill_pts, 10);

    // Mago Int 18: maná + CInt(2.7 * 18) = CInt(48.6) = 49; golpe + 1; energía + 14.
    let m = pj(&mut w, 2, class::MAGO, q);
    {
        let u = &mut w.users[m as usize];
        u.stats.elu = 300;
        u.stats.exp = 300.0;
        u.stats.max_man = 54;
        u.stats.max_sta = 40;
        u.stats.min_hit = 1;
        u.stats.max_hit = 2;
    }
    w.check_user_level(m);
    let u = &w.users[m as usize];
    assert_eq!(u.stats.max_man, 54 + 49);
    assert_eq!((u.stats.min_hit, u.stats.max_hit), (2, 3));
    assert_eq!(u.stats.max_sta, 54);
    // Tabla de aumentos (Modulo_UsUaRiOs.bas:465-540).
    use ao_game::niveles::aumentos_clase;
    assert_eq!(aumentos_clase(class::PALADIN as i32, 36, 18).unwrap(), (1, 18, 15));
    assert_eq!(aumentos_clase(class::DRUIDA as i32, 10, 18).unwrap(), (2, 40, 15)); // 39.6
    assert_eq!(aumentos_clase(class::ASESINO as i32, 10, 18).unwrap(), (3, 17, 15)); // 17.1
    assert_eq!(aumentos_clase(class::NIGROMANTE as i32, 10, 18).unwrap(), (2, 43, 15)); // 43.2
    assert_eq!(aumentos_clase(class::LADRON as i32, 10, 18).unwrap(), (1, 0, 18));
    assert_eq!(aumentos_clase(class::GLADIADOR as i32, 40, 18).unwrap(), (2, 0, 15));
}

/// `ActStats` (Modulo_UsUaRiOs.bas:38-50): matar a un usuario da `CInt(ELV) * 2` de experiencia.
#[test]
fn experiencia_por_matar_a_un_usuario() {
    let mut w = mundo();
    let (p, q) = lugar(&w);
    let a = pj(&mut w, 1, class::GUERRERO, p);
    let v = pj(&mut w, 2, class::GUERRERO, q);
    w.users[v as usize].stats.elv = 33;
    w.act_stats(v, a);
    assert_eq!(w.users[a as usize].stats.exp, 66.0);
}

/// Disparo con arco (Protocol.bas:2393-2497, `HandleWorkLeftClick`): 1-10 de energía, golpe y
/// una flecha menos *después* del golpe; con la última flecha la munición queda desequipada.
#[test]
fn disparo_gasta_una_flecha_y_energia() {
    use ao_protocol::{ByteQueue, ClientPacket};
    let mut w = mundo();
    let (p, q) = lugar(&w);
    let a = pj(&mut w, 1, class::CAZADOR, p);
    let v = pj(&mut w, 2, class::GUERRERO, q);
    let arco = objeto(&mut w, ot::OT_WEAPON, |o| {
        o.proyectil = 1;
        o.municion = 1;
        o.min_hit = 1;
        o.max_hit = 1;
    });
    let flecha = objeto(&mut w, ot::OT_FLECHAS, |o| {
        o.min_hit = 1;
        o.max_hit = 1;
    });
    {
        let inv = &mut w.users[a as usize].invent;
        inv.object[0].obj_index = arco;
        inv.object[0].amount = 1;
        inv.object[0].equipped = 1;
        inv.weapon_eqp_obj_index = arco;
        inv.weapon_eqp_slot = 1;
        inv.object[1].obj_index = flecha;
        inv.object[1].amount = 2;
        inv.object[1].equipped = 1;
        inv.municion_eqp_obj_index = flecha;
        inv.municion_eqp_slot = 2;
        inv.nro_items = 2;
    }
    let tirar = |w: &mut World| {
        let mut b = ByteQueue::with_capacity(64);
        ClientPacket::WorkLeftClick {
            x: q.x as u8,
            y: q.y as u8,
            skill: skill::PROYECTILES,
        }
        .encode(&mut b)
        .unwrap();
        w.data(1, b.as_slice());
    };
    let sta = w.users[a as usize].stats.min_sta;
    let mut r = w.rng.clone();
    let gasto = r.random_number(1, 10) as i16;
    tirar(&mut w);
    let u = &w.users[a as usize];
    assert_eq!(u.stats.min_sta, sta - gasto);
    assert_eq!(u.invent.object[1].amount, 1);
    assert_eq!(u.invent.municion_eqp_slot, 2);
    let _ = v;
    // Segundo disparo (pasado el intervalo del arco): se termina y se desequipa.
    w.users[a as usize].counters.timer_puede_usar_arco = 0;
    w.users[a as usize].counters.timer_puede_atacar = 0;
    w.users[a as usize].counters.timer_lanzar_spell = 0;
    tirar(&mut w);
    let u = &w.users[a as usize];
    assert_eq!(u.invent.object[1].amount, 0);
    assert_eq!(u.invent.municion_eqp_slot, 0);
    assert_eq!(u.invent.municion_eqp_obj_index, 0);
}

/// Los porcentajes de nivel usan `Porcentaje` (Matematicas.bas:32-33): `(Total * Porc) / 100`
/// asignado a Long ⇒ redondeo bancario.
#[test]
fn porcentaje_bancario() {
    use ao_game::hechizos::dano_mas_nivel;
    // 25 * 2 / 100 = 0.5 → 0; 15 * 30 / 100 = 4.5 → 4; 25 * 30 / 100 = 7.5 → 8.
    assert_eq!(dano_mas_nivel(25, 2, 1).unwrap(), 25);
    assert_eq!(dano_mas_nivel(15, 3, 10).unwrap(), 19);
    assert_eq!(dano_mas_nivel(25, 3, 10).unwrap(), 33);
    assert_eq!(clng(2.5).unwrap(), 2);
}

// ------------------------------------------------------------------ armas cazadoras (D-440)

/// D-440 (`[compat] armas_contra_familias`, `ao-game/src/combate.rs::calcular_dano` y
/// `dano_contra_familia`): un arma con `MataFamilia=` multiplica el resultado de `CalcularDaño`
/// por `MultiplicadorFamilia / 100` contra los NPCs de esa familia (`Familia=` en NPCs.dat); a
/// los demás (y a los usuarios) les pega su golpe común. La Espada Mata Dragones (402) deja la
/// regla del VB6 (1 de daño a todo lo que no es `NpcType=6`) y pasa a ser una de ellas.
#[test]
fn arma_cazadora_contra_su_familia() {
    use ao_data::consts::familia;
    let mut w = mundo();
    w.opts.armas_contra_familias = true;
    let (p, q) = lugar(&w);
    let ui = pj(&mut w, 1, class::GUERRERO, p);
    let ni = criatura(&mut w, q);
    let hacha = objeto(&mut w, ot::OT_WEAPON, |o| {
        o.min_hit = 20;
        o.max_hit = 20;
        o.mata_familia = familia::GIGANTE;
        o.multiplicador_familia = 250;
    });
    equipar_arma(&mut w, ui, hacha);
    {
        let u = &mut w.users[ui as usize];
        u.stats.user_atributos[0] = 20;
        u.stats.min_hit = 5;
        u.stats.max_hit = 5;
    }
    // Sin familia: (3·20 + 20/5·5 + 5) · 1.1 (ModClase Guerrero, DañoArmas) = 85 · 1.1 = 93.5
    // → 94 (como en `espada_mata_dragones`, el Single redondea para arriba).
    assert_eq!(w.calcular_dano(ui, ni).unwrap(), 94);
    // Otra familia: igual.
    w.npcs[ni as usize].familia = familia::DRAGON;
    assert_eq!(w.calcular_dano(ui, ni).unwrap(), 94);
    // Su familia: 94 · 250 / 100 = 235.
    w.npcs[ni as usize].familia = familia::GIGANTE;
    assert_eq!(w.calcular_dano(ui, ni).unwrap(), 235);
    // Contra usuarios no hay familia.
    assert_eq!(w.calcular_dano(ui, 0).unwrap(), 94);
    // Sin la opción, el golpe común aun contra su familia.
    w.opts.armas_contra_familias = false;
    assert_eq!(w.calcular_dano(ui, ni).unwrap(), 94);
    // Sin MultiplicadorFamilia vale 100 (no cambia nada).
    w.opts.armas_contra_familias = true;
    w.data.objs.objs[hacha as usize - 1].multiplicador_familia = 0;
    assert_eq!(w.calcular_dano(ui, ni).unwrap(), 94);
}

/// D-440: con la opción, la Espada Mata Dragones (402) pega su golpe a todo (no 1) y multiplica
/// contra los NPCs con `Familia=Dragon`, no contra `NpcType=6` (Hechicero de Fuego, Hombre lobo…
/// son `NpcType=6` en NPCs.dat y no son dragones).
#[test]
fn la_mata_dragones_con_la_opcion() {
    use ao_data::consts::familia;
    let mut w = mundo();
    w.opts.armas_contra_familias = true;
    let (p, q) = lugar(&w);
    let ui = pj(&mut w, 1, class::GUERRERO, p);
    let ni = criatura(&mut w, q);
    {
        let o = &mut w.data.objs.objs[401];
        o.obj_type = ot::OT_WEAPON;
        o.proyectil = 0;
        o.min_hit = 30;
        o.max_hit = 30;
        o.mata_familia = familia::DRAGON;
        o.multiplicador_familia = 300;
    }
    equipar_arma(&mut w, ui, 402);
    {
        let u = &mut w.users[ui as usize];
        u.stats.user_atributos[0] = 20;
        u.stats.min_hit = 5;
        u.stats.max_hit = 5;
    }
    // (90 + 30/5·5 + 5) · 1.1 = 137.5 → 138, a un NPC cualquiera y a un usuario.
    assert_eq!(w.calcular_dano(ui, ni).unwrap(), 138);
    assert_eq!(w.calcular_dano(ui, 0).unwrap(), 138);
    // NpcType=6 sin Familia=Dragon: 138 (antes de la opción sería el golpe del dragón).
    w.npcs[ni as usize].npc_type = ao_data::consts::npc_type::DRAGON as i32;
    assert_eq!(w.calcular_dano(ui, ni).unwrap(), 138);
    // Familia=Dragon: 138 · 3 = 414.
    w.npcs[ni as usize].familia = familia::DRAGON;
    assert_eq!(w.calcular_dano(ui, ni).unwrap(), 414);
}

/// D-440: báculo cazador. `HechizoPropNPC` (como en `dano_magico_contra_npc`) y, después del
/// bonus del báculo y del laúd, `× MultiplicadorFamilia / 100` contra su familia; la DEFm se
/// resta después.
#[test]
fn baculo_cazador_contra_su_familia() {
    use ao_data::consts::familia;
    let mut w = mundo();
    w.opts.armas_contra_familias = true;
    let (p, q) = lugar(&w);
    let ui = pj(&mut w, 1, class::MAGO, p);
    let ni = criatura(&mut w, q);
    w.users[ui as usize].stats.elv = 20;
    let h = hechizo(&mut w, ui, |h| {
        h.tipo = 1;
        h.sube_h_p = 2;
        h.min_h_p = 50;
        h.max_h_p = 50;
    });
    let baculo = objeto(&mut w, ot::OT_WEAPON, |o| {
        o.staff_damage_bonus = 10;
        o.mata_familia = familia::NO_MUERTO;
        o.multiplicador_familia = 150;
    });
    equipar_arma(&mut w, ui, baculo);
    let mut b = false;
    // 50 + Porcentaje(50, 60) = 80; + 10 del báculo = 90 contra un NPC de otra familia.
    w.hechizo_prop_npc(h, ni, ui, &mut b).unwrap();
    assert_eq!(w.npcs[ni as usize].stats.min_hp, 10_000 - 90);
    // No muerto: 90 · 150 / 100 = 135; con DEFm 5 ⇒ 130.
    w.npcs[ni as usize].familia = familia::NO_MUERTO;
    w.npcs[ni as usize].stats.def_m = 5;
    w.hechizo_prop_npc(h, ni, ui, &mut b).unwrap();
    assert_eq!(w.npcs[ni as usize].stats.min_hp, 9910 - 130);
    // Sin la opción: 90 − 5 = 85.
    w.opts.armas_contra_familias = false;
    w.hechizo_prop_npc(h, ni, ui, &mut b).unwrap();
    assert_eq!(w.npcs[ni as usize].stats.min_hp, 9780 - 85);
}

// ------------------------------------------------------------------ D-450: nivel máximo 60

/// D-450: la curva de experiencia sigue con el × 1,25 de los niveles 41–49 hasta el 60; sin la
/// opción el 50 es el tope (ELU 0) como en el VB6.
#[test]
fn nivel_60_curva_de_experiencia() {
    use ao_game::niveles::{elu_de_nivel, nuevo_elu, MAXEXP_60, NIVEL_MAXIMO_60};
    let mut antes = 0;
    for n in 1..NIVEL_MAXIMO_60 {
        let e = elu_de_nivel(n, NIVEL_MAXIMO_60);
        assert!(e > antes, "nivel {n}: {e} <= {antes}");
        assert!((e as f64) < MAXEXP_60, "nivel {n}: {e}");
        antes = e;
    }
    assert_eq!(elu_de_nivel(NIVEL_MAXIMO_60, NIVEL_MAXIMO_60), 0);
    // Del 1 al 49 igual que el VB6; el del 50 pasa a ser el 50 → 51.
    for n in 1..50 {
        assert_eq!(elu_de_nivel(n, 50), elu_de_nivel(n, NIVEL_MAXIMO_60));
    }
    assert_eq!(elu_de_nivel(50, 50), 0);
    let e50 = elu_de_nivel(50, NIVEL_MAXIMO_60);
    assert_eq!(e50, clng(elu_de_nivel(49, 60) as f64 * 1.25).unwrap());
    assert_eq!(nuevo_elu(51, e50, 60).unwrap(), (clng(e50 as f64 * 1.25).unwrap(), false));
    assert_eq!(nuevo_elu(60, 1_000_000, 60).unwrap(), (0, true));
    assert_eq!((e50, elu_de_nivel(59, 60)), (158_516_289, 1_181_038_382));
}

/// D-450: subir del 50 al 51 (y hasta el 60) no da vida, maná, energía, golpe ni skillpoints;
/// el tope de skills sigue en 100 y las fórmulas cuentan el nivel como 50.
#[test]
fn nivel_60_subir_del_50_no_da_nada() {
    use ao_game::niveles::elu_de_nivel;
    let mut w = mundo();
    let (p, _) = lugar(&w);
    let g = pj(&mut w, 1, class::GUERRERO, p);
    // Sin la opción (VB6): en el 50 la experiencia no sube de nivel.
    {
        let st = &mut w.users[g as usize].stats;
        st.elv = 50;
        st.elu = 0;
        st.exp = 5_000_000.0;
    }
    assert_eq!(w.nivel_maximo(), 50);
    w.check_user_level(g);
    assert_eq!((w.users[g as usize].stats.elv, w.users[g as usize].stats.elu), (50, 0));

    w.opts.nivel_maximo_60 = true;
    assert_eq!(w.nivel_maximo(), 60);
    // Un 50 de antes (ELU 0) no sube de golpe: toma el ELU del 50.
    w.check_user_level(g);
    let st = w.users[g as usize].stats.clone();
    assert_eq!((st.elv, st.elu, st.exp), (50, elu_de_nivel(50, 60), 0.0));
    let foto = |w: &World| {
        let s = &w.users[g as usize].stats;
        (s.max_hp, s.max_man, s.max_sta, s.min_hit, s.max_hit, s.skill_pts)
    };
    let antes = foto(&w);
    for n in 51..=60u8 {
        let elu = w.users[g as usize].stats.elu;
        w.users[g as usize].stats.exp = elu as f64;
        w.check_user_level(g);
        assert_eq!(w.users[g as usize].stats.elv, n);
        assert_eq!(foto(&w), antes, "nivel {n}");
        assert_eq!(w.users[g as usize].stats.elu, elu_de_nivel(n, 60));
        assert_eq!(w.nivel_formulas(g), 50);
    }
    // En el 60 no se sube más.
    w.users[g as usize].stats.exp = 1_500_000_000.0;
    w.check_user_level(g);
    let st = &w.users[g as usize].stats;
    assert_eq!((st.elv, st.elu, st.exp), (60, 0, 0.0));
    // Tope de skills: el de nivel 50 (100).
    assert_eq!(ao_data::consts::level_skill(50), 100);
    w.users[g as usize].stats.user_skills[skill::TACTICAS as usize - 1] = 100;
    for _ in 0..200 {
        w.subir_skill(g, skill::TACTICAS).unwrap();
    }
    assert_eq!(w.users[g as usize].stats.user_skills[skill::TACTICAS as usize - 1], 100);
    // Evasión y ataque como un 50.
    let ev60 = w.user_poder_evasion(g).unwrap();
    w.users[g as usize].stats.elv = 50;
    assert_eq!(w.user_poder_evasion(g).unwrap(), ev60);

    // Del 49 al 51 de una vez: los 5 skillpoints del 49 → 50 y nada más.
    {
        let st = &mut w.users[g as usize].stats;
        st.elv = 49;
        st.elu = elu_de_nivel(49, 60);
        st.exp = (elu_de_nivel(49, 60) + elu_de_nivel(50, 60)) as f64;
        st.skill_pts = 0;
    }
    w.rng = semilla(0, 0, 100, 10);
    w.check_user_level(g);
    let st = &w.users[g as usize].stats;
    assert_eq!((st.elv, st.skill_pts, st.exp), (51, 5, 0.0));
}

/// D-450: ventaja en PvP del de más nivel por encima del 50: +1 % de daño hecho y −1 % de daño
/// recibido por nivel de diferencia (sólo los niveles arriba del 50), tope 10 %.
#[test]
fn nivel_60_ventaja_pvp() {
    use ao_game::niveles::{dano_con_ventaja_nivel as d, ventaja_nivel_pct as v};
    assert_eq!(v(55, 50, 1, 10), 5);
    assert_eq!(v(60, 45, 1, 10), 10);
    assert_eq!(v(50, 50, 1, 10), 0);
    assert_eq!(v(50, 30, 1, 10), 0);
    assert_eq!(v(52, 51, 1, 10), 1);
    assert_eq!(v(60, 50, 2, 10), 10);
    assert_eq!(v(50, 55, 1, 10), 0);
    assert_eq!(d(100, 55, 50, 1, 10), 105);
    assert_eq!(d(100, 60, 45, 1, 10), 110);
    assert_eq!(d(100, 45, 60, 1, 10), 90);
    assert_eq!(d(100, 50, 50, 1, 10), 100);
    assert_eq!(d(1, 45, 60, 1, 10), 1);
    assert_eq!(d(0, 60, 45, 1, 10), 0);

    // Cuerpo a cuerpo: el golpe de 39 en la cabeza (ver `dano_entre_usuarios_...`).
    let mut w = mundo();
    let (p, q) = lugar(&w);
    let a = pj(&mut w, 1, class::GUERRERO, p);
    let vi = pj(&mut w, 2, class::GUERRERO, q);
    let arma = objeto(&mut w, ot::OT_WEAPON, |o| {
        o.min_hit = 10;
        o.max_hit = 10;
    });
    equipar_arma(&mut w, a, arma);
    {
        let u = &mut w.users[a as usize];
        u.stats.user_atributos[0] = 15;
        u.stats.min_hit = 5;
        u.stats.max_hit = 5;
    }
    let golpe = |w: &mut World, na: u8, nv: u8| {
        w.users[a as usize].stats.elv = na;
        w.users[vi as usize].stats.elv = nv;
        w.users[vi as usize].stats.min_hp = 500;
        w.rng = semilla(2, 1, 6, 1);
        w.user_dano_user(a, vi).unwrap();
        500 - hp(w, vi)
    };
    // Sin la opción (VB6) el nivel no cambia nada.
    assert_eq!(golpe(&mut w, 55, 50), 39);
    w.opts.nivel_maximo_60 = true;
    assert_eq!(golpe(&mut w, 50, 50), 39);
    assert_eq!(golpe(&mut w, 55, 50), 41); // 40,95
    assert_eq!(golpe(&mut w, 60, 45), 43); // 42,9
    assert_eq!(golpe(&mut w, 45, 60), 35); // 35,1
    assert_eq!(golpe(&mut w, 49, 30), 39);
    // Configurable: 2 % por nivel, tope 6 %.
    w.opts.ventaja_nivel_pct = 2;
    w.opts.ventaja_nivel_tope = 6;
    assert_eq!(golpe(&mut w, 55, 50), 41); // 41,34
    w.opts.ventaja_nivel_pct = 1;
    w.opts.ventaja_nivel_tope = 10;

    // Contra una criatura no hay ventaja: un 60 pega lo mismo que un 50.
    let q2 = (1..20)
        .flat_map(|d| [WorldPos { y: p.y - d, ..p }, WorldPos { y: p.y + d, x: p.x - 1, ..p }])
        .find(|t| t.y >= 1 && w.legal_pos(t.map, t.x, t.y, false, true).unwrap())
        .unwrap();
    let ni = criatura(&mut w, q2);
    w.users[a as usize].stats.elv = 50;
    w.user_dano_npc(a, ni).unwrap();
    let d50 = 10_000 - w.npcs[ni as usize].stats.min_hp;
    w.users[a as usize].stats.elv = 60;
    w.user_dano_npc(a, ni).unwrap();
    let d60 = 10_000 - d50 - w.npcs[ni as usize].stats.min_hp;
    assert_eq!((d50, d60), (39, 39));

    // Hechizo: mago 55 (cuenta como 50: 40 + 100 % = 80; sin báculo × 0,7 = 56) contra un 50:
    // 56 × 1,05 = 58,8 → 59.
    let m = pj(&mut w, 3, class::MAGO, q);
    w.users[m as usize].stats.elv = 55;
    w.users[m as usize].flags.target_user = vi;
    w.users[vi as usize].stats.elv = 50;
    w.users[vi as usize].stats.min_hp = 500;
    hechizo(&mut w, m, |h| {
        h.tipo = 1;
        h.sube_h_p = 2;
        h.min_h_p = 40;
        h.max_h_p = 40;
        h.staff_affected = true;
    });
    let mut b = false;
    w.hechizo_prop_usuario(m, &mut b).unwrap();
    assert!(b);
    assert_eq!(500 - hp(&w, vi), 59);
}

//! Paso 2.1 del plan de combate (docs-migracion/PLAN-COMBATE.md, D-340..D-343): errores (no
//! balance) que mostraron la auditoría de fórmulas (D-310) y la matriz de enfrentamientos
//! (D-320), sobre los datos reales con `datos-editados/` encima (como se despliega).

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use ao_data::consts::{class, obj_type as ot, skill, NUMCLASES};
use ao_game::world::{NetCmd, World};
use ao_protocol::{ByteQueue, ClientPacket, Reader, ServerPacket};
use ao_server::config::Config;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// `Servidor/` (sin `Codigo/`) con `datos-editados/` encima, con enlaces simbólicos.
fn datos_combinados() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dst =
            std::env::temp_dir().join(format!("coverao-errores-combate-datos-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dst);
        fn enlazar(src: &Path, dst: &Path, reemplazar: bool) {
            std::fs::create_dir_all(dst).unwrap();
            for e in std::fs::read_dir(src).unwrap() {
                let e = e.unwrap();
                let nombre = e.file_name();
                let n = nombre.to_string_lossy().to_string();
                if !reemplazar && n == "Codigo" {
                    continue;
                }
                let p = e.path();
                if p.is_dir() {
                    let destino = std::fs::read_dir(dst)
                        .unwrap()
                        .filter_map(|x| x.ok())
                        .find(|x| x.file_name().to_string_lossy().eq_ignore_ascii_case(&n))
                        .map(|x| x.path())
                        .unwrap_or_else(|| dst.join(&nombre));
                    enlazar(&p, &destino, reemplazar);
                } else {
                    if reemplazar {
                        for x in std::fs::read_dir(dst).unwrap().filter_map(|x| x.ok()) {
                            if x.file_name().to_string_lossy().eq_ignore_ascii_case(&n) {
                                std::fs::remove_file(x.path()).unwrap();
                            }
                        }
                    }
                    std::os::unix::fs::symlink(&p, dst.join(&nombre)).unwrap();
                }
            }
        }
        enlazar(&raiz().join("Servidor"), &dst, false);
        enlazar(&raiz().join("datos-editados"), &dst, true);
        dst
    })
}

struct Srv {
    w: World,
    save: PathBuf,
    cerradas: Vec<i32>,
}

impl Drop for Srv {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.save);
    }
}

/// Las opciones de este paso apagadas (comportamiento del VB6).
const VB6: &str = "errores_combate = false\nusar_sin_expulsar = false\n";

impl Srv {
    fn nuevo(compat: &str) -> Srv {
        use std::sync::atomic::{AtomicU32, Ordering};
        static N: AtomicU32 = AtomicU32::new(0);
        let n = N.fetch_add(1, Ordering::SeqCst);
        let save =
            std::env::temp_dir().join(format!("coverao-errores-combate-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&save);
        let toml = format!(
            "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n[compat]\nlimite_conexiones_ip = false\ncliente_sin_hogar = false\ncorregir_overflow_criminal = true\nguardias_defensores = false\n{compat}\n",
            datos_combinados(),
            save
        );
        let cfg = Config::from_toml(&toml).unwrap();
        let w = ao_server::build_world(&cfg).unwrap();
        assert!(w.data.load_errors.is_empty(), "{:#?}", w.data.load_errors);
        Srv {
            w,
            save,
            cerradas: Vec::new(),
        }
    }

    /// Mensajes de consola que recibió la conexión `conn` (y anota las conexiones cerradas).
    fn drain(&mut self, conn: i32) -> Vec<String> {
        let mut out = Vec::new();
        for i in 1..=self.w.last_user {
            self.w.flush_buffer(i);
        }
        for c in self.w.take_outbox() {
            match c {
                NetCmd::Send(k, b) if k == conn => {
                    let mut r = Reader::new(&b);
                    while let Ok(Some(p)) = ServerPacket::decode(&mut r) {
                        match p {
                            ServerPacket::ConsoleMsg { chat, .. } => out.push(chat),
                            ServerPacket::ErrorMsg { message } => {
                                out.push(format!("ERROR: {message}"))
                            }
                            _ => {}
                        }
                    }
                }
                NetCmd::Close(k) => {
                    self.cerradas.push(k);
                    self.w.closed(k);
                }
                _ => {}
            }
        }
        out
    }

    fn enviar(&mut self, conn: i32, p: &ClientPacket) -> Vec<String> {
        let mut q = ByteQueue::with_capacity(usize::MAX);
        p.encode(&mut q).unwrap();
        self.w.data(conn, q.as_slice());
        self.drain(conn)
    }

    /// Personaje recién creado (nivel 1, skills en 0) de clase `clase` en la conexión `2 * k`.
    fn nuevo_pj(&mut self, k: i32, nombre: &str, clase: u8) -> (i32, i16) {
        let cuenta = format!("cta{k}");
        let (c1, c2) = (2 * k - 1, 2 * k);
        self.w.accept(c1, &format!("10.9.0.{c1}"));
        self.drain(c1);
        self.enviar(
            c1,
            &ClientPacket::CreateNewAccount {
                user_name: cuenta.clone(),
                user_password: "clave".into(),
                user_email: format!("{cuenta}@example.com"),
                user_answer: "r".into(),
                user_question: 1,
            },
        );
        self.w.accept(c2, &format!("10.9.0.{c2}"));
        self.drain(c2);
        self.enviar(
            c2,
            &ClientPacket::ConnectAccount {
                user_name: cuenta.clone(),
                user_password: "clave".into(),
            },
        );
        self.enviar(
            c2,
            &ClientPacket::LoginNewChar {
                user_name: nombre.into(),
                account: cuenta,
                race: 1,
                gender: 1,
                class: clase,
                skills: [0u8; 27],
                homeland: 1,
                fuerza: 18,
                agilidad: 18,
                carisma: 6,
                constitucion: 10,
                inteligencia: 18,
                cabeza: 1,
            },
        );
        let ui = self.w.sock_slots[&c2];
        self.drain(c2);
        (c2, ui)
    }

    /// Personaje nuevo de clase `clase` y nivel 30 en la conexión `2 * k`.
    fn pj(&mut self, k: i32, nombre: &str, clase: u8) -> (i32, i16) {
        let (c2, ui) = self.nuevo_pj(k, nombre, clase);
        while self.w.users[ui as usize].stats.elv < 30 {
            let st = &mut self.w.users[ui as usize].stats;
            st.exp = st.elu as f64;
            self.w.check_user_level(ui);
        }
        let u = &mut self.w.users[ui as usize];
        u.stats.min_hp = u.stats.max_hp;
        u.stats.max_man = 5000;
        u.stats.min_man = 5000;
        u.stats.min_sta = u.stats.max_sta;
        u.stats.user_skills[(ao_data::consts::skill::MAGIA - 1) as usize] = 100;
        u.flags.modo_combate = true;
        self.drain(c2);
        (c2, ui)
    }






}

fn dice(v: &[String], texto: &str) -> bool {
    v.iter().any(|m| m.contains(texto))
}


impl Srv {
    /// Casilla del inventario de `ui` con el objeto `oi`.
    fn casilla(&self, ui: i16, oi: i16) -> u8 {
        let inv = &self.w.users[ui as usize].invent;
        (1..=25u8)
            .find(|&s| inv.object[(s - 1) as usize].obj_index == oi)
            .unwrap_or_else(|| panic!("no tiene el objeto {oi}"))
    }

    fn dar(&mut self, ui: i16, oi: i16, cant: i16) -> u8 {
        assert!(self.w.meter_item_en_inventario(
            ui,
            ao_game::inv::Obj {
                obj_index: oi,
                amount: cant
            }
        ));
        self.casilla(ui, oi)
    }
}

// ------------------------------------------------------------------ datos

/// `Balance.dat`: Mercenario y Sastre no tenían ninguna entrada (todos sus modificadores en 0:
/// daño físico, evasión y vida por nivel 0), Nigromante no tenía `MODDAÑOWRESTLING` y
/// Carpintero tenía `MODEVASION=10`. Ahora toda clase tiene todos los modificadores.
#[test]
fn balance_completo_para_todas_las_clases() {
    let s = Srv::nuevo("");
    let b = &s.w.data.balance;
    for c in 1..=NUMCLASES {
        let m = b.mod_clase(c);
        let nombre = ao_data::consts::LISTA_CLASES[c as usize - 1];
        for (k, v) in [
            ("evasión", m.evasion),
            ("ataque armas", m.ataque_armas),
            ("ataque proyectiles", m.ataque_proyectiles),
            ("daño armas", m.dano_armas),
            ("daño proyectiles", m.dano_proyectiles),
            ("daño sin armas", m.dano_wrestling),
            ("escudo", m.escudo),
            ("vida", b.mod_vida[c as usize - 1]),
        ] {
            assert!(v > 0.0 && v <= 10.0, "{nombre}: {k} = {v}");
        }
        assert!(m.evasion <= 1.0, "{nombre}: evasión {}", m.evasion);
    }
    let merc = b.mod_clase(class::MERCENARIO);
    assert_eq!((merc.dano_armas, merc.evasion, merc.ataque_armas), (0.85, 0.6, 0.8));
    assert_eq!(b.mod_vida[class::MERCENARIO as usize - 1], 9.5);
    let sastre = b.mod_clase(class::SASTRE);
    assert_eq!((sastre.dano_armas, sastre.evasion), (0.8, 1.0));
    assert_eq!(b.mod_clase(class::NIGROMANTE).dano_wrestling, 0.4);
    assert_eq!(b.mod_clase(class::CARPINTERO).evasion, 1.0);
}

/// Un Mercenario con su daga pega (antes `ModClase` 0 ⇒ todo golpe 0).
#[test]
fn el_mercenario_hace_dano() {
    let mut s = Srv::nuevo("");
    let (_c, a) = s.pj(1, "Mercenario", class::MERCENARIO);
    assert!(s.w.users[a as usize].invent.weapon_eqp_obj_index > 0);
    let max = (0..30).map(|_| s.w.calcular_dano(a, 0).unwrap()).max().unwrap();
    assert!(max > 0, "daño máximo {max}");
    // Vida de nivel 30 como un Paladín (ModVida 9.5), no los 49 HP de antes.
    assert!(s.w.users[a as usize].stats.max_hp > 150, "{}", s.w.users[a as usize].stats.max_hp);
}

/// `Hechizos.dat`: ningún par mínimo/máximo al revés (Proyectil Mágico 30/10 y Apocalipsis
/// 85/80 hacían daño fuera de rango con `RandomNumber(30, 10)`).
#[test]
fn hechizos_sin_minimos_mayores_que_maximos() {
    let s = Srv::nuevo("");
    for (i, h) in s.w.data.spells.spells.iter().enumerate() {
        for (k, a, b) in [
            ("HP", h.min_h_p, h.max_h_p),
            ("Sta", h.min_sta, h.max_sta),
            ("Ham", h.min_ham, h.max_ham),
            ("Sed", h.min_sed, h.max_sed),
            ("Agilidad", h.min_agilidad, h.max_agilidad),
            ("Fuerza", h.min_fuerza, h.max_fuerza),
            ("Carisma", h.min_carisma, h.max_carisma),
        ] {
            assert!(a <= b, "hechizo {} {}: Min{k}={a} > Max{k}={b}", i + 1, h.nombre);
        }
    }
    // D-360 (AUDITORIA-HECHIZOS.md) lo bajó a 2-7 después.
    let p = s.w.data.spells.get(2).unwrap();
    assert_eq!((p.min_h_p, p.max_h_p), (2, 7));
    let a = s.w.data.spells.get(25).unwrap();
    assert_eq!((a.min_h_p, a.max_h_p), (80, 85));
}

/// Túnica de Nigromante (1089): nivel 22 (30 desde D-371, PLAN-EQUIPAMIENTO.md) y las clases de V0.9 (Clérigo, Mago, Bardo, Druida,
/// Sastre y Nigromante). Se vendía sin requisitos y todos la vestían desde nivel 1; sin ella
/// pasaban a la de Clérigo, con el mismo error.
#[test]
fn tunica_de_nigromante_con_requisitos_de_v09() {
    let mut s = Srv::nuevo("");
    assert_eq!(s.w.obj(1089).unwrap().min_elv, 30);
    let (cg, g) = s.pj(1, "Guerrero", class::GUERRERO);
    let (cm, m) = s.pj(2, "Mago", class::MAGO);
    let (cn, n) = s.nuevo_pj(3, "Novato", class::MAGO);
    // Las demás túnicas de clase de magia tenían el mismo error (requisitos de V0.9). Niveles
    // de la curva de PLAN-EQUIPAMIENTO.md (D-370/D-371, escalera de D-413).
    for (oi, nivel) in [
        (1089, 30),
        (357, 40),
        (1210, 40),
        (1231, 35),
        (45, 20),
        (196, 6),
        (238, 1),
        (239, 12),
        (381, 6),
        (491, 25),
        (524, 30),
        (525, 6),
        (526, 6),
        (528, 16),
        (1226, 16),
        (1363, 25),
    ] {
        assert_eq!(s.w.obj(oi).unwrap().min_elv, nivel, "{oi}");
        for ui in [g, m, n] {
            assert_eq!(s.w.clase_puede_usar_item(ui, oi), ui != g, "{oi}");
        }
    }
    let sl = s.dar(g, 1089, 1);
    let v = s.enviar(cg, &ClientPacket::EquipItem { item_slot: sl });
    assert!(dice(&v, "no puede usar este objeto"), "{v:?}");
    let sl = s.dar(n, 1089, 1);
    let v = s.enviar(cn, &ClientPacket::EquipItem { item_slot: sl });
    assert!(dice(&v, "Debes ser nivel 30"), "{v:?}");
    let sl = s.dar(m, 1089, 1);
    s.enviar(cm, &ClientPacket::EquipItem { item_slot: sl });
    assert_eq!(s.w.users[m as usize].invent.armour_eqp_obj_index, 1089);
}

/// Los herreros de armaduras venden la versión para bajos de la Armadura de Asesino (369) y
/// de la Cota de Mallas (1022) al lado de la alta (237, 359), sin pasar de 25 objetos (D-441: 50,
/// con lo que vendía el Armero del Gremio y `[compat] tiendas_de_50`).
#[test]
fn herreros_venden_las_armaduras_para_bajos() {
    let s = Srv::nuevo("");
    let ini = s.w.data.npcs_dat.as_ref().unwrap();
    for npc in [38, 123, 56, 124, 19, 70, 26, 23, 149] {
        let sec = format!("NPC{npc}");
        let n: usize = ini.get_value(&sec, "NROITEMS").trim().parse().unwrap();
        assert!(n <= ao_data::consts::MAX_NPC_INVENTORY_SLOTS as usize, "{sec}: {n}");
        let objs: Vec<i16> = (1..=n)
            .map(|i| {
                let v = ini.get_value(&sec, &format!("Obj{i}"));
                v.split('-').next().unwrap().trim().parse().unwrap()
            })
            .collect();
        for (alto, bajo) in [(237, 369), (359, 1022)] {
            let i = objs.iter().position(|&o| o == alto).unwrap_or_else(|| panic!("{sec} sin {alto}"));
            assert_eq!(objs.get(i + 1), Some(&bajo), "{sec}: {objs:?}");
        }
        assert!(!objs.contains(&996), "{sec}: sigue el Escudo de Hierro +1");
    }
}

// ------------------------------------------------------------------ D-340 errores_combate

/// `UsuarioImpacto` contra un personaje nuevo con escudo (Defensa con escudos y Tácticas en
/// 0): en el VB6 el golpe fallado divide 0/0 (error 6) y se corta; con la opción se trata como
/// sin rechazo, igual que `NpcImpacto`.
#[test]
fn escudo_sin_skills_no_corta_el_golpe() {
    for (compat, corta) in [("", false), (VB6, true)] {
        let mut s = Srv::nuevo(compat);
        let (_ca, a) = s.nuevo_pj(1, "Atacante", class::GUERRERO);
        let (_cb, b) = s.nuevo_pj(2, "Escudado", class::GUERRERO);
        {
            let u = &mut s.w.users[b as usize];
            u.invent.escudo_eqp_obj_index = 128;
            u.stats.user_skills[(skill::TACTICAS - 1) as usize] = 0;
            u.stats.user_skills[(skill::DEFENSA_ESCUDOS - 1) as usize] = 0;
        }
        let errores = (0..300).filter(|_| s.w.usuario_impacto(a, b).is_err()).count();
        assert_eq!(errores > 0, corta, "{compat:?}: {errores} errores");
    }
}

/// El personaje nuevo no hereda el maná máximo del que usó el slot antes (un Paladín nacía
/// con el maná del Mago que se había desconectado de ese slot).
#[test]
fn personaje_nuevo_no_hereda_stats_del_slot() {
    // Sin `comienzo_con_mas`, que le pone 50 de maná al Paladín (D-618).
    for (compat, hereda) in [("", false), (VB6, true)] {
        let mut s = Srv::nuevo(&format!("{compat}\ncomienzo_con_mas = false\n"));
        let (cm, m) = s.nuevo_pj(1, "Magoviejo", class::MAGO);
        let mana = s.w.users[m as usize].stats.max_man;
        assert!(mana > 0);
        s.w.users[m as usize].stats.criminales_matados = 7;
        s.w.close_socket(m, true);
        s.drain(cm);
        let (_cp, p) = s.nuevo_pj(2, "Paladinuevo", class::PALADIN);
        assert_eq!(p, m, "otro slot: la prueba no sirve");
        let st = &s.w.users[p as usize].stats;
        let esperado = if hereda { (mana, 7) } else { (0, 0) };
        assert_eq!((st.max_man, st.criminales_matados), esperado, "{compat:?}");
    }
}

/// Aprender un hechizo con los 35 lugares llenos: el VB6 hace `UserHechizos(36)` (error 9) y
/// echa al jugador; con la opción avisa y no gasta el pergamino.
#[test]
fn hechizo_36_avisa_y_no_echa() {
    for (compat, echa) in [("", false), (VB6, true)] {
        let mut s = Srv::nuevo(compat);
        let (c, m) = s.pj(1, "Sabio", class::MAGO);
        for i in 0..35 {
            s.w.users[m as usize].stats.user_hechizos[i] = i as i16 + 1;
        }
        let perg = (1..=s.w.data.objs.num())
            .find(|&oi| {
                let o = s.w.obj(oi).unwrap();
                o.obj_type == ot::OT_PERGAMINOS
                    && o.hechizo_index > 35
                    && o.min_elv <= 30
                    && s.w.clase_puede_usar_item(m, oi)
            })
            .unwrap();
        let sl = s.dar(m, perg, 1);
        let v = s.enviar(c, &ClientPacket::UseItem { slot: sl });
        assert_eq!(s.cerradas.contains(&c), echa, "{compat:?}: {v:?}");
        if !echa {
            assert!(dice(&v, "No tenés espacio para más hechizos."), "{v:?}");
            assert_eq!(s.casilla(m, perg), sl);
            assert!(!s.w.users[m as usize].stats.user_hechizos.contains(&s.w.obj(perg).unwrap().hechizo_index));
        }
    }
}

// ------------------------------------------------------------------ D-341 usar_sin_expulsar

/// 25 usos de una poción en el mismo instante: el VB6 echa al 20.º adelantado ("posible
/// modificación de intervalos"). Con la opción, al cliente nuevo sólo se le ignoran; el
/// cliente VB6 sigue con la expulsión.
#[test]
fn usos_adelantados_no_echan_al_cliente_nuevo() {
    for (compat, nuevo, echa) in [("", true, false), ("", false, true), (VB6, true, true)] {
        let mut s = Srv::nuevo(compat);
        s.w.ticks = Box::new(|| 50_000_000);
        let (c, u) = s.nuevo_pj(1, "Bebedor", class::GUERRERO);
        s.w.users[u as usize].cliente_nuevo = nuevo;
        let sl = s.casilla(u, 38);
        let antes = s.w.users[u as usize].invent.object[(sl - 1) as usize].amount;
        for _ in 0..25 {
            s.enviar(c, &ClientPacket::UseItem { slot: sl });
        }
        assert_eq!(s.cerradas.contains(&c), echa, "{compat:?} nuevo={nuevo}");
        if !echa {
            // Sólo el primero se usó.
            let ahora = s.w.users[u as usize].invent.object[(sl - 1) as usize].amount;
            assert_eq!(antes - ahora, 1);
        }
    }
}

// ------------------------------------------------------------------ D-342 instrumentos

/// Con `instrumentos_v09` el laúd (469) y la flauta (540) dan su bonus sólo equipados en el
/// lugar del anillo, como el laúd y la flauta mágicos del VB6; antes cualquiera que llevara el
/// laúd en el inventario sumaba ×1,04 a sus hechizos.
#[test]
fn el_laud_da_el_bonus_solo_equipado() {
    let mut s = Srv::nuevo("");
    let (c, a) = s.pj(1, "Laudista", class::BARDO);
    let sl = s.dar(a, 469, 1);
    assert!(!s.w.tiene_laud_magico(a), "en el inventario no alcanza");
    s.enviar(c, &ClientPacket::EquipItem { item_slot: sl });
    let inv = &s.w.users[a as usize].invent;
    assert_eq!((inv.anillo_eqp_obj_index, inv.anillo_eqp_slot), (469, sl));
    assert_eq!(inv.object[(sl - 1) as usize].equipped, 1);
    assert!(s.w.tiene_laud_magico(a));
    assert!(!s.w.tiene_flauta_magica(a));
    // Un anillo lo reemplaza.
    let anillo = (1..=s.w.data.objs.num())
        .find(|&oi| s.w.obj(oi).unwrap().obj_type == ot::OT_ANILLO && s.w.clase_puede_usar_item(a, oi) && s.w.obj(oi).unwrap().min_elv <= 30 && s.w.faccion_puede_usar_item(a, oi).unwrap())
        .unwrap();
    let sa = s.dar(a, anillo, 1);
    s.enviar(c, &ClientPacket::EquipItem { item_slot: sa });
    assert_eq!(s.w.users[a as usize].invent.anillo_eqp_obj_index, anillo);
    assert_eq!(s.w.users[a as usize].invent.object[(sl - 1) as usize].equipped, 0);
    assert!(!s.w.tiene_laud_magico(a));
    // Equipar el laúd saca el anillo; volver a equiparlo lo saca.
    s.enviar(c, &ClientPacket::EquipItem { item_slot: sl });
    assert!(s.w.tiene_laud_magico(a));
    assert_eq!(s.w.users[a as usize].invent.object[(sa - 1) as usize].equipped, 0);
    s.enviar(c, &ClientPacket::EquipItem { item_slot: sl });
    let inv = &s.w.users[a as usize].invent;
    assert_eq!((inv.anillo_eqp_obj_index, inv.anillo_eqp_slot), (0, 0));
    // La flauta del druida igual.
    let (cd, d) = s.pj(2, "Flautista", class::DRUIDA);
    let sf = s.dar(d, 540, 1);
    assert!(!s.w.tiene_flauta_magica(d));
    s.enviar(cd, &ClientPacket::EquipItem { item_slot: sf });
    assert!(s.w.tiene_flauta_magica(d));
}

/// Sin `instrumentos_v09` el laúd de V0.9 no se equipa (el VB6 sólo conoce los anillos 696/208).
#[test]
fn sin_instrumentos_v09_el_laud_no_se_equipa() {
    let mut s = Srv::nuevo("instrumentos_v09 = false");
    let (c, a) = s.pj(1, "Laudista", class::BARDO);
    let sl = s.dar(a, 469, 1);
    s.enviar(c, &ClientPacket::EquipItem { item_slot: sl });
    assert_eq!(s.w.users[a as usize].invent.anillo_eqp_obj_index, 0);
    assert!(!s.w.tiene_laud_magico(a));
}

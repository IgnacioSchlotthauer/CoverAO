//! Trabajos con herramienta sobre los datos reales de `Servidor/`, por protocolo como los manda
//! el cliente (equipar, `UseItem`, `WorkRequestTarget`, `WorkLeftClick`):
//!
//! - D-108: la "Caña de Pesca" (881) pesca (`[compat] cana_de_pesca`).
//! - D-109: los yacimientos de CoverAO (`ObjType=20` con `MineralIndex`) se minan
//!   (`[compat] yacimientos_por_mineral`).
//! - D-110: avisos al trabajar (`[compat] avisos_trabajo`).
//! - D-111: el herrero y el carpintero listan sólo lo que se puede construir
//!   (`[compat] recetas_validas`).

use std::path::PathBuf;

use ao_data::consts::skill;
use ao_game::inv::Obj;
use ao_game::world::{NetCmd, World};
use ao_protocol::{ByteQueue, ClientPacket, Reader, ServerPacket};
use ao_server::config::Config;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Servidor")
}

const CANA_COVERAO: i16 = 881;
const RED: i16 = 138;
const HACHA: i16 = 127;
const PIQUETE: i16 = 187;
const HIERRO_CRUDO: i16 = 192;
const FUNDIR: u8 = 88;

struct Srv {
    w: World,
    conn: i32,
    ui: i16,
    save: PathBuf,
}

impl Drop for Srv {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.save);
    }
}

impl Srv {
    fn nuevo() -> Srv {
        use std::sync::atomic::{AtomicU32, Ordering};
        static N: AtomicU32 = AtomicU32::new(0);
        let n = N.fetch_add(1, Ordering::SeqCst);
        let save = std::env::temp_dir().join(format!("coverao-trabajo-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&save);
        let toml = format!(
            "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n[compat]\nlimite_conexiones_ip = false\n",
            data_dir(),
            save
        );
        let cfg = Config::from_toml(&toml).unwrap();
        let mut s = Srv { w: ao_server::build_world(&cfg).unwrap(), conn: 0, ui: 0, save };
        s.pj();
        s
    }

    fn drain(&mut self) -> Vec<ServerPacket> {
        let mut out = Vec::new();
        for c in self.w.take_outbox() {
            match c {
                NetCmd::Send(k, b) if k == self.conn => {
                    let mut r = Reader::new(&b);
                    while let Ok(Some(p)) = ServerPacket::decode(&mut r) {
                        out.push(p);
                    }
                }
                NetCmd::Close(k) => self.w.closed(k),
                _ => {}
            }
        }
        out
    }

    fn enviar(&mut self, p: &ClientPacket) -> Vec<ServerPacket> {
        let mut q = ByteQueue::with_capacity(usize::MAX);
        p.encode(&mut q).unwrap();
        self.w.data(self.conn, q.as_slice());
        self.drain()
    }

    fn pj(&mut self) {
        self.conn = 1;
        self.w.accept(1, "10.9.1.1");
        self.drain();
        self.enviar(&ClientPacket::CreateNewAccount {
            user_name: "obrerocta".into(),
            user_password: "clave".into(),
            user_email: "obrerocta@example.com".into(),
            user_answer: "r".into(),
            user_question: 1,
        });
        self.conn = 2;
        self.w.accept(2, "10.9.1.2");
        self.drain();
        self.enviar(&ClientPacket::ConnectAccount { user_name: "obrerocta".into(), user_password: "clave".into() });
        self.enviar(&ClientPacket::LoginNewChar {
            user_name: "Obrero".into(),
            account: "obrerocta".into(),
            race: 1,
            gender: 1,
            class: 1,
            skills: [0u8; 27],
            homeland: 1,
            fuerza: 18,
            agilidad: 18,
            carisma: 6,
            constitucion: 10,
            inteligencia: 18,
            cabeza: 1,
        });
        self.ui = self.w.sock_slots[&self.conn];
        let u = &mut self.w.users[self.ui as usize];
        u.stats.elv = 10;
        u.stats.max_sta = 1000;
        u.stats.min_sta = 1000;
        u.invent.object.iter_mut().for_each(|o| *o = Default::default());
        u.invent.nro_items = 0;
        u.invent.weapon_eqp_obj_index = 0;
        u.invent.weapon_eqp_slot = 0;
        self.drain();
    }

    /// Vacía el inventario y pone `cant` de `oi` en la casilla 1.
    fn dar(&mut self, oi: i16, cant: i16) {
        let ui = self.ui;
        let u = &mut self.w.users[ui as usize];
        u.invent.object.iter_mut().for_each(|o| *o = Default::default());
        u.invent.nro_items = 0;
        u.invent.weapon_eqp_obj_index = 0;
        u.invent.weapon_eqp_slot = 0;
        assert!(self.w.meter_item_en_inventario(ui, Obj { obj_index: oi, amount: cant }));
    }

    /// Intervalos de usar, golpe-usar y trabajar vencidos.
    fn listo(&mut self) {
        let t = self.w.tactual();
        let c = &mut self.w.users[self.ui as usize].counters;
        c.timer_usar = t.wrapping_sub(100_000);
        c.timer_golpe_usar = t.wrapping_sub(100_000);
        c.timer_puede_trabajar = t.wrapping_sub(100_000);
        self.w.users[self.ui as usize].stats.min_sta = 1000;
    }

    fn equipar(&mut self) -> Vec<ServerPacket> {
        self.listo();
        self.enviar(&ClientPacket::EquipItem { item_slot: 1 })
    }

    fn usar(&mut self) -> Vec<ServerPacket> {
        self.listo();
        self.enviar(&ClientPacket::UseItem { slot: 1 })
    }

    fn clic_trabajo(&mut self, x: i16, y: i16, sk: u8) -> Vec<ServerPacket> {
        self.listo();
        self.enviar(&ClientPacket::WorkLeftClick { x: x as u8, y: y as u8, skill: sk })
    }

    fn ir(&mut self, m: i16, x: i16, y: i16) {
        self.w.warp_user_char(self.ui, m, x, y, false).unwrap();
        self.drain();
    }

    fn skill(&mut self, sk: u8, v: u8) {
        self.w.users[self.ui as usize].stats.user_skills[(sk - 1) as usize] = v;
    }

    fn cantidad(&self, oi: i16) -> i32 {
        self.w.users[self.ui as usize].invent.object.iter().filter(|o| o.obj_index == oi).map(|o| o.amount as i32).sum()
    }

    /// Una baldosa legal de tierra de un mapa inseguro con agua (`HayAgua`) a 2 baldosas.
    fn orilla(&self) -> (i16, i16, i16, i16, i16) {
        for m in 1..=self.w.num_maps() {
            if !self.w.map_info(m).unwrap().pk {
                continue;
            }
            for y in 10..90 {
                for x in 10..90 {
                    if self.w.legal_pos(m, x, y, false, true).unwrap_or(false)
                        && self.w.tile(m, x, y).unwrap().trigger != 1
                        && self.w.hay_agua(m, x, y + 2)
                    {
                        return (m, x, y, x, y + 2);
                    }
                }
            }
        }
        panic!("no hay orilla");
    }
}

fn mensajes(v: &[ServerPacket]) -> Vec<String> {
    v.iter()
        .filter_map(|p| match p {
            ServerPacket::ConsoleMsg { chat, .. } => Some(chat.clone()),
            _ => None,
        })
        .collect()
}

fn dice(v: &[ServerPacket], texto: &str) -> bool {
    mensajes(v).iter().any(|m| m.contains(texto))
}

fn pide_objetivo(v: &[ServerPacket]) -> Option<u8> {
    v.iter().find_map(|p| match p {
        ServerPacket::WorkRequestTarget { skill } => Some(*skill),
        _ => None,
    })
}

#[test]
fn los_datos_son_los_de_coverao() {
    let s = Srv::nuevo();
    let n = |oi: i16| s.w.obj(oi).unwrap().name.clone();
    assert_eq!(n(CANA_COVERAO), "Caña de Pesca");
    assert_eq!(n(RED), "Red de Pesca");
    // Los yacimientos son "muebles" (20), no `otYacimiento` (22).
    let y = s.w.obj(188).unwrap();
    assert!(y.name.starts_with("Yacimiento"));
    assert_eq!(y.obj_type, 20);
    assert_eq!(y.mineral_index, HIERRO_CRUDO);
}

/// D-108: la caña que venden (881) pide el objetivo y pesca.
#[test]
fn cana_de_pesca_de_coverao() {
    let mut s = Srv::nuevo();
    let (m, x, y, ax, ay) = s.orilla();
    s.ir(m, x, y);
    s.skill(skill::PESCA, 100); // Suerte 6: siempre pesca.
    s.dar(CANA_COVERAO, 1);
    s.equipar();
    assert_eq!(s.w.users[s.ui as usize].invent.weapon_eqp_obj_index, CANA_COVERAO);
    let v = s.usar();
    assert_eq!(pide_objetivo(&v), Some(skill::PESCA), "{:?}", mensajes(&v));
    let v = s.clic_trabajo(ax, ay, skill::PESCA);
    assert!(dice(&v, "pescado un lindo pez"), "{:?}", mensajes(&v));
    assert!(s.cantidad(139) >= 1);

    // Fiel al VB6: el 881 no es herramienta.
    s.w.opts.cana_de_pesca = false;
    let v = s.usar();
    assert_eq!(pide_objetivo(&v), None);
    let antes = s.cantidad(139);
    let v = s.clic_trabajo(ax, ay, skill::PESCA);
    assert_eq!(s.cantidad(139), antes, "{:?}", mensajes(&v));
}

/// La red (138, `CAÑA_PESCA` del VB6) sigue pescando igual.
#[test]
fn red_de_pesca_pesca() {
    let mut s = Srv::nuevo();
    let (m, x, y, ax, ay) = s.orilla();
    s.ir(m, x, y);
    s.skill(skill::PESCA, 100);
    s.dar(RED, 1);
    s.equipar();
    assert_eq!(pide_objetivo(&s.usar()), Some(skill::PESCA));
    let v = s.clic_trabajo(ax, ay, skill::PESCA);
    assert!(dice(&v, "pescado un lindo pez"), "{:?}", mensajes(&v));
}

/// D-109: un yacimiento de hierro de CoverAO (map 33) da hierro crudo.
#[test]
fn yacimientos_de_coverao_se_minan() {
    let mut s = Srv::nuevo();
    // Yacimiento de Hierro en 33 (23,21); se trabaja parado al lado.
    assert_eq!(s.w.tile(33, 23, 21).unwrap().obj_info.obj_index, 188);
    s.ir(33, 24, 21);
    s.skill(skill::MINERIA, 100); // Suerte 6: 5 de 6.
    s.dar(PIQUETE, 1);
    s.equipar();
    assert_eq!(pide_objetivo(&s.usar()), Some(skill::MINERIA));
    let mut sacado = false;
    for _ in 0..40 {
        let v = s.clic_trabajo(23, 21, skill::MINERIA);
        assert!(!dice(&v, "no hay ningún yacimiento"), "{:?}", mensajes(&v));
        if s.cantidad(HIERRO_CRUDO) > 0 {
            sacado = true;
            break;
        }
    }
    assert!(sacado);

    // Fiel al VB6: sólo `otYacimiento = 22`.
    s.w.opts.yacimientos_por_mineral = false;
    let v = s.clic_trabajo(23, 21, skill::MINERIA);
    assert!(dice(&v, "no hay ningún yacimiento"), "{:?}", mensajes(&v));
}

/// D-110: herramienta sin equipar o equivocada.
#[test]
fn avisos_de_herramienta() {
    let mut s = Srv::nuevo();
    let (m, x, y, ax, ay) = s.orilla();
    s.ir(m, x, y);
    s.dar(CANA_COVERAO, 1);
    // Sin equipar: avisa y no pide el objetivo.
    let v = s.usar();
    assert!(dice(&v, "deberías equipártela"), "{:?}", mensajes(&v));
    assert_eq!(pide_objetivo(&v), None);
    // Con otra herramienta equipada: dice cuál hace falta.
    s.dar(HACHA, 1);
    s.equipar();
    let v = s.clic_trabajo(ax, ay, skill::PESCA);
    assert!(dice(&v, "Para pescar"), "{:?}", mensajes(&v));
    // Sin nada equipado, igual.
    s.dar(RED, 1);
    let v = s.clic_trabajo(ax, ay, skill::PESCA);
    assert!(dice(&v, "Para pescar"), "{:?}", mensajes(&v));
    // Talar y minar con la red.
    s.equipar();
    let v = s.clic_trabajo(ax, ay, skill::TALAR);
    assert!(dice(&v, "hacha de leñador"), "{:?}", mensajes(&v));
    let v = s.clic_trabajo(ax, ay, skill::MINERIA);
    assert!(dice(&v, "piquete de minero"), "{:?}", mensajes(&v));

    // Fiel al VB6: pide el objetivo sin equipar y el clic no dice nada.
    s.w.opts.avisos_trabajo = false;
    s.dar(CANA_COVERAO, 1);
    let v = s.usar();
    assert_eq!(pide_objetivo(&v), Some(skill::PESCA));
    let v = s.clic_trabajo(ax, ay, skill::PESCA);
    assert!(mensajes(&v).is_empty(), "{:?}", mensajes(&v));
}

/// D-110: "¡No has pescado nada!" en cada intento (cada 3 s como mucho), no una sola vez.
#[test]
fn no_pescar_nada_se_repite() {
    let contar = |avisos: bool| {
        let mut s = Srv::nuevo();
        s.w.opts.avisos_trabajo = avisos;
        let (m, x, y, ax, ay) = s.orilla();
        s.ir(m, x, y);
        s.skill(skill::PESCA, 0); // Suerte 49: casi siempre falla.
        s.dar(RED, 1);
        s.equipar();
        let mut n = 0;
        for _ in 0..30 {
            // Como si hubieran pasado los 3 s.
            let t = s.w.tactual();
            s.w.users[s.ui as usize].flags.ultimo_mensaje_t = t.wrapping_sub(10_000);
            let v = s.clic_trabajo(ax, ay, skill::PESCA);
            n += mensajes(&v).iter().filter(|m| m.contains("No has pescado nada")).count();
        }
        n
    };
    assert!(contar(true) >= 2);
    assert!(contar(false) <= 1, "el VB6 lo dice una sola vez seguida");
}

/// D-110: fundir mira la fragua donde se hizo clic.
#[test]
fn fundir_en_la_fragua_del_clic() {
    let mut s = Srv::nuevo();
    // Fragua de Ullathorpe en 1 (78,75).
    let f = s.w.tile(1, 78, 75).unwrap().obj_info.obj_index;
    assert_eq!(s.w.obj(f).unwrap().obj_type, ao_data::consts::obj_type::OT_FRAGUA);
    s.ir(1, 79, 76);
    s.skill(skill::MINERIA, 100);
    s.dar(HIERRO_CRUDO, 30);
    assert_eq!(pide_objetivo(&s.usar()), Some(FUNDIR));
    let v = s.clic_trabajo(78, 75, FUNDIR);
    assert!(!dice(&v, "no hay ninguna fragua"), "{:?}", mensajes(&v));
    assert!(s.cantidad(386) > 0, "no hizo el lingote: {:?}", mensajes(&v));

    // Fiel al VB6: sin haber mirado la fragua antes, no la encuentra.
    s.w.opts.avisos_trabajo = false;
    s.w.users[s.ui as usize].flags.target_obj = 0;
    s.dar(HIERRO_CRUDO, 30);
    s.usar();
    let v = s.clic_trabajo(78, 75, FUNDIR);
    assert!(dice(&v, "no hay ninguna fragua"), "{:?}", mensajes(&v));
}

/// D-111: listas del herrero y del carpintero sin lo que no se puede construir.
#[test]
fn recetas_validas() {
    let mut s = Srv::nuevo();
    let ui = s.ui;
    s.skill(skill::HERRERIA, 100);
    s.skill(skill::CARPINTERIA, 100);
    s.w.users[ui as usize].clase = 12; // Herrero: tope = skill.
    let armas = |s: &mut Srv| {
        s.w.write_blacksmith(ui, true);
        s.w.flush_buffer(ui);
        s.drain()
            .into_iter()
            .find_map(|p| match p {
                ServerPacket::BlacksmithWeapons { items } => Some(items.iter().map(|i| i.index).collect::<Vec<i16>>()),
                _ => None,
            })
            .unwrap()
    };
    let v = armas(&mut s);
    assert!(!v.is_empty());
    for oi in &v {
        assert!(s.w.obj(*oi).unwrap().sk_herreria > 0, "{oi} no se puede construir");
        assert_eq!(v.iter().filter(|x| *x == oi).count(), 1, "{oi} repetido");
    }
    s.w.users[ui as usize].clase = 15; // Carpintero
    s.w.write_carpenter_objects(ui);
    s.w.flush_buffer(ui);
    let c = s
        .drain()
        .into_iter()
        .find_map(|p| match p {
            ServerPacket::CarpenterObjects { items } => Some(items.iter().map(|i| i.index).collect::<Vec<i16>>()),
            _ => None,
        })
        .unwrap();
    assert!(!c.is_empty());
    assert!(c.iter().all(|oi| s.w.obj(*oi).map(|o| o.sk_carpinteria > 0).unwrap_or(false)));

    // Fiel al VB6: también "Puerta abierta" y compañía.
    s.w.opts.recetas_validas = false;
    s.w.users[ui as usize].clase = 12;
    let v = armas(&mut s);
    assert!(v.iter().any(|oi| s.w.obj(*oi).unwrap().sk_herreria == 0));
}

/// D-461: clic derecho sobre los pozos: el mágico llena el maná y el de agua, la sed.
#[test]
fn los_pozos_llenan_el_mana_y_la_sed() {
    let mut s = Srv::nuevo();
    let ui = s.ui;
    // Mapa 109: Pozo de Agua (867) en 66,48 y Pozo Mágico (866) en 73,48.
    s.w.warp_user_char(ui, 109, 69, 48, false).unwrap();
    s.drain();
    let vaciar = |s: &mut Srv| {
        let st = &mut s.w.users[ui as usize].stats;
        (st.max_man, st.min_man, st.max_agu, st.min_agu) = (500, 3, 100, 7);
    };
    let ver = |s: &Srv| (s.w.users[ui as usize].stats.min_man, s.w.users[ui as usize].stats.min_agu);
    let clic = |s: &mut Srv, x: u8| s.enviar(&ClientPacket::DoubleClick { x, y: 48 });
    vaciar(&mut s);
    let p = clic(&mut s, 66);
    assert_eq!(ver(&s), (3, 100), "{:?}", mensajes(&p));
    assert!(p.iter().any(|p| matches!(p, ServerPacket::UpdateHungerAndThirst { .. })));
    // El mágico queda a 4 baldosas: demasiado lejos.
    clic(&mut s, 73);
    assert_eq!(ver(&s).0, 3);
    s.w.users[ui as usize].pos.x = 72;
    let p = clic(&mut s, 73);
    assert_eq!(ver(&s), (500, 100));
    assert!(p.iter().any(|p| matches!(p, ServerPacket::UpdateMana { min_man: 500 })));
    // Muerto, sin maná (clase que no lanza hechizos) o con la opción apagada: nada.
    vaciar(&mut s);
    s.w.users[ui as usize].flags.muerto = 1;
    clic(&mut s, 73);
    assert_eq!(ver(&s), (3, 7));
    s.w.users[ui as usize].flags.muerto = 0;
    s.w.opts.pozos = false;
    clic(&mut s, 73);
    assert_eq!(ver(&s), (3, 7));
    s.w.opts.pozos = true;
    s.w.users[ui as usize].stats.max_man = 0;
    s.w.users[ui as usize].stats.min_man = 0;
    clic(&mut s, 73);
    assert_eq!(ver(&s), (0, 7));
}

/// D-110: el VB6 no decía nada al construir sin el serrucho equipado o sin skill suficiente.
#[test]
fn construir_sin_serrucho_o_sin_skill_avisa() {
    let mut s = Srv::nuevo();
    // Algo que sólo pida leña y skill.
    let (item, madera, pide) = s
        .w
        .data
        .obj_carpintero
        .iter()
        .filter_map(|&oi| s.w.obj(oi).ok().map(|o| (oi, o.madera, o.sk_carpinteria)))
        .find(|&(_, m, sk)| m > 0 && sk > 1)
        .unwrap();
    s.dar(ao_game::oficios::items::LENA, madera * 3);
    s.skill(skill::CARPINTERIA, 100);
    s.listo();
    let v = s.enviar(&ClientPacket::CraftCarpenter { item });
    assert!(dice(&v, "serrucho equipado"), "{:?}", mensajes(&v));
    s.w.users[s.ui as usize].invent.weapon_eqp_obj_index = ao_game::oficios::items::SERRUCHO_CARPINTERO;
    s.skill(skill::CARPINTERIA, 1);
    s.listo();
    let v = s.enviar(&ClientPacket::CraftCarpenter { item });
    assert!(dice(&v, &format!("Necesitás {pide} de carpintería")), "{:?}", mensajes(&v));
    assert_eq!(s.cantidad(item), 0);
    // Con todo: lo construye y gasta la leña.
    s.skill(skill::CARPINTERIA, 100);
    s.listo();
    let v = s.enviar(&ClientPacket::CraftCarpenter { item });
    assert_eq!(s.cantidad(item), 1, "{:?}", mensajes(&v));
    assert_eq!(s.cantidad(ao_game::oficios::items::LENA), i32::from(madera) * 2);
}

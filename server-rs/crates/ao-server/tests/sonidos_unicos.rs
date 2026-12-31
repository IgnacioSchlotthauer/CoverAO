//! D-448: sonidos sin repetir y sonidos de 16 bits para el cliente nuevo.
//!
//! El dueño: "exceptuando casos puntuales no quiero sonidos repetidos". Con los datos reales
//! (`datos-editados/Dat`, los `.wav` de `Cliente/Recursos/WAV` y los nuevos de
//! `cliente-editado/WAV`, que pisan al del mismo número) ningún archivo de sonido lo comparten
//! dos hechizos, dos tipos de NPC o un hechizo/NPC y una acción del código, salvo las
//! excepciones de [`EXCEPCIONES`] (documentadas en `docs-migracion/SONIDOS-NUEVOS.md`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use ao_game::send::SendTarget;
use ao_game::world::{NetCmd, World};
use ao_protocol::{decode_server, DecodedServer, PaqueteExtra, Reader, ServerPacket};
use ao_server::config::Config;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Uso {
    Hechizo(i32),
    Npc(i32),
    Codigo(&'static str),
}
use Uso::*;

/// Sonidos que elige el código del servidor (cada acción una vez).
fn codigo() -> Vec<(&'static str, i32)> {
    use ao_game::consts::{snd, sound_index as si};
    use ao_game::sonidos::pocion;
    vec![
        ("golpe al aire", snd::SWING as i32),
        ("teletransporte", snd::WARP as i32),
        ("puerta", snd::PUERTA as i32),
        ("subir de nivel", snd::NIVEL as i32),
        ("comer", si::SOUND_COMIDA as i32),
        ("impacto", snd::IMPACTO as i32),
        ("muerte de hombre", si::MUERTE_HOMBRE as i32),
        ("impacto 2", snd::IMPACTO2 as i32),
        ("talar", snd::TALAR as i32),
        ("pescar", snd::PESCAR as i32),
        ("minar", snd::MINERO as i32),
        ("sacar arma", snd::SACARARMA as i32),
        ("escudo", snd::ESCUDO as i32),
        ("herrería", 41),
        ("carpintería", 42),
        ("aceptado en el clan", ao_game::guilds::sonido::ACEPTADOCLAN as i32),
        ("crear clan", ao_game::guilds::sonido::CREACIONCLAN as i32),
        ("declarar la guerra", ao_game::guilds::sonido::DECLAREWAR as i32),
        ("beber", snd::BEBER as i32),
        ("boleadoras", ao_game::sonidos::BOLEADORAS),
        ("aparece un cofre de pociones", ao_game::cofres::SND_APARECE),
        ("se abre un cofre de pociones", ao_game::cofres::SND_ABRE),
        ("aparece un cofre de reliquias", ao_game::cofres::SND_APARECE_RELIQUIAS),
        ("se abre un cofre de reliquias", ao_game::cofres::SND_ABRE_RELIQUIAS),
        ("un jefe llama criaturas", ao_game::sonidos::INVOCADOR),
        ("cae veneno en el piso", ao_game::sonidos::ZONA[0]),
        ("cae un destello en el piso", ao_game::sonidos::ZONA[1]),
        ("cae fuego en el piso", ao_game::sonidos::ZONA[2]),
        ("tiembla el piso", ao_game::sonidos::ZONA[3]),
        ("muerte de mujer", si::MUERTE_MUJER as i32),
        ("comer manzana", si::MORFAR_MANZANA as i32),
        ("trueno de /LLUVIA", 105),
        ("casamiento", ao_game::vinculos::SND_CASAMIENTO as i32),
        ("daga +20", snd::DM20 as i32),
        ("poción amarilla", pocion::AGILIDAD),
        ("poción verde", pocion::FUERZA),
        ("poción roja", pocion::VIDA),
        ("poción azul", pocion::MANA),
        ("poción de parálisis", pocion::PARALISIS),
        ("poción anti-estupidez", pocion::ESTUPIDEZ),
    ]
}

/// Los "casos puntuales": grupos que pueden compartir un sonido.
const EXCEPCIONES: &[(&str, &[Uso])] = &[
    // El mismo hechizo con distinto resultado o rango.
    ("Furia de Uhkrul y su copia de eventos", &[Hechizo(13), Hechizo(121)]),
    // Familias de criaturas (y el rugido del Rey Dragón como hechizo).
    ("Dragones", &[Npc(511), Npc(542), Npc(547), Npc(570), Npc(582), Npc(590), Npc(597), Hechizo(66)]),
    ("Lobos", &[Npc(133), Npc(169), Npc(501), Npc(544), Npc(545), Npc(580)]),
    ("Zombies", &[Npc(502), Npc(507), Npc(513), Npc(518), Npc(546), Npc(628)]),
    ("Arañas gigantes", &[Npc(510), Npc(521), Npc(526), Npc(528), Npc(635)]),
    ("Serpientes", &[Npc(504), Npc(515), Npc(565)]),
    ("Gallos y gallinas salvajes", &[Npc(506), Npc(517), Npc(594)]),
    ("Murciélagos", &[Npc(500), Npc(566)]),
    ("Ogros", &[Npc(541), Npc(574), Npc(637)]),
    ("Hechiceros", &[Npc(512), Npc(610), Npc(611), Npc(612), Npc(613), Npc(614)]),
    ("Asoladores de la Muerte", &[Npc(618), Npc(619)]),
    ("Demonios", &[Npc(572), Npc(596)]),
];

/// D-603: el golpe de cada tipo de criatura (`tools/sonidos/golpes.py`). Las de un mismo tipo lo comparten: antes las 110
/// sonaban todas con el mismo.
const GOLPES_POR_TIPO: std::ops::RangeInclusive<i32> = 546..=563;

/// El archivo que oye el cliente nuevo para el sonido `n`.
fn archivo(n: i32) -> Option<Vec<u8>> {
    let r = raiz();
    [r.join(format!("cliente-editado/WAV/{n}.wav")), r.join(format!("Cliente/Recursos/WAV/{n}.wav"))]
        .iter()
        .find_map(|p| std::fs::read(p).ok())
}

fn usos(dat: &Path) -> Vec<(Uso, &'static str, i32)> {
    let mut v = Vec::new();
    let ini = vb6compat::ini::IniReader::load(&dat.join("Hechizos.dat")).unwrap();
    for (i, s) in ao_data::spells::load_spells_from(&ini).spells.iter().enumerate() {
        if s.wav > 0 {
            v.push((Hechizo(i as i32 + 1), "WAV", s.wav as i32));
        }
    }
    let npcs = vb6compat::ini::IniReader::load(&dat.join("NPCs.dat")).unwrap();
    let n: i32 = npcs.get_value("INIT", "NumNPCs").trim().parse().unwrap();
    for i in 1..=n {
        for k in ["SND1", "SND2", "SND3"] {
            let w: i32 = npcs.get_value(&format!("NPC{i}"), k).trim().parse().unwrap_or(0);
            if w > 0 {
                v.push((Npc(i), k, w));
            }
        }
    }
    for (c, w) in codigo() {
        v.push((Codigo(c), "", w));
    }
    v
}

#[test]
fn ningun_sonido_repetido_salvo_las_excepciones() {
    let dat = raiz().join("datos-editados/Dat");
    if !dat.join("Hechizos.dat").is_file() || !raiz().join("Cliente/Recursos/WAV").is_dir() {
        return;
    }
    let mut por_archivo: BTreeMap<Vec<u8>, Vec<(Uso, &str, i32)>> = BTreeMap::new();
    for u in usos(&dat) {
        let b = archivo(u.2).unwrap_or_else(|| panic!("{:?} {}={}: no existe {}.wav", u.0, u.1, u.2, u.2));
        if u.2 > 255 {
            assert!(
                raiz().join(format!("cliente-editado/WAV/{}.wav", u.2)).is_file(),
                "{:?}: el sonido {} tiene que estar en cliente-editado/WAV",
                u.0,
                u.2
            );
            assert!(ao_game::sonidos::respaldo(u.2).is_some(), "{:?}: {} sin sonido de respaldo para el VB6", u.0, u.2);
        }
        por_archivo.entry(b).or_default().push(u);
    }
    let mut malos = Vec::new();
    for us in por_archivo.values() {
        let mut quienes: Vec<Uso> = us.iter().map(|u| u.0).collect();
        quienes.sort();
        quienes.dedup();
        if quienes.len() < 2 {
            continue;
        }
        let ok = EXCEPCIONES.iter().any(|(_, g)| quienes.iter().all(|q| g.contains(q)))
            || us.iter().all(|u| matches!(u.0, Npc(_)) && u.1 == "SND1" && GOLPES_POR_TIPO.contains(&u.2));
        if !ok {
            malos.push(us.clone());
        }
    }
    assert!(malos.is_empty(), "sonidos compartidos fuera de las excepciones:\n{malos:#?}");
}

/// Cada número nuevo de `RESPALDO` tiene su `.wav` y lo usa algo (datos o código); el
/// respaldo existe en el cliente VB6.
#[test]
fn los_sonidos_nuevos_tienen_archivo_y_respaldo() {
    let dat = raiz().join("datos-editados/Dat");
    if !dat.join("Hechizos.dat").is_file() || !raiz().join("Cliente/Recursos/WAV").is_dir() {
        return;
    }
    let usados: Vec<i32> = usos(&dat).iter().map(|u| u.2).collect();
    for &(n, v) in ao_game::sonidos::RESPALDO {
        assert!(raiz().join(format!("cliente-editado/WAV/{n}.wav")).is_file(), "falta cliente-editado/WAV/{n}.wav");
        assert!(raiz().join(format!("Cliente/Recursos/WAV/{v}.wav")).is_file(), "{n}: falta el respaldo {v}.wav");
        assert!(usados.contains(&(n as i32)), "{n}.wav no lo usa nada");
    }
}

fn mundo(compat: &str) -> (World, PathBuf) {
    use std::sync::atomic::{AtomicU32, Ordering};
    static N: AtomicU32 = AtomicU32::new(0);
    let n = N.fetch_add(1, Ordering::SeqCst);
    let save = std::env::temp_dir().join(format!("coverao-sonidos-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&save);
    let toml = format!(
        "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n[compat]\n{compat}\n",
        raiz().join("Servidor"),
        save
    );
    let cfg = Config::from_toml(&toml).unwrap();
    (ao_server::build_world(&cfg).unwrap(), save)
}

/// Usuarios conectados: 1 cliente nuevo actual, 2 VB6, 3 cliente nuevo con saludo 11.
fn conectar(w: &mut World) {
    for (ui, nuevo, version) in [(1i16, true, ao_protocol::VERSION_CLIENTE_NUEVO), (2, false, 0), (3, true, 11)] {
        let u = &mut w.users[ui as usize];
        u.conn_id = ui as i32 * 10;
        u.conn_id_valida = true;
        u.flags.user_logged = true;
        u.cliente_nuevo = nuevo;
        u.cliente_nuevo_version = version;
        u.pos.map = 1;
        u.pos.x = 50;
        u.pos.y = 50;
    }
    w.last_user = w.last_user.max(3);
}

/// Lo que recibió cada conexión: (conexión, paquetes extra, paquetes del VB6).
fn recibido(w: &mut World) -> BTreeMap<i32, (Vec<PaqueteExtra>, Vec<ServerPacket>)> {
    let mut out: BTreeMap<i32, (Vec<PaqueteExtra>, Vec<ServerPacket>)> = BTreeMap::new();
    for c in w.take_outbox() {
        if let NetCmd::Send(k, b) = c {
            let e = out.entry(k).or_default();
            let mut i = 0;
            while i < b.len() {
                match decode_server(&b[i..]) {
                    DecodedServer::Extra(p, n) => {
                        e.0.push(p);
                        i += n;
                    }
                    DecodedServer::Packet(p, n) => {
                        e.1.push(p);
                        i += n;
                    }
                    otro => panic!("{otro:?}"),
                }
            }
        }
    }
    out
}

#[test]
fn el_cliente_nuevo_recibe_el_sonido_de_16_bits_y_el_viejo_el_respaldo() {
    let (mut w, save) = mundo("");
    conectar(&mut w);
    let (n, viejo) = ao_game::sonidos::RESPALDO[0];
    w.play_wave(SendTarget::ToAll, 0, n as i32, 40, 41);
    let r = recibido(&mut w);
    assert_eq!(r[&10].0, vec![PaqueteExtra::SonidoExt { wave: n, x: 40, y: 41 }]);
    assert!(r[&10].1.is_empty());
    for k in [20, 30] {
        assert!(r[&k].0.is_empty(), "{k}: {:?}", r[&k]);
        assert_eq!(r[&k].1, vec![ServerPacket::PlayWave { wave: viejo, x: 40, y: 41 }]);
    }
    // Un sonido de siempre llega igual a todos.
    w.play_wave(SendTarget::ToAll, 0, 83, 40, 41);
    let r = recibido(&mut w);
    for k in [10, 20, 30] {
        assert_eq!(r[&k].1, vec![ServerPacket::PlayWave { wave: 83, x: 40, y: 41 }], "{k}");
        assert!(r[&k].0.is_empty());
    }
    // A un solo usuario (buffer de salida).
    w.write_wave(1, n as i32, 0, 0);
    w.write_wave(2, n as i32, 0, 0);
    let b1 = w.users[1].outgoing_data.as_slice().to_vec();
    let b2 = w.users[2].outgoing_data.as_slice().to_vec();
    assert_eq!(b1, PaqueteExtra::SonidoExt { wave: n, x: 0, y: 0 }.bytes());
    assert_eq!(ServerPacket::decode(&mut Reader::new(&b2)).unwrap(), Some(ServerPacket::PlayWave { wave: viejo, x: 0, y: 0 }));
    // Sin número de respaldo (no está en la tabla) el VB6 no recibe nada.
    w.play_wave(SendTarget::ToAll, 0, 30_000, 1, 1);
    let r = recibido(&mut w);
    assert_eq!(r[&10].0, vec![PaqueteExtra::SonidoExt { wave: 30_000, x: 1, y: 1 }]);
    assert!(!r.contains_key(&20) && !r.contains_key(&30), "{r:?}");
    let _ = std::fs::remove_dir_all(save);
}

#[test]
fn sin_la_opcion_todos_reciben_el_respaldo() {
    let (mut w, save) = mundo("sonidos_ext = false");
    conectar(&mut w);
    let (n, viejo) = ao_game::sonidos::RESPALDO[0];
    w.play_wave(SendTarget::ToAll, 0, n as i32, 40, 41);
    let r = recibido(&mut w);
    for k in [10, 20, 30] {
        assert!(r[&k].0.is_empty());
        assert_eq!(r[&k].1, vec![ServerPacket::PlayWave { wave: viejo, x: 40, y: 41 }], "{k}");
    }
    let _ = std::fs::remove_dir_all(save);
}

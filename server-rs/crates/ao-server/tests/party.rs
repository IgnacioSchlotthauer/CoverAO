//! Fase 5.12: ciclo de vida de una party (mdParty.bas / clsParty.cls) sobre
//! el mundo real cargado desde `Servidor/`.

use std::path::PathBuf;

use ao_game::world::World;
use ao_server::config::Config;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Servidor")
}

fn mundo() -> World {
    // Una carpeta por mundo: los tests corren en paralelo y se borraban la carpeta entre sí.
    use std::sync::atomic::{AtomicU32, Ordering};
    static N: AtomicU32 = AtomicU32::new(0);
    let n = N.fetch_add(1, Ordering::SeqCst);
    let save = std::env::temp_dir().join(format!("coverao-party-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&save);
    let toml = format!(
        "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n",
        data_dir(),
        save
    );
    let cfg = Config::from_toml(&toml).unwrap();
    ao_server::build_world(&cfg).unwrap()
}

fn user(w: &mut World, ui: i16, name: &str, x: i16) {
    let u = &mut w.users[ui as usize];
    u.flags.user_logged = true;
    u.name = name.into();
    u.pos.map = 1;
    u.pos.x = x;
    u.pos.y = 50;
    u.stats.elv = 10;
    u.stats.elu = 1_000_000;
    u.stats.user_atributos[3] = 20; // Carisma
    u.stats.user_skills[16] = 10; // Liderazgo
    u.faccion.ciudadano = 1;
    u.flags.privilegios = 1;
    if w.last_user < ui {
        w.last_user = ui;
    }
}

#[test]
fn crear_aceptar_repartir_y_disolver() {
    let mut w = mundo();
    user(&mut w, 1, "Lider", 50);
    user(&mut w, 2, "Seguidor", 51);

    assert!(w.puede_crear_party(1));
    w.crear_party(1).unwrap();
    let pi = w.users[1].party_index;
    assert_eq!(pi, 1);

    // El seguidor solicita (clickeando al líder) y el líder lo acepta.
    w.users[2].flags.target_user = 1;
    w.solicitar_ingreso_a_party(2).unwrap();
    assert_eq!(w.users[2].party_solicitud, pi);
    w.handle_party_accept_member(1, "Seguidor").unwrap();
    assert_eq!(w.users[2].party_index, pi);
    assert_eq!(w.cant_miembros(1).unwrap(), 2);

    // Mismo nivel: la experiencia se reparte por mitades (clsParty.cls:130).
    w.obtener_exito(1, 1000, 1, 50, 50).unwrap();
    let p = w.parties[pi as usize].as_ref().unwrap();
    assert_eq!(p.exp_total, 1000);
    assert!((p.members[0].experiencia - 500.0).abs() < 1e-3);
    assert!((p.members[1].experiencia - 500.0).abs() < 1e-3);

    // Sale el seguidor: cobra su parte.
    let antes = w.users[2].stats.exp;
    w.salir_de_party(2).unwrap();
    assert_eq!(w.users[2].party_index, 0);
    assert_eq!(w.users[2].stats.exp - antes, 500.0);

    // Sale el líder: se disuelve la party.
    w.salir_de_party(1).unwrap();
    assert_eq!(w.users[1].party_index, 0);
    assert!(w.parties[pi as usize].is_none());
}

/// D-112: el cliente nuevo (saludo versión ≥ 2) recibe dónde están sus compañeros de party,
/// sólo cuando cambia; el cliente viejo y el cliente nuevo versión 1 nunca reciben el paquete.
#[test]
fn posiciones_party_solo_al_cliente_nuevo() {
    use ao_protocol::{decode_server, DecodedServer, MiembroParty, PaqueteExtra};
    let mut w = mundo();
    user(&mut w, 1, "Lider", 50);
    user(&mut w, 2, "Seguidor", 51);
    user(&mut w, 3, "Viejo", 52);
    w.users[1].cliente_nuevo = true;
    w.users[1].cliente_nuevo_version = ao_protocol::VERSION_CLIENTE_NUEVO;
    w.users[3].cliente_nuevo = true;
    w.users[3].cliente_nuevo_version = 1;

    fn salida(w: &mut World, ui: i16) -> Vec<u8> {
        let b = w.users[ui as usize].outgoing_data.as_slice().to_vec();
        w.users[ui as usize].outgoing_data.clear();
        b
    }
    fn extra(b: &[u8]) -> Option<PaqueteExtra> {
        match decode_server(b) {
            DecodedServer::Extra(p, n) => {
                assert_eq!(n, b.len());
                Some(p)
            }
            _ => None,
        }
    }

    // Sin party no se manda nada.
    w.enviar_posiciones_party();
    assert!(salida(&mut w, 1).is_empty());

    w.crear_party(1).unwrap();
    w.users[2].flags.target_user = 1;
    w.solicitar_ingreso_a_party(2).unwrap();
    w.handle_party_accept_member(1, "Seguidor").unwrap();
    w.users[3].flags.target_user = 1;
    w.solicitar_ingreso_a_party(3).unwrap();
    w.handle_party_accept_member(1, "Viejo").unwrap();
    for ui in 1..=3 {
        salida(&mut w, ui);
    }

    w.enviar_posiciones_party();
    let m = |n: &str, x| MiembroParty { nombre: n.into(), mapa: 1, x, y: 50 };
    assert_eq!(
        extra(&salida(&mut w, 1)),
        Some(PaqueteExtra::PosicionesParty { miembros: vec![m("Seguidor", 51), m("Viejo", 52)] })
    );
    // El cliente viejo (2) y el nuevo de versión 1 (3) no reciben bytes que no entienden.
    assert!(salida(&mut w, 2).is_empty());
    assert!(salida(&mut w, 3).is_empty());

    // Sin cambios no se repite; si alguien se mueve, sí.
    w.enviar_posiciones_party();
    assert!(salida(&mut w, 1).is_empty());
    w.users[2].pos.x = 60;
    w.enviar_posiciones_party();
    assert_eq!(
        extra(&salida(&mut w, 1)),
        Some(PaqueteExtra::PosicionesParty { miembros: vec![m("Seguidor", 60), m("Viejo", 52)] })
    );

    // Al disolverse la party va una lista vacía, una sola vez.
    w.salir_de_party(1).unwrap();
    salida(&mut w, 1);
    w.enviar_posiciones_party();
    assert_eq!(extra(&salida(&mut w, 1)), Some(PaqueteExtra::PosicionesParty { miembros: vec![] }));
    w.enviar_posiciones_party();
    assert!(salida(&mut w, 1).is_empty());

    // Con la opción apagada (fiel al VB6) no se manda nunca.
    w.opts.posiciones_party = false;
    w.crear_party(1).unwrap();
    w.users[2].flags.target_user = 1;
    w.solicitar_ingreso_a_party(2).unwrap();
    w.handle_party_accept_member(1, "Seguidor").unwrap();
    salida(&mut w, 1);
    w.enviar_posiciones_party();
    assert!(salida(&mut w, 1).is_empty());
}

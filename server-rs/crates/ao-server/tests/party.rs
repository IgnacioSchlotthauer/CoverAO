//! Fase 5.12: ciclo de vida de una party (mdParty.bas / clsParty.cls) sobre
//! el mundo real cargado desde `Servidor/`.

use std::path::PathBuf;

use ao_game::world::World;
use ao_server::config::Config;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Servidor")
}

fn mundo() -> World {
    let save = std::env::temp_dir().join(format!("coverao-party-{}", std::process::id()));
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

//! Prueba de juego de un jugador nuevo (D-220 en adelante): mensajes y flujos que estaban rotos o
//! confundían, sobre el mundo real cargado desde `Servidor/`.

use std::path::PathBuf;

use ao_game::world::World;
use ao_protocol::{decode_server, DecodedServer, ServerPacket};
use ao_server::config::Config;

fn mundo() -> World {
    use std::sync::atomic::{AtomicU32, Ordering};
    static N: AtomicU32 = AtomicU32::new(0);
    let n = N.fetch_add(1, Ordering::SeqCst);
    let save = std::env::temp_dir().join(format!("coverao-prueba-juego-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&save);
    let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Servidor");
    let toml = format!("data_dir = {data:?}\nsave_dir = {save:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n");
    ao_server::build_world(&Config::from_toml(&toml).unwrap()).unwrap()
}

fn user(w: &mut World, ui: i16, name: &str) {
    let u = &mut w.users[ui as usize];
    u.flags.user_logged = true;
    u.name = name.into();
    u.pos.map = 1;
    u.pos.x = 50;
    u.pos.y = 50;
    u.stats.elv = 10;
    u.stats.elu = 1_000_000;
    u.faccion.ciudadano = 1;
    u.flags.privilegios = 1;
    if w.last_user < ui {
        w.last_user = ui;
    }
}

/// Textos de consola que le llegaron al usuario (y vacía su buffer).
fn consola(w: &mut World, ui: i16) -> Vec<String> {
    let b = w.users[ui as usize].outgoing_data.as_slice().to_vec();
    w.users[ui as usize].outgoing_data.clear();
    let mut v = Vec::new();
    let mut i = 0;
    while i < b.len() {
        match decode_server(&b[i..]) {
            DecodedServer::Packet(p, n) => {
                if let ServerPacket::ConsoleMsg { chat, .. } = p {
                    v.push(chat);
                }
                i += n;
            }
            DecodedServer::Extra(_, n) => i += n,
            _ => break,
        }
    }
    v
}

/// D-220: sin carisma × liderazgo suficientes, el aviso dice cuánto tenés y cuánto hace falta (con la
/// party del VB6; el grupo simple no pide nada, D-584).
#[test]
fn crear_party_sin_liderazgo_dice_que_falta() {
    let mut w = mundo();
    assert!(w.opts.grupo_simple);
    user(&mut w, 1, "Novato");
    w.users[1].stats.user_atributos[3] = 18;
    w.users[1].stats.user_skills[16] = 0;
    assert!(w.puede_crear_party(1), "el grupo simple no pide carisma ni liderazgo");
    w.opts.grupo_simple = false;
    user(&mut w, 1, "Novato");
    w.users[1].stats.user_atributos[3] = 18; // Carisma
    w.users[1].stats.user_skills[16] = 0; // Liderazgo
    consola(&mut w, 1);
    assert!(!w.puede_crear_party(1));
    let m = consola(&mut w, 1);
    assert!(
        m.iter().any(|t| t.contains("carisma 18 × liderazgo 0 = 0") && t.contains("hace falta 100")),
        "{m:?}"
    );
    w.users[1].stats.user_skills[16] = 6;
    assert!(w.puede_crear_party(1));
}

/// D-222: `/SALIR` descuenta el usuario online (R-022 prendido por defecto). Con la fuga del VB6,
/// tras `MaxUsers` salidas el servidor rechazaba todos los logins ("ha alcanzado el maximo").
#[test]
fn salir_descuenta_el_usuario_online() {
    let mut w = mundo();
    assert!(w.opts.corregir_fuga_numusers);
    user(&mut w, 1, "Saliente");
    w.num_users = 1;
    w.users[1].counters.saliendo = true;
    w.users[1].counters.salir = 1;
    w.pasar_segundo();
    assert!(!w.users[1].flags.user_logged);
    assert_eq!(w.num_users, 0);
}

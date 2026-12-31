//! Fase 5.14a: comandos de GM 114-175 (Protocol.bas:6707-10240) sobre el mundo real
//! cargado desde `Servidor/`.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use ao_data::consts::player_type as pt;
use ao_game::world::{NetCmd, World};
use ao_protocol::{ClientPacket, Reader, ServerPacket};
use ao_server::config::Config;

static N: AtomicU32 = AtomicU32::new(0);

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Servidor")
}

fn mundo() -> (World, PathBuf) {
    let save = std::env::temp_dir().join(format!(
        "coverao-gma-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = std::fs::remove_dir_all(&save);
    let toml = format!(
        "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n",
        data_dir(),
        save
    );
    let cfg = Config::from_toml(&toml).unwrap();
    (ao_server::build_world(&cfg).unwrap(), save)
}

fn user(w: &mut World, ui: i16, name: &str, privs: i32, x: i16) {
    let u = &mut w.users[ui as usize];
    u.flags.user_logged = true;
    u.name = name.into();
    u.pos.map = 1;
    u.pos.x = x;
    u.pos.y = 50;
    u.flags.privilegios = privs;
    u.conn_id = ui as i32 + 100;
    u.conn_id_valida = true;
    u.ip = "10.0.0.1".into();
    if w.last_user < ui {
        w.last_user = ui;
    }
}

fn decode_all(bytes: &[u8], out: &mut Vec<ServerPacket>) {
    let mut rest = bytes;
    while !rest.is_empty() {
        let mut r = Reader::new(rest);
        match ServerPacket::decode(&mut r) {
            Ok(Some(p)) => {
                let n = r.consumed();
                out.push(p);
                rest = &rest[n..];
            }
            _ => panic!("paquete inválido"),
        }
    }
}

/// Paquetes enviados a `ui` (buffer de salida + lo ya despachado por `SendData`).
fn recibidos(w: &mut World, ui: i16) -> Vec<ServerPacket> {
    let mut v = Vec::new();
    let conn = w.users[ui as usize].conn_id;
    for c in w.take_outbox() {
        if let NetCmd::Send(c, b) = c {
            if c == conn {
                decode_all(&b, &mut v);
            }
        }
    }
    let b = w.users[ui as usize].outgoing_data.as_slice().to_vec();
    w.users[ui as usize].outgoing_data.clear();
    decode_all(&b, &mut v);
    v
}

fn consola(p: &[ServerPacket]) -> Vec<String> {
    p.iter()
        .filter_map(|p| match p {
            ServerPacket::ConsoleMsg { chat, .. } => Some(chat.clone()),
            _ => None,
        })
        .collect()
}

fn gm(w: &mut World, ui: i16, p: ClientPacket) {
    assert!(w.handle_gm_a_packet(ui, p).unwrap().is_none());
}

#[test]
fn usuario_comun_no_puede() {
    let (mut w, save) = mundo();
    user(&mut w, 1, "Comun", pt::USER, 50);
    user(&mut w, 2, "Otro", pt::USER, 55);
    gm(
        &mut w,
        1,
        ClientPacket::Where {
            user_name: "Otro".into(),
        },
    );
    gm(&mut w, 1, ClientPacket::RainToggle { trueno: 0 });
    gm(
        &mut w,
        1,
        ClientPacket::SummonChar {
            user_name: "Otro".into(),
        },
    );
    assert!(recibidos(&mut w, 1).is_empty());
    assert!(!w.lloviendo);
    assert_eq!(w.users[2].pos.x, 55);
    assert!(!save.join("logs").join("Comun.log").exists());
    // Un paquete fuera de 114-175 se devuelve.
    assert!(w
        .handle_gm_a_packet(1, ClientPacket::Ping)
        .unwrap()
        .is_some());
}

#[test]
fn donde_muestra_posicion_y_loguea() {
    // Protocol.bas:7023
    let (mut w, save) = mundo();
    user(&mut w, 1, "ElGm", pt::CONSEJERO, 50);
    user(&mut w, 2, "Pepe", pt::USER, 60);
    gm(
        &mut w,
        1,
        ClientPacket::Where {
            user_name: "pepe".into(),
        },
    );
    assert_eq!(
        consola(&recibidos(&mut w, 1)),
        vec!["Ubicación  pepe: 1, 60, 50.".to_string()]
    );
    let log = std::fs::read_to_string(save.join("logs").join("ElGm.log")).unwrap();
    assert!(log.trim_end().ends_with("/Donde pepe"), "{log}");
    gm(
        &mut w,
        1,
        ClientPacket::Where {
            user_name: "nadie".into(),
        },
    );
    assert_eq!(consola(&recibidos(&mut w, 1)), vec!["Usuario offline."]);
}

#[test]
fn ira_y_sum_mueven_al_lado() {
    // Protocol.bas:7426 (GoToChar) y 9057 (SummonChar).
    let (mut w, _) = mundo();
    // Las posiciones del test (60,51 del mapa 1) están bloqueadas: con D-422 el warp termina
    // en la baldosa libre más cercana. Acá se prueba la cuenta del VB6.
    w.opts.posiciones_validas = false;
    user(&mut w, 1, "ElGm", pt::SEMI_DIOS, 50);
    user(&mut w, 2, "Pepe", pt::USER, 60);
    gm(
        &mut w,
        1,
        ClientPacket::GoToChar {
            user_name: "Pepe".into(),
        },
    );
    let p = w.users[1].pos;
    assert_eq!((p.map, p.x, p.y), (1, 60, 51));
    assert!(consola(&recibidos(&mut w, 2))
        .contains(&"ElGm se ha trasportado hacia donde te encuentras.".to_string()));

    w.users[1].pos.x = 40;
    w.users[1].pos.y = 40;
    gm(
        &mut w,
        1,
        ClientPacket::SummonChar {
            user_name: "Pepe".into(),
        },
    );
    let p = w.users[2].pos;
    assert_eq!((p.map, p.x, p.y), (1, 40, 41));
    assert!(consola(&recibidos(&mut w, 2)).contains(&"ElGm te ha trasportado.".to_string()));
}

#[test]
fn carcel_agrega_pena_y_encarcela() {
    // Protocol.bas:7652
    let (mut w, _) = mundo();
    user(&mut w, 1, "ElGm", pt::SEMI_DIOS, 50);
    user(&mut w, 2, "Preso", pt::USER, 60);
    gm(
        &mut w,
        1,
        ClientPacket::Jail {
            user_name: "Preso".into(),
            reason: "Insultos".into(),
            jail_time: 90,
        },
    );
    assert_eq!(
        consola(&recibidos(&mut w, 1)),
        vec!["No podés encarcelar por más de 60 minutos."]
    );
    // El charfile existe: se agrega la pena.
    let cf = w.paths.charfile("Preso");
    std::fs::create_dir_all(cf.parent().unwrap()).unwrap();
    std::fs::write(&cf, "[PENAS]\r\nCant=2\r\n").unwrap();
    gm(
        &mut w,
        1,
        ClientPacket::Jail {
            user_name: "Preso".into(),
            reason: "Insultos".into(),
            jail_time: 5,
        },
    );
    assert_eq!(w.users[2].counters.pena, 5);
    assert_eq!(w.users[2].pos.map, ao_game::worldsave::PRISION.map);
    let f = vb6compat::ini::ProfileFile::load(&cf);
    assert_eq!(f.get("PENAS", "Cant"), "3");
    assert!(f
        .get("PENAS", "P3")
        .starts_with("elgm: CARCEL 5m, MOTIVO: insultos "));
}

#[test]
fn echar_respeta_jerarquia() {
    // Protocol.bas:8780
    let (mut w, _) = mundo();
    user(&mut w, 1, "ElGm", pt::SEMI_DIOS, 50);
    user(&mut w, 2, "ElDios", pt::DIOS, 55);
    user(&mut w, 3, "Pepe", pt::USER, 60);
    gm(
        &mut w,
        1,
        ClientPacket::Kick {
            user_name: "ElDios".into(),
        },
    );
    assert_eq!(
        consola(&recibidos(&mut w, 1)),
        vec!["No podes echar a alguien con jerarquia mayor a la tuya."]
    );
    gm(
        &mut w,
        1,
        ClientPacket::Kick {
            user_name: "Pepe".into(),
        },
    );
    assert!(consola(&recibidos(&mut w, 1)).contains(&"ElGm echo a Pepe.".to_string()));
    assert_eq!(w.users[3].conn_id, -1);
}

#[test]
fn ban_online_escribe_charfile_y_logs() {
    // Admin.bas:403, FileIO.bas:2059
    let (mut w, save) = mundo();
    user(&mut w, 1, "ElGm", pt::SEMI_DIOS, 50);
    user(&mut w, 2, "Pepe", pt::USER, 60);
    gm(
        &mut w,
        1,
        ClientPacket::BanChar {
            user_name: "Pepe".into(),
            reason: "Cheat".into(),
        },
    );
    let f = vb6compat::ini::ProfileFile::load(&w.paths.charfile("Pepe"));
    assert_eq!(f.get("FLAGS", "Ban"), "1");
    assert_eq!(f.get("PENAS", "Cant"), "1");
    assert!(f.get("PENAS", "P1").starts_with("elgm: BAN POR cheat "));
    // LogBan escribe BanDetail.log (no .dat).
    let det = vb6compat::ini::ProfileFile::load(&save.join("logs").join("BanDetail.log"));
    assert_eq!(det.get("Pepe", "BannedBy"), "ElGm");
    assert_eq!(det.get("Pepe", "Reason"), "Cheat");
    let gente = std::fs::read_to_string(save.join("logs").join("GenteBanned.log")).unwrap();
    assert!(gente.contains("Pepe"));
    assert_eq!(w.users[2].conn_id, -1);
    assert!(w.users[1].conn_id != -1);

    // /UNBAN lo revierte.
    gm(
        &mut w,
        1,
        ClientPacket::UnbanChar {
            user_name: "Pepe".into(),
        },
    );
    let f = vb6compat::ini::ProfileFile::load(&w.paths.charfile("Pepe"));
    assert_eq!(f.get("FLAGS", "Ban"), "0");
    assert_eq!(f.get("PENAS", "Cant"), "2");
}

#[test]
fn lluvia_y_trueno() {
    // Protocol.bas:9636
    let (mut w, save) = mundo();
    user(&mut w, 1, "ElGm", pt::SEMI_DIOS, 50);
    gm(&mut w, 1, ClientPacket::RainToggle { trueno: 0 });
    assert!(w.lloviendo);
    let p = recibidos(&mut w, 1);
    assert!(p.iter().any(|p| matches!(p, ServerPacket::RainToggle)));
    gm(&mut w, 1, ClientPacket::RainToggle { trueno: 1 });
    assert!(w.lloviendo);
    let p = recibidos(&mut w, 1);
    assert!(matches!(
        p.as_slice(),
        [ServerPacket::PlayWave {
            wave: 105,
            x: 1..=100,
            y: 1..=100
        }]
    ));
    gm(&mut w, 1, ClientPacket::RainToggle { trueno: 2 });
    assert!(!w.lloviendo);
    let log = std::fs::read_to_string(save.join("logs").join("ElGm.log")).unwrap();
    assert!(log.contains("/LLUVIA\r\n") && log.contains("/TRUENO") && log.contains("/LLUVIA2"));
}

#[test]
fn mensaje_de_servidor_a_todos() {
    // Protocol.bas:9277
    let (mut w, save) = mundo();
    user(&mut w, 1, "ElGm", pt::SEMI_DIOS, 50);
    user(&mut w, 2, "Pepe", pt::USER, 60);
    gm(
        &mut w,
        1,
        ClientPacket::ServerMessage {
            message: "Hola mundo".into(),
        },
    );
    let p = recibidos(&mut w, 2);
    assert!(matches!(
        p.as_slice(),
        [ServerPacket::ConsoleMsg { chat, font_index: 0, .. }] if chat == "Hola mundo"
    ));
    let log = std::fs::read_to_string(save.join("logs").join("ElGm.log")).unwrap();
    assert!(log.contains("Mensaje Broadcast:Hola mundo"));
}

#[test]
fn consultas_de_personaje() {
    // Protocol.bas:8308 (/BAL), 8487 (/STATS), Modulo_UsUaRiOs.bas:939, 1598
    let (mut w, _) = mundo();
    user(&mut w, 1, "ElGm", pt::SEMI_DIOS, 50);
    user(&mut w, 2, "Pepe", pt::USER, 60);
    w.users[2].stats.banco = 1234;
    w.users[2].stats.skill_pts = 7;
    gm(
        &mut w,
        1,
        ClientPacket::RequestCharGold {
            user_name: "Pepe".into(),
        },
    );
    assert_eq!(
        consola(&recibidos(&mut w, 1)),
        vec!["El usuario Pepe tiene 1234 en el banco"]
    );
    gm(
        &mut w,
        1,
        ClientPacket::RequestCharSkills {
            user_name: "Pepe".into(),
        },
    );
    let c = consola(&recibidos(&mut w, 1));
    assert_eq!(c.len(), 1 + 27 + 1);
    assert_eq!(c[0], "Pepe");
    assert_eq!(c[28], " SkillLibres:7");

    // Offline: lee el charfile.
    let cf = w.paths.charfile("Ausente");
    std::fs::create_dir_all(cf.parent().unwrap()).unwrap();
    std::fs::write(&cf, "[STATS]\r\nBANCO=99\r\n").unwrap();
    gm(
        &mut w,
        1,
        ClientPacket::RequestCharGold {
            user_name: "Ausente".into(),
        },
    );
    assert_eq!(
        consola(&recibidos(&mut w, 1)),
        vec![
            "Usuario offline. Leyendo charfile... ",
            "Ausente",
            " Tiene 99 en el banco."
        ]
    );
    // Un consejero no puede.
    w.users[1].flags.privilegios = pt::CONSEJERO;
    gm(
        &mut w,
        1,
        ClientPacket::RequestCharGold {
            user_name: "Pepe".into(),
        },
    );
    assert!(recibidos(&mut w, 1).is_empty());
}

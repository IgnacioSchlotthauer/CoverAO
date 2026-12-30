//! Fase 5.15d: comandos de usuario sueltos de Protocol.bas sobre el mundo real.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use ao_data::consts::player_type;
use ao_game::world::World;
use ao_protocol::{ClientPacket, Reader, ServerPacket};
use ao_server::config::Config;

static N: AtomicU32 = AtomicU32::new(0);

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Servidor")
}

fn mundo() -> (World, PathBuf) {
    let n = N.fetch_add(1, Ordering::SeqCst);
    let save = std::env::temp_dir().join(format!("coverao-ucmd-{n}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&save);
    let toml = format!(
        "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n",
        data_dir(),
        save
    );
    let cfg = Config::from_toml(&toml).unwrap();
    (ao_server::build_world(&cfg).unwrap(), save)
}

fn user(w: &mut World, ui: i16, name: &str) {
    let u = &mut w.users[ui as usize];
    u.flags.user_logged = true;
    u.flags.privilegios = player_type::USER;
    u.name = name.into();
    u.pos.map = 1;
    u.pos.x = 50;
    u.pos.y = 50;
    u.stats.elv = 30;
    if w.last_user < ui {
        w.last_user = ui;
    }
}

/// Textos de consola y de diálogos enviados al usuario (y vacía su buffer).
fn textos(w: &mut World, ui: i16) -> Vec<String> {
    let bytes = w.users[ui as usize].outgoing_data.as_slice().to_vec();
    w.users[ui as usize].outgoing_data.clear();
    let mut r = Reader::new(&bytes);
    let mut out = Vec::new();
    while r.consumed() < bytes.len() {
        match ServerPacket::decode(&mut r).unwrap() {
            Some(ServerPacket::ConsoleMsg { chat, .. }) => out.push(chat),
            Some(ServerPacket::ChatOverHead { chat, .. }) => out.push(chat),
            Some(_) => {}
            None => break,
        }
    }
    out
}

fn cmd(w: &mut World, ui: i16, p: ClientPacket) {
    assert!(w.handle_user_cmd_packet(ui, p).unwrap().is_none());
}

#[test]
fn apuesta_con_el_timbero() {
    // Protocol.bas:6068-6124 (fiel al VB6: con los piratas; D-096 en alineacion.rs)
    let (mut w, save) = mundo();
    w.opts.timbero_apuestas = false;
    user(&mut w, 1, "Jugador");
    w.users[1].stats.gld = 1000;
    let pos = w.users[1].pos;
    let ni = w.spawn_npc(106, pos, false, false).unwrap();
    assert!(ni > 0);
    w.users[1].flags.target_npc = ni;
    let antes = w.apuestas;
    cmd(&mut w, 1, ClientPacket::Gamble { amount: 0 });
    assert_eq!(textos(&mut w, 1), ["El mínimo de apuesta es 1 moneda."]);
    cmd(&mut w, 1, ClientPacket::Gamble { amount: 5001 });
    assert_eq!(textos(&mut w, 1), ["El máximo de apuesta es 5000 monedas."]);
    cmd(&mut w, 1, ClientPacket::Gamble { amount: 100 });
    let gld = w.users[1].stats.gld;
    assert!(gld == 1100 || gld == 900);
    assert_eq!(w.apuestas.jugadas, antes.jugadas + 1);
    if gld == 1100 {
        assert_eq!(w.apuestas.perdidas, antes.perdidas + 100);
    } else {
        assert_eq!(w.apuestas.ganancias, antes.ganancias + 100);
    }
    let dat = std::fs::read_to_string(save.join("Dat").join("apuestas.dat")).unwrap();
    assert!(
        dat.contains(&format!("Jugadas={}", antes.jugadas + 1)),
        "{dat}"
    );
    // Un GM pide el estado: earnings As Integer desborda con los valores reales (R-067).
    w.users[1].flags.privilegios = player_type::DIOS;
    assert!(w
        .handle_user_cmd_packet(1, ClientPacket::RequestAccountState)
        .is_err());
}

#[test]
fn modificar_skills() {
    // Protocol.bas:2977-3031
    let (mut w, _) = mundo();
    user(&mut w, 1, "Aprendiz");
    w.users[1].stats.skill_pts = 10;
    w.users[1].stats.user_skills[0] = 98;
    w.users[1].stats.elv = 40; // D-552: antes del 40 el tope al repartir es el del nivel
    let mut points = [0u8; 27];
    points[0] = 5;
    points[1] = 3;
    cmd(&mut w, 1, ClientPacket::ModifySkills { points });
    assert_eq!(w.users[1].stats.user_skills[0], 100);
    assert_eq!(w.users[1].stats.user_skills[1], 3);
    // 10 - 5 - 3 + (103 - 100) = 5
    assert_eq!(w.users[1].stats.skill_pts, 5);
    // Más puntos de los que tiene: intento de hackeo, se lo desconecta.
    points[1] = 10;
    cmd(&mut w, 1, ClientPacket::ModifySkills { points });
    assert!(!w.users[1].flags.user_logged);
}

#[test]
fn pedido_de_gm_y_cola() {
    // Protocol.bas:5739-5758, ModCola.cls
    let (mut w, _) = mundo();
    user(&mut w, 1, "Perdido");
    user(&mut w, 2, "Otro");
    cmd(&mut w, 1, ClientPacket::GMRequest);
    cmd(&mut w, 2, ClientPacket::GMRequest);
    assert_eq!(w.ayuda.longitud(), 2);
    assert!(w.ayuda.ver_elemento(1).ends_with(" PERDIDO"));
    cmd(&mut w, 1, ClientPacket::GMRequest);
    assert!(textos(&mut w, 1)[1].starts_with("Ya habías mandado un mensaje"));
    assert!(w.ayuda.ver_elemento(2).ends_with(" PERDIDO"));
    // Al cerrarse el usuario se saca de la cola (TCP.bas:1580).
    w.close_socket(1, true);
    assert_eq!(w.ayuda.longitud(), 1);
}

#[test]
fn penas_y_contraseña() {
    // Protocol.bas:5928-5996 y 6003-6060
    let (mut w, save) = mundo();
    user(&mut w, 1, "Juez");
    std::fs::create_dir_all(save.join("Charfile")).unwrap();
    let chr = save.join("Charfile").join("REO.chr");
    std::fs::write(&chr, "[PENAS]\r\nCant=2\r\nP1=uno\r\nP2=dos\r\n").unwrap();
    cmd(
        &mut w,
        1,
        ClientPacket::Punishments {
            name: "R/e:o".into(),
        },
    );
    assert_eq!(textos(&mut w, 1), ["2 - dos", "1 - uno"]);
    cmd(
        &mut w,
        1,
        ClientPacket::Punishments {
            name: "Nadie".into(),
        },
    );
    assert_eq!(textos(&mut w, 1), ["Personaje \"Nadie\" inexistente."]);

    w.users[1].account = "cuenta".into();
    std::fs::create_dir_all(save.join("Cuentas")).unwrap();
    let cnt = save.join("Cuentas").join("CUENTA.cnt");
    std::fs::write(&cnt, "[CUENTA]\r\nPassword=Vieja\r\n").unwrap();
    let cambio = |old: &str, new: &str| ClientPacket::ChangePassword {
        old_pass: old.into(),
        new_pass: new.into(),
    };
    cmd(&mut w, 1, cambio("otra", "nueva"));
    assert!(textos(&mut w, 1)[0].starts_with("La contraseña actual proporcionada no es"));
    cmd(&mut w, 1, cambio("vieja", "nueva"));
    assert_eq!(textos(&mut w, 1), ["La contraseña fue cambiada con éxito"]);
    // D-547: queda con hash.
    let guardada = || vb6compat::ini::get_var(&cnt, "CUENTA", "Password");
    assert!(ao_data::claves::es_hash(&guardada()) && ao_data::claves::verificar(&guardada(), "nueva"));
    // Con hash, la actual se compara tal cual.
    cmd(&mut w, 1, cambio("NUEVA", "otra"));
    assert!(textos(&mut w, 1)[0].starts_with("La contraseña actual proporcionada no es"));
    // VB6 (D-091 apagado): se guarda en mayúsculas (Protocol.bas:6028).
    w.opts.contrasena_respeta_mayusculas = false;
    w.opts.claves_con_hash = false;
    // D-645: hasta tres comprobaciones cada diez segundos.
    cmd(&mut w, 1, cambio("nueva", "otra"));
    assert_eq!(textos(&mut w, 1), ["Esperá unos segundos y probá de nuevo."]);
    let despues = w.get_tick_count().wrapping_add(10_000);
    w.ticks = Box::new(move || despues);
    cmd(&mut w, 1, cambio("nueva", "otra"));
    assert_eq!(textos(&mut w, 1), ["La contraseña fue cambiada con éxito"]);
    assert!(std::fs::read_to_string(&cnt)
        .unwrap()
        .contains("Password=OTRA"));
}

#[test]
fn uptime_ayuda_y_descripcion() {
    // Protocol.bas:5347-5379, GameLogic.bas:613, Protocol.bas:5820
    let (mut w, _) = mundo();
    user(&mut w, 1, "Curioso");
    cmd(&mut w, 1, ClientPacket::UpTime);
    let t = textos(&mut w, 1);
    assert!(
        t[0].starts_with("Server Online: 0 días, 0 horas, 0 minutos, "),
        "{t:?}"
    );
    cmd(&mut w, 1, ClientPacket::Help);
    let t = textos(&mut w, 1);
    assert_eq!(t.len(), 6);
    assert!(t[0].starts_with("* Reglamento del juego"));
    cmd(
        &mut w,
        1,
        ClientPacket::ChangeDescription {
            description: "  Hola  ".into(),
        },
    );
    assert_eq!(w.users[1].desc.as_deref(), Some("Hola"));
}

#[test]
fn encuesta_sin_votaron_dat() {
    // ConsultasPopulares.cls: MailYaVoto abre logs\votaron.dat For Input; si no existe el
    // error lo atrapa doVotar y devuelve "" (R-067).
    let (mut w, save) = mundo();
    user(&mut w, 1, "Votante");
    assert_eq!(w.consulta.numero, 1);
    assert_eq!(w.consulta.nivel_requerido, 10);
    cmd(&mut w, 1, ClientPacket::Inquiry);
    let t = textos(&mut w, 1);
    assert_eq!(t[0], "CONSULTA POPULAR NUMERO 1");
    assert_eq!(t.len(), 8);
    cmd(&mut w, 1, ClientPacket::InquiryVote { opt: 9 });
    assert_eq!(textos(&mut w, 1), ["Esa no es una opcion para votar"]);
    cmd(&mut w, 1, ClientPacket::InquiryVote { opt: 1 });
    assert_eq!(textos(&mut w, 1), [""]);
    // Con el archivo creado, el voto se computa.
    std::fs::create_dir_all(save.join("logs")).unwrap();
    std::fs::write(save.join("logs").join("votaron.dat"), "").unwrap();
    std::fs::create_dir_all(save.join("Charfile")).unwrap();
    cmd(&mut w, 1, ClientPacket::InquiryVote { opt: 1 });
    assert_eq!(textos(&mut w, 1), ["Tu voto ha sido computado. Opcion: 1"]);
    let dat = std::fs::read_to_string(save.join("Dat").join("consultas.dat")).unwrap();
    assert!(dat.contains("V1= 241"), "{dat}");
    cmd(&mut w, 1, ClientPacket::InquiryVote { opt: 1 });
    assert!(textos(&mut w, 1)[0].starts_with("Este personaje ya voto"));
}

#[test]
fn duelo_y_salida() {
    // Protocol.bas:16671-16779 (fiel al VB6: sala en el mapa 1; D-095 en alineacion.rs)
    let (mut w, _) = mundo();
    w.opts.arenas_duelo = false;
    user(&mut w, 1, "Duelista");
    w.users[1].stats.elv = 19;
    cmd(&mut w, 1, ClientPacket::Duelo);
    assert_eq!(textos(&mut w, 1), ["Tienes que ser mayor al nivel 20!!"]);
    w.users[1].stats.elv = 30;
    cmd(&mut w, 1, ClientPacket::SinDuelo);
    assert_eq!(textos(&mut w, 1), ["No estas en Duelo."]);
    w.map_info_mut(1).unwrap().num_users = 0;
    cmd(&mut w, 1, ClientPacket::Duelo);
    assert_eq!(w.users[1].flags.en_duelo, 1);
    assert_eq!(w.users[1].aux_pos.x, 50);
    let p = w.users[1].pos;
    assert!((50..=54).contains(&p.x) && (50..=55).contains(&p.y));
}

#[test]
fn comandos_de_gm_sueltos() {
    // Protocol.bas:11343-11460 y 9216
    let (mut w, _) = mundo();
    user(&mut w, 1, "Dios");
    cmd(&mut w, 1, ClientPacket::ChatColor { r: 1, g: 2, b: 3 });
    assert_eq!(w.users[1].flags.chat_color, 0, "un usuario común no puede");
    w.users[1].flags.privilegios = player_type::DIOS;
    cmd(&mut w, 1, ClientPacket::ChatColor { r: 1, g: 2, b: 3 });
    assert_eq!(w.users[1].flags.chat_color, 0x030201);
    let antes = w.users[1].flags.admin_perseguible;
    cmd(&mut w, 1, ClientPacket::Ignored);
    assert_ne!(w.users[1].flags.admin_perseguible, antes);
    cmd(
        &mut w,
        1,
        ClientPacket::CheckSlot {
            user_name: "Nadie".into(),
            slot: 1,
        },
    );
    assert_eq!(textos(&mut w, 1), ["Usuario offline."]);
    cmd(
        &mut w,
        1,
        ClientPacket::SearchObj {
            user_obj: "zzzzqq".into(),
        },
    );
    assert_eq!(
        textos(&mut w, 1),
        ["No hubo resultados de la busqueda: zzzzqq"]
    );
    let nombre = w.obj(1).unwrap().name.clone();
    cmd(
        &mut w,
        1,
        ClientPacket::SearchObj {
            user_obj: nombre.clone(),
        },
    );
    let t = textos(&mut w, 1);
    assert!(t.last().unwrap().starts_with("Hubo "), "{t:?}");
}

#[test]
fn beta_sube_a_50_y_resetea() {
    // Protocol.bas:16908-16970
    let (mut w, _) = mundo();
    // D-544: apagado si la configuración no lo pide.
    assert!(!w.opts.beta_packet);
    w.opts.beta_packet = true;
    user(&mut w, 1, "Probador");
    let u = &mut w.users[1];
    u.stats.elv = 1;
    u.stats.elu = 300;
    u.stats.exp = 0.0;
    u.clase = ao_data::consts::class::GUERRERO as i32;
    u.stats.max_hp = 20;
    u.stats.min_hp = 20;
    cmd(&mut w, 1, ClientPacket::Beta { arg: 1 });
    assert!(w.users[1].stats.elv >= 50, "nivel {}", w.users[1].stats.elv);
    assert!(w.users[1].stats.user_skills.iter().all(|&s| s == 100));
    cmd(&mut w, 1, ClientPacket::Beta { arg: 2 });
    let st = &w.users[1].stats;
    assert_eq!((st.elv, st.elu, st.max_sta, st.max_hit), (1, 300, 40, 2));
    assert!((16..=21).contains(&st.max_hp));
}

//! Fase 5.15c: el centinela anti-macro (modCentinela.bas) sobre el mundo real.

use std::path::PathBuf;

use ao_data::consts::player_type;
use ao_game::world::World;
use ao_server::config::Config;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Servidor")
}

fn mundo(tag: &str) -> (World, PathBuf) {
    let save = std::env::temp_dir().join(format!("coverao-cent-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&save);
    let toml = format!(
        "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n",
        data_dir(),
        save
    );
    let cfg = Config::from_toml(&toml).unwrap();
    (ao_server::build_world(&cfg).unwrap(), save)
}

fn trabajador(w: &mut World, ui: i16, name: &str) {
    let u = &mut w.users[ui as usize];
    u.flags.user_logged = true;
    u.flags.privilegios = player_type::USER;
    u.counters.trabajando = 3;
    u.name = name.into();
    u.pos.map = 1;
    u.pos.x = 50 + ui;
    u.pos.y = 50;
    if w.last_user < ui {
        w.last_user = ui;
    }
}

#[test]
fn desactivado_no_hace_nada() {
    // modCentinela.bas:250: `If Not centinelaActivado Then Exit Sub`.
    let (mut w, _) = mundo("off");
    trabajador(&mut w, 1, "Macrero");
    w.pasar_minuto_centinela().unwrap();
    assert_eq!(w.centinela.revisando_user_index, 0);
    assert_eq!(w.centinela_npc_index, 0);
}

#[test]
fn responde_la_clave_correcta() {
    // modCentinela.bas:83-118 (GoToNextWorkingChar) y :182-203 (CentinelaCheckClave).
    let (mut w, _) = mundo("ok");
    w.centinela_activado = true;
    trabajador(&mut w, 1, "Minero");
    w.pasar_minuto_centinela().unwrap();
    assert_eq!(w.centinela.revisando_user_index, 1);
    assert_eq!(w.centinela.tiempo_restante, 2);
    assert!((1..=32000).contains(&w.centinela.clave));
    assert!(w.centinela_npc_index > 0, "el NPC 16 debe aparecer");
    // Clave incorrecta: sigue revisando.
    let clave = w.centinela.clave;
    w.centinela_check_clave(1, clave.wrapping_add(1)).unwrap();
    assert_eq!(w.centinela.revisando_user_index, 1);
    assert!(!w.users[1].flags.centinela_ok);
    // Clave correcta.
    w.centinela_check_clave(1, clave).unwrap();
    assert!(w.users[1].flags.centinela_ok);
    assert_eq!(w.centinela.revisando_user_index, 0);
    // El próximo minuto no lo vuelve a elegir: no hay nadie más, se quita el NPC.
    w.pasar_minuto_centinela().unwrap();
    assert_eq!(w.centinela.revisando_user_index, 0);
    assert_eq!(w.centinela_npc_index, 0);
    // DoBackUp → ResetCentinelaInfo vuelve a habilitar la revisión.
    w.reset_centinela_info();
    assert!(!w.users[1].flags.centinela_ok);
}

#[test]
fn banea_si_no_responde_en_dos_minutos() {
    // modCentinela.bas:126-176 (CentinelaFinalCheck) y :249-273 (PasarMinutoCentinela).
    let (mut w, save) = mundo("ban");
    std::fs::create_dir_all(save.join("Charfile")).unwrap();
    w.centinela_activado = true;
    trabajador(&mut w, 1, "Macrero");
    w.pasar_minuto_centinela().unwrap(); // elige
    w.pasar_minuto_centinela().unwrap(); // queda 1 minuto
    assert_eq!(w.centinela.tiempo_restante, 1);
    assert_eq!(w.users[1].flags.ban, 0);
    w.pasar_minuto_centinela().unwrap(); // banea
    assert_eq!(w.users[1].flags.ban, 0, "CloseSocket resetea el slot");
    assert_eq!(w.centinela.revisando_user_index, 0);
    assert_eq!(w.centinela_npc_index, 0);
    let chr = std::fs::read_to_string(save.join("Charfile").join("MACRERO.chr")).unwrap();
    assert!(chr.contains("Ban=1"), "{chr}");
    assert!(chr.contains("Cant=1"), "{chr}");
    assert!(
        chr.contains("P1=CENTINELA : BAN POR MACRO INASISTIDO "),
        "{chr}"
    );
    assert!(save.join("logs").join("Centinela.log").exists());
}

#[test]
fn logout_del_revisado_limpia_estado() {
    // TCP.bas:493-496 y modCentinela.bas:290-300.
    let (mut w, _) = mundo("logout");
    w.centinela_activado = true;
    trabajador(&mut w, 1, "Fugado");
    w.pasar_minuto_centinela().unwrap();
    assert_eq!(w.centinela.revisando_user_index, 1);
    w.close_socket(1, true);
    assert_eq!(w.centinela.revisando_user_index, 0);
    assert_eq!(w.centinela.clave, 0);
    assert_eq!(w.centinela_npc_index, 0);
}

#[test]
fn auditoria_llama_atencion_cada_5_segundos() {
    // frmMain.frm:340-352: centinelSecs cuenta hasta 5 y vuelve a 0.
    let (mut w, _) = mundo("audit");
    for _ in 0..4 {
        w.auditoria_timer();
    }
    assert_eq!(w.centinel_secs, 4);
    w.auditoria_timer();
    assert_eq!(w.centinel_secs, 0);
}

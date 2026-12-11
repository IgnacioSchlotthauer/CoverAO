//! Fase 5.15b: WorldSave/GrabarMapa, cárcel (Encarcelar/PurgarPenas), piquetes y
//! timers de minuto sobre el mundo real cargado desde `Servidor/`.

use std::path::PathBuf;

use ao_game::world::World;
use ao_game::worldsave::{LIBERTAD, PRISION};
use ao_server::config::Config;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Servidor")
}

fn mundo(tag: &str) -> (World, PathBuf) {
    let save = std::env::temp_dir().join(format!("coverao-ws-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&save);
    let toml = format!(
        "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n",
        data_dir(),
        save
    );
    let cfg = Config::from_toml(&toml).unwrap();
    (ao_server::build_world(&cfg).unwrap(), save)
}

fn user(w: &mut World) -> i16 {
    let ui = 1i16;
    let u = &mut w.users[ui as usize];
    u.flags.user_logged = true;
    u.name = "Preso".into();
    u.pos.map = 1;
    u.pos.x = 50;
    u.pos.y = 50;
    if w.last_user < ui {
        w.last_user = ui;
    }
    ui
}

#[test]
fn carcel_y_libertad() {
    // Admin.bas:184-215
    let (mut w, _) = mundo("carcel");
    let ui = user(&mut w);
    w.encarcelar(ui, 2, "").unwrap();
    let p = w.users[ui as usize].pos;
    assert_eq!(p.map, PRISION.map);
    assert_eq!(w.users[ui as usize].counters.pena, 2);
    w.purgar_penas().unwrap();
    assert_eq!(w.users[ui as usize].pos.map, PRISION.map);
    w.purgar_penas().unwrap();
    assert_eq!(w.users[ui as usize].counters.pena, 0);
    assert_eq!(w.users[ui as usize].pos.map, LIBERTAD.map);
}

#[test]
fn worldsave_graba_mapas_con_backup() {
    // Admin.bas:125-170, FileIO.bas:448-575
    let (mut w, save) = mundo("save");
    let m = (1..=w.num_maps())
        .find(|&m| w.map_info(m).unwrap().backup == 1)
        .expect("ningún mapa con BackUp=1");
    w.do_backup();
    assert!(!w.haciendo_bk);
    let base = save.join("WorldBackUp");
    let map = std::fs::read(base.join(format!("Mapa{m}.Map"))).unwrap();
    // MapVersion (2) + cabecera (263) + 4 Integer (8) + 10000 tiles de al menos 3 bytes.
    assert!(map.len() >= 273 + 30_000);
    let inf = std::fs::read(base.join(format!("Mapa{m}.Inf"))).unwrap();
    assert!(inf.len() >= 10 + 10_000);
    let dat = std::fs::read_to_string(base.join(format!("Mapa{m}.dat"))).unwrap();
    let pk = if w.map_info(m).unwrap().pk {
        "Pk=0"
    } else {
        "Pk=1"
    };
    assert!(dat.contains(pk), "{dat}");
    assert!(dat.contains("BackUp= 1"));
    assert!(save.join("logs").join("BackUps.log").exists());
}

#[test]
fn timers_de_minuto_no_fallan() {
    let (mut w, save) = mundo("timers");
    let _ = user(&mut w);
    for _ in 0..3 {
        w.auto_save_timer();
        w.kill_log_timer();
        w.piquete_timer();
        w.fx_timer();
    }
    assert_eq!(w.auto_save.minutos, 3);
    assert!(save.join("logs").join("numusers.log").exists());
}

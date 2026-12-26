//! Fase 5.15: efectos del GameTimer por usuario (General.bas:968-1214,
//! frmMain.frm:532-650) sobre el mundo real cargado desde `Servidor/`.

use std::path::PathBuf;

use ao_game::world::World;
use ao_server::config::Config;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Servidor")
}

fn mundo() -> World {
    use std::sync::atomic::{AtomicU32, Ordering};
    static N: AtomicU32 = AtomicU32::new(0);
    let n = N.fetch_add(1, Ordering::SeqCst);
    let save = std::env::temp_dir().join(format!("coverao-efectos-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&save);
    let toml = format!(
        "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n",
        data_dir(),
        save
    );
    let cfg = Config::from_toml(&toml).unwrap();
    ao_server::build_world(&cfg).unwrap()
}

fn user(w: &mut World) -> i16 {
    let ui = 1i16;
    let u = &mut w.users[ui as usize];
    u.flags.user_logged = true;
    u.name = "Efectos".into();
    u.pos.map = 1;
    u.pos.x = 50;
    u.pos.y = 50;
    u.flags.privilegios = 1;
    u.stats.max_hp = 100;
    u.stats.min_hp = 100;
    u.stats.max_sta = 100;
    u.stats.min_sta = 100;
    u.stats.min_agu = 100;
    u.stats.min_ham = 100;
    if w.last_user < ui {
        w.last_user = ui;
    }
    ui
}

#[test]
fn hambre_y_sed_bajan_de_a_10() {
    // General.bas:1146-1182: al superar el intervalo baja 10 y avisa.
    let mut w = mundo();
    let ui = user(&mut w);
    let iv = w.data.server_ini.intervalos.intervalo_sed;
    w.users[ui as usize].counters.agua_counter = iv;
    let mut enviar = false;
    w.hambre_y_sed(ui, &mut enviar);
    assert!(enviar);
    assert_eq!(w.users[ui as usize].stats.min_agu, 90);
    assert_eq!(w.users[ui as usize].counters.agua_counter, 0);
    // Un GM no tiene hambre ni sed.
    w.users[ui as usize].flags.privilegios = 0x10;
    w.users[ui as usize].counters.agua_counter = iv;
    let mut enviar = false;
    w.hambre_y_sed(ui, &mut enviar);
    assert!(!enviar);
    assert_eq!(w.users[ui as usize].stats.min_agu, 90);
}

#[test]
fn veneno_quita_entre_1_y_5() {
    // General.bas:1110-1124
    let mut w = mundo();
    let ui = user(&mut w);
    let iv = w.data.server_ini.intervalos.intervalo_veneno;
    w.users[ui as usize].counters.veneno = iv;
    w.efecto_veneno(ui).unwrap();
    let hp = w.users[ui as usize].stats.min_hp;
    assert!((95..=99).contains(&hp), "hp = {hp}");
    assert_eq!(w.users[ui as usize].counters.veneno, 0);
}

#[test]
fn sanar_usa_max_sta() {
    // General.bas:1184-1206: RandomNumber(2, Porcentaje(MaxSta, 5)).
    let mut w = mundo();
    let ui = user(&mut w);
    {
        let u = &mut w.users[ui as usize];
        u.stats.min_hp = 10;
        u.stats.max_sta = 40; // 5% = 2 ⇒ siempre cura 2
        u.counters.hp_counter = 5;
    }
    let mut enviar = false;
    w.sanar(ui, &mut enviar, 5).unwrap();
    assert!(enviar);
    assert_eq!(w.users[ui as usize].stats.min_hp, 12);
}

#[test]
fn paralisis_y_ceguera_vencen() {
    let mut w = mundo();
    let ui = user(&mut w);
    {
        let u = &mut w.users[ui as usize];
        u.flags.paralizado = 1;
        u.counters.paralisis = 1;
        u.flags.ceguera = 1;
        u.counters.ceguera = 0;
    }
    w.efecto_paralisis_user(ui);
    assert_eq!(w.users[ui as usize].flags.paralizado, 1);
    w.efecto_paralisis_user(ui);
    assert_eq!(w.users[ui as usize].flags.paralizado, 0);
    w.efecto_cegue_estu(ui);
    assert_eq!(w.users[ui as usize].flags.ceguera, 0);
}

#[test]
fn hay_agua_usa_capas_1_y_2() {
    // General.bas:99-110: Graphic(1) en los rangos de agua y Graphic(2) = 0.
    let w = mundo();
    let mut agua = 0;
    for m in 1..=w.num_maps().min(60) {
        for y in 1..=100i16 {
            for x in 1..=100i16 {
                let Ok(t) = w.tile(m, x, y) else { continue };
                let g1 = t.graphic[0];
                let esperado = ((1505..=1520).contains(&g1)
                    || (5665..=5680).contains(&g1)
                    || (13547..=13562).contains(&g1))
                    && t.graphic[1] == 0;
                assert_eq!(w.hay_agua(m, x, y), esperado, "mapa {m} ({x},{y})");
                if esperado {
                    agua += 1;
                }
            }
        }
    }
    assert!(agua > 0, "ningún tile de agua en los primeros mapas");
}

//! Fase 5.11: enlistar, recompensar y retirarse de la Armada Real frente a
//! un NPC noble (ModFacciones.bas, Protocol.bas:5195-5320, 6214).

use std::path::PathBuf;

use ao_game::world::World;
use ao_server::config::Config;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Servidor")
}

fn mundo() -> World {
    let save = std::env::temp_dir().join(format!("coverao-fac-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&save);
    let toml = format!(
        "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n",
        data_dir(),
        save
    );
    let cfg = Config::from_toml(&toml).unwrap();
    ao_server::build_world(&cfg).unwrap()
}

#[test]
fn armada_real_enlistar_recompensa_retiro() {
    let mut w = mundo();
    let ni = (1..=w.last_npc)
        .find(|&i| w.npcs[i as usize].flags.npc_active)
        .expect("no hay NPCs");
    // Lo convertimos en noble de la Armada (eNPCType.Noble = 5, Faccion = 1).
    w.npcs[ni as usize].npc_type = 5;
    w.npcs[ni as usize].flags.faccion = 1;
    let ui = 1i16;
    {
        let pos = w.npcs[ni as usize].pos;
        let u = &mut w.users[ui as usize];
        u.flags.user_logged = true;
        u.name = "Soldado".into();
        u.pos = pos;
        u.flags.target_npc = ni;
        u.clase = 3; // Guerrero
        u.raza = 1; // Humano
        u.stats.elv = 30;
        u.faccion.ciudadano = 1;
        u.faccion.renegados_matados = 10;
    }
    if w.last_user < ui {
        w.last_user = ui;
    }

    // 10 matados < 15: no lo acepta (ModFacciones.bas:173).
    w.handle_enlist(ui).unwrap();
    assert_eq!(w.users[ui as usize].faccion.armada_real, 0);

    w.users[ui as usize].faccion.caos_matados = 5;
    w.handle_enlist(ui).unwrap();
    let u = &w.users[ui as usize];
    assert_eq!(u.faccion.armada_real, 1);
    assert_eq!(u.faccion.ciudadano, 0);
    assert_eq!(u.faccion.rango, 1);
    // Guerrero humano: 1548 (ModFacciones.bas:205).
    assert!(u.invent.object.iter().any(|o| o.obj_index == 1548));

    // Rango 1 pide 25 (matadosArmada): con 15 no sube.
    w.handle_reward(ui).unwrap();
    assert_eq!(w.users[ui as usize].faccion.rango, 1);
    w.users[ui as usize].faccion.republicanos_matados = 10;
    w.handle_reward(ui).unwrap();
    assert_eq!(w.users[ui as usize].faccion.rango, 2);

    // Retirarse: vuelve a ciudadano y pierde los ítems faccionarios.
    w.handle_leave_faction(ui).unwrap();
    let u = &w.users[ui as usize];
    assert_eq!(u.faccion.armada_real, 0);
    assert_eq!(u.faccion.ciudadano, 1);
    assert_eq!(u.faccion.rango, 0);
    assert!(!u.invent.object.iter().any(|o| o.obj_index == 1548));
}

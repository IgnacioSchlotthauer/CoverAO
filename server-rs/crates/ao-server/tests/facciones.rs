//! Fase 5.11: enlistar, recompensar y retirarse de la Armada Real frente a
//! un NPC noble (ModFacciones.bas, Protocol.bas:5195-5320, 6214).

use std::path::PathBuf;

use ao_game::world::World;
use ao_server::config::Config;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Servidor")
}

fn mundo() -> World {
    // Las tablas de muertes del VB6 (los méritos de D-465 se prueban en `alineacion.rs`).
    mundo_con("", "rangos_faccion_v2 = false")
}

fn mundo_con(sufijo: &str, compat: &str) -> World {
    let save = std::env::temp_dir().join(format!("coverao-fac-{}{sufijo}", std::process::id()));
    let _ = std::fs::remove_dir_all(&save);
    let toml = format!(
        "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n[compat]\n{compat}\n",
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
        u.stats.elv = 40;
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

    // D-651: el que entró cuando se pedía menos nivel no podría volver, así que confirma.
    let nivel = std::mem::replace(&mut w.users[ui as usize].stats.elv, 30);
    w.opts.nivel_enlistarse = 40;
    w.handle_leave_faction(ui).unwrap();
    assert_eq!(w.users[ui as usize].faccion.armada_real, 1);
    w.users[ui as usize].stats.elv = nivel;
    w.users[ui as usize].flags.retirar_pedido = 0;

    // Retirarse: vuelve a ciudadano y pierde los ítems faccionarios.
    w.handle_leave_faction(ui).unwrap();
    let u = &w.users[ui as usize];
    assert_eq!(u.faccion.armada_real, 0);
    assert_eq!(u.faccion.ciudadano, 1);
    assert_eq!(u.faccion.rango, 0);
    assert!(!u.invent.object.iter().any(|o| o.obj_index == 1548));
}

/// D-086: chequeos de AO 0.13 al enlistarse (ao-server ModFacciones.bas `EnlistarArmadaReal`:
/// `CiudadanosMatados > 0` y `Reenlistadas > 4`). El VB6 de CoverAO (ModFacciones.bas:151-185)
/// no los tiene, aunque los GMs y los clanes escriben `Reenlistadas = 200` al echar a alguien
/// en forma definitiva (Protocol.bas:10937, :11011).
#[test]
fn armada_real_reenlistadas_y_ciudadanos_matados() {
    use vb6compat::ini::{get_var, write_var};
    for (sufijo, compat, d086) in [
        ("-d086", "", true),
        ("-vb6", "facciones_013 = false", false),
    ] {
        let mut w = mundo_con(sufijo, compat);
        let ni = (1..=w.last_npc)
            .find(|&i| w.npcs[i as usize].flags.npc_active)
            .expect("no hay NPCs");
        w.npcs[ni as usize].npc_type = 5;
        w.npcs[ni as usize].flags.faccion = 1;
        let ui = 1i16;
        {
            let pos = w.npcs[ni as usize].pos;
            let u = &mut w.users[ui as usize];
            u.flags.user_logged = true;
            u.name = "Recluta".into();
            u.pos = pos;
            u.flags.target_npc = ni;
            u.clase = 3;
            u.raza = 1;
            u.stats.elv = 40;
            u.faccion.ciudadano = 1;
            u.faccion.renegados_matados = 15;
            u.faccion.ciudadanos_matados = 1;
        }
        if w.last_user < ui {
            w.last_user = ui;
        }
        let cf = w.paths.charfile("Recluta");
        std::fs::create_dir_all(cf.parent().unwrap()).unwrap();
        // Mató a un ciudadano: con D-086 no entra.
        w.handle_enlist(ui).unwrap();
        assert_eq!(w.users[ui as usize].faccion.armada_real, u8::from(!d086));
        if !d086 {
            // VB6: entra con 200 reenlistadas y ciudadanos matados; no anota nada.
            w.handle_leave_faction(ui).unwrap();
            write_var(&cf, "FACCIONES", "Reenlistadas", Some("200")).unwrap();
            w.handle_enlist(ui).unwrap();
            assert_eq!(w.users[ui as usize].faccion.armada_real, 1);
            assert_eq!(get_var(&cf, "FACCIONES", "Reenlistadas"), "200");
            continue;
        }
        w.users[ui as usize].faccion.ciudadanos_matados = 0;
        w.handle_enlist(ui).unwrap();
        assert_eq!(w.users[ui as usize].faccion.armada_real, 1);
        // Primera vez: Reenlistadas = 1 y los datos de ingreso que muestra /INFO.
        assert_eq!(get_var(&cf, "FACCIONES", "Reenlistadas"), "1");
        assert_eq!(get_var(&cf, "FACCIONES", "NivelIngreso"), "40");
        assert_eq!(get_var(&cf, "FACCIONES", "MatadosIngreso"), "0");
        assert!(!get_var(&cf, "FACCIONES", "FechaIngreso").is_empty());
        // Retirarse y volver: 2.
        w.handle_leave_faction(ui).unwrap();
        w.handle_enlist(ui).unwrap();
        assert_eq!(w.users[ui as usize].faccion.armada_real, 1);
        assert_eq!(get_var(&cf, "FACCIONES", "Reenlistadas"), "2");
        // Con 5 (más de 4) ya no entra.
        w.handle_leave_faction(ui).unwrap();
        write_var(&cf, "FACCIONES", "Reenlistadas", Some("5")).unwrap();
        w.handle_enlist(ui).unwrap();
        assert_eq!(w.users[ui as usize].faccion.armada_real, 0);
        assert_eq!(get_var(&cf, "FACCIONES", "Reenlistadas"), "5");
        // Expulsión definitiva de un GM (200): tampoco.
        write_var(&cf, "FACCIONES", "Reenlistadas", Some("200")).unwrap();
        w.handle_enlist(ui).unwrap();
        assert_eq!(w.users[ui as usize].faccion.armada_real, 0);
    }
}

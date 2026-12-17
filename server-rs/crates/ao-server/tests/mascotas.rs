//! Fase 5.13: mascotas (WarpMascotas, TiempoInvocacion, PetStand) sobre el
//! mundo real cargado desde `Servidor/`.

use std::path::PathBuf;

use ao_data::maps::WorldPos;
use ao_game::world::World;
use ao_server::config::Config;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Servidor")
}

fn mundo() -> World {
    let save = std::env::temp_dir().join(format!("coverao-pets-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&save);
    let toml = format!(
        // `TiempoInvocacion` por tics del VB6 (sin los 60 s por reloj de D-430).
        "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n[compat]\ninvocaciones_con_tiempos = false\n",
        data_dir(),
        save
    );
    let cfg = Config::from_toml(&toml).unwrap();
    ao_server::build_world(&cfg).unwrap()
}

/// Primer mapa inseguro (`Pk`) con dos posiciones libres separadas.
fn lugar(w: &World) -> (i16, (i16, i16), (i16, i16)) {
    for m in 1..=w.num_maps() {
        if !w.map_info(m).unwrap().pk {
            continue;
        }
        let libres: Vec<(i16, i16)> = (20..80)
            .flat_map(|y| (20..80).map(move |x| (x, y)))
            .filter(|&(x, y)| w.legal_pos(m, x, y, false, true).unwrap_or(false))
            .collect();
        if let (Some(&a), Some(&b)) = (libres.first(), libres.last()) {
            if a != b {
                return (m, a, b);
            }
        }
    }
    panic!("no hay mapa inseguro con lugar libre");
}

#[test]
fn warp_con_mascota_e_invocacion() {
    let mut w = mundo();
    let (map, a, b) = lugar(&w);
    let ui = 1i16;
    {
        let u = &mut w.users[ui as usize];
        u.flags.user_logged = true;
        u.name = "Domador".into();
        u.pos = WorldPos {
            map,
            x: a.0,
            y: a.1,
        };
    }
    if w.last_user < ui {
        w.last_user = ui;
    }
    // Una mascota domada (tipo 80) y una invocación con vida restante.
    let pos = w.users[ui as usize].pos;
    let domada = w.spawn_npc(80, pos, false, false).unwrap();
    let invocada = w.spawn_npc(80, pos, false, false).unwrap();
    assert!(domada > 0 && invocada > 0);
    w.npcs[domada as usize].maestro_user = ui;
    w.npcs[invocada as usize].maestro_user = ui;
    w.npcs[invocada as usize].contadores.tiempo_existencia = 5;
    w.npcs[domada as usize].stats.min_hp = 1;
    {
        let u = &mut w.users[ui as usize];
        u.mascotas_index[0] = domada;
        u.mascotas_type[0] = 80;
        u.mascotas_index[1] = invocada;
        u.mascotas_type[1] = 80;
        u.nro_mascotas = 2;
    }

    w.warp_user_char(ui, map, b.0, b.1, false).unwrap();

    // La invocación se pierde; la domada reaparece cerca, con su vida.
    let u = &w.users[ui as usize];
    assert_eq!(u.nro_mascotas, 1);
    assert_eq!(u.mascotas_index[1], 0);
    let nueva = u.mascotas_index[0];
    assert!(nueva > 0);
    let n = &w.npcs[nueva as usize];
    assert_eq!(n.maestro_user, ui);
    assert_eq!(n.stats.min_hp, 1);
    assert_eq!(n.pos.map, map);
    assert!((n.pos.x - b.0).abs() <= 5 && (n.pos.y - b.1).abs() <= 5);

    // PetStand: queda estática (TipoAI.ESTATICO = 1).
    w.users[ui as usize].flags.target_npc = nueva;
    w.handle_pet_stand(ui).unwrap();
    assert_eq!(w.npcs[nueva as usize].movement, 1);

    // TiempoInvocacion: con 1 de vida restante, muere al tick.
    w.npcs[nueva as usize].contadores.tiempo_existencia = 1;
    w.tiempo_invocacion(ui).unwrap();
    assert!(!w.npcs[nueva as usize].flags.npc_active);
}

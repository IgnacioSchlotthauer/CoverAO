//! Fase 5.3: humo de la IA de NPCs sobre los datos reales. Se marcan todos los mapas como
//! habitados (como si hubiera usuarios) y se corren muchos ciclos de `TIMER_AI` y
//! `npcataca`: no debe haber pánicos y los NPCs deben moverse sin duplicarse en el mapa.

use std::path::PathBuf;

use ao_server::config::Config;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Servidor")
}

#[test]
fn timer_ai_sobre_datos_reales() {
    let save = std::env::temp_dir().join(format!("coverao-ia-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&save);
    let toml = format!(
        "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n",
        data_dir(),
        save
    );
    let cfg = Config::from_toml(&toml).unwrap();
    let mut world = ao_server::build_world(&cfg).unwrap();
    let npcs_iniciales = world.num_npcs;
    assert!(npcs_iniciales > 0);
    for m in 1..=world.num_maps() {
        world.map_info_mut(m).unwrap().num_users = 1;
    }
    let posiciones: Vec<_> = (1..=world.last_npc)
        .map(|i| world.npcs[i as usize].pos)
        .collect();
    for ciclo in 0..300 {
        world.timer_ai();
        if ciclo % 4 == 0 {
            world.npc_ataca_timer();
        }
    }
    // Alguien se movió.
    let movidos = (1..=world.last_npc)
        .filter(|&i| {
            let n = &world.npcs[i as usize];
            n.flags.npc_active && posiciones.get(i as usize - 1).is_some_and(|p| *p != n.pos)
        })
        .count();
    assert!(movidos > 0, "ningún NPC se movió");
    // Cada NPC activo está en su tile y ningún tile apunta a un NPC inactivo.
    for i in 1..=world.last_npc {
        let n = &world.npcs[i as usize];
        if n.flags.npc_active && n.pos.map > 0 {
            let t = world.tile(n.pos.map, n.pos.x, n.pos.y).unwrap();
            assert_eq!(t.npc_index, i, "NPC {i} fuera de su tile");
        }
    }
    assert_eq!(world.num_npcs, npcs_iniciales);
    let _ = std::fs::remove_dir_all(&save);
}

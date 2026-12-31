//! Fase 5.9: oficios y acciones sobre los datos reales de `Servidor/`.

use std::path::PathBuf;

use ao_game::world::World;
use ao_server::config::Config;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Servidor")
}

fn mundo(tag: &str) -> (World, PathBuf) {
    let save = std::env::temp_dir().join(format!("coverao-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&save);
    let toml = format!(
        "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n",
        data_dir(),
        save
    );
    let cfg = Config::from_toml(&toml).unwrap();
    (ao_server::build_world(&cfg).unwrap(), save)
}

fn user_en(w: &mut World, map: i16, x: i16, y: i16) -> i16 {
    let ui = 1i16;
    let u = &mut w.users[ui as usize];
    u.flags.user_logged = true;
    u.name = "Obrero".into();
    u.pos.map = map;
    u.pos.x = x;
    u.pos.y = y;
    u.stats.min_sta = 100;
    u.stats.max_sta = 100;
    if w.last_user < ui {
        w.last_user = ui;
    }
    ui
}

/// Acciones.bas:267 — doble click sobre una puerta la abre/cierra y cambia el bloqueo.
#[test]
fn abrir_y_cerrar_puerta() {
    let (mut w, save) = mundo("puerta");
    // Primera puerta sin llave de cualquier mapa.
    let mut hallada = None;
    'busca: for m in 1..=w.num_maps() {
        for y in 2..=99 {
            for x in 2..=99 {
                let oi = w.tile(m, x, y).unwrap().obj_info.obj_index;
                if oi > 0 {
                    let d = w.data.objs.get(oi as i32).unwrap();
                    if d.obj_type == 6 && d.llave == 0 && d.index_abierta > 0 && d.index_cerrada > 0
                    {
                        hallada = Some((m, x, y, oi));
                        break 'busca;
                    }
                }
            }
        }
    }
    let (m, x, y, oi) = hallada.expect("no hay puertas en los mapas");
    let cerrada = w.data.objs.get(oi as i32).unwrap().cerrada == 1;
    let ui = user_en(&mut w, m, x, y + 1);
    w.accion(ui, m, x, y).unwrap();
    let nuevo = w.tile(m, x, y).unwrap().obj_info.obj_index;
    let d = w.data.objs.get(oi as i32).unwrap();
    if cerrada {
        assert_eq!(nuevo, d.index_abierta);
        assert_eq!(w.tile(m, x, y).unwrap().blocked, 0);
    } else {
        assert_eq!(nuevo, d.index_cerrada);
        assert_eq!(w.tile(m, x, y).unwrap().blocked, 1);
    }
    assert_eq!(w.users[ui as usize].flags.target_obj, nuevo);
    // Segundo doble click: vuelve al estado original.
    w.accion(ui, m, x, y).unwrap();
    let vuelta = w.tile(m, x, y).unwrap().obj_info.obj_index;
    let d2 = w.data.objs.get(nuevo as i32).unwrap();
    assert_eq!(
        vuelta,
        if cerrada {
            d2.index_cerrada
        } else {
            d2.index_abierta
        }
    );
    let _ = std::fs::remove_dir_all(&save);
}

/// D-452: no se puede cerrar una puerta con alguien parado en ella (en el VB6 sí,
/// y el que quedaba adentro salía igual). Con la opción apagada, como el VB6.
#[test]
fn no_se_cierra_la_puerta_con_alguien_adentro() {
    let (mut w, save) = mundo("puerta-ocupada");
    let mut hallada = None;
    'busca: for m in 1..=w.num_maps() {
        for y in 2..=99 {
            for x in 2..=99 {
                let oi = w.tile(m, x, y).unwrap().obj_info.obj_index;
                if oi > 0 {
                    let d = w.data.objs.get(oi as i32).unwrap();
                    if d.obj_type == 6 && d.llave == 0 && d.cerrada == 0 && d.index_cerrada > 0 {
                        hallada = Some((m, x, y, oi));
                        break 'busca;
                    }
                }
            }
        }
    }
    let (m, x, y, oi) = hallada.expect("no hay puertas abiertas en los mapas");
    let ui = user_en(&mut w, m, x, y);
    w.tile_mut(m, x, y).unwrap().user_index = ui;
    assert!(w.opts.puerta_no_cierra_ocupada);
    w.accion(ui, m, x, y).unwrap();
    assert_eq!(w.tile(m, x, y).unwrap().obj_info.obj_index, oi, "la puerta no se cierra");
    assert_eq!(w.tile(m, x, y).unwrap().blocked, 0);
    // Parado en la baldosa de al lado (la otra hoja) tampoco.
    w.tile_mut(m, x, y).unwrap().user_index = 0;
    w.tile_mut(m, x - 1, y).unwrap().user_index = ui;
    w.users[ui as usize].pos.x = x - 1;
    w.accion(ui, m, x, y).unwrap();
    assert_eq!(w.tile(m, x, y).unwrap().obj_info.obj_index, oi);
    // Con la opción apagada se cierra igual que en el VB6.
    w.opts.puerta_no_cierra_ocupada = false;
    w.accion(ui, m, x, y).unwrap();
    assert_ne!(w.tile(m, x, y).unwrap().obj_info.obj_index, oi);
    assert_eq!(w.tile(m, x, y).unwrap().blocked, 1);
    let _ = std::fs::remove_dir_all(&save);
}

/// Trabajo.bas:360 — herrería: consume lingotes y energía, entrega el ítem.
#[test]
fn herreria_construye() {
    let (mut w, save) = mundo("herreria");
    let item = *w
        .data
        .armas_herrero
        .iter()
        .find(|&&i| {
            let d = w.data.objs.get(i as i32).unwrap();
            d.sk_herreria > 0 && d.ling_h > 0 && d.ling_p == 0 && d.ling_o == 0
        })
        .expect("sin armas de herrero sólo de hierro");
    let d = w.data.objs.get(item as i32).unwrap().clone();
    let ui = user_en(&mut w, 1, 50, 50);
    {
        let u = &mut w.users[ui as usize];
        u.clase = 12; // Herrero
        u.stats.user_skills[22 - 1] = 100;
        u.invent.object[0].obj_index = 386;
        u.invent.object[0].amount = d.ling_h + 5;
        u.invent.nro_items = 1;
    }
    w.handle_craft_blacksmith(ui, item).unwrap();
    let u = &w.users[ui as usize];
    assert_eq!(u.invent.object[0].amount, 5, "no consumió los lingotes");
    assert_eq!(u.stats.min_sta, 98, "energía de herrero = 2");
    assert!(
        u.invent
            .object
            .iter()
            .any(|o| o.obj_index == item && o.amount == 1),
        "no entregó el ítem"
    );
    // D-646: con la misma herrería, otra clase hace sólo lo que le muestra la ventana.
    let dificil = *w.data.armas_herrero.iter().max_by_key(|&&i| w.data.objs.get(i as i32).unwrap().sk_herreria).unwrap();
    let o = w.data.objs.get(dificil as i32).unwrap().clone();
    for (clase, hace) in [(3, 0), (12, 1)] {
        let u = &mut w.users[ui as usize];
        u.clase = clase;
        u.stats.min_sta = 100;
        u.stats.user_skills[22 - 1] = o.sk_herreria as u8;
        for (k, (oi, n)) in [(386, o.ling_h), (387, o.ling_p), (388, o.ling_o)].into_iter().enumerate() {
            (u.invent.object[k + 5].obj_index, u.invent.object[k + 5].amount) = if n > 0 { (oi, n) } else { (0, 0) };
        }
        w.handle_craft_blacksmith(ui, dificil).unwrap();
        let hay = w.users[ui as usize].invent.object.iter().filter(|x| x.obj_index == dificil).count();
        assert_eq!(hay, hace, "clase {clase}");
        w.users[ui as usize].stats.min_sta = 98;
        w.users[ui as usize].invent.object[5..8].iter_mut().for_each(|o| (o.obj_index, o.amount) = (0, 0));
    }
    // Sin lingotes suficientes no construye.
    w.users[ui as usize].invent.object[0].amount = 0;
    w.users[ui as usize].invent.object[0].obj_index = 0;
    w.handle_craft_blacksmith(ui, item).unwrap();
    assert_eq!(w.users[ui as usize].stats.min_sta, 98);
    let _ = std::fs::remove_dir_all(&save);
}

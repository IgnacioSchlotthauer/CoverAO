//! Fases 5.7/5.8: compra/venta a un NPC comerciante real y banco (ítems y oro) sobre los
//! datos reales de `Servidor/`, llamando directo a la lógica de `World`.

use std::path::PathBuf;

use ao_game::comercio::{descuento, precio_compra, precio_venta};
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

/// Deja el slot 1 de usuarios como un PJ logueado al lado del NPC `ni`.
fn preparar_user(w: &mut World, ni: i16) -> i16 {
    let ui = 1i16;
    let pos = w.npcs[ni as usize].pos;
    let u = &mut w.users[ui as usize];
    u.flags.user_logged = true;
    u.name = "Comprador".into();
    u.pos = pos;
    u.flags.target_npc = ni;
    u.stats.gld = 100_000;
    if w.last_user < ui {
        w.last_user = ui;
    }
    ui
}

#[test]
fn banco_items_y_oro() {
    let (mut w, save) = mundo("banco");
    let ni = (1..=w.last_npc)
        .find(|&i| w.npcs[i as usize].flags.npc_active && w.npcs[i as usize].npc_type == 4)
        .expect("no hay banquero");
    let ui = preparar_user(&mut w, ni);
    {
        let u = &mut w.users[ui as usize];
        u.invent.object[0].obj_index = 1;
        u.invent.object[0].amount = 10;
        u.invent.nro_items = 1;
    }
    w.handle_bank_start(ui).unwrap();
    assert!(w.users[ui as usize].flags.comerciando);

    w.handle_bank_deposit(ui, 1, 4).unwrap();
    let u = &w.users[ui as usize];
    assert_eq!(u.invent.object[0].amount, 6);
    assert_eq!(u.banco_invent.object[0].obj_index, 1);
    assert_eq!(u.banco_invent.object[0].amount, 4);
    assert_eq!(u.banco_invent.nro_items, 1);

    // Pide más de lo que hay: se recorta a 4 (modBanco.bas:103).
    w.handle_bank_extract_item(ui, 1, 50).unwrap();
    let u = &w.users[ui as usize];
    assert_eq!(u.invent.object[0].amount, 10);
    assert_eq!(u.banco_invent.object[0].obj_index, 0);
    assert_eq!(u.banco_invent.nro_items, 0);

    // Oro.
    w.handle_bank_deposit_gold(ui, 30_000).unwrap();
    assert_eq!(w.users[ui as usize].stats.gld, 70_000);
    assert_eq!(w.users[ui as usize].stats.banco, 30_000);
    w.handle_bank_extract_gold(ui, 50_000).unwrap();
    assert_eq!(w.users[ui as usize].stats.banco, 30_000);
    w.handle_bank_extract_gold(ui, 10_000).unwrap();
    assert_eq!(w.users[ui as usize].stats.gld, 80_000);
    assert_eq!(w.users[ui as usize].stats.banco, 20_000);
    let _ = std::fs::remove_dir_all(&save);
}

#[test]
fn comprar_y_vender_a_npc() {
    let (mut w, save) = mundo("comercio");
    // Un NPC comerciante con algún ítem vendible de valor > 0.
    let (ni, slot) = (1..=w.last_npc)
        .filter(|&i| {
            let n = &w.npcs[i as usize];
            n.flags.npc_active && n.comercia == 1
        })
        .find_map(|i| {
            let n = &w.npcs[i as usize];
            n.invent.object.iter().enumerate().find_map(|(s, o)| {
                let d = w.data.objs.get(o.obj_index as i32).ok()?;
                (o.obj_index > 0 && o.amount > 1 && d.valor > 0 && d.newbie == 0)
                    .then_some((i, s as u8 + 1))
            })
        })
        .expect("no hay NPC comerciante");
    let ui = preparar_user(&mut w, ni);
    let oi = w.npcs[ni as usize].invent.object[slot as usize - 1].obj_index;
    let valor = w.data.objs.get(oi as i32).unwrap().valor;
    let stock = w.npcs[ni as usize].invent.object[slot as usize - 1].amount;

    // Sin modo comercio no compra.
    w.handle_commerce_buy(ui, slot, 1).unwrap();
    assert_eq!(w.users[ui as usize].stats.gld, 100_000);

    w.handle_commerce_start(ui).unwrap();
    assert!(w.users[ui as usize].flags.comerciando);
    w.handle_commerce_buy(ui, slot, 1).unwrap();
    let precio = precio_compra(valor, descuento(0), 1).unwrap();
    assert_eq!(w.users[ui as usize].stats.gld, 100_000 - precio);
    assert_eq!(w.users[ui as usize].invent.object[0].obj_index, oi);
    assert_eq!(w.users[ui as usize].invent.object[0].amount, 1);
    assert_eq!(
        w.npcs[ni as usize].invent.object[slot as usize - 1].amount,
        stock - 1
    );

    // Vender (si el NPC compra ese tipo de objeto).
    let tipo = w.npcs[ni as usize].tipo_items as i32;
    let d = w.data.objs.get(oi as i32).unwrap();
    if (tipo == d.obj_type || tipo == 1000) && d.real != 1 && d.caos != 1 {
        let antes = w.users[ui as usize].stats.gld;
        w.handle_commerce_sell(ui, 1, 1).unwrap();
        assert_eq!(
            w.users[ui as usize].stats.gld,
            antes + precio_venta(valor, 1).unwrap()
        );
        assert_eq!(w.users[ui as usize].invent.object[0].obj_index, 0);
        assert_eq!(
            w.npcs[ni as usize].invent.object[slot as usize - 1].amount,
            stock
        );
    }
    w.handle_commerce_end(ui);
    assert!(!w.users[ui as usize].flags.comerciando);
    let _ = std::fs::remove_dir_all(&save);
}

//! Fase 5.14b: comandos de GM 176-238 (Protocol.bas:10234-12960, 16975) sobre el mundo
//! real cargado desde `Servidor/`.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use ao_data::consts::player_type as pt;
use ao_game::world::World;
use ao_protocol::ClientPacket;
use ao_server::config::Config;
use vb6compat::VbError;

static N: AtomicU32 = AtomicU32::new(0);

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Servidor")
}

fn mundo() -> (World, PathBuf) {
    let n = N.fetch_add(1, Ordering::SeqCst);
    let save = std::env::temp_dir().join(format!("coverao-gmb-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&save);
    let toml = format!(
        "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n",
        data_dir(),
        save
    );
    let cfg = Config::from_toml(&toml).unwrap();
    (ao_server::build_world(&cfg).unwrap(), save)
}

/// Busca en el mapa 1 una posición libre (sin objeto, NPC ni bloqueo).
fn pos_libre(w: &World) -> (i16, i16) {
    for y in 40..60 {
        for x in 40..60 {
            let t = w.tile(1, x, y).unwrap();
            if t.obj_info.obj_index == 0 && t.npc_index == 0 && t.blocked == 0 {
                return (x, y);
            }
        }
    }
    panic!("sin posición libre");
}

fn user(w: &mut World, ui: i16, name: &str, privilegios: i32) -> i16 {
    let (x, y) = pos_libre(w);
    let u = &mut w.users[ui as usize];
    u.flags.user_logged = true;
    u.name = name.into();
    u.pos.map = 1;
    u.pos.x = x;
    u.pos.y = y;
    u.flags.privilegios = privilegios;
    if w.last_user < ui {
        w.last_user = ui;
    }
    ui
}

fn gm(w: &mut World) -> i16 {
    user(w, 1, "GmPrueba", pt::DIOS)
}

fn salida(w: &World, ui: i16) -> String {
    String::from_utf8_lossy(w.users[ui as usize].outgoing_data.as_slice()).into_owned()
}

fn run(w: &mut World, ui: i16, p: ClientPacket) {
    assert!(w.handle_gm_b_packet(ui, p).unwrap().is_none());
}

#[test]
fn no_atiende_otros_paquetes() {
    let (mut w, _) = mundo();
    let ui = gm(&mut w);
    let r = w.handle_gm_b_packet(ui, ClientPacket::RequestMOTD).unwrap();
    assert!(matches!(r, Some(ClientPacket::RequestMOTD)));
}

#[test]
fn usuario_comun_es_rechazado() {
    // Protocol.bas:10490 `If .flags.Privilegios And (User Or ...) Then Exit Sub`.
    let (mut w, save) = mundo();
    let ui = user(&mut w, 1, "Comun", pt::USER);
    let p = w.users[ui as usize].pos;
    let antes = w.tile(1, p.x, p.y).unwrap().trigger;
    run(&mut w, ui, ClientPacket::SetTrigger { t_trigger: 77 });
    run(&mut w, ui, ClientPacket::TileBlockedToggle);
    run(&mut w, ui, ClientPacket::TurnOffServer);
    assert_eq!(w.tile(1, p.x, p.y).unwrap().trigger, antes);
    assert_eq!(w.tile(1, p.x, p.y).unwrap().blocked, 0);
    assert!(!w.gmb.apagar_pedido);
    assert!(!save.join("logs").join("Comun.log").exists());
    // Un Admin con RoleMaster tampoco pasa `(Not Priv And RoleMaster) <> 0`.
    w.users[ui as usize].flags.privilegios = pt::ADMIN | pt::ROLE_MASTER;
    run(
        &mut w,
        ui,
        ClientPacket::SystemMessage {
            message: "x".into(),
        },
    );
    assert!(w.users[ui as usize].outgoing_data.is_empty());
}

#[test]
fn set_y_ask_trigger() {
    // Protocol.bas:10480-10545
    let (mut w, save) = mundo();
    let ui = gm(&mut w);
    let p = w.users[ui as usize].pos;
    run(&mut w, ui, ClientPacket::SetTrigger { t_trigger: 6 });
    assert_eq!(w.tile(1, p.x, p.y).unwrap().trigger, 6);
    let out = salida(&w, ui);
    assert!(out.contains(&format!("Trigger 6 en mapa 1 {},{}", p.x, p.y)));
    run(&mut w, ui, ClientPacket::AskTrigger);
    assert!(salida(&w, ui).contains(&format!("Trigger 6 en mapa 1 {}, {}", p.x, p.y)));
    let log = std::fs::read_to_string(save.join("logs").join("GmPrueba.log")).unwrap();
    assert!(log.contains(&format!("Miro el trigger en 1,{},{}. Era 6", p.x, p.y)));
}

#[test]
fn tile_blocked_toggle() {
    // Protocol.bas:11173
    let (mut w, _) = mundo();
    let ui = gm(&mut w);
    let p = w.users[ui as usize].pos;
    run(&mut w, ui, ClientPacket::TileBlockedToggle);
    assert_eq!(w.tile(1, p.x, p.y).unwrap().blocked, 1);
    run(&mut w, ui, ClientPacket::TileBlockedToggle);
    assert_eq!(w.tile(1, p.x, p.y).unwrap().blocked, 0);
}

#[test]
fn create_item_y_destroy_items() {
    // Protocol.bas:10815 (la cantidad se lee recién después de validar) y 10863.
    let (mut w, _) = mundo();
    let ui = gm(&mut w);
    let oi = (1..=w.data.objs.objs.len() as i16)
        .find(|&i| {
            let o = w.obj(i).unwrap();
            !o.name.is_empty() && o.obj_type != ao_data::consts::obj_type::OT_TELEPORT
        })
        .unwrap();
    w.users[ui as usize].incoming_data.write_integer(5).unwrap();
    run(&mut w, ui, ClientPacket::CreateItem { obj: oi });
    assert!(w.users[ui as usize].incoming_data.is_empty());
    assert!(salida(&w, ui).contains("FUERON CREADOS ***5***"));
    let p = w.users[ui as usize].pos;
    let mut donde = None;
    'b: for y in p.y - 3..=p.y + 3 {
        for x in p.x - 3..=p.x + 3 {
            let t = w.tile(1, x, y).unwrap();
            if t.obj_info.obj_index == oi && t.obj_info.amount == 5 {
                donde = Some((x, y));
                break 'b;
            }
        }
    }
    let (x, y) = donde.expect("el objeto no se tiró al piso");
    w.users[ui as usize].pos.x = x;
    w.users[ui as usize].pos.y = y;
    run(&mut w, ui, ClientPacket::DestroyItems);
    assert_eq!(w.tile(1, x, y).unwrap().obj_info.obj_index, 0);

    // Objeto inválido: no se consume la cantidad (R-019).
    w.users[ui as usize].incoming_data.write_integer(5).unwrap();
    run(&mut w, ui, ClientPacket::CreateItem { obj: -3 });
    assert_eq!(w.users[ui as usize].incoming_data.len(), 2);
}

#[test]
fn change_map_info() {
    // Protocol.bas:11771 (PK) y 11865 (MagiaSinEfecto: Boolean en un Byte ⇒ error 6).
    let (mut w, save) = mundo();
    let ui = gm(&mut w);
    run(
        &mut w,
        ui,
        ClientPacket::ChangeMapInfoPK { is_map_pk: true },
    );
    assert!(w.map_info(1).unwrap().pk);
    assert!(salida(&w, ui).contains("Mapa 1 PK: True"));
    let dat = std::fs::read_to_string(save.join("Maps").join("mapa1.dat")).unwrap();
    assert!(dat.contains("Pk=1"), "{dat}");
    let r = w.handle_gm_b_packet(ui, ClientPacket::ChangeMapInfoNoMagic { nomagic: true });
    assert_eq!(r.unwrap_err(), VbError::Overflow);
    run(
        &mut w,
        ui,
        ClientPacket::ChangeMapInfoNoMagic { nomagic: false },
    );
    assert_eq!(w.map_info(1).unwrap().magia_sin_efecto, 0);
    run(
        &mut w,
        ui,
        ClientPacket::ChangeMapInfoZone {
            t_str: "DUNGEON".into(),
        },
    );
    assert_eq!(w.map_info(1).unwrap().zona, "DUNGEON");
}

#[test]
fn ban_ip_y_unban_ip() {
    // Protocol.bas:10688/10778, Admin.bas:281-337
    let (mut w, save) = mundo();
    let ui = gm(&mut w);
    let antes = w.data.ban_ips.len();
    run(
        &mut w,
        ui,
        ClientPacket::BanIP {
            by_ip: true,
            ip: [10, 1, 2, 3],
            user_name: String::new(),
            reason: "prueba".into(),
        },
    );
    assert_eq!(w.data.ban_ips.len(), antes + 1);
    let f = std::fs::read_to_string(save.join("Dat").join("BanIps.dat")).unwrap();
    assert!(f.contains("10.1.2.3\r\n"));
    // Repetida.
    run(
        &mut w,
        ui,
        ClientPacket::BanIP {
            by_ip: true,
            ip: [10, 1, 2, 3],
            user_name: String::new(),
            reason: "prueba".into(),
        },
    );
    assert!(salida(&w, ui).contains("ya se encuentra en la lista de bans"));
    run(&mut w, ui, ClientPacket::BannedIPList);
    assert!(salida(&w, ui).contains("10.1.2.3"));
    // UnbanIP exige no ser SemiDios ni RoleMaster: un Dios puede.
    run(
        &mut w,
        ui,
        ClientPacket::UnbanIP {
            banned_ip: 10,
            banned_ip2: 1,
            banned_ip3: 2,
            banned_ip4: 3,
        },
    );
    assert_eq!(w.data.ban_ips.len(), antes);
    assert!(salida(&w, ui).contains("se ha quitado de la lista de bans"));
    run(&mut w, ui, ClientPacket::BannedIPReload);
    assert_eq!(w.data.ban_ips.len(), antes);
}

#[test]
fn set_y_change_motd() {
    // Protocol.bas:12865/12934
    let (mut w, save) = mundo();
    let ui = gm(&mut w);
    run(
        &mut w,
        ui,
        ClientPacket::SetMOTD {
            new_motd: "Hola\r\nChau".into(),
        },
    );
    assert_eq!(w.data.motd.len(), 2);
    let ini = String::from_utf8_lossy(&std::fs::read(save.join("Dat").join("Motd.ini")).unwrap())
        .into_owned();
    assert!(ini.contains("NumLines=2"));
    assert!(ini.contains("Line2=Chau"));
    w.users[ui as usize].outgoing_data.clear();
    run(&mut w, ui, ClientPacket::ChangeMOTD);
    assert!(salida(&w, ui).contains("Hola\r\nChau"));
    // `Split("")` ⇒ `ReDim MOTD(1 To 0)` ⇒ error 9.
    let r = w.handle_gm_b_packet(
        ui,
        ClientPacket::SetMOTD {
            new_motd: String::new(),
        },
    );
    assert_eq!(r.unwrap_err(), VbError::SubscriptOutOfRange);
}

#[test]
fn create_npc_y_kill_npc_no_respawn() {
    // Protocol.bas:12434 y 11202
    let (mut w, save) = mundo();
    let ui = gm(&mut w);
    let antes = w.num_npcs;
    run(&mut w, ui, ClientPacket::CreateNPC { npc_index: 1 });
    assert_eq!(w.num_npcs, antes + 1);
    let ni = (1..=w.last_npc)
        .rev()
        .find(|&i| w.npcs[i as usize].flags.npc_active)
        .unwrap();
    w.users[ui as usize].flags.target_npc = ni;
    run(&mut w, ui, ClientPacket::KillNPCNoRespawn);
    assert!(!w.npcs[ni as usize].flags.npc_active);
    let log = std::fs::read_to_string(save.join("logs").join("GmPrueba.log")).unwrap();
    assert!(log.contains("Sumoneo a "));
    assert!(log.contains("/MATA"));
}

#[test]
fn save_chars_y_apagar() {
    // Protocol.bas:11704 (GuardarUsuarios) y 12559 (Unload frmMain).
    let (mut w, save) = mundo();
    let ui = gm(&mut w);
    let otro = user(&mut w, 2, "Guardado", pt::USER);
    {
        let u = &mut w.users[otro as usize];
        u.clase = 1;
        u.raza = 1;
        u.genero = 1;
        u.stats.elv = 3;
    }
    run(&mut w, ui, ClientPacket::SaveChars);
    assert!(!w.haciendo_bk);
    assert!(save.join("Charfile").join("GUARDADO.chr").exists());
    let log = std::fs::read_to_string(save.join("logs").join("GmPrueba.log")).unwrap();
    assert!(log.contains("GmPrueba ha guardado todos los chars"));
    run(&mut w, ui, ClientPacket::TurnOffServer);
    assert!(w.gmb.apagar_pedido);
    let main = std::fs::read_to_string(save.join("logs").join("Main.log")).unwrap();
    assert!(main.contains("server apagado por GmPrueba."));
    assert!(main.contains("server cerrado."));
}

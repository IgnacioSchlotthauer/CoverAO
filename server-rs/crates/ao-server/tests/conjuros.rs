//! D-597 (P-257): cada cliente recibe el dibujo del hechizo que entiende. El nuevo, `PaqueteExtra::Conjuro`; el `.exe`
//! viejo y los clientes nuevos anteriores, los mismos `CreateFX` y `CharParticleCreate` de siempre.

use std::collections::BTreeMap;
use std::path::PathBuf;

use ao_data::spells::Hechizo;
use ao_game::world::{NetCmd, World};
use ao_protocol::extra::VERSION_CONJURO;
use ao_protocol::{decode_server, DecodedServer, PaqueteExtra, ServerPacket};
use ao_server::config::Config;

type Recibido = BTreeMap<i32, (Vec<PaqueteExtra>, Vec<ServerPacket>)>;

/// El que lanza (1, cliente nuevo), al que le cae (2, VB6) y el que mira (3, cliente nuevo sin esta versión), en la
/// misma zona. Sus conexiones son 10, 20 y 30, y sus personajes en el mapa, 101, 102 y 103.
fn mundo(compat: &str) -> World {
    use std::sync::atomic::{AtomicU32, Ordering};
    static N: AtomicU32 = AtomicU32::new(0);
    let n = N.fetch_add(1, Ordering::SeqCst);
    let save = std::env::temp_dir().join(format!("coverao-conjuros-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&save);
    let toml = format!(
        "data_dir = {:?}\nsave_dir = {save:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n[compat]\n{compat}\n",
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Servidor"),
    );
    let mut w = ao_server::build_world(&Config::from_toml(&toml).unwrap()).unwrap();
    for (ui, version) in [(1i16, VERSION_CONJURO), (2, 0), (3, VERSION_CONJURO - 1)] {
        let u = &mut w.users[ui as usize];
        u.conn_id = ui as i32 * 10;
        u.conn_id_valida = true;
        u.flags.user_logged = true;
        u.flags.privilegios = 1;
        u.name = format!("Usuario{ui}");
        u.cliente_nuevo = version > 0;
        u.cliente_nuevo_version = version;
        (u.pos.map, u.pos.x, u.pos.y) = (1, 50, 50 + ui);
        u.ch.char_index = 100 + ui;
        (u.areas_info.area_pertenece_x, u.areas_info.area_pertenece_y) = (1, 1);
        (u.areas_info.area_recive_x, u.areas_info.area_recive_y) = (1, 1);
    }
    w.conn_groups[1] = vec![1, 2, 3];
    w.last_user = 3;
    w.take_outbox();
    w
}

/// Los dibujos de hechizos que recibió cada conexión (sin sonidos ni textos).
fn recibido(w: &mut World) -> Recibido {
    let mut out = Recibido::new();
    for c in w.take_outbox() {
        let NetCmd::Send(k, b) = c else { continue };
        let e = out.entry(k).or_default();
        let mut i = 0;
        while i < b.len() {
            match decode_server(&b[i..]) {
                DecodedServer::Extra(p, n) => {
                    if matches!(p, PaqueteExtra::Conjuro { .. }) {
                        e.0.push(p);
                    }
                    i += n;
                }
                DecodedServer::Packet(p, n) => {
                    if matches!(p, ServerPacket::CreateFX { .. } | ServerPacket::CharParticleCreate { .. }) {
                        e.1.push(p);
                    }
                    i += n;
                }
                otro => panic!("{otro:?}"),
            }
        }
    }
    out
}

/// El primer hechizo que cumple `f`, puesto en el libro del que lanza.
fn preparar(w: &mut World, f: impl Fn(&Hechizo) -> bool) -> Hechizo {
    let i = w.data.spells.spells.iter().position(f).expect("no hay ninguno así");
    let u = &mut w.users[1];
    u.flags.hechizo = 1;
    u.stats.user_hechizos[0] = i as i16 + 1;
    w.data.spells.spells[i].clone()
}

fn viejos(sp: &Hechizo, hacia: i16) -> Vec<ServerPacket> {
    let mut v = Vec::new();
    if sp.fx_grh != 0 {
        v.push(ServerPacket::CreateFX { char_index: hacia, fx: sp.fx_grh, fx_loops: sp.loops as i16 });
    }
    if sp.particle != 0 {
        v.push(ServerPacket::CharParticleCreate { particle: sp.particle, char_index: hacia });
    }
    v
}

fn conjuro(sp: &Hechizo, desde: i16, hacia: i16) -> PaqueteExtra {
    PaqueteExtra::Conjuro { hechizo: sp.numero, desde, hacia, fx: sp.fx_grh, vueltas: sp.loops as i16, particula: sp.particle }
}

#[test]
fn el_nuevo_recibe_el_hechizo_y_los_demas_lo_de_siempre() {
    let mut w = mundo("");
    for f in [|h: &Hechizo| h.fx_grh != 0 && h.particle == 0, |h: &Hechizo| h.fx_grh == 0 && h.particle != 0] {
        let sp = preparar(&mut w, f);
        assert!(sp.numero > 0);
        w.users[1].flags.target_user = 2;
        w.info_hechizo(1).unwrap();
        let r = recibido(&mut w);
        assert_eq!(r[&10], (vec![conjuro(&sp, 101, 102)], vec![]), "{}", sp.nombre);
        for k in [20, 30] {
            assert_eq!(r[&k], (vec![], viejos(&sp, 102)), "{} a {k}", sp.nombre);
        }
    }
}

#[test]
fn al_escondido_no_lo_delata() {
    let mut w = mundo("");
    let sp = preparar(&mut w, |h| h.fx_grh != 0);
    w.users[1].flags.target_user = 2;
    for k in 0..3 {
        let f = &mut w.users[1].flags;
        (f.invisible, f.oculto, f.admin_invisible) = ((k == 0) as _, (k == 1) as _, (k == 2) as _);
        w.info_hechizo(1).unwrap();
        assert_eq!(recibido(&mut w)[&10].0, [conjuro(&sp, 0, 102)], "{k}");
    }
}

/// Invocar o detectar no le cae a nadie: el VB6 no muestra nada y sigue así.
#[test]
fn sin_objetivo_se_ve_alrededor_del_que_lanza() {
    let mut w = mundo("");
    let sp = preparar(&mut w, |h| h.fx_grh != 0);
    w.info_hechizo(1).unwrap();
    let r = recibido(&mut w);
    let e = PaqueteExtra::Conjuro { hechizo: sp.numero, desde: 0, hacia: 101, fx: 0, vueltas: 0, particula: 0 };
    assert_eq!(r[&10], (vec![e], vec![]));
    assert!(r.iter().all(|(k, v)| *k == 10 || (v.0.is_empty() && v.1.is_empty())), "{r:?}");
    w.users[1].flags.invisible = 1;
    w.info_hechizo(1).unwrap();
    assert!(recibido(&mut w).values().all(|v| v.0.is_empty()));
}

#[test]
fn sin_la_opcion_todos_reciben_lo_de_siempre() {
    let mut w = mundo("conjuros = false");
    let sp = preparar(&mut w, |h| h.fx_grh != 0);
    w.users[1].flags.target_user = 2;
    w.info_hechizo(1).unwrap();
    let r = recibido(&mut w);
    for k in [10, 20, 30] {
        assert_eq!(r[&k], (vec![], viejos(&sp, 102)), "{k}");
    }
}

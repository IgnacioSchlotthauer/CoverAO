//! Modo Battlemap (D-482 en adelante) con la configuración que se instala en el VPS
//! (`deploy/battle.toml`) y los datos como se despliegan (datos-editados/ encima de Servidor/).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::OnceLock;

use ao_game::world::World;
use ao_server::config::Config;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// `Servidor/` (sin `Codigo/`) con `datos-editados/` encima, con enlaces simbólicos.
fn datos_combinados() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dst = std::env::temp_dir().join(format!("coverao-battle-datos-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dst);
        fn enlazar(src: &Path, dst: &Path, reemplazar: bool) {
            std::fs::create_dir_all(dst).unwrap();
            for e in std::fs::read_dir(src).unwrap() {
                let e = e.unwrap();
                let nombre = e.file_name();
                let n = nombre.to_string_lossy().to_string();
                if !reemplazar && n == "Codigo" {
                    continue;
                }
                let p = e.path();
                let ya = std::fs::read_dir(dst)
                    .unwrap()
                    .filter_map(|x| x.ok())
                    .find(|x| x.file_name().to_string_lossy().eq_ignore_ascii_case(&n))
                    .map(|x| x.path());
                if p.is_dir() {
                    enlazar(&p, &ya.unwrap_or_else(|| dst.join(&nombre)), reemplazar);
                } else {
                    if let Some(x) = ya {
                        std::fs::remove_file(x).unwrap();
                    }
                    std::os::unix::fs::symlink(&p, dst.join(&nombre)).unwrap();
                }
            }
        }
        enlazar(&raiz().join("Servidor"), &dst, false);
        enlazar(&raiz().join("datos-editados"), &dst, true);
        dst
    })
}

fn carpeta(que: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let n = N.fetch_add(1, Ordering::SeqCst);
    let d = std::env::temp_dir().join(format!("coverao-battle-{que}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Un `.toml` de deploy/ con los datos, el guardado y la red de la prueba.
fn config(archivo: &str, save: &Path, cambios: &[(&str, &str)]) -> Config {
    let prod = std::fs::read_to_string(raiz().join("server-rs/deploy").join(archivo)).unwrap();
    let mut toml = format!("data_dir = {:?}\nsave_dir = {save:?}\n", datos_combinados());
    let mut seccion = String::new();
    for l in prod.lines() {
        let t = l.trim();
        if t.starts_with('[') {
            seccion = t.to_string();
        }
        if ["", "[network]", "[log]"].contains(&seccion.as_str()) {
            continue;
        }
        let clave = t.split('=').next().unwrap_or("").trim();
        match cambios.iter().find(|c| c.0 == clave) {
            Some((k, v)) => toml.push_str(&format!("{k} = {v}\n")),
            None => toml.push_str(&format!("{l}\n")),
        }
    }
    toml.push_str("\n[network]\nbind = \"127.0.0.1\"\nport = 0\n");
    Config::from_toml(&toml).unwrap_or_else(|e| panic!("{archivo}: {e}"))
}

struct Srv {
    w: World,
    /// Guardado del battle.
    save: PathBuf,
    /// Guardado del mundo (cuentas y personajes de mentira).
    mundo: PathBuf,
}

impl Drop for Srv {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.save);
        let _ = std::fs::remove_dir_all(&self.mundo);
    }
}

impl Srv {
    fn nuevo() -> Srv {
        Self::con(&[])
    }

    fn con(cambios: &[(&str, &str)]) -> Srv {
        let (save, mundo) = (carpeta("save"), carpeta("mundo"));
        for d in ["Charfile", "Cuentas"] {
            std::fs::create_dir_all(mundo.join(d)).unwrap();
        }
        let m = format!("{mundo:?}");
        let mut c = vec![("mundo", m.as_str()), ("limite_conexiones_ip", "false")];
        c.extend_from_slice(cambios);
        let w = ao_server::build_world(&config("battle.toml", &save, &c)).unwrap();
        assert!(w.data.load_errors.is_empty(), "{:#?}", w.data.load_errors);
        Srv { w, save, mundo }
    }
}

// ------------------------------------------------------------------ 1.1 segundo proceso

/// El battle arranca con `deploy/battle.toml`: la base con sus NPCs, los dos mapas sin salidas,
/// ninguna criatura en todo el mundo y su carpeta vacía (no copia personajes de los datos).
#[test]
fn arranca_como_segundo_proceso() {
    let s = Srv::nuevo();
    let b = s.w.battle.as_ref().expect("battle prendido");
    let d = b.datos.clone();
    assert_eq!((d.base_mapa, d.coliseo_mapa), (851, 118));
    let vivos: Vec<_> = s.w.npcs.iter().filter(|n| n.flags.npc_active).collect();
    assert_eq!(vivos.len(), d.base_npcs.len(), "sólo los NPCs de la base");
    for (num, x, y) in &d.base_npcs {
        let i = s.w.tile(d.base_mapa, *x, *y).unwrap().npc_index;
        assert!(i > 0, "falta el NPC {num} en {x}-{y}");
        assert_eq!(s.w.npcs[i as usize].numero, *num);
    }
    for m in [d.base_mapa, d.coliseo_mapa] {
        for y in 1..=100 {
            for x in 1..=100 {
                assert_eq!(s.w.tile(m, x, y).unwrap().tile_exit.map, 0, "salida en {m} {x}-{y}");
            }
        }
    }
    assert!(!s.w.map_info(d.base_mapa).unwrap().pk);
    assert!(s.w.map_info(d.coliseo_mapa).unwrap().pk);
    // Se puede estar parado en todos los puntos de aparición, y no quedan encerrados.
    for (x, y) in d.puntos.iter().chain([&(d.base_x, d.base_y)]) {
        let m = if (*x, *y) == (d.base_x, d.base_y) { d.base_mapa } else { d.coliseo_mapa };
        assert!(s.w.legal_pos(m, *x, *y, false, true).unwrap(), "{m} {x}-{y}");
    }
    for c in ["Charfile", "Cuentas"] {
        assert_eq!(std::fs::read_dir(s.save.join(c)).unwrap().count(), 0, "{c} arranca vacía");
    }
}

/// El mundo con su configuración de siempre no sabe nada del battle.
#[test]
fn el_mundo_no_cambia() {
    let save = carpeta("save-mundo");
    let cfg = config("server.toml", &save, &[]);
    assert!(!cfg.battle.activo);
    assert_eq!(cfg.compat.nombres_battle, None);
    let w = ao_server::build_world(&cfg).unwrap();
    assert!(w.battle.is_none() && !w.en_battle());
    // Los NPCs del battle no existen en el mundo.
    let npcs = w.data.npcs_dat.as_ref().unwrap();
    for n in 9001..=9008 {
        let nombre = npcs.get_value(&format!("NPC{n}"), "Name");
        assert!(["", "0"].contains(&nombre.as_str()), "NPC{n}: {nombre}");
    }
    assert_ne!(w.map_info(118).unwrap().name, "Coliseo");
    let _ = std::fs::remove_dir_all(&save);
}

/// `battle.toml` es `server.toml` con lo del mundo apagado: si alguien agrega una opción de
/// combate al mundo y no al battle, este test avisa.
#[test]
fn battle_toml_igual_que_el_mundo() {
    let (a, b) = (carpeta("a"), carpeta("b"));
    let mundo = ao_server::build_world(&config("server.toml", &a, &[])).unwrap();
    let mut esperado = mundo.opts.clone();
    ao_game::battle::apagar_opciones(&mut esperado);
    let m = carpeta("m");
    let battle = ao_server::build_world(&config("battle.toml", &b, &[("mundo", &format!("{m:?}"))])).unwrap();
    let texto = |o: &ao_game::GameOptions| {
        format!("{o:#?}").lines().map(|l| l.trim().to_string()).collect::<Vec<_>>()
    };
    for (e, d) in texto(&esperado).iter().zip(texto(&battle.opts)) {
        // Salas de duelo e intervalo de torneos: sin efecto con duelos y torneos apagados.
        if ["mapa_duelo", "mapa_death", "torneo_cada_minutos"].iter().any(|k| e.starts_with(k)) {
            continue;
        }
        assert_eq!(*e, d, "battle.toml quedó distinto de server.toml");
    }
    for d in [a, b, m] {
        let _ = std::fs::remove_dir_all(d);
    }
}

/// Configuraciones peligrosas: no arranca.
#[test]
fn exige_carpeta_propia() {
    let save = carpeta("propia");
    let igual = format!("{save:?}");
    let e = ao_server::build_world(&config("battle.toml", &save, &[("mundo", &igual)])).err().unwrap();
    assert!(e.to_string().contains("carpeta propia"), "{e}");
    let e = ao_server::build_world(&config("battle.toml", &save, &[("mundo", "\"/no/existe\"")])).err().unwrap();
    assert!(e.to_string().contains("no existe"), "{e}");
    let _ = std::fs::remove_dir_all(&save);
}

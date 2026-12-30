//! Ciudades de hogar con `/HOGAR` (D-074), ciudades por facción (D-075) y vida por nivel con
//! Constitución mínima (D-076), sobre los datos reales **con `datos-editados/` encima** (como
//! se despliega): `Ciudades.Dat` con las ciudades nuevas, `CiudadesFaccion.dat`, los guardias de
//! cada facción en `NPCs.dat` y los mapas editados.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use ao_data::ciudades::Faccion;
use ao_data::consts::class;
use ao_data::maps::WorldPos;
use ao_game::inv::Obj;
use ao_game::world::{NetCmd, World};
use ao_protocol::{ByteQueue, ClientPacket, Reader, ServerPacket};
use ao_server::config::Config;

const RUNA: i16 = 854;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// `Servidor/` (sin `Codigo/`) con `datos-editados/` encima, con enlaces simbólicos, como el
/// despliegue (los nombres se comparan sin distinguir mayúsculas).
fn datos_combinados() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dst =
            std::env::temp_dir().join(format!("coverao-ciudades-datos-{}", std::process::id()));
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
                if p.is_dir() {
                    // Carpeta existente con otro uso de mayúsculas.
                    let destino = std::fs::read_dir(dst)
                        .unwrap()
                        .filter_map(|x| x.ok())
                        .find(|x| x.file_name().to_string_lossy().eq_ignore_ascii_case(&n))
                        .map(|x| x.path())
                        .unwrap_or_else(|| dst.join(&nombre));
                    enlazar(&p, &destino, reemplazar);
                } else {
                    if reemplazar {
                        for x in std::fs::read_dir(dst).unwrap().filter_map(|x| x.ok()) {
                            if x.file_name().to_string_lossy().eq_ignore_ascii_case(&n) {
                                std::fs::remove_file(x.path()).unwrap();
                            }
                        }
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

struct Srv {
    w: World,
    save: PathBuf,
}

impl Drop for Srv {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.save);
    }
}

impl Srv {
    fn nuevo(compat: &str) -> Srv {
        use std::sync::atomic::{AtomicU32, Ordering};
        static N: AtomicU32 = AtomicU32::new(0);
        let n = N.fetch_add(1, Ordering::SeqCst);
        let save =
            std::env::temp_dir().join(format!("coverao-ciudades-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&save);
        let toml = format!(
            "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n[compat]\nlimite_conexiones_ip = false\ncliente_sin_hogar = false\ncorregir_overflow_criminal = true\n{compat}\n",
            datos_combinados(),
            save
        );
        let cfg = Config::from_toml(&toml).unwrap();
        let w = ao_server::build_world(&cfg).unwrap();
        assert!(w.data.load_errors.is_empty(), "{:#?}", w.data.load_errors);
        Srv { w, save }
    }

    /// Mensajes de consola y sobre la cabeza que recibió la conexión `conn`.
    fn drain(&mut self, conn: i32) -> Vec<String> {
        let mut out = Vec::new();
        for i in 1..=self.w.last_user {
            self.w.flush_buffer(i);
        }
        for c in self.w.take_outbox() {
            match c {
                NetCmd::Send(k, b) if k == conn => {
                    let mut r = Reader::new(&b);
                    while let Ok(Some(p)) = ServerPacket::decode(&mut r) {
                        match p {
                            ServerPacket::ConsoleMsg { chat, .. }
                            | ServerPacket::ChatOverHead { chat, .. } => out.push(chat),
                            _ => {}
                        }
                    }
                }
                NetCmd::Close(k) => self.w.closed(k),
                _ => {}
            }
        }
        out
    }

    fn enviar(&mut self, conn: i32, p: &ClientPacket) -> Vec<String> {
        let mut q = ByteQueue::with_capacity(usize::MAX);
        p.encode(&mut q).unwrap();
        self.w.data(conn, q.as_slice());
        self.drain(conn)
    }

    /// Personaje nuevo nivel 20 en la conexión `2 * k` (cuenta en `2 * k - 1`).
    fn pj(&mut self, k: i32, nombre: &str) -> (i32, i16) {
        let cuenta = format!("cta{k}");
        let (c1, c2) = (2 * k - 1, 2 * k);
        self.w.accept(c1, &format!("10.8.0.{c1}"));
        self.drain(c1);
        self.enviar(
            c1,
            &ClientPacket::CreateNewAccount {
                user_name: cuenta.clone(),
                user_password: "clave".into(),
                user_email: format!("{cuenta}@example.com"),
                user_answer: "r".into(),
                user_question: 1,
            },
        );
        self.w.accept(c2, &format!("10.8.0.{c2}"));
        self.drain(c2);
        self.enviar(
            c2,
            &ClientPacket::ConnectAccount {
                user_name: cuenta.clone(),
                user_password: "clave".into(),
            },
        );
        self.enviar(
            c2,
            &ClientPacket::LoginNewChar {
                user_name: nombre.into(),
                account: cuenta,
                race: 1,
                gender: 1,
                class: 3,
                skills: [0u8; 27],
                homeland: 1,
                fuerza: 18,
                agilidad: 18,
                // D-079: 6..18 y suma <= 70 (reparto de 40 puntos desde 6).
                carisma: 6,
                constitucion: 10,
                inteligencia: 18,
                cabeza: 1,
            },
        );
        let ui = self.w.sock_slots[&c2];
        let u = &mut self.w.users[ui as usize];
        u.stats.elv = 20;
        u.flags.modo_combate = true;
        self.drain(c2);
        (c2, ui)
    }

    fn bando(&mut self, ui: i16, f: Faccion) {
        let fc = &mut self.w.users[ui as usize].faccion;
        fc.ciudadano = (f == Faccion::Real) as u8;
        fc.republicano = (f == Faccion::Milicia) as u8;
        fc.renegado = (f == Faccion::Caos) as u8;
        fc.armada_real = 0;
        fc.milicia = 0;
        fc.fuerzas_caos = 0;
    }

    /// Lugar libre de `map` lejos de NPCs y del resto.
    fn libre(&self, map: i16, cerca: Option<WorldPos>) -> WorldPos {
        let (cx, cy) = cerca.map(|p| (p.x, p.y)).unwrap_or((50, 50));
        let mut mejor = None;
        for y in 10..=90 {
            for x in 10..=90 {
                if self.w.legal_pos(map, x, y, false, true).unwrap_or(false) {
                    let d = (x - cx).abs() + (y - cy).abs();
                    if mejor.map_or(true, |(md, _)| d < md) {
                        mejor = Some((d, WorldPos { map, x, y }));
                    }
                }
            }
        }
        mejor.expect("sin lugar libre").1
    }

    fn llevar(&mut self, ui: i16, p: WorldPos) {
        self.w.warp_user_char(ui, p.map, p.x, p.y, false).unwrap();
        let out = self.w.take_outbox();
        let u = &self.w.users[ui as usize];
        assert_eq!(
            u.pos,
            p,
            "logged {} conn {} closes {:?}",
            u.flags.user_logged,
            u.conn_id,
            out.iter()
                .filter(|c| matches!(c, NetCmd::Close(_)))
                .collect::<Vec<_>>()
        );
    }

    /// NPC activo número `numero` en `map`.
    fn npc(&self, numero: i16, map: i16) -> i16 {
        (1..self.w.npcs.len())
            .find(|&i| {
                let n = &self.w.npcs[i];
                n.flags.npc_active && n.numero == numero && n.pos.map == map
            })
            .unwrap_or_else(|| panic!("no está el NPC {numero} en el mapa {map}")) as i16
    }

    /// Sacerdote (`NpcType = 1`) de `map`.
    fn sacerdote(&self, map: i16) -> i16 {
        (1..self.w.npcs.len())
            .find(|&i| {
                let n = &self.w.npcs[i];
                n.flags.npc_active && n.npc_type == 1 && n.pos.map == map
            })
            .unwrap_or_else(|| panic!("no hay sacerdote en el mapa {map}")) as i16
    }

    fn dar_runa(&mut self, ui: i16) {
        let u = &mut self.w.users[ui as usize];
        u.invent
            .object
            .iter_mut()
            .for_each(|o| *o = Default::default());
        u.invent.nro_items = 0;
        assert!(self.w.meter_item_en_inventario(
            ui,
            Obj {
                obj_index: RUNA,
                amount: 1
            }
        ));
    }

    fn usar_runa(&mut self, conn: i32, ui: i16) -> Vec<String> {
        let t = self.w.tactual();
        let c = &mut self.w.users[ui as usize].counters;
        c.timer_usar = t.wrapping_sub(100_000);
        c.timer_golpe_usar = t.wrapping_sub(100_000);
        let slot = (1..=25u8)
            .find(|&s| self.w.users[ui as usize].invent.object[s as usize - 1].obj_index == RUNA)
            .unwrap();
        self.enviar(conn, &ClientPacket::UseItem { slot })
    }
}

fn dice(v: &[String], texto: &str) -> bool {
    v.iter().any(|m| m.contains(texto))
}

fn indice(w: &World, nombre: &str) -> i32 {
    w.data
        .ciudades
        .iter()
        .position(|c| c.nombre == nombre)
        .unwrap_or_else(|| panic!("{nombre} no está en Ciudades.Dat")) as i32
        + 1
}

// ------------------------------------------------------------------ datos

#[test]
fn tablas_cargadas() {
    let s = Srv::nuevo("");
    let c = &s.w.data.ciudades;
    // Las cinco del VB6 primero (1 = NIX, el `cNix` de los personajes existentes).
    let nombres: Vec<&str> = c.iter().map(|c| c.nombre.as_str()).collect();
    assert_eq!(
        &nombres[..5],
        ["NIX", "Ullathorpe", "Banderbill", "Lindos", "Arghal"]
    );
    assert_eq!((c[0].map, c[0].x, c[0].y), (34, 40, 87));
    assert_eq!(c[4].map, 151, "Arghal arreglado al mapa 151");
    let t = &s.w.data.ciudades_faccion;
    for (m, f) in [
        (1, Faccion::Real),
        (34, Faccion::Real),
        (59, Faccion::Real),
        (60, Faccion::Real),
        (61, Faccion::Real),
        (151, Faccion::Real),
        (770, Faccion::Real),
        (184, Faccion::Milicia),
        (194, Faccion::Milicia),
        (62, Faccion::Milicia),
        (815, Faccion::Milicia),
        (180, Faccion::Caos),
        (793, Faccion::Caos),
        (838, Faccion::Caos),
        (239, Faccion::Caos),
        (20, Faccion::Neutral),
        (112, Faccion::Neutral),
        (218, Faccion::Neutral),
    ] {
        assert_eq!(t[&m].faccion, f, "mapa {m}");
        assert!(t[&m].segura, "mapa {m}");
    }
    for m in 806..=824 {
        assert_eq!(t[&m].faccion, Faccion::Milicia, "mapa {m}");
        assert_eq!(t[&m].segura, m == 815, "mapa {m}");
    }
    // Cada ciudad de hogar tiene su punto en un lugar legal y un sacerdote.
    for (i, ci) in c.iter().enumerate() {
        assert!(
            s.w.legal_pos(ci.map, ci.x, ci.y, false, true).unwrap(),
            "{} ({}, {}, {}) no es legal",
            ci.nombre,
            ci.map,
            ci.x,
            ci.y
        );
        let p = WorldPos {
            map: ci.map,
            x: ci.x,
            y: ci.y,
        };
        assert!(s.w.sacerdote_de(p).is_some(), "{} sin sacerdote", ci.nombre);
        assert_eq!(
            s.w.indice_ciudad_de_mapa(ci.map),
            Some(i + 1),
            "{}",
            ci.nombre
        );
    }
}

// ------------------------------------------------------------------ /HOGAR (D-074)

#[test]
fn hogar_con_sacerdote_cambia_la_ciudad() {
    let mut s = Srv::nuevo("");
    let (c, ui) = s.pj(1, "Viajero");
    assert_eq!(
        s.w.users[ui as usize].hogar, 1,
        "los personajes nuevos son de Nix"
    );
    // Sin sacerdote seleccionado.
    let v = s.enviar(c, &ClientPacket::Hogar);
    assert!(dice(&v, "Primero hacé clic en un sacerdote."), "{v:?}");
    // Seleccionado pero lejos (está en Nix y el sacerdote en Suramei).
    let sac = s.sacerdote(184);
    s.w.users[ui as usize].flags.target_npc = sac;
    let v = s.enviar(c, &ClientPacket::Hogar);
    assert!(dice(&v, "Primero hacé clic en un sacerdote."), "{v:?}");
    assert_eq!(s.w.users[ui as usize].hogar, 1);
    // Al lado del sacerdote de Suramei.
    let sp = s.w.npcs[sac as usize].pos; // D-094: se nace ciudadano y el sacerdote republicano no atiende a imperiales (D-088).
    s.bando(ui, Faccion::Milicia);

    let p = s.libre(184, Some(sp));
    s.llevar(ui, p);
    s.w.users[ui as usize].flags.target_npc = sac;
    let v = s.enviar(c, &ClientPacket::Hogar);
    assert!(dice(&v, "Tu nuevo hogar es Suramei."), "{v:?}");
    assert_eq!(s.w.users[ui as usize].hogar, indice(&s.w, "Suramei"));
    // Seleccionar otro NPC (no sacerdote) no sirve.
    let guardia = s.npc(138, 184);
    s.w.users[ui as usize].flags.target_npc = guardia;
    let v = s.enviar(c, &ClientPacket::Hogar);
    assert!(dice(&v, "Primero hacé clic en un sacerdote."), "{v:?}");
    // Se guarda en el charfile como el VB6 (INIT/Hogar, un Byte).
    let name = s.w.users[ui as usize].name.to_uppercase();
    s.w.save_user(ui, &name, "", "");
    let f = vb6compat::ini::ProfileFile::load(&s.w.paths.charfile(&name));
    assert_eq!(f.get("INIT", "Hogar"), indice(&s.w, "Suramei").to_string());
}

#[test]
fn hogar_muerto_y_ciudad_de_varios_mapas() {
    let mut s = Srv::nuevo("");
    let (c, ui) = s.pj(1, "Fantasma");
    // D-094: se nace ciudadano y el sacerdote republicano no atiende a imperiales (D-088).
    s.bando(ui, Faccion::Milicia);
    // Lindos: el punto de Ciudades.Dat está en el mapa 62 y los sacerdotes en 63 y 64.
    let sac = s.sacerdote(63);
    let sp = s.w.npcs[sac as usize].pos;
    let p = s.libre(63, Some(sp));
    s.llevar(ui, p);
    s.w.user_die(ui);
    s.drain(c);
    s.w.users[ui as usize].flags.target_npc = sac;
    let v = s.enviar(c, &ClientPacket::Hogar);
    assert!(dice(&v, "Tu nuevo hogar es Lindos."), "{v:?}");
    assert_eq!(s.w.users[ui as usize].hogar, indice(&s.w, "Lindos"));
    assert_eq!(s.w.users[ui as usize].pos, p, "/HOGAR ya no teletransporta");
    // La runa muerto lleva al sacerdote de Lindos (el de la abadía, mapa 63).
    s.llevar(ui, s.libre(37, None));
    s.dar_runa(ui);
    let v = s.usar_runa(c, ui);
    let p = s.w.users[ui as usize].pos;
    assert_eq!(p.map, 63, "{v:?}");
    assert!(
        (p.x - sp.x).abs() <= 2 && (p.y - sp.y).abs() <= 2,
        "{sp:?}: {p:?}"
    );
    // Un sacerdote que no está en ninguna ciudad (dungeon newbie).
    let sac = s.sacerdote(37);
    let sp = s.w.npcs[sac as usize].pos;
    let p = s.libre(37, Some(sp));
    s.llevar(ui, p);
    s.w.users[ui as usize].flags.target_npc = sac;
    let v = s.enviar(c, &ClientPacket::Hogar);
    assert!(dice(&v, "no pertenece a ninguna ciudad"), "{v:?}");
    assert_eq!(s.w.users[ui as usize].hogar, indice(&s.w, "Lindos"));
}

#[test]
fn runa_lleva_al_hogar_elegido() {
    // Al punto de Ciudades.Dat, como antes de D-380.
    // Las reglas de D-412/D-414 (sólo ciudades seguras para su bando), sin D-425.
    let mut s = Srv::nuevo("runa_centro_ciudad = false\nruna_cualquier_ciudad = false");
    let (c, ui) = s.pj(1, "Runero");
    s.bando(ui, Faccion::Milicia);
    let illi = indice(&s.w, "Illiandor");
    s.w.users[ui as usize].hogar = illi;
    let punto = s.w.ciudad_hogar(ui);
    assert_eq!(punto.map, 194);
    s.dar_runa(ui);
    // Vivo en una ciudad de su facción (Suramei, Milicia): está en zona segura.
    s.llevar(ui, s.libre(184, None));
    let v = s.usar_runa(c, ui);
    assert_eq!(s.w.users[ui as usize].pos, punto, "{v:?}");
    // Vivo en una ciudad enemiga (Ullathorpe, Sagrada Orden): no.
    let p = s.libre(1, None);
    s.llevar(ui, p);
    let v = s.usar_runa(c, ui);
    // El mensaje dice dónde sí se puede usar: sus ciudades (Milicia) y las neutrales.
    assert!(dice(&v, "ciudad segura para vos"), "{v:?}");
    assert!(dice(&v, "Suramei"), "{v:?}");
    assert!(dice(&v, "Rinkel"), "{v:?}");
    assert!(!dice(&v, "Ullathorpe"), "{v:?}");
    assert_eq!(s.w.users[ui as usize].pos, p);
    // D-414: el staff puede usarla en cualquier ciudad segura, aunque sea de otra facción.
    s.w.users[ui as usize].flags.privilegios |= ao_data::consts::player_type::DIOS;
    s.usar_runa(c, ui);
    assert_eq!(s.w.users[ui as usize].pos, punto, "el staff no pudo usar la runa en Ullathorpe");
    s.w.users[ui as usize].flags.privilegios &= !ao_data::consts::player_type::DIOS;
    s.llevar(ui, p);
    // Neutral (Rinkel): sí.
    s.llevar(ui, s.libre(20, None));
    s.usar_runa(c, ui);
    assert_eq!(s.w.users[ui as usize].pos, punto);
    // Muerto: al lado del sacerdote de Illiandor.
    s.llevar(ui, s.libre(37, None));
    s.w.user_die(ui);
    s.drain(c);
    s.usar_runa(c, ui);
    let sac = s.w.npcs[s.sacerdote(194) as usize].pos;
    let p = s.w.users[ui as usize].pos;
    assert_eq!(p.map, 194);
    assert!(
        (p.x - sac.x).abs() <= 2 && (p.y - sac.y).abs() <= 2,
        "{sac:?}: {p:?}"
    );
}

/// D-425 (pedido del dueño): la runa se usa desde cualquier ciudad, también una de otra
/// facción, salvo que haya peleado (golpe o hechizo dado o recibido) en los últimos 10 s. Fuera
/// de las ciudades sigue sin funcionar estando vivo.
#[test]
fn runa_en_cualquier_ciudad_sin_combate_reciente() {
    let mut s = Srv::nuevo("runa_centro_ciudad = false");
    let (c, ui) = s.pj(1, "Viajero");
    s.bando(ui, Faccion::Milicia);
    let punto = s.w.ciudad_hogar(ui);
    s.dar_runa(ui);
    // Ciudad enemiga (Ullathorpe, Sagrada Orden), sin pelear: funciona.
    let p = s.libre(1, None);
    s.llevar(ui, p);
    let v = s.usar_runa(c, ui);
    assert_eq!(s.w.users[ui as usize].pos, punto, "{v:?}");
    // Recién atacado por una criatura: no deja, y dice cuánto falta.
    s.llevar(ui, p);
    s.w.marcar_combate(ui);
    let v = s.usar_runa(c, ui);
    assert!(dice(&v, "en combate"), "{v:?}");
    assert!(dice(&v, "10 segundos"), "{v:?}");
    assert_eq!(s.w.users[ui as usize].pos, p);
    // A los 4 s todavía no.
    let t = s.w.get_tick_count();
    s.w.users[ui as usize].flags.ultimo_combate = Some(t.wrapping_sub(4_000));
    let v = s.usar_runa(c, ui);
    assert!(dice(&v, "6 segundos"), "{v:?}");
    assert_eq!(s.w.users[ui as usize].pos, p);
    // Pasados 10 s: sí.
    let t = s.w.get_tick_count();
    s.w.users[ui as usize].flags.ultimo_combate = Some(t.wrapping_sub(10_500));
    let v = s.usar_runa(c, ui);
    assert_eq!(s.w.users[ui as usize].pos, punto, "{v:?}");
    // Fuera de una ciudad (un mapa inseguro sin ciudad), vivo: no.
    let mapa = (1..=s.w.data.maps.len() as i16)
        .find(|&m| {
            s.w.map_info(m).is_ok_and(|i| i.pk)
                && s.w.ciudad_faccion(m).is_none()
                && s.w.indice_ciudad_de_mapa(m).is_none()
        })
        .expect("mapa inseguro sin ciudad");
    let fuera = s.libre(mapa, None);
    s.llevar(ui, fuera);
    let v = s.usar_runa(c, ui);
    assert!(dice(&v, "dentro de una ciudad"), "{v:?}");
    assert_eq!(s.w.users[ui as usize].pos, fuera);
    // Un golpe entre jugadores marca a los dos.
    let (_c2, u2) = s.pj(2, "Rival");
    s.w.users[ui as usize].flags.ultimo_combate = None;
    s.w.usuario_atacado_por_usuario(u2, ui).unwrap();
    assert!(s.w.espera_combate_runa(ui) > 9_000);
    assert!(s.w.espera_combate_runa(u2) > 9_000);
}

/// D-380: la runa (vivo) deja en el medio de la ciudad de hogar: la casilla libre, al aire
/// libre y unida caminando al punto de Ciudades.Dat más cercana a (50, 50) (o a `CentroX`/
/// `CentroY`). Con la del medio ocupada, la de al lado. Muerto sigue yendo al sacerdote.
#[test]
fn runa_lleva_al_medio_de_la_ciudad() {
    let mut s = Srv::nuevo("");
    // Cada ciudad de hogar: el centro está en el mapa de la ciudad, cerca del medio, libre, en
    // tierra, sin techo ni salida.
    for c in s.w.data.ciudades.clone() {
        let punto = WorldPos {
            map: c.map,
            x: c.x,
            y: c.y,
        };
        let d = s.w.centro_de_ciudad(punto).unwrap();
        assert_eq!(d.map, c.map, "{}", c.nombre);
        // D-577: la de Nix deja sobre el camino, un poco más arriba de la puerta.
        let (x, y, lejos) = if c.map == 34 { (35, 85, 0) } else { (50, 50, 12) };
        assert!(
            (d.x - x).abs() <= lejos && (d.y - y).abs() <= lejos,
            "{}: {d:?} lejos de donde va",
            c.nombre
        );
        assert!(
            s.w.legal_pos(d.map, d.x, d.y, false, true).unwrap(),
            "{}: {d:?}",
            c.nombre
        );
        let t = s.w.tile(d.map, d.x, d.y).unwrap();
        assert!(
            t.trigger != 1 && t.trigger < 20,
            "{}: techada {d:?}",
            c.nombre
        );
        assert_eq!(t.tile_exit.map, 0, "{}: salida en {d:?}", c.nombre);
    }
    let (c, ui) = s.pj(1, "Viajero");
    let (c2, ui2) = s.pj(2, "Viajera");
    for (k, u) in [(c, ui), (c2, ui2)] {
        s.bando(u, Faccion::Milicia);
        s.w.users[u as usize].hogar = indice(&s.w, "Illiandor");
        s.dar_runa(u);
        s.llevar(u, s.libre(184, None));
        s.drain(k);
    }
    let punto = s.w.ciudad_hogar(ui);
    let centro = s.w.centro_de_ciudad(punto).unwrap();
    let v = s.usar_runa(c, ui);
    assert_eq!(s.w.users[ui as usize].pos, centro, "{v:?}");
    assert_ne!(centro, punto);
    // El segundo cae al lado (la del medio está ocupada).
    s.usar_runa(c2, ui2);
    let p2 = s.w.users[ui2 as usize].pos;
    assert_eq!(p2.map, 194);
    assert_ne!(p2, centro);
    assert!(
        (p2.x - centro.x).abs() <= 2 && (p2.y - centro.y).abs() <= 2,
        "{centro:?} {p2:?}"
    );
    // Muerto: al sacerdote, como antes.
    s.llevar(ui, s.libre(37, None));
    s.w.user_die(ui);
    s.drain(c);
    s.usar_runa(c, ui);
    let sac = s.w.npcs[s.sacerdote(194) as usize].pos;
    let p = s.w.users[ui as usize].pos;
    assert!(
        (p.x - sac.x).abs() <= 2 && (p.y - sac.y).abs() <= 2,
        "{sac:?}: {p:?}"
    );
}

/// D-380: `CentroX`/`CentroY` de Ciudades.Dat mandan sobre (50, 50).
#[test]
fn centro_de_ciudades_dat() {
    let dir = std::env::temp_dir().join(format!("coverao-centro-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join("Ciudades.Dat");
    std::fs::write(
        &p,
        "[NIX]\nX=40\nY=87\nMAPA=34\nCentroX=45\nCentroY=60\n[Otra]\nX=1\nY=1\nMAPA=1\nCentroX=0\n",
    )
    .unwrap();
    let c = ao_data::ciudades::load_ciudades_from(&p);
    assert_eq!(c[0].centro, Some((45, 60)));
    assert_eq!(c[1].centro, None);
    let mut s = Srv::nuevo("");
    s.w.data.ciudades[0].centro = Some((45, 60));
    let d =
        s.w.centro_de_ciudad(WorldPos {
            map: 34,
            x: 40,
            y: 87,
        })
        .unwrap();
    assert!((d.x - 45).abs() <= 3 && (d.y - 60).abs() <= 3, "{d:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn personajes_viejos_y_opcion_apagada_son_de_nix() {
    let mut s = Srv::nuevo("hogar_sacerdote = false");
    let (c, ui) = s.pj(1, "Antiguo");
    s.w.users[ui as usize].hogar = 6;
    assert_eq!(s.w.ciudad_hogar(ui).map, 34);
    let v = s.enviar(c, &ClientPacket::Hogar);
    assert!(dice(&v, "estando muerto"), "{v:?}");
    let s = Srv::nuevo("");
    // Hogar 0 o fuera de rango: Nix.
    let mut s = s;
    let (_, ui) = s.pj(1, "Raro");
    for h in [0, 1, 99] {
        s.w.users[ui as usize].hogar = h;
        assert_eq!(s.w.ciudad_hogar(ui).map, 34, "hogar {h}");
    }
}

// ------------------------------------------------------------------ PvP (D-075)

#[test]
fn pvp_segun_la_faccion_de_la_ciudad() {
    let mut s = Srv::nuevo("");
    let (ca, a) = s.pj(1, "Atacante");
    let (_, v) = s.pj(2, "Victima");
    let probar = |s: &mut Srv, map: i16, fa: Faccion, fv: Faccion| -> (bool, Vec<String>) {
        s.bando(a, fa);
        s.bando(v, fv);
        let pa = s.libre(map, None);
        s.llevar(a, pa);
        let mut cerca = pa;
        cerca.x += 1;
        let pv = s.libre(map, Some(cerca));
        s.llevar(v, pv);
        let ok = s.w.puede_atacar(a, v).unwrap();
        (ok, s.drain(ca))
    };
    const SEGURA: &str = "Esta es una zona segura, aqui no podes atacar otros usuarios.";
    // Ullathorpe (Sagrada Orden): el ciudadano está a salvo; el renegado no.
    let (ok, m) = probar(&mut s, 1, Faccion::Caos, Faccion::Real);
    assert!(!ok && dice(&m, SEGURA), "{m:?}");
    let (ok, m) = probar(&mut s, 1, Faccion::Real, Faccion::Caos);
    assert!(ok, "{m:?}");
    let (ok, m) = probar(&mut s, 1, Faccion::Real, Faccion::Milicia);
    assert!(ok, "republicano en ciudad de la Sagrada Orden: {m:?}");
    // Suramei (Milicia).
    let (ok, m) = probar(&mut s, 184, Faccion::Real, Faccion::Milicia);
    assert!(!ok && dice(&m, SEGURA), "{m:?}");
    let (ok, _) = probar(&mut s, 184, Faccion::Milicia, Faccion::Real);
    assert!(ok);
    // Orac (Caos): dos renegados no se pueden atacar; un ciudadano sí puede ser atacado.
    let (ok, m) = probar(&mut s, 180, Faccion::Caos, Faccion::Caos);
    assert!(!ok && dice(&m, SEGURA), "{m:?}");
    let (ok, _) = probar(&mut s, 180, Faccion::Caos, Faccion::Real);
    assert!(ok);
    // Tiama (neutral): nadie.
    for (fa, fv) in [
        (Faccion::Caos, Faccion::Real),
        (Faccion::Real, Faccion::Milicia),
        (Faccion::Milicia, Faccion::Caos),
    ] {
        let (ok, m) = probar(&mut s, 20, fa, fv);
        assert!(!ok && dice(&m, SEGURA), "{fa:?} -> {fv:?}: {m:?}");
    }
    // Zona republicana con Segura=0 (mapa 806): no protege.
    let (ok, _) = probar(&mut s, 806, Faccion::Caos, Faccion::Milicia);
    assert!(ok);
    // Mapa sin facción: como el VB6 (el 37, Newbie Dungeon, es neutral desde D-235).
    let (ok, _) = probar(&mut s, 68, Faccion::Caos, Faccion::Real);
    assert!(ok);
    // La Armada (Ciudadano = 0) cuenta como de la Sagrada Orden.
    s.bando(v, Faccion::Real);
    let fc = &mut s.w.users[v as usize].faccion;
    fc.ciudadano = 0;
    fc.armada_real = 1;
    assert_eq!(s.w.bando(v), Some(Faccion::Real));
    s.bando(a, Faccion::Caos);
    s.llevar(a, s.libre(34, None));
    let pa = s.w.users[a as usize].pos;
    s.llevar(v, s.libre(34, Some(WorldPos { x: pa.x + 1, ..pa })));
    assert!(!s.w.puede_atacar(a, v).unwrap());
}

#[test]
fn pvp_sin_la_opcion_como_el_vb6() {
    let mut s = Srv::nuevo("ciudades_faccion = false");
    let (_, a) = s.pj(1, "Atacante");
    let (_, v) = s.pj(2, "Victima");
    s.bando(a, Faccion::Caos);
    s.bando(v, Faccion::Real);
    s.llevar(a, s.libre(218, None));
    let pa = s.w.users[a as usize].pos;
    let pv = s.libre(218, Some(WorldPos { x: pa.x + 1, ..pa }));
    s.llevar(v, pv);
    let zona_segura = |s: &Srv, p: WorldPos| s.w.tile(p.map, p.x, p.y).unwrap().trigger == 4;
    let esperado = !zona_segura(&s, pa) && !zona_segura(&s, pv);
    assert_eq!(s.w.puede_atacar(a, v).unwrap(), esperado);
}

// ------------------------------------------------------------------ guardias (D-075)

/// Pone al usuario al lado del guardia `ni` y corre su IA una vez. `true` si lo atacó.
fn guardia_ataca(s: &mut Srv, ni: i16, ui: i16) -> bool {
    let gp = s.w.npcs[ni as usize].pos;
    let mut lugar = None;
    for (dx, dy) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
        let p = WorldPos {
            map: gp.map,
            x: gp.x + dx,
            y: gp.y + dy,
        };
        if s.w.legal_pos(p.map, p.x, p.y, false, true).unwrap_or(false) {
            lugar = Some(p);
            break;
        }
    }
    let p = lugar.expect("guardia encerrado");
    s.llevar(ui, p);
    {
        let u = &mut s.w.users[ui as usize];
        u.flags.atacado_por_npc = 0;
        u.flags.atacado_por_user = 0;
        u.stats.max_hp = 30000;
        u.stats.min_hp = 30000;
    }
    {
        let n = &mut s.w.npcs[ni as usize];
        n.can_attack = 1;
        n.flags.attacked_by = 0;
        n.flags.inmovilizado = 0;
    }
    s.w.npc_ai(ni);
    s.w.take_outbox();
    let u = &s.w.users[ui as usize];
    let atacado = u.flags.atacado_por_npc == ni || u.stats.min_hp < 30000;
    // Que el guardia vuelva a su lugar para la próxima prueba.
    let n = &mut s.w.npcs[ni as usize];
    n.target = 0;
    atacado
}

#[test]
fn guardias_atacan_a_las_facciones_enemigas() {
    let mut s = Srv::nuevo("");
    let (_, ui) = s.pj(1, "Intruso");
    let casos: [(i16, i16, &str); 4] = [
        (6, 1, "Sagrada Orden en Ullathorpe"),
        (138, 184, "Milicia en Suramei"),
        (13, 180, "Caos en Orac"),
        (13, 793, "Caos en Ruinas Caóticas"),
    ];
    for (numero, map, que) in casos {
        let ni = s.npc(numero, map);
        let duena = s.w.faccion_guardia(ni).unwrap();
        for f in [Faccion::Real, Faccion::Milicia, Faccion::Caos] {
            s.bando(ui, f);
            assert_eq!(
                s.w.guardia_enemigo(ni, ui, numero == 13),
                f != duena,
                "{que}: {f:?}"
            );
            assert_eq!(guardia_ataca(&mut s, ni, ui), f != duena, "{que}: {f:?}");
        }
        // Miembros de las fuerzas: la Armada y el Caos no tienen Ciudadano/Renegado.
        let fc = &mut s.w.users[ui as usize].faccion;
        *fc = Default::default();
        match duena {
            Faccion::Real => fc.armada_real = 1,
            Faccion::Milicia => fc.milicia = 1,
            _ => fc.fuerzas_caos = 1,
        }
        assert!(!guardia_ataca(&mut s, ni, ui), "{que}: su propia fuerza");
    }
    // Muerto: no.
    s.bando(ui, Faccion::Caos);
    let ni = s.npc(6, 1);
    s.w.user_die(ui);
    assert!(!guardia_ataca(&mut s, ni, ui));
}

#[test]
fn guardias_sin_la_opcion_como_el_vb6() {
    let mut s = Srv::nuevo("ciudades_faccion = false");
    let (_, ui) = s.pj(1, "Intruso");
    let real = s.npc(6, 1);
    let caos = s.npc(13, 180);
    assert_eq!(s.w.faccion_guardia(real), None);
    // VB6: el guardia real sólo ataca renegados (`esRene`)...
    s.bando(ui, Faccion::Milicia);
    assert!(!guardia_ataca(&mut s, real, ui));
    s.bando(ui, Faccion::Caos);
    assert!(guardia_ataca(&mut s, real, ui));
    // ... y el del caos a los que no lo son, incluidos los del Caos (Renegado = 0).
    let fc = &mut s.w.users[ui as usize].faccion;
    fc.renegado = 0;
    fc.fuerzas_caos = 1;
    assert!(guardia_ataca(&mut s, caos, ui));
}

// ------------------------------------------------------------------ vida (D-076)

#[test]
fn vida_por_nivel_con_constitucion_minima() {
    let mut s = Srv::nuevo("");
    assert_eq!(s.w.opts.constitucion_minima_vida, 16);
    let (_, ui) = s.pj(1, "Magito");
    {
        let u = &mut s.w.users[ui as usize];
        u.clase = class::MAGO as i32;
        u.stats.user_atributos[4] = 6; // Constitución
        u.stats.elv = 19;
        u.stats.max_hp = 33;
        u.stats.min_hp = 10;
    }
    // ModVida(Mago) = 7; promedio = 7 - (21 - max(6, 16)) * 0.5 = 4.5;
    // 15 + 18 × 4.5 = 96.
    assert_eq!(s.w.data.balance.mod_vida[class::MAGO as usize - 1], 7.0);
    s.w.recalcular_vida_por_constitucion(ui);
    assert_eq!(s.w.users[ui as usize].stats.max_hp, 96);
    assert_eq!(
        s.w.users[ui as usize].stats.min_hp, 10,
        "la vida actual no se llena"
    );
    // Nunca baja a nadie.
    s.w.users[ui as usize].stats.max_hp = 120;
    s.w.recalcular_vida_por_constitucion(ui);
    assert_eq!(s.w.users[ui as usize].stats.max_hp, 120);
    // Vivo con vida 0 o menos: se llena.
    {
        let u = &mut s.w.users[ui as usize];
        u.stats.max_hp = -1;
        u.stats.min_hp = -1;
    }
    s.w.recalcular_vida_por_constitucion(ui);
    assert_eq!(s.w.users[ui as usize].stats.max_hp, 96);
    assert_eq!(s.w.users[ui as usize].stats.min_hp, 96);
    // Al subir de nivel usa el promedio nuevo: con 4.5 los aumentos son 3 a 6
    // (más el piso de D-067).
    for _ in 0..10 {
        let antes = s.w.users[ui as usize].stats.max_hp;
        let elu = s.w.users[ui as usize].stats.elu;
        s.w.users[ui as usize].stats.exp = elu as f64;
        s.w.check_user_level(ui);
        let d = s.w.users[ui as usize].stats.max_hp - antes;
        assert!((3..=6).contains(&d), "aumento {d}");
    }
}

#[test]
fn vida_al_entrar_se_recalcula() {
    let mut s = Srv::nuevo("");
    let (c, ui) = s.pj(1, "Magazo");
    {
        let u = &mut s.w.users[ui as usize];
        u.clase = class::MAGO as i32;
        u.stats.user_atributos[4] = 6;
        u.stats.user_atributos_backup = u.stats.user_atributos;
        u.stats.elv = 19;
        u.stats.max_hp = 30;
        u.stats.min_hp = 30;
    }
    let name = s.w.users[ui as usize].name.clone();
    // Se corta la conexión (se guarda el personaje) y vuelve a entrar.
    s.w.closed(c);
    s.w.close_user(ui);
    s.w.take_outbox();
    assert!(!s.w.users[ui as usize].flags.user_logged);
    let c2 = 10;
    s.w.accept(c2, "10.8.0.10");
    s.drain(c2);
    s.enviar(
        c2,
        &ClientPacket::ConnectAccount {
            user_name: "cta1".into(),
            user_password: "clave".into(),
        },
    );
    s.enviar(
        c2,
        &ClientPacket::LoginExistingChar {
            user_name: name,
            cuenta: "cta1".into(),
        },
    );
    let ui = s.w.sock_slots[&c2];
    let st = &s.w.users[ui as usize].stats;
    assert_eq!(st.elv, 19);
    assert_eq!(st.max_hp, 96);
    assert_eq!(st.min_hp, 30);
}

#[test]
fn vida_sin_la_opcion_como_el_vb6() {
    let mut s = Srv::nuevo("constitucion_minima_vida = 0");
    let (_, ui) = s.pj(1, "Magote");
    {
        let u = &mut s.w.users[ui as usize];
        u.clase = class::MAGO as i32;
        u.stats.user_atributos[4] = 6;
        u.stats.elv = 19;
        u.stats.max_hp = 33;
    }
    s.w.recalcular_vida_por_constitucion(ui);
    assert_eq!(s.w.users[ui as usize].stats.max_hp, 33);
    assert_eq!(ao_game::niveles::promedio_vida(7.0, 6, 0), -0.5);
    assert_eq!(ao_game::niveles::promedio_vida(7.0, 6, 16), 4.5);
    assert_eq!(ao_game::niveles::promedio_vida(7.0, 18, 16), 5.5);
}

// ------------------------------------------------------------------ drops (D-080, D-085)

/// D-080: `ObjN=idx-cant-prob` en `datos-editados/Dat/NPCs.dat`. El lobo (NPC501) tiene
/// `Obj1=414-1-30` (Piel de Lobo, 30 % desde D-541) y `Obj2=27-1-20` (Chuleta, 20 %); sin la opción, 9 %
/// para los dos como el VB6 (`ProbTirar = 9`, MODULO_NPCs.bas:803).
#[test]
fn drops_con_probabilidad_por_objeto() {
    for (compat, p1, p2) in [("", 30, 20), ("drop_probabilidad_por_objeto = false", 9, 9)] {
        let mut s = Srv::nuevo(compat);
        let ni = s.w.open_npc(501, true).unwrap();
        let n = &s.w.npcs[ni as usize];
        assert_eq!(n.invent.nro_items, 2);
        let o = &n.invent.object;
        assert_eq!((o[0].obj_index, o[0].amount, o[0].prob_tirar), (414, 1, p1));
        assert_eq!((o[1].obj_index, o[1].amount, o[1].prob_tirar), (27, 1, p2));
    }
    assert_eq!(ao_game::npc::prob_tirar_dat("414-1"), None);
    assert_eq!(ao_game::npc::prob_tirar_dat("414-1-35"), Some(35));
    assert_eq!(ao_game::npc::prob_tirar_dat("414-1-250"), Some(100));
    assert_eq!(ao_game::npc::prob_tirar_dat("414-1-x"), Some(0));
    // Casi todos los NPC hostiles que se pueden matar tienen algo para soltar.
    let s = Srv::nuevo("");
    let leer = s.w.data.npcs_dat.as_ref().unwrap();
    let con_drops = (500..=620)
        .filter(|n| {
            let sec = format!("NPC{n}");
            leer.key_exists(&sec)
                && leer.get_value(&sec, "Hostile") == "1"
                && vb6compat::strings::val(&leer.get_value(&sec, "NROITEMS")) > 0.0
        })
        .count();
    assert!(con_drops >= 100, "{con_drops}");
}

/// Suma del oro en el piso alrededor de `p`.
fn oro_cerca(w: &World, p: WorldPos) -> i32 {
    let mut total = 0;
    for y in p.y - 6..=p.y + 6 {
        for x in p.x - 6..=p.x + 6 {
            if let Ok(t) = w.tile(p.map, x, y) {
                if t.obj_info.obj_index == 12 {
                    total += t.obj_info.amount as i32;
                }
            }
        }
    }
    total
}

/// D-085: `NPCTirarOro` con `GiveGLD > 100001` suma el oro a `UserList(UserIndex)`
/// (MODULO_NPCs.bas:709-710); con `UserIndex = 0` (el NPC no lo mató un usuario) da error 9 y
/// `MuereNpc` corta antes de tirar los objetos. Con la opción el oro cae al piso.
#[test]
fn oro_de_npc_sin_usuario_cae_al_piso() {
    // Con `oro_al_bolsillo` (D-622) la que no mató un jugador no deja oro.
    for (compat, piso) in [("", true), ("oro_npc_sin_usuario_al_piso = false", false)] {
        let mut s = Srv::nuevo(&format!("oro_al_bolsillo = false\n{compat}"));
        let ni = (1..s.w.npcs.len())
            .find(|&i| s.w.npcs[i].flags.npc_active && s.w.npcs[i].numero == 501)
            .expect("no hay lobos") as i16;
        let p = s.w.npcs[ni as usize].pos;
        let antes = oro_cerca(&s.w, p);
        {
            let n = &mut s.w.npcs[ni as usize];
            n.give_gld = 120_000;
            n.invent.object[0].prob_tirar = 100; // Piel de Lobo seguro.
        }
        s.w.muere_npc(ni, 0);
        let oro = oro_cerca(&s.w, p) - antes;
        let piel = (p.y - 6..=p.y + 6).any(|y| {
            (p.x - 6..=p.x + 6).any(|x| {
                s.w.tile(p.map, x, y)
                    .is_ok_and(|t| t.obj_info.obj_index == 414)
            })
        });
        if piso {
            // 120.000 en pilas de 10.000.
            assert_eq!(oro, 120_000);
            assert!(piel, "los objetos se tiran después del oro");
        } else {
            assert_eq!(oro, 0);
            assert!(!piel, "error 9 antes de NPC_TIRAR_ITEMS");
        }
    }
}

// ------------------------------------------------------------------ progreso lento y oro (D-506)

/// D-506: la experiencia que pide cada nivel sale de `Dat/Niveles.dat`: al crear, al subir y con
/// `/MOD nivel`; el que venía de otra curva conserva el porcentaje que llevaba.
#[test]
fn curva_de_experiencia_propia() {
    let mut s = Srv::nuevo("");
    let curva = s.w.data.niveles.clone().expect("falta datos-editados/Dat/Niveles.dat");
    let (_, ui) = s.pj(1, "Lentisimo");
    let u = ui as usize;
    // `pj` lo deja en un nivel más alto sin tocar el ELU: el que puso la creación es el del 1.
    assert_eq!(s.w.users[u].stats.elu, curva.elu(1).unwrap());
    s.w.users[u].stats.elv = 1;
    // Sube con lo justo y pide lo del nivel nuevo.
    for n in 1..60u8 {
        let elu = curva.elu(n).unwrap();
        s.w.users[u].stats.exp = elu as f64 - 1.0;
        s.w.check_user_level(ui);
        assert_eq!(s.w.users[u].stats.elv, n, "un punto antes no sube");
        s.w.users[u].stats.exp = elu as f64;
        s.w.check_user_level(ui);
        let st = &s.w.users[u].stats;
        assert_eq!((st.elv, st.exp, st.elu), (n + 1, 0.0, curva.elu(n + 1).unwrap_or(0)));
    }
    // Un 30 guardado con la curva del VB6, al 40 %: sigue siendo 30, al 40 %.
    let vieja = ao_game::niveles::elu_de_nivel(30, 60);
    let nueva = curva.elu(30).unwrap();
    assert_ne!(vieja, nueva);
    let st = &mut s.w.users[u].stats;
    (st.elv, st.elu, st.exp) = (30, vieja, vieja as f64 * 0.4);
    s.w.reparar_elu(ui);
    s.w.check_user_level(ui);
    let st = &s.w.users[u].stats;
    assert_eq!((st.elv, st.elu), (30, nueva));
    assert!((st.exp / nueva as f64 - 0.4).abs() < 0.001, "{}", st.exp);
}

/// D-506: oro de las criaturas con `[INIT] MultiplicadorOro`: el que daba el oro directo (más de
/// 100.001 con el × 40) lo sigue dando directo y el resto al piso, sin `oro_al_bolsillo` (D-622).
#[test]
fn oro_de_las_criaturas_con_multiplicador() {
    let mut s = Srv::nuevo("oro_al_bolsillo = false");
    let mult = s.w.multiplicador_oro();
    assert!(mult < 40.0, "{mult}");
    let (_, ui) = s.pj(1, "Cazarrecompensas");
    let p = s.w.users[ui as usize].pos;
    // Medusa: más de 2.500 en NPCs.dat (100.000 con el × 40). Lobo invernal: 150.
    let npcs = vb6compat::ini::ProfileFile::load(&s.w.paths.data("Dat/NPCs.dat"));
    for (npc, directo) in [(553, true), (580, false)] {
        let give: i32 = npcs.get(&format!("NPC{npc}"), "GiveGLD").trim().parse().unwrap();
        assert_eq!(give > 2_500, directo, "NPC{npc}: {give}");
        let cerca = ao_data::maps::WorldPos { map: p.map, x: p.x + 2, y: p.y };
        let ni = s.w.spawn_npc(npc, cerca, false, false).unwrap();
        let donde = s.w.npcs[ni as usize].pos;
        let esperado = (give as f64 * mult) as i32;
        assert_eq!(s.w.npcs[ni as usize].give_gld, esperado, "NPC{npc}");
        let (antes, piso) = (s.w.users[ui as usize].stats.gld, oro_cerca(&s.w, donde));
        s.w.muere_npc(ni, ui);
        let gano = s.w.users[ui as usize].stats.gld - antes;
        let cayo = oro_cerca(&s.w, donde) - piso;
        assert_eq!((gano, cayo), if directo { (esperado, 0) } else { (0, esperado) }, "NPC{npc}");
    }
}

/// D-506: pegarle al muñeco de entrenamiento da el porcentaje de `ExperienciaMuneco`.
#[test]
fn el_muneco_da_menos_experiencia() {
    let mut s = Srv::nuevo("");
    let (_, ui) = s.pj(1, "Pegamunecos");
    let u = ui as usize;
    let pct = s.w.data.niveles.as_ref().unwrap().muneco_pct;
    assert!(pct < 100);
    let mut gana = |pct: i32| {
        s.w.data.niveles.as_mut().unwrap().muneco_pct = pct;
        s.w.rng = vb6compat::rnd::VbRng::with_seed(77);
        let st = &mut s.w.users[u].stats;
        (st.elv, st.min_hit, st.max_hit) = (40, 100, 100);
        st.user_skills.fill(100); // Subir un skill da 50 de experiencia aparte.
        st.elu = s.w.data.niveles.as_ref().unwrap().elu(40).unwrap();
        s.w.users[u].stats.exp = 0.0;
        for _ in 0..40 {
            s.w.usuario_ataca_puesto(ui).unwrap();
        }
        s.w.users[u].stats.exp
    };
    let (todo, parte) = (gana(100), gana(pct));
    assert!(todo > 0.0);
    // Cada golpe redondea.
    assert!((parte - todo * pct as f64 / 100.0).abs() <= 40.0, "{parte} de {todo}");
}

// ------------------------------------------------------------------ vida (D-082)

/// D-082: `datos-editados/Dat/Balance.dat` con las distribuciones de AO 0.13 (ao-server
/// Balance.dat:154-165) y la corrección del promedio entero activada.
#[test]
fn distribucion_de_vida_013() {
    let s = Srv::nuevo("");
    assert!(s.w.opts.distribucion_vida_013);
    assert_eq!(
        s.w.data.balance.distribucion_entera_vida,
        [10, 20, 40, 20, 10]
    );
    assert_eq!(
        s.w.data.balance.distribucion_semientera_vida,
        [10, 40, 40, 10]
    );
    let s = Srv::nuevo("distribucion_vida_013 = false");
    assert!(!s.w.opts.distribucion_vida_013);
}

// ------------------------------------------------------------------ comercio (D-087)

/// D-087: `UserCommerceEnd` (ID 16) sin comercio entre usuarios. El VB6 evalúa
/// `UserList(.ComUsu.DestUsu)` con `DestUsu = 0` (Protocol.bas:1929) ⇒ error 9 y cierra.
#[test]
fn fin_de_comercio_sin_comercio_se_ignora() {
    for (compat, abierta) in [
        ("", true),
        ("ignorar_fin_comercio_sin_comercio = false", false),
    ] {
        let mut s = Srv::nuevo(compat);
        let (c, ui) = s.pj(1, "Mercader");
        s.enviar(c, &ClientPacket::UserCommerceEnd);
        assert_eq!(s.w.sock_slots.contains_key(&c), abierta, "{compat}");
        assert_eq!(s.w.users[ui as usize].flags.user_logged, abierta);
    }
}

// ------------------------------------------------------------------ sacerdotes (D-088)

/// D-088: el sacerdote de una ciudad de facción no atiende a los enemigos de la ciudad
/// (misma tabla que los guardias, D-075). Los neutrales atienden a todos.
#[test]
fn sacerdote_no_atiende_a_enemigos() {
    let mut s = Srv::nuevo("");
    let (c, ui) = s.pj(1, "Renegon");
    s.bando(ui, Faccion::Caos);
    // Ullathorpe (mapa 1) es de la Sagrada Orden.
    let sac = s.sacerdote(1);
    let sp = s.w.npcs[sac as usize].pos;
    s.llevar(ui, s.libre(1, Some(sp)));
    s.w.user_die(ui);
    s.drain(c);
    s.w.users[ui as usize].flags.target_npc = sac;
    let v = s.enviar(c, &ClientPacket::Resucitate);
    assert!(
        dice(&v, "El sacerdote no atiende a los enemigos de"),
        "{v:?}"
    );
    assert_eq!(s.w.users[ui as usize].flags.muerto, 1);
    let v = s.enviar(
        c,
        &ClientPacket::DoubleClick {
            x: sp.x as u8,
            y: sp.y as u8,
        },
    );
    assert!(dice(&v, "no atiende"), "{v:?}");
    assert!(!s.w.users[ui as usize].flags.resucitando);
    let v = s.enviar(c, &ClientPacket::Hogar);
    assert!(dice(&v, "no atiende"), "{v:?}");
    assert_eq!(s.w.users[ui as usize].hogar, 1);
    // Vivo y herido: tampoco lo cura.
    s.w.revivir_usuario(ui);
    s.w.users[ui as usize].flags.muerto = 0;
    s.w.users[ui as usize].stats.min_hp = 1;
    let v = s.enviar(c, &ClientPacket::Heal);
    assert!(dice(&v, "no atiende"), "{v:?}");
    assert_eq!(s.w.users[ui as usize].stats.min_hp, 1);
    // En una neutral (Rinkel) sí.
    let sac = s.sacerdote(20);
    let sp = s.w.npcs[sac as usize].pos;
    s.llevar(ui, s.libre(20, Some(sp)));
    s.w.users[ui as usize].flags.target_npc = sac;
    let v = s.enviar(c, &ClientPacket::Heal);
    assert!(dice(&v, "curado"), "{v:?}");
    let u = &s.w.users[ui as usize];
    assert_eq!(u.stats.min_hp, u.stats.max_hp);
    // Un ciudadano en Ullathorpe sí.
    s.bando(ui, Faccion::Real);
    let sac = s.sacerdote(1);
    let sp = s.w.npcs[sac as usize].pos;
    s.llevar(ui, s.libre(1, Some(sp)));
    s.w.users[ui as usize].flags.target_npc = sac;
    s.w.users[ui as usize].stats.min_hp = 1;
    s.w.users[ui as usize].flags.sacerdote_desde = 0; // Pasaron los 10 s (D-623).
    let v = s.enviar(c, &ClientPacket::Heal);
    assert!(dice(&v, "curado"), "{v:?}");
    // Sin la opción, como el VB6: atiende a todos.
    let mut s = Srv::nuevo("sacerdotes_faccion = false");
    let (c, ui) = s.pj(1, "Renegote");
    s.bando(ui, Faccion::Caos);
    let sac = s.sacerdote(1);
    let sp = s.w.npcs[sac as usize].pos;
    s.llevar(ui, s.libre(1, Some(sp)));
    s.w.users[ui as usize].flags.target_npc = sac;
    s.w.users[ui as usize].stats.min_hp = 1;
    let v = s.enviar(c, &ClientPacket::Heal);
    assert!(dice(&v, "curado"), "{v:?}");
}

// ------------------------------------------------------------------ comerciantes y piratas (D-463)

/// NPC activo del mapa que cumple `f`, y el usuario al lado con el NPC elegido.
fn junto_a(s: &mut Srv, ui: i16, map: i16, f: impl Fn(&ao_game::npc::Npc) -> bool) -> i16 {
    let ni = (1..s.w.npcs.len() as i16)
        .find(|&i| {
            let n = &s.w.npcs[i as usize];
            n.flags.npc_active && n.pos.map == map && f(n)
        })
        .unwrap_or_else(|| panic!("no está el NPC en {map}"));
    let p = s.w.npcs[ni as usize].pos;
    s.llevar(ui, s.libre(map, Some(p)));
    s.w.users[ui as usize].flags.comerciando = false;
    s.w.users[ui as usize].flags.target_user = 0;
    s.w.users[ui as usize].flags.target_npc = ni;
    ni
}

/// D-463: los comerciantes y la veterinaria de una ciudad de facción no atienden a sus
/// enemigos, ni con doble clic ni con /COMERCIAR. En una neutral atienden a todos.
#[test]
fn comerciante_no_atiende_a_enemigos() {
    let vende = |n: &ao_game::npc::Npc| n.comercia == 1 && n.npc_type != 7;
    let abre = |s: &mut Srv, c, ui: i16, ni: i16, doble: bool| {
        s.w.users[ui as usize].flags.comerciando = false;
        let p = s.w.npcs[ni as usize].pos;
        let v = if doble {
            s.enviar(c, &ClientPacket::DoubleClick { x: p.x as u8, y: p.y as u8 })
        } else {
            s.enviar(c, &ClientPacket::CommerceStart)
        };
        let abrio = s.w.users[ui as usize].flags.comerciando;
        (abrio, v)
    };
    // Nix (Sagrada Orden), Illiandor (Milicia), Orac (Caos) y Rinkel (neutral).
    let casos = [
        (34, [true, false, false]),
        (194, [false, true, false]),
        (180, [false, false, true]),
        (20, [true, true, true]),
    ];
    let mut s = Srv::nuevo("");
    let (c, ui) = s.pj(1, "Comprador");
    for (map, atiende) in casos {
        let bandos = [Faccion::Real, Faccion::Milicia, Faccion::Caos];
        for (b, quiere) in bandos.into_iter().zip(atiende) {
            s.bando(ui, b);
            let ni = junto_a(&mut s, ui, map, vende);
            for doble in [true, false] {
                let (abrio, v) = abre(&mut s, c, ui, ni, doble);
                assert_eq!(abrio, quiere, "{map} {b:?} doble={doble}: {v:?}");
                if !quiere {
                    assert!(dice(&v, "No atiendo a los enemigos de"), "{v:?}");
                }
            }
        }
    }
    // Sin la opción, como el VB6.
    let mut s = Srv::nuevo("comerciantes_faccion = false");
    let (c, ui) = s.pj(1, "Comprador");
    s.bando(ui, Faccion::Caos);
    let ni = junto_a(&mut s, ui, 34, vende);
    assert!(abre(&mut s, c, ui, ni, true).0);
}

/// D-463: el pirata atiende a todos, pero sólo vende y acepta pasajes a ciudades de la facción
/// del usuario o neutrales: a Orac, sólo los del Caos.
#[test]
fn piratas_no_llevan_a_ciudades_enemigas() {
    // Desde Nix, a: Banderbill (Sagrada Orden), Illiandor (Milicia), Orac (Caos), Rinkel,
    // Nueva Esperanza y Tiama (neutrales).
    let destinos = [
        (61, [true, false, false]),
        (179, [false, true, false]),
        (181, [false, false, true]),
        (99, [true, true, true]),
        (111, [true, true, true]),
        (217, [true, true, true]),
    ];
    let mut s = Srv::nuevo("");
    let (c, ui) = s.pj(1, "Viajero");
    for (hasta, puede) in destinos {
        for (b, quiere) in [Faccion::Real, Faccion::Milicia, Faccion::Caos].into_iter().zip(puede) {
            s.bando(ui, b);
            let ni = junto_a(&mut s, ui, 34, |n| n.npc_type == 7);
            let slot = s.w.npcs[ni as usize]
                .invent
                .object
                .iter()
                .position(|o| {
                    o.obj_index > 0
                        && s.w.data.objs.get(o.obj_index as i32).unwrap().hasta_map == hasta
                })
                .unwrap_or_else(|| panic!("el pirata de Nix no vende a {hasta}"));
            let oi = s.w.npcs[ni as usize].invent.object[slot].obj_index;
            s.w.users[ui as usize].stats.gld = 100_000;
            s.w.users[ui as usize].stats.elv = 40;
            let v = s.enviar(c, &ClientPacket::CommerceStart);
            assert!(s.w.users[ui as usize].flags.comerciando, "{b:?} {v:?}");
            let v = s.enviar(c, &ClientPacket::CommerceBuy { slot: slot as u8 + 1, amount: 1 });
            let u = &mut s.w.users[ui as usize];
            let mio = u.invent.object.iter().position(|o| o.obj_index == oi);
            assert_eq!(mio.is_some(), quiere, "comprar a {hasta} {b:?}: {v:?}");
            assert_eq!(u.stats.gld < 100_000, quiere);
            if !quiere {
                assert!(dice(&v, "No llevamos a los enemigos de"), "{v:?}");
            }
            // Con el pasaje ya en la mano tampoco se viaja a una enemiga.
            u.flags.comerciando = false;
            let k = mio.unwrap_or(20);
            u.invent.object[k].obj_index = oi;
            u.invent.object[k].amount = 1;
            let obj = s.w.data.objs.get(oi as i32).unwrap().clone();
            let v = s.enviar(c, &ClientPacket::UseItem { slot: k as u8 + 1 });
            assert_eq!(
                s.w.users[ui as usize].pos.map == obj.hasta_map as i16,
                quiere,
                "viajar a {hasta} {b:?}: {v:?}"
            );
            let u = &mut s.w.users[ui as usize];
            u.invent.object[k].obj_index = 0;
            u.invent.object[k].amount = 0;
            s.w.users[ui as usize].counters.timer_usar = 0;
        }
    }
}

// ------------------------------------------------------------------ hogar por facción (D-089)

/// D-089: si el hogar es de una ciudad enemiga (o no existe) la runa lleva a la ciudad de la
/// facción: renegado → Rinkel, Sagrada Orden → Nix, Milicia → Illiandor, Caos → Orac.
#[test]
fn hogar_por_defecto_segun_faccion() {
    let mut s = Srv::nuevo("");
    let (c, ui) = s.pj(1, "Errante");
    let nix = indice(&s.w, "NIX");
    // Renegado con hogar Nix (el de todos los personajes nuevos): Rinkel (mapa 20).
    s.bando(ui, Faccion::Caos);
    s.w.users[ui as usize].hogar = nix;
    assert_eq!(s.w.ciudad_hogar(ui).map, 20);
    // Fuerzas del Caos: Orac (mapa 180).
    s.w.users[ui as usize].faccion.fuerzas_caos = 1;
    s.w.users[ui as usize].faccion.renegado = 0;
    assert_eq!(s.w.ciudad_hogar(ui).map, 180);
    // Republicano con hogar en una ciudad de la Sagrada Orden: Illiandor (194).
    s.bando(ui, Faccion::Milicia);
    s.w.users[ui as usize].hogar = indice(&s.w, "Ullathorpe");
    assert_eq!(s.w.ciudad_hogar(ui).map, 194);
    // ... pero si el hogar es de su facción o neutral, se respeta.
    s.w.users[ui as usize].hogar = indice(&s.w, "Suramei");
    assert_eq!(s.w.ciudad_hogar(ui).map, 184);
    s.w.users[ui as usize].hogar = indice(&s.w, "Tiama");
    assert_eq!(s.w.ciudad_hogar(ui).map, 218);
    // Ciudadano sin hogar válido: Nix.
    s.bando(ui, Faccion::Real);
    s.w.users[ui as usize].hogar = 0;
    assert_eq!(s.w.ciudad_hogar(ui).map, 34);
    // Cada ciudad por defecto tiene sacerdote, para la runa muerto.
    for n in ["Rinkel", "NIX", "Illiandor", "Orac"] {
        let ci = &s.w.data.ciudades[indice(&s.w, n) as usize - 1];
        let p = WorldPos {
            map: ci.map,
            x: ci.x,
            y: ci.y,
        };
        assert!(s.w.sacerdote_de(p).is_some(), "{n}");
    }
    // Renegado muerto con hogar Nix: la runa lo lleva al sacerdote de Rinkel.
    s.bando(ui, Faccion::Caos);
    s.w.users[ui as usize].hogar = nix;
    s.llevar(ui, s.libre(37, None));
    s.w.user_die(ui);
    s.drain(c);
    s.dar_runa(ui);
    let v = s.usar_runa(c, ui);
    assert_eq!(s.w.users[ui as usize].pos.map, 20, "{v:?}");
    // Sin la opción: Nix.
    let mut s = Srv::nuevo("hogar_por_faccion = false");
    let (_, ui) = s.pj(1, "Errante2");
    s.bando(ui, Faccion::Caos);
    s.w.users[ui as usize].hogar = 1;
    assert_eq!(s.w.ciudad_hogar(ui).map, 34);
}

/// D-093: guardias y comerciantes de las ciudades por facción llevan el color de su facción en
/// el nombre (código de usuario + 10); las criaturas hostiles y los NPC sin la opción, blanco (0,
/// como el VB6, MODULO_NPCs.bas:457 `MakeNPCChar`).
#[test]
fn colores_de_nombre_de_los_npc() {
    let mut s = Srv::nuevo("");
    let casos: [(i16, i16, u8); 3] = [(6, 1, 12), (138, 184, 14), (13, 180, 13)];
    for (numero, map, color) in casos {
        let ni = s.npc(numero, map);
        assert_eq!(
            s.w.color_npc(ni, map),
            color,
            "NPC {numero} en el mapa {map}"
        );
    }
    // Una criatura hostil: blanco.
    let hostil = (1..=s.w.last_npc)
        .find(|&i| s.w.npcs[i as usize].hostile == 1 && s.w.npcs[i as usize].pos.map > 0)
        .unwrap();
    let m = s.w.npcs[hostil as usize].pos.map;
    assert_eq!(s.w.color_npc(hostil, m), 0);
    // Fiel al VB6.
    s.w.opts.colores_npc = false;
    let ni = s.npc(6, 1);
    assert_eq!(s.w.color_npc(ni, 1), 0);
}

/// D-093 de punta a punta: al entrar al área de un guardia, el `CharacterCreate` que recibe el
/// cliente trae el código de color de la facción.
#[test]
fn el_cliente_recibe_el_color_del_guardia() {
    let mut s = Srv::nuevo("");
    let (conn, ui) = s.pj(1, "Miron");
    let ni = s.npc(6, 1);
    let ci = s.w.npcs[ni as usize].ch.char_index;
    let np = s.w.npcs[ni as usize].pos;
    s.drain(conn);
    let mut lugar = None;
    'b: for dy in -3..=3i16 {
        for dx in -3..=3i16 {
            if s.w
                .legal_pos(np.map, np.x + dx, np.y + dy, false, true)
                .unwrap_or(false)
            {
                lugar = Some((np.x + dx, np.y + dy));
                break 'b;
            }
        }
    }
    let (x, y) = lugar.unwrap();
    s.w.warp_user_char(ui, np.map, x, y, false).unwrap();
    for i in 1..=s.w.last_user {
        s.w.flush_buffer(i);
    }
    let mut visto = None;
    for c in s.w.take_outbox() {
        if let NetCmd::Send(k, b) = c {
            if k != conn {
                continue;
            }
            let mut r = Reader::new(&b);
            while let Ok(Some(p)) = ServerPacket::decode(&mut r) {
                if let ServerPacket::CharacterCreate {
                    char_index,
                    privileges,
                    ..
                } = p
                {
                    if char_index == ci {
                        visto = Some(privileges);
                    }
                }
            }
        }
    }
    assert_eq!(visto, Some(12));
}

/// D-437: `/SALIR` (o Escape en el cliente nuevo) sale en el momento en una ciudad segura
/// para uno mismo; en una ciudad enemiga o en el campo, la espera de `IntervaloCerrarConexion`.
/// D-648: entrar otra vez con el mismo personaje no lo saca antes de una pelea, y las salas tampoco sirven
/// para escaparse.
#[test]
fn nadie_se_escapa_de_una_pelea() {
    let mut s = Srv::nuevo("arenas_duelo = true");
    let espera = s.w.data.server_ini.intervalos.intervalo_cerrar_conexion as i16;
    let (c, ui) = s.pj(1, "Saliente");
    let mapa = (1..=s.w.data.maps.len() as i16)
        .find(|&m| s.w.map_info(m).is_ok_and(|i| i.pk) && s.w.ciudad_faccion(m).is_none() && s.w.indice_ciudad_de_mapa(m).is_none())
        .expect("mapa inseguro sin ciudad");
    let fuera = s.libre(mapa, None);
    s.llevar(ui, fuera);
    let salir = |s: &Srv| s.w.users[ui as usize].counters.salir;
    s.w.marcar_combate(ui);
    s.w.users[ui as usize].flags.invisible = 1;
    s.w.users[ui as usize].flags.oculto = 1;
    assert!(s.w.check_for_same_name("saliente"));
    assert_eq!(salir(&s), espera);
    // A la vista, como con /SALIR.
    let f = &s.w.users[ui as usize].flags;
    assert_eq!((f.invisible, f.oculto), (0, 0));
    // La cuenta que ya corría no se corta ni se reinicia.
    s.w.users[ui as usize].counters.salir = 8;
    assert!(s.w.check_for_same_name("Saliente"));
    assert_eq!(salir(&s), 8);
    // El que quedó colgado sin pelear sale enseguida, como siempre.
    s.w.users[ui as usize].flags.ultimo_combate = None;
    assert!(s.w.check_for_same_name("Saliente"));
    assert_eq!(salir(&s), 1);
    assert!(!s.w.check_for_same_name("Nadie"));

    // En una ciudad enemiga, donde sí puede haber pelea.
    s.w.users[ui as usize].counters.saliendo = false;
    s.bando(ui, Faccion::Milicia);
    s.w.users[ui as usize].stats.elv = 25;
    let p = s.libre(1, None);
    s.llevar(ui, p);
    s.w.marcar_combate(ui);
    for x in [ClientPacket::Death, ClientPacket::Duelo] {
        let v = s.enviar(c, &x);
        assert!(dice(&v, "en medio de una pelea"), "{v:?}");
        assert_eq!(s.w.users[ui as usize].pos, p);
    }
    let t = s.w.get_tick_count();
    s.w.users[ui as usize].flags.ultimo_combate = Some(t.wrapping_sub(10_500));
    let v = s.enviar(c, &ClientPacket::Death);
    assert_eq!(s.w.users[ui as usize].flags.en_death, 1, "{v:?}");
    // De la sala a la cárcel: no vuelve con /SALIRDEATH.
    s.w.encarcelar(ui, 5, "Gm").unwrap();
    let v = s.enviar(c, &ClientPacket::SinDeath);
    let u = &s.w.users[ui as usize];
    assert_eq!((u.pos.map, u.counters.pena, u.flags.en_death), (ao_game::worldsave::PRISION.map, 5, 0), "{v:?}");
}

#[test]
fn salir_directo_en_zona_segura_propia() {
    let mut s = Srv::nuevo("");
    let espera = s.w.data.server_ini.intervalos.intervalo_cerrar_conexion as i16;
    assert!(espera > 0);
    let (_c, ui) = s.pj(1, "Saliente");
    let p = s.libre(1, None);
    let probar = |s: &mut Srv, bando: Faccion| {
        s.bando(ui, bando);
        s.llevar(ui, p);
        s.w.users[ui as usize].counters.saliendo = false;
        s.w.cerrar_usuario(ui);
        s.w.users[ui as usize].counters.salir
    };
    // Ullathorpe es de la Sagrada Orden: segura para los suyos, enemiga para la Milicia.
    assert_eq!(probar(&mut s, Faccion::Real), 0, "en su ciudad sale directo");
    assert_eq!(probar(&mut s, Faccion::Milicia), espera, "en ciudad enemiga espera");
    // Campo inseguro sin ciudad: espera.
    let mapa = (1..=s.w.data.maps.len() as i16)
        .find(|&m| {
            s.w.map_info(m).is_ok_and(|i| i.pk)
                && s.w.ciudad_faccion(m).is_none()
                && s.w.indice_ciudad_de_mapa(m).is_none()
        })
        .expect("mapa inseguro sin ciudad");
    let fuera = s.libre(mapa, None);
    s.bando(ui, Faccion::Real);
    s.llevar(ui, fuera);
    s.w.users[ui as usize].counters.saliendo = false;
    s.w.cerrar_usuario(ui);
    assert_eq!(s.w.users[ui as usize].counters.salir, espera);
    // Con la opción apagada, como el VB6: espera también en su ciudad.
    let mut s = Srv::nuevo("salir_directo_zona_segura = false");
    let (_c, ui) = s.pj(1, "Saliente");
    s.bando(ui, Faccion::Real);
    let p = s.libre(1, None);
    s.llevar(ui, p);
    s.w.cerrar_usuario(ui);
    assert_eq!(s.w.users[ui as usize].counters.salir, espera);
}

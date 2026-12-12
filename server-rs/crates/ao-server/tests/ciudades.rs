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

    /// Mensajes de consola que recibió la conexión `conn`.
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
                        if let ServerPacket::ConsoleMsg { chat, .. } = p {
                            out.push(chat);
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
                carisma: 18,
                constitucion: 18,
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
    let sp = s.w.npcs[sac as usize].pos;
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
    let mut s = Srv::nuevo("");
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
    assert!(dice(&v, "Zona Segura"), "{v:?}");
    assert_eq!(s.w.users[ui as usize].pos, p);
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
    // Mapa sin facción: como el VB6.
    let (ok, _) = probar(&mut s, 37, Faccion::Caos, Faccion::Real);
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

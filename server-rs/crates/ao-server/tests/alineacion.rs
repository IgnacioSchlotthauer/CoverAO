//! Bloque de alineación de Imperium / CoverAO V0.9 (D-094), salas de `/DUELO` y `/DEATH`
//! (D-095) y los faltantes chicos de `docs-migracion/REFERENCIA-IMPERIUM.md` §6 (D-096..D-105),
//! sobre los datos reales **con `datos-editados/` encima** (como se despliega). `V09/` e `INM/`
//! son las fuentes de referencia de ese documento (CoverAO V0.9 e InmortalAO).

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use ao_data::ciudades::Faccion;
use ao_data::maps::WorldPos;
use ao_game::inv::Obj;
use ao_game::world::{NetCmd, World};
use ao_protocol::{ByteQueue, ClientPacket, Reader, ServerPacket};
use ao_server::config::Config;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// `Servidor/` (sin `Codigo/`) con `datos-editados/` encima, con enlaces simbólicos, como el
/// despliegue (los nombres se comparan sin distinguir mayúsculas).
fn datos_combinados() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dst =
            std::env::temp_dir().join(format!("coverao-alineacion-datos-{}", std::process::id()));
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
            std::env::temp_dir().join(format!("coverao-alineacion-{}-{n}", std::process::id()));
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
                        match p {
                            ServerPacket::ConsoleMsg { chat, .. } => out.push(chat),
                            ServerPacket::ErrorMsg { message } => out.push(format!("ERROR: {message}")),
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
        self.pj_hogar(k, nombre, 1)
    }

    /// Como `pj`, con el `homeland` que manda el cliente al crear.
    fn pj_hogar(&mut self, k: i32, nombre: &str, homeland: u8) -> (i32, i16) {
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
                homeland,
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


fn sin_facciones(s: &mut Srv, ui: i16) {
    s.w.users[ui as usize].faccion = Default::default();
}

/// Mapa inseguro que no es de ninguna ciudad (bosque al lado de Ullathorpe).
const CAMPO: i16 = 2;

fn juntos(s: &mut Srv, a: i16, b: i16, map: i16) {
    let pa = s.libre(map, None);
    s.llevar(a, pa);
    let mut cerca = pa;
    cerca.x += 1;
    let pb = s.libre(map, Some(cerca));
    s.llevar(b, pb);
}

fn doble_clic(s: &mut Srv, conn: i32, ui: i16, ni: i16) -> Vec<String> {
    let np = s.w.npcs[ni as usize].pos;
    let mut cerca = np;
    cerca.y += 1;
    let p = s.libre(np.map, Some(cerca));
    s.llevar(ui, p);
    s.enviar(
        conn,
        &ClientPacket::DoubleClick {
            x: np.x as u8,
            y: np.y as u8,
        },
    )
}

fn seleccionar(s: &mut Srv, ui: i16, ni: i16) {
    let np = s.w.npcs[ni as usize].pos;
    let mut cerca = np;
    cerca.y += 1;
    let p = s.libre(np.map, Some(cerca));
    s.llevar(ui, p);
    s.w.users[ui as usize].flags.target_npc = ni;
}

fn tiene(s: &Srv, ui: i16, obj: i16) -> bool {
    s.w.users[ui as usize]
        .invent
        .object
        .iter()
        .any(|o| o.obj_index == obj && o.amount > 0)
}

// ------------------------------------------------------------------ opciones

#[test]
fn opciones_por_defecto() {
    // `GameOptions::default()` es el VB6; `server.toml` sin nada las activa.
    let g = ao_game::GameOptions::default();
    assert!(!g.alineacion && !g.arenas_duelo && !g.timbero_apuestas && !g.corregir_facciones);
    assert!(!g.newbie_a_su_ciudad && !g.hogar_muerto_regresa && !g.skills_montar_navegar);
    assert!(!g.hechizo_materializar && !g.veterinaria_cura && !g.sin_drop_en_ciudad_propia);
    assert!(!g.pasajes_validar_puerto);
    // `MapaDuelo = MapaDeath = 1` (Declares.bas:32-33).
    assert_eq!((g.mapa_duelo, g.mapa_death), (1, 1));
    let s = Srv::nuevo("");
    let o = &s.w.opts;
    assert!(o.alineacion && o.arenas_duelo && o.timbero_apuestas && o.corregir_facciones);
    assert!(o.newbie_a_su_ciudad && o.hogar_muerto_regresa && o.skills_montar_navegar);
    assert!(o.hechizo_materializar && o.veterinaria_cura && o.sin_drop_en_ciudad_propia);
    assert!(o.pasajes_validar_puerto);
    assert_eq!((o.mapa_duelo, o.mapa_death), (840, 841));
}

// ------------------------------------------------------------------ #1 nacer

#[test]
fn se_nace_con_la_alineacion_del_hogar() {
    let mut s = Srv::nuevo("");
    // Hogar Nix (el único que mandan hoy los clientes): ciudadano imperial
    // (V09/TCP.bas:501-506, INM/TCP.bas:443-448).
    let (_, a) = s.pj(1, "Imperial");
    let f = s.w.users[a as usize].faccion;
    assert_eq!((f.ciudadano, f.republicano, f.renegado), (1, 0, 0));
    assert_eq!(s.w.user_type_color(a), 2, "Modulo_UsUaRiOs.bas:1740-1756");
    // Hogar Illiandor: republicano (`Hogar = cIlliandor` → `Status = 3`).
    let illi = indice(&s.w, "Illiandor") as u8;
    let (_, b) = s.pj_hogar(2, "Republicano", illi);
    let f = s.w.users[b as usize].faccion;
    assert_eq!((f.ciudadano, f.republicano, f.renegado), (0, 1, 0));
    assert_eq!(s.w.user_type_color(b), 4);
    // Y nace en su ciudad (el VB6 sólo sabe ubicar el hogar `cNix`, TCP.bas:961-964).
    assert_eq!(s.w.users[b as usize].pos.map, 194);
    assert_eq!(s.w.users[a as usize].pos.map, 34);
    // D-106: hogar neutral (Rinkel) → renegado, y nace en Rinkel. Los índices son los que
    // ofrece el cliente nuevo (ao-client pantallas.rs `HOGARES`).
    let rinkel = indice(&s.w, "Rinkel") as u8;
    assert_eq!((indice(&s.w, "NIX"), illi, rinkel), (1, 7, 8), "HOGARES del cliente");
    let (_, c) = s.pj_hogar(3, "Gris", rinkel);
    let f = s.w.users[c as usize].faccion;
    assert_eq!((f.ciudadano, f.republicano, f.renegado), (0, 0, 1));
    assert_eq!(s.w.user_type_color(c), 1);
    let rk = s.w.data.ciudades[rinkel as usize - 1].map;
    assert_eq!(s.w.users[c as usize].pos.map, rk);
    // Un hogar inexistente es Nix.
    let (_, d) = s.pj_hogar(4, "Perdido", 200);
    assert_eq!(s.w.users[d as usize].hogar, 1);
    assert_eq!(s.w.users[d as usize].faccion.ciudadano, 1);

    // Sin la opción, como el VB6: 0/0/0 (TCP.bas:464, `ResetFacciones` :1226-1243).
    let mut s = Srv::nuevo("alineacion = false");
    let (_, a) = s.pj(1, "Nadie");
    let f = s.w.users[a as usize].faccion;
    assert_eq!((f.ciudadano, f.republicano, f.renegado), (0, 0, 0));
}

#[test]
fn personaje_viejo_recibe_alineacion_al_entrar() {
    let mut s = Srv::nuevo("");
    let orac = indice(&s.w, "Orac");
    let suramei = indice(&s.w, "Suramei");
    let tiama = indice(&s.w, "Tiama");
    // (hogar guardado, ciudadano, republicano, renegado)
    for (k, hogar, esperado) in [
        (1, 1, (1, 0, 0)),       // Nix, Sagrada Orden
        (2, suramei, (0, 1, 0)), // Milicia
        (3, orac, (0, 0, 1)),    // Caos
        (4, tiama, (1, 0, 0)),   // neutral
        (5, 0, (1, 0, 0)),       // sin hogar válido
    ] {
        let nombre = format!("Viejo{}", ["A", "B", "C", "D", "E"][k as usize - 1]);
        let (c, ui) = s.pj(k, &nombre);
        // Lo dejamos como un charfile anterior a D-094 y sale.
        sin_facciones(&mut s, ui);
        s.w.users[ui as usize].hogar = hogar;
        s.w.closed(c);
        s.w.close_user(ui);
        s.w.take_outbox();
        let c2 = 100 + k;
        s.w.accept(c2, &format!("10.9.0.{k}"));
        s.drain(c2);
        s.enviar(
            c2,
            &ClientPacket::ConnectAccount {
                user_name: format!("cta{k}"),
                user_password: "clave".into(),
            },
        );
        let m = s.enviar(
            c2,
            &ClientPacket::LoginExistingChar {
                user_name: nombre.clone(),
                cuenta: format!("cta{k}"),
            },
        );
        assert!(!m.iter().any(|x| x.starts_with("ERROR")), "{m:?}");
        let ui = *s
            .w
            .sock_slots
            .get(&c2)
            .unwrap_or_else(|| panic!("no entró el personaje {k} (hogar {hogar})"));
        let f = s.w.users[ui as usize].faccion;
        assert_eq!(s.w.users[ui as usize].name, nombre);
        assert_eq!(
            (f.ciudadano, f.republicano, f.renegado),
            esperado,
            "hogar {hogar}"
        );
    }
}

// ------------------------------------------------------------------ #2 muertes

#[test]
fn las_muertes_cuentan_por_estado_civil() {
    let mut s = Srv::nuevo("");
    let (ca, a) = s.pj(1, "Matador");
    let (_, v) = s.pj(2, "Victima");
    juntos(&mut s, a, v, CAMPO);
    s.w.users[v as usize].flags.desnudo = 0;
    // V09/Modulo_UsUaRiOs.bas:1494-1500: uno por tipo de víctima.
    for (f, campo) in [(Faccion::Caos, 0), (Faccion::Real, 1), (Faccion::Milicia, 2)] {
        s.bando(v, f);
        s.w.contar_muerte(v, a).unwrap();
        let fa = s.w.users[a as usize].faccion;
        let m = [fa.renegados_matados, fa.ciudadanos_matados, fa.republicanos_matados];
        assert_eq!(m[campo], 1, "{f:?}: {m:?}");
    }
    // Un miliciano cuenta sólo como miliciano (Modulo_UsUaRiOs.bas:1296).
    s.bando(v, Faccion::Milicia);
    s.w.users[v as usize].faccion.republicano = 0;
    s.w.users[v as usize].faccion.milicia = 1;
    s.w.contar_muerte(v, a).unwrap();
    let fa = s.w.users[a as usize].faccion;
    assert_eq!((fa.milicianos_matados, fa.republicanos_matados), (1, 1));
    // Más de 10 niveles de diferencia no cuenta (V09/Modulo_UsUaRiOs.bas:1483): 31 contra 20.
    s.bando(v, Faccion::Caos);
    s.w.users[a as usize].stats.elv = 31;
    s.drain(ca);
    s.w.contar_muerte(v, a).unwrap();
    assert_eq!(s.w.users[a as usize].faccion.renegados_matados, 1);
    assert!(dice(&s.drain(ca), "no cuenta para tu facción"));
    // 30 contra 20 sí.
    s.w.users[a as usize].stats.elv = 30;
    s.w.contar_muerte(v, a).unwrap();
    assert_eq!(s.w.users[a as usize].faccion.renegados_matados, 2);
    // Un desnudo no cuenta (V09/Modulo_UsUaRiOs.bas:1492).
    s.w.users[v as usize].flags.desnudo = 1;
    s.w.contar_muerte(v, a).unwrap();
    assert_eq!(s.w.users[a as usize].faccion.renegados_matados, 2);

    // Sin la opción: sólo Armada, Milicia y Caos (Modulo_UsUaRiOs.bas:1291-1300).
    let mut s = Srv::nuevo("alineacion = false");
    let (_, a) = s.pj(1, "Matador");
    let (_, v) = s.pj(2, "Victima");
    juntos(&mut s, a, v, CAMPO);
    s.bando(v, Faccion::Caos);
    s.w.contar_muerte(v, a).unwrap();
    assert_eq!(s.w.users[a as usize].faccion.renegados_matados, 0);
}

// ------------------------------------------------------------------ #3 #4 #8 convertidor

#[test]
fn convertidores_en_las_ciudades() {
    let s = Srv::nuevo("");
    // 171 "Demedor Falentus" (Imperio): Rinkel (como en el VB6), Nix y Banderbill.
    for map in [20, 34, 59] {
        let ni = s.npc(171, map);
        assert_eq!(s.w.npcs[ni as usize].npc_type, 18);
        assert_eq!(s.w.npcs[ni as usize].flags.faccion, 1);
    }
    // 173 "Halinte Ganre" (República): Rinkel, Suramei e Illiandor.
    for map in [20, 184, 194] {
        let ni = s.npc(173, map);
        assert_eq!(s.w.npcs[ni as usize].flags.faccion, 2);
    }
    // Cerca del sacerdote de la ciudad (a 5 baldosas o menos).
    for (num, map) in [(171, 34), (171, 59), (173, 184), (173, 194)] {
        let n = s.w.npcs[s.npc(num, map) as usize].pos;
        let sac = s.w.npcs[s.sacerdote(map) as usize].pos;
        assert!((n.x - sac.x).abs() <= 5 && (n.y - sac.y).abs() <= 5, "{num} en {map}");
    }
}

#[test]
fn el_convertidor_perdona_al_renegado_por_oro() {
    let mut s = Srv::nuevo("");
    let (c, ui) = s.pj(1, "Arrepentido");
    let nix = indice(&s.w, "NIX");
    let imperial = s.npc(171, 20);
    s.bando(ui, Faccion::Caos);
    let rinkel = indice(&s.w, "Rinkel");
    {
        let u = &mut s.w.users[ui as usize];
        u.hogar = rinkel;
        u.faccion.ciudadanos_matados = 7;
        u.faccion.armada_matados = 2;
        u.faccion.republicanos_matados = 4;
    }
    // Se nace con 39.700 de oro (TCP.bas:455): no alcanza para los 100.000 del perdón
    // (`PERDON`, V09/ModFacciones.bas:38, :63-70).
    assert_eq!(s.w.users[ui as usize].stats.gld, 39_700);
    doble_clic(&mut s, c, ui, imperial);
    let u = &s.w.users[ui as usize];
    assert_eq!((u.faccion.renegado, u.faccion.ciudadano, u.stats.gld), (1, 0, 39_700));
    // Con el oro: ciudadano, hogar Nix, y las muertes de imperiales en 0
    // (INM/Acciones.bas:286-322) para poder enlistarse después (D-086).
    s.w.users[ui as usize].stats.gld = 150_000;
    doble_clic(&mut s, c, ui, imperial);
    let u = &s.w.users[ui as usize];
    assert_eq!((u.faccion.renegado, u.faccion.ciudadano, u.faccion.republicano), (0, 1, 0));
    assert_eq!(u.stats.gld, 50_000);
    assert_eq!(u.hogar, nix);
    assert_eq!((u.faccion.ciudadanos_matados, u.faccion.armada_matados), (0, 0));
    assert_eq!(u.faccion.republicanos_matados, 4);
    assert_eq!(s.w.user_type_color(ui), 2);
    // Ya es ciudadano: no vuelve a cobrar.
    doble_clic(&mut s, c, ui, imperial);
    assert_eq!(s.w.users[ui as usize].stats.gld, 50_000);
    // El de la República no acepta a un ciudadano (sólo renegados,
    // V09/ModFacciones.bas:49-52).
    let repu = s.npc(173, 20);
    s.w.users[ui as usize].stats.gld = 150_000;
    doble_clic(&mut s, c, ui, repu);
    let u = &s.w.users[ui as usize];
    assert_eq!((u.faccion.ciudadano, u.faccion.republicano, u.stats.gld), (1, 0, 150_000));
    // Renegado → republicano, hogar Illiandor.
    s.bando(ui, Faccion::Caos);
    doble_clic(&mut s, c, ui, repu);
    let u = &s.w.users[ui as usize];
    assert_eq!((u.faccion.renegado, u.faccion.republicano, u.stats.gld), (0, 1, 50_000));
    assert_eq!(u.hogar, indice(&s.w, "Illiandor"));
    // Un miembro de las Fuerzas del Caos no puede pedir el perdón.
    s.bando(ui, Faccion::Caos);
    s.w.users[ui as usize].faccion.renegado = 0;
    s.w.users[ui as usize].faccion.fuerzas_caos = 1;
    doble_clic(&mut s, c, ui, imperial);
    let u = &s.w.users[ui as usize];
    assert_eq!((u.faccion.fuerzas_caos, u.faccion.ciudadano, u.stats.gld), (1, 0, 50_000));
}

#[test]
fn convertidor_sin_la_opcion_como_el_vb6() {
    // Acciones.bas:118-134 (R-048): mira `UserList(índice del NPC)` en vez del usuario; no
    // conoce el perdón por oro (el texto habla de un `/PERDON` que es de GM).
    let mut s = Srv::nuevo("alineacion = false");
    let (c, ui) = s.pj(1, "Arrepentido");
    let imperial = s.npc(171, 20);
    s.bando(ui, Faccion::Caos);
    s.w.users[ui as usize].stats.gld = 150_000;
    doble_clic(&mut s, c, ui, imperial);
    assert_eq!(s.w.users[ui as usize].stats.gld, 150_000);
}

// ------------------------------------------------------------------ #5 /RETIRAR

#[test]
fn retirar_sin_ejercito_vuelve_renegado() {
    let mut s = Srv::nuevo("");
    let (c, ui) = s.pj(1, "Desertor");
    let rinkel = indice(&s.w, "Rinkel");
    assert_eq!(s.w.users[ui as usize].faccion.ciudadano, 1);
    // Nivel 14: no puede (V09/Protocol.bas:15543, `ELV <= 14`).
    s.w.users[ui as usize].stats.elv = 14;
    let m = s.enviar(c, &ClientPacket::LeaveFaction);
    assert!(dice(&m, "Debes ser nivel 15"), "{m:?}");
    s.w.users[ui as usize].stats.elv = 15;
    // La primera vez avisa y no cambia nada.
    let m = s.enviar(c, &ClientPacket::LeaveFaction);
    assert!(dice(&m, "/RETIRAR otra vez"), "{m:?}");
    let u = &s.w.users[ui as usize];
    assert_eq!((u.faccion.ciudadano, u.faccion.renegado, u.hogar), (1, 0, 1));
    // La segunda: renegado, hogar Rinkel (V09/Protocol.bas:15560-15563).
    let m = s.enviar(c, &ClientPacket::LeaveFaction);
    assert!(dice(&m, "ahora sos renegado"), "{m:?}");
    let u = &s.w.users[ui as usize];
    assert_eq!(
        (u.faccion.ciudadano, u.faccion.republicano, u.faccion.renegado),
        (0, 0, 1)
    );
    assert_eq!(u.hogar, rinkel);
    assert_eq!(s.w.user_type_color(ui), 1);
    // Ya renegado.
    let m = s.enviar(c, &ClientPacket::LeaveFaction);
    assert!(dice(&m, "Ya sos renegado"), "{m:?}");

    // Sin la opción, como el VB6: sin NPC seleccionado pide uno (Protocol.bas:6228-6231).
    let mut s = Srv::nuevo("alineacion = false");
    let (c, ui) = s.pj(1, "Desertor");
    s.bando(ui, Faccion::Real);
    let m = s.enviar(c, &ClientPacket::LeaveFaction);
    assert!(dice(&m, "Primero tenés que seleccionar un personaje"), "{m:?}");
    let m = s.enviar(c, &ClientPacket::LeaveFaction);
    assert!(dice(&m, "Primero tenés que seleccionar un personaje"), "{m:?}");
    assert_eq!(s.w.users[ui as usize].faccion.renegado, 0);
}

// ------------------------------------------------------------------ #6 propio bando

#[test]
fn no_se_ataca_ni_se_roba_al_propio_bando() {
    let mut s = Srv::nuevo("");
    let (ca, a) = s.pj(1, "Atacante");
    let (_, v) = s.pj(2, "Victima");
    juntos(&mut s, a, v, CAMPO);
    // (atacante: ciudadano, republicano, renegado, armada, milicia, caos), ídem víctima.
    type F = (u8, u8, u8, u8, u8, u8);
    let poner = |s: &mut Srv, ui: i16, f: F| {
        let x = &mut s.w.users[ui as usize].faccion;
        (x.ciudadano, x.republicano, x.renegado) = (f.0, f.1, f.2);
        (x.armada_real, x.milicia, x.fuerzas_caos) = (f.3, f.4, f.5);
    };
    const CIU: F = (1, 0, 0, 0, 0, 0);
    const REP: F = (0, 1, 0, 0, 0, 0);
    const REN: F = (0, 0, 1, 0, 0, 0);
    const ARM: F = (0, 0, 0, 1, 0, 0);
    const MIL: F = (0, 0, 0, 0, 1, 0);
    const CAO: F = (0, 0, 0, 0, 0, 1);
    // INM/SistemaCombate.bas:1241-1250, V09/SistemaCombate.bas:1557-1627.
    for (fa, fv, puede) in [
        (CIU, CIU, false),
        (CIU, ARM, false),
        (ARM, CIU, false),
        (ARM, ARM, false),
        (REP, REP, false),
        (REP, MIL, false),
        (MIL, REP, false),
        (MIL, MIL, false),
        (CIU, REP, true),
        (REP, CIU, true),
        (ARM, MIL, true),
        (CIU, REN, true),
        (REN, CIU, true),
        (REN, REN, true),
        (CAO, CAO, true),
        (CAO, REN, true),
    ] {
        poner(&mut s, a, fa);
        poner(&mut s, v, fv);
        s.drain(ca);
        let ok = s.w.puede_atacar(a, v).unwrap();
        let m = s.drain(ca);
        assert_eq!(ok, puede, "{fa:?} contra {fv:?}: {m:?}");
        if !puede {
            assert!(dice(&m, "escribe /RETIRAR"), "{m:?}");
        }
    }
    // Robar (INM/SistemaCombate.bas:1340-1350): un ciudadano no le roba a otro.
    poner(&mut s, a, CIU);
    poner(&mut s, v, CIU);
    s.w.users[a as usize].flags.seguro = false;
    s.w.users[v as usize].stats.gld = 10_000;
    s.drain(ca);
    s.w.do_robar(a, v).unwrap();
    assert!(dice(&s.drain(ca), "No puedes robar a los de tu propio bando."));
    assert_eq!(s.w.users[v as usize].stats.gld, 10_000);
    // Pegarle a un enemigo no expulsa de la Armada (en el VB6 `UsuarioAtacadoPorUsuario`
    // llama a `VolverCriminal`, SistemaCombate.bas:1066-1068, que echa de la Armada).
    poner(&mut s, a, ARM);
    poner(&mut s, v, REP);
    s.w.usuario_atacado_por_usuario(a, v).unwrap();
    assert_eq!(s.w.users[a as usize].faccion.armada_real, 1);

    // Sin la opción (SistemaCombate.bas:1153-1165): sólo Armada→ciudadano, Armada→Armada y
    // Milicia→republicano están prohibidos.
    let mut s = Srv::nuevo("alineacion = false");
    let (_, a) = s.pj(1, "Atacante");
    let (_, v) = s.pj(2, "Victima");
    juntos(&mut s, a, v, CAMPO);
    for (fa, fv, puede) in [
        (CIU, CIU, true),
        (REP, REP, true),
        (CIU, ARM, true),
        (MIL, MIL, true),
        (ARM, CIU, false),
        (ARM, ARM, false),
        (MIL, REP, false),
    ] {
        poner(&mut s, a, fa);
        poner(&mut s, v, fv);
        assert_eq!(s.w.puede_atacar(a, v).unwrap(), puede, "{fa:?} contra {fv:?}");
    }
    poner(&mut s, a, ARM);
    poner(&mut s, v, REP);
    s.w.usuario_atacado_por_usuario(a, v).unwrap();
    assert_eq!(s.w.users[a as usize].faccion.armada_real, 0, "VB6: expulsado");
}

// ------------------------------------------------------------------ #7 enlistarse

#[test]
fn enlistarse_con_los_requisitos_de_v09() {
    let mut s = Srv::nuevo("rangos_faccion_v2 = false\nnivel_enlistarse = 25");
    let (c, ui) = s.pj(1, "Recluta");
    // --- Caos: Noble 98 en el Infierno (239). 30 muertes, nivel 40 y ser renegado
    // (V09/ModFacciones.bas:155-175).
    let demonio = s.npc(98, 239);
    seleccionar(&mut s, ui, demonio);
    s.bando(ui, Faccion::Real);
    {
        let u = &mut s.w.users[ui as usize];
        u.stats.elv = 40;
        u.faccion.ciudadanos_matados = 20;
        u.faccion.republicanos_matados = 10;
    }
    s.enviar(c, &ClientPacket::Enlist);
    assert_eq!(s.w.users[ui as usize].faccion.fuerzas_caos, 0, "un ciudadano no entra");
    s.bando(ui, Faccion::Caos);
    s.enviar(c, &ClientPacket::Enlist);
    let f = s.w.users[ui as usize].faccion;
    assert_eq!((f.fuerzas_caos, f.renegado, f.ciudadano, f.rango), (1, 0, 0, 1));
    // Guerrero humano: 1504 (ModFacciones.bas:41).
    assert!(tiene(&s, ui, 1504));

    // --- Milicia: Noble 172 en Suramei (184). Republicano, nivel 25, 15 enemigos contando
    // a los del Caos (V09/ModFacciones.bas:257-275; el VB6 pide 10 y no cuenta al Caos,
    // ModFacciones.bas:80, :97).
    let (c, ui) = s.pj(2, "Miliciano");
    let fauster = s.npc(172, 184);
    seleccionar(&mut s, ui, fauster);
    s.bando(ui, Faccion::Milicia);
    {
        let u = &mut s.w.users[ui as usize];
        u.stats.elv = 25;
        u.raza = 4; // Gnomo
        u.faccion.renegados_matados = 12;
    }
    let m = s.enviar(c, &ClientPacket::Enlist);
    assert_eq!(s.w.users[ui as usize].faccion.milicia, 0, "12 < 15: {m:?}");
    s.w.users[ui as usize].faccion.caos_matados = 3;
    s.enviar(c, &ClientPacket::Enlist);
    let f = s.w.users[ui as usize].faccion;
    assert_eq!((f.milicia, f.republicano, f.rango), (1, 0, 1));
    // D-410: a nivel 25 entra pero la armadura (nivel 40) queda pendiente.
    assert!(!tiene(&s, ui, 1589) && !tiene(&s, ui, 1587));
    // D-097: enanos y gnomos reciben la 1589 "Vestimentas de Miliciano de 1ª Jerarquía
    // (Bajos)" y no la 1587 imperial (ModFacciones.bas:128-132); D-410: con /RECOMPENSA al
    // llegar al nivel 40.
    s.w.users[ui as usize].stats.elv = 40;
    // D-097: `RecompensaMilicia` con `matadosMilicia` (rango 1 → 20, ModFacciones.bas:580-594)
    // y no `matadosArmada` (25, :307). 15 no alcanza; 20 sí.
    s.enviar(c, &ClientPacket::Reward);
    assert_eq!(s.w.users[ui as usize].faccion.rango, 1);
    assert!(tiene(&s, ui, 1589) && !tiene(&s, ui, 1587));
    s.w.users[ui as usize].faccion.armada_matados = 5;
    s.enviar(c, &ClientPacket::Reward);
    assert_eq!(s.w.users[ui as usize].faccion.rango, 2);

    // --- Armada: Noble 72 en Banderbill (60). Las clases sin `Case` (Ladrón,
    // ModFacciones.bas:63-65) reciben en el VB6 la ropa del Mercenario (1562); con
    // `corregir_facciones` (D-390) la de su tipo, la liviana del Asesino: 1544 + 2 * 3 = 1550.
    let (c, ui) = s.pj(3, "Ladron");
    let jerek = s.npc(72, 60);
    seleccionar(&mut s, ui, jerek);
    s.bando(ui, Faccion::Real);
    {
        let u = &mut s.w.users[ui as usize];
        u.stats.elv = 40;
        u.clase = ao_data::consts::class::LADRON as i32;
        u.faccion.renegados_matados = 15;
    }
    s.enviar(c, &ClientPacket::Enlist);
    assert_eq!(s.w.users[ui as usize].faccion.armada_real, 1);
    assert!(tiene(&s, ui, 1550) && !tiene(&s, ui, 1562));
}

/// D-651 (regla del dueño): a los tres ejércitos se entra desde el nivel 40. El que ya estaba adentro sigue y cobra
/// los rangos que le tocan.
#[test]
fn al_ejercito_se_entra_desde_el_nivel_40() {
    let mut s = Srv::nuevo("");
    for (k, (noble, mapa, bando)) in [(72, 60, Faccion::Real), (172, 184, Faccion::Milicia), (98, 239, Faccion::Caos)].into_iter().enumerate() {
        let (c, ui) = s.pj(k as i32 + 1, &format!("Soldado{}", ['a', 'b', 'c'][k]));
        let n = s.npc(noble, mapa);
        seleccionar(&mut s, ui, n);
        s.bando(ui, bando);
        let u = &mut s.w.users[ui as usize];
        u.stats.elv = 39;
        if noble == 98 {
            (u.faccion.armada_real, u.faccion.ciudadano, u.faccion.republicano, u.faccion.renegado) = (0, 0, 0, 1);
            u.faccion.ciudadanos_matados = 30;
        } else {
            u.faccion.caos_matados = 15;
        }
        // Lo dice el noble, arriba de su cabeza.
        let mut q = ByteQueue::with_capacity(usize::MAX);
        ClientPacket::Enlist.encode(&mut q).unwrap();
        s.w.data(c, q.as_slice());
        s.w.flush_buffer(ui);
        let mut dijo = String::new();
        for x in s.w.take_outbox() {
            let NetCmd::Send(k, b) = x else { continue };
            let mut r = Reader::new(&b);
            while let Ok(Some(p)) = ServerPacket::decode(&mut r) {
                if let (true, ServerPacket::ChatOverHead { chat, .. }) = (k == c, p) {
                    dijo = chat;
                }
            }
        }
        assert!(s.w.ejercito_de(ui).is_none(), "{noble}: {dijo}");
        assert!(dijo.to_lowercase().contains("nivel 40"), "{noble}: {dijo:?}");
        s.w.users[ui as usize].stats.elv = 40;
        let m = s.enviar(c, &ClientPacket::Enlist);
        assert!(s.w.ejercito_de(ui).is_some(), "{noble}: {m:?}");
    }
}

/// D-410 (regla del dueño): la armadura de facción se consigue después del nivel 40. Las
/// muertes y los rangos no cambian (el dueño los va a planificar): se entra a la Armada a
/// nivel 25 con 15 muertes, pero la 1.ª jerarquía llega con /RECOMPENSA al nivel 40 y la 2.ª
/// en el rango 6 (65 muertes) y nivel 43. Una sola vez cada una. Con los rangos de antes de
/// D-465 (`rangos_faccion_v2 = false`).
#[test]
fn armadura_de_faccion_desde_el_nivel_40() {
    let mut s = Srv::nuevo("rangos_faccion_v2 = false\nnivel_enlistarse = 25");
    let (c, ui) = s.pj(1, "Legionario");
    let jerek = s.npc(72, 60);
    seleccionar(&mut s, ui, jerek);
    s.bando(ui, Faccion::Real);
    {
        let u = &mut s.w.users[ui as usize];
        u.stats.elv = 25;
        u.clase = ao_data::consts::class::GUERRERO as i32;
        u.raza = 1;
        u.faccion.renegados_matados = 15;
    }
    let cuantas = |s: &Srv, obj: i16| {
        s.w.users[ui as usize].invent.object.iter().filter(|o| o.obj_index == obj).count()
    };
    let m = s.enviar(c, &ClientPacket::Enlist);
    assert_eq!(s.w.users[ui as usize].faccion.armada_real, 1);
    assert_eq!(cuantas(&s, 1548), 0, "{m:?}");
    assert!(m.iter().any(|x| x.contains("cuando llegues a nivel 40")), "{m:?}");

    s.w.users[ui as usize].stats.elv = 39;
    s.enviar(c, &ClientPacket::Reward);
    assert_eq!(cuantas(&s, 1548), 0);
    s.w.users[ui as usize].stats.elv = 40;
    s.enviar(c, &ClientPacket::Reward);
    assert_eq!(cuantas(&s, 1548), 1);
    s.enviar(c, &ClientPacket::Reward);
    assert_eq!(cuantas(&s, 1548), 1, "no se repite");

    // Rango 6 (matadosArmada(5) = 65) a nivel 40: la 2.ª queda pendiente.
    s.w.users[ui as usize].faccion.renegados_matados = 65;
    let mut m = Vec::new();
    for _ in 0..5 {
        m = s.enviar(c, &ClientPacket::Reward);
    }
    assert_eq!(s.w.users[ui as usize].faccion.rango, 6);
    assert_eq!(cuantas(&s, 1570), 0);
    assert!(m.iter().any(|x| x.contains("cuando llegues a nivel 43")), "{m:?}");
    // A nivel 43 la da aunque no suba de rango (el 7 pide 75), y una sola vez.
    s.w.users[ui as usize].stats.elv = 43;
    s.enviar(c, &ClientPacket::Reward);
    assert_eq!(s.w.users[ui as usize].faccion.rango, 6);
    assert_eq!(cuantas(&s, 1570), 1);
    s.w.users[ui as usize].faccion.renegados_matados = 75;
    s.enviar(c, &ClientPacket::Reward);
    assert_eq!(s.w.users[ui as usize].faccion.rango, 7);
    assert_eq!(cuantas(&s, 1570), 1, "el VB6 la regala en cada rango desde el 6");
}

#[test]
fn enlistarse_sin_las_opciones_como_el_vb6() {
    let mut s = Srv::nuevo("alineacion = false\ncorregir_facciones = false\nrangos_faccion_v2 = false\nnivel_enlistarse = 25");
    // El Caos acepta a un ciudadano y lo deja `Ciudadano = 1` (ModFacciones.bas:13-29).
    let (c, ui) = s.pj(1, "Recluta");
    let demonio = s.npc(98, 239);
    seleccionar(&mut s, ui, demonio);
    s.bando(ui, Faccion::Real);
    {
        let u = &mut s.w.users[ui as usize];
        u.stats.elv = 40;
        u.faccion.armada_matados = 30;
    }
    s.enviar(c, &ClientPacket::Enlist);
    let f = s.w.users[ui as usize].faccion;
    assert_eq!((f.fuerzas_caos, f.ciudadano), (1, 1));
    // Milicia con 10 (ModFacciones.bas:97), gnomo con la 1587 (:128-132), y la recompensa
    // con la tabla de la Armada (25, :307).
    let (c, ui) = s.pj(2, "Miliciano");
    let fauster = s.npc(172, 184);
    seleccionar(&mut s, ui, fauster);
    s.bando(ui, Faccion::Milicia);
    {
        let u = &mut s.w.users[ui as usize];
        u.stats.elv = 25;
        u.raza = 4;
        u.faccion.renegados_matados = 10;
    }
    s.enviar(c, &ClientPacket::Enlist);
    assert_eq!(s.w.users[ui as usize].faccion.milicia, 1);
    assert!(tiene(&s, ui, 1587));
    s.w.users[ui as usize].faccion.renegados_matados = 20;
    s.enviar(c, &ClientPacket::Reward);
    assert_eq!(s.w.users[ui as usize].faccion.rango, 1);
    s.w.users[ui as usize].faccion.renegados_matados = 25;
    s.enviar(c, &ClientPacket::Reward);
    assert_eq!(s.w.users[ui as usize].faccion.rango, 2);
}

// ------------------------------------------------------------------ D-465 rangos con méritos

/// Adelanta el reloj de los rangos.
fn pasan(s: &mut Srv, segundos: i64) {
    s.w.sociales.casa.desfase_s += segundos;
}
const DIA: i64 = 86_400;

/// Guerrero de nivel 40 recién enlistado en la Armada, frente al noble de Banderbill.
fn soldado(s: &mut Srv, k: i32, nombre: &str) -> (i32, i16) {
    let (c, ui) = s.pj(k, nombre);
    let jerek = s.npc(72, 60);
    seleccionar(s, ui, jerek);
    s.bando(ui, Faccion::Real);
    let u = &mut s.w.users[ui as usize];
    u.stats.elv = 40;
    u.clase = ao_data::consts::class::GUERRERO as i32;
    u.raza = 1;
    u.faccion.renegados_matados = 15;
    s.enviar(c, &ClientPacket::Enlist);
    assert_eq!(s.w.users[ui as usize].faccion.armada_real, 1);
    (c, ui)
}

#[test]
fn meritos_de_faccion() {
    let mut s = Srv::nuevo("");
    let (c, a) = soldado(&mut s, 1, "Legionario");
    // Las muertes de antes sólo sirven para entrar, y la armadura es del rango 3.
    assert_eq!(s.w.users[a as usize].carrera.meritos, 0);
    assert!(!tiene(&s, a, 1548));
    let (_, v) = s.pj(2, "Victima");
    s.w.users[v as usize].stats.elv = 30;
    s.w.users[v as usize].flags.desnudo = 0;
    s.bando(v, Faccion::Caos);
    let meritos = |s: &Srv| s.w.users[a as usize].carrera.meritos;
    s.w.contar_muerte(v, a).unwrap();
    assert_eq!(meritos(&s), 1);
    assert!(dice(&s.drain(c), "Ganaste un mérito: 1 de 10 para Soldado Real."));
    // La misma víctima, recién a las 6 horas.
    s.w.contar_muerte(v, a).unwrap();
    assert_eq!(meritos(&s), 1);
    let m = s.drain(c);
    assert!(dice(&m, "vuelve a contar en 6 horas"), "{m:?}");
    pasan(&mut s, 6 * 3600);
    s.w.contar_muerte(v, a).unwrap();
    assert_eq!(meritos(&s), 2);
    pasan(&mut s, 6 * 3600);
    // D-665: ni uno de su clan, que puede ser de otro bando sólo en el Caos.
    s.w.users[a as usize].guild_index = 1;
    s.w.users[v as usize].guild_index = 1;
    s.w.contar_muerte(v, a).unwrap();
    assert!(dice(&s.drain(c), "Es de tu clan: no suma méritos."));
    s.w.users[a as usize].guild_index = 0;
    s.w.users[v as usize].guild_index = 0;
    assert_eq!(meritos(&s), 2);
    // Ni la misma IP, ni la misma cuenta, ni menos de nivel 20 (aunque el atacante sea de 25).
    let ip = s.w.users[v as usize].ip.clone();
    s.w.users[v as usize].ip = s.w.users[a as usize].ip.clone();
    s.w.contar_muerte(v, a).unwrap();
    s.w.users[v as usize].ip = ip;
    let cuenta = s.w.users[v as usize].account.clone();
    s.w.users[v as usize].account = s.w.users[a as usize].account.clone();
    s.w.contar_muerte(v, a).unwrap();
    s.w.users[v as usize].account = cuenta;
    s.w.users[v as usize].stats.elv = 19;
    s.w.users[a as usize].stats.elv = 25;
    s.w.contar_muerte(v, a).unwrap();
    assert_eq!(meritos(&s), 2);
    // Un ciudadano es de su bando; un republicano y un miliciano son enemigos.
    s.w.users[v as usize].stats.elv = 30;
    s.bando(v, Faccion::Real);
    s.w.contar_muerte(v, a).unwrap();
    assert_eq!(meritos(&s), 2);
    s.bando(v, Faccion::Milicia);
    s.w.contar_muerte(v, a).unwrap();
    assert_eq!(meritos(&s), 3);
    // Sin ejército no hay méritos.
    s.bando(a, Faccion::Real);
    pasan(&mut s, 6 * 3600);
    s.w.contar_muerte(v, a).unwrap();
    assert_eq!(meritos(&s), 3);
}

#[test]
fn ascensos_y_recompensas_de_faccion() {
    let mut s = Srv::nuevo("");
    let (c, a) = soldado(&mut s, 1, "Legionario");
    let rango = |s: &Srv| s.w.users[a as usize].faccion.rango;
    let oro = |s: &Srv| s.w.users[a as usize].stats.gld;
    let oro0 = oro(&s);
    // Con méritos pero sin días de servicio no asciende.
    s.w.users[a as usize].carrera.meritos = 25;
    let m = s.enviar(c, &ClientPacket::Reward);
    assert!(dice(&m, "Para ascender a Soldado Real te falta: 3 días de servicio."), "{m:?}");
    assert_eq!(rango(&s), 1);
    pasan(&mut s, 3 * DIA);
    s.enviar(c, &ClientPacket::Reward);
    assert_eq!((rango(&s), oro(&s) - oro0), (2, 25_000));
    let m = s.enviar(c, &ClientPacket::Information);
    assert!(dice(&m, "Sos Soldado Real (rango 2 de 10), con 25 méritos y 3 días de servicio."), "{m:?}");
    assert!(dice(&m, "Para ascender a Teniente Real te falta: 4 días de servicio."), "{m:?}");
    // Rango 3: la armadura de 1.ª, una sola vez.
    pasan(&mut s, 4 * DIA);
    s.enviar(c, &ClientPacket::Reward);
    s.enviar(c, &ClientPacket::Reward);
    assert_eq!(rango(&s), 3);
    let armaduras = s.w.users[a as usize].invent.object.iter().filter(|o| o.obj_index == 1548).count();
    assert_eq!(armaduras, 1);
    // Con todo cumplido sube varios rangos de una vez.
    s.w.users[a as usize].carrera.meritos = 329;
    s.w.users[a as usize].stats.elv = 60;
    pasan(&mut s, 90 * DIA);
    let m = s.enviar(c, &ClientPacket::Reward);
    assert!(dice(&m, "Te asciendo a Justiciero"), "{m:?}");
    assert_eq!((rango(&s), oro(&s) - oro0), (9, 375_000));
    assert!(tiene(&s, a, 1570), "2.ª jerarquía desde el rango 6");
    assert_eq!(s.w.insignia_de(a), (1, 1));
    s.w.users[a as usize].carrera.meritos = 330;
    s.enviar(c, &ClientPacket::Reward);
    assert_eq!((rango(&s), oro(&s) - oro0), (10, 875_000));
    assert_eq!(s.w.insignia_de(a), (1, 2));
    // Consejo y propuestas: una por mes.
    s.w.handle_comando_extra(a, "CONSEJO Hola").unwrap();
    assert!(dice(&s.drain(c), "[Consejo] Legionario: Hola"));
    s.w.handle_comando_extra(a, "PROPONER Un torneo de arqueros").unwrap();
    s.w.handle_comando_extra(a, "PROPONER Otro").unwrap();
    let m = s.drain(c);
    assert!(dice(&m, "le llegó al staff") && dice(&m, "podés proponer otro en 30 días"), "{m:?}");

    // Se retira: pierde rango y equipo, y al volver recupera la mitad de los méritos.
    s.enviar(c, &ClientPacket::LeaveFaction);
    let u = &s.w.users[a as usize];
    assert_eq!((u.faccion.armada_real, u.faccion.rango, u.carrera.meritos), (0, 0, 0));
    assert!(!tiene(&s, a, 1570) && !tiene(&s, a, 1548));
    assert_eq!(s.w.insignia_de(a), (0, 0));
    s.enviar(c, &ClientPacket::Enlist);
    assert_eq!((rango(&s), s.w.users[a as usize].carrera.meritos), (1, 165));
    let m = s.enviar(c, &ClientPacket::Information);
    assert!(dice(&m, "Tu rango más alto fue Guardia Imperial."), "{m:?}");
    // El oro no se cobra dos veces.
    pasan(&mut s, 30 * DIA);
    s.enviar(c, &ClientPacket::Reward);
    assert_eq!((rango(&s), oro(&s) - oro0), (7, 875_000));
}

#[test]
fn rangos_de_faccion_al_reconectar() {
    let mut s = Srv::nuevo("");
    let (c, a) = soldado(&mut s, 1, "Legionario");
    // Un soldado de antes de D-465: rango 6 y sin méritos guardados.
    s.w.users[a as usize].faccion.rango = 6;
    s.w.users[a as usize].faccion.caos_matados = 7;
    s.w.users[a as usize].carrera = Default::default();
    let entrar = |s: &mut Srv, c: i32, ui: i16, c2: i32| {
        s.w.closed(c);
        s.w.close_user(ui);
        s.w.take_outbox();
        s.w.accept(c2, "10.9.0.1");
        s.drain(c2);
        s.enviar(c2, &ClientPacket::ConnectAccount { user_name: "cta1".into(), user_password: "clave".into() });
        let m = s.enviar(c2, &ClientPacket::LoginExistingChar { user_name: "Legionario".into(), cuenta: "cta1".into() });
        (s.w.sock_slots[&c2], m)
    };
    let (ui, m) = entrar(&mut s, c, a, 101);
    assert!(dice(&m, "Conservás tu rango: Elite Real"), "{m:?}");
    let u = &s.w.users[ui as usize];
    assert_eq!((u.faccion.rango, u.carrera.meritos, u.carrera.rango_max), (6, 100, 6));
    assert_eq!(u.faccion.caos_matados, 7, "R-011: los soldados matados ya no se pierden");
    // Los méritos y las víctimas recientes se guardan; el aviso no se repite.
    let (_, v) = s.pj(2, "Victima");
    s.w.users[v as usize].stats.elv = 40;
    s.w.users[v as usize].flags.desnudo = 0;
    s.bando(v, Faccion::Caos);
    s.w.contar_muerte(v, ui).unwrap();
    let antes = s.w.users[ui as usize].carrera.clone();
    assert_eq!((antes.meritos, antes.victimas.len()), (101, 1));
    let (ui, m) = entrar(&mut s, 101, ui, 102);
    assert!(!dice(&m, "Conservás tu rango"), "{m:?}");
    assert_eq!(s.w.users[ui as usize].carrera, antes);
    s.w.contar_muerte(v, ui).unwrap();
    assert_eq!(s.w.users[ui as usize].carrera.meritos, 101);
}

#[test]
fn expulsado_del_ejercito_espera_15_dias() {
    let mut s = Srv::nuevo("");
    let (c, a) = soldado(&mut s, 1, "Legionario");
    let armada = |s: &Srv| s.w.users[a as usize].faccion.armada_real;
    s.w.volver_criminal(a).unwrap();
    assert_eq!(armada(&s), 0);
    assert!(dice(&s.drain(c), "por 15 días"));
    s.enviar(c, &ClientPacket::Enlist);
    assert_eq!(armada(&s), 0);
    pasan(&mut s, 15 * DIA);
    s.enviar(c, &ClientPacket::Enlist);
    assert_eq!(armada(&s), 1);
    // La segunda es para siempre.
    s.w.volver_criminal(a).unwrap();
    pasan(&mut s, 400 * DIA);
    s.enviar(c, &ClientPacket::Enlist);
    assert_eq!(armada(&s), 0);
}

// ------------------------------------------------------------------ #9 salas

/// Piel de lobo: un objeto común, que se cae al morir (el martillo 389 tiene `NoSeCae=1`).
const PIEL: i16 = 414;

fn dar(s: &mut Srv, ui: i16, obj: i16) {
    assert!(s.w.meter_item_en_inventario(
        ui,
        Obj {
            obj_index: obj,
            amount: 1
        }
    ));
}

fn usar(s: &mut Srv, conn: i32, ui: i16, obj: i16) -> Vec<String> {
    let t = s.w.tactual();
    let c = &mut s.w.users[ui as usize].counters;
    c.timer_usar = t.wrapping_sub(100_000);
    c.timer_golpe_usar = t.wrapping_sub(100_000);
    let slot = (1..=25u8)
        .find(|&k| s.w.users[ui as usize].invent.object[k as usize - 1].obj_index == obj)
        .unwrap();
    s.enviar(conn, &ClientPacket::UseItem { slot })
}

#[test]
fn salas_de_duelo_y_deathmatch_en_los_datos() {
    let s = Srv::nuevo("");
    // 840 y 841: arenas de 9 celdas de 17×17; todas con zona de pelea (trigger 6), sin
    // salidas (se sale con /SALIRDUELO y /SALIRDEATH) y sin entrada caminando.
    for map in [840, 841] {
        for (x, y) in [(50, 50), (47, 47), (53, 53), (13, 13), (87, 87)] {
            assert_eq!(s.w.tile(map, x, y).unwrap().trigger, 6, "{map} ({x},{y})");
            assert_eq!(s.w.tile(map, x, y).unwrap().blocked, 0);
        }
        for y in 1..=100 {
            for x in 1..=100 {
                assert_eq!(s.w.tile(map, x, y).unwrap().tile_exit.map, 0);
            }
        }
    }
    for (map, sala) in [(836, 840), (837, 841)] {
        for x in 10..=91 {
            assert_ne!(s.w.tile(map, x, 94).unwrap().tile_exit.map, sala);
        }
    }
    // REFERENCIA-IMPERIUM #28: las arenas y mapas que no tenían salida ahora la tienen.
    assert_eq!(s.w.tile(238, 19, 30).unwrap().tile_exit.map, 248);
    assert_eq!(s.w.tile(238, 83, 71).unwrap().tile_exit.map, 248);
    // (861 y 868 no se cargan: `NumMaps=859` en Map.dat; el 859 es la sede de los clanes.)
    assert_eq!(s.w.num_maps(), 859);
    // La isla 355 no tiene agua dibujada: los barcos nunca podían llegar por los bordes. Desde
    // D-400 (PLAN-MUNDO M-12) se entra y se sale por un portal con el mar 126 (ver tests/mundo.rs).
    for (x, y) in [(9, 50), (92, 50), (50, 7), (50, 94)] {
        assert_eq!(s.w.tile(355, x, y).unwrap().tile_exit.map, 0, "355 ({x},{y})");
    }
    let o = s.w.tile(355, 48, 78).unwrap().tile_exit;
    assert_eq!((o.map, o.x, o.y), (126, 89, 56));
}

#[test]
fn duelo_en_su_sala() {
    let mut s = Srv::nuevo("");
    let (ca, a) = s.pj(1, "Uno");
    let (cb, b) = s.pj(2, "Dos");
    let (cc, c) = s.pj(3, "Tres");
    let (cd, d) = s.pj(4, "Cuatro");
    // Los tres primeros están en Nix (ciudadanos en una ciudad de la Sagrada Orden: zona
    // segura). Antes: "Solo puedes ir a la sala desde el mapa 1" (Protocol.bas:16689).
    assert_eq!(s.w.users[a as usize].pos.map, 34);
    let origen = s.w.users[a as usize].pos;
    s.enviar(ca, &ClientPacket::Duelo);
    let u = &s.w.users[a as usize];
    assert_eq!(u.pos.map, 840);
    assert!((47..=53).contains(&u.pos.x) && (47..=53).contains(&u.pos.y), "{:?}", u.pos);
    assert_eq!((u.flags.en_duelo, u.aux_pos), (1, origen));
    assert_eq!(s.w.map_info(840).unwrap().num_users, 1);
    // No puede ir además al deathmatch (pisaría la posición de vuelta).
    s.w.users[a as usize].stats.elv = 25;
    let m = s.enviar(ca, &ClientPacket::Death);
    assert!(dice(&m, "Ya estás en un duelo."), "{m:?}");
    // Desde un mapa inseguro no se entra.
    let campo = s.libre(CAMPO, None);
    s.llevar(d, campo);
    let m = s.enviar(cd, &ClientPacket::Duelo);
    assert!(dice(&m, "Sólo podés ir a la sala desde una zona segura."), "{m:?}");
    assert_eq!(s.w.users[d as usize].pos.map, CAMPO);
    // El segundo acepta; el tercero la encuentra llena (2 lugares, Protocol.bas:16681).
    let m = s.enviar(cb, &ClientPacket::Duelo);
    assert!(dice(&m, "Duelos> Dos ha aceptado el duelo."), "{m:?}");
    assert_eq!(s.w.users[b as usize].pos.map, 840);
    let m = s.enviar(cc, &ClientPacket::Duelo);
    assert!(dice(&m, "La sala de duelos está llena."), "{m:?}");
    assert_eq!(s.w.users[c as usize].pos.map, 34);
    // Dos ciudadanos pueden pelear ahí adentro (zona de pelea), aunque afuera no (#6).
    assert!(s.w.puede_atacar(a, b).unwrap());
    // Con el duelo en curso no se sale (Protocol.bas:16767).
    let m = s.enviar(ca, &ClientPacket::SinDuelo);
    assert!(dice(&m, "Debes esperar a que el reto termine"), "{m:?}");
    // El derrotado vuelve a donde estaba, muerto y sin perder el inventario.
    dar(&mut s, b, PIEL);
    let vuelta = s.w.users[b as usize].aux_pos;
    s.w.user_die(b);
    let u = &s.w.users[b as usize];
    assert_eq!((u.pos.map, u.flags.muerto, u.flags.en_duelo), (vuelta.map, 1, 0));
    assert!(tiene(&s, b, PIEL));
    // El ganador sale con /SALIRDUELO.
    s.enviar(ca, &ClientPacket::SinDuelo);
    let u = &s.w.users[a as usize];
    assert_eq!((u.pos, u.flags.en_duelo), (origen, 0));
    assert_eq!(s.w.map_info(840).unwrap().num_users, 0);

    // Desconectarse dentro de la sala guarda la posición de origen.
    s.enviar(ca, &ClientPacket::Duelo);
    assert_eq!(s.w.users[a as usize].pos.map, 840);
    s.w.closed(ca);
    s.w.close_user(a);
    s.w.take_outbox();
    let c2 = 50;
    s.w.accept(c2, "10.9.0.50");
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
            user_name: "Uno".into(),
            cuenta: "cta1".into(),
        },
    );
    let a = s.w.sock_slots[&c2];
    let u = &s.w.users[a as usize];
    assert_eq!((u.pos.map, u.flags.en_duelo), (34, 0));
}

#[test]
fn deathmatch_en_su_sala() {
    let mut s = Srv::nuevo("");
    let (ca, a) = s.pj(1, "Uno");
    // Nivel 25 (Protocol.bas:16716).
    let m = s.enviar(ca, &ClientPacket::Death);
    assert!(dice(&m, "Tienes que ser mayor al nivel 25!!"), "{m:?}");
    s.w.users[a as usize].stats.elv = 25;
    let origen = s.w.users[a as usize].pos;
    s.enviar(ca, &ClientPacket::Death);
    let u = &s.w.users[a as usize];
    assert_eq!((u.pos.map, u.flags.en_death, u.aux_pos), (841, 1, origen));
    // Al morir queda eliminado: vuelve vivo a donde estaba y `EnDeath` vuelve a 0 (en el
    // VB6 revive en la sala y nunca sale del modo, Modulo_UsUaRiOs.bas:1119-1123).
    dar(&mut s, a, PIEL);
    s.w.users[a as usize].stats.min_hp = 0;
    s.w.user_die(a);
    let u = &s.w.users[a as usize];
    assert_eq!((u.pos, u.flags.en_death, u.flags.muerto), (origen, 0, 0));
    assert_eq!(u.stats.min_hp, u.stats.max_hp);
    assert!(tiene(&s, a, PIEL));
    // /SALIRDEATH también devuelve (Protocol.bas:16749).
    s.enviar(ca, &ClientPacket::Death);
    assert_eq!(s.w.users[a as usize].pos.map, 841);
    s.enviar(ca, &ClientPacket::SinDeath);
    let u = &s.w.users[a as usize];
    assert_eq!((u.pos, u.flags.en_death), (origen, 0));
}

#[test]
fn duelo_sin_la_opcion_como_el_vb6() {
    // `MapaDuelo = 1` y sólo desde el mapa 1 (Declares.bas:32, Protocol.bas:16689).
    let mut s = Srv::nuevo("arenas_duelo = false");
    let (ca, a) = s.pj(1, "Uno");
    let m = s.enviar(ca, &ClientPacket::Duelo);
    assert!(dice(&m, "Solo puedes ir a la sala desde el mapa 1"), "{m:?}");
    let p = s.libre(1, None);
    s.llevar(a, p);
    s.enviar(ca, &ClientPacket::Duelo);
    let u = &s.w.users[a as usize];
    assert_eq!((u.pos.map, u.flags.en_duelo), (1, 1));
    assert!((50..=54).contains(&u.pos.x) && (50..=55).contains(&u.pos.y));
}

// ------------------------------------------------------------------ #10 Timbero

#[test]
fn apostar_con_el_timbero() {
    let mut s = Srv::nuevo("");
    let (c, ui) = s.pj(1, "Apostador");
    // NPC 144 "Timbero" (`NpcType = 12`) en Banderbill (59).
    let timbero = s.npc(144, 59);
    assert_eq!(s.w.npcs[timbero as usize].npc_type, 12);
    seleccionar(&mut s, ui, timbero);
    let jugadas = s.w.apuestas.jugadas;
    s.enviar(c, &ClientPacket::Gamble { amount: 100 });
    // Se nace con 39.700 (TCP.bas:455): gana o pierde 100 (Protocol.bas:6106-6125).
    let g = s.w.users[ui as usize].stats.gld;
    assert!(g == 39_800 || g == 39_600, "{g}");
    assert_eq!(s.w.apuestas.jugadas, jugadas + 1);
    // Un pirata (`NpcType = 7`, lo que el VB6 toma por timbero) ya no apuesta.
    let pirata = s.npc(107, 34);
    assert_eq!(s.w.npcs[pirata as usize].npc_type, 7);
    seleccionar(&mut s, ui, pirata);
    s.enviar(c, &ClientPacket::Gamble { amount: 100 });
    assert_eq!(s.w.users[ui as usize].stats.gld, g);

    // Sin la opción (`eNPCType.Timbero = 7`, Protocol.bas:6094): al revés.
    let mut s = Srv::nuevo("timbero_apuestas = false");
    let (c, ui) = s.pj(1, "Apostador");
    let timbero = s.npc(144, 59);
    seleccionar(&mut s, ui, timbero);
    s.enviar(c, &ClientPacket::Gamble { amount: 100 });
    assert_eq!(s.w.users[ui as usize].stats.gld, 39_700);
    let pirata = s.npc(107, 34);
    seleccionar(&mut s, ui, pirata);
    s.enviar(c, &ClientPacket::Gamble { amount: 100 });
    assert_ne!(s.w.users[ui as usize].stats.gld, 39_700);
}

// ------------------------------------------------------------------ #14 newbie

fn deja_de_ser_newbie(s: &mut Srv, ui: i16) -> i16 {
    // Dungeon Newbie (37). En los `.csm` `Restringir` es un campo de 4 caracteres ("Si"/"No"),
    // así que ningún mapa llega con "NEWBIE": lo pone un GM con `/MODMAPINFO RESTRINGIR NEWBIE`
    // (Protocol.bas `HandleChangeMapInfoRestricted`).
    let m = 37;
    s.w.map_info_mut(m).unwrap().restringir = "NEWBIE".into();
    let p = s.libre(m, None);
    s.llevar(ui, p);
    // `LimiteNewbie = 12`: pasa de 12 a 13 (Modulo_UsUaRiOs.bas:612-617, InvUsuario.bas:112-119).
    let st = &mut s.w.users[ui as usize].stats;
    st.elv = 12;
    st.exp = st.elu as f64;
    s.w.check_user_level(ui);
    assert_eq!(s.w.users[ui as usize].stats.elv, 13);
    s.w.users[ui as usize].pos.map
}

#[test]
fn el_newbie_sale_a_su_ciudad() {
    let mut s = Srv::nuevo("");
    let (_, a) = s.pj(1, "Imperial");
    // Ciudadano con hogar Nix → Nix (34); republicano con hogar Nix → Illiandor (194, D-089);
    // renegado → Rinkel (20). V09/Modulo_UsUaRiOs.bas:587-597.
    assert_eq!(deja_de_ser_newbie(&mut s, a), 34);
    s.bando(a, Faccion::Milicia);
    assert_eq!(deja_de_ser_newbie(&mut s, a), 194);
    s.bando(a, Faccion::Caos);
    assert_eq!(deja_de_ser_newbie(&mut s, a), 20);
    // Sin la opción: siempre Nix (`DeDonde = Nix`, InvUsuario.bas:112-119).
    let mut s = Srv::nuevo("newbie_a_su_ciudad = false");
    let (_, a) = s.pj(1, "Imperial");
    s.bando(a, Faccion::Milicia);
    assert_eq!(deja_de_ser_newbie(&mut s, a), 34);
}

// ------------------------------------------------------------------ #16 runa y /HOGAR

#[test]
fn la_runa_se_vende_y_hogar_muerto_regresa() {
    let mut s = Srv::nuevo("");
    // El Vendedor General (NPC 80) de cada ciudad vende la runa 606.
    for map in [1, 20, 34, 59, 62, 112, 151, 180, 184, 194, 218] {
        let ni = s.npc(80, map);
        assert!(
            s.w.npcs[ni as usize]
                .invent
                .object
                .iter()
                .any(|o| o.obj_index == 606 && o.amount > 0),
            "mapa {map}"
        );
    }
    // `/HOGAR` muerto y sin sacerdote seleccionado: al lado del sacerdote del hogar
    // (`RegresarHogar`, V09/Protocol.bas:15592-15600).
    let (c, ui) = s.pj(1, "Finado");
    let p = s.libre(CAMPO, None);
    s.llevar(ui, p);
    s.w.users[ui as usize].flags.muerto = 1;
    s.w.users[ui as usize].flags.target_npc = 0;
    let m = s.enviar(c, &ClientPacket::Hogar);
    assert!(dice(&m, "junto al sacerdote de tu ciudad"), "{m:?}");
    let sac = s.w.npcs[s.sacerdote(34) as usize].pos;
    let u = s.w.users[ui as usize].pos;
    assert_eq!(u.map, 34);
    assert!((u.x - sac.x).abs() <= 2 && (u.y - sac.y).abs() <= 2, "{u:?} {sac:?}");
    // Vivo sigue siendo "elegir hogar" (D-074).
    s.llevar(ui, p);
    s.w.users[ui as usize].flags.muerto = 0;
    let m = s.enviar(c, &ClientPacket::Hogar);
    assert!(dice(&m, "Primero hacé clic en un sacerdote."), "{m:?}");
    assert_eq!(s.w.users[ui as usize].pos, p);

    // Sin la opción el muerto tampoco se mueve (D-074).
    let mut s = Srv::nuevo("hogar_muerto_regresa = false");
    let (c, ui) = s.pj(1, "Finado");
    let p = s.libre(CAMPO, None);
    s.llevar(ui, p);
    s.w.users[ui as usize].flags.muerto = 1;
    let m = s.enviar(c, &ClientPacket::Hogar);
    assert!(dice(&m, "Primero hacé clic en un sacerdote."), "{m:?}");
    assert_eq!(s.w.users[ui as usize].pos, p);
}

// ------------------------------------------------------------------ #18 skills

#[test]
fn equitacion_y_navegacion_suben_por_uso() {
    let mut s = Srv::nuevo("");
    let (_, ui) = s.pj(1, "Jinete");
    const EQUITACION: usize = 27 - 1;
    const NAVEGACION: usize = 26 - 1;
    assert_eq!(s.w.users[ui as usize].stats.user_skills[EQUITACION], 0);
    // A pie no sube nada.
    for _ in 0..2000 {
        s.w.skill_por_andar(ui).unwrap();
    }
    let sk = s.w.users[ui as usize].stats.user_skills;
    assert_eq!((sk[EQUITACION], sk[NAVEGACION]), (0, 0));
    s.w.users[ui as usize].flags.montando = 1;
    for _ in 0..20_000 {
        s.w.skill_por_andar(ui).unwrap();
    }
    let sk = s.w.users[ui as usize].stats.user_skills;
    assert!(sk[EQUITACION] > 0 && sk[NAVEGACION] == 0, "{sk:?}");
    s.w.users[ui as usize].flags.montando = 0;
    s.w.users[ui as usize].flags.navegando = 1;
    for _ in 0..20_000 {
        s.w.skill_por_andar(ui).unwrap();
    }
    assert!(s.w.users[ui as usize].stats.user_skills[NAVEGACION] > 0);
}

// ------------------------------------------------------------------ #19 Materializar

fn materializar(s: &mut Srv, ui: i16, hechizo: i16) -> (i16, i16) {
    let p = s.libre(CAMPO, None);
    s.llevar(ui, p);
    let mut destino = p;
    destino.x += 1;
    let destino = s.libre(CAMPO, Some(destino));
    assert_eq!(s.w.tile(CAMPO, destino.x, destino.y).unwrap().obj_info.obj_index, 0);
    {
        let u = &mut s.w.users[ui as usize];
        u.stats.user_hechizos[0] = hechizo;
        u.flags.hechizo = 1;
        u.flags.target_map = CAMPO;
        u.flags.target_x = destino.x;
        u.flags.target_y = destino.y;
        u.stats.max_man = 1000;
        u.stats.min_man = 1000;
        u.stats.max_sta = 500;
        u.stats.min_sta = 500;
    }
    s.w.handle_hechizo_terreno(ui, hechizo).unwrap();
    (
        s.w.tile(CAMPO, destino.x, destino.y).unwrap().obj_info.obj_index,
        s.w.users[ui as usize].stats.min_man,
    )
}

#[test]
fn materializar_comida_y_bebida() {
    let mut s = Srv::nuevo("");
    let (_, ui) = s.pj(1, "Cocinero");
    // Hechizos.dat: HECHIZO55 `Tipo=7`, `IndiceDeItem=1` (Manzana Roja), `ManaRequerido=500`;
    // HECHIZO60 `IndiceDeItem=43` (Botella de Agua). INM/modHechizos.bas:2105-2146.
    assert_eq!(materializar(&mut s, ui, 55), (1, 500));
    assert_eq!(materializar(&mut s, ui, 60), (43, 500));
    // Sin la opción el VB6 no hace nada (`TipoHechizo` sólo conoce 1, 2 y 4, Declares.bas:234-239).
    let mut s = Srv::nuevo("hechizo_materializar = false");
    let (_, ui) = s.pj(1, "Cocinero");
    assert_eq!(materializar(&mut s, ui, 55), (0, 1000));
}

// ------------------------------------------------------------------ #23 Veterinaria

#[test]
fn la_veterinaria_cura_a_las_mascotas() {
    for (compat, cura) in [("", true), ("veterinaria_cura = false", false)] {
        let mut s = Srv::nuevo(compat);
        let (c, ui) = s.pj(1, "Domador");
        // NPC 121 "Veterinaria" (`NpcType = 11`) en Nix.
        let vet = s.npc(121, 34);
        // Primero el usuario al lado (el `Warp` se lleva a las mascotas) y después el lobo.
        seleccionar(&mut s, ui, vet);
        let cerca = s.libre(34, Some(s.w.npcs[vet as usize].pos));
        // Un lobo (545) como mascota, malherido.
        let lobo = s.w.spawn_npc(545, cerca, false, false).unwrap();
        assert!(lobo > 0);
        let max = s.w.npcs[lobo as usize].stats.max_hp;
        assert!(max > 1);
        s.w.npcs[lobo as usize].stats.min_hp = 1;
        s.w.npcs[lobo as usize].maestro_user = ui;
        s.w.users[ui as usize].mascotas_index[0] = lobo;
        s.w.users[ui as usize].nro_mascotas = 1;
        let np = s.w.npcs[vet as usize].pos;
        s.enviar(
            c,
            &ClientPacket::DoubleClick {
                x: np.x as u8,
                y: np.y as u8,
            },
        );
        let hp = s.w.npcs[lobo as usize].stats.min_hp;
        assert_eq!(hp, if cura { max } else { 1 });
    }
}

// ------------------------------------------------------------------ #30 morir en la ciudad

#[test]
fn morir_en_la_ciudad_propia_no_tira_el_inventario() {
    let morir = |s: &mut Srv, ui: i16, map: i16| -> bool {
        let p = s.libre(map, None);
        s.llevar(ui, p);
        if !tiene(s, ui, PIEL) {
            dar(s, ui, PIEL);
        }
        s.w.users[ui as usize].flags.muerto = 0;
        s.w.user_die(ui);
        assert_eq!(s.w.users[ui as usize].flags.muerto, 1);
        tiene(s, ui, PIEL)
    };
    let mut s = Srv::nuevo("");
    let (_, ui) = s.pj(1, "Vecino");
    // Ciudadano en Nix (Sagrada Orden): conserva todo (V09/Modulo_UsUaRiOs.bas:1339).
    assert!(morir(&mut s, ui, 34));
    // En el campo, o en una ciudad enemiga (Suramei, Milicia), lo pierde.
    assert!(!morir(&mut s, ui, CAMPO));
    assert!(!morir(&mut s, ui, 184));
    // En una neutral (Tiama) lo conserva.
    assert!(morir(&mut s, ui, 218));
    // Sin la opción lo pierde también en su ciudad (Modulo_UsUaRiOs.bas:1197-1202).
    let mut s = Srv::nuevo("sin_drop_en_ciudad_propia = false");
    let (_, ui) = s.pj(1, "Vecino");
    assert!(!morir(&mut s, ui, 34));
}

// ------------------------------------------------------------------ #44 pasajes

#[test]
fn los_pasajes_valen_en_su_puerto() {
    // 597 "Pase: Nix a Rinkel" (`Map=20`, lo vende el Pirata de Nix 107, mapa 34);
    // 722 "Pase: Banderbill a Rinkel" (lo vende el Pirata de Banderbill 106, mapa 61).
    let mut s = Srv::nuevo("");
    let (c, ui) = s.pj(1, "Viajero");
    let pirata = s.npc(107, 34);
    seleccionar(&mut s, ui, pirata);
    dar(&mut s, ui, 722);
    let m = usar(&mut s, c, ui, 722);
    assert!(dice(&m, "Ese pasaje no sale de este puerto."), "{m:?}");
    assert_eq!(s.w.users[ui as usize].pos.map, 34);
    dar(&mut s, ui, 597);
    s.w.users[ui as usize].flags.target_npc = pirata;
    usar(&mut s, c, ui, 597);
    assert_eq!(s.w.users[ui as usize].pos.map, 99); // D-412: Puerto de Rinkel
    // Sin la opción cualquier "Pirata" acepta cualquier pase (InvUsuario.bas:1358-1385).
    let mut s = Srv::nuevo("pasajes_validar_puerto = false");
    let (c, ui) = s.pj(1, "Viajero");
    let pirata = s.npc(107, 34);
    seleccionar(&mut s, ui, pirata);
    dar(&mut s, ui, 722);
    usar(&mut s, c, ui, 722);
    assert_eq!(s.w.users[ui as usize].pos.map, 99); // D-412: Puerto de Rinkel
}

// D-106: el campo `Restringir` del `.csm` es de 4 caracteres; "NEWB" cuenta como NEWBIE y sólo
// los dos dungeons newbie lo tienen (datos-editados/Maps/mapa37 y mapa208). Los demás mapas
// con "Si" (Marabel, Cristal, Fârzhé...) siguen abiertos a todos.
#[test]
fn solo_los_dungeons_newbie_son_para_newbies() {
    let s = Srv::nuevo("");
    for m in [37, 208] {
        assert_eq!(s.w.map_info(m).unwrap().restringir, "NEWBIE", "mapa {m}");
    }
    for m in [116, 140, 230, 754, 849] {
        assert_ne!(s.w.map_info(m).unwrap().restringir.to_uppercase(), "NEWBIE", "mapa {m}");
    }
}

/// D-647: lo que se gana con el rango se entrega una sola vez; si se pierde, lo vende el Intendente. Pidiendo la recompensa de nuevo
/// después de dar el equipo salía otro.
#[test]
fn el_equipo_de_rango_se_da_una_vez() {
    let mut s = Srv::nuevo("");
    let (c, a) = soldado(&mut s, 1, "Legionario");
    let u = &mut s.w.users[a as usize];
    (u.carrera.meritos, u.stats.elv) = (190, 50);
    pasan(&mut s, 45 * DIA);
    let de_faccion = |s: &Srv| -> Vec<i16> {
        let v = s.w.users[a as usize].invent.object.iter().map(|o| o.obj_index);
        v.filter(|&o| o > 0 && s.w.ejercito_de_obj(o).is_some()).collect()
    };
    let vaciar = |s: &mut Srv| {
        for o in de_faccion(s) {
            s.w.quitar_objetos(o, 1, a).unwrap();
        }
        assert!(de_faccion(s).is_empty());
    };
    s.enviar(c, &ClientPacket::Reward);
    let dado = de_faccion(&s);
    assert!(dado.contains(&1570), "{dado:?}");
    for r in [4, 7, 8] {
        assert!(dado.iter().any(|&o| s.w.obj(o).unwrap().rango_faccion == r), "falta lo del rango {r}: {dado:?}");
    }
    vaciar(&mut s);
    s.enviar(c, &ClientPacket::Reward);
    assert!(de_faccion(&s).is_empty(), "otro juego gratis: {:?}", de_faccion(&s));
    // El que deja el ejército lo gana de nuevo.
    s.enviar(c, &ClientPacket::LeaveFaction);
    s.enviar(c, &ClientPacket::Enlist);
    s.w.users[a as usize].carrera.meritos = 190;
    pasan(&mut s, 45 * DIA);
    s.enviar(c, &ClientPacket::Reward);
    assert_eq!(de_faccion(&s).len(), dado.len());
}

/// D-647: `/NOREAL` y `/NOCAOS` a un conectado prohíben volver, como dicen, y lo dejan ciudadano o renegado.
#[test]
fn expulsion_definitiva_de_un_gm() {
    let mut s = Srv::nuevo("");
    let (c, a) = soldado(&mut s, 1, "Legionario");
    let (cg, g) = s.pj(2, "Gm");
    s.w.users[g as usize].flags.privilegios = ao_data::consts::player_type::DIOS;
    // Al que no es del Caos, `/NOCAOS` no le hace nada.
    s.w.users[a as usize].carrera.meritos = 50;
    let m = s.enviar(cg, &ClientPacket::ChaosLegionKick { user_name: "Legionario".into() });
    assert!(dice(&m, "no está en las fuerzas del caos"), "{m:?}");
    assert_eq!((s.w.users[a as usize].faccion.armada_real, s.w.users[a as usize].carrera.meritos), (1, 50));
    con_escudo_de_rango(&mut s, c, a);
    s.enviar(cg, &ClientPacket::RoyalArmyKick { user_name: "Legionario".into() });
    let f = &s.w.users[a as usize].faccion;
    assert_eq!((f.armada_real, f.ciudadano, f.rango), (0, 1, 0));
    assert!(s.w.sock_slots.contains_key(&cg), "al GM no se le corta la conexión");
    sin_equipo_de_faccion(&s, a);
    let chr = vb6compat::ini::ProfileFile::load(&s.w.paths.charfile("Legionario"));
    assert_eq!(chr.get("FACCIONES", "Reenlistadas"), "200");
    s.enviar(c, &ClientPacket::Enlist);
    assert_eq!(s.w.users[a as usize].faccion.armada_real, 0, "la reenlistada está prohibida");
}

const ESCUDO_DEL_AGUILA: i16 = 1965;

fn con_escudo_de_rango(s: &mut Srv, c: i32, a: i16) {
    s.w.users[a as usize].stats.elv = 50;
    s.w.users[a as usize].faccion.rango = 8;
    assert!(s.w.meter_item_en_inventario(a, ao_game::inv::Obj { obj_index: ESCUDO_DEL_AGUILA, amount: 1 }));
    let slot = s.w.users[a as usize].invent.object.iter().position(|o| o.obj_index == ESCUDO_DEL_AGUILA).unwrap() as u8 + 1;
    let m = s.enviar(c, &ClientPacket::EquipItem { item_slot: slot });
    assert_eq!(s.w.users[a as usize].invent.escudo_eqp_obj_index, ESCUDO_DEL_AGUILA, "{m:?}");
}

fn sin_equipo_de_faccion(s: &Srv, a: i16) {
    let inv = &s.w.users[a as usize].invent;
    assert_eq!(inv.escudo_eqp_obj_index, 0);
    assert!(!inv.object.iter().any(|o| o.obj_index > 0 && s.w.ejercito_de_obj(o.obj_index).is_some()));
}

/// D-647: el escudo de rango se sacaba por el número del objeto (R-028), que pasa de 255: se cortaba la conexión y quedaba el equipo.
#[test]
fn irse_con_el_escudo_de_rango_puesto() {
    let mut s = Srv::nuevo("");
    let (c, a) = soldado(&mut s, 1, "Legionario");
    con_escudo_de_rango(&mut s, c, a);
    s.enviar(c, &ClientPacket::LeaveFaction);
    assert!(s.w.sock_slots.contains_key(&c));
    assert_eq!(s.w.users[a as usize].faccion.armada_real, 0);
    sin_equipo_de_faccion(&s, a);
}

/// D-647: a los soldados de antes, que no lo tienen anotado, les cuenta lo que ya tienen al entrar.
#[test]
fn los_soldados_de_antes_no_cobran_de_nuevo() {
    let mut s = Srv::nuevo("");
    let (c, a) = soldado(&mut s, 1, "Legionario");
    let u = &mut s.w.users[a as usize];
    (u.carrera.meritos, u.stats.elv) = (190, 50);
    pasan(&mut s, 45 * DIA);
    s.enviar(c, &ClientPacket::Reward);
    assert_ne!(s.w.users[a as usize].carrera.entregado, 0);
    s.w.users[a as usize].carrera.entregado = 0;
    s.w.closed(c);
    s.w.close_user(a);
    s.w.take_outbox();
    let c = 101;
    s.w.accept(c, "10.9.0.1");
    s.drain(c);
    s.enviar(c, &ClientPacket::ConnectAccount { user_name: "cta1".into(), user_password: "clave".into() });
    s.enviar(c, &ClientPacket::LoginExistingChar { user_name: "Legionario".into(), cuenta: "cta1".into() });
    let a = s.w.sock_slots[&c];
    let suyos: Vec<i16> = s.w.users[a as usize].invent.object.iter().map(|o| o.obj_index).filter(|&o| o > 0 && s.w.ejercito_de_obj(o).is_some()).collect();
    assert!(suyos.len() >= 4, "{suyos:?}");
    for o in suyos {
        s.w.quitar_objetos(o, 1, a).unwrap();
    }
    let jerek = s.npc(72, 60);
    seleccionar(&mut s, a, jerek);
    let m = s.enviar(c, &ClientPacket::Reward);
    assert!(!s.w.users[a as usize].invent.object.iter().any(|o| o.obj_index > 0 && s.w.ejercito_de_obj(o.obj_index).is_some()), "{m:?}");
}

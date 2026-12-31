//! P-70 y P-71 (D-446): los pergaminos que venden los mercaderes de hechizos se aprenden y
//! aparecen en el libro del personaje, y esos mercaderes venden sólo pergaminos. Sobre los
//! datos reales con `datos-editados/` encima.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use ao_data::consts::obj_type;
use ao_data::maps::WorldPos;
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
            std::env::temp_dir().join(format!("coverao-hechizos-venta-datos-{}", std::process::id()));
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

fn mundo(compat: &str) -> (World, PathBuf) {
    use std::sync::atomic::{AtomicU32, Ordering};
    static N: AtomicU32 = AtomicU32::new(0);
    let n = N.fetch_add(1, Ordering::SeqCst);
    let save = std::env::temp_dir().join(format!("coverao-hechizos-venta-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&save);
    let toml = format!(
        "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n[compat]\nlimite_conexiones_ip = false\ncliente_sin_hogar = false\n{compat}\n",
        datos_combinados(),
        save
    );
    (ao_server::build_world(&Config::from_toml(&toml).unwrap()).unwrap(), save)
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

/// Lo que llegó: casillas del vendedor (`ChangeNPCInventorySlot`), lugares del libro de
/// hechizos (`ChangeSpellSlot`: lugar ⇒ (hechizo, nombre)) y mensajes de consola.
#[derive(Default)]
struct Salida {
    casillas: BTreeMap<u8, i16>,
    hechizos: BTreeMap<u8, (i16, String)>,
    msgs: Vec<String>,
}

impl Srv {
    fn nuevo(compat: &str) -> Srv {
        let (w, save) = mundo(compat);
        Srv { w, save }
    }

    fn drain(&mut self, conn: i32) -> Salida {
        let mut out = Salida::default();
        for i in 1..=self.w.last_user {
            self.w.flush_buffer(i);
        }
        for c in self.w.take_outbox() {
            match c {
                NetCmd::Send(k, b) if k == conn => {
                    let mut r = Reader::new(&b);
                    while let Ok(Some(p)) = ServerPacket::decode(&mut r) {
                        match p {
                            ServerPacket::ChangeNPCInventorySlot { slot, obj_index, .. } => {
                                out.casillas.insert(slot, obj_index);
                            }
                            ServerPacket::ChangeSpellSlot { slot, spell_index, name } => {
                                out.hechizos.insert(slot, (spell_index, name));
                            }
                            ServerPacket::ConsoleMsg { chat, .. } => out.msgs.push(chat),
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

    fn enviar(&mut self, conn: i32, p: &ClientPacket) -> Salida {
        let mut q = ByteQueue::with_capacity(usize::MAX);
        p.encode(&mut q).unwrap();
        self.w.data(conn, q.as_slice());
        self.drain(conn)
    }

    /// Personaje nivel 40 con oro en la conexión `2 * k` (cliente nuevo si `nuevo`).
    fn pj(&mut self, k: i32, nombre: &str, nuevo: bool) -> (i32, i16) {
        let cuenta = format!("cta{k}");
        let (c1, c2) = (2 * k - 1, 2 * k);
        self.w.accept(c1, &format!("10.13.0.{c1}"));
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
        self.w.accept(c2, &format!("10.13.0.{c2}"));
        self.drain(c2);
        if nuevo {
            self.w.data(c2, &ao_protocol::hola_cliente_nuevo());
        }
        self.enviar(c2, &ClientPacket::ConnectAccount { user_name: cuenta.clone(), user_password: "clave".into() });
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
                carisma: 6,
                constitucion: 10,
                inteligencia: 18,
                cabeza: 1,
            },
        );
        let ui = self.w.sock_slots[&c2];
        assert!(self.w.users[ui as usize].flags.user_logged, "no entró {nombre}");
        let u = &mut self.w.users[ui as usize];
        u.stats.elv = 40;
        u.stats.gld = 1_000_000;
        self.drain(c2);
        (c2, ui)
    }

    /// Se para al lado del NPC, lo elige y abre su ventana de comercio.
    fn abrir_tienda(&mut self, conn: i32, ui: i16, ni: i16) -> Salida {
        let np = self.w.npcs[ni as usize].pos;
        let mut mejor = None;
        for y in np.y - 3..=np.y + 3 {
            for x in np.x - 3..=np.x + 3 {
                if self.w.legal_pos(np.map, x, y, false, true).unwrap_or(false) {
                    let d = (x - np.x).abs() + (y - np.y).abs();
                    if mejor.map_or(true, |(md, _)| d < md) {
                        mejor = Some((d, WorldPos { map: np.map, x, y }));
                    }
                }
            }
        }
        let p = mejor.expect("sin lugar al lado del vendedor").1;
        self.w.warp_user_char(ui, p.map, p.x, p.y, false).unwrap_or_else(|e| panic!("warp a {p:?}: {e:?} (usuario {ui}, logueado {})", self.w.users[ui as usize].flags.user_logged));
        self.w.take_outbox();
        self.w.users[ui as usize].flags.target_npc = ni;
        let s = self.enviar(conn, &ClientPacket::CommerceStart);
        assert!(self.w.users[ui as usize].flags.comerciando);
        s
    }

    fn tiene(&self, ui: i16, oi: i16) -> bool {
        self.w.users[ui as usize].invent.object.iter().any(|o| o.obj_index == oi && o.amount > 0)
    }
}


/// Las tiendas de hechizos que están en algún mapa: (NPC en el mundo, número, nombre).
fn mercaderes_de_hechizos(w: &World) -> Vec<(i16, i16, String)> {
    (1..=w.last_npc)
        .filter_map(|i| {
            let n = &w.npcs[i as usize];
            (n.flags.npc_active && n.comercia == 1 && es_de_hechizos(&n.name)).then(|| (i, n.numero, n.name.clone()))
        })
        .collect()
}

/// "Hechizos Generales", "Hechizos de Mago"... y cualquier tienda de magia.
fn es_de_hechizos(nombre: &str) -> bool {
    let n = nombre.to_lowercase();
    n.contains("hechizo") || n.contains("magia") || n.contains("mágic") || n.contains("magic")
}

/// Pergamino en venta ⇒ NPC (en el mundo) que lo vende (el primero que aparece).
fn pergaminos_en_venta(w: &World) -> BTreeMap<i16, i16> {
    let mut en_venta: BTreeMap<i16, i16> = BTreeMap::new();
    for i in 1..=w.last_npc {
        let n = &w.npcs[i as usize];
        if !n.flags.npc_active || n.comercia != 1 {
            continue;
        }
        for o in &n.invent.object[..n.invent.capacidad as usize] {
            if o.obj_index > 0 && o.amount > 0 && w.obj(o.obj_index).unwrap().obj_type == obj_type::OT_PERGAMINOS {
                en_venta.entry(o.obj_index).or_insert(i);
            }
        }
    }
    en_venta
}

impl Srv {
    /// Deja al personaje con la clase `clase`, nivel 50, maná y oro, sin hambre ni sed y con el
    /// inventario vacío.
    fn preparar(&mut self, c: i32, ui: i16, clase: i32) {
        let u = &mut self.w.users[ui as usize];
        u.clase = clase;
        u.stats.elv = 50;
        u.stats.max_man = 3000;
        u.stats.min_man = 3000;
        u.stats.user_skills[ao_data::consts::skill::MAGIA as usize - 1] = 100;
        u.flags.hambre = 0;
        u.flags.sed = 0;
        u.stats.gld = 50_000_000;
        for x in u.invent.object.iter_mut() {
            *x = Default::default();
        }
        u.invent.nro_items = 0;
        self.w.update_user_inv(true, ui, 0).unwrap();
        self.drain(c);
    }

    /// Compra el pergamino `oi` al NPC `ni` y lo usa (como el cliente: `UseItem`). Devuelve lo
    /// que llegó al usarlo, o `None` si no lo pudo comprar.
    fn comprar_y_usar(&mut self, c: i32, ui: i16, oi: i16, ni: i16, reloj: &mut u32) -> Option<Salida> {
        let slot_npc = self.w.npcs[ni as usize].invent.object.iter().position(|x| x.obj_index == oi)? as u8 + 1;
        self.abrir_tienda(c, ui, ni);
        self.enviar(c, &ClientPacket::CommerceBuy { slot: slot_npc, amount: 1 });
        self.enviar(c, &ClientPacket::CommerceEnd);
        let slot_inv = self.w.users[ui as usize].invent.object.iter().position(|x| x.obj_index == oi && x.amount > 0)?;
        // Pasado el intervalo de usar.
        *reloj += 5_000;
        let t = *reloj;
        self.w.ticks = Box::new(move || t);
        Some(self.enviar(c, &ClientPacket::UseItem { slot: slot_inv as u8 + 1 }))
    }

    fn sabidos(&self, ui: i16) -> Vec<i16> {
        self.w.users[ui as usize].stats.user_hechizos.iter().copied().filter(|&h| h > 0).collect()
    }
}

/// P-70: cada pergamino que vende algún NPC (en cualquier mapa) apunta a un hechizo que existe,
/// y un personaje de una clase que lo puede aprender lo compra, lo usa, el pergamino se gasta
/// y el hechizo llega a su libro (`ChangeSpellSlot` con el número y el nombre del hechizo).
#[test]
fn cada_pergamino_en_venta_se_aprende_y_aparece_en_el_libro() {
    let mut s = Srv::nuevo("");
    let (c, ui) = s.pj(1, "Aprendiz Arcano", true);
    let en_venta = pergaminos_en_venta(&s.w);
    assert!(en_venta.len() > 100, "sólo {} pergaminos en venta", en_venta.len());
    let mut mal = Vec::new();
    let mut reloj = 10_000_000u32;
    for (&oi, &ni) in &en_venta {
        let o = s.w.obj(oi).unwrap().clone();
        let h = o.hechizo_index;
        let Ok(sp) = s.w.data.spells.get(h as i32) else {
            mal.push(format!("{} ({oi}): HechizoIndex={h} no existe", o.name));
            continue;
        };
        let nombre_h = sp.nombre.clone();
        if nombre_h.trim().is_empty() {
            mal.push(format!("{} ({oi}): el hechizo {h} no tiene nombre", o.name));
        }
        // Una clase que lo pueda aprender.
        let Some(clase) = (1..=18).find(|&k| {
            s.w.users[ui as usize].clase = k;
            s.w.clase_puede_usar_item(ui, oi)
        }) else {
            mal.push(format!("{} ({oi}): ninguna clase lo puede aprender", o.name));
            continue;
        };
        s.preparar(c, ui, clase);
        s.w.users[ui as usize].stats.user_hechizos = [0; ao_data::consts::MAXUSERHECHIZOS as usize];
        let Some(r) = s.comprar_y_usar(c, ui, oi, ni, &mut reloj) else {
            mal.push(format!("{} ({oi}): no se pudo comprar a {}", o.name, s.w.npcs[ni as usize].name));
            continue;
        };
        let gastado = !s.tiene(ui, oi);
        let en_libro = s.w.users[ui as usize].stats.user_hechizos.contains(&h);
        let llego = r.hechizos.values().any(|(i, n)| *i == h && *n == nombre_h);
        if !(gastado && en_libro && llego) {
            mal.push(format!(
                "{} ({oi}) → hechizo {h} \"{nombre_h}\", clase {clase}: gastado={gastado} en_libro={en_libro} paquete={llego} {:?} {:?}",
                o.name, r.hechizos, r.msgs
            ));
        }
    }
    assert!(mal.is_empty(), "{} de {}:\n{}", mal.len(), en_venta.len(), mal.join("\n"));
}

/// P-70: lo que le pasó al dueño. Con cada clase (y el cliente viejo) se compran todos los
/// pergaminos que puede aprender, en el orden de las tiendas, y se usan uno tras otro: un
/// pergamino que se gasta deja su hechizo en el libro (y llega en `ChangeSpellSlot`) y ningún
/// hechizo que ya sabía desaparece. Antes (D-432) un escalón de caza pisaba al anterior y
/// borraba el resto de la cadena: se gastaba el pergamino y el hechizo comprado antes no
/// aparecía más. Uno que no se puede aprender (ya sabe uno mejor, libro lleno) no se gasta y
/// avisa por qué.
#[test]
fn comprar_todos_los_de_una_clase_no_pierde_ninguno() {
    let mut s = Srv::nuevo("");
    let (c, ui) = s.pj(1, "Coleccionista", false);
    let en_venta = pergaminos_en_venta(&s.w);
    let mut mal = Vec::new();
    let mut reloj = 10_000_000u32;
    for clase in 1..=18 {
        s.preparar(c, ui, clase);
        s.w.users[ui as usize].stats.user_hechizos = [0; ao_data::consts::MAXUSERHECHIZOS as usize];
        // En el orden de las tiendas (NPC y casilla), como los compra un jugador.
        let mut lista: Vec<(i16, usize, i16)> = en_venta
            .iter()
            .filter(|(&oi, _)| s.w.clase_puede_usar_item(ui, oi))
            .map(|(&oi, &ni)| (ni, s.w.npcs[ni as usize].invent.object.iter().position(|x| x.obj_index == oi).unwrap(), oi))
            .collect();
        lista.sort();
        for (ni, _, oi) in lista {
            s.preparar(c, ui, clase);
            let h = s.w.obj(oi).unwrap().hechizo_index;
            let antes = s.sabidos(ui);
            let Some(r) = s.comprar_y_usar(c, ui, oi, ni, &mut reloj) else {
                mal.push(format!("clase {clase}: no compró {oi}"));
                continue;
            };
            let despues = s.sabidos(ui);
            let nombre = s.w.obj(oi).unwrap().name.clone();
            let perdidos: Vec<i16> = antes.iter().copied().filter(|x| !despues.contains(x)).collect();
            if s.tiene(ui, oi) {
                // No se aprendió: nada cambia en el libro y se avisa.
                if antes != despues || r.msgs.is_empty() {
                    mal.push(format!("clase {clase}: {nombre} ({oi}) sin gastar pero cambió el libro o no avisó: {:?}", r.msgs));
                }
                continue;
            }
            let llego = r.hechizos.values().any(|(i, _)| *i == h);
            if !despues.contains(&h) || !llego {
                mal.push(format!("clase {clase}: {nombre} ({oi}) gastado y el hechizo {h} no está en el libro ({llego})"));
            }
            // Sólo con el libro lleno puede ocupar el lugar de un escalón viejo (uno solo).
            let lleno = antes.len() == ao_data::consts::MAXUSERHECHIZOS as usize;
            if !perdidos.is_empty() && !(lleno && perdidos.len() == 1 && s.w.reemplazados_por(h).contains(&perdidos[0])) {
                mal.push(format!("clase {clase}: {nombre} ({oi}) borró los hechizos {perdidos:?}"));
            }
        }
    }
    assert!(mal.is_empty(), "{}", mal.join("\n"));
}

/// P-71: los mercaderes de hechizos (por nombre, en NPCs.dat y en los mapas) venden sólo
/// pergaminos; el equipo de mago va a otro comerciante.
#[test]
fn los_mercaderes_de_hechizos_solo_venden_pergaminos() {
    let s = Srv::nuevo("");
    let w = &s.w;
    let leer = w.data.npcs_dat.as_ref().unwrap();
    let mut mal = Vec::new();
    let mut vistos = 0;
    // Todas las secciones de NPCs.dat (aunque no estén en un mapa).
    for numero in 1..=1000i16 {
        let sec = format!("NPC{numero}");
        let nombre = leer.get_value(&sec, "Name");
        if nombre.is_empty() || !es_de_hechizos(&nombre) || vb6compat::strings::val(&leer.get_value(&sec, "Comercia")) as i32 != 1 {
            continue;
        }
        vistos += 1;
        let nro = vb6compat::strings::val(&leer.get_value(&sec, "NROITEMS")) as i32;
        for k in 1..=nro {
            let oi = vb6compat::strings::val(&vb6compat::strings::read_field(1, &leer.get_value(&sec, &format!("Obj{k}")), 45)) as i16;
            let o = w.obj(oi).unwrap();
            if o.obj_type != obj_type::OT_PERGAMINOS {
                mal.push(format!("{nombre} (NPC {numero}) vende {} ({oi}, tipo {})", o.name, o.obj_type));
            }
        }
    }
    assert!(vistos >= 8, "sólo {vistos} mercaderes de hechizos");
    // Y los que están en el mundo.
    let en_mapas = mercaderes_de_hechizos(w);
    assert!(en_mapas.len() >= 8);
    for (i, numero, nombre) in en_mapas {
        for o in w.npcs[i as usize].invent.object.iter().filter(|o| o.obj_index > 0) {
            let d = w.obj(o.obj_index).unwrap();
            if d.obj_type != obj_type::OT_PERGAMINOS {
                mal.push(format!("{nombre} (NPC {numero}) en el mapa {} vende {} ({})", w.npcs[i as usize].pos.map, d.name, o.obj_index));
            }
        }
    }
    assert!(mal.is_empty(), "{}", mal.join("\n"));
}

/// P-71: los báculos que vendía el mercader de hechizos de los nigromantes (1251, 400, 1248,
/// 1252, 1609–1611) se compran en todas las ciudades principales, en el carpintero
/// (el de Lindos está del lado del puerto, mapa 64).
#[test]
fn los_baculos_que_vendia_el_de_hechizos_se_compran_en_cada_ciudad() {
    const CIUDADES: [i16; 11] = [1, 34, 59, 151, 20, 194, 112, 184, 218, 62, 180];
    const BACULOS: [i16; 7] = [1251, 400, 1248, 1252, 1609, 1610, 1611];
    let s = Srv::nuevo("");
    let w = &s.w;
    let mut mal = Vec::new();
    for map in CIUDADES {
        for b in BACULOS {
            let vende = (1..=w.last_npc).any(|i| {
                let n = &w.npcs[i as usize];
                n.flags.npc_active && n.comercia == 1 && (n.pos.map == map || (map, n.pos.map) == (62, 64)) && n.invent.object.iter().any(|o| o.obj_index == b && o.amount > 0)
            });
            if !vende {
                mal.push(format!("mapa {map}: nadie vende {} ({b})", w.obj(b).unwrap().name));
            }
        }
    }
    assert!(mal.is_empty(), "{}", mal.join("\n"));
}

/// P-43 (D-446): los hechizos de Paladín 90 (Prevención del mal) y 91 (Arma mágica) se venden
/// en "Hechizos de Paladín" (NPC 156) con su nivel de la escalera (20 y 35), son sólo para el
/// Paladín y hacen algo (ya no piden 9999 de maná). El aprendizaje lo cubre
/// `cada_pergamino_en_venta_se_aprende_y_aparece_en_el_libro`.
#[test]
fn los_hechizos_de_paladin_90_y_91_se_venden() {
    let s = Srv::nuevo("");
    let w = &s.w;
    let en_venta = pergaminos_en_venta(w);
    for (oi, h, nivel) in [(1106i16, 90i16, 20u8), (1107, 91, 35)] {
        let o = w.obj(oi).unwrap();
        assert_eq!((o.obj_type, o.hechizo_index, o.min_elv), (obj_type::OT_PERGAMINOS, h, nivel), "{}", o.name);
        let ni = *en_venta.get(&oi).unwrap_or_else(|| panic!("nadie vende {}", o.name));
        assert_eq!(w.npcs[ni as usize].numero, 156, "{} lo vende {}", o.name, w.npcs[ni as usize].name);
        let sp = w.data.spells.get(h as i32).unwrap();
        assert!(sp.mana_requerido < 1000, "{}: maná {}", sp.nombre, sp.mana_requerido);
        assert!(!sp.desc.contains("deshabilitado"), "{}", sp.nombre);
        // Sólo el Paladín.
        let paladin = ao_data::consts::class::PALADIN;
        assert!(!o.clase_prohibida_v09.contains(&paladin));
        assert_eq!(o.clase_prohibida_v09.iter().filter(|&&c| c > 0).count(), 17);
    }
    // Prevención del mal: defensa y resistencia mágica (D-453); Arma mágica: fuerza.
    let p = w.data.spells.get(90).unwrap();
    assert_eq!((p.sube_agilidad, p.sube_tipo, p.min_def, p.resistencia_magica), (0, 3, 15, 10));
    let a = w.data.spells.get(91).unwrap();
    assert_eq!((a.sube_fuerza, a.min_fuerza), (1, 15));
}

/// Personaje con fuerza y agilidad de base 16 (`UserAtributosBackUP`), maná y la magia al 100.
fn con_base_16(s: &mut Srv, ui: i16) {
    let u = &mut s.w.users[ui as usize];
    u.stats.user_atributos = [16; 5];
    u.stats.user_atributos_backup = [16; 5];
    u.stats.max_man = 5000;
    u.stats.min_man = 5000;
    u.stats.max_sta = 5000;
    u.stats.min_sta = 5000;
    u.stats.user_skills[ao_data::consts::skill::MAGIA as usize - 1] = 100;
}

/// Lanza el hechizo `h` sobre uno mismo.
fn lanzar_sobre_si(s: &mut Srv, c: i32, ui: i16, h: i16) -> Salida {
    {
        let u = &mut s.w.users[ui as usize];
        u.stats.user_hechizos[0] = h;
        u.stats.min_man = u.stats.max_man;
        u.stats.min_sta = u.stats.max_sta;
        u.flags.hechizo = 1;
        u.flags.target_user = ui;
        u.flags.target_npc = 0;
        u.flags.modo_combate = true;
    }
    s.w.lanzar_hechizo(1, ui).unwrap();
    s.drain(c)
}

/// Agilidad después de tomar 10 pociones de agilidad (desde 16).
fn agilidad_con_pociones(s: &mut Srv, c: i32, ui: i16) -> u8 {
    let ag = ao_data::consts::attr::AGILIDAD as usize - 1;
    let pocion = (1..=s.w.data.objs.num())
        .find(|&i| s.w.obj(i).map(|o| o.obj_type == obj_type::OT_POCIONES && o.tipo_pocion == 1 && o.max_modificador > 0).unwrap_or(false))
        .expect("sin poción de agilidad");
    s.w.users[ui as usize].stats.user_atributos[ag] = 16;
    for _ in 0..10 {
        {
            let u = &mut s.w.users[ui as usize];
            u.invent.object[0] = ao_game::user::UserObj { obj_index: pocion, amount: 1, ..Default::default() };
            u.invent.nro_items = 1;
        }
        let t = s.w.tactual();
        let u = &mut s.w.users[ui as usize];
        u.counters.timer_usar = t.wrapping_sub(1_000_000);
        u.counters.timer_pocion = t.wrapping_sub(1_000_000);
        s.w.use_inv_item(ui, 1).unwrap();
        s.drain(c);
    }
    s.w.users[ui as usize].stats.user_atributos[ag]
}

/// P-83 (D-453) y P-214 (D-573): con base 16, pociones y hechizos (Celeridad, 18) llegan igual a
/// 35, como el VB6; con `tope_atributo_doble`, a 32 (el doble de la propia).
#[test]
fn hechizos_de_atributo_topean_como_las_pociones() {
    const CELERIDAD: i16 = 18;
    let ag = ao_data::consts::attr::AGILIDAD as usize - 1;
    for (compat, tope) in [("", 35u8), ("tope_atributo_doble = true", 32)] {
        let mut s = Srv::nuevo(compat);
        let (c, ui) = s.pj(1, "Veloz", true);
        con_base_16(&mut s, ui);
        assert_eq!(agilidad_con_pociones(&mut s, c, ui), tope, "pociones ({compat})");
        s.w.users[ui as usize].stats.user_atributos[ag] = 16;
        for _ in 0..10 {
            lanzar_sobre_si(&mut s, c, ui, CELERIDAD);
        }
        assert_eq!(s.w.users[ui as usize].stats.user_atributos[ag], tope, "hechizo ({compat})");
    }
}

/// P-84 (D-453): Prevención del mal (90) da defensa +15 y resistencia mágica +10 (se resta del
/// daño de los hechizos) y no toca la agilidad; se va con el efecto.
#[test]
fn prevencion_del_mal_da_defensa_y_resistencia_magica() {
    let mut s = Srv::nuevo("");
    let (c, ui) = s.pj(1, "Paladin Prevenido", true);
    con_base_16(&mut s, ui);
    s.w.users[ui as usize].clase = ao_data::consts::class::PALADIN as i32;
    // Sin skill de Resistencia ni objetos "(RM +N)": el daño entra entero.
    s.w.users[ui as usize].stats.user_skills[ao_data::consts::skill::RESISTENCIA as usize - 1] = 0;
    let sin = s.w.reducir_dano_magico(ui, 100).unwrap();
    assert_eq!(sin, 100);
    lanzar_sobre_si(&mut s, c, ui, 90);
    let u = &s.w.users[ui as usize];
    assert_eq!((u.flags.def_hechizo, u.flags.rm_hechizo), (15, 10));
    assert_eq!(u.stats.user_atributos, [16; 5]);
    assert_eq!(s.w.reducir_dano_magico(ui, 100).unwrap(), 90);
    // Morir la corta.
    let u = &mut s.w.users[ui as usize];
    let antes = (u.flags.def_hechizo, u.flags.def_hechizo_cont, u.flags.rm_hechizo, u.flags.rm_hechizo_cont);
    s.w.user_die(ui);
    assert_eq!((s.w.users[ui as usize].flags.def_hechizo, s.w.users[ui as usize].flags.rm_hechizo), (0, 0));
    s.w.revivir_usuario(ui);
    let fl = &mut s.w.users[ui as usize].flags;
    (fl.def_hechizo, fl.def_hechizo_cont, fl.rm_hechizo, fl.rm_hechizo_cont) = antes;
    // Se termina con el efecto.
    for _ in 0..1200 {
        s.w.duracion_pociones(ui);
    }
    assert_eq!((s.w.users[ui as usize].flags.def_hechizo, s.w.users[ui as usize].flags.rm_hechizo), (0, 0));
    assert_eq!(s.w.reducir_dano_magico(ui, 100).unwrap(), sin);
}

/// D-647: lo que dicen los hechizos que se venden es lo que hacen.
#[test]
fn los_textos_de_los_hechizos_no_mienten() {
    let s = Srv::nuevo("");
    for &oi in pergaminos_en_venta(&s.w).keys() {
        let o = s.w.obj(oi).unwrap();
        let h = s.w.data.spells.get(o.hechizo_index as i32).unwrap();
        assert!(!h.desc.to_lowercase().contains("deshabilitado"), "{}", h.nombre);
        assert!(!h.propio_msg.contains("no fallará") || h.habilidad.aciertos > 0, "{}: {}", h.nombre, h.propio_msg);
        if h.resucita_familiar > 0 {
            assert!(!format!("{} {} {}", o.name, h.nombre, h.desc).to_lowercase().contains("mascota"), "{}", h.nombre);
        }
    }
}

//! Amigos (D-205), casamiento (D-206), borrar personaje (D-207), recuperar la contraseña (D-208)
//! y el oro de la bóveda (D-210), sobre los datos reales con `datos-editados/` encima y con el
//! cliente nuevo de verdad: saludo y `PaqueteExtraCliente` por el socket.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};

use ao_game::world::{NetCmd, World};
use ao_protocol::{decode_server, ByteQueue, ClientPacket, DecodedServer, PaqueteExtra, PaqueteExtraCliente, ServerPacket};
use ao_server::config::Config;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// `Servidor/` (sin `Codigo/`) con `datos-editados/` encima (como `alineacion.rs`).
fn datos_combinados() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dst = std::env::temp_dir().join(format!("coverao-vinculos-datos-{}", std::process::id()));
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
    _reloj: Arc<AtomicU32>,
    /// Bytes recibidos por cada conexión que todavía no se miraron.
    pend: std::collections::HashMap<i32, Vec<u8>>,
}

impl Drop for Srv {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.save);
    }
}

#[derive(Default, Debug)]
struct Salida {
    msgs: Vec<String>,
    /// (consola, texto) de cada `ConsoleMsg`.
    consolas: Vec<(u8, String)>,
    extras: Vec<PaqueteExtra>,
    /// Personajes de `AddPJ` (después de un `ShowAccount`).
    pjs: Vec<String>,
    cuenta: bool,
}

impl Salida {
    fn dice(&self, t: &str) -> bool {
        self.msgs.iter().any(|m| m.contains(t))
    }
}

impl Srv {
    fn nuevo(compat: &str) -> Srv {
        static N: AtomicU32 = AtomicU32::new(0);
        let n = N.fetch_add(1, Ordering::SeqCst);
        let save = std::env::temp_dir().join(format!("coverao-vinculos-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&save);
        let toml = format!(
            "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n[compat]\nlimite_conexiones_ip = false\ncliente_sin_hogar = false\n{compat}\n",
            datos_combinados(),
            save
        );
        let cfg = Config::from_toml(&toml).unwrap();
        let mut w = ao_server::build_world(&cfg).unwrap();
        let reloj = Arc::new(AtomicU32::new(1_000_000));
        let r = reloj.clone();
        w.ticks = Box::new(move || r.load(Ordering::SeqCst));
        Srv { w, save, _reloj: reloj, pend: Default::default() }
    }

    fn drain(&mut self, conn: i32) -> Salida {
        let mut out = Salida::default();
        for i in 1..=self.w.last_user {
            self.w.flush_buffer(i);
        }
        for c in self.w.take_outbox() {
            match c {
                NetCmd::Send(k, b) => self.pend.entry(k).or_default().extend(b),
                NetCmd::Close(k) => self.w.closed(k),
            }
        }
        let b = self.pend.remove(&conn).unwrap_or_default();
        let mut i = 0;
        while i < b.len() {
            match decode_server(&b[i..]) {
                DecodedServer::Packet(p, n) => {
                    match p {
                        ServerPacket::ConsoleMsg { chat, console, .. } => {
                            out.consolas.push((console, chat.clone()));
                            out.msgs.push(chat);
                        }
                        ServerPacket::ErrorMsg { message } | ServerPacket::ShowMessageBox { message } => out.msgs.push(message),
                        ServerPacket::ShowAccount => {
                            out.cuenta = true;
                            out.pjs.clear();
                        }
                        ServerPacket::AddPJ { name_user, .. } => out.pjs.push(name_user),
                        _ => {}
                    }
                    i += n;
                }
                DecodedServer::Extra(p, n) => {
                    out.extras.push(p);
                    i += n;
                }
                otro => panic!("bytes que el cliente no entiende: {otro:?}"),
            }
        }
        out
    }

    /// Corta la conexión y saca al personaje enseguida (sin los segundos de `/SALIR`).
    fn salir(&mut self, conn: i32) {
        let ui = self.w.sock_slots[&conn];
        self.w.closed(conn);
        if self.w.users[ui as usize].flags.user_logged {
            self.w.close_user(ui);
        }
        self.drain(conn);
    }

    fn enviar(&mut self, conn: i32, p: &ClientPacket) -> Salida {
        let mut q = ByteQueue::with_capacity(usize::MAX);
        p.encode(&mut q).unwrap();
        self.w.data(conn, q.as_slice());
        self.drain(conn)
    }

    fn extra(&mut self, conn: i32, p: &PaqueteExtraCliente) -> Salida {
        self.w.data(conn, &p.bytes());
        self.drain(conn)
    }

    fn cmd(&mut self, conn: i32, texto: &str) -> Salida {
        self.extra(conn, &PaqueteExtraCliente::Comando { texto: texto.into() })
    }

    /// Personaje nuevo nivel 20 en la conexión `2 * k`, con el cliente nuevo (`nuevo`) o el viejo.
    fn pj(&mut self, k: i32, nombre: &str, nuevo: bool) -> (i32, i16) {
        let cuenta = format!("cta{k}");
        let (c1, c2) = (2 * k - 1, 2 * k);
        self.w.accept(c1, &format!("10.9.0.{c1}"));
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
        self.w.accept(c2, &format!("10.9.0.{c2}"));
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
        let u = &mut self.w.users[ui as usize];
        u.stats.elv = 20;
        self.drain(c2);
        (c2, ui)
    }

    /// Vuelve a entrar con un personaje ya creado (cuenta `ctaK`).
    fn reentrar(&mut self, k: i32, nombre: &str) -> (i32, i16) {
        let cuenta = format!("cta{k}");
        let c = 100 + k;
        self.w.accept(c, &format!("10.9.1.{k}"));
        self.drain(c);
        self.w.data(c, &ao_protocol::hola_cliente_nuevo());
        self.enviar(c, &ClientPacket::ConnectAccount { user_name: cuenta.clone(), user_password: "clave".into() });
        self.w.data(c, &{
            let mut q = ByteQueue::with_capacity(usize::MAX);
            ClientPacket::LoginExistingChar { user_name: nombre.into(), cuenta }.encode(&mut q).unwrap();
            q.as_slice().to_vec()
        });
        let ui = self.w.sock_slots[&c];
        (c, ui)
    }

    /// Un NPC activo de tipo `tipo` en el mapa del usuario; lo pone a su lado y lo selecciona.
    fn npc_al_lado(&mut self, ui: i16, tipo: i32) -> i16 {
        let n = (1..self.w.npcs.len())
            .find(|&i| self.w.npcs[i].flags.npc_active && self.w.npcs[i].npc_type == tipo)
            .unwrap_or_else(|| panic!("no hay NPC de tipo {tipo}")) as i16;
        let p = self.w.users[ui as usize].pos;
        self.w.npcs[n as usize].pos = ao_data::maps::WorldPos { map: p.map, x: p.x + 1, y: p.y };
        self.w.users[ui as usize].flags.target_npc = n;
        n
    }
}

fn compat_todo() -> &'static str {
    "amigos = true\ncasamiento = true\nborrar_personaje = true\nrecuperar_cuenta = true\noro_boveda = true\ntransferir_oro = true\ncorreo = true"
}

/// La última lista de amigos que llegó: (amigos con conectado, pedidos, pareja).
/// (amigos con su estado, pedidos pendientes, pareja).
type Lista = (Vec<(String, bool)>, Vec<String>, String);

fn lista(m: &Salida) -> Option<Lista> {
    m.extras.iter().rev().find_map(|p| match p {
        PaqueteExtra::ListaAmigos { amigos, pedidos, pareja, .. } => {
            Some((amigos.iter().map(|a| (a.nombre.clone(), a.conectado)).collect(), pedidos.clone(), pareja.clone()))
        }
        _ => None,
    })
}

fn pregunta(m: &Salida) -> Option<String> {
    m.extras.iter().find_map(|p| match p {
        PaqueteExtra::PreguntaServidor { comando, .. } => Some(comando.clone()),
        _ => None,
    })
}

#[test]
fn amigos_pedido_aviso_y_borrado() {
    let mut s = Srv::nuevo(compat_todo());
    let (ca, _) = s.pj(1, "Uno", true);
    let (cb, _) = s.pj(2, "Dos", true);
    let (cc, _) = s.pj(3, "Tres", false);
    // Pedido: el otro recibe la pregunta y el pedido en su panel.
    let m = s.cmd(ca, "ADDAMIGO Dos");
    assert!(m.dice("Le pediste a Dos que sea tu amigo"), "{m:?}");
    let m = s.drain(cb);
    assert!(m.dice("Uno quiere agregarte a su lista de amigos"), "{m:?}");
    assert_eq!(pregunta(&m).as_deref(), Some("ADDAMIGO Uno"));
    assert_eq!(lista(&m).unwrap().1, vec!["Uno".to_string()]);
    // No a uno mismo, ni a uno desconectado.
    assert!(s.cmd(ca, "ADDAMIGO uno").dice("No podés agregarte"));
    assert!(s.cmd(ca, "ADDAMIGO Nadie").dice("no está conectado"));
    // Acepta: los dos lo tienen, conectado.
    let m = s.cmd(cb, "ADDAMIGO Uno");
    assert!(m.dice("Uno ahora es tu amigo."), "{m:?}");
    assert_eq!(lista(&m).unwrap().0, vec![("Uno".to_string(), true)]);
    let m = s.drain(ca);
    assert!(m.dice("Dos aceptó tu pedido"), "{m:?}");
    assert_eq!(lista(&m).unwrap().0, vec![("Dos".to_string(), true)]);
    assert!(s.cmd(ca, "ADDAMIGO Dos").dice("ya está en tu lista"));
    // Persistente en la carpeta de guardado.
    let txt = std::fs::read_to_string(s.save.join("Amigos/UNO.txt")).unwrap();
    assert_eq!(txt.trim(), "Dos");
    // /AMIGOS dice dónde está.
    let m = s.cmd(ca, "AMIGOS");
    assert!(m.dice("Amigos (1/5): Dos (conectado,"), "{m:?}");
    // /AMSG a los amigos conectados (no a los demás).
    s.cmd(ca, "AMSG hola amigos");
    assert!(s.drain(cb).dice("[Amigos] Uno: hola amigos"));
    assert!(!s.drain(cc).dice("hola amigos"));
    // Sale y entra: aviso.
    s.salir(cb);
    let m = s.drain(ca);
    assert!(m.dice("Tu amigo Dos salió del juego."), "{m:?}");
    assert_eq!(lista(&m).unwrap().0, vec![("Dos".to_string(), false)]);
    let (cb, _) = s.reentrar(2, "Dos");
    let m = s.drain(cb);
    assert!(m.dice("Amigos conectados: Uno."), "{m:?}");
    assert_eq!(lista(&m).unwrap().0, vec![("Uno".to_string(), true)]);
    assert!(s.drain(ca).dice("Tu amigo Dos entró al juego."));
    // /DELAMIGO aunque el otro no esté: lo saca de las dos listas.
    s.salir(cb);
    s.drain(ca);
    let m = s.cmd(ca, "DELAMIGO dos");
    assert!(m.dice("Dos fue quitado de tu lista de amigos."), "{m:?}");
    assert!(lista(&m).unwrap().0.is_empty());
    assert!(!s.save.join("Amigos/DOS.txt").exists() && !s.save.join("Amigos/UNO.txt").exists());
    // El cliente viejo no recibe paquetes extra (y no puede mandar los comandos).
    let m = s.drain(cc);
    assert!(m.extras.is_empty());
}

#[test]
fn casamiento_con_sacerdote_y_divorcio() {
    let mut s = Srv::nuevo(compat_todo());
    let (ca, a) = s.pj(1, "Romeo", true);
    let (cb, b) = s.pj(2, "Julieta", true);
    s.w.users[a as usize].genero = 1;
    s.w.users[b as usize].genero = 2;
    let pa = s.w.users[a as usize].pos;
    s.w.users[b as usize].pos = ao_data::maps::WorldPos { map: pa.map, x: pa.x + 1, y: pa.y };
    // Sin sacerdote seleccionado.
    assert!(s.cmd(ca, "CASAR Julieta").dice("seleccionar al sacerdote"));
    s.npc_al_lado(a, ao_data::consts::npc_type::REVIVIDOR as i32);
    // Mismo género: no.
    s.w.users[b as usize].genero = 1;
    assert!(s.cmd(ca, "CASAR Julieta").dice("mismo género"));
    s.w.users[b as usize].genero = 2;
    // Lejos: no.
    s.w.users[b as usize].pos.x = pa.x + 5;
    assert!(s.cmd(ca, "CASAR Julieta").dice("uno al lado del otro"));
    s.w.users[b as usize].pos.x = pa.x + 1;
    // Aceptar sin propuesta: no.
    assert!(s.cmd(cb, "ACEPTO Romeo").dice("no te propuso"));
    // D-645: la amistad recién aceptada no frena la propuesta.
    s.cmd(ca, "ADDAMIGO Julieta");
    s.cmd(cb, "ADDAMIGO Romeo");
    s.drain(cb);
    s._reloj.fetch_add(10_000, Ordering::SeqCst);
    let m = s.cmd(ca, "CASAR Julieta");
    assert!(m.dice("Le propusiste casamiento a Julieta"), "{m:?}");
    let m = s.drain(cb);
    assert_eq!(pregunta(&m).as_deref(), Some("ACEPTO Romeo"));
    let m = s.cmd(cb, "ACEPTO Romeo");
    assert!(m.dice("¡Romeo y Julieta se casaron"), "{m:?}");
    assert_eq!(lista(&m).unwrap().2, "Romeo");
    assert!(s.drain(ca).dice("se casaron"));
    let txt = std::fs::read_to_string(s.save.join("Casamientos.txt")).unwrap();
    assert!(txt.contains("Julieta\tRomeo") || txt.contains("Romeo\tJulieta"), "{txt}");
    // Beneficio: no se puede atacar a la pareja.
    assert!(!s.w.puede_atacar(a, b).unwrap());
    s.w.flush_buffer(a);
    assert!(s.drain(ca).dice("No podés atacar a tu pareja."));
    // Al hacer clic se ve con quién está casado.
    let pb = s.w.users[b as usize].pos;
    // La posición se movió a mano: se registra en el mapa para que el clic la encuentre.
    s.w.tile_mut(pb.map, pb.x, pb.y).unwrap().user_index = b;
    let m = s.enviar(ca, &ClientPacket::LeftClick { x: pb.x as u8, y: pb.y as u8 });
    assert!(m.dice("<Casado con Romeo>"), "{m:?}");
    // Ya casado: no otra vez.
    assert!(s.cmd(ca, "CASAR Julieta").dice("Ya estás casado"));
    // Sobrevive a un reinicio del servidor (se lee de la carpeta de guardado).
    s.w.vinculos = Default::default();
    s.w.vinculos.parejas_cargadas = false;
    // Divorcio aunque la pareja no esté conectada.
    s.salir(cb);
    let m = s.cmd(ca, "DIVORCIO");
    assert!(m.dice("Julieta ya no es tu pareja."), "{m:?}");
    assert!(s.cmd(ca, "DIVORCIO").dice("no estás casado"));
    assert!(std::fs::read_to_string(s.save.join("Casamientos.txt")).unwrap().trim().is_empty());
}

/// Abre la cuenta `ctaK` en una conexión nueva (sin entrar con un personaje).
fn abrir_cuenta(s: &mut Srv, k: i32, conn: i32, clave: &str) -> Salida {
    s.w.accept(conn, &format!("10.9.2.{conn}"));
    s.drain(conn);
    s.w.data(conn, &ao_protocol::hola_cliente_nuevo());
    s.enviar(conn, &ClientPacket::ConnectAccount { user_name: format!("cta{k}"), user_password: clave.into() })
}

#[test]
fn borrar_personaje_desde_la_cuenta() {
    let mut s = Srv::nuevo(compat_todo());
    let (ca, _) = s.pj(1, "Borrable", true);
    let (cb, _) = s.pj(2, "Amigo", true);
    s.cmd(ca, "ADDAMIGO Amigo");
    s.cmd(cb, "ADDAMIGO Borrable");
    s.salir(ca);
    s.drain(cb);
    let m = abrir_cuenta(&mut s, 1, 300, "clave");
    assert_eq!(m.pjs, vec!["Borrable".to_string()]);
    // Sin la contraseña correcta no se borra.
    let m = s.cmd(300, "BORRARPJ Borrable|otra");
    assert!(m.dice("La contraseña de la cuenta no es correcta"), "{m:?}");
    assert!(s.save.join("Charfile/BORRABLE.chr").exists());
    // Un personaje de otra cuenta, tampoco.
    assert!(s.cmd(300, "BORRARPJ Amigo|clave").dice("no es de tu cuenta"));
    // Otro comando antes de entrar al juego corta la conexión, como un paquete desconocido.
    // D-645: cada comprobación de la contraseña frena el juego un momento: hasta tres cada diez segundos.
    s.w.vinculos.fallos_borrar.clear();
    for _ in 0..2 {
        assert!(s.cmd(300, "BORRARPJ Borrable|").msgs.len() == 1);
    }
    assert!(s.cmd(300, "BORRARPJ Borrable|clave").dice("Esperá unos segundos"));
    s._reloj.fetch_add(10_000, Ordering::SeqCst);
    let m = s.cmd(300, "BORRARPJ Borrable|clave");
    assert!(m.dice("El personaje Borrable fue borrado."), "{m:?}");
    assert!(m.cuenta && m.pjs.is_empty(), "{m:?}");
    assert!(!s.save.join("Charfile/BORRABLE.chr").exists());
    let respaldo: Vec<_> = std::fs::read_dir(s.save.join("Borrados")).unwrap().filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().to_string()).collect();
    assert!(respaldo.iter().any(|n| n.starts_with("BORRABLE-") && n.ends_with(".chr")), "{respaldo:?}");
    let cnt = std::fs::read_to_string(s.save.join("Cuentas/CTA1.cnt")).unwrap();
    assert!(cnt.contains("NumPjs=0") && !cnt.contains("Borrable"), "{cnt}");
    // Sale de la lista de su amigo.
    let m = s.drain(cb);
    assert!(lista(&m).unwrap().0.is_empty(), "{m:?}");
    assert!(s.w.amigos_de("Amigo").is_empty());
    // Antes de entrar sólo pasan estos comandos.
    let ui = s.w.sock_slots[&300];
    s.w.data(300, &PaqueteExtraCliente::Comando { texto: "GLOBAL hola".into() }.bytes());
    s.drain(300);
    assert!(s.w.users[ui as usize].conn_id != 300);
}

#[test]
fn recuperar_la_contrasena_con_la_respuesta_secreta() {
    let mut s = Srv::nuevo(compat_todo());
    let (c, _) = s.pj(1, "Olvidadizo", true);
    s.salir(c);
    let pedir = |s: &mut Srv, conn: i32, texto: &str| -> Salida {
        s.w.accept(conn, &format!("10.9.3.{}", conn % 200));
        s.drain(conn);
        s.w.data(conn, &ao_protocol::hola_cliente_nuevo());
        s.cmd(conn, texto)
    };
    // La pregunta (la cuenta se creó con la pregunta 1 y la respuesta "r").
    let m = pedir(&mut s, 400, "RECUPERAR cta1");
    assert!(m.dice("Tu pregunta secreta es: ¿Nombre de mascota?"), "{m:?}");
    let m = pedir(&mut s, 401, "RECUPERAR cta1|mal|nueva");
    assert!(m.dice("La respuesta secreta no es correcta"), "{m:?}");
    let m = pedir(&mut s, 402, "RECUPERAR nadie|r|nueva");
    assert!(m.dice("La cuenta no existe."), "{m:?}");
    let m = pedir(&mut s, 403, "RECUPERAR cta1| R |clave nueva");
    assert!(m.dice("fue restablecida con éxito"), "{m:?}");
    // Entra con la nueva, no con la vieja.
    assert!(abrir_cuenta(&mut s, 1, 404, "clave").dice("Contraseña incorrecta."));
    assert_eq!(abrir_cuenta(&mut s, 1, 405, "clave nueva").pjs, vec!["Olvidadizo".to_string()]);
    // Cinco fallos bloquean.
    for i in 0..5 {
        pedir(&mut s, 410 + i, "RECUPERAR cta1|mal|x");
    }
    assert!(pedir(&mut s, 420, "RECUPERAR cta1|r|otra").dice("Demasiados intentos"));
}

#[test]
fn oro_de_la_boveda_y_sin_las_opciones() {
    let mut s = Srv::nuevo(compat_todo());
    let (ca, a) = s.pj(1, "Ahorrista", true);
    s.w.users[a as usize].stats.gld = 1000;
    s.w.users[a as usize].stats.banco = 50;
    s.npc_al_lado(a, ao_data::consts::npc_type::BANQUERO as i32);
    let oro = |m: &Salida| m.extras.iter().rev().find_map(|p| if let PaqueteExtra::OroBanco { oro } = p { Some(*oro) } else { None });
    let m = s.enviar(ca, &ClientPacket::BankStart);
    assert_eq!(oro(&m), Some(50), "{m:?}");
    assert_eq!(oro(&s.enviar(ca, &ClientPacket::BankDepositGold { amount: 300 })), Some(350));
    assert_eq!(oro(&s.enviar(ca, &ClientPacket::BankExtractGold { amount: 100 })), Some(250));

    let mut s = Srv::nuevo("amigos = false\ncasamiento = false\nborrar_personaje = false\nrecuperar_cuenta = false\noro_boveda = false");
    let (ca, a) = s.pj(1, "Uno", true);
    for c in ["AMIGOS", "ADDAMIGO Dos", "DELAMIGO Dos", "AMSG hola", "CASAR Dos", "ACEPTO Dos", "DIVORCIO"] {
        assert!(s.cmd(ca, c).dice("no está habilitado"), "{c}");
    }
    s.npc_al_lado(a, ao_data::consts::npc_type::BANQUERO as i32);
    assert_eq!(oro(&s.enviar(ca, &ClientPacket::BankStart)), None);
    s.salir(ca);
    assert!(abrir_cuenta(&mut s, 1, 300, "clave").pjs.len() == 1);
    assert!(s.cmd(300, "BORRARPJ Uno|clave").dice("no permite borrar"));
    s.w.accept(301, "10.9.4.1");
    s.w.data(301, &ao_protocol::hola_cliente_nuevo());
    assert!(s.cmd(301, "RECUPERAR cta1|r|x").dice("escribile a un administrador"));
}

/// D-646: creando personajes, pasando su oro y borrándolos salía oro sin fin.
#[test]
fn el_oro_del_comienzo_no_se_fabrica() {
    let mut s = Srv::nuevo(compat_todo());
    s.w.opts.max_personajes_cuenta = 3;
    let (c, ui) = s.pj(1, "Primero", true);
    let todo = s.w.users[ui as usize].stats.gld;
    assert!(todo > 30_000);
    s.salir(c);
    let mut oros = Vec::new();
    for k in 0..4 {
        s.w.opts.limite_conexiones_ip = false;
        let nombre = ["Segundo", "Tercero", "Cuarto", "Quinto"][k];
        let conn = 500 + k as i32;
        abrir_cuenta(&mut s, 1, conn, "clave");
        let ui = s.w.sock_slots[&conn];
        s.w.connect_new_user(ui, nombre, "cta1", 1, 1, 3, &[0; 27], "a@example.com", 1, 18, 18, 18, 6, 10, 1).unwrap();
        s.drain(conn);
        assert!(s.w.users[ui as usize].flags.user_logged, "{nombre}");
        oros.push(s.w.users[ui as usize].stats.gld);
        s.salir(conn);
        s._reloj.fetch_add(60_000, Ordering::SeqCst);
        abrir_cuenta(&mut s, 1, conn + 100, "clave");
        assert!(s.cmd(conn + 100, &format!("BORRARPJ {nombre}|clave")).dice("fue borrado"));
        s.w.closed(conn + 100);
    }
    assert_eq!(oros, [todo, todo, 1000, 1000]);
}

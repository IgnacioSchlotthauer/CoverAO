//! Cuentas seguras (D-544): nadie entra con el personaje de otro sin la contraseña de su cuenta,
//! y lo que un cliente manda no puede escribir en el archivo de una cuenta otra cosa que su dato.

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
        let dst = std::env::temp_dir().join(format!("coverao-cuentas-datos-{}", std::process::id()));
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
        let save = std::env::temp_dir().join(format!("coverao-cuentas-{}-{n}", std::process::id()));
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

}

/// Crea la cuenta `cuenta` (clave `clave`) con `mail`.
fn crear(s: &mut Srv, conn: i32, cuenta: &str, clave: &str, mail: &str) {
    s.w.accept(conn, &format!("10.8.0.{conn}"));
    s.drain(conn);
    s.enviar(
        conn,
        &ClientPacket::CreateNewAccount {
            user_name: cuenta.into(),
            user_password: clave.into(),
            user_email: mail.into(),
            user_answer: "r".into(),
            user_question: 1,
        },
    );
}

fn entrar(s: &mut Srv, conn: i32, cuenta: &str, clave: &str) -> Salida {
    s.w.accept(conn, &format!("10.8.0.{conn}"));
    s.drain(conn);
    s.enviar(conn, &ClientPacket::ConnectAccount { user_name: cuenta.into(), user_password: clave.into() })
}

fn nuevo_pj(nombre: &str, cuenta: &str) -> ClientPacket {
    ClientPacket::LoginNewChar {
        user_name: nombre.into(),
        account: cuenta.into(),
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
    }
}

fn existente(nombre: &str, cuenta: &str) -> ClientPacket {
    ClientPacket::LoginExistingChar { user_name: nombre.into(), cuenta: cuenta.into() }
}

/// ¿Hay un personaje jugando por esa conexión?
fn jugando(s: &Srv, conn: i32) -> bool {
    s.w.sock_slots.get(&conn).is_some_and(|&ui| s.w.users[ui as usize].flags.user_logged)
}

/// La cuenta VICTIMA con el personaje Tesoro, que ya no está conectado.
fn victima(s: &mut Srv) {
    crear(s, 1, "victima", "secreta", "v@example.com");
    entrar(s, 2, "victima", "secreta");
    s.enviar(2, &nuevo_pj("Tesoro", "victima"));
    assert!(jugando(s, 2));
    s.salir(2);
}

#[test]
fn sin_la_contrasena_no_se_entra_con_el_personaje_de_otro() {
    let mut s = Srv::nuevo("");
    victima(&mut s);
    // Directo, sin abrir ninguna cuenta (R-024: en el VB6 alcanza con el nombre).
    s.w.accept(10, "10.8.0.10");
    s.drain(10);
    let m = s.enviar(10, &existente("Tesoro", "victima"));
    assert!(!jugando(&s, 10), "{m:?}");
    // Con una cuenta propia abierta y nombrando la ajena.
    crear(&mut s, 11, "ladron", "x1", "l@example.com");
    entrar(&mut s, 12, "ladron", "x1");
    let m = s.enviar(12, &existente("Tesoro", "victima"));
    assert!(!jugando(&s, 12), "{m:?}");
    // Un personaje nuevo dentro de la cuenta ajena, tampoco.
    s.w.accept(13, "10.8.0.13");
    s.drain(13);
    s.enviar(13, &nuevo_pj("Intruso", "victima"));
    assert!(!jugando(&s, 13));
    assert!(!s.save.join("Charfile/INTRUSO.chr").exists());
    // La contraseña maestra del VB6 no abre nada.
    assert!(entrar(&mut s, 14, "victima", "ISNOTHING123456789").dice("Contraseña incorrecta."));
    // El dueño sí.
    let m = entrar(&mut s, 15, "victima", "secreta");
    assert_eq!(m.pjs, ["Tesoro"]);
    s.enviar(15, &existente("Tesoro", "victima"));
    assert!(jugando(&s, 15));
}

#[test]
fn los_nombres_raros_no_abren_la_cuenta() {
    let mut s = Srv::nuevo("");
    victima(&mut s);
    for (i, n) in ["./VICTIMA", "../Cuentas/VICTIMA", ".//VICTIMA", "", " ", "x/../VICTIMA"].iter().enumerate() {
        let c = 20 + i as i32;
        let m = entrar(&mut s, c, n, "");
        assert!(!m.cuenta && m.pjs.is_empty(), "{n:?}: {m:?}");
        s.enviar(c, &existente("Tesoro", n));
        assert!(!jugando(&s, c), "{n:?}");
    }
    // Una cuenta guardada sin contraseña no se abre con la contraseña vacía.
    std::fs::write(s.save.join("Cuentas/ROTA.cnt"), "[ROTA]\r\nPassword=\r\n[PJS]\r\nNumPjs=1\r\nPJ1=Tesoro\r\n").unwrap();
    let m = entrar(&mut s, 40, "rota", "");
    assert!(!m.cuenta, "{m:?}");
    // Ni se crean cuentas fuera de su carpeta.
    crear(&mut s, 41, "../Charfile/X", "a", "m");
    assert!(!s.save.join("Charfile/X.cnt").exists());
}

/// D-546: `Servidor/Cuentas/` se copia al arrancar por primera vez, y `Eter` es Dios en `Server.ini`.
#[test]
fn las_cuentas_de_ejemplo_no_entran_con_su_contrasena_publica() {
    // `seed_save_dir` copia archivos; los de esta prueba son enlaces, así que se copia a mano.
    let sembrar = |s: &Srv| {
        std::fs::copy(raiz().join("Servidor/Cuentas/ETER.cnt"), s.save.join("Cuentas/ETER.cnt")).unwrap();
    };
    let publica = |s: &Srv, clave: &str| vb6compat::ini::get_var(&s.w.paths.data_account("ETER"), "ETER", clave);
    let mut s = Srv::nuevo("");
    sembrar(&s);
    let (clave, respuesta) = (publica(&s, "Password"), publica(&s, "Respuesta"));
    assert!(!clave.is_empty());
    let m = entrar(&mut s, 1, "eter", &clave);
    assert!(m.dice("su contraseña es pública") && !m.cuenta, "{m:?}");
    // Tampoco recuperándola con la respuesta secreta, que también es pública.
    s.w.accept(2, "10.8.0.2");
    s.w.data(2, &ao_protocol::hola_cliente_nuevo());
    s.w.data(2, &PaqueteExtraCliente::Comando { texto: format!("RECUPERAR eter|{respuesta}|nueva") }.bytes());
    assert!(s.drain(2).dice("su contraseña es pública"));
    assert!(entrar(&mut s, 3, "eter", "nueva").dice("Contraseña incorrecta."));
    // Si el dueño le puso otra contraseña, es una cuenta como cualquiera.
    let cnt = s.save.join("Cuentas/ETER.cnt");
    vb6compat::ini::write_var(&cnt, "ETER", "Password", Some("sólo mía")).unwrap();
    assert!(entrar(&mut s, 4, "eter", "sólo mía").cuenta);
    // Con la opción, como el VB6 (para probar en casa).
    let mut s = Srv::nuevo("cuentas_de_ejemplo = true");
    sembrar(&s);
    assert!(entrar(&mut s, 1, "eter", &clave).cuenta);
}

#[test]
fn el_servidor_no_deja_pasar_de_diez_personajes() {
    let mut s = Srv::nuevo("");
    crear(&mut s, 1, "muchos", "x", "m@example.com");
    let cnt = s.save.join("Cuentas/MUCHOS.cnt");
    let lleno: String = (1..=10).map(|i| format!("PJ{i}=Relleno{i}\r\n")).collect();
    std::fs::write(&cnt, format!("[MUCHOS]\r\nPassword=x\r\n[PJS]\r\nNumPjs=10\r\n{lleno}")).unwrap();
    entrar(&mut s, 2, "muchos", "x");
    let m = s.enviar(2, &nuevo_pj("Once", "muchos"));
    assert!(m.dice("Ya tenés 10 personajes"), "{m:?}");
    assert!(!jugando(&s, 2) && !s.save.join("Charfile/ONCE.chr").exists());
    // Con un lugar libre, sí.
    let nueve: String = (1..=9).map(|i| format!("PJ{i}=Relleno{i}\r\n")).collect();
    std::fs::write(&cnt, format!("[MUCHOS]\r\nPassword=x\r\n[PJS]\r\nNumPjs=9\r\n{nueve}")).unwrap();
    s.enviar(2, &nuevo_pj("Once", "muchos"));
    assert!(jugando(&s, 2));
}

#[test]
fn los_saltos_de_linea_no_escriben_otra_cosa_en_la_cuenta() {
    let mut s = Srv::nuevo("");
    victima(&mut s);
    let truco = "l@example.com\r\n[PJS]\r\nNumPjs=1\r\nPJ1=Tesoro";
    crear(&mut s, 30, "ladron", "x1", truco);
    let m = entrar(&mut s, 31, "ladron", "x1");
    assert!(m.pjs.is_empty(), "{m:?}");
    s.enviar(31, &existente("Tesoro", "ladron"));
    assert!(!jugando(&s, 31));
}

//! Cuentas seguras (D-544 a D-548): nadie entra con el personaje de otro sin la contraseña de su cuenta,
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
    reloj: Arc<AtomicU32>,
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
        Srv { w, save, reloj, pend: Default::default() }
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
fn crear(s: &mut Srv, conn: i32, cuenta: &str, clave: &str, mail: &str) -> Salida {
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
    )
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
    crear(&mut s, 11, "ladron", "ladrona", "l@example.com");
    entrar(&mut s, 12, "ladron", "ladrona");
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
    crear(&mut s, 41, "../Charfile/X", "abcdef", "m");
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
    crear(&mut s, 1, "muchos", "todos", "m@example.com");
    let cnt = s.save.join("Cuentas/MUCHOS.cnt");
    let lleno: String = (1..=10).map(|i| format!("PJ{i}=Relleno{i}\r\n")).collect();
    std::fs::write(&cnt, format!("[MUCHOS]\r\nPassword=todos\r\n[PJS]\r\nNumPjs=10\r\n{lleno}")).unwrap();
    entrar(&mut s, 2, "muchos", "todos");
    let m = s.enviar(2, &nuevo_pj("Once", "muchos"));
    assert!(m.dice("Ya tenés 10 personajes"), "{m:?}");
    assert!(!jugando(&s, 2) && !s.save.join("Charfile/ONCE.chr").exists());
    // Con un lugar libre, sí.
    let nueve: String = (1..=9).map(|i| format!("PJ{i}=Relleno{i}\r\n")).collect();
    std::fs::write(&cnt, format!("[MUCHOS]\r\nPassword=todos\r\n[PJS]\r\nNumPjs=9\r\n{nueve}")).unwrap();
    s.enviar(2, &nuevo_pj("Once", "muchos"));
    assert!(jugando(&s, 2));
}

#[test]
fn los_saltos_de_linea_no_escriben_otra_cosa_en_la_cuenta() {
    let mut s = Srv::nuevo("");
    victima(&mut s);
    let truco = "l@example.com\r\n[PJS]\r\nNumPjs=1\r\nPJ1=Tesoro";
    crear(&mut s, 30, "ladron", "ladrona", truco);
    let m = entrar(&mut s, 31, "ladron", "ladrona");
    assert!(m.pjs.is_empty(), "{m:?}");
    s.enviar(31, &existente("Tesoro", "ladron"));
    assert!(!jugando(&s, 31));
}

/// `Password` guardada de una cuenta.
fn guardada(s: &Srv, cuenta: &str) -> String {
    let c = cuenta.to_uppercase();
    vb6compat::ini::get_var(&s.save.join(format!("Cuentas/{c}.cnt")), &c, "Password")
}

/// Deja pasar `seg` segundos de reloj.
fn esperar(s: &Srv, seg: u32) {
    s.reloj.fetch_add(seg * 1000, Ordering::SeqCst);
}

/// Una cuenta como la escribía el VB6.
fn cuenta_vieja(s: &Srv, cuenta: &str, clave: &str) -> PathBuf {
    let p = s.save.join(format!("Cuentas/{cuenta}.cnt"));
    std::fs::write(&p, format!("[{cuenta}]\r\nPassword={clave}\r\nMail=a@example.com\r\nBan=0\r\nPregunta=1\r\nRespuesta=Mi Perro\r\n[PJS]\r\nNumPjs=1\r\nPJ1=Alguien\r\n")).unwrap();
    p
}

#[test]
fn las_contrasenas_se_guardan_con_hash() {
    let mut s = Srv::nuevo("");
    crear(&mut s, 1, "nueva", "Secreta1", "n@example.com");
    let texto = std::fs::read_to_string(s.save.join("Cuentas/NUEVA.cnt")).unwrap();
    assert!(!texto.contains("Secreta1") && !texto.contains("Respuesta=r\r"), "{texto}");
    assert!(ao_data::claves::es_hash(&guardada(&s, "nueva")));
    assert!(entrar(&mut s, 2, "nueva", "Secreta1").cuenta);
    assert!(entrar(&mut s, 3, "nueva", "secreta1").dice("Contraseña incorrecta."));
    // Con el hash en la mano no se entra.
    let h = guardada(&s, "nueva");
    assert!(entrar(&mut s, 4, "nueva", &h).dice("Contraseña incorrecta."));
    // Sin contraseña no se crea.
    crear(&mut s, 5, "vacia", "", "n@example.com");
    assert!(!s.save.join("Cuentas/VACIA.cnt").exists());
}

#[test]
fn las_cuentas_viejas_se_convierten() {
    let mut s = Srv::nuevo("recuperar_cuenta = true");
    let p = cuenta_vieja(&s, "VIEJA", "clave1");
    // Con una contraseña equivocada no se toca.
    assert!(entrar(&mut s, 1, "vieja", "otra").dice("Contraseña incorrecta."));
    assert_eq!(guardada(&s, "vieja"), "clave1");
    // Al entrar, sí, y se sigue entrando con la misma. Lo demás queda igual.
    for c in [2, 3] {
        assert!(entrar(&mut s, c, "vieja", "clave1").cuenta);
    }
    let t = std::fs::read_to_string(&p).unwrap();
    assert!(!t.contains("clave1") && !t.contains("Mi Perro") && t.contains("Mail=a@example.com") && t.contains("PJ1=Alguien"), "{t}");
    // Y se recupera con la misma respuesta.
    s.w.accept(4, "10.8.0.4");
    s.w.data(4, &ao_protocol::hola_cliente_nuevo());
    s.w.data(4, &PaqueteExtraCliente::Comando { texto: "RECUPERAR vieja|mi perro|clave2".into() }.bytes());
    assert!(s.drain(4).dice("fue restablecida con éxito"));
    assert!(entrar(&mut s, 5, "vieja", "clave2").cuenta);
    // Las de los que no vuelven se convierten solas, pero recién a los 10 minutos.
    cuenta_vieja(&s, "DORMIDA", "clave3");
    let n = std::fs::read_dir(s.save.join("Cuentas")).unwrap().count() as u32;
    for _ in 0..599 {
        s.w.claves_segundo();
    }
    assert_eq!(guardada(&s, "dormida"), "clave3");
    for _ in 0..=n {
        s.w.claves_segundo();
    }
    assert!(ao_data::claves::verificar(&guardada(&s, "dormida"), "clave3") && ao_data::claves::es_hash(&guardada(&s, "dormida")));
    assert!(entrar(&mut s, 6, "dormida", "clave3").cuenta);
    // Con la opción apagada quedan como en el VB6, y las que ya tienen hash se siguen abriendo.
    s.w.opts.claves_con_hash = false;
    cuenta_vieja(&s, "TEXTO", "clave4");
    assert!(entrar(&mut s, 7, "texto", "clave4").cuenta && entrar(&mut s, 8, "vieja", "clave2").cuenta);
    assert_eq!(guardada(&s, "texto"), "clave4");
}

/// Prueba una contraseña con el cliente nuevo desde `ip`.
fn probar(s: &mut Srv, conn: i32, ip: &str, cuenta: &str, clave: &str) -> Salida {
    s.w.accept(conn, ip);
    s.drain(conn);
    s.w.data(conn, &ao_protocol::hola_cliente_nuevo());
    s.enviar(conn, &ClientPacket::ConnectAccount { user_name: cuenta.into(), user_password: clave.into() })
}

#[test]
fn despues_de_varios_intentos_hay_que_esperar() {
    let mut s = Srv::nuevo("");
    crear(&mut s, 1, "ana", "buena", "a@example.com");
    crear(&mut s, 2, "beto", "buena", "b@example.com");
    let duena = "10.8.1.1";
    assert!(probar(&mut s, 3, duena, "ana", "buena").cuenta);
    for i in 0..5 {
        assert!(probar(&mut s, 10 + i, "66.0.0.1", "ana", "mala").dice("Contraseña incorrecta."));
    }
    // Bloqueado: ni la buena entra, y no cuenta como otro fallo.
    let m = probar(&mut s, 20, "66.0.0.1", "ana", "buena");
    assert!(m.dice("Esperá 15 segundos") && !m.cuenta, "{m:?}");
    // A la dueña no la frena, y se entera.
    let m = probar(&mut s, 21, duena, "ana", "buena");
    assert!(m.cuenta && m.dice("hubo 5 intentos"), "{m:?}");
    // El aviso sale una vez.
    let m = probar(&mut s, 22, duena, "ana", "buena");
    assert!(m.cuenta && m.msgs.is_empty(), "{m:?}");
    // Pasada la espera puede probar otra vez; si falla, la próxima es más larga.
    esperar(&s, 16);
    assert!(probar(&mut s, 23, "66.0.0.1", "ana", "mala").dice("Contraseña incorrecta."));
    assert!(probar(&mut s, 24, "66.0.0.1", "ana", "mala").dice("Esperá 30 segundos"));
    esperar(&s, 3600);
    assert!(probar(&mut s, 25, "66.0.0.1", "ana", "mala").dice("Contraseña incorrecta."));
    // Una IP que prueba con muchas cuentas también espera.
    for i in 0..10 {
        let quien = if i % 2 == 0 { "ana" } else { "beto" };
        let m = probar(&mut s, 30 + i, "66.0.0.2", quien, "mala");
        assert!(m.dice("Contraseña incorrecta.") || m.dice("Esperá"), "{m:?}");
    }
    let m = probar(&mut s, 41, "66.0.0.2", "beto", "buena");
    assert!(m.dice("Demasiados intentos"), "{m:?}");
}

#[test]
fn muchas_ip_contra_una_cuenta_no_dejan_afuera_a_la_duena() {
    let mut s = Srv::nuevo("");
    crear(&mut s, 1, "ana", "buena", "a@example.com");
    assert!(probar(&mut s, 2, "10.8.1.1", "ana", "buena").cuenta);
    for i in 0..30 {
        assert!(probar(&mut s, 10 + i, &format!("66.1.0.{i}"), "ana", "mala").dice("Contraseña incorrecta."));
    }
    // Una IP nueva ya no puede ni probar; la de la dueña sí.
    assert!(probar(&mut s, 50, "66.1.1.1", "ana", "mala").dice("Demasiados intentos"));
    assert!(probar(&mut s, 51, "10.8.1.1", "ana", "buena").dice("hubo 30 intentos"));
    // Los errores de la dueña no le avisan a ella misma.
    for i in 0..4 {
        probar(&mut s, 60 + i, "10.8.1.1", "ana", "uy");
    }
    let m = probar(&mut s, 70, "10.8.1.1", "ana", "buena");
    assert!(m.cuenta && m.msgs.is_empty(), "{m:?}");
}

/// Con el hilo, la conexión espera y lo que mandó pegado se atiende después.
#[test]
fn en_el_hilo_lo_que_sigue_espera_el_resultado() {
    let mut s = Srv::nuevo("");
    victima(&mut s);
    s.w.claves_en_hilo();
    let terminar = |s: &mut Srv, conn: i32| {
        let mut m = Salida::default();
        for _ in 0..400 {
            s.w.claves_juego();
            let x = s.drain(conn);
            m.msgs.extend(x.msgs);
            m.pjs.extend(x.pjs);
            m.cuenta |= x.cuenta;
            if m.cuenta || !m.msgs.is_empty() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        m
    };
    let pegado = |clave: &str| {
        let mut q = ByteQueue::with_capacity(usize::MAX);
        ClientPacket::ConnectAccount { user_name: "victima".into(), user_password: clave.into() }.encode(&mut q).unwrap();
        existente("Tesoro", "victima").encode(&mut q).unwrap();
        q.as_slice().to_vec()
    };
    // Contraseña mala: el pedido de entrar con el personaje, que venía atrás, no se atiende.
    s.w.accept(10, "10.8.0.10");
    s.w.data(10, &pegado("mala"));
    assert!(!jugando(&s, 10) && !s.drain(10).cuenta);
    assert!(terminar(&mut s, 10).dice("Contraseña incorrecta."));
    assert!(!jugando(&s, 10));
    // Buena: entra.
    s.w.accept(11, "10.8.0.11");
    s.w.data(11, &pegado("secreta"));
    assert!(!jugando(&s, 11));
    assert!(terminar(&mut s, 11).cuenta && jugando(&s, 11));
    s.salir(11);
    // Se va antes del resultado y otro ocupa su lugar: no hereda la cuenta.
    s.w.accept(12, "10.8.0.12");
    s.w.data(12, &pegado("secreta"));
    s.w.closed(12);
    s.w.accept(13, "10.8.0.13");
    std::thread::sleep(std::time::Duration::from_millis(300));
    s.w.claves_juego();
    assert!(!s.drain(13).cuenta && !jugando(&s, 13));
}

/// D-549: con el cliente nuevo la contraseña viaja en un sobre que sólo abre este servidor.
#[test]
fn la_contrasena_del_cliente_nuevo_viaja_cifrada() {
    use ao_protocol::sellado::{sellar, Clave, Reto};
    let mut s = Srv::nuevo("recuperar_cuenta = true");
    victima(&mut s);
    // Saluda y recibe la clave y el reto; con la versión anterior, no.
    fn saludar(s: &mut Srv, conn: i32, version: u8) -> Option<(Clave, Reto)> {
        s.w.accept(conn, &format!("10.9.0.{conn}"));
        s.drain(conn);
        s.w.data(conn, &[ao_protocol::ID_HOLA_CLIENTE_NUEVO, version]);
        s.drain(conn).extras.iter().find_map(|p| match p {
            PaqueteExtra::ClaveServidor { publica, reto } => Some((*publica, *reto)),
            _ => None,
        })
    }
    fn mandar(s: &mut Srv, conn: i32, k: &(Clave, Reto), carta: &[u8]) -> Salida {
        let sobre = sellar(&k.0, &k.1, carta).unwrap();
        s.w.data(conn, &PaqueteExtraCliente::Sellado { sobre }.bytes());
        s.drain(conn)
    }
    let entrar = |clave: &str| ao_protocol::encode_client(&[ClientPacket::ConnectAccount { user_name: "victima".into(), user_password: clave.into() }]).unwrap();
    assert!(saludar(&mut s, 10, 27).is_none());
    let k = saludar(&mut s, 11, 28).unwrap();
    let otro = saludar(&mut s, 12, 28).unwrap();
    assert!(k.0 == otro.0 && k.1 != otro.1);
    assert!(mandar(&mut s, 11, &k, &entrar("mala")).dice("Contraseña incorrecta."));
    let k = saludar(&mut s, 13, 28).unwrap();
    assert!(mandar(&mut s, 13, &k, &entrar("secreta")).cuenta);
    // El sobre de otra conexión no vale: se corta.
    assert!(!mandar(&mut s, 12, &k, &entrar("secreta")).cuenta);
    assert!(!s.w.users.iter().any(|u| u.conn_id == 12));
    // Adentro sólo va lo que lleva una contraseña: ni entrar con un personaje ni otro sobre.
    let k = saludar(&mut s, 14, 28).unwrap();
    mandar(&mut s, 14, &k, &ao_protocol::encode_client(&[existente("Tesoro", "victima")]).unwrap());
    assert!(!jugando(&s, 14) && !s.w.users.iter().any(|u| u.conn_id == 14));
    let k = saludar(&mut s, 15, 28).unwrap();
    let anidado = PaqueteExtraCliente::Sellado { sobre: sellar(&k.0, &k.1, &entrar("secreta")).unwrap() }.bytes();
    assert!(!mandar(&mut s, 15, &k, &anidado).cuenta);
    // Recuperar también.
    let k = saludar(&mut s, 16, 28).unwrap();
    let c = PaqueteExtraCliente::Comando { texto: "RECUPERAR victima|r|nueva99".into() }.bytes();
    assert!(mandar(&mut s, 16, &k, &c).dice("fue restablecida con éxito"));
    // Y la clave sigue siendo la misma al reiniciar.
    let publica = ao_protocol::sellado::publica(&s.w.clave_servidor.unwrap());
    assert_eq!(ao_server::clave_servidor::cargar(&s.save).map(|k| ao_protocol::sellado::publica(&k)), Some(publica));
}

/// D-555: crear una cuenta con el nombre de otra que ya existe no puede terminar adentro de la otra.
#[test]
fn crear_una_cuenta_que_ya_existe_lo_dice() {
    let mut s = Srv::nuevo("");
    victima(&mut s);
    let antes = std::fs::read(s.save.join("Cuentas/VICTIMA.cnt")).unwrap();
    // La misma contraseña que la dueña, como le pasó a un jugador: el nombre está ocupado igual.
    for (c, nombre) in [(20, "victima"), (21, " Victima "), (22, "VICTIMA")] {
        let m = crear(&mut s, c, nombre, "secreta", "otro@example.com");
        assert!(m.dice("Ya existe una cuenta con ese nombre. Elegí otro."), "{nombre:?}: {m:?}");
        assert!(!m.cuenta && m.pjs.is_empty(), "{nombre:?}: {m:?}");
        assert!(!s.w.sock_slots.contains_key(&c), "{nombre:?}: sigue conectado");
    }
    assert_eq!(std::fs::read(s.save.join("Cuentas/VICTIMA.cnt")).unwrap(), antes);
    // Una nueva nace vacía.
    assert!(crear(&mut s, 23, "nueva", "otra clave", "n@example.com").dice("La cuenta ha sido creada con exito."));
    let m = entrar(&mut s, 24, "nueva", "otra clave");
    assert!(m.cuenta && m.pjs.is_empty(), "{m:?}");
    // Queda anotado quién creó cada una, y quién quiso crear una que ya estaba.
    let log = std::fs::read(s.save.join("logs/Cuentas.log")).unwrap();
    let log: String = log.iter().map(|&b| b as char).collect();
    assert!(log.contains("creó la cuenta VICTIMA desde 10.8.0.1"), "{log}");
    assert!(log.contains("quiso crear la cuenta VICTIMA, que ya existe, desde 10.8.0.20"), "{log}");
    assert!(log.contains("creó la cuenta NUEVA desde 10.8.0.23"), "{log}");
    assert!(!log.contains("clave") && !log.contains("example.com"), "{log}");
}

/// D-555: con la contraseña igual al nombre, o de tres letras, entra cualquiera que pruebe.
#[test]
fn las_contrasenas_faciles_no_sirven_para_una_cuenta_nueva() {
    let mut s = Srv::nuevo("");
    for (i, (nombre, clave)) in [("pepito", "pepito"), ("pepito", "PEPITO"), ("pepito", "asd"), ("pepito", "1234")].iter().enumerate() {
        let m = crear(&mut s, 30 + i as i32, nombre, clave, "p@example.com");
        assert!(m.dice("La contraseña tiene que tener al menos 5 caracteres y no puede ser igual al nombre de la cuenta."), "{clave}: {m:?}");
        assert!(!s.save.join("Cuentas/PEPITO.cnt").exists(), "{clave}");
    }
    assert!(crear(&mut s, 40, "pepito", "12 de octubre", "p@example.com").dice("creada con exito"));
}

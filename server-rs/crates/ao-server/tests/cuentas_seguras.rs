//! Cuentas seguras (D-544 a D-548): nadie entra con el personaje de otro sin la contraseña de su cuenta,
//! y lo que un cliente manda no puede escribir en el archivo de una cuenta otra cosa que su dato.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};

use ao_game::world::{NetCmd, World};
use ao_protocol::{decode_server, ByteQueue, ClientPacket, DecodedServer, PaqueteExtra, PaqueteExtraCliente, ServerPacket};
use ao_server::config::Config;
use serde_json::{json, Value};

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

/// D-645: "Tesoro " era otro archivo, pero en la cuenta se leía sin el espacio y daba acceso a Tesoro.
#[test]
fn un_espacio_en_el_nombre_no_roba_un_personaje() {
    let mut s = Srv::nuevo("");
    victima(&mut s);
    crear(&mut s, 11, "ladron", "ladrona", "l@example.com");
    let cnt = s.save.join("Cuentas/LADRON.cnt");
    for (i, n) in ["Tesoro ", " Tesoro", "Te  soro", "Tesoro\u{ff}"].iter().enumerate() {
        let c = 12 + i as i32;
        entrar(&mut s, c, "ladron", "ladrona");
        assert!(s.enviar(c, &nuevo_pj(n, "ladron")).dice("Nombre invalido."), "{n:?}");
        s.w.closed(c);
        s.drain(c);
        entrar(&mut s, c, "ladron", "ladrona");
        s.enviar(c, &existente("Tesoro", "ladron"));
        assert!(!jugando(&s, c), "{n:?}");
        s.w.closed(c);
        s.drain(c);
    }
    assert_eq!(std::fs::read_dir(s.save.join("Charfile")).unwrap().count(), 1);
    // Uno creado antes del arreglo se saca al prender el servidor; los demás de la cuenta siguen.
    entrar(&mut s, 20, "ladron", "ladrona");
    s.enviar(20, &nuevo_pj("Honesto", "ladron"));
    s.salir(20);
    let t = std::fs::read_to_string(&cnt).unwrap();
    let t = t.replace("NumPjs=1", "NumPjs=2").replace("PJ1=Honesto", "PJ1=Tesoro \r\nPJ2=Honesto");
    std::fs::write(&cnt, t).unwrap();
    std::fs::write(s.save.join("Charfile/TESORO .chr"), "[INIT]\r\n").unwrap();
    let hizo = s.w.sacar_nombres_mal_armados();
    assert!(hizo.len() == 3 && hizo.iter().any(|h| h.contains("TESORO está en las cuentas LADRON y VICTIMA")), "{hizo:?}");
    assert_eq!(entrar(&mut s, 22, "ladron", "ladrona").pjs, ["Honesto"]);
    assert!(s.save.join("Charfile/TESORO.chr").is_file() && !s.save.join("Charfile/TESORO .chr").exists());
    assert!(s.w.sacar_nombres_mal_armados().is_empty());
}

/// D-645: una sola IP no llena el servidor, y sin entrar a una cuenta no se queda para siempre.
#[test]
fn una_ip_no_ocupa_todos_los_lugares() {
    let mut s = Srv::nuevo("");
    victima(&mut s);
    s.w.opts.limite_conexiones_ip = true;
    let mut entraron = 0;
    for i in 0..15 {
        esperar(&s, 2);
        entraron += s.w.accept(100 + i, "203.0.113.7") as i32;
    }
    assert_eq!(entraron, ao_game::world::CONEXIONES_SIN_JUGAR as i32);
    // Otra IP entra, y el que juega no cuenta.
    esperar(&s, 2);
    assert!(s.w.accept(200, "203.0.113.8"));
    let ui = s.w.sock_slots[&100];
    s.w.users[ui as usize].flags.user_logged = true;
    esperar(&s, 2);
    assert!(s.w.accept(201, "203.0.113.7"));
    s.w.users[ui as usize].flags.user_logged = false;
    // El que salió con `/SALIR` y sigue en su cuenta cuenta igual: la IP es de la conexión.
    let mut s = Srv::nuevo("");
    victima(&mut s);
    entrar(&mut s, 5, "victima", "secreta");
    s.enviar(5, &existente("Tesoro", "victima"));
    let ui = s.w.sock_slots[&5];
    s.w.close_user(ui);
    assert_eq!((jugando(&s, 5), s.w.users[ui as usize].ip.as_str()), (false, "10.8.0.5"));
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

/// D-613: los permisos de GM van por nombre. El de la lista que todavía no existe no lo crea cualquiera, y la
/// lista es la que se despliega aunque el servidor tenga una copia vieja de `Server.ini`.
/// P-329: el arma, el casco y el escudo viajan en un byte, y los dibujos de las skins pasan de 255: ese
/// personaje faltaba en la lista.
#[test]
fn el_que_lleva_skins_esta_en_la_lista() {
    let mut s = Srv::nuevo("cuenta_diferida_al_salir = false");
    crear(&mut s, 1, "Flor", "clave1234", "flor@example.com");
    entrar(&mut s, 2, "Flor", "clave1234");
    s.enviar(2, &nuevo_pj("Primero", "Flor"));
    let ui = s.w.sock_slots[&2] as usize;
    let ch = &mut s.w.users[ui].ch;
    (ch.weapon_anim, ch.casco_anim, ch.shield_anim) = (1500, 1010, 1011);
    let mut o = s.enviar(2, &ClientPacket::Quit);
    while !o.cuenta {
        esperar(&s, 1);
        s.w.pasar_segundo();
        o = s.drain(2);
    }
    assert_eq!(o.pjs, ["Primero"]);
}

/// D-653: el que se va paralizado vuelve con lo que le faltaba. En el VB6 empezaba de nuevo.
#[test]
fn la_paralisis_sigue_donde_estaba_al_volver() {
    let mut s = Srv::nuevo("");
    crear(&mut s, 1, "Flor", "clave1234", "flor@example.com");
    for (conn, inmovilizado, falta) in [(2, 1, 100i16), (3, 0, 40)] {
        entrar(&mut s, conn, "Flor", "clave1234");
        let o = s.enviar(conn, &if conn == 2 { nuevo_pj("Primero", "Flor") } else { existente("Primero", "Flor") });
        assert!(jugando(&s, conn), "{:?}", o.msgs);
        let ui = s.w.sock_slots[&conn] as usize;
        let u = &mut s.w.users[ui];
        (u.flags.paralizado, u.flags.inmovilizado, u.counters.paralisis) = (1, inmovilizado, falta);
        s.salir(conn);
        entrar(&mut s, conn + 10, "Flor", "clave1234");
        s.enviar(conn + 10, &existente("Primero", "Flor"));
        let u = &s.w.users[s.w.sock_slots[&(conn + 10)] as usize];
        assert_eq!((u.flags.paralizado, u.flags.inmovilizado, u.counters.paralisis), (1, inmovilizado, falta));
        s.salir(conn + 10);
    }
}

/// P-329: con cualquier clase, raza y sexo.
#[test]
fn todos_los_que_nacen_estan_en_la_lista() {
    let mut s = Srv::nuevo("max_personajes_cuenta = 0");
    crear(&mut s, 1, "Flor", "clave1234", "flor@example.com");
    entrar(&mut s, 2, "Flor", "clave1234");
    let mut n = 0u8;
    for clase in 1..=18u8 {
        for raza in 1..=6u8 {
            let nombre = format!("Pj {}{}", (b'a' + n / 26) as char, (b'a' + n % 26) as char);
            n += 1;
            let ClientPacket::LoginNewChar { skills, homeland, fuerza, agilidad, carisma, constitucion, inteligencia, cabeza, .. } = nuevo_pj("", "") else {
                unreachable!()
            };
            let p = ClientPacket::LoginNewChar {
                user_name: nombre.clone(),
                account: "Flor".into(),
                race: raza,
                gender: 1 + n % 2,
                class: clase,
                skills,
                homeland,
                fuerza,
                agilidad,
                carisma,
                constitucion,
                inteligencia,
                cabeza,
            };
            let o = s.enviar(2, &p);
            assert!(jugando(&s, 2), "{clase} {raza}: {:?}", o.msgs);
            let mut o = s.enviar(2, &ClientPacket::Quit);
            while !o.cuenta {
                esperar(&s, 1);
                s.w.pasar_segundo();
                o = s.drain(2);
            }
            assert!(o.pjs.contains(&nombre), "falta el de clase {clase} y raza {raza}");
            assert_eq!(o.pjs.len(), n as usize);
        }
    }
}

/// P-329: al volver a la cuenta con uno recién creado, está en la lista.
#[test]
fn el_personaje_recien_creado_esta_en_la_lista() {
    // El cliente manda el nombre de la cuenta como se escribió al entrar.
    for (diferida, cuenta) in [(true, "Flor"), (false, "flor"), (true, "Flor ")] {
        let mut s = Srv::nuevo(&format!("cuenta_diferida_al_salir = {diferida}"));
        crear(&mut s, 1, "Flor", "clave1234", "flor@example.com");
        entrar(&mut s, 2, cuenta, "clave1234");
        for (n, nombre) in ["Primero", "Segundo", "Tercero"].into_iter().enumerate() {
            let o = s.enviar(2, &nuevo_pj(nombre, cuenta));
            assert!(jugando(&s, 2), "{nombre}: {:?}", o.msgs);
            let mut o = s.enviar(2, &ClientPacket::Quit);
            for _ in 0..15 {
                if o.cuenta {
                    break;
                }
                esperar(&s, 1);
                s.w.pasar_segundo();
                o = s.drain(2);
            }
            assert!(o.cuenta, "{nombre}: vuelve al panel");
            assert_eq!(o.pjs, ["Primero", "Segundo", "Tercero"][..=n], "{diferida} {cuenta:?}");
        }
    }
}

#[test]
fn los_nombres_del_staff() {
    let mut s = Srv::nuevo("");
    let gm = "Kastoii";
    let copia = std::fs::read(datos_combinados().join("Server.ini")).unwrap();
    let vieja = String::from_utf8_lossy(&copia).replace("Dios3=Kastoii", "Dios3=Despedido");
    assert!(vieja.contains("Dios3=Despedido"));
    std::fs::write(s.save.join("Server.ini"), vieja).unwrap();
    crear(&mut s, 1, "ana", "contra-de-ana", "a@example.com");
    entrar(&mut s, 2, "ana", "contra-de-ana");
    let m = s.enviar(2, &nuevo_pj("KASTOII", "ana"));
    assert!(m.dice("reservado") && !jugando(&s, 2), "{m:?}");
    s.salir(2);
    // Con el personaje creado de antes, el dueño entra como GM; el que ya no está en la lista, no.
    entrar(&mut s, 3, "ana", "contra-de-ana");
    let m = s.enviar(3, &nuevo_pj("Despedido", "ana"));
    assert!(jugando(&s, 3), "{m:?}");
    let priv_ = |s: &Srv, c: i32| s.w.users[s.w.sock_slots[&c] as usize].flags.privilegios;
    assert_eq!(priv_(&s, 3) & ao_data::consts::player_type::DIOS, 0);
    s.salir(3);
    std::fs::rename(s.save.join("Charfile/DESPEDIDO.chr"), s.save.join(format!("Charfile/{}.chr", gm.to_uppercase()))).unwrap();
    let cnt = std::fs::read_dir(s.save.join("Cuentas")).unwrap().flatten().find(|f| f.file_name().to_string_lossy().eq_ignore_ascii_case("ana.cnt")).unwrap().path();
    let t = std::fs::read_to_string(&cnt).unwrap().replace("Despedido", gm);
    std::fs::write(&cnt, t).unwrap();
    entrar(&mut s, 4, "ana", "contra-de-ana");
    let m = s.enviar(4, &existente(gm, "ana"));
    assert!(jugando(&s, 4), "{m:?}");
    assert_ne!(priv_(&s, 4) & ao_data::consts::player_type::DIOS, 0);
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
/// D-648: una cuenta con más de 30 letras no se podía escribir después en la pantalla de entrada.
#[test]
fn cuenta_y_contrasena_hasta_30_letras() {
    let mut s = Srv::nuevo("");
    let (justa, larga) = ("a1b2c3d4e5".repeat(3), "a1b2c3d4e5".repeat(3) + "x");
    let m = crear(&mut s, 20, "Corta", &larga, "a@example.com");
    assert!(m.dice("hasta 30 letras") && !s.save.join("Cuentas/CORTA.cnt").exists(), "{m:?}");
    let nombre = "abcdefghij".repeat(3);
    let m = crear(&mut s, 21, &format!("{nombre}k"), &justa, "a@example.com");
    assert!(m.dice("hasta 30 letras"), "{m:?}");
    crear(&mut s, 22, &nombre, &justa, "a@example.com");
    let m = entrar(&mut s, 23, &nombre, &justa);
    assert!(m.cuenta, "{m:?}");
}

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

// ---------------------------------------------------------------------- código por mail (D-561)

/// Un servidor con el servicio de mails "andando".
fn con_correo() -> Srv {
    let s = Srv::nuevo("limite_intentos_entrada = false");
    std::fs::create_dir_all(s.save.join("Correos")).unwrap();
    std::fs::write(s.save.join("Correos/servicio"), "1").unwrap();
    s
}

/// Los mails que dejó el servidor, en orden: a quién, y el código (vacío si no lleva). Los saca de la carpeta.
fn mails(s: &Srv) -> Vec<(String, String)> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(s.save.join("Correos")).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|x| x == "mail")).collect();
    v.sort_by_key(|p| p.file_stem().unwrap().to_str().unwrap().rsplit_once('-').unwrap().1.parse::<u32>().unwrap());
    v.iter()
        .map(|p| {
            let t = std::fs::read_to_string(p).unwrap();
            std::fs::remove_file(p).unwrap();
            let codigo = t.lines().find_map(|l| l.strip_prefix("Tu código es ")).unwrap_or("").to_string();
            (t.lines().next().unwrap().to_string(), codigo)
        })
        .collect()
}

fn comando(s: &mut Srv, conn: i32, texto: &str) -> Salida {
    s.w.data(conn, &PaqueteExtraCliente::Comando { texto: texto.into() }.bytes());
    s.drain(conn)
}

/// (paso, para, correo, confirmado, activo, aviso) del último `CodigoCuenta`.
fn paso(o: &Salida) -> Option<(u8, u8, String, bool, bool, String)> {
    o.extras.iter().rev().find_map(|p| match p {
        PaqueteExtra::CodigoCuenta { paso, para, correo, confirmado, activo, aviso, .. } => Some((*paso, *para, correo.clone(), *confirmado, *activo, aviso.clone())),
        _ => None,
    })
}

fn otro_codigo(c: &str) -> String {
    format!("{:06}", (c.parse::<u32>().unwrap() + 1) % 1_000_000)
}

/// La cuenta `ana` con su mail confirmado.
fn ana(s: &mut Srv) {
    crear(s, 1, "ana", "secreta", "ana@example.com");
    let o = probar(s, 2, "10.1.1.1", "ana", "secreta");
    assert!(o.cuenta, "entra sin código porque todavía no lo confirmó");
    assert_eq!(paso(&o).unwrap(), (3, 0, "a***@e***.com".into(), false, true, String::new()));
    let o = comando(s, 2, "MAILCUENTA ACTUAL");
    assert_eq!(paso(&o).unwrap().0, 2);
    let m = mails(s);
    assert_eq!(m[0].0, "ana@example.com");
    let o = comando(s, 2, &format!("CODIGO {}", m[0].1));
    let p = paso(&o).unwrap();
    assert!(p.0 == 4 && p.3 && p.4, "{p:?}");
    s.w.closed(2);
    s.drain(2);
}

const MARCA: &str = "0123456789abcdef0123456789abcdef";

#[test]
fn desde_otra_computadora_hace_falta_el_codigo() {
    let mut s = con_correo();
    ana(&mut s);
    let o = probar(&mut s, 3, "10.1.1.9", "ana", "secreta");
    assert!(!o.cuenta && paso(&o).unwrap().0 == 1);
    // Sin el código no se hace nada: ni entrar con un personaje ni tocar el mail.
    for c in ["MAILCUENTA otro@example.com", "CODIGOMAIL NO", "EQUIPO", "EQUIPO IP 10.1.1.1"] {
        assert!(!comando(&mut s, 3, c).cuenta, "{c}");
    }
    let m = mails(&s);
    assert_eq!(m.len(), 1, "un solo mail aunque se pida seguido: {m:?}");
    assert_eq!(paso(&comando(&mut s, 3, &format!("CODIGO {} {MARCA} 1", otro_codigo(&m[0].1)))).unwrap().5, "El código no es ese. Te quedan 4 intentos.");
    let o = comando(&mut s, 3, &format!("CODIGO {} {MARCA} 1", m[0].1));
    assert!(o.cuenta && paso(&o).unwrap().0 == 0);
    s.w.closed(3);
    // La próxima, esa computadora ya no lo necesita; otra sí, aunque sea de la misma casa.
    let o = probar(&mut s, 4, "10.1.1.9", "ana", "secreta");
    assert!(!o.cuenta);
    assert!(comando(&mut s, 4, &format!("EQUIPO {MARCA}")).cuenta);
    probar(&mut s, 5, "10.1.1.9", "ana", "secreta");
    assert_eq!(paso(&comando(&mut s, 5, &format!("EQUIPO {}", MARCA.replace('0', "1")))).unwrap().0, 2);
    // El código ya usado no sirve de nuevo.
    assert!(!comando(&mut s, 5, &format!("CODIGO {}", m[0].1)).cuenta || mails(&s)[0].1 == m[0].1);
    // La que se usó para confirmar el mail también queda recordada.
    crear(&mut s, 7, "beto", "secreta", "beto@example.com");
    probar(&mut s, 8, "10.1.1.1", "beto", "secreta");
    comando(&mut s, 8, "MAILCUENTA ACTUAL");
    let c = mails(&s).pop().unwrap().1;
    comando(&mut s, 8, &format!("CODIGO {c} {MARCA} 1"));
    s.w.closed(8);
    probar(&mut s, 9, "10.1.1.9", "beto", "secreta");
    assert!(comando(&mut s, 9, &format!("EQUIPO {MARCA}")).cuenta);
    // Con la contraseña mal ni se habla del código.
    let o = probar(&mut s, 6, "10.1.1.9", "ana", "mala");
    assert!(o.dice("Contraseña incorrecta.") && paso(&o).is_none());
}

/// D-645: el que tardó más de dos minutos en encontrar el mail entraba y se le cortaba la conexión enseguida.
#[test]
fn buscar_el_mail_tranquilo_no_corta_la_conexion() {
    let mut s = con_correo();
    ana(&mut s);
    probar(&mut s, 3, "10.1.1.9", "ana", "secreta");
    comando(&mut s, 3, "CODIGO ENVIAR");
    let c = mails(&s)[0].1.clone();
    for _ in 0..3_500 {
        s.w.game_timer();
    }
    assert!(comando(&mut s, 3, &format!("CODIGO {c}")).cuenta);
    for _ in 0..100 {
        s.w.game_timer();
    }
    assert!(s.w.sock_slots.contains_key(&3));
}

#[test]
fn el_codigo_se_gasta_y_se_vence() {
    let mut s = con_correo();
    ana(&mut s);
    probar(&mut s, 3, "10.1.1.9", "ana", "secreta");
    comando(&mut s, 3, "CODIGO ENVIAR");
    let c = mails(&s)[0].1.clone();
    for _ in 0..5 {
        assert!(!comando(&mut s, 3, &format!("CODIGO {}", otro_codigo(&c))).cuenta);
    }
    assert!(paso(&comando(&mut s, 3, &format!("CODIGO {c}"))).unwrap().5.contains("ya no sirve"));
    // Cortar y volver a entrar no da intentos nuevos.
    s.w.closed(3);
    probar(&mut s, 4, "10.1.1.9", "ana", "secreta");
    assert!(paso(&comando(&mut s, 4, "CODIGO ENVIAR")).unwrap().5.contains("Esperá un minuto"));
    assert!(mails(&s).is_empty());
    assert!(!comando(&mut s, 4, &format!("CODIGO {c}")).cuenta);
    esperar(&s, 60);
    comando(&mut s, 4, "CODIGO ENVIAR");
    let c = mails(&s)[0].1.clone();
    esperar(&s, 601);
    assert!(!comando(&mut s, 4, &format!("CODIGO {c}")).cuenta);
    // Hasta 6 mails por hora por cuenta (uno se usó para confirmar).
    let mut n = 0;
    for _ in 0..8 {
        esperar(&s, 50);
        n += usize::from(!comando(&mut s, 4, "CODIGO ENVIAR").extras.is_empty()) * mails(&s).len();
    }
    assert_eq!(n, 3);
    assert!(paso(&comando(&mut s, 4, "CODIGO ENVIAR")).unwrap().5.contains("Ya se mandaron varios"));
}

#[test]
fn apagarlo_o_cambiar_el_mail_pide_el_codigo_al_de_siempre() {
    let mut s = con_correo();
    ana(&mut s);
    probar(&mut s, 3, "10.1.1.9", "ana", "secreta");
    comando(&mut s, 3, "CODIGO ENVIAR");
    let c = mails(&s)[0].1.clone();
    assert!(comando(&mut s, 3, &format!("CODIGO {c}")).cuenta);
    // Cambiar: primero al viejo, después al nuevo, y al viejo se le avisa.
    assert!(paso(&comando(&mut s, 3, "MAILCUENTA mal@escrito")).unwrap().5.contains("no es válido"));
    assert_eq!(paso(&comando(&mut s, 3, "MAILCUENTA nueva@example.org")).unwrap().1, 2);
    let m = mails(&s);
    assert_eq!((m.len(), m[0].0.as_str()), (1, "ana@example.com"));
    let p = paso(&comando(&mut s, 3, &format!("CODIGO {}", m[0].1))).unwrap();
    assert_eq!((p.0, p.1, p.2.as_str()), (2, 1, "nueva@example.org"));
    let m = mails(&s);
    assert_eq!(m[0].0, "nueva@example.org");
    let p = paso(&comando(&mut s, 3, &format!("CODIGO {}", m[0].1))).unwrap();
    assert_eq!((p.0, p.2.as_str(), p.3), (4, "n***@e***.org", true));
    assert_eq!(mails(&s), [("ana@example.com".to_string(), String::new())]);
    // Apagar: también con código. Después se entra sin él y no se vuelve a ofrecer.
    esperar(&s, 3601);
    assert_eq!(paso(&comando(&mut s, 3, "CODIGOMAIL NO")).unwrap().1, 3);
    comando(&mut s, 3, "CODIGO CANCELAR");
    assert!(paso(&comando(&mut s, 3, "MAILCUENTA")).unwrap().4);
    comando(&mut s, 3, "CODIGOMAIL NO");
    let c = mails(&s).last().unwrap().1.clone();
    assert!(!paso(&comando(&mut s, 3, &format!("CODIGO {c}"))).unwrap().4);
    s.w.closed(3);
    let o = probar(&mut s, 4, "10.1.1.10", "ana", "secreta");
    assert!(o.cuenta && paso(&o).is_none());
    // Prenderlo de nuevo no pide nada.
    assert!(paso(&comando(&mut s, 4, "CODIGOMAIL SI")).unwrap().4);
}

#[test]
fn sin_servicio_o_sin_mail_confirmado_nadie_queda_afuera() {
    let mut s = con_correo();
    ana(&mut s);
    // La que dice que no quiere, no vuelve a ver la pregunta.
    crear(&mut s, 5, "beto", "secreta", "no es un mail");
    let o = probar(&mut s, 6, "10.1.1.2", "beto", "secreta");
    assert!(o.cuenta && paso(&o).unwrap().0 == 3);
    assert!(paso(&comando(&mut s, 6, "MAILCUENTA ACTUAL")).unwrap().5.contains("no es válido"));
    comando(&mut s, 6, "CODIGOMAIL NO");
    s.w.closed(6);
    assert!(paso(&probar(&mut s, 7, "10.1.1.2", "beto", "secreta")).is_none());
    assert!(mails(&s).is_empty());
    std::fs::remove_file(s.save.join("Correos/servicio")).unwrap();
    let o = probar(&mut s, 8, "10.1.1.77", "ana", "secreta");
    assert!(o.cuenta && paso(&o).is_none());
}

#[test]
fn el_exe_viejo_escribe_el_codigo_con_la_contrasena() {
    let mut s = con_correo();
    ana(&mut s);
    let o = entrar(&mut s, 10, "ana", "secreta");
    assert!(!o.cuenta && o.dice("tu contraseña, un espacio y el código"));
    s.w.closed(10);
    let c = mails(&s)[0].1.clone();
    let desde = |s: &mut Srv, conn: i32, clave: &str| {
        s.w.accept(conn, "10.8.0.10");
        s.drain(conn);
        s.enviar(conn, &ClientPacket::ConnectAccount { user_name: "ana".into(), user_password: clave.into() })
    };
    assert!(desde(&mut s, 11, &format!("secreta {}", otro_codigo(&c))).dice("El código no es ese"));
    assert!(desde(&mut s, 12, &format!("mala {c}")).dice("Contraseña incorrecta."));
    assert!(desde(&mut s, 13, &format!("secreta {c}")).cuenta);
    s.w.closed(13);
    // Desde esa conexión ya no lo pide; desde otra, sí. Y al cambiar la contraseña se olvida.
    assert!(desde(&mut s, 14, "secreta").cuenta);
    assert!(!entrar(&mut s, 15, "ana", "secreta").cuenta);
    s.w.opts.recuperar_cuenta = true;
    s.w.accept(16, "10.1.1.1");
    s.w.data(16, &ao_protocol::hola_cliente_nuevo());
    assert!(comando(&mut s, 16, "RECUPERAR ana|r|nueva99").dice("restablecida"));
    assert!(!desde(&mut s, 17, "nueva99").cuenta);
}

// ---------------------------------------------------------------------- la cuenta en la web (D-564)

/// Un navegador: guarda las cookies como hace `ao-web`.
#[derive(Default)]
struct Navegador {
    ip: String,
    sesion: String,
    equipo: String,
}

impl Navegador {
    fn nuevo(ip: &str) -> Self {
        Navegador { ip: ip.into(), ..Default::default() }
    }

    fn pide(&mut self, s: &mut Srv, accion: &str, datos: Value) -> Value {
        let p = json!({"ip": self.ip, "accion": accion, "sesion": self.sesion, "equipo": self.equipo, "datos": datos});
        s.w.web_pedido(77, serde_json::from_value(p).unwrap());
        // Con el hilo de las contraseñas la respuesta llega después.
        for _ in 0..400 {
            if let Some((id, r)) = s.w.web_respuestas().pop() {
                assert_eq!(id, 77);
                for (k, v) in [("sesion", &mut self.sesion), ("equipo", &mut self.equipo)] {
                    if let Some(x) = r[k].as_str() {
                        *v = x.into();
                    }
                }
                return r;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
            s.w.claves_juego();
        }
        panic!("{accion}: sin respuesta");
    }

    fn entra(&mut self, s: &mut Srv, cuenta: &str, clave: &str) -> Value {
        self.pide(s, "entrar", json!({"cuenta": cuenta, "clave": clave}))
    }
}

fn dice(r: &Value, t: &str) -> bool {
    r["error"].as_str().is_some_and(|e| e.contains(t))
}

#[test]
fn en_la_web_se_entra_como_en_el_juego() {
    let mut s = con_correo();
    ana(&mut s);
    s.w.claves_en_hilo();
    let mut n = Navegador::nuevo("10.1.1.9");
    // Sin sesión, nada; y no dice si la cuenta existe.
    assert_eq!(n.pide(&mut s, "resumen", json!({}))["afuera"], true);
    let (a, b) = (n.entra(&mut s, "ana", "mala"), n.entra(&mut s, "nadie", "mala"));
    assert!(a == b && dice(&a, "no son correctas"), "{a} {b}");
    for cuenta in ["../ana", "", "ana\nx"] {
        assert!(dice(&n.entra(&mut s, cuenta, "secreta"), "no son correctas"), "{cuenta:?}");
    }
    assert!(n.sesion.is_empty());
    // Navegador nuevo: hace falta el código. Mientras tanto no se ve ni se toca nada.
    let r = n.entra(&mut s, "Ana", "secreta");
    assert_eq!(r["codigo"], json!({"para": 0, "correo": "a***@e***.com"}));
    let r = n.pide(&mut s, "resumen", json!({}));
    assert!(r["personajes"].is_null() && r["codigo"]["para"] == 0, "{r}");
    for x in ["clave", "mail", "codigomail", "olvidar", "cerrar_todo", "cancelar"] {
        assert_eq!(n.pide(&mut s, x, json!({}))["afuera"], true, "{x}");
    }
    let m = mails(&s);
    assert_eq!(m.len(), 1);
    assert!(dice(&n.pide(&mut s, "codigo", json!({"codigo": otro_codigo(&m[0].1)})), "Te quedan 4 intentos"));
    let antes = n.sesion.clone();
    let r = n.pide(&mut s, "codigo", json!({"codigo": m[0].1, "recordar": true}));
    assert!(r["adentro"] == true && n.sesion != antes && n.equipo.len() == 32, "{r}");
    // El número de antes ya no sirve.
    let mut viejo = Navegador { ip: n.ip.clone(), sesion: antes, equipo: String::new() };
    assert_eq!(viejo.pide(&mut s, "resumen", json!({}))["afuera"], true);
    let r = n.pide(&mut s, "resumen", json!({}));
    assert_eq!((r["cuenta"].as_str(), r["correo"]["confirmado"].as_bool(), r["sesiones"].as_i64()), (Some("ANA"), Some(true), Some(1)));
    assert_eq!(r["actividad"][0]["web"], true);
    assert_eq!((&r["actividad"][0]["esta"], r["actividad"][0]["ip"].as_str()), (&json!(true), Some("10.1.x.x")));
    assert_eq!(r["actividad"][1]["web"], false);
    // Salir la cierra. Con el navegador recordado ya no pide el código.
    n.pide(&mut s, "salir", json!({}));
    assert_eq!(n.pide(&mut s, "resumen", json!({}))["afuera"], true);
    assert_eq!(n.entra(&mut s, "ana", "secreta")["adentro"], true);
    // Vence a la media hora sin uso, no antes.
    for _ in 0..3 {
        esperar(&s, 29 * 60);
        assert_eq!(n.pide(&mut s, "resumen", json!({}))["ok"], true);
    }
    esperar(&s, 31 * 60);
    assert_eq!(n.pide(&mut s, "resumen", json!({}))["afuera"], true);
    // Y a las 12 horas aunque se use.
    n.entra(&mut s, "ana", "secreta");
    let mut k = 0;
    while n.pide(&mut s, "resumen", json!({}))["ok"] == true {
        esperar(&s, 20 * 60);
        k += 1;
        assert!(k < 40);
    }
    assert_eq!(k, 36);
}

#[test]
fn en_la_web_los_intentos_cuentan_junto_con_los_del_juego() {
    let mut s = Srv::nuevo("");
    crear(&mut s, 1, "ana", "secreta", "ana@example.com");
    for i in 0..3 {
        probar(&mut s, 10 + i, "10.1.1.9", "ana", "mala");
    }
    let mut n = Navegador::nuevo("10.1.1.9");
    for _ in 0..2 {
        assert!(dice(&n.entra(&mut s, "ana", "mala"), "no son correctas"));
    }
    assert!(dice(&n.entra(&mut s, "ana", "secreta"), "Demasiados intentos"));
    assert!(probar(&mut s, 20, "10.1.1.9", "ana", "secreta").dice("Demasiados intentos"));
    // Una dirección que prueba nombres de cuentas también espera.
    let mut n = Navegador::nuevo("10.1.1.10");
    for i in 0..10 {
        assert!(dice(&n.entra(&mut s, &format!("nadie{i}"), "x"), "no son correctas"), "{i}");
    }
    assert!(dice(&n.entra(&mut s, "ana", "secreta"), "Demasiados intentos"));
    // Desde otra, la dueña entra; sin mail confirmado no hay código, pero tampoco cambios.
    let mut n = Navegador::nuevo("10.1.1.11");
    assert_eq!(n.entra(&mut s, "ana", "secreta")["adentro"], true);
    let r = n.pide(&mut s, "clave", json!({"actual": "secreta", "nueva": "otra99"}));
    assert!(dice(&r, "Primero confirmá tu mail"), "{r}");
}

#[test]
fn en_la_web_los_cambios_piden_el_codigo_siempre() {
    let mut s = con_correo();
    ana(&mut s);
    // La tiene prestada: el código para entrar está apagado.
    s.w.opts.contrasena_respeta_mayusculas = true;
    let cnt = s.save.join("Cuentas/ANA.cnt");
    let mut f = vb6compat::ini::ProfileFile::load(&cnt);
    f.set("SEGURIDAD", "Codigo", Some("0"));
    f.save(&cnt).unwrap();
    let (mut n, mut otro) = (Navegador::nuevo("10.1.1.9"), Navegador::nuevo("10.1.1.10"));
    assert_eq!(n.entra(&mut s, "ana", "secreta")["adentro"], true);
    assert_eq!(otro.entra(&mut s, "ana", "secreta")["adentro"], true);
    let guardada = |s: &Srv| guardada(s, "ANA");
    let antes = guardada(&s);
    // La contraseña: la actual, una que sirva y el código.
    for (actual, nueva, m) in [("mala", "nueva99", "actual no es correcta"), ("secreta", "abc", "entre 5 y 30"), ("secreta", "ANA", "entre 5 y 30")] {
        assert!(dice(&n.pide(&mut s, "clave", json!({"actual": actual, "nueva": nueva})), m), "{m}");
    }
    assert!(mails(&s).is_empty());
    let r = n.pide(&mut s, "clave", json!({"actual": "secreta", "nueva": "nueva99"}));
    assert_eq!(r["codigo"], json!({"para": 4, "correo": "a***@e***.com"}));
    assert_eq!(guardada(&s), antes);
    // El de una sesión no lo puede usar la otra, y al cancelar no sirve más.
    let c = mails(&s)[0].1.clone();
    assert!(dice(&otro.pide(&mut s, "codigo", json!({"codigo": c})), "No hay nada"));
    n.pide(&mut s, "cancelar", json!({}));
    assert!(dice(&n.pide(&mut s, "codigo", json!({"codigo": c})), "No hay nada"));
    n.pide(&mut s, "clave", json!({"actual": "secreta", "nueva": "nueva99"}));
    let c = mails(&s)[0].1.clone();
    let r = n.pide(&mut s, "codigo", json!({"codigo": c}));
    assert!(r["mensaje"].as_str().unwrap().contains("cambiaste la contraseña"), "{r}");
    // Aviso al mail, la otra sesión afuera y la contraseña nueva vale en el juego.
    assert_eq!(mails(&s), [("ana@example.com".to_string(), String::new())]);
    assert_eq!(otro.pide(&mut s, "resumen", json!({}))["afuera"], true);
    assert_eq!(n.pide(&mut s, "resumen", json!({}))["ok"], true);
    assert!(probar(&mut s, 30, "10.1.1.9", "ana", "secreta").dice("Contraseña incorrecta."));
    assert!(probar(&mut s, 31, "10.1.1.9", "ana", "nueva99").cuenta);
    // El mail: primero dice que sí el de siempre, después el nuevo.
    esperar(&s, 1200);
    assert!(dice(&n.pide(&mut s, "mail", json!({"mail": "a@b"})), "no es válido"));
    assert!(dice(&n.pide(&mut s, "mail", json!({"mail": "ANA@example.com"})), "Ese ya es"));
    assert_eq!(n.pide(&mut s, "mail", json!({"mail": "nueva@example.org"}))["codigo"]["para"], 2);
    let m = mails(&s);
    assert_eq!(m[0].0, "ana@example.com");
    let r = n.pide(&mut s, "codigo", json!({"codigo": m[0].1}));
    assert_eq!(r["codigo"], json!({"para": 1, "correo": "nueva@example.org"}));
    let m = mails(&s);
    assert_eq!(m[0].0, "nueva@example.org");
    assert_eq!(n.pide(&mut s, "codigo", json!({"codigo": m[0].1}))["ok"], true);
    let r = n.pide(&mut s, "resumen", json!({}));
    assert_eq!((&r["correo"]["mail"], &r["correo"]["activo"], &r["codigo"]), (&json!("n***@e***.org"), &json!(true), &Value::Null));
    // Apagarlo también lo pide; prenderlo no.
    esperar(&s, 1700);
    mails(&s);
    n.pide(&mut s, "resumen", json!({}));
    esperar(&s, 1700);
    assert_eq!(n.pide(&mut s, "codigomail", json!({"activo": false}))["codigo"]["para"], 3);
    let c = mails(&s).pop().unwrap().1;
    assert_eq!(n.pide(&mut s, "codigo", json!({"codigo": c}))["ok"], true);
    assert_eq!(n.pide(&mut s, "resumen", json!({}))["correo"]["activo"], false);
    assert_eq!(n.pide(&mut s, "codigomail", json!({"activo": true}))["ok"], true);
    // Sin el servicio de mails no se cambia nada.
    std::fs::remove_file(s.save.join("Correos/servicio")).unwrap();
    for (a, d) in [("clave", json!({"actual": "nueva99", "nueva": "otra99"})), ("mail", json!({"mail": "x@example.com"})), ("codigomail", json!({"activo": false}))] {
        assert!(dice(&n.pide(&mut s, a, d), "no se pueden mandar mails"), "{a}");
    }
}

#[test]
fn la_web_muestra_los_personajes_y_cierra_todo() {
    let mut s = con_correo();
    ana(&mut s);
    probar(&mut s, 3, "10.1.1.9", "ana", "secreta");
    comando(&mut s, 3, "CODIGO ENVIAR");
    let c = mails(&s)[0].1.clone();
    comando(&mut s, 3, &format!("CODIGO {c} {MARCA} 1"));
    s.enviar(3, &nuevo_pj("Tesoro", "ana"));
    assert!(jugando(&s, 3));
    let mut n = Navegador { equipo: MARCA.into(), ..Navegador::nuevo("10.1.1.9") };
    assert_eq!(n.entra(&mut s, "ana", "secreta")["adentro"], true, "la marca recordada vale en los dos lados");
    let r = n.pide(&mut s, "resumen", json!({}));
    let p = &r["personajes"][0];
    assert_eq!((p["nombre"].as_str(), p["nivel"].as_i64(), p["conectado"].as_bool()), (Some("Tesoro"), Some(1), Some(true)));
    assert_eq!(p["raza"], "Humano");
    assert!(p["dibujo"]["cuerpo"].as_i64().unwrap() > 0 && !p["lugar"].as_str().unwrap().is_empty(), "{p}");
    assert!(p["equipo"].as_array().unwrap().iter().any(|e| e["que"] == "Armadura"), "{p}");
    assert_eq!(r["equipos"].as_array().unwrap().len(), 1);
    // Nada que no sea para mostrar: ni la contraseña ni el mail entero ni la dirección entera.
    let t = r.to_string();
    for x in ["secreta", "$argon2", "ana@example", "10.1.1.9", MARCA] {
        assert!(!t.contains(x), "{x}: {t}");
    }
    // "No fui yo".
    assert_eq!(n.pide(&mut s, "cerrar_todo", json!({}))["ok"], true);
    s.drain(3);
    assert!(!s.w.sock_slots.contains_key(&3));
    let r = n.pide(&mut s, "resumen", json!({}));
    assert!(r["equipos"].as_array().unwrap().is_empty());
    // D-610: guardado con el dibujo que tenía su ropa antes, se ve con el de ahora.
    let cuerpo = r["personajes"][0]["dibujo"]["cuerpo"].clone();
    let chr = s.save.join("Charfile/TESORO.chr");
    let texto: String = std::fs::read_to_string(&chr).unwrap().lines().map(|l| if l.starts_with("Body=") { "Body=900\r\n".into() } else { format!("{l}\r\n") }).collect();
    assert!(cuerpo != 900 && texto.contains("Body=900\r\n"));
    std::fs::write(&chr, texto).unwrap();
    assert_eq!(n.pide(&mut s, "resumen", json!({}))["personajes"][0]["dibujo"]["cuerpo"], cuerpo);
    // D-642: y el que quedó montado, a pie con su ropa.
    let texto = std::fs::read_to_string(&chr).unwrap().replace("Body=900", "Body=624").replace("Montando=0", "Montando=1");
    assert!(texto.contains("Body=624") && texto.contains("Montando=1"));
    std::fs::write(&chr, texto).unwrap();
    assert_eq!(n.pide(&mut s, "resumen", json!({}))["personajes"][0]["dibujo"]["cuerpo"], cuerpo);
    assert_eq!(Navegador { equipo: MARCA.into(), ..Navegador::nuevo("10.1.1.9") }.entra(&mut s, "ana", "secreta")["codigo"]["para"], 0);
}

/// El socket de verdad, con el servidor andando: aparece al crear la carpeta, sin reiniciar.
#[tokio::test]
async fn el_socket_de_la_web() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let mut s = Srv::nuevo("");
    crear(&mut s, 1, "ana", "secreta", "ana@example.com");
    let save = s.save.clone();
    std::fs::create_dir_all(save.join("Web")).unwrap();
    std::fs::write(save.join("Web/juego.sock"), "uno viejo").unwrap();
    let cfg = Config::from_toml(&format!("data_dir = {:?}\nsave_dir = {save:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n", datos_combinados())).unwrap();
    let w = ao_server::build_world(&cfg).unwrap();
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let h = ao_server::net::start(w, l, Default::default()).unwrap();
    let sock = save.join("Web/juego.sock");
    let pedir = |t: String| {
        let sock = sock.clone();
        async move {
            for _ in 0..100 {
                if let Ok(mut c) = tokio::net::UnixStream::connect(&sock).await {
                    c.write_all(t.as_bytes()).await.unwrap();
                    let mut r = String::new();
                    c.read_to_string(&mut r).await.unwrap();
                    return serde_json::from_str::<Value>(&r).unwrap();
                }
                tokio::time::sleep(std::time::Duration::from_millis(50)).await;
            }
            panic!("no abrió el socket");
        }
    };
    let entrar = |clave: &str| format!("{}\n", json!({"ip": "10.1.1.9", "accion": "entrar", "datos": {"cuenta": "ana", "clave": clave}}));
    let (a, b, c) = tokio::join!(pedir(entrar("secreta")), pedir(entrar("mala")), pedir("cualquier cosa\n".into()));
    assert!(a["adentro"] == true && a["sesion"].as_str().unwrap().len() == 64, "{a}");
    assert!(dice(&b, "no son correctas") && dice(&c, "No se entiende"));
    let r = pedir(format!("{}\n", json!({"ip": "10.1.1.9", "accion": "resumen", "sesion": a["sesion"]}))).await;
    assert_eq!(r["cuenta"], "ANA");
    use std::os::unix::fs::PermissionsExt;
    assert_eq!(std::fs::metadata(&sock).unwrap().permissions().mode() & 0o777, 0o660);
    h.shutdown().await;
}

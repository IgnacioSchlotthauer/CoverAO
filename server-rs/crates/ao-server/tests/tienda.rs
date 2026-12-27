//! La tienda por créditos (D-550): comprar una sola vez, aspectos que no cambian las estadísticas,
//! cambios de cabeza, género y nombre en todos lados, pestañas de la bóveda, lugares para personajes,
//! devoluciones y comandos del staff, sobre los datos reales y con el cliente nuevo de verdad.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};

use ao_creditos::Bolsillo;
use ao_data::consts::player_type;
use ao_data::objs::ObjData;
use ao_data::tienda::{load_tienda_from, TipoArma};
use ao_game::correo::CartaGuardada;
use ao_game::user::{User, UserObj};
use ao_game::world::{NetCmd, World};
use ao_protocol::tienda::{estado, Aspecto, Tienda};
use ao_protocol::{decode_server, ByteQueue, ClientPacket, DecodedServer, PaqueteExtra, PaqueteExtraCliente, ServerPacket};
use ao_server::config::Config;
use vb6compat::ini::ProfileFile;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// `Servidor/` (sin `Codigo/`) con `datos-editados/` encima (como `alineacion.rs`).
fn datos_combinados() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dst = std::env::temp_dir().join(format!("coverao-tienda-datos-{}", std::process::id()));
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

#[allow(dead_code)]
/// Números de cada producto de la prueba.
const CATALOGO: &str = "[INIT]\nNumProductos=16
[PRODUCTO1]\nNombre=Placas\nTipo=Armadura\nPrecio=500\nCuerpo=560\nCuerpoBajo=561
[PRODUCTO2]\nNombre=Filo\nTipo=Arma\nPrecio=200\nArma=60\nTipoArma=Espada
[PRODUCTO3]\nNombre=Egida\nTipo=Escudo\nPrecio=200\nEscudo=40
[PRODUCTO4]\nNombre=Yelmo\nTipo=Casco\nPrecio=200\nCasco=41
[PRODUCTO5]\nNombre=Conjunto\nTipo=Conjunto\nPrecio=900\nIncluye=1,2,3,4
[PRODUCTO6]\nNombre=Cabeza\nTipo=Cabeza\nPrecio=100
[PRODUCTO7]\nNombre=Genero\nTipo=Genero\nPrecio=300
[PRODUCTO8]\nNombre=Nombre\nTipo=Nombre\nPrecio=500
[PRODUCTO9]\nNombre=Lugar\nTipo=Lugar\nPrecio=300
[PRODUCTO10]\nNombre=Pestania\nTipo=Boveda\nPrecio=400
[PRODUCTO11]\nNombre=Atajos\nTipo=Atajos\nPrecio=150
[PRODUCTO12]\nNombre=Bastón\nTipo=Arma\nPrecio=200\nArma=61\nTipoArma=Baculo
[PRODUCTO13]\nNombre=Vampiro\nTipo=Colgante\nPrecio=100\nEfecto=Vida\nCuanto=3
[PRODUCTO14]\nNombre=Luna\nTipo=Colgante\nPrecio=100\nEfecto=Mana\nCuanto=5
[PRODUCTO15]\nNombre=Midas\nTipo=Colgante\nPrecio=100\nEfecto=Oro\nCuanto=5
[PRODUCTO16]\nNombre=Buscador\nTipo=Colgante\nPrecio=100\nEfecto=Botin\nCuanto=5\n";

const DIA: i64 = 86_400;

struct Srv {
    w: World,
    toml: String,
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

#[allow(dead_code)]
#[derive(Default, Debug)]
struct Salida {
    msgs: Vec<String>,
    /// (consola, texto) de cada `ConsoleMsg`.
    consolas: Vec<(u8, String)>,
    extras: Vec<PaqueteExtra>,
    /// Personajes de `AddPJ`.
    pjs: Vec<String>,
}

impl Salida {
    fn dice(&self, t: &str) -> bool {
        self.msgs.iter().any(|m| m.contains(t))
    }

    /// La última tienda que llegó.
    fn tienda(&self) -> &Tienda {
        let t = self.extras.iter().rev().find_map(|p| if let PaqueteExtra::Tienda(t) = p { Some(t) } else { None });
        t.unwrap_or_else(|| panic!("no llegó la tienda: {self:?}"))
    }

    /// Los aspectos que llegaron de ese personaje.
    fn aspectos(&self, char_index: i16) -> Vec<Aspecto> {
        self.extras
            .iter()
            .filter_map(|p| match p {
                PaqueteExtra::Aspecto { char_index: c, aspecto } if *c == char_index => Some(*aspecto),
                _ => None,
            })
            .collect()
    }

    fn beneficios(&self) -> Option<(u8, u8, u8)> {
        self.extras.iter().rev().find_map(|p| match p {
            PaqueteExtra::Beneficios { personajes, boveda, atajos } => Some((*personajes, *boveda, *atajos)),
            _ => None,
        })
    }
}

#[allow(dead_code)]
impl Srv {
    fn nuevo() -> Srv {
        Srv::con("")
    }

    /// `mas`: secciones de más en `server.toml`.
    fn con(mas: &str) -> Srv {
        static N: AtomicU32 = AtomicU32::new(0);
        let n = N.fetch_add(1, Ordering::SeqCst);
        let save = std::env::temp_dir().join(format!("coverao-tienda-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&save);
        let toml = format!(
            "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n[compat]\nlimite_conexiones_ip = false\ncliente_sin_hogar = false\n{mas}\n",
            datos_combinados(),
            save
        );
        let reloj = Arc::new(AtomicU32::new(1_000_000));
        let w = Self::mundo(&toml, &reloj);
        Srv { w, toml, save, reloj, pend: Default::default() }
    }

    fn mundo(toml: &str, reloj: &Arc<AtomicU32>) -> World {
        let mut w = ao_server::build_world(&Config::from_toml(toml).unwrap()).unwrap();
        let r = reloj.clone();
        w.ticks = Box::new(move || r.load(Ordering::SeqCst));
        // Los de la tienda de verdad van aparte: acá, uno de cada con dibujos que ya existen.
        w.data.tienda = load_tienda_from(&ProfileFile::parse(&CATALOGO.replace('\n', "\r\n")));
        assert!(w.data.tienda.problemas.is_empty(), "{:?}", w.data.tienda.problemas);
        w
    }

    /// El servidor se cayó y vuelve a arrancar.
    fn reiniciar(&mut self) {
        // Primero se suelta el libro del que se cayó.
        self.w.premium.libro = None;
        self.w = Self::mundo(&self.toml, &self.reloj);
        self.pend.clear();
    }

    fn ui(&self, conn: i32) -> i16 {
        self.w.sock_slots[&conn]
    }

    fn u(&mut self, conn: i32) -> &mut User {
        let ui = self.ui(conn);
        &mut self.w.users[ui as usize]
    }

    fn segundos(&mut self, n: i32) {
        for _ in 0..n {
            self.pasar_ms(1000);
            self.w.pasar_segundo();
        }
    }

    /// Le da créditos a la cuenta sin pasar por el staff.
    fn regalar(&mut self, cuenta: &str, n: i64) {
        self.w.premium.libro.as_mut().unwrap().acreditar(cuenta, Bolsillo::Regalo, n, "prueba", "", "", None, 1).unwrap();
    }

    fn saldo(&self, cuenta: &str) -> i64 {
        self.w.premium.libro.as_ref().unwrap().saldo(cuenta).unwrap().total()
    }

    fn comprar(&mut self, conn: i32, producto: i16, precio: i32, dato: &str) -> Salida {
        static N: AtomicU32 = AtomicU32::new(0);
        let n = N.fetch_add(1, Ordering::SeqCst);
        self.cmd(conn, &format!("TIENDA COMPRAR {producto} pedido{n:06} {precio} {dato}"))
    }

    /// La cuenta `CTAk` con un personaje, en la conexión `2 * k`. Con el cliente nuevo o el viejo.
    fn pj(&mut self, k: i32, nombre: &str, nuevo: bool) -> i32 {
        let (cuenta, c) = (format!("cta{k}"), 2 * k);
        self.w.accept(c - 1, &format!("10.7.0.{}", c - 1));
        self.drain(c - 1);
        self.enviar(
            c - 1,
            &ClientPacket::CreateNewAccount {
                user_name: cuenta.clone(),
                user_password: "clave".into(),
                user_email: format!("{cuenta}@example.com"),
                user_answer: "r".into(),
                user_question: 1,
            },
        );
        self.cuenta(c, k, nuevo);
        self.crear(c, k, nombre);
        assert!(self.jugando(c), "{nombre}");
        c
    }

    fn cuenta(&mut self, conn: i32, k: i32, nuevo: bool) -> Salida {
        self.w.accept(conn, &format!("10.7.0.{conn}"));
        self.drain(conn);
        if nuevo {
            self.w.data(conn, &ao_protocol::hola_cliente_nuevo());
        }
        self.enviar(conn, &ClientPacket::ConnectAccount { user_name: format!("cta{k}"), user_password: "clave".into() })
    }

    fn crear(&mut self, conn: i32, k: i32, nombre: &str) -> Salida {
        self.enviar(
            conn,
            &ClientPacket::LoginNewChar {
                user_name: nombre.into(),
                account: format!("cta{k}"),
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
        )
    }

    fn entrar(&mut self, conn: i32, k: i32, nombre: &str) -> Salida {
        self.enviar(conn, &ClientPacket::LoginExistingChar { user_name: nombre.into(), cuenta: format!("cta{k}") })
    }

    fn jugando(&self, conn: i32) -> bool {
        self.w.sock_slots.get(&conn).is_some_and(|&ui| self.w.users[ui as usize].flags.user_logged)
    }

    /// Le pone y equipa una armadura, una espada, un escudo y un casco de verdad.
    fn vestir(&mut self, conn: i32) {
        let ui = self.ui(conn);
        let busca = |f: &dyn Fn(&ObjData) -> bool| (1..=self.w.data.objs.num()).find(|&i| self.w.obj(i).is_ok_and(f)).unwrap();
        let base = |o: &ObjData| o.mujer == 0 && o.hombre == 0 && o.raza_enana == 0 && o.raza_tipo == 0;
        let arm = busca(&|o| base(o) && o.obj_type == 3 && o.sub_tipo == 0 && o.ropaje > 0);
        let casco = busca(&|o| base(o) && o.obj_type == 3 && o.sub_tipo == 1 && o.casco_anim > 2);
        let escudo = busca(&|o| base(o) && o.obj_type == 3 && o.sub_tipo == 2 && o.shield_anim > 2);
        let espada = busca(&|o| TipoArma::de(o) == TipoArma::Espada);
        let o = |i: i16| self.w.obj(i).unwrap().clone();
        let (a, e, c, s) = (o(arm), o(espada), o(casco), o(escudo));
        let u = &mut self.w.users[ui as usize];
        for (i, oi) in [arm, espada, casco, escudo].into_iter().enumerate() {
            u.invent.object[i] = UserObj { obj_index: oi, amount: 1, equipped: 1, ..Default::default() };
        }
        (u.invent.armour_eqp_obj_index, u.invent.armour_eqp_slot) = (arm, 1);
        (u.invent.weapon_eqp_obj_index, u.invent.weapon_eqp_slot) = (espada, 2);
        (u.invent.casco_eqp_obj_index, u.invent.casco_eqp_slot) = (casco, 3);
        (u.invent.escudo_eqp_obj_index, u.invent.escudo_eqp_slot) = (escudo, 4);
        u.flags.desnudo = 0;
        (u.ch.body, u.ch.weapon_anim, u.ch.casco_anim, u.ch.shield_anim) = (a.ropaje, e.weapon_anim, c.casco_anim, s.shield_anim);
        self.w.refresh_user_char(ui);
    }

    fn pasar_ms(&self, ms: u32) {
        self.reloj.fetch_add(ms, Ordering::SeqCst);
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
}

#[test]
fn se_cobra_una_sola_vez_y_cambia_el_dibujo_pero_no_las_estadisticas() {
    let mut s = Srv::nuevo();
    let (a, b, viejo) = (s.pj(1, "Ana", true), s.pj(2, "Bruno", true), s.pj(3, "Viejo", false));
    s.vestir(a);
    let m = s.cmd(a, "TIENDA");
    let t = m.tienda();
    assert!(t.abrir && t.saldo() == 0 && t.productos.len() == 16 && t.mios.is_empty());
    assert!(t.productos.iter().all(|p| p.estado == estado::SE_PUEDE));
    assert!(s.comprar(a, 1, 500, "").dice("No te alcanzan los créditos"));
    s.regalar("CTA1", 2000);
    // Un precio que no es el del servidor no compra nada.
    assert!(s.comprar(a, 1, 1, "").dice("ahora sale 500"));
    let m = s.cmd(a, "TIENDA COMPRAR 1 aaaaaaaa1 500");
    assert_eq!((m.tienda().saldo(), m.tienda().abrir, m.tienda().mios.len()), (1500, false, 1), "{m:?}");
    // El mismo pedido otra vez (un doble clic, o se cortó antes de la respuesta).
    s.w.data(a, &PaqueteExtraCliente::Comando { texto: "TIENDA COMPRAR 2 aaaaaaaa2 200".into() }.bytes());
    let m = s.cmd(a, "TIENDA COMPRAR 2 aaaaaaaa2 200");
    assert_eq!(s.saldo("CTA1"), 1300, "{m:?}");
    assert!(s.comprar(a, 1, 500, "").dice("Ya es de tu cuenta"));

    // Puestos: los ve el cliente nuevo de al lado; el .exe viejo no recibe nada.
    let antes = s.u(a).clone();
    let ci = antes.ch.char_index;
    s.drain(b);
    s.drain(viejo);
    s.cmd(a, "TIENDA USAR 1");
    s.cmd(a, "TIENDA USAR 2");
    s.cmd(a, "TIENDA USAR 3"); // No es suyo.
    let ve = s.drain(b).aspectos(ci);
    assert_eq!(ve, [Aspecto { cuerpo: 560, ..Default::default() }, Aspecto { cuerpo: 560, arma: 60, ..Default::default() }]);
    assert!(s.drain(viejo).extras.is_empty());
    let u = s.u(a);
    assert_eq!((u.ch, u.invent.clone(), u.stats.clone()), (antes.ch, antes.invent.clone(), antes.stats.clone()));

    // Sin la armadura se ve sin ella; con otra clase de arma, el arma de verdad.
    let ui = s.ui(a);
    s.w.desequipar(ui, 1).unwrap();
    assert_eq!(s.drain(b).aspectos(ci), [Aspecto { arma: 60, ..Default::default() }]);
    // Muerto no se ve nada.
    s.w.user_die(ui);
    s.segundos(1);
    assert_eq!(s.drain(b).aspectos(ci).last(), Some(&Aspecto::default()));
}

#[test]
fn los_aspectos_quedan_guardados_y_los_ve_el_que_llega() {
    let mut s = Srv::nuevo();
    let a = s.pj(1, "Ana", true);
    s.vestir(a);
    s.regalar("CTA1", 900);
    let m = s.comprar(a, 5, 900, "");
    assert_eq!(m.tienda().mios.iter().map(|m| m.producto).collect::<Vec<_>>(), [1, 2, 3, 4]);
    for p in 1..=4 {
        s.cmd(a, &format!("TIENDA USAR {p}"));
    }
    s.salir(a);
    s.reiniciar();
    s.cuenta(20, 1, true);
    s.entrar(20, 1, "Ana");
    let ci = s.u(20).ch.char_index;
    let b = s.pj(2, "Bruno", true);
    let todo = Aspecto { cuerpo: 560, arma: 60, escudo: 40, casco: 41 };
    // Bruno llegó después: lo recibió al ver a Ana por primera vez.
    s.cmd(20, "TIENDA SACAR 4");
    assert_eq!(s.drain(b).aspectos(ci), [Aspecto { casco: 0, ..todo }]);
    let ui = s.ui(b);
    let uia = s.ui(20);
    let p = s.w.users[uia as usize].pos;
    s.w.make_user_char(false, ui, uia, p.map, p.x, p.y).unwrap();
    assert_eq!(s.drain(b).aspectos(ci), [Aspecto { casco: 0, ..todo }]);
}

#[test]
fn el_conjunto_descuenta_lo_que_ya_se_tiene() {
    let mut s = Srv::nuevo();
    let a = s.pj(1, "Ana", true);
    s.regalar("CTA1", 5000);
    s.comprar(a, 1, 500, "");
    let m = s.comprar(a, 2, 200, "");
    let c = m.tienda().producto(5).unwrap();
    assert_eq!((c.precio, c.estado), (400, estado::SE_PUEDE));
    let m = s.comprar(a, 5, 400, "");
    assert_eq!(s.saldo("CTA1"), 3900);
    assert!([1, 2, 3, 4, 5].iter().all(|&i| m.tienda().producto(i).unwrap().estado == estado::YA_LO_TIENE));
    assert!(s.comprar(a, 5, 900, "").dice("Ya es de tu cuenta"));
}

#[test]
fn un_aspecto_sin_usar_se_devuelve_por_un_dia() {
    let mut s = Srv::nuevo();
    let a = s.pj(1, "Ana", true);
    s.regalar("CTA1", 2000);
    let m = s.comprar(a, 1, 500, "");
    let c = m.tienda().compras[0].clone();
    assert_eq!((c.horas, c.devuelta, c.precio), (24, false, 500));
    let m = s.cmd(a, &format!("TIENDA DEVOLVER {}", c.id));
    assert_eq!((m.tienda().saldo(), m.tienda().mios.len(), m.tienda().compras[0].devuelta), (2000, 0, true), "{m:?}");
    // Dos veces no.
    s.cmd(a, &format!("TIENDA DEVOLVER {}", c.id));
    assert_eq!(s.saldo("CTA1"), 2000);
    // Usado, tampoco; ni pasado un día.
    let id = s.comprar(a, 1, 500, "").tienda().compras[0].id;
    s.cmd(a, "TIENDA USAR 1");
    s.cmd(a, "TIENDA SACAR 1");
    assert!(s.cmd(a, &format!("TIENDA DEVOLVER {id}")).dice("que no usaste"));
    let id = s.comprar(a, 2, 200, "").tienda().compras[0].id;
    s.w.premium.desfase_s = DIA + 1;
    assert!(s.cmd(a, &format!("TIENDA DEVOLVER {id}")).dice("24 horas"));
    // La compra de otro no se toca.
    let b = s.pj(2, "Bruno", true);
    s.w.premium.desfase_s = 0;
    assert!(s.cmd(b, &format!("TIENDA DEVOLVER {id}")).dice("no es de tu cuenta"));
    assert_eq!(s.saldo("CTA1"), 1300);
}

#[test]
fn cambiar_de_cabeza_y_de_genero() {
    let mut s = Srv::nuevo();
    let a = s.pj(1, "Ana", true);
    s.regalar("CTA1", 1000);
    let hombres = ao_protocol::tienda::cabezas(1, 1);
    let mujeres = ao_protocol::tienda::cabezas(1, 2);
    let (h, m2) = (hombres.start() + 3, mujeres.start() + 2);
    // Sólo cabezas de su raza y género.
    assert!(s.comprar(a, 6, 100, &m2.to_string()).dice("Elegí una cabeza"));
    assert!(s.comprar(a, 6, 100, "").dice("Elegí una cabeza"));
    let m = s.comprar(a, 6, 100, &h.to_string());
    assert_eq!((s.u(a).ch.head, s.u(a).orig_char.head, s.saldo("CTA1")), (h, h, 900), "{m:?}");
    // Muerto no se puede (y no se cobra).
    let ui = s.ui(a);
    s.w.user_die(ui);
    assert!(s.comprar(a, 7, 300, &m2.to_string()).dice("muerto"));
    s.w.revivir_usuario(ui);
    s.pasar_ms(6000);
    s.w.do_resucitar(ui).unwrap();
    s.drain(a);
    s.comprar(a, 7, 300, &m2.to_string());
    let u = s.u(a);
    assert_eq!((u.genero, u.ch.head, u.flags.desnudo == 1 && u.ch.body != 39), (2, m2, false));
    s.salir(a);
    s.cuenta(20, 1, true);
    s.entrar(20, 1, "Ana");
    assert_eq!((s.u(20).genero, s.u(20).ch.head, s.saldo("CTA1")), (2, m2, 600));
    // Cobrado y sin aplicar (se cayó en el medio): se termina al volver a entrar, una vez.
    s.salir(20);
    let p = ao_creditos::Pedido {
        cuenta: "CTA1",
        personaje: "Ana",
        producto: 7,
        nombre: "Genero",
        tipo: "Genero",
        precio: 300,
        pedido: "cortado00",
        datos: &h.to_string(),
    };
    s.w.premium.libro.as_mut().unwrap().comprar(&p, 5).unwrap();
    assert_eq!(s.w.premium_pendientes(), 1);
    for c in [21, 22] {
        s.cuenta(c, 1, true);
        s.entrar(c, 1, "Ana");
        assert_eq!((s.u(c).genero, s.u(c).ch.head, s.w.premium_pendientes()), (1, h, 0));
        s.salir(c);
    }
}

#[test]
fn cambiar_de_nombre_en_todos_lados() {
    let mut s = Srv::nuevo();
    std::fs::create_dir_all(s.save.join("Amigos")).unwrap();
    std::fs::write(s.save.join("Amigos/BRUNO.txt"), "Ana\r\n").unwrap();
    let (a, b) = (s.pj(1, "Ana", true), s.pj(2, "Bruno", true));
    s.regalar("CTA1", 2000);
    s.regalar("CTA2", 2000);
    assert_eq!(s.w.amigos_de("Bruno"), ["Ana"]);
    // Los que no se pueden no cobran nada.
    for (n, m) in [("Bruno", "Ya existe"), ("An4", "sólo letras"), ("ana", "Ya te llamás"), ("Eter", "reservado"), ("", "sólo letras"), ("../X", "sólo letras")] {
        let r = s.comprar(a, 8, 500, n);
        assert!(r.dice(m), "{n}: {r:?}");
    }
    assert_eq!(s.saldo("CTA1"), 2000);
    s.u(a).stats.gld = 777;
    let correo = "Ana";
    s.w.correo_guardar(correo, &[CartaGuardada { emisor: "Bruno".into(), texto: "hola".into(), ..Default::default() }]);
    let guilds = s.save.join("guilds");
    std::fs::create_dir_all(&guilds).unwrap();
    let clan = s.w.clan(1).unwrap();
    clan.set_leader("ANA");
    std::fs::write(
        guilds.join(format!("{}-members.mem", clan.guild_name)),
        "[INIT]\r\nNroMembers=2\r\n[Members]\r\nMember1=Bruno\r\nMember2=ANA\r\n",
    )
    .unwrap();
    s.w.bienes(1).unwrap().fichas.get_mut("ANA").unwrap().objetos = 7;
    let m = s.comprar(a, 8, 500, "Ana Maria");
    assert!(m.dice("ahora te llamás Ana Maria") && !s.jugando(a), "{m:?}");
    assert_eq!((s.saldo("CTA1"), s.w.premium_pendientes()), (1500, 0));
    // Vuelve a su lista de personajes con el nombre nuevo, y entra con lo que tenía.
    s.segundos(1);
    assert_eq!(s.drain(a).pjs, ["Ana Maria"]);
    assert!(!s.save.join("Charfile/ANA.chr").exists());
    s.entrar(a, 1, "Ana Maria");
    assert!(s.jugando(a));
    assert_eq!((s.u(a).stats.gld, s.u(a).name.clone()), (777, "Ana Maria".into()));
    assert_eq!(s.w.amigos_de("Bruno"), ["Ana Maria"]);
    assert_eq!((s.w.correo_leer("Ana Maria").len(), s.w.correo_leer("Ana").len()), (1, 0));
    let c = s.w.clan(1).unwrap();
    assert_eq!((c.get_leader(), c.get_member_list().unwrap()), ("Ana Maria".into(), vec!["BRUNO".to_string(), "ANA MARIA".into()]));
    let f = &s.w.bienes(1).unwrap().fichas;
    assert_eq!((f.len(), f["ANA MARIA"].nombre.as_str(), f["ANA MARIA"].objetos), (2, "Ana Maria", 7));
    // Otra vez, recién a los 30 días.
    assert!(s.comprar(a, 8, 500, "Otra").dice("en 30 días"));
    // El nombre viejo no lo puede tomar otra cuenta, ni con un personaje nuevo ni cambiándoselo.
    assert!(s.comprar(b, 8, 500, "Ana").dice("sigue reservado"));
    s.cuenta(30, 2, true);
    assert!(s.crear(30, 2, "Ana").dice("sigue reservado"));
    // La que lo dejó, sí; y cualquiera a los 90 días.
    s.cuenta(31, 1, true);
    s.crear(31, 1, "Ana");
    assert!(s.jugando(31));
    s.w.premium.desfase_s = 91 * DIA;
    s.salir(31);
    std::fs::remove_file(s.save.join("Charfile/ANA.chr")).unwrap();
    let m = s.comprar(b, 8, 500, "Ana");
    assert!(m.dice("ahora te llamás Ana"), "{m:?}");
}

#[test]
fn un_cambio_de_nombre_cortado_se_termina_al_arrancar() {
    let mut s = Srv::nuevo();
    let a = s.pj(1, "Ana", true);
    s.regalar("CTA1", 1500);
    s.salir(a);
    let cobrar = |s: &mut Srv, nuevo: &str, pedido: &str| {
        let p = ao_creditos::Pedido { cuenta: "CTA1", personaje: "Ana", producto: 8, nombre: "Nombre", tipo: "Nombre", precio: 500, pedido, datos: nuevo };
        s.w.premium.libro.as_mut().unwrap().comprar(&p, 5).unwrap();
    };
    cobrar(&mut s, "Beatriz", "cortado01");
    s.reiniciar();
    assert_eq!((s.w.premium_pendientes(), s.saldo("CTA1")), (0, 1000));
    assert_eq!(s.cuenta(20, 1, true).pjs, ["Beatriz"]);
    s.entrar(20, 1, "Beatriz");
    assert!(s.jugando(20));
    s.salir(20);
    // Si ya no se puede (no está el personaje), vuelven los créditos.
    cobrar(&mut s, "Carla", "cortado02");
    s.reiniciar();
    assert_eq!((s.w.premium_pendientes(), s.saldo("CTA1")), (0, 1000));
}

#[test]
fn pestanias_de_boveda() {
    let mut s = Srv::nuevo();
    let a = s.pj(1, "Ana", true);
    s.regalar("CTA1", 2000);
    let ui = s.ui(a) as usize;
    let llena = |s: &mut Srv, n: usize| {
        for o in s.w.users[ui].banco_invent.object[..n].iter_mut() {
            (o.obj_index, o.amount) = (1, 10_000);
        }
    };
    llena(&mut s, 40);
    s.w.users[ui].invent.object[0] = UserObj { obj_index: 38, amount: 5, equipped: 0, ..Default::default() };
    s.w.user_deposita_item(ui as i16, 1, 5);
    assert!(s.drain(a).dice("espacio"));
    let m = s.comprar(a, 10, 400, "");
    assert_eq!(m.beneficios(), Some((10, 80, 1)));
    s.w.user_deposita_item(ui as i16, 1, 5);
    assert_eq!(s.w.users[ui].banco_invent.object[40].obj_index, 38);
    assert!(s.comprar(a, 10, 400, "").beneficios().is_some());
    assert!(s.comprar(a, 10, 400, "").dice("todas las pestañas"));
    // Se guarda y vuelve; con el .exe viejo se ven las 40 de siempre y lo demás queda.
    s.salir(a);
    s.cuenta(20, 1, false);
    s.entrar(20, 1, "Ana");
    assert_eq!(s.u(20).banco_invent.max_slots, 40);
    s.salir(20);
    s.cuenta(21, 1, true);
    let m = s.entrar(21, 1, "Ana");
    assert_eq!((s.u(21).banco_invent.max_slots, s.u(21).banco_invent.object[40].obj_index, m.beneficios()), (120, 38, Some((10, 120, 1))));
    // El staff no puede devolver una pestaña con cosas adentro, ni con el jugador conectado.
    let g = s.pj(2, "Gema", true);
    s.u(g).flags.privilegios = player_type::DIOS;
    let id = s.w.premium.libro.as_ref().unwrap().compras("CTA1").unwrap()[0].id;
    assert!(s.cmd(g, &format!("DEVOLVER {id}")).dice("desconectado"));
    s.salir(21);
    assert!(s.cmd(g, &format!("DEVOLVER {id}")).dice("Listo"), "la tercera está vacía");
    assert!(s.cmd(g, &format!("DEVOLVER {}", id - 1)).dice("tiene cosas en esa pestaña"));
}

#[test]
fn un_lugar_mas_para_personajes_y_los_atajos() {
    let mut s = Srv::nuevo();
    let a = s.pj(1, "Ana", true);
    s.regalar("CTA1", 5000);
    let cnt = s.save.join("Cuentas/CTA1.cnt");
    let mut f = ProfileFile::load(&cnt);
    for i in 2..=10 {
        f.set("PJS", &format!("PJ{i}"), Some(&format!("Relleno{i}")));
    }
    f.set("PJS", "NumPjs", Some("10"));
    f.save(&cnt).unwrap();
    assert_eq!(s.cuenta(20, 1, true).beneficios(), Some((10, 40, 1)));
    assert!(s.crear(20, 1, "Once").dice("Ya tenés 10 personajes"));
    s.comprar(a, 9, 300, "");
    assert_eq!(s.comprar(a, 11, 150, "").beneficios(), Some((11, 40, 3)));
    assert!(s.comprar(a, 11, 150, "").dice("Ya es de tu cuenta"));
    s.crear(20, 1, "Once");
    assert!(s.jugando(20));
    for _ in 0..4 {
        s.comprar(a, 9, 300, "");
    }
    assert!(s.comprar(a, 9, 300, "").dice("todos los lugares"));
    assert_eq!(s.saldo("CTA1"), 5000 - 5 * 300 - 150);
}

/// D-551: los colgantes suman lo que dicen, de a uno, y sólo contra criaturas comunes.
#[test]
fn colgantes() {
    let mut s = Srv::nuevo();
    let a = s.pj(1, "Ana", true);
    s.regalar("CTA1", 400);
    for p in 13..=16 {
        s.comprar(a, p, 100, "");
    }
    let ui = s.ui(a);
    let pos = s.u(a).pos;
    // Una criatura cualquiera que se pueda atacar, con mucha vida y sin que sea de nadie.
    let ni = s.w.spawn_npc(553, pos, false, false).unwrap();
    let n = &mut s.w.npcs[ni as usize];
    (n.stats.min_hp, n.stats.max_hp, n.maestro_user, n.flags.reaparece_min) = (30_000_000, 30_000_000, 0, 0);
    // Golpes de puño: lo que baja la criatura contra lo que vuelve en vida y en maná.
    let pegar = |s: &mut Srv| {
        let vida = s.w.npcs[ni as usize].stats.min_hp;
        let (mut hp, mut mana) = (0, 0);
        for _ in 0..400 {
            let st = &mut s.u(a).stats;
            (st.max_hp, st.max_man, st.min_hp, st.min_man, st.user_atributos[0]) = (30_000, 30_000, 100, 100, 35);
            s.w.user_dano_npc(ui, ni).unwrap();
            let st = &s.u(a).stats;
            (hp, mana) = (hp + st.min_hp as i32 - 100, mana + st.min_man as i32 - 100);
        }
        s.drain(a);
        (vida - s.w.npcs[ni as usize].stats.min_hp, hp, mana)
    };
    let (_, hp, mana) = pegar(&mut s);
    assert_eq!((hp, mana), (0, 0), "sin colgante no vuelve nada");
    s.cmd(a, "TIENDA USAR 13");
    let (dano, hp, mana) = pegar(&mut s);
    assert!(dano > 400 && (hp - dano * 3 / 100).abs() <= 1 && mana == 0, "{dano} {hp} {mana}");
    // Ponerse otro saca el anterior.
    s.cmd(a, "TIENDA USAR 14");
    let (dano, hp, mana) = pegar(&mut s);
    assert!(hp == 0 && (mana - dano * 5 / 100).abs() <= 1, "{dano} {hp} {mana}");
    // Contra un jefe o la mascota de alguien, nada.
    s.w.npcs[ni as usize].flags.reaparece_min = 60;
    assert_eq!(pegar(&mut s).2, 0);
    s.w.npcs[ni as usize].flags.reaparece_min = 0;
    s.w.npcs[ni as usize].maestro_user = ui;
    assert_eq!(pegar(&mut s).2, 0);
    s.w.npcs[ni as usize].maestro_user = 0;

    // Oro: 5 % más, contando lo que no llega a una moneda.
    let oro = |s: &mut Srv, da: i32| -> i32 {
        let mut n = s.w.npcs[ni as usize].clone();
        (n.give_gld, n.flags.reaparece_min, n.name) = (da, 60, "Jefe".into());
        let antes = s.u(a).stats.gld;
        assert!((0..10).all(|_| s.w.repartir_oro_de_jefe(&n, ui).unwrap()));
        s.u(a).stats.gld - antes
    };
    assert_eq!(oro(&mut s, 110), 1100);
    s.cmd(a, "TIENDA USAR 15");
    let con = oro(&mut s, 110);
    assert!((1154..=1155).contains(&con), "{con}");

    // Botín: lo que cae 20 de cada 100 veces pasa a caer 21.
    let caen = |s: &mut Srv| (0..60_000).filter(|_| s.w.cae_objeto(20, ui)).count();
    let sin = caen(&mut s);
    s.cmd(a, "TIENDA USAR 16");
    let con = caen(&mut s);
    assert!((11_700..12_300).contains(&sin) && (12_300..12_900).contains(&con), "{sin} {con}");
}

#[test]
fn comandos_del_staff() {
    let mut s = Srv::nuevo();
    let (a, g) = (s.pj(1, "Ana", true), s.pj(2, "Gema", true));
    for c in ["CREDITOS Ana", "DARCREDITOS Ana 500 porque sí", "DEVOLVER 1"] {
        assert!(s.cmd(g, c).dice("Comando desconocido"), "{c}");
    }
    s.u(g).flags.privilegios = player_type::SEMI_DIOS; // Tampoco.
    assert!(s.cmd(g, "DARCREDITOS Ana 500 porque sí").dice("Comando desconocido"));
    s.u(g).flags.privilegios = player_type::DIOS;
    assert!(s.cmd(g, "DARCREDITOS Ana 500").dice("Va así"));
    assert!(s.cmd(g, "DARCREDITOS Nadie 500 x").dice("No encontré"));
    s.cmd(a, "TIENDA");
    assert!(s.cmd(g, "DARCREDITOS Ana 4000 prueba con amigos").dice("Ana tiene 4000 créditos"));
    let m = s.drain(a);
    assert!(m.dice("Recibiste 4000 créditos: prueba con amigos") && m.tienda().regalo == 4000);
    // Pasó el tope del día: se avisa. Y también desconectado.
    s.salir(a);
    assert!(s.cmd(g, "DARCREDITOS Ana 2000 otra").dice("ya dio 6000 créditos hoy"));
    // Sacar no deja en negativo.
    assert!(s.cmd(g, "DARCREDITOS Ana -9999 me pasé").dice("Ana tiene 0 créditos"));
    assert!(s.cmd(g, "CREDITOS Ana").dice("Cuenta CTA1: 0 créditos"));
    let log = std::fs::read(s.save.join("logs/Creditos.log")).unwrap();
    assert_eq!(String::from_utf8_lossy(&log).lines().count(), 3);
}

#[test]
fn apagada_no_queda_nada() {
    let mut s = Srv::con("[premium]\nactivo = false");
    let a = s.pj(1, "Ana", true);
    assert!(s.w.premium.libro.is_none() && !s.save.join("creditos.db").exists());
    let m = s.cmd(a, "TIENDA");
    assert!(m.dice("no está habilitado") && m.extras.iter().all(|p| !matches!(p, PaqueteExtra::Tienda(_))));
    assert_eq!(s.w.users[s.ui(a) as usize].banco_invent.max_slots, 40);
}

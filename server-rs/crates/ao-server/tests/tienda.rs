//! La tienda por créditos (D-550): comprar una sola vez, aspectos que no cambian las estadísticas,
//! cambios de cabeza, género y nombre en todos lados, pestañas de la bóveda, lugares para personajes,
//! devoluciones y comandos del staff, sobre los datos reales y con el cliente nuevo de verdad.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};

use ao_creditos::Bolsillo;
use ao_data::consts::player_type;
use ao_data::objs::ObjData;
use ao_data::tienda::load_tienda_from;
use ao_game::correo::CartaGuardada;
use ao_game::user::{User, UserObj};
use ao_game::world::{NetCmd, World};
use ao_protocol::tienda::{estado, Aspecto, Tienda};
use ao_protocol::{decode_server, ByteQueue, ClientPacket, DecodedServer, PaqueteExtra, PaqueteExtraCliente, ServerPacket};
use ao_server::config::Config;
use vb6compat::ini::ProfileFile;

#[path = "partes/cofre.rs"]
mod cofre;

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
const CATALOGO: &str = "[INIT]\nNumProductos=34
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
[PRODUCTO16]\nNombre=Buscador\nTipo=Colgante\nPrecio=100\nEfecto=Botin\nCuanto=5
[PRODUCTO17]\nNombre=Foto\nTipo=Foto\nPrecio=600
[PRODUCTO18]\nNombre=Coraza\nTipo=Armadura\nPrecio=100\nCuerpo=570\nCuerpoBajo=571\nClase=Metal
[PRODUCTO19]\nNombre=Manto\nTipo=Armadura\nPrecio=100\nCuerpo=572\nCuerpoBajo=573\nClase=Tela
[PRODUCTO20]\nNombre=Heraldo\nTipo=Arma\nPrecio=200\nArma=1001\nObjetos=2
[PRODUCTO21]\nNombre=Rosas\nTipo=Arma\nPrecio=300\nArma=1020\nObjetos=2,164
[PRODUCTO22]\nNombre=Cara de Premium\nTipo=Cabeza\nPrecio=250\nClase=Premium
[PRODUCTO23]\nNombre=Cara de la tienda\nTipo=Cabeza\nPrecio=400\nClase=Tienda
[PRODUCTO24]\nNombre=Premium\nTipo=Premium\nPrecio=500
[PRODUCTO25]\nNombre=Bosque\nTipo=Armadura\nPrecio=400\nCuerpo=1001\nCuerpoBajo=1002\nObjetos=357,1210
[PRODUCTO26]\nNombre=Luna\nTipo=Escudo\nPrecio=200\nEscudo=1012\nObjetos=133,995,1661
[PRODUCTO27]\nNombre=León\nTipo=Casco\nPrecio=300\nCasco=1001\nObjetos=601
[PRODUCTO28]\nNombre=Ciervo\nTipo=Montura\nPrecio=500\nCuerpo=1101\nCuerpoBajo=1102
[PRODUCTO29]\nNombre=Lobo\nTipo=Montura\nPrecio=500\nCuerpo=1103\nCuerpoBajo=1104
[PRODUCTO30]\nNombre=Pirata\nTipo=Barca\nPrecio=400\nCuerpo=1151
[PRODUCTO31]\nNombre=Pegaso\nTipo=Montura\nPrecio=1000\nCuerpo=1121\nCuerpoBajo=1122
[PRODUCTO32]\nNombre=Leviatan\nTipo=Barca\nPrecio=800\nCuerpo=1171
[PRODUCTO33]\nNombre=Manual I\nTipo=Manual\nPrecio=30\nCuanto=10\nHoras=10
[PRODUCTO34]\nNombre=Manual III\nTipo=Manual\nPrecio=100\nCuanto=25\nHoras=10\n";

const DIA: i64 = 86_400;

struct Srv {
    w: World,
    toml: String,
    save: PathBuf,
    reloj: Arc<AtomicU32>,
    /// Bytes recibidos por cada conexión que todavía no se miraron.
    pend: std::collections::HashMap<i32, Vec<u8>>,
    /// La última tienda de cada conexión: las siguientes traen sólo lo que cambió.
    tiendas: std::collections::HashMap<i32, Tienda>,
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
    /// El cuerpo de cada uno.
    cuerpos: Vec<i16>,
    /// Los productos que viajaron en cada `Tienda` (en `extras` está completa, como la arma el cliente).
    viajaron: Vec<Vec<i16>>,
    /// (personaje, arma en la mano) de cada `CharacterCreate` y `CharacterChange`.
    armas: Vec<(i16, i16)>,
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

    /// La ropa y su skin que se avisaron de cuando ese personaje va montado.
    fn jinetes(&self, de: i16) -> Vec<(i16, i16)> {
        self.extras.iter().filter_map(|p| if let PaqueteExtra::Jinete { char_index, ropa, aspecto } = p { (*char_index == de).then_some((*ropa, *aspecto)) } else { None }).collect()
    }

    /// Las caras que se avisaron de ese personaje.
    fn caras(&self, de: i16) -> Vec<i32> {
        self.extras.iter().filter_map(|p| if let PaqueteExtra::CaraDe { char_index, id } = p { (*char_index == de).then_some(*id) } else { None }).collect()
    }

    /// Los dibujos que llegaron: (id, parte, bytes).
    fn dibujos(&self) -> Vec<(i32, u8, usize)> {
        self.extras.iter().filter_map(|p| if let PaqueteExtra::CaraDibujo { id, parte, datos } = p { Some((*id, *parte, datos.len())) } else { None }).collect()
    }

    fn cara_mia(&self) -> Option<(i32, bool)> {
        self.extras.iter().rev().find_map(|p| if let PaqueteExtra::CaraMia { id, puesta, .. } = p { Some((*id, *puesta)) } else { None })
    }

    /// Cómo va la foto: servicio, estado, cuántas quedan, dibujos y aviso.
    fn foto(&self) -> (bool, u8, u8, u8, &str) {
        let f = self.extras.iter().rev().find_map(|p| match p {
            PaqueteExtra::CaraFoto { servicio, estado, quedan, dibujos, aviso } => Some((*servicio, *estado, *quedan, *dibujos, aviso.as_str())),
            _ => None,
        });
        f.unwrap_or_else(|| panic!("no llegó la foto: {self:?}"))
    }

    /// Horas de Premium y lo que cuesta suelta una cara de Premium y una de la tienda.
    fn premium(&self) -> Option<(i32, i32, i32)> {
        self.extras.iter().rev().find_map(|p| match p {
            PaqueteExtra::Premium { horas, cara_premium, cara_tienda } => Some((*horas, *cara_premium, *cara_tienda)),
            _ => None,
        })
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
        Srv { w, toml, save, reloj, pend: Default::default(), tiendas: Default::default() }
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
        self.crear_con(conn, k, nombre, 1)
    }

    fn crear_con(&mut self, conn: i32, k: i32, nombre: &str, cabeza: i16) -> Salida {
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
                cabeza,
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
        let espada = busca(&|o| o.name == "Espada Larga");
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
                        ServerPacket::AddPJ { name_user, body, .. } => {
                            out.pjs.push(name_user);
                            out.cuerpos.push(body);
                        }
                        ServerPacket::CharacterCreate { char_index, weapon, .. } | ServerPacket::CharacterChange { char_index, weapon, .. } => out.armas.push((char_index, weapon)),
                        _ => {}
                    }
                    i += n;
                }
                DecodedServer::Extra(mut p, n) => {
                    if let PaqueteExtra::Tienda(t) = &mut p {
                        out.viajaron.push(t.productos.iter().map(|p| p.id).collect());
                        if matches!(out.extras.last(), Some(PaqueteExtra::ColoresTienda { parcial: true, .. })) {
                            t.completar(self.tiendas.get_mut(&conn).unwrap());
                        }
                        self.tiendas.insert(conn, (**t).clone());
                    }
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
    assert!(t.abrir && t.saldo() == 0 && t.productos.len() == 34 && t.mios.is_empty());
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

/// D-591: el efecto de fondo es el del arma de verdad: lo ve el que está y el que llega, sigue con un aspecto puesto
/// y se apaga con el arma guardada o muerto.
#[test]
fn el_efecto_del_arma_es_el_de_la_que_se_lleva() {
    use ao_protocol::brillo::Brillo;
    let mut s = Srv::nuevo();
    let (a, b) = (s.pj(1, "Ana", true), s.pj(2, "Bruno", true));
    let viejo = s.pj(3, "Viejo", false);
    s.vestir(a);
    s.regalar("CTA1", 5000);
    let (ui, ci) = (s.ui(a), s.u(a).ch.char_index);
    let brillos = |m: &Salida| -> Vec<Brillo> {
        m.extras.iter().filter_map(|p| if let PaqueteExtra::Brillo { char_index, brillo } = p { (*char_index == ci).then_some(*brillo) } else { None }).collect()
    };
    let arma = |s: &mut Srv, nombre: &str| -> Brillo {
        let oi = (1..=s.w.data.objs.num()).find(|&i| s.w.obj(i).is_ok_and(|o| o.name == nombre)).unwrap();
        let o = s.w.obj(oi).unwrap().clone();
        let u = &mut s.w.users[ui as usize];
        u.invent.object[1].obj_index = oi;
        u.invent.weapon_eqp_obj_index = oi;
        u.ch.weapon_anim = o.weapon_anim;
        s.w.refresh_user_char(ui);
        o.brillo
    };
    s.drain(b);
    let astral = arma(&mut s, "Espada Astral");
    assert_eq!(astral.nivel, 5);
    assert_eq!(brillos(&s.drain(b)), [astral]);
    // Con otra espada encima se sigue viendo el de la Astral, y no se manda de nuevo.
    s.comprar(a, 2, 200, "");
    s.cmd(a, "TIENDA USAR 2");
    let m = s.drain(b);
    assert_eq!((m.aspectos(ci).len(), brillos(&m)), (1, vec![]));
    // El que llega.
    let (uib, p) = (s.ui(b), s.w.users[ui as usize].pos);
    s.w.make_user_char(false, uib, ui, p.map, p.x, p.y).unwrap();
    assert_eq!(brillos(&s.drain(b)), [astral]);
    // El Báculo de Larzüll no tiene (en el VB6 brillaba por su dibujo), y se avisa.
    assert_eq!((arma(&mut s, "Báculo de Larzüll"), brillos(&s.drain(b))), (Brillo::default(), vec![Brillo::default()]));
    let argentum = arma(&mut s, "Espada Argentum");
    s.drain(b);
    s.w.user_die(ui);
    s.segundos(1);
    assert!(argentum.nivel > 0);
    assert_eq!(brillos(&s.drain(b)), [Brillo::default()]);
    assert!(s.drain(viejo).extras.is_empty());
}

/// D-586: un aspecto sólo tapa las piezas de su clase, y se puede tener puesto uno de cada una.
#[test]
fn cada_aspecto_tapa_solo_su_clase() {
    let mut s = Srv::nuevo();
    let a = s.pj(1, "Ana", true);
    let b = s.pj(2, "Bruno", true);
    s.vestir(a);
    s.regalar("CTA1", 5000);
    for (p, precio) in [(18, 100), (19, 100), (2, 200), (12, 200)] {
        s.comprar(a, p, precio, "");
        s.cmd(a, &format!("TIENDA USAR {p}"));
    }
    let (ui, ci) = (s.ui(a), s.u(a).ch.char_index);
    assert_eq!(s.w.users[ui as usize].premium.puestos.len(), 4);
    let ve = |s: &mut Srv, arma: &str, ropa: &str| {
        let busca = |n: &str| (1..=s.w.data.objs.num()).find(|&i| s.w.obj(i).is_ok_and(|o| o.name == n)).unwrap();
        let (ia, ir) = (busca(arma), busca(ropa));
        let (anim, cuerpo) = (s.w.obj(ia).unwrap().weapon_anim, s.w.obj(ir).unwrap().ropaje);
        let u = &mut s.w.users[ui as usize];
        (u.invent.armour_eqp_obj_index, u.invent.weapon_eqp_obj_index) = (ir, ia);
        (u.ch.body, u.ch.weapon_anim) = (cuerpo, anim);
        s.w.refresh_user_char(ui);
        s.segundos(1);
        s.drain(b).aspectos(ci).last().map(|v| (v.cuerpo, v.arma))
    };
    assert_eq!(ve(&mut s, "Espada Larga", "Armadura de Cuero"), Some((570, 60)));
    assert_eq!(ve(&mut s, "Báculo Arcano", "Túnica de Mago"), Some((572, 61)));
    // Sin aspecto de hacha ni de nada parecido, el arma de verdad.
    assert_eq!(ve(&mut s, "Hacha de Batalla", "Túnica de Mago"), Some((572, 0)));
    // P-313: la mejor túnica de tienda (la que da el Battle) y la mejor de sastre. Con otra arma cada vez: si no cambia nada, no se avisa.
    assert_eq!(ve(&mut s, "Báculo Arcano", "Túnica de Druida"), Some((572, 61)));
    assert_eq!(ve(&mut s, "Hacha de Batalla", "Túnica Dorada"), Some((572, 0)));
    // Ponerse otro de la misma clase saca al anterior y deja el de la otra.
    s.comprar(a, 1, 500, "");
    s.cmd(a, "TIENDA USAR 1");
    let puestos = &s.w.users[ui as usize].premium.puestos;
    assert!(puestos.contains(&1) && !puestos.contains(&18) && !puestos.contains(&19), "{puestos:?}");
}

/// D-596: cada arma con su aspecto. El de esa arma le gana al de todas las espadas y las demás siguen con el suyo.
#[test]
fn cada_arma_con_su_aspecto() {
    let mut s = Srv::nuevo();
    let (a, b) = (s.pj(1, "Ana", true), s.pj(2, "Bruno", true));
    s.vestir(a);
    s.regalar("CTA1", 5000);
    let m = s.cmd(a, "TIENDA");
    let t = m.tienda();
    let sobre = |id: i16| t.producto(id).unwrap().sobre.clone();
    assert_eq!((sobre(20), sobre(21), sobre(2)), (vec!["Espada Larga".to_string()], vec!["Espada Larga".into(), "Espada Corta".into()], vec![]));
    let (ui, ci) = (s.ui(a), s.u(a).ch.char_index);
    let ve = |s: &mut Srv, arma: &str| {
        let ia = (1..=s.w.data.objs.num()).find(|&i| s.w.obj(i).is_ok_and(|o| o.name == arma)).unwrap();
        let anim = s.w.obj(ia).unwrap().weapon_anim;
        let u = &mut s.w.users[ui as usize];
        (u.invent.weapon_eqp_obj_index, u.ch.weapon_anim) = (ia, anim);
        s.w.refresh_user_char(ui);
        s.segundos(1);
        s.drain(b).aspectos(ci).last().map(|v| v.arma)
    };
    for (p, precio) in [(2, 200), (20, 200)] {
        s.comprar(a, p, precio, "");
        s.cmd(a, &format!("TIENDA USAR {p}"));
    }
    assert_eq!(ve(&mut s, "Espada Larga"), Some(1001));
    assert_eq!(ve(&mut s, "Espada Corta"), Some(60));
    // Otro para la misma arma saca al anterior y deja el de todas las espadas.
    s.comprar(a, 21, 300, "");
    s.cmd(a, "TIENDA USAR 21");
    assert_eq!(s.w.users[ui as usize].premium.puestos, [2, 21]);
    assert_eq!((ve(&mut s, "Espada Corta"), ve(&mut s, "Espada Larga")), (Some(1020), None), "los dos son del mismo dibujo");
    assert_eq!(ve(&mut s, "Daga"), Some(0));
}

/// D-631: lo mismo con la ropa, los escudos y los cascos: el de esa pieza le gana al de todas y en las demás no se ve.
#[test]
fn cada_prenda_con_su_aspecto() {
    let mut s = Srv::nuevo();
    let (a, b) = (s.pj(1, "Ana", true), s.pj(2, "Bruno", true));
    s.vestir(a);
    s.regalar("CTA1", 5000);
    let (ui, ci) = (s.ui(a), s.u(a).ch.char_index);
    let ve = |s: &mut Srv, ropa: i16, escudo: i16, casco: i16| {
        let (r, e, c) = (s.w.obj(ropa).unwrap().ropaje, s.w.obj(escudo).unwrap().shield_anim, s.w.obj(casco).unwrap().casco_anim);
        let u = &mut s.w.users[ui as usize];
        (u.invent.armour_eqp_obj_index, u.invent.escudo_eqp_obj_index, u.invent.casco_eqp_obj_index) = (ropa, escudo, casco);
        (u.ch.body, u.ch.shield_anim, u.ch.casco_anim) = (r, e, c);
        s.w.refresh_user_char(ui);
        s.segundos(1);
        s.drain(b).aspectos(ci).last().map(|v| (v.cuerpo, v.escudo, v.casco))
    };
    for (p, precio) in [(25, 400), (26, 200), (27, 300)] {
        s.comprar(a, p, precio, "");
        s.cmd(a, &format!("TIENDA USAR {p}"));
    }
    // 357 Túnica de Druida, 133 Escudo Imperial, 601 Yelmo; 519 Túnica Dorada, 657 Escudo Real, 1604 Yelmo de Hierro.
    assert_eq!(ve(&mut s, 357, 133, 601), Some((1001, 1012, 1001)));
    assert_eq!(ve(&mut s, 519, 657, 1604), Some((0, 0, 0)));
    // Con el de todas las telas y el de todos los escudos, los de esas piezas se siguen viendo en las suyas.
    for (p, precio) in [(19, 100), (3, 200)] {
        s.comprar(a, p, precio, "");
        s.cmd(a, &format!("TIENDA USAR {p}"));
    }
    assert_eq!(ve(&mut s, 519, 657, 1604), Some((572, 40, 0)));
    assert_eq!(ve(&mut s, 357, 1661, 601), Some((1001, 1012, 1001)));
}

/// D-633: el de montura se ve montado y el de barca navegando, sobre cualquiera de ellas. La ropa vuelve al bajar.
#[test]
fn los_aspectos_de_montura_y_de_barca() {
    let mut s = Srv::nuevo();
    let (a, b) = (s.pj(1, "Ana", true), s.pj(2, "Bruno", true));
    s.vestir(a);
    s.regalar("CTA1", 5000);
    let (ui, ci) = (s.ui(a), s.u(a).ch.char_index);
    for (p, precio) in [(1, 500), (28, 500), (29, 500), (30, 400)] {
        s.comprar(a, p, precio, "");
        s.cmd(a, &format!("TIENDA USAR {p}"));
    }
    // Uno de montura saca al otro, y no molesta al de la ropa ni al de la barca.
    assert_eq!(s.w.users[ui as usize].premium.puestos, [1, 29, 30]);
    let ropa = s.u(a).ch.body;
    let ve = |s: &mut Srv, montando: u8, navegando: u8, oi: i16| {
        let cuerpo = if oi > 0 { s.w.obj(oi).unwrap().ropaje } else { ropa };
        let u = &mut s.w.users[ui as usize];
        (u.flags.montando, u.flags.navegando, u.ch.body) = (montando, navegando, cuerpo);
        (u.invent.montura_obj_index, u.invent.barco_obj_index) = (oi * montando as i16, oi * navegando as i16);
        s.w.refresh_user_char(ui);
        s.segundos(1);
        s.drain(b).aspectos(ci).last().map(|v| v.cuerpo)
    };
    // 1342 Montura (Altos), 2084 León Blanco (Altos); 474 Barca, 476 Galeón, 2088 Fragata de Guerra.
    assert_eq!(ve(&mut s, 1, 0, 1342), Some(1103));
    assert_eq!(ve(&mut s, 0, 0, 0), Some(560));
    assert_eq!(ve(&mut s, 1, 0, 2084), Some(1103));
    assert_eq!(ve(&mut s, 0, 1, 476), Some(1151));
    assert_eq!(ve(&mut s, 0, 0, 0), Some(560));
    assert_eq!(ve(&mut s, 0, 1, 2088), Some(1151));
    // Muerto en el agua es la barca de los fantasmas.
    s.w.users[ui as usize].flags.muerto = 1;
    s.w.users[ui as usize].ch.body = 87;
    s.w.refresh_user_char(ui);
    s.segundos(1);
    assert_eq!(s.drain(b).aspectos(ci).last().map(|v| v.cuerpo), Some(0));
}

/// D-642: arriba de la montura los demás ven la ropa y la skin de cada uno, también si se cambia sin bajarse.
#[test]
fn montado_se_ve_la_ropa_propia() {
    let mut s = Srv::nuevo();
    let (a, b) = (s.pj(1, "Ana", true), s.pj(2, "Bruno", true));
    s.vestir(a);
    s.regalar("CTA1", 5000);
    let (ui, ci) = (s.ui(a), s.u(a).ch.char_index);
    s.comprar(a, 1, 500, "");
    s.cmd(a, "TIENDA USAR 1");
    s.segundos(1);
    assert_eq!(s.drain(b).jinetes(ci), []);
    let puesta = s.u(a).invent.armour_eqp_obj_index;
    let ropa = s.w.obj(puesta).unwrap().ropaje;
    let monta = s.w.obj(2084).unwrap().ropaje;
    let u = &mut s.w.users[ui as usize];
    (u.flags.montando, u.ch.body, u.invent.montura_obj_index, u.invent.montura_slot) = (1, monta, 2084, 10);
    (u.invent.object[9].obj_index, u.invent.object[9].amount) = (2084, 1);
    s.w.refresh_user_char(ui);
    assert_eq!(s.drain(b).jinetes(ci), [(ropa, 560)]);
    // Se saca la armadura: sigue montado, y ahora se lo ve sin ropa. Se la pone de nuevo, igual.
    s.enviar(a, &ClientPacket::EquipItem { item_slot: 1 });
    assert_eq!(s.u(a).invent.armour_eqp_obj_index, 0);
    assert_eq!(s.u(a).ch.body, monta);
    let v = s.drain(b).jinetes(ci);
    assert!(v.len() == 1 && v[0].0 != ropa && v[0].0 > 0 && v[0].1 == 0, "{v:?}");
    s.enviar(a, &ClientPacket::EquipItem { item_slot: 1 });
    assert_eq!((s.u(a).ch.body, s.drain(b).jinetes(ci)), (monta, vec![(ropa, 560)]));
    // El que llega después también lo ve, y a pie no se avisa nada.
    let c = s.pj(3, "Carla", true);
    s.drain(c);
    let (uc, p) = (s.ui(c), s.u(a).pos);
    s.w.make_user_char(false, uc, ui, p.map, p.x, p.y).unwrap();
    assert_eq!(s.drain(c).jinetes(ci), [(ropa, 560)]);
    // Un GM invisible deja de ser una montura y vuelve sin bajarse: se avisa otra vez.
    s.drain(b);
    s.w.do_admin_invisible(ui);
    assert_eq!(s.drain(b).jinetes(ci), []);
    s.w.do_admin_invisible(ui);
    assert_eq!((s.u(a).ch.body, s.drain(b).jinetes(ci)), (monta, vec![(ropa, 560)]));
    // Sale montado: en la lista de personajes está a pie, con su ropa, y al entrar sigue arriba.
    s.salir(a);
    let l = s.cuenta(20, 1, true);
    assert_eq!((l.pjs, l.cuerpos), (vec!["Ana".to_string()], vec![ropa]));
    s.entrar(20, 1, "Ana");
    let (a, ui) = (20, s.ui(20));
    let ci = s.u(a).ch.char_index;
    assert_eq!((s.u(a).ch.body, s.u(a).flags.montando), (monta, 1));
    s.drain(b);
    let u = &mut s.w.users[ui as usize];
    (u.flags.montando, u.ch.body, u.invent.montura_obj_index) = (0, ropa, 0);
    s.w.refresh_user_char(ui);
    s.segundos(1);
    assert_eq!(s.drain(b).jinetes(ci), []);
}

/// D-640: con una montura o una barca premium se anda apenas más rápido, y el control de velocidad lo sabe.
#[test]
fn las_premium_van_un_poco_mas_rapido() {
    let mut s = Srv::nuevo();
    let a = s.pj(1, "Ana", true);
    s.regalar("CTA1", 5000);
    let ui = s.ui(a);
    for (p, precio) in [(30, 400), (31, 1000), (32, 800)] {
        s.comprar(a, p, precio, "");
    }
    // Un canal de agua de diez baldosas.
    let w = &s.w;
    let mar = |m: i16, x: i16, y: i16| w.legal_pos(m, x, y, true, false).unwrap_or(false) && w.tile(m, x, y).unwrap().trigger == 0;
    let (m, x, y) = (1..=120)
        .flat_map(|m| (15..85).flat_map(move |y| (15..75).map(move |x| (m, x, y))))
        .find(|&(m, x, y)| w.data.maps.get(m as usize).is_some() && (0..10).all(|d| mar(m, x + d, y)))
        .unwrap();
    // Cuántos pasos de 120 acepta, cada `ms`.
    let pasos = |s: &mut Srv, x: i16, ms: u32, barca: bool| {
        s.w.warp_user_char(ui, m, x + 4, y, false).unwrap();
        let u = &mut s.w.users[ui as usize];
        (u.flags.navegando, u.flags.montando, u.ch.body) = (barca as u8, !barca as u8, if barca { 84 } else { 416 });
        (u.invent.barco_obj_index, u.invent.montura_obj_index) = if barca { (474, 0) } else { (0, 1342) };
        s.pasar_ms(5000);
        (0..120)
            .filter(|i| {
                s.pasar_ms(ms);
                let antes = s.u(a).pos;
                s.enviar(a, &ClientPacket::Walk { heading: if (i / 3) % 2 == 0 { 2 } else { 4 } });
                s.u(a).pos != antes
            })
            .count()
    };
    // 222 ms a pie: con la barca premium, 211. El servidor deja un margen.
    s.cmd(a, "TIENDA USAR 30");
    assert_eq!(pasos(&mut s, x, 201, true), 120);
    let comun = pasos(&mut s, x, 191, true);
    assert!(comun < 120, "{comun}");
    s.cmd(a, "TIENDA USAR 32");
    assert_eq!(s.w.users[ui as usize].premium.puestos, [32]);
    assert_eq!(pasos(&mut s, x, 191, true), 120);
    let hack = pasos(&mut s, x, 150, true);
    assert!(hack < 110, "{hack}");
}

/// Lo que está a la venta de verdad: nada mal escrito, y cada aspecto se ve en objetos que existen.
#[test]
fn el_catalogo_de_verdad() {
    let s = Srv::nuevo();
    let f = datos_combinados().join("Dat/Tienda.dat");
    let t = load_tienda_from(&ProfileFile::load(&f));
    assert!(t.problemas.is_empty(), "{:?}", t.problemas);
    let armas: Vec<_> = t.productos.iter().filter(|p| !p.objetos.is_empty()).collect();
    assert!(armas.len() > 200, "{}", armas.len());
    for p in &armas {
        for &oi in &p.objetos {
            assert!(p.tapa(oi, s.w.obj(oi).unwrap()), "{}: el objeto {oi} no lo puede llevar", p.nombre);
        }
    }
    // D-633: las de montura y las de barca tienen un cuerpo que el cliente dibuja como tal.
    use ao_data::tienda::Tipo;
    use ao_protocol::cuerpos::{es_barca, es_montura, PREMIUM_BARCA, PREMIUM_MONTURA};
    let de = |q: Tipo| t.productos.iter().filter(move |p| p.tipo == q);
    assert!(de(Tipo::Montura).count() == 5 + 3 + 4 + 5 && de(Tipo::Montura).all(|p| p.cuerpo.iter().all(|&c| es_montura(c))));
    assert!(de(Tipo::Barca).count() == 5 + 3 + 4 && de(Tipo::Barca).all(|p| es_barca(p.cuerpo[0])));
    // D-640: las premium lo dicen, y las que no lo son no prometen nada.
    let premium = |p: &ao_data::tienda::Producto| PREMIUM_MONTURA.contains(&p.cuerpo[0]) || PREMIUM_BARCA.contains(&p.cuerpo[0]);
    assert_eq!(de(Tipo::Montura).chain(de(Tipo::Barca)).filter(|p| premium(p)).count(), 8);
    assert!(de(Tipo::Montura).chain(de(Tipo::Barca)).all(|p| premium(p) == p.descripcion.contains('%')));
    // Lo primero que se ganó jugando también se vendió como skin; lo de D-659, sólo jugando. D-666: desde el 31/12/2026 se venden
    // las barcas y no las monturas, que se siguen viendo al que las compró.
    assert!((624..=632).all(|c| t.productos.iter().any(|p| p.cuerpo.contains(&c))));
    assert!((633..=637).all(|c| es_montura(c) && !t.productos.iter().any(|p| p.cuerpo.contains(&c))));
    let (ayer, hoy) = (20_817, 20_818);
    let se_vende = |id: i16, dia: i64| t.productos.iter().any(|p| p.id == id && p.se_vende(dia));
    assert!((350..=355).all(|id| se_vende(id, ayer) && se_vende(id, hoy) == (id >= 353)));
    assert!((340..=344).chain(364..=368).all(|id| se_vende(id, hoy)));
    // D-656: los manuales, y nunca más del 25 %.
    let manuales: Vec<_> = de(Tipo::Manual).map(|p| (p.id, p.precio, p.cuanto, p.horas)).collect();
    assert_eq!(manuales, [(776, 300, 10, 10), (777, 500, 15, 10), (778, 1000, 25, 10)]);
    let nombres: std::collections::HashSet<_> = armas.iter().map(|p| &p.nombre).collect();
    assert_eq!(nombres.len(), armas.len(), "dos aspectos con el mismo nombre");
}

/// D-666: el que compró una de las monturas que ya no se venden la conserva, la usa y le compra colores; los demás no la ven.
#[test]
fn la_skin_que_no_se_vende_mas_sigue_siendo_del_que_la_compro() {
    let mut s = Srv::nuevo();
    s.w.data.tienda = load_tienda_from(&ProfileFile::load(&datos_combinados().join("Dat/Tienda.dat")));
    let vencida = s.w.data.tienda.productos.iter().position(|p| p.id == 350).unwrap();
    let (a, b) = (s.pj(1, "Ana", true), s.pj(2, "Bruno", true));
    s.regalar("CTA1", 1000);
    s.regalar("CTA2", 1000);
    let hasta = s.w.data.tienda.productos[vencida].hasta.take();
    s.comprar(a, 350, 400, "");
    assert_eq!(s.saldo("CTA1"), 600);
    // Vencida hace años, sea cual sea el día en que corre la prueba.
    s.w.data.tienda.productos[vencida].hasta = hasta.map(|h| h - 3650);
    assert!(s.cmd(b, "TIENDA").tienda().producto(350).is_none());
    assert!(s.comprar(b, 350, 400, "").dice("Eso ya no está a la venta"));
    assert_eq!(s.saldo("CTA2"), 1000);
    assert!(s.cmd(a, "TIENDA").tienda().producto(350).is_some());
    s.comprar(a, 350, 100, "4");
    assert_eq!(s.saldo("CTA1"), 500);
    s.cmd(a, "TIENDA USAR 350 4");
    assert_eq!(s.u(a).premium.puestos, [350]);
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

/// D-609: el color de un aspecto que se tiene se cambia gratis, se guarda y lo ven los clientes al día; los demás, como se dibujó.
#[test]
fn cada_aspecto_en_el_color_elegido() {
    use ao_protocol::tienda::tinte;
    let mut s = Srv::nuevo();
    let (a, b, c) = (s.pj(1, "Ana", true), s.pj(2, "Bruno", true), s.pj(3, "Carla", true));
    let uc = s.ui(c);
    s.w.users[uc as usize].cliente_nuevo_version = ao_protocol::extra::VERSION_COLORES - 1;
    s.vestir(a);
    // El conjunto sale 900, y todos los colores de sus cuatro piezas, tres cuartos más.
    s.regalar("CTA1", 1575);
    s.comprar(a, 5, 1575, "TODOS");
    let ci = s.u(a).ch.char_index;
    let colores = |m: &Salida| m.extras.iter().rev().find_map(|p| if let PaqueteExtra::Colores(l) = p { Some(l.clone()) } else { None });
    s.drain(b);
    s.drain(c);
    let m = s.cmd(a, "TIENDA USAR 2 4");
    assert_eq!((colores(&m), s.saldo("CTA1")), (Some(vec![(2, 4)]), 0));
    let liso = Aspecto { arma: 60, ..Default::default() };
    let azul = Aspecto { arma: tinte::con(60, 4), ..Default::default() };
    assert_eq!(s.drain(b).aspectos(ci).last(), Some(&azul));
    assert_eq!(s.drain(c).aspectos(ci), [liso]);
    // Otro color con el aspecto puesto; uno que no existe o de algo que no es suyo no cambia nada.
    s.cmd(a, "TIENDA USAR 2 7");
    s.cmd(a, "TIENDA USAR 2 8");
    s.cmd(a, "TIENDA USAR 12 3");
    assert_eq!(s.drain(b).aspectos(ci).last(), Some(&Aspecto { arma: tinte::con(60, 7), ..Default::default() }));
    // Se lo acuerda aunque se lo saque, y al volver a entrar.
    s.cmd(a, "TIENDA SACAR 2");
    s.cmd(a, "TIENDA USAR 4 1");
    s.salir(a);
    s.reiniciar();
    s.cuenta(20, 1, true);
    s.entrar(20, 1, "Ana");
    assert_eq!(s.u(20).premium.colores.clone().into_iter().collect::<Vec<_>>(), [(2, 7), (4, 1)]);
    s.cuenta(21, 2, true);
    s.entrar(21, 2, "Bruno");
    let (b, ci) = (21, s.u(20).ch.char_index);
    s.cmd(20, "TIENDA USAR 2");
    let ve = Aspecto { arma: tinte::con(60, 7), casco: tinte::con(41, 1), ..Default::default() };
    assert_eq!(s.drain(b).aspectos(ci).last(), Some(&ve));
    // El 0 vuelve al original.
    let m = s.cmd(20, "TIENDA USAR 2 0");
    assert_eq!((colores(&m), s.drain(b).aspectos(ci).last()), (Some(vec![(4, 1)]), Some(&Aspecto { arma: 60, ..ve })));
}

/// D-639: la skin viene como se dibujó; cada color se compra aparte y más barato, o todo junto.
#[test]
fn los_colores_de_una_skin_se_compran_aparte() {
    use ao_protocol::tienda::Colores;
    let mut s = Srv::nuevo();
    let (a, b) = (s.pj(1, "Ana", true), s.pj(2, "Bruno", true));
    s.vestir(a);
    s.regalar("CTA1", 5000);
    let de = |m: &Salida, id: i16| m.extras.iter().rev().find_map(|p| if let PaqueteExtra::ColoresTienda { colores, .. } = p { colores.iter().find(|c| c.producto == id).copied() } else { None }).unwrap();
    // El arma sale 200: un color, 50; con todos, 350.
    let m = s.cmd(a, "TIENDA");
    assert_eq!(de(&m, 2), Colores { producto: 2, uno: 50, todos: 350, tiene: 0 });
    assert_eq!((de(&m, 5).uno, de(&m, 5).todos), (0, 1575));
    assert!(s.comprar(a, 5, 900, "3").dice("como se dibujó o con todos"));
    // Con el precio de la skin sola no se llevan los colores.
    assert!(s.comprar(a, 2, 200, "TODOS").dice("ahora sale 350"));
    let m = s.comprar(a, 2, 200, "");
    assert_eq!(de(&m, 2), Colores { producto: 2, uno: 50, todos: 150, tiene: 0 });
    let ci = s.u(a).ch.char_index;
    s.drain(b);
    assert!(s.cmd(a, "TIENDA USAR 2 4").dice("todavía no es tuyo"));
    assert_eq!((s.drain(b).aspectos(ci), s.u(a).premium.puestos.len()), (vec![], 0));
    for mal in ["8", "0", "azul"] {
        assert!(s.comprar(a, 2, 50, mal).dice("No se entendió"));
    }
    let m = s.comprar(a, 2, 50, "4");
    assert_eq!((de(&m, 2).tiene, s.saldo("CTA1")), (1 << 4, 4750));
    assert!(s.comprar(a, 2, 50, "4").dice("ya es tuyo"));
    // La skin no se devuelve sin sus colores; el color sin usar, sí, y deja de tenerlo.
    let compra = |m: &Salida, n: &str| m.tienda().compras.iter().find(|c| c.nombre.ends_with(n) && !c.devuelta).unwrap().id;
    let (skin, color) = (compra(&m, "Filo"), compra(&m, "(Azul)"));
    assert!(s.cmd(a, &format!("TIENDA DEVOLVER {skin}")).dice("Primero devolvé los colores"));
    let m = s.cmd(a, &format!("TIENDA DEVOLVER {color}"));
    assert_eq!((de(&m, 2).tiene, s.saldo("CTA1")), (0, 4800));
    let m = s.comprar(a, 2, 50, "4");
    let color = compra(&m, "(Azul)");
    // Puesta como se dibujó no gasta el color; puesta de azul, sí.
    s.cmd(a, "TIENDA USAR 2");
    assert!(!s.w.premium.libro.as_ref().unwrap().compra(color as i64).unwrap().unwrap().usada);
    s.cmd(a, "TIENDA USAR 2 4");
    assert!(s.cmd(a, &format!("TIENDA DEVOLVER {color}")).dice("Sólo se devuelve"));
    // Los que faltan: seis de 50 salen más que todos juntos.
    let m = s.comprar(a, 2, 150, "TODOS");
    assert_eq!(de(&m, 2), Colores { producto: 2, uno: 50, todos: 0, tiene: 0xFE });
    assert!(s.comprar(a, 2, 0, "TODOS").dice("todos sus colores"));
    // Una skin con un color, de una vez. El conjunto descuenta las piezas y los colores que ya tiene.
    let m = s.comprar(a, 4, 250, "7");
    assert_eq!((de(&m, 4).tiene, de(&m, 4).todos), (1 << 7, 150));
    assert_eq!((m.tienda().producto(5).unwrap().precio, de(&m, 5).todos), (700, 700 + 375 + 150 + 150));
    // Al volver a entrar lleva lo que tenía.
    s.salir(a);
    s.reiniciar();
    s.cuenta(20, 1, true);
    s.entrar(20, 1, "Ana");
    assert_eq!(s.u(20).premium.colores.clone().into_iter().collect::<Vec<_>>(), [(2, 4)]);
}

/// D-639: después de la primera vez viajan sólo los productos que cambiaron.
#[test]
fn la_tienda_manda_lo_que_cambio() {
    let mut s = Srv::nuevo();
    let a = s.pj(1, "Ana", true);
    s.regalar("CTA1", 5000);
    let ver = |m: &Salida| (m.extras.iter().rev().find_map(|p| if let PaqueteExtra::ColoresTienda { parcial, .. } = p { Some(*parcial) } else { None }).unwrap(), m.viajaron.last().unwrap().clone());
    let (parcial, todos) = ver(&s.cmd(a, "TIENDA"));
    assert!(!parcial && todos.len() > 5);
    assert_eq!(ver(&s.comprar(a, 2, 200, "")), (true, vec![2]));
    // Con otra pieza más, el conjunto sale lo que falta.
    assert_eq!(ver(&s.comprar(a, 1, 500, "")), (true, vec![1, 5]));
    assert_eq!(ver(&s.cmd(a, "TIENDA USAR 2")), (true, vec![]));
    assert_eq!(ver(&s.cmd(a, "TIENDA")), (false, todos));
    // Uno sin actualizar recibe todo, como siempre.
    let ui = s.ui(a);
    s.w.users[ui as usize].cliente_nuevo_version = ao_protocol::extra::VERSION_COLORES_TIENDA - 1;
    assert!(s.cmd(a, "TIENDA USAR 2").viajaron[0].len() > 5);
}

/// D-610: el `.exe` viejo conoce 32 armas; con otro número corta la lectura del paquete.
#[test]
fn el_exe_viejo_ve_un_arma_que_conoce() {
    let mut s = Srv::nuevo();
    for o in s.w.data.objs.objs.iter().filter(|o| o.obj_type == 2 && o.weapon_anim > 32) {
        assert_ne!(s.w.data.objs.arma_del_exe(o.weapon_anim), 2, "{} no tiene AnimViejo", o.name);
    }
    let (a, nuevo, viejo) = (s.pj(1, "Ana", true), s.pj(2, "Bruno", true), s.pj(3, "Vera", false));
    s.vestir(a);
    let (ui, ci) = (s.ui(a), s.u(a).ch.char_index);
    s.drain(nuevo);
    s.drain(viejo);
    for (arma, exe) in [(97, 1), (174, 23), (30_000, 2), (23, 23)] {
        s.u(a).ch.weapon_anim = arma;
        s.w.refresh_user_char(ui);
        assert_eq!(s.drain(nuevo).armas.last(), Some(&(ci, arma)));
        assert_eq!(s.drain(viejo).armas.last(), Some(&(ci, exe)));
        // Y al aparecer en su pantalla.
        let (v, p) = (s.ui(viejo), s.u(a).pos);
        s.w.make_user_char(false, v, ui, p.map, p.x, p.y).unwrap();
        assert_eq!(s.drain(viejo).armas, [(ci, exe)]);
    }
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

/// D-646: lo que abarató otra compra se devuelve después de esa otra.
#[test]
fn primero_se_devuelve_lo_que_salio_mas_barato() {
    let mut s = Srv::nuevo();
    let a = s.pj(1, "Ana", true);
    s.regalar("CTA1", 5000);
    let p1 = s.comprar(a, 1, 500, "").tienda().compras[0].id;
    let p2 = s.comprar(a, 2, 200, "").tienda().compras[0].id;
    let cj = s.comprar(a, 5, 400, "").tienda().compras[0].id;
    for id in [p1, p2] {
        assert!(s.cmd(a, &format!("TIENDA DEVOLVER {id}")).dice("primero devolvé esa compra"));
    }
    assert_eq!(s.saldo("CTA1"), 3900);
    for id in [cj, p2, p1] {
        s.cmd(a, &format!("TIENDA DEVOLVER {id}"));
    }
    assert_eq!(s.saldo("CTA1"), 5000);
    // Los colores sueltos y después todos.
    let skin = s.comprar(a, 2, 200, "").tienda().compras[0].id;
    let ids: Vec<_> = (1..=6).map(|c| s.comprar(a, 2, 50, &c.to_string()).tienda().compras[0].id).collect();
    let todos = s.comprar(a, 2, 50, "TODOS").tienda().compras[0].id;
    for id in &ids {
        assert!(s.cmd(a, &format!("TIENDA DEVOLVER {id}")).dice("primero devolvé esa compra"));
    }
    assert!(s.cmd(a, &format!("TIENDA DEVOLVER {skin}")).dice("Primero devolvé los colores"));
    assert_eq!(s.saldo("CTA1"), 4450);
    for id in [todos].iter().chain(&ids).chain([&skin]) {
        s.cmd(a, &format!("TIENDA DEVOLVER {id}"));
    }
    assert_eq!(s.saldo("CTA1"), 5000);
    // Un color que no abarató nada se devuelve aunque después se compren todos y se usen.
    s.comprar(a, 2, 200, "");
    let rojo = s.comprar(a, 2, 50, "1").tienda().compras[0].id;
    s.comprar(a, 2, 150, "TODOS");
    s.cmd(a, "TIENDA USAR 2 3");
    s.cmd(a, &format!("TIENDA DEVOLVER {rojo}"));
    assert_eq!(s.saldo("CTA1"), 4650);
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
    // C-280: las nuevas de su raza y género, de cualquier clase; las de otra raza, no.
    let clase = s.u(a).clase;
    let ajena = ao_protocol::tienda::cabeza_de_clase(2, 1, clase).unwrap();
    assert!(s.comprar(a, 6, 100, &ajena.to_string()).dice("Elegí una cabeza"));
    let otra = ao_protocol::tienda::cabeza_de_clase(1, 1, clase % 10 + 1).unwrap();
    s.regalar("CTA1", 100);
    s.comprar(a, 6, 100, &otra.to_string());
    assert_eq!((s.u(a).ch.head, s.saldo("CTA1")), (otra, 1000));
    let m = s.comprar(a, 6, 100, &h.to_string());
    assert_eq!((s.u(a).ch.head, s.u(a).orig_char.head, s.saldo("CTA1")), (h, h, 900), "{m:?}");
    // Muerto no se puede (y no se cobra).
    let ui = s.ui(a);
    s.w.user_die(ui);
    assert!(s.comprar(a, 7, 300, &m2.to_string()).dice("muerto"));
    s.w.dar_vida(ui).unwrap();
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
    // D-589: la 121 no tiene dibujo: al entrar pasa a la primera de su raza.
    let ruta = s.save.join("Charfile/ANA.chr");
    let chr = String::from_utf8_lossy(&std::fs::read(&ruta).unwrap()).into_owned();
    assert!(chr.contains(&format!("Head={h}")), "{chr}");
    std::fs::write(&ruta, chr.replace(&format!("Head={h}"), "Head=121")).unwrap();
    s.cuenta(23, 1, true);
    s.entrar(23, 1, "Ana");
    assert_eq!((s.u(23).ch.head, s.u(23).orig_char.head), (1, 1));
}

/// D-626: las caras de siempre, las de Premium y las de la tienda.
#[test]
fn las_caras_van_por_nivel_y_premium_dura_30_dias() {
    // De un humano: la de guerrero es de Premium y la de mago, de la tienda.
    const GUERRERO: i16 = 43;
    const CLERIGO: i16 = 41;
    const MAGO: i16 = 42;
    let mut s = Srv::nuevo();
    let a = s.pj(1, "Ana", true);
    s.regalar("CTA1", 3000);
    // Cada una en lo suyo.
    assert!(s.comprar(a, 22, 250, &MAGO.to_string()).dice("Esa cara es de la tienda"));
    assert!(s.comprar(a, 23, 400, &GUERRERO.to_string()).dice("Esa cara es de Premium"));
    assert!(s.comprar(a, 23, 400, "2").dice("Esa cara es de siempre"));
    assert_eq!(s.saldo("CTA1"), 3000);
    s.comprar(a, 22, 250, &GUERRERO.to_string());
    assert_eq!((s.u(a).ch.head, s.saldo("CTA1")), (GUERRERO, 2750));
    s.comprar(a, 23, 400, &MAGO.to_string());
    assert_eq!((s.u(a).ch.head, s.saldo("CTA1")), (MAGO, 2350));
    s.salir(a);

    // Al crear: sin Premium sólo las de siempre.
    assert_eq!(s.cuenta(11, 1, true).premium(), Some((0, 250, 400)));
    assert!(s.crear_con(11, 1, "Berta", GUERRERO).dice("Esa cara es de Premium"));
    s.salir(11);
    s.cuenta(12, 1, true);
    assert!(s.crear_con(12, 1, "Berta", MAGO).dice("se compra en la Tienda"));
    s.salir(12);

    // Con Premium: 75 créditos por semana, y las de Premium gratis.
    s.cuenta(13, 1, true);
    s.entrar(13, 1, "Ana");
    let m = s.comprar(13, 24, 500, "");
    assert_eq!((m.premium(), s.saldo("CTA1")), (Some((720, 250, 400)), 2350 - 500 + 75), "{m:?}");
    let p = m.tienda().producto(22).unwrap().clone();
    assert_eq!((p.precio, p.antes), (0, 250));
    assert_eq!([22, 23].map(|k| m.tienda().producto(k).unwrap().clase), [2, 3], "el cliente muestra las caras de ese nivel");
    assert!(s.comprar(13, 22, 250, &CLERIGO.to_string()).dice("ahora sale 0"));
    s.comprar(13, 22, 0, &CLERIGO.to_string());
    assert_eq!((s.u(13).ch.head, s.saldo("CTA1")), (CLERIGO, 1925));
    // La de la tienda se paga igual.
    assert_eq!(s.cmd(13, "TIENDA").tienda().producto(23).unwrap().precio, 400);
    s.salir(13);
    s.cuenta(14, 1, true);
    assert!(s.crear_con(14, 1, "Carla", MAGO).dice("se compra en la Tienda"));
    s.salir(14);
    s.cuenta(15, 1, true);
    s.crear_con(15, 1, "Carla", GUERRERO);
    assert_eq!((s.jugando(15), s.u(15).ch.head), (true, GUERRERO));
    s.salir(15);

    // Las semanas: una vez cada una aunque entre varias veces, y las que no entró también.
    for (k, (dias, saldo)) in [(6, 1925), (7, 2000), (8, 2000), (29, 2150)].into_iter().enumerate() {
        s.w.premium.desfase_s = dias * DIA + 60;
        s.cuenta(16 + k as i32, 1, true);
        s.entrar(16 + k as i32, 1, "Ana");
        assert_eq!(s.saldo("CTA1"), saldo, "día {dias}");
        s.salir(16 + k as i32);
    }
    // Comprado antes de que termine, se suma.
    s.cuenta(20, 1, true);
    s.entrar(20, 1, "Ana");
    assert!(s.cmd(20, "TIENDA").tienda().producto(24).unwrap().descripcion.contains("Te queda 1 día:"));
    let m = s.comprar(20, 24, 500, "");
    assert_eq!((m.premium().map(|p| p.0 / 24), s.saldo("CTA1")), (Some(31), 1650), "le quedaba casi un día, y la semana nueva todavía no empezó");
    s.salir(20);
    s.w.premium.desfase_s = 31 * DIA;
    s.cuenta(21, 1, true);
    s.entrar(21, 1, "Ana");
    assert_eq!(s.saldo("CTA1"), 1725);
    s.salir(21);
    // Vencido: las caras que tenían quedan, y para cambiarla se paga.
    s.w.premium.desfase_s = 61 * DIA;
    assert_eq!(s.cuenta(22, 1, true).premium(), Some((0, 250, 400)));
    s.entrar(22, 1, "Ana");
    assert_eq!((s.u(22).ch.head, s.saldo("CTA1")), (CLERIGO, 1950));
    assert_eq!(s.cmd(22, "TIENDA").tienda().producto(22).unwrap().precio, 250);
    // Con el cambio de género va una de siempre.
    let mujer = ao_protocol::tienda::cabeza_de_clase(1, 2, 3).unwrap();
    assert!(s.comprar(22, 7, 300, &mujer.to_string()).dice("no viene con el cambio de género"));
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
    // Al cliente nuevo la lista le llega enseguida (D-654).
    assert_eq!(m.pjs, ["Ana Maria"]);
    s.segundos(1);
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

/// D-648: /ANAME cambia el nombre también en la cuenta (el VB6 dejaba al jugador sin su personaje), y
/// /APASS y /AEMAIL ya no dicen que cambiaron algo que no sirve para entrar.
#[test]
fn aname_cambia_el_nombre_en_la_cuenta() {
    let mut s = Srv::nuevo();
    let (a, _b) = (s.pj(1, "Ana", true), s.pj(2, "Bruno", true));
    let gm = s.gm(3, "Gandalfo");
    s.u(a).stats.gld = 777;
    s.salir(a);
    s.w.correo_guardar("Ana", &[CartaGuardada { emisor: "Bruno".into(), texto: "hola".into(), ..Default::default() }]);
    let aname = |s: &mut Srv, n: &str| s.enviar(gm, &ClientPacket::AlterName { user_name: "Ana".into(), new_name: n.into() });
    // Los permisos van por nombre: al staff no.
    std::fs::copy(s.save.join("Charfile/BRUNO.chr"), s.save.join("Charfile/ETER.chr")).unwrap();
    let r = s.enviar(gm, &ClientPacket::AlterName { user_name: "Eter".into(), new_name: "Otro".into() });
    assert!(r.dice("Los permisos del staff") && s.save.join("Charfile/ETER.chr").exists(), "{r:?}");
    std::fs::remove_file(s.save.join("Charfile/ETER.chr")).unwrap();
    // Anotado en un torneo: la devolución va al nombre nuevo.
    s.w.torneos.actual = Some(ao_game::torneos::Torneo { inscripcion: 300, inscriptos: vec!["Ana".into()], ..Default::default() });
    for (n, m) in [("An4", "sólo letras"), ("../X", "sólo letras"), ("Eter", "reservado"), ("Bruno", "Ya existe")] {
        let r = aname(&mut s, n);
        assert!(r.dice(m), "{n}: {r:?}");
        assert!(s.save.join("Charfile/ANA.chr").exists());
    }
    let r = aname(&mut s, "Ana Maria");
    assert!(r.dice("Ana ahora se llama Ana Maria"), "{r:?}");
    assert!(!s.save.join("Charfile/ANA.chr").exists());
    assert_eq!(s.w.correo_leer("Ana Maria").len(), 1);
    assert_eq!(s.cuenta(20, 1, true).pjs, ["Ana Maria"]);
    s.entrar(20, 1, "Ana Maria");
    assert!(s.jugando(20));
    assert_eq!(s.u(20).stats.gld, 777);

    let archivos = |s: &Srv| ["Charfile/BRUNO.chr", "Cuentas/CTA2.cnt"].map(|f| std::fs::read(s.save.join(f)).unwrap());
    let antes = archivos(&s);
    let r = s.enviar(gm, &ClientPacket::AlterPassword { user_name: "Bruno".into(), copy_from: "Ana Maria".into() });
    assert!(r.dice("La contraseña es de la cuenta"), "{r:?}");
    let r = s.enviar(gm, &ClientPacket::AlterMail { user_name: "Bruno".into(), new_mail: "otro@example.com".into() });
    assert!(r.dice("El mail es de la cuenta"), "{r:?}");
    assert!(archivos(&s) == antes);
    // El servidor se apaga con el torneo abierto.
    s.w.gmb_unload_frm_main();
    assert_eq!(vb6compat::ini::get_var(&s.save.join("Charfile/ANA MARIA.chr"), "STATS", "GLD"), "1077");
    assert!(!s.save.join("Charfile/ANA.chr").exists());
}

#[test]
fn un_cambio_de_nombre_cortado_se_termina_al_arrancar() {
    // D-645: las cartas de un personaje borrado no son del que toma su nombre.
    let mut s = Srv::nuevo();
    let u = s.pj(3, "Ulia", true);
    s.regalar("CTA3", 500);
    s.w.correo_guardar("Ulises", &[CartaGuardada { emisor: "Subastador".into(), texto: "x".into(), oro: 900, ..Default::default() }]);
    assert!(s.comprar(u, 8, 500, "Ulises").dice("ahora te llamás Ulises"));
    s.segundos(1);
    assert!(s.save.join("Charfile/ULISES.chr").exists() && s.w.correo_leer("Ulises").is_empty());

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

/// D-656: suman a lo que da una criatura, no se suman entre sí y sólo corren cazando.
#[test]
fn manuales_de_experiencia() {
    let mut s = Srv::nuevo();
    let a = s.pj(1, "Ana", true);
    s.regalar("CTA1", 1000);
    let ui = s.ui(a);
    let pos = s.u(a).pos;
    let ni = s.w.spawn_npc(553, pos, false, false).unwrap();
    // `n` golpes a una criatura que da un punto por punto de daño: el daño y la experiencia.
    let pegar = |s: &mut Srv, n: usize| {
        let mut t = (0, 0);
        for _ in 0..n {
            let c = &mut s.w.npcs[ni as usize];
            (c.stats.min_hp, c.stats.max_hp, c.maestro_user, c.flags.reaparece_min) = (30_000_000, 30_000_000, 0, 60);
            (c.give_exp, c.flags.exp_count) = (30_000_000, 30_000_000);
            let elu = s.w.elu_nivel(45);
            let st = &mut s.u(a).stats;
            (st.max_hp, st.min_hp, st.elv, st.elu, st.exp, st.user_atributos[0]) = (30_000, 30_000, 45, elu, 0.0, 35);
            s.w.user_dano_npc(ui, ni).unwrap();
            t = (t.0 + 30_000_000 - s.w.npcs[ni as usize].stats.min_hp, t.1 + s.u(a).stats.exp as i32);
        }
        t
    };
    let quedan = |s: &mut Srv| s.u(a).premium.manuales.quedan.iter().map(|(&p, &q)| (p, q)).collect::<Vec<_>>();
    let (dano, exp) = pegar(&mut s, 200);
    assert_eq!(dano, exp);
    assert!(s.comprar(a, 33, 30, "").dice("Manual I (30 créditos). Listo"));
    assert!(s.drain(a).msgs.is_empty());
    let (dano, exp) = pegar(&mut s, 200);
    assert!((exp - dano * 11 / 10).abs() <= 1, "{dano} {exp}");
    assert!(s.drain(a).msgs.iter().any(|m| m.starts_with("Has ganado ") && m.ends_with(" del manual).")));
    // El mejor va primero y el otro espera: nunca pasa de 25.
    s.comprar(a, 34, 100, "");
    let (dano, exp) = pegar(&mut s, 200);
    assert!((exp - dano * 5 / 4).abs() <= 1, "{dano} {exp}");
    // Corre un minuto desde el último golpe, por más golpes que haya.
    assert_eq!(quedan(&mut s), [(10, 36_000), (25, 36_000)]);
    s.segundos(300);
    assert_eq!(quedan(&mut s), [(10, 36_000), (25, 35_940)]);
    for _ in 0..200 {
        pegar(&mut s, 3);
        s.segundos(2);
    }
    assert_eq!(quedan(&mut s)[1], (25, 35_540));
    // La tienda dice lo que queda y hasta cuánto se junta. No se devuelve.
    let de = |s: &mut Srv, id: i16| s.cmd(a, "TIENDA").tienda().producto(id).unwrap().clone();
    assert!(de(&mut s, 34).descripcion.ends_with(" Te quedan 9 h 53 min."));
    s.comprar(a, 34, 100, "");
    s.comprar(a, 34, 100, "");
    let p = de(&mut s, 34);
    assert_eq!((p.estado, p.motivo.as_str()), (estado::NO, "Te quedan 29 h 53 min: se juntan hasta 30 h."));
    let saldo = s.saldo("CTA1");
    assert!(s.comprar(a, 34, 100, "").dice("se juntan hasta 30 h"));
    assert!(s.cmd(a, "TIENDA DEVOLVER 1").dice("Sólo se devuelve"));
    s.u(a).flags.privilegios = player_type::DIOS;
    assert!(s.cmd(a, "DEVOLVER 1").dice("ya están en el personaje"));
    s.u(a).flags.privilegios = player_type::USER;
    assert_eq!(s.saldo("CTA1"), saldo);
    // Se termina uno y sigue el otro.
    s.u(a).premium.manuales.quedan.insert(25, 603);
    pegar(&mut s, 1);
    s.segundos(5);
    assert!(s.drain(a).dice("Te quedan 10 min de caza con tu manual de +25 %"));
    s.u(a).premium.manuales.quedan.insert(25, 2);
    s.segundos(5);
    assert!(s.drain(a).dice("Se terminó tu manual de +25 % de experiencia. Ahora sigue el de +10 %, con 10 h."));
    let queda = quedan(&mut s);
    assert_eq!(queda, [(10, 35_997)]);
    // Con el nivel máximo no gasta.
    s.w.users[ui as usize].stats.elv = s.w.nivel_maximo();
    assert_eq!(s.cmd(a, "TIENDA").tienda().producto(33).unwrap().motivo, "Ya tenés el nivel máximo.");
    s.u(a).stats.elv = 45;

    // Queda guardado. Uno que se cobró y no llegó a aplicarse se aplica al entrar, una sola vez.
    s.salir(a);
    let cobrar = |s: &mut Srv, pedido: &str| {
        let p = ao_creditos::Pedido { cuenta: "CTA1", personaje: "Ana", producto: 34, nombre: "Manual III", tipo: "Manual", precio: 100, pedido, datos: "" };
        let c = s.w.premium.libro.as_mut().unwrap().comprar(&p, 5).unwrap();
        let ao_creditos::Comprado::Hecha(id) = c else { panic!("{c:?}") };
        id
    };
    let id = cobrar(&mut s, "cortado001");
    s.reiniciar();
    let conn = 11;
    s.cuenta(conn, 1, true);
    assert!(s.entrar(conn, 1, "Ana").dice("Tu manual suma 25 % de experiencia al cazar: te quedan 10 h."));
    let tiene = |s: &mut Srv, c: i32| s.u(c).premium.manuales.quedan.iter().map(|(&p, &q)| (p, q)).collect::<Vec<_>>();
    assert_eq!(tiene(&mut s, conn), [(10, 35_997), (25, 36_000)]);
    s.salir(conn);
    // Con el personaje ya guardado y la compra sin marcar, no se repite.
    let otra = cobrar(&mut s, "cortado002");
    assert!(otra > id);
    let ch = s.save.join("Charfile/ANA.chr");
    let mut f = ProfileFile::load(&ch);
    f.set("MANUALES", "Compra", Some(&otra.to_string()));
    f.save(&ch).unwrap();
    s.cuenta(13, 1, true);
    s.entrar(13, 1, "Ana");
    assert_eq!(tiene(&mut s, 13), [(10, 35_997), (25, 36_000)]);
    assert!(s.w.premium.libro.as_ref().unwrap().pendientes(&["Manual"]).unwrap().is_empty());
    // El que suma menos espera, y se lo dice.
    assert!(s.comprar(13, 33, 30, "").dice("empieza cuando se termine el de +25 %"));
    assert_eq!(tiene(&mut s, 13)[0], (10, 71_997));
    // Con el libro restaurado de una copia, los números de compra vuelven más atrás: la que se paga ahora se da igual.
    s.salir(13);
    let mut f = ProfileFile::load(&ch);
    f.set("MANUALES", "Compra", Some("9999"));
    f.save(&ch).unwrap();
    s.cuenta(14, 1, true);
    s.entrar(14, 1, "Ana");
    s.comprar(14, 34, 100, "");
    assert_eq!(tiene(&mut s, 14)[1], (25, 72_000));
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

impl Srv {
    fn gm(&mut self, k: i32, nombre: &str) -> i32 {
        let c = self.pj(k, nombre, true);
        self.u(c).flags.privilegios = player_type::ADMIN;
        c
    }

    /// Todo seguido y leído de a 8192 bytes, como llega de un cliente de verdad.
    fn poner_cara_de_golpe(&mut self, gm: i32, nombre: &str, c: &ao_protocol::cara::Cara) -> Salida {
        let b: Vec<u8> = c.comandos(nombre).into_iter().flat_map(|texto| PaqueteExtraCliente::Comando { texto }.bytes()).collect();
        for x in b.chunks(8192) {
            self.w.data(gm, x);
        }
        self.drain(gm)
    }

    /// Lo que hace la ventana de `/CARA nombre`.
    fn poner_cara(&mut self, gm: i32, nombre: &str, c: &ao_protocol::cara::Cara) -> Salida {
        let cmds = c.comandos(nombre);
        let (ultimo, partes) = cmds.split_last().unwrap();
        for p in partes {
            let s = self.cmd(gm, p);
            assert!(s.msgs.is_empty(), "{s:?}");
        }
        self.cmd(gm, ultimo)
    }

    fn archivos_de_caras(&self) -> usize {
        let d = std::fs::read_dir(self.save.join("Caras"));
        d.into_iter().flatten().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "cara")).count()
    }
}

/// D-553: se compra, la pone el staff y la ven todos menos el `.exe` viejo.
#[test]
fn la_cara_propia_la_pone_el_staff_y_la_ven_todos() {
    let mut s = Srv::nuevo();
    let gm = s.gm(1, "Jefe");
    let (ana, beto, viejo) = (s.pj(2, "Ana", true), s.pj(3, "Beto", true), s.pj(4, "Viejo", false));
    s.regalar("CTA2", 1300);
    let ci = s.u(ana).ch.char_index;
    s.drain(ana);

    // Comprarla no cambia nada todavía: espera al staff, que se entera.
    let o = s.comprar(ana, 17, 600, "");
    assert!(o.dice("Pasale a alguien del staff una foto") && o.caras(ci).is_empty(), "{o:?}");
    let p = o.tienda().producto(17).unwrap();
    assert!(p.estado == estado::NO && p.motivo.contains("Ya la compraste"));
    assert!(s.comprar(ana, 17, 600, "").dice("Ya la compraste") && s.saldo("CTA2") == 700);
    assert!(s.drain(gm).dice("Ana (cuenta CTA2) compró su cara propia"));
    assert!(s.cmd(gm, "CARA PENDIENTES").dice("Ana (cuenta CTA2), compra"));

    let c = ao_protocol::cara::de_prueba(true);
    let o = s.poner_cara(gm, "ana", &c);
    assert!(o.dice("Listo: ana ya tiene su cara (compra"), "{o:?}");
    let de_ana = s.drain(ana);
    assert_eq!((de_ana.cara_mia(), de_ana.caras(ci)), (Some((1, true)), vec![1]));
    assert!(de_ana.dice("¡Tu cara ya está!"));
    assert_eq!(s.drain(beto).caras(ci), [1]);
    assert!(s.drain(viejo).extras.is_empty());
    // Ya está hecha: no se devuelve, y se puede comprar otra.
    let t = s.cmd(ana, "TIENDA");
    assert!(t.tienda().compras[0].horas == 0 && t.tienda().producto(17).unwrap().estado == estado::SE_PUEDE);
    assert!(s.cmd(gm, "CARA PENDIENTES").dice("No hay caras para hacer"));

    // El dibujo se pide; lo que no existe viene vacío, y no más de diez por segundo.
    assert_eq!(s.cmd(beto, "CARA PEDIR 1 0").dibujos(), [(1, 0, c.cabeza.bytes().len())]);
    assert_eq!(s.cmd(beto, "CARA PEDIR 1 1").dibujos(), [(1, 1, c.retrato.as_ref().unwrap().bytes().len())]);
    assert_eq!(s.cmd(beto, "CARA PEDIR 99 0").dibujos(), [(99, 0, 0)]);
    assert!(s.cmd(beto, "CARA PEDIR 1 7").extras.is_empty());
    let mas = (0..20).filter(|_| !s.cmd(beto, "CARA PEDIR 1 0").dibujos().is_empty()).count();
    assert_eq!(mas, 7);
    s.segundos(1);
    assert_eq!(s.cmd(beto, "CARA PEDIR 1 0").dibujos().len(), 1);

    // El casco la taparía: viene oculto (sigue equipado) y se puede mostrar.
    s.vestir(ana);
    let casco = |s: &Salida| s.aspectos(ci).last().map(|a| a.casco);
    assert_eq!(casco(&s.drain(beto)), Some(2));
    assert!(s.u(ana).ch.casco_anim > 2 && s.u(ana).invent.casco_eqp_obj_index > 0);
    assert!(s.cmd(ana, "CARA CASCO SI").dice("se ve tu casco"));
    assert_eq!(casco(&s.drain(beto)), Some(0));
    assert!(s.cmd(ana, "CARA CASCO NO").dice("te sigue defendiendo"));
    s.cmd(ana, "CARA USAR NO");
    assert_eq!(casco(&s.drain(beto)), Some(0), "con la cabeza del juego el casco se ve");
    s.cmd(ana, "CARA USAR SI");
    s.drain(beto);

    // Muerto no se ve; al volver, sí.
    let ui = s.ui(ana);
    s.w.user_die(ui);
    assert_eq!(s.drain(beto).caras(ci), [0]);
    s.w.dar_vida(ui).unwrap();
    assert_eq!(s.drain(beto).caras(ci), [1]);

    // Se la saca y se la pone.
    s.drain(ana);
    let o = s.cmd(ana, "CARA USAR NO");
    assert_eq!((o.cara_mia(), o.caras(ci)), (Some((1, false)), vec![0]));
    assert_eq!(s.cmd(ana, "CARA USAR SI").cara_mia(), Some((1, true)));
    // Al elegir una cabeza del juego se ve la elegida, y la propia queda guardada.
    let o = s.comprar(ana, 6, 100, "9");
    assert!(o.dice("así te ven todos") && o.cara_mia() == Some((1, false)) && s.u(ana).ch.head == 9, "{o:?}");
    s.cmd(ana, "CARA USAR SI");

    // Sigue al salir y entrar, también con el servidor reiniciado; el que llega la ve, y está en la lista.
    s.salir(ana);
    s.reiniciar();
    let o = s.cuenta(20, 2, true);
    assert_eq!((o.caras(-1), o.dibujos()), (vec![1], vec![(1, 0, c.cabeza.bytes().len())]), "{o:?}");
    let o = s.entrar(20, 2, "Ana");
    let ci = s.u(20).ch.char_index;
    assert_eq!((o.cara_mia(), o.caras(ci)), (Some((1, true)), vec![1]));
    s.cuenta(22, 3, true);
    assert_eq!(s.entrar(22, 3, "Beto").caras(ci), [1]);
}

/// D-553: cambiarla, sacarla, borrar el personaje y lo que no se acepta.
#[test]
fn la_cara_propia_se_cambia_se_saca_y_no_acepta_cualquier_cosa() {
    use ao_protocol::cara::de_prueba;
    let mut s = Srv::nuevo();
    let (gm, ana) = (s.gm(1, "Jefe"), s.pj(2, "Ana Paz", true));
    let ci = s.u(ana).ch.char_index;
    s.drain(ana);

    // Sólo el staff.
    let cmds = de_prueba(true).comandos("Ana Paz");
    for x in cmds.iter().map(String::as_str).chain(["CARA PENDIENTES", "SACARCARA Ana Paz porque sí"]) {
        assert!(s.cmd(ana, x).dice("Comando desconocido"), "{x}");
    }
    assert!(s.cmd(ana, "CARA USAR SI").dice("Todavía no tenés una cara propia"));
    assert_eq!(s.archivos_de_caras(), 0);
    // Sin compra se puede regalar; un archivo cortado o cualquier cosa, no.
    assert!(s.cmd(gm, "CARA PONER Ana Paz").dice("no es una cara"));
    s.cmd(gm, "CARA SUBIR 0 2 4341524131");
    assert!(s.cmd(gm, "CARA PONER Ana Paz").dice("no es una cara"));
    s.cmd(gm, &cmds[0]);
    s.cmd(gm, &cmds[2]); // Falta la del medio.
    assert!(s.cmd(gm, "CARA PONER Ana Paz").dice("no es una cara"));
    assert!(s.poner_cara(gm, "Nadie", &de_prueba(false)).dice("No encontré ese personaje"));
    assert!(s.poner_cara(gm, "Ana Paz", &de_prueba(false)).dice("sin compra: queda de regalo"));
    assert_eq!(s.cmd(ana, "CARA PEDIR 1 1").dibujos(), [(1, 1, 0)], "no tiene retrato");

    // Otra: número nuevo y el dibujo anterior se borra. Desconectado también.
    assert!(s.poner_cara_de_golpe(gm, "Ana Paz", &de_prueba(true)).dice("Listo"));
    assert_eq!((s.drain(ana).caras(ci), s.archivos_de_caras()), (vec![2], 1));
    s.salir(ana);
    assert!(s.poner_cara(gm, "ana paz", &de_prueba(true)).dice("Listo"));
    assert_eq!(s.archivos_de_caras(), 1);
    s.cuenta(30, 2, true);
    assert_eq!(s.entrar(30, 2, "Ana Paz").cara_mia(), Some((3, true)));

    // Sacarla pide un motivo, que le llega al jugador.
    assert!(s.cmd(gm, "SACARCARA Ana Paz").dice("Va así: /SACARCARA nombre motivo"));
    assert!(s.cmd(gm, "SACARCARA Ana Paz no es su foto").dice("volvió a la cabeza del juego"));
    let o = s.drain(30);
    assert!(o.cara_mia() == Some((0, false)) && o.dice("Te sacaron la cara propia: no es su foto."), "{o:?}");
    assert_eq!(s.archivos_de_caras(), 0);
    assert!(s.cmd(gm, "SACARCARA Ana Paz otra vez").dice("no tiene una cara propia"));
    let log = std::fs::read(s.save.join("logs/Creditos.log")).unwrap();
    let log = String::from_utf8_lossy(&log); // En Windows-1252: sin los acentos.
    assert!(log.contains("la cara 3 a Ana Paz: no es su foto"), "{log}");

    // Al borrar el personaje se borra su dibujo.
    s.poner_cara(gm, "Ana Paz", &de_prueba(true));
    assert_eq!(s.archivos_de_caras(), 1);
    s.salir(30);
    s.cuenta(32, 2, true);
    s.cmd(32, "BORRARPJ Ana Paz|clave");
    assert_eq!(s.archivos_de_caras(), 0);
}

/// Mientras el staff no la hizo, la compra se puede devolver.
#[test]
fn la_cara_sin_hacer_se_devuelve() {
    let mut s = Srv::nuevo();
    let ana = s.pj(2, "Ana", true);
    s.regalar("CTA2", 600);
    let o = s.comprar(ana, 17, 600, "");
    let id = o.tienda().compras[0].id;
    assert!(o.tienda().compras[0].horas == 24 && s.saldo("CTA2") == 0);
    assert!(s.cmd(ana, &format!("TIENDA DEVOLVER {id}")).dice("Devolviste Foto"));
    assert_eq!(s.saldo("CTA2"), 600);
    assert_eq!(s.cmd(ana, "TIENDA").tienda().producto(17).unwrap().estado, estado::SE_PUEDE);
}

impl Srv {
    /// El servicio que dibuja las fotos (`fotos/servicio.py`) avisa que está, o hace mucho que no.
    fn servicio_de_fotos(&self, anda: bool) {
        let f = std::fs::File::create(self.save.join("Fotos/servicio")).unwrap();
        let hace = std::time::Duration::from_secs(if anda { 0 } else { 600 });
        f.set_modified(std::time::SystemTime::now() - hace).unwrap();
    }

    /// Lo que hay en `Fotos/`, sin contar el aviso del servicio.
    fn fotos(&self) -> Vec<String> {
        let mut v: Vec<String> = std::fs::read_dir(self.save.join("Fotos")).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into()).collect();
        v.retain(|n| n != "servicio");
        v.sort();
        v
    }

    /// Lo que deja el servicio cuando termina una.
    fn dibujar(&self, foto: &str, ext: &str, b: &[u8]) {
        let p = self.save.join("Fotos");
        std::fs::write(p.join(format!("{foto}.{ext}")), b).unwrap();
        std::fs::remove_file(p.join(format!("{foto}.foto"))).unwrap();
    }

    fn sobre(&mut self, conn: i32, foto: &[u8]) -> Vec<u8> {
        use ao_protocol::sellado::{publica, sellar};
        let reto = self.u(conn).reto.unwrap();
        sellar(&publica(&self.w.clave_servidor.unwrap()), &reto, foto).unwrap()
    }

    /// Lo que hace la ventana de la foto al apretar "Dibujar mi cara".
    fn mandar_foto(&mut self, conn: i32) -> Salida {
        let sobre = self.sobre(conn, &[77; ao_protocol::foto::LARGO]);
        ao_protocol::cara::en_pedazos("FOTO SUBIR", &sobre).iter().map(|x| self.cmd(conn, x)).last().unwrap()
    }
}

/// D-554: el jugador manda su foto, elige uno de los dibujos y se lo pone, sin el staff.
#[test]
fn la_cara_con_la_foto_del_jugador() {
    use ao_protocol::foto::estado::{COMPRADA, DIBUJANDO, ELEGIDA, NADA};
    let mut s = Srv::nuevo();
    let (gm, ana, beto) = (s.gm(1, "Jefe"), s.pj(2, "Ana", true), s.pj(3, "Beto", true));
    s.regalar("CTA2", 1200);
    let ci = s.u(ana).ch.char_index;

    // Sin comprar, o sin el servicio, no se guarda nada.
    s.servicio_de_fotos(true);
    assert_eq!(s.cmd(ana, "FOTO ESTADO").foto(), (true, NADA, 0, 0, ""));
    assert!(s.cmd(ana, "FOTO SUBIR 0 99 00").foto().4.contains("Primero hay que comprar") && s.fotos().is_empty());
    assert!(s.comprar(ana, 17, 600, "").dice("ya podés mandar tu foto"));
    assert!(s.cmd(ana, "TIENDA").tienda().producto(17).unwrap().motivo.contains("mandá tu foto"));
    s.servicio_de_fotos(false);
    let o = s.cmd(ana, "FOTO SUBIR 0 99 00");
    assert!(!o.foto().0 && o.foto().4.contains("Ahora no se pueden dibujar"), "{o:?}");
    s.servicio_de_fotos(true);

    // Un sobre roto, o que no trae una foto, tampoco.
    let mut roto = s.sobre(ana, &[1; ao_protocol::foto::LARGO]);
    roto[500] ^= 1;
    for x in [roto, s.sobre(ana, b"hola")] {
        let o = ao_protocol::cara::en_pedazos("FOTO SUBIR", &x).iter().map(|c| s.cmd(ana, c)).last().unwrap();
        assert!(o.foto().4.contains("llegó mal") && s.fotos().is_empty(), "{o:?}");
    }
    // Los pedazos salteados o de más se ignoran.
    for x in ["FOTO SUBIR 5 99 00", "FOTO SUBIR 0 500 00", "FOTO SUBIR 0 99 zz", "FOTO"] {
        assert!(s.cmd(ana, x).extras.is_empty(), "{x}");
    }

    // La primera no sirve: se le dice por qué y no pierde el intento.
    assert_eq!(s.mandar_foto(ana).foto(), (true, DIBUJANDO, 3, 0, ""));
    assert_eq!(s.fotos(), ["1-1.foto"]);
    let b = std::fs::read(s.save.join("Fotos/1-1.foto")).unwrap();
    assert_eq!((&b[..5], b[5] as i32, b.len()), (&b"FOTO1"[..], s.u(ana).raza, 6 + ao_protocol::foto::LARGO));
    assert!(s.cmd(ana, "FOTO SUBIR 0 99 00").foto().4.contains("Todavía se está dibujando"));
    s.dibujar("1-1", "error", "En la foto no se ve ninguna cara.".as_bytes());
    s.segundos(1);
    let o = s.drain(ana);
    assert_eq!(o.foto(), (true, COMPRADA, 3, 0, "En la foto no se ve ninguna cara."));
    assert!(o.dice("no se ve ninguna cara") && s.fotos().is_empty());

    // La segunda sí. Mientras se dibuja no se devuelve, y todavía no cambió nada en el juego.
    s.mandar_foto(ana);
    let compra = s.cmd(ana, "TIENDA").tienda().compras[0].clone();
    assert_eq!(compra.horas, 0);
    assert!(s.cmd(ana, &format!("TIENDA DEVOLVER {}", compra.id)).dice("se está dibujando"));
    let c = ao_protocol::cara::de_prueba(true);
    s.dibujar("1-1", "cara", &c.bytes());
    s.segundos(1);
    let o = s.drain(ana);
    assert_eq!(o.foto(), (true, COMPRADA, 2, 1, ""));
    assert_eq!(s.cmd(ana, "TIENDA").tienda().compras[0].horas, 24);
    assert!(o.dice("¡Tu cara está dibujada!") && o.caras(ci).is_empty());
    assert_eq!(o.dibujos().iter().map(|d| (d.0, d.1)).collect::<Vec<_>>(), [(-1, 0), (-1, 1)]);
    // Prueba con otras, y no hay una cuarta.
    for (n, quedan) in [(2, 1), (3, 0)] {
        assert_eq!(s.mandar_foto(ana).foto(), (true, DIBUJANDO, quedan + 1, n - 1, ""));
        s.dibujar(&format!("1-{n}"), "cara", &ao_protocol::cara::de_prueba(n == 3).bytes());
        s.segundos(1);
        assert_eq!(s.drain(ana).foto(), (true, COMPRADA, quedan, n, ""));
    }
    assert!(s.cmd(ana, "FOTO SUBIR 0 99 00").foto().4.contains("Ya usaste tus tres fotos"));

    assert!(s.cmd(ana, "FOTO ELEGIR 4").foto().4.contains("Ese dibujo no está"));
    s.drain(gm);
    let o = s.cmd(ana, "FOTO ELEGIR 1");
    assert_eq!((o.cara_mia(), o.caras(ci), o.foto()), (Some((1, true)), vec![1], (true, ELEGIDA, 0, 3, "")));
    assert!(s.fotos().len() == 3 && s.archivos_de_caras() == 1);
    assert_eq!(s.drain(beto).caras(ci), [1]);
    assert_eq!(s.cmd(beto, "CARA PEDIR 1 1").dibujos()[0].2, c.retrato.as_ref().unwrap().bytes().len());
    assert!(s.drain(gm).dice("Ana se puso una cara hecha con su foto") && s.cmd(gm, "CARA PENDIENTES").dice("No hay caras"));
    // Se puede comprar otra.
    assert_eq!(s.cmd(ana, "TIENDA").tienda().producto(17).unwrap().estado, estado::SE_PUEDE);

    // D-611: se arrepiente y cambia de dibujo, sin pagar. No se devuelve lo que ya se puso.
    assert!(s.cmd(ana, "FOTO ELEGIR 2").foto().4.contains("Esperá unos segundos"));
    s.w.premium.desfase_s += 10;
    assert_eq!(s.cmd(ana, "FOTO ELEGIR 2").cara_mia(), Some((2, true)));
    assert!(s.archivos_de_caras() == 1 && s.saldo("CTA2") == 600);
    assert!(s.cmd(ana, "FOTO DEVOLVER").foto().4.contains("Ya te pusiste uno"));
    assert!(s.cmd(ana, "TIENDA DEVOLVER 1").dice("Sólo se devuelve"));
    // El cliente de antes no conoce ese estado: para él no hay nada pendiente.
    let v = std::mem::replace(&mut s.u(ana).cliente_nuevo_version, ao_protocol::extra::VERSION_FOTO_ELEGIDA - 1);
    assert_eq!(s.cmd(ana, "FOTO ESTADO").foto(), (true, NADA, 0, 0, ""));
    s.u(ana).cliente_nuevo_version = v;

    // La borra: vuelve a la cabeza del juego y se van los dibujos.
    let o = s.cmd(ana, "CARA BORRAR");
    assert_eq!((o.cara_mia(), o.foto()), (Some((0, false)), (true, NADA, 0, 0, "")));
    assert!(s.fotos().is_empty() && s.archivos_de_caras() == 0);
    assert!(s.cmd(ana, "FOTO ELEGIR 1").foto().4.contains("ya está puesta"));
    assert!(s.cmd(ana, "CARA BORRAR").extras.is_empty());
}

/// D-611: el que no quedó conforme no pierde los créditos, con un tope porque cada dibujo cuesta.
#[test]
fn la_foto_que_no_gusta_se_devuelve() {
    use ao_protocol::foto::estado::{COMPRADA, ELEGIDA, NADA};
    let mut s = Srv::nuevo();
    let (gm, ana) = (s.gm(1, "Jefe"), s.pj(2, "Ana", true));
    s.regalar("CTA2", 1200);
    s.servicio_de_fotos(true);
    s.comprar(ana, 17, 600, "");
    assert!(s.cmd(ana, "FOTO DEVOLVER").foto().4.contains("No tenés ningún dibujo"));
    let cara = ao_protocol::cara::de_prueba(true).bytes();
    let dibujada = |s: &mut Srv, foto: &str| {
        s.mandar_foto(ana);
        s.dibujar(foto, "cara", &cara);
        s.segundos(1);
        let o = s.drain(ana);
        let (_, estado, quedan, dibujos, aviso) = o.foto();
        assert_eq!(aviso, "");
        (estado, quedan, dibujos)
    };
    assert_eq!(dibujada(&mut s, "1-1"), (COMPRADA, 2, 1));
    let o = s.cmd(ana, "FOTO DEVOLVER");
    assert!(o.foto().1 == NADA && o.dice("volvieron 600 créditos"), "{o:?}");
    assert_eq!((s.saldo("CTA2"), s.fotos()), (1200, vec!["1.devuelta".to_string()]));
    assert!(s.u(ana).cara.mia.id == 0 && s.archivos_de_caras() == 0);

    // La segunda en el mes avisa antes de mandar la foto, y sin dibujar todavía se devuelve.
    let o = s.comprar(ana, 17, 600, "");
    assert!(o.foto().4.contains("ésta no se devuelve"), "{o:?}");
    assert!(s.cmd(ana, "TIENDA DEVOLVER 2").dice("volvieron 600 créditos"));
    s.comprar(ana, 17, 600, "");
    dibujada(&mut s, "3-1");
    assert!(s.cmd(ana, "FOTO DEVOLVER").foto().4.contains("hace menos de 30 días"));
    assert_eq!((s.cmd(ana, "TIENDA").tienda().compras[0].horas, s.saldo("CTA2")), (0, 600));
    // Pero el staff sí puede.
    assert!(s.cmd(gm, "DEVOLVER 3").dice("Listo: volvieron 600"));
    assert!(s.saldo("CTA2") == 1200 && s.cmd(ana, "FOTO ESTADO").foto().1 == NADA);

    // Pasados los 30 días, de nuevo; y a las 24 horas de comprada ya no.
    let f = std::fs::File::options().write(true).open(s.save.join("Fotos/1.devuelta")).unwrap();
    f.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(31 * 86_400)).unwrap();
    assert_eq!(s.comprar(ana, 17, 600, "").foto().4, "");
    dibujada(&mut s, "4-1");
    s.w.premium.desfase_s += 25 * 3600;
    assert!(s.cmd(ana, "FOTO DEVOLVER").foto().4.contains("durante las 24 horas"));

    // Elige y le quedan dos: las usa después, y hasta entonces no compra otra.
    assert_eq!(s.cmd(ana, "FOTO ELEGIR 1").foto(), (true, ELEGIDA, 2, 1, ""));
    s.regalar("CTA2", 600);
    let p = s.cmd(ana, "TIENDA").tienda().producto(17).unwrap().clone();
    assert!(p.estado == estado::NO && p.motivo.contains("te quedan dibujos"));
    assert_eq!(dibujada(&mut s, "4-2"), (ELEGIDA, 1, 2));

    // Si el staff se la saca, no se la puede volver a poner.
    s.cmd(gm, "SACARCARA Ana no es su foto");
    assert!(s.drain(ana).foto().1 == NADA && s.cmd(ana, "FOTO ELEGIR 2").foto().4.contains("ya está puesta"));
    assert!(!s.fotos().iter().any(|f| f.ends_with(".cara")));
}

/// D-611: la compra de un personaje que se borró la usa otro de la cuenta, sin perder lo suyo.
#[test]
fn la_foto_de_un_personaje_borrado() {
    use ao_protocol::foto::estado::{COMPRADA, ELEGIDA};
    let mut s = Srv::nuevo();
    let (gm, ana) = (s.gm(1, "Jefe"), s.pj(2, "Ana", true));
    s.regalar("CTA2", 1800);
    s.servicio_de_fotos(true);
    let cara = ao_protocol::cara::de_prueba(true).bytes();
    let dibujada = |s: &mut Srv, conn: i32, foto: &str| {
        s.mandar_foto(conn);
        s.dibujar(foto, "cara", &cara);
        s.segundos(1);
        let o = s.drain(conn);
        (o.foto().1, o.foto().2, o.foto().3)
    };
    // Ana usa uno de sus tres dibujos.
    s.comprar(ana, 17, 600, "");
    assert_eq!(dibujada(&mut s, ana, "1-1"), (COMPRADA, 2, 1));
    s.cmd(ana, "FOTO ELEGIR 1");
    s.salir(ana);
    // Beto, de la misma cuenta, compra y se borra sin usarla.
    let beto = 20;
    s.cuenta(beto, 2, true);
    s.crear(beto, 2, "Beto");
    s.comprar(beto, 17, 600, "");
    s.salir(beto);
    s.cuenta(21, 2, true);
    s.cmd(21, "BORRARPJ Beto|clave");
    assert_eq!(s.saldo("CTA2"), 600);
    let ana = 22;
    s.cuenta(ana, 2, true);
    s.entrar(ana, 2, "Ana");

    // Primero termina la suya: elegir un dibujo de la otra le borraría los que le quedan.
    assert_eq!(s.cmd(ana, "FOTO ESTADO").foto(), (true, ELEGIDA, 2, 1, ""));
    assert_eq!(dibujada(&mut s, ana, "1-2"), (ELEGIDA, 1, 2));
    assert_eq!(dibujada(&mut s, ana, "1-3"), (COMPRADA, 3, 0), "le toca la de Beto");
    // Al ponerse uno pasa a ser suya: puede cambiar y usar los que faltan.
    assert_eq!(dibujada(&mut s, ana, "2-1"), (COMPRADA, 2, 1));
    s.w.premium.desfase_s += 10;
    s.drain(gm);
    assert_eq!(s.cmd(ana, "FOTO ELEGIR 1").foto(), (true, ELEGIDA, 2, 1, ""));
    assert!(s.drain(gm).dice("Ana se puso una cara"));
    assert_eq!(dibujada(&mut s, ana, "2-2"), (ELEGIDA, 1, 2));
    assert_eq!(s.fotos(), ["2-1.cara", "2-2.cara"]);
    // Cambiar de uno a otro ya avisado no molesta al staff.
    for k in [2, 1, 2] {
        s.w.premium.desfase_s += 10;
        s.cmd(ana, &format!("FOTO ELEGIR {k}"));
    }
    let o = s.drain(gm);
    assert_eq!(o.msgs.iter().filter(|t| t.contains("se puso una cara")).count(), 1, "{o:?}");

    // Compra otra y se la hace el staff: los dibujos viejos se van, que ponérselos la borraría.
    dibujada(&mut s, ana, "2-3");
    s.comprar(ana, 17, 600, "");
    assert!(s.poner_cara(gm, "Ana", &ao_protocol::cara::de_prueba(false)).dice("ya tiene su cara (compra 3)"));
    assert!(s.fotos().is_empty());
}

/// D-554: lo que pasa cuando el jugador se va, el servicio se cae o el staff la hace antes.
#[test]
fn la_foto_que_queda_a_medias() {
    use ao_protocol::foto::estado::{COMPRADA, DIBUJANDO, NADA};
    let mut s = Srv::nuevo();
    let (gm, ana) = (s.gm(1, "Jefe"), s.pj(2, "Ana", true));
    s.regalar("CTA2", 1200);
    s.servicio_de_fotos(true);
    s.comprar(ana, 17, 600, "");
    // Se va mientras se dibuja, y al volver sigue esperando.
    s.mandar_foto(ana);
    s.salir(ana);
    s.segundos(3);
    let ana = 20;
    s.cuenta(ana, 2, true);
    s.entrar(ana, 2, "Ana");
    assert_eq!(s.cmd(ana, "FOTO ESTADO").foto(), (true, DIBUJANDO, 3, 0, ""));
    // Falla sin que esté: se entera al entrar.
    s.salir(ana);
    s.dibujar("1-1", "error", "No salió.".as_bytes());
    let ana = 21;
    s.cuenta(ana, 2, true);
    let o = s.entrar(ana, 2, "Ana");
    assert_eq!(o.foto(), (true, COMPRADA, 3, 0, "No salió."));
    assert!(s.fotos().is_empty());

    // El servicio se cayó con la foto: a los quince minutos se borra y puede probar de nuevo.
    s.mandar_foto(ana);
    let f = std::fs::File::options().write(true).open(s.save.join("Fotos/1-1.foto")).unwrap();
    s.segundos(1);
    assert_eq!(s.fotos(), ["1-1.foto"]);
    f.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(16 * 60)).unwrap();
    s.segundos(1);
    let o = s.drain(ana);
    assert!(o.dice("No perdiste el intento") && o.foto().2 == 3 && s.fotos().is_empty(), "{o:?}");

    // El staff se la hace a mano: la foto no queda dando vueltas.
    s.mandar_foto(ana);
    s.drain(ana);
    assert!(s.poner_cara(gm, "Ana", &ao_protocol::cara::de_prueba(true)).dice("ya tiene su cara (compra 1)"));
    assert!(s.fotos().is_empty());
    s.segundos(1);
    let o = s.drain(ana);
    assert!(o.foto().1 == NADA && !o.dice("No se pudo dibujar"), "{o:?}");

    // Devolverla sin haber mandado nada.
    s.comprar(ana, 17, 600, "");
    let id = s.cmd(ana, "TIENDA").tienda().compras[0].id;
    let o = s.cmd(ana, &format!("TIENDA DEVOLVER {id}"));
    assert_eq!((o.foto().1, s.saldo("CTA2")), (NADA, 600), "{o:?}");
}

/// D-557: lo que se guarda de un personaje recién creado, por sección y clave (sin lo que sale al
/// azar ni la hora).
fn charfile_nuevo(s: &Srv, nombre: &str) -> std::collections::BTreeMap<String, String> {
    let b = std::fs::read(s.save.join(format!("Charfile/{}.chr", nombre.to_uppercase()))).unwrap();
    let azar = ["MINHP", "MAXHP", "MINSTA", "MAXSTA", "LASTIP1", "UPTIME", "CREADO"];
    let (mut sec, mut m) = (String::new(), std::collections::BTreeMap::new());
    for l in String::from_utf8_lossy(&b).lines().map(str::trim) {
        if let Some(n) = l.strip_prefix('[') {
            sec = n.trim_end_matches(']').to_uppercase();
        } else if let Some((k, v)) = l.split_once('=') {
            if !azar.contains(&k.to_uppercase().as_str()) {
                m.insert(format!("{sec}/{}", k.to_uppercase()), v.to_string());
            }
        }
    }
    m
}

/// D-557: un personaje nuevo no hereda nada del último que usó su lugar en el servidor. Antes se
/// llevaba la cara de la foto, los aspectos y las misiones hechas.
#[test]
fn un_personaje_nuevo_no_hereda_nada_del_que_estuvo_antes_en_su_lugar() {
    // Uno en un servidor recién arrancado.
    let mut limpio = Srv::nuevo();
    let c = limpio.pj(1, "Nuevito", true);
    limpio.salir(c);
    let esperado = charfile_nuevo(&limpio, "Nuevito");

    let mut s = Srv::nuevo();
    let c = s.pj(1, "Usado", true);
    let ui = s.ui(c);
    s.vestir(c);
    // Los aspectos son de la cuenta, que es la misma: el nuevo los tiene, pero no los lleva puestos.
    s.regalar("CTA1", 1000);
    s.comprar(c, 1, 500, "");
    s.cmd(c, "TIENDA USAR 1");
    assert_eq!(s.u(c).premium.puestos, [1]);
    std::fs::create_dir_all(s.save.join("Caras")).unwrap();
    std::fs::write(s.save.join("Caras/3.cara"), [1u8; 40]).unwrap();
    {
        let u = &mut s.w.users[ui as usize];
        u.quests.activas = vec![Default::default()];
        u.quests.hechas = vec![1, 2, 5];
        u.quests.cargadas = true;
        u.cara.mia = ao_game::caras::CaraPropia { id: 3, puesta: true, sin_casco: true };
        u.familiar.tipo = 89;
        u.familiar.nombre = "Firulais".into();
        u.familiar.nombre_elegido = true;
        u.familiar.tipo_elegido = true;
        u.familiar.nivel = 20;
        u.familiar.exp = 999;
        u.carrera.meritos = 40;
        u.carrera.rango_max = 6;
        u.carrera.expulsiones = 2;
        u.carrera.vetado_hasta = i64::MAX;
        u.faccion.republicano = 1;
        u.faccion.republicanos_matados = 9;
        u.desc = Some("El de antes".into());
        u.stats.banco = 77_777;
        u.stats.skill_pts = 50;
        u.stats.user_skills = [90; 27];
        u.stats.user_hechizos = [7; ao_data::consts::MAXUSERHECHIZOS as usize];
        u.stats.usuarios_matados = 30;
        u.stats.npcs_muertos = 300;
        u.stats.max_man = 2000;
        u.stats.min_man = 2000;
        u.banco_invent.object[0] = Default::default();
        u.banco_invent.object[0].obj_index = 38;
        u.banco_invent.object[0].amount = 500;
        u.banco_invent.nro_items = 1;
        u.flags.navegando = 1;
        u.flags.envenenado = 1;
        u.flags.paralizado = 1;
        u.counters.pena = 30;
    }
    s.salir(c);
    let c = 2;
    s.cuenta(c, 1, true);
    s.crear(c, 1, "Nuevito");
    assert!(s.jugando(c));
    assert_eq!(s.ui(c), ui, "tiene que ser el mismo lugar");
    s.salir(c);
    let sale = charfile_nuevo(&s, "Nuevito");
    let claves: std::collections::BTreeSet<_> = esperado.keys().chain(sale.keys()).collect();
    let distinto: Vec<String> = claves
        .into_iter()
        .filter(|k| esperado.get(*k) != sale.get(*k))
        .map(|k| format!("{k}: {:?} en vez de {:?}", sale.get(k), esperado.get(k)))
        .collect();
    assert!(distinto.is_empty(), "{distinto:#?}");
}

// ------------------------------------------------------------------ el Proveedor (D-585)

/// (tope, banco, productos, listas) del último paquete del Proveedor.
type Compras = (u8, i32, Vec<(i16, f32)>, Vec<Vec<(i16, i16)>>);

fn compras(s: &Salida) -> Option<Compras> {
    s.extras.iter().rev().find_map(|p| match p {
        PaqueteExtra::Compras { max_objetos, banco, productos, listas, .. } => Some((*max_objetos, *banco, productos.clone(), listas.clone())),
        _ => None,
    })
}

/// Lo para al lado del Proveedor de `mapa`; devuelve dónde está el NPC.
fn al_proveedor(s: &mut Srv, conn: i32, mapa: i16) -> (u8, u8) {
    let p = s.w.npcs.iter().find(|n| n.flags.npc_active && n.npc_type == 20 && n.pos.map == mapa).expect("no hay Proveedor").pos;
    let ui = s.ui(conn);
    let v = (0..=6).map(|k| (p.x + k % 3 - 1, p.y + k / 3)).find(|&(x, y)| (x, y) != (p.x, p.y) && s.w.legal_pos(mapa, x, y, false, true).unwrap()).unwrap();
    s.w.warp_user_char(ui, mapa, v.0, v.1, false).unwrap();
    s.drain(conn);
    (p.x as u8, p.y as u8)
}

#[test]
fn hay_un_proveedor_en_cada_ciudad_y_vende_lo_de_ahi() {
    let mut s = Srv::nuevo();
    let a = s.pj(1, "Ana", true);
    // Lindos es de la República: a una imperial no la atiende.
    let (x, y) = al_proveedor(&mut s, a, 64);
    assert!(compras(&s.enviar(a, &ClientPacket::DoubleClick { x, y })).is_none());
    s.u(a).faccion.ciudadano = 0;
    for m in [1, 20, 34, 60, 64, 112, 151, 180, 184, 194, 218, 770, 815] {
        let (x, y) = al_proveedor(&mut s, a, m);
        let o = s.enviar(a, &ClientPacket::DoubleClick { x, y });
        let c = compras(&o).unwrap_or_else(|| panic!("mapa {m}: {:?}", o.msgs));
        assert!(c.2.len() >= 20, "mapa {m}: {}", c.2.len());
        assert!(c.2.iter().all(|p| ![24, 36, 9].contains(&s.w.data.objs.get(p.0 as i32).unwrap().obj_type)), "mapa {m}");
        assert_eq!((c.0, c.3.len()), (12, 1));
    }
    // El .exe viejo se entera de que no es para él.
    let v = s.pj(2, "Vieja", false);
    let (x, y) = al_proveedor(&mut s, v, 1);
    assert!(s.enviar(v, &ClientPacket::DoubleClick { x, y }).dice("con el cliente nuevo"));
}

#[test]
fn el_proveedor_compra_lo_que_falta_de_la_lista() {
    let mut s = Srv::nuevo();
    let a = s.pj(1, "Ana", true);
    let (x, y) = al_proveedor(&mut s, a, 1);
    let c = compras(&s.enviar(a, &ClientPacket::DoubleClick { x, y })).unwrap();
    let de_tipo = |s: &Srv, t: i32| c.2.iter().copied().find(|p| s.w.data.objs.get(p.0 as i32).unwrap().obj_type == t).unwrap();
    let pocion = de_tipo(&s, 11);
    let u = s.u(a);
    u.invent.object.iter_mut().for_each(|o| *o = UserObj::default());
    u.invent.object[0] = UserObj { obj_index: pocion.0, amount: 30, ..Default::default() };
    (u.stats.gld, u.stats.banco) = (100, 5_000_000);

    // Se guarda en el servidor, sin repetidos ni objetos que no existen, y vuelve al entrar.
    s.cmd(a, &format!("COMPRAS LISTA 1 {}-200 {0}-5 9999-1 1575-1", pocion.0));
    let tengo = |s: &mut Srv, o: i16| s.u(a).invent.object.iter().filter(|x| x.obj_index == o).map(|x| x.amount as i32).sum::<i32>();
    let o = s.cmd(a, "COMPRAS COMPRAR 1");
    assert_eq!(tengo(&mut s, pocion.0), 200, "{o:?}");
    assert!(o.dice("Compraste lo que te faltaba"), "{:?}", o.msgs);
    // Primero el oro de encima y después el del banco: ni uno más ni uno menos.
    let gasto = (pocion.1 as f64 * 170.0 + 0.5).floor() as i32;
    let st = &s.u(a).stats;
    assert_eq!((st.gld, st.banco), ((100 - gasto).max(0), 5_000_000 - (gasto - 100).max(0)));
    // De nuevo no compra nada.
    let antes = s.u(a).stats.banco;
    assert!(!s.cmd(a, "COMPRAS COMPRAR 1").dice("Compraste"));
    assert_eq!((tengo(&mut s, pocion.0), s.u(a).stats.banco), (200, antes));

    // Sin oro, sin lugar o lejos: ni cobra ni da.
    s.cmd(a, &format!("COMPRAS LISTA 1 {}-400", pocion.0));
    (s.u(a).stats.gld, s.u(a).stats.banco) = (1, 1);
    assert!(s.cmd(a, "COMPRAS COMPRAR 1").dice("No te alcanzó el oro"));
    assert_eq!((tengo(&mut s, pocion.0), s.u(a).stats.gld, s.u(a).stats.banco), (200, 1, 1));
    s.u(a).stats.gld = 1_000_000;
    let max = s.u(a).invent.max_slots as usize;
    s.u(a).invent.object[..max].iter_mut().for_each(|o| *o = UserObj { obj_index: 389, amount: 1, ..Default::default() });
    assert!(s.cmd(a, "COMPRAS COMPRAR 1").dice("No te entró"));
    assert_eq!(s.u(a).stats.gld, 1_000_000);
    let ui = s.ui(a);
    s.w.warp_user_char(ui, 1, 50, 50, false).unwrap();
    assert!(s.cmd(a, "COMPRAS COMPRAR 1").dice("Acercate al Proveedor"));
    s.u(a).flags.muerto = 1;
    assert!(s.cmd(a, "COMPRAS COMPRAR 1").dice("muerto"));
}

#[test]
fn lo_que_se_viste_queda_puesto_y_las_listas_se_guardan() {
    let mut s = Srv::nuevo();
    let a = s.pj(1, "Ana", true);
    let (x, y) = al_proveedor(&mut s, a, 1);
    let c = compras(&s.enviar(a, &ClientPacket::DoubleClick { x, y })).unwrap();
    let ui = s.ui(a);
    let arma = c
        .2
        .iter()
        .map(|p| p.0)
        .find(|&o| {
            let d = s.w.data.objs.get(o as i32).unwrap();
            d.obj_type == 2 && d.min_elv <= 1 && d.proyectil == 0 && s.w.clase_puede_usar_item(ui, o)
        })
        .expect("un arma para nivel 1");
    s.u(a).invent.object.iter_mut().for_each(|o| *o = UserObj::default());
    s.u(a).stats.gld = 1_000_000;
    s.cmd(a, &format!("COMPRAS LISTA 1 {arma}-1"));
    let o = s.cmd(a, "COMPRAS COMPRAR 1");
    let u = s.u(a);
    // D-617 (P-294): en la casilla de equipo del arma, no en el inventario.
    let puesta = u.invent.object[ao_data::consts::ranura_equipo::ARMA as usize - 1];
    assert_eq!((puesta.obj_index, puesta.amount, puesta.equipped), (arma, 1, 1), "{:?}", o.msgs);
    assert_eq!(u.invent.object.iter().filter(|x| x.obj_index == arma).count(), 1);
    // Puesta también cuenta: no compra otra.
    assert!(s.cmd(a, "COMPRAS COMPRAR 1").dice("No te falta nada"));

    // Con una sola lista no se tocan la 2 ni la 3; con el producto, sí, y entran más objetos.
    let muchos: Vec<String> = c.2.iter().take(20).map(|p| format!("{}-2", p.0)).collect();
    s.cmd(a, &format!("COMPRAS LISTA 2 {}", muchos.join(" ")));
    assert!(s.u(a).compras.get(1).is_none_or(|l| l.is_empty()));
    s.cmd(a, &format!("COMPRAS LISTA 1 {}", muchos.join(" ")));
    assert_eq!(s.u(a).compras[0].len(), 12);
    s.regalar("CTA1", 150);
    assert_eq!(s.comprar(a, 11, 150, "").beneficios().map(|b| b.2), Some(3));
    s.cmd(a, &format!("COMPRAS LISTA 2 {}", muchos.join(" ")));
    let c = compras(&s.enviar(a, &ClientPacket::DoubleClick { x, y })).unwrap();
    assert_eq!((c.0, c.3.iter().map(Vec::len).collect::<Vec<_>>()), (30, vec![12, 20, 0]));

    // Sale y vuelve a entrar: siguen ahí.
    s.salir(a);
    let f = ProfileFile::load(&s.save.join("Charfile/ANA.chr"));
    assert_eq!(f.get("COMPRAS", "Lista2").split(',').count(), 20);
}

/// D-647: el respaldo trae la copia del libro de créditos y no el libro. Al recuperarlo se empezaba con uno vacío, que pisaba la copia.
#[test]
fn un_respaldo_trae_los_creditos() {
    let mut s = Srv::nuevo();
    s.regalar("CTA1", 700);
    let copia = s.save.join("Dat/creditos-copia.db");
    std::fs::create_dir_all(s.save.join("Dat")).unwrap();
    s.w.premium.libro.as_ref().unwrap().copiar(&copia).unwrap();
    s.w.premium.libro = None;
    for f in ["creditos.db", "creditos.db-wal", "creditos.db-shm"] {
        let _ = std::fs::remove_file(s.save.join(f));
    }
    s.reiniciar();
    s.segundos(2);
    assert_eq!(s.saldo("CTA1"), 700);
    assert_eq!(ao_creditos::Libro::abrir(&copia).unwrap().saldo("CTA1").unwrap().total(), 700, "la copia no se pisa con un libro vacío");
}

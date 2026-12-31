//! D-565: el mercado entre jugadores, por la página de la cuenta. Lo que más importa: un objeto está siempre
//! en un solo lugar, se apague cuando se apague el servidor. Y un personaje vendido (D-566), en una sola cuenta.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};

use ao_creditos::mercado::Estado;
use ao_creditos::Bolsillo;
use ao_game::mercado::Corte;
use ao_game::world::{NetCmd, World};
use ao_protocol::{decode_server, ByteQueue, ClientPacket, DecodedServer, ServerPacket};
use ao_server::config::Config;
use base64::Engine;
use serde_json::{json, Value};
use vb6compat::ini::ProfileFile;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// `Servidor/` (sin `Codigo/`) con `datos-editados/` encima (como `alineacion.rs`).
fn datos_combinados() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dst = std::env::temp_dir().join(format!("coverao-mercado-datos-{}", std::process::id()));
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
    toml: String,
    save: PathBuf,
    reloj: Arc<AtomicU32>,
    /// Lo que salió por consola a cada conexión.
    dichos: std::collections::HashMap<i32, String>,
    pend: std::collections::HashMap<i32, Vec<u8>>,
}

impl Drop for Srv {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.save);
    }
}

const DIA: i64 = 86_400;
/// Cosas de la bóveda de Anita: se vende de la primera casilla.
const COSAS: i16 = 50;

impl Srv {
    fn nuevo(mas: &str) -> Srv {
        static N: AtomicU32 = AtomicU32::new(0);
        let n = N.fetch_add(1, Ordering::SeqCst);
        let save = std::env::temp_dir().join(format!("coverao-mercado-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&save);
        let toml = format!(
            "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n[compat]\nlimite_conexiones_ip = false\ncliente_sin_hogar = false\nlimite_intentos_entrada = false\n{mas}\n",
            datos_combinados(),
            save
        );
        let reloj = Arc::new(AtomicU32::new(1_000_000));
        let w = Self::mundo(&toml, &reloj);
        std::fs::create_dir_all(save.join("Correos")).unwrap();
        std::fs::write(save.join("Correos/servicio"), "1").unwrap();
        Srv { w, toml, save, reloj, dichos: Default::default(), pend: Default::default() }
    }

    fn mundo(toml: &str, reloj: &Arc<AtomicU32>) -> World {
        let mut w = ao_server::build_world(&Config::from_toml(toml).unwrap()).unwrap();
        let r = reloj.clone();
        w.ticks = Box::new(move || r.load(Ordering::SeqCst));
        w
    }

    /// Se cayó y vuelve a arrancar: nadie se guardó ni se despidió.
    fn se_cae(&mut self) {
        let desfase = self.w.premium.desfase_s;
        self.w.premium.libro = None;
        self.w = Self::mundo(&self.toml, &self.reloj);
        self.w.premium.desfase_s = desfase;
        self.pend.clear();
    }

    fn drain(&mut self) {
        for i in 1..=self.w.last_user {
            self.w.flush_buffer(i);
        }
        for c in self.w.take_outbox() {
            match c {
                NetCmd::Send(k, b) => self.pend.entry(k).or_default().extend(b),
                NetCmd::Close(k) => self.w.closed(k),
            }
        }
        for (k, b) in std::mem::take(&mut self.pend) {
            let mut i = 0;
            while i < b.len() {
                match decode_server(&b[i..]) {
                    DecodedServer::Packet(p, n) => {
                        if let ServerPacket::ConsoleMsg { chat, .. } | ServerPacket::ErrorMsg { message: chat } = p {
                            let d = self.dichos.entry(k).or_default();
                            d.push_str(&chat);
                            d.push('\n');
                        }
                        i += n;
                    }
                    DecodedServer::Extra(_, n) => i += n,
                    otro => panic!("bytes que el cliente no entiende: {otro:?}"),
                }
            }
        }
    }

    fn enviar(&mut self, conn: i32, p: &ClientPacket) {
        let mut q = ByteQueue::with_capacity(usize::MAX);
        p.encode(&mut q).unwrap();
        self.w.data(conn, q.as_slice());
        self.drain();
    }

    /// Entra al juego con un personaje.
    fn juega(&mut self, conn: i32, cuenta: &str, pj: &str) -> i16 {
        // El código por mail del juego no es de esta prueba.
        let f = self.save.join(format!("Cuentas/{}.cnt", cuenta.to_uppercase()));
        vb6compat::ini::write_var(&f, "SEGURIDAD", "Codigo", Some("0")).unwrap();
        self.w.accept(conn, &format!("10.6.0.{conn}"));
        self.enviar(conn, &ClientPacket::ConnectAccount { user_name: cuenta.into(), user_password: "secreta".into() });
        self.enviar(conn, &ClientPacket::LoginExistingChar { user_name: pj.into(), cuenta: cuenta.into() });
        vb6compat::ini::write_var(&f, "SEGURIDAD", "Codigo", Some("1")).unwrap();
        let ui = self.w.sock_slots[&conn];
        assert!(self.w.users[ui as usize].flags.user_logged, "{pj}: {:?}", self.dichos.get(&conn));
        ui
    }

    fn sale(&mut self, conn: i32) {
        let ui = self.w.sock_slots[&conn];
        self.w.closed(conn);
        if self.w.users[ui as usize].flags.user_logged {
            self.w.close_user(ui);
        }
        self.drain();
    }

    /// Una cuenta con esos personajes, el mail confirmado y 100 créditos. No queda nadie jugando.
    fn cuenta(&mut self, conn: i32, cuenta: &str, pjs: &[&str]) {
        self.w.accept(conn, &format!("10.6.0.{conn}"));
        let mail = format!("{cuenta}@example.com");
        self.enviar(conn, &ClientPacket::CreateNewAccount { user_name: cuenta.into(), user_password: "secreta".into(), user_email: mail.clone(), user_answer: "r".into(), user_question: 1 });
        for (i, pj) in pjs.iter().enumerate() {
            let c = conn + 1 + i as i32;
            self.w.accept(c, &format!("10.6.0.{c}"));
            self.enviar(c, &ClientPacket::ConnectAccount { user_name: cuenta.into(), user_password: "secreta".into() });
            self.enviar(
                c,
                &ClientPacket::LoginNewChar {
                    user_name: (*pj).into(),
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
                },
            );
            assert!(self.save.join(format!("Charfile/{}.chr", pj.to_uppercase())).is_file(), "{pj}: {:?}", self.dichos.get(&c));
            self.sale(c);
        }
        let c = cuenta.to_uppercase();
        let f = self.save.join(format!("Cuentas/{c}.cnt"));
        vb6compat::ini::write_var(&f, "SEGURIDAD", "MailOk", Some(&mail)).unwrap();
        self.w.premium.libro.as_mut().unwrap().acreditar(&c, Bolsillo::Regalo, 100, "prueba", "", "", None, 1).unwrap();
    }

    fn chr(&self, pj: &str) -> ProfileFile {
        ProfileFile::load(&self.save.join(format!("Charfile/{}.chr", pj.to_uppercase())))
    }

    /// Deja la bóveda guardada de ese personaje con esas casillas y nada más.
    fn llenar(&mut self, pj: &str, casillas: &[(i16, i16)]) {
        let p = self.save.join(format!("Charfile/{}.chr", pj.to_uppercase()));
        let mut f = ProfileFile::load(&p);
        for i in 0..40 {
            let (o, c) = casillas.get(i).copied().unwrap_or_default();
            f.set("BancoInventory", &format!("Obj{}", i + 1), Some(&format!("{o}-{c}")));
        }
        f.set("BancoInventory", "CantidadItems", Some(&casillas.len().to_string()));
        f.save(&p).unwrap();
    }

    /// Cuántos de ese objeto hay en la bóveda guardada.
    fn guardados(&self, pj: &str, obj: i16) -> i32 {
        let f = self.chr(pj);
        (1..=120)
            .filter_map(|i| {
                let v = f.get(if i <= 40 { "BancoInventory" } else { "BovedaExtra" }, &format!("Obj{i}"));
                let (o, c) = v.split_once('-')?;
                (o.trim().parse::<i16>().ok()? == obj).then(|| c.trim().parse::<i32>().unwrap())
            })
            .sum()
    }

    fn saldo(&self, cuenta: &str) -> i64 {
        self.w.premium.libro.as_ref().unwrap().saldo(cuenta).unwrap().total()
    }

    fn estado(&self, id: i64) -> Estado {
        self.w.premium.libro.as_ref().unwrap().venta(id).unwrap().unwrap().estado
    }

    /// Los que guarda el servidor.
    fn en_custodia(&self) -> i32 {
        use Estado::*;
        let v = self.w.premium.libro.as_ref().unwrap().ventas_en(&[Venta, Reservada, Pagada, Confirmada, Reclamo, Aprobada, Devolviendo], 100).unwrap();
        v.iter().map(|v| v.cantidad as i32).sum()
    }

    fn pasan(&mut self, segundos: i64) {
        self.w.premium.desfase_s += segundos;
        self.w.mercado_revisar();
        self.drain();
    }

    /// El código del último mail que lleva uno. Vacía la carpeta.
    fn codigo(&self) -> String {
        self.mails().into_iter().rev().find_map(|t| t.lines().find_map(|l| l.strip_prefix("Tu código es ").map(String::from))).expect("no llegó ningún código")
    }

    fn mails(&self) -> Vec<String> {
        let mut v: Vec<PathBuf> = std::fs::read_dir(self.save.join("Correos")).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|x| x == "mail")).collect();
        v.sort_by_key(|p| p.file_stem().unwrap().to_str().unwrap().rsplit_once('-').unwrap().1.parse::<u32>().unwrap());
        v.iter()
            .map(|p| {
                let t = std::fs::read_to_string(p).unwrap();
                std::fs::remove_file(p).unwrap();
                t
            })
            .collect()
    }
}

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

impl Navegador {
    /// Entra y escribe el código: de ahí en más puede vender y comprar.
    fn listo(s: &mut Srv, ip: &str, cuenta: &str) -> Navegador {
        s.mails();
        let mut n = Navegador::nuevo(ip);
        let r = n.entra(s, cuenta, "secreta");
        assert_eq!(r["codigo"]["para"], 0, "{r}");
        let c = s.codigo();
        assert_eq!(n.pide(s, "codigo", json!({"codigo": c}))["adentro"], true);
        n
    }

    fn bien(&mut self, s: &mut Srv, accion: &str, datos: Value) -> Value {
        let r = self.pide(s, accion, datos);
        assert_eq!(r["ok"], true, "{accion}: {r}");
        r
    }

    fn mal(&mut self, s: &mut Srv, accion: &str, datos: Value, t: &str) {
        let r = self.pide(s, accion, datos);
        assert!(dice(&r, t), "{accion}, se esperaba {t:?}: {r}");
    }

    fn todo(&mut self, s: &mut Srv) -> Value {
        self.bien(s, "mercado", json!({}))
    }

    fn mia(&mut self, s: &mut Srv, id: i64) -> Value {
        self.todo(s)["mias"].as_array().unwrap().iter().find(|v| v["id"] == id).unwrap().clone()
    }
}

fn publicar(obj: i16, cantidad: i64, pedido: &str) -> Value {
    json!({"personaje": "Anita", "lugar": 1, "objeto": obj, "cantidad": cantidad, "precio": 5000, "alias": "ana.paz.mp", "titular": "Ana Paz", "pedido": pedido, "acepto": true})
}

fn foto(n: u8) -> String {
    base64::engine::general_purpose::STANDARD.encode([0xFF, 0xD8, 0xFF, 0xE0, n, n, n, 0xFF, 0xD9])
}

fn pago(id: i64, operacion: &str) -> Value {
    json!({"venta": id, "pagador": "Beto Gómez", "operacion": operacion, "imagen": foto(1)})
}

/// Ana (Anita, con `COSAS` de algo que se puede vender), Beto (Betito y Betota) y Dora, del staff.
struct Feria {
    s: Srv,
    ana: Navegador,
    beto: Navegador,
    dora: Navegador,
    obj: i16,
}

fn vendible(w: &World, salta: usize) -> i16 {
    (1..=w.data.objs.num())
        .filter(|&i| {
            w.obj(i).is_ok_and(|o| o.obj_type == 2 && o.newbie == 0 && o.real == 0 && o.caos == 0 && o.milicia == 0 && o.valor > 100) && w.item_se_cae(i).unwrap_or(false)
        })
        .nth(salta)
        .unwrap()
}

fn feria_con(mas: &str) -> Feria {
    let mut s = Srv::nuevo(mas);
    s.cuenta(1, "ana", &["Anita"]);
    s.cuenta(10, "beto", &["Betito", "Betota"]);
    s.cuenta(20, "dora", &["Dorita"]);
    // Un Dios que no está entre los que aprueban: es GM, pero las ventas no son cosa suya (D-629).
    assert!(ao_data::server_ini::es_gm(&s.w.paths.staff_ini(), ao_data::server_ini::GmList::Dios, "Eter"));
    s.cuenta(30, "ciro", &["Cirito"]); // El nombre de un GM no se puede crear: se le cambia después.
    std::fs::copy(s.w.paths.charfile("Cirito"), s.w.paths.charfile("Eter")).unwrap();
    vb6compat::ini::write_var(&s.w.paths.account("CIRO"), "PJS", "PJ1", Some("Eter")).unwrap();
    // Los rangos salen de `Server.ini`: acá, una copia con la gente de esta prueba.
    let ini = s.save.join("Server.ini");
    std::fs::copy(datos_combinados().join("Server.ini"), &ini).unwrap();
    for (k, pj) in [("Aprueba2", "Dorita"), ("Aprueba3", "Zulma")] {
        vb6compat::ini::write_var(&ini, "Mercado", k, Some(pj)).unwrap();
    }
    let obj = vendible(&s.w, 0);
    s.llenar("Anita", &[(obj, COSAS)]);
    s.llenar("Betito", &[]);
    s.llenar("Betota", &[]);
    let ana = Navegador::listo(&mut s, "10.1.1.1", "ana");
    let beto = Navegador::listo(&mut s, "10.1.1.2", "beto");
    let dora = Navegador::listo(&mut s, "10.1.1.3", "dora");
    Feria { s, ana, beto, dora, obj }
}

fn feria() -> Feria {
    feria_con("")
}

impl Feria {
    /// Ana publica `n` y devuelve el número de la venta.
    fn publica(&mut self, n: i64, pedido: &str) -> i64 {
        self.ana.bien(&mut self.s, "mercado_publicar", publicar(self.obj, n, pedido));
        self.ana.todo(&mut self.s)["mias"][0]["id"].as_i64().unwrap()
    }

    fn reserva(&mut self, id: i64) {
        self.beto.bien(&mut self.s, "mercado_reservar", json!({"venta": id, "personaje": "Betito", "acepto": true}));
    }

    /// Hasta que sólo falta el staff.
    fn cobrada(&mut self, n: i64, pedido: &str) -> i64 {
        let id = self.publica(n, pedido);
        self.reserva(id);
        self.beto.bien(&mut self.s, "mercado_pagar", pago(id, &format!("OP{pedido}00000")));
        self.ana.bien(&mut self.s, "mercado_cobre", json!({"venta": id, "si": true}));
        id
    }

    fn aprueba(&mut self, id: i64) -> Value {
        self.dora.pide(&mut self.s, "mercado_resolver", json!({"venta": id, "que": "aprobar"}))
    }

    /// Cada cosa está en un solo lugar, y no hay ni una más ni una menos.
    fn cuadra(&self, donde: &str) {
        let (a, b, c, s) =
            (self.s.guardados("Anita", self.obj), self.s.guardados("Betito", self.obj), self.s.guardados("Betota", self.obj), self.s.en_custodia());
        assert_eq!(a + b + c + s, COSAS as i32, "{donde}: Anita {a}, Betito {b}, Betota {c}, el servidor {s}");
    }
}

#[test]
fn de_punta_a_punta() {
    let mut f = feria();
    let obj = f.obj;
    let id = f.publica(3, "p1");
    f.cuadra("publicada");
    assert_eq!((f.s.guardados("Anita", obj), f.s.saldo("ANA")), (47, 70));
    assert!(f.s.mails().iter().any(|m| m.contains("Publicaste algo")));
    // El mismo pedido dos veces publica una sola.
    f.ana.bien(&mut f.s, "mercado_publicar", publicar(obj, 3, "p1"));
    assert_eq!((f.s.guardados("Anita", obj), f.s.saldo("ANA")), (47, 70));
    // Lo ven todos, sin el alias ni la cuenta.
    let t = f.beto.todo(&mut f.s);
    let v = &t["venta"][0];
    assert!(v["cantidad"] == 3 && v["precio"] == 5000 && v["vende"] == "Anita" && v["mia"] == false, "{t}");
    let texto = t.to_string();
    assert!(!texto.contains("ana.paz.mp") && !texto.contains("Ana Paz") && !texto.contains("ANA"), "{texto}");
    // Al reservar, Beto ve a quién pagarle.
    f.reserva(id);
    let v = f.beto.mia(&mut f.s, id);
    assert!(v["alias"] == "ana.paz.mp" && v["titular"] == "Ana Paz" && v["estado"] == "reservada" && v["falta"] == "2 horas", "{v}");
    assert!(!v.to_string().contains("\"ANA\""), "{v}");
    f.dora.mal(&mut f.s, "mercado_reservar", json!({"venta": id, "personaje": "Dorita", "acepto": true}), "lo reservó antes");
    f.ana.mal(&mut f.s, "mercado_retirar", json!({"venta": id}), "Ya está reservado");
    f.beto.bien(&mut f.s, "mercado_pagar", pago(id, "op-1234 5678"));
    // Ana ve quién pagó, y el comprobante no.
    let v = f.ana.mia(&mut f.s, id);
    assert!(v["pagador"] == "Beto Gómez" && v["operacion"] == "OP12345678" && v["estado"] == "pagada" && !v.to_string().contains("BETO"), "{v}");
    f.ana.mal(&mut f.s, "mercado_comprobante", json!({"venta": id}), "ya no está");
    for n in [&mut f.beto, &mut f.dora] {
        assert_eq!(n.bien(&mut f.s, "mercado_comprobante", json!({"venta": id}))["imagen"], format!("data:image/jpeg;base64,{}", foto(1)));
    }
    // El staff espera al vendedor.
    f.dora.mal(&mut f.s, "mercado_resolver", json!({"venta": id, "que": "aprobar"}), "Esa venta cambió");
    f.s.mails();
    f.ana.bien(&mut f.s, "mercado_cobre", json!({"venta": id, "si": true}));
    let m = f.s.mails();
    assert!(m.iter().any(|m| m.starts_with("dora@example.com") && m.contains("para revisar")), "{m:?}");
    let t = f.dora.todo(&mut f.s);
    let v = &t["revisar"][0];
    let mut ciro = Navegador::listo(&mut f.s, "10.1.1.4", "ciro");
    assert_ne!(ciro.todo(&mut f.s)["staff"], true);
    let r = ciro.pide(&mut f.s, "mercado_resolver", json!({"venta": id, "que": "aprobar"}));
    assert!(f.s.estado(id) != Estado::Vendida, "{r}");
    assert!(t["staff"] == true && v["vendedor"]["cuenta"] == "ANA" && v["comprador"]["cuenta"] == "BETO" && v["participo"] == false, "{t}");
    f.cuadra("antes de aprobar");
    assert_eq!(f.aprueba(id)["mensaje"], "Aprobada y entregada.");
    assert_eq!((f.s.guardados("Betito", obj), f.s.guardados("Anita", obj), f.s.estado(id)), (3, 47, Estado::Vendida));
    assert_eq!(f.s.chr("Betito").get("BancoInventory", "CantidadItems"), "1");
    f.cuadra("vendida");
    // Vendida, la comisión no vuelve. Y no se entrega dos veces.
    assert_eq!(f.s.saldo("ANA"), 70);
    assert!(dice(&f.aprueba(id), "Esa venta cambió"));
    f.beto.mal(&mut f.s, "mercado_recibir", json!({"venta": id, "personaje": "Betota"}), "Esa venta cambió");
    assert_eq!(f.s.guardados("Betito", obj), 3);
    // El comprador ya no necesita el alias.
    assert!(f.beto.mia(&mut f.s, id)["alias"].is_null());
    assert_eq!(f.beto.todo(&mut f.s)["venta"], json!([]));
    // Entra al juego y ahí está.
    let ui = f.s.juega(40, "beto", "Betito");
    let o = f.s.w.users[ui as usize].banco_invent.object[0];
    assert_eq!((o.obj_index, o.amount, f.s.w.users[ui as usize].banco_invent.nro_items), (obj, 3, 1));
}

const CORTES: [Corte; 3] = [Corte::Anotado, Corte::SinGuardar, Corte::Guardado];

/// Otra vuelta de lo que se hace al arrancar, y otra caída, no cambian nada.
fn y_otra_vez(f: &mut Feria, que: &str) {
    f.cuadra(que);
    f.s.w.mercado_revisar();
    f.s.se_cae();
    f.cuadra(&format!("{que}, otra vez"));
}

fn se_apaga_al_publicar(jugando: bool) {
    for corte in CORTES {
        let que = format!("publicar, {corte:?}, jugando: {jugando}");
        let mut f = feria();
        if jugando {
            f.s.juega(40, "ana", "Anita");
        }
        f.s.w.mercado.corte = Some(corte);
        f.ana.mal(&mut f.s, "mercado_publicar", publicar(f.obj, 5, "x1"), "corte de prueba");
        f.s.se_cae();
        // Con la bóveda guardada, la venta sigue; si no, se deshace y vuelve la comisión.
        let salio = corte == Corte::Guardado;
        assert_eq!((f.s.guardados("Anita", f.obj), f.s.saldo("ANA")), if salio { (45, 70) } else { (50, 100) }, "{que}");
        assert_eq!(f.s.estado(1), if salio { Estado::Venta } else { Estado::Anulada }, "{que}");
        y_otra_vez(&mut f, &que);
    }
}

fn se_apaga_al_entregar(jugando: bool) {
    for corte in CORTES {
        let que = format!("entregar, {corte:?}, jugando: {jugando}");
        let mut f = feria();
        let id = f.cobrada(5, "x2");
        if jugando {
            f.s.juega(40, "beto", "Betito");
        }
        f.s.w.mercado.corte = Some(corte);
        assert!(f.aprueba(id)["mensaje"].as_str().unwrap().contains("Todavía no se entregó"));
        f.s.se_cae();
        assert_eq!((f.s.guardados("Betito", f.obj), f.s.estado(id)), (5, Estado::Vendida), "{que}");
        y_otra_vez(&mut f, &que);
    }
}

fn se_apaga_al_retirar(jugando: bool) {
    for corte in CORTES {
        let que = format!("retirar, {corte:?}, jugando: {jugando}");
        let mut f = feria();
        let id = f.publica(5, "x3");
        if jugando {
            f.s.juega(40, "ana", "Anita");
        }
        f.s.w.mercado.corte = Some(corte);
        f.ana.mal(&mut f.s, "mercado_retirar", json!({"venta": id}), "corte de prueba");
        f.s.se_cae();
        assert_eq!((f.s.guardados("Anita", f.obj), f.s.saldo("ANA"), f.s.estado(id)), (50, 100, Estado::Retirada), "{que}");
        y_otra_vez(&mut f, &que);
    }
}

#[test]
fn si_se_apaga_al_publicar() {
    se_apaga_al_publicar(false);
}

#[test]
fn si_se_apaga_al_publicar_jugando() {
    se_apaga_al_publicar(true);
}

#[test]
fn si_se_apaga_al_entregar() {
    se_apaga_al_entregar(false);
}

#[test]
fn si_se_apaga_al_entregar_jugando() {
    se_apaga_al_entregar(true);
}

#[test]
fn si_se_apaga_al_retirar() {
    se_apaga_al_retirar(false);
}

#[test]
fn si_se_apaga_al_retirar_jugando() {
    se_apaga_al_retirar(true);
}

/// Le pasan el objeto a Anita, que lo pone en venta, y el servidor se cae: el que se lo pasó no lo vuelve a tener.
#[test]
fn lo_que_le_acaban_de_pasar() {
    let mut f = feria();
    let obj = f.obj;
    f.s.llenar("Betito", &[(obj, 9)]);
    f.s.llenar("Anita", &[(obj, COSAS - 9)]);
    let (a, b) = (f.s.juega(40, "ana", "Anita"), f.s.juega(41, "beto", "Betito"));
    let w = &mut f.s.w;
    w.users[a as usize].banco_invent.object[0].amount += 9;
    w.users[b as usize].banco_invent.object[0] = Default::default();
    w.users[b as usize].banco_invent.nro_items = 0;
    let antes = std::time::Instant::now();
    f.publica(COSAS as i64, "d1");
    println!("publicar con otro jugando: {:?}", antes.elapsed());
    f.s.se_cae();
    assert_eq!(f.s.guardados("Betito", obj), 0);
    f.cuadra("se cayó");
}

/// Jugando, la bóveda buena es la de la memoria: el guardado de después no puede pisar lo que se vendió.
#[test]
fn con_el_personaje_jugando() {
    let mut f = feria();
    let obj = f.obj;
    let ui = f.s.juega(40, "ana", "Anita");
    let id = f.publica(50, "j1");
    let b = |f: &Feria, ui: i16| {
        let b = &f.s.w.users[ui as usize].banco_invent;
        (b.object[0].obj_index, b.object[0].amount, b.nro_items)
    };
    assert_eq!(b(&f, ui), (0, 0, 0));
    f.s.sale(40);
    f.cuadra("salió");
    assert_eq!(f.s.guardados("Anita", obj), 0);
    let ui = f.s.juega(41, "ana", "Anita");
    assert_eq!(b(&f, ui), (0, 0, 0));
    f.ana.bien(&mut f.s, "mercado_retirar", json!({"venta": id}));
    assert_eq!(b(&f, ui), (obj, 50, 1));
    f.s.sale(41);
    f.cuadra("retirada");
    // Los avisos llegan por consola al que está, y por carta al que no.
    let id = f.publica(2, "j2");
    f.s.juega(42, "ana", "Anita");
    f.reserva(id);
    f.s.drain();
    assert!(f.s.dichos[&42].contains("Mercado> Reservaron"), "{:?}", f.s.dichos[&42]);
    // No se puede guardar el personaje: no pasa nada, y se devuelve la comisión.
    f.s.sale(42);
    let saldo = f.s.saldo("ANA");
    let p = f.s.save.join("Charfile/ANITA.chr");
    let q = f.s.save.join("Charfile/ANITA.otro");
    std::fs::rename(&p, &q).unwrap();
    f.ana.mal(&mut f.s, "mercado_publicar", publicar(obj, 1, "j3"), "ya no está en esa casilla");
    std::fs::rename(&q, &p).unwrap();
    assert_eq!(f.s.saldo("ANA"), saldo);
    f.cuadra("sin el personaje");
}

#[test]
fn con_la_boveda_llena_espera() {
    let mut f = feria();
    let obj = f.obj;
    let otro = vendible(&f.s.w, 1);
    let lleno = vec![(otro, 1); 40];
    f.s.llenar("Betito", &lleno);
    let id = f.cobrada(5, "l1");
    let r = f.aprueba(id);
    assert!(r["mensaje"].as_str().unwrap().contains("No entra en la bóveda de Betito"), "{r}");
    assert_eq!(f.s.estado(id), Estado::Aprobada);
    f.s.w.mercado_revisar();
    f.cuadra("llena");
    // La recibe otro personaje suyo, no uno ajeno.
    f.beto.mal(&mut f.s, "mercado_recibir", json!({"venta": id, "personaje": "Anita"}), "no es de tu cuenta");
    f.ana.mal(&mut f.s, "mercado_recibir", json!({"venta": id, "personaje": "Anita"}), "Esa venta cambió");
    let r = f.beto.bien(&mut f.s, "mercado_recibir", json!({"venta": id, "personaje": "Betota"}));
    assert!(r["mensaje"].as_str().unwrap().contains("bóveda de Betota"), "{r}");
    assert_eq!((f.s.guardados("Betito", obj), f.s.guardados("Betota", obj)), (0, 5));
    // Ya entregada a Betota pero sin anotar en el libro: elegir otro no la duplica.
    let id = f.cobrada(5, "l2");
    f.aprueba(id);
    f.s.llenar("Betota", &[]);
    f.s.w.mercado.corte = Some(Corte::Guardado);
    f.beto.mal(&mut f.s, "mercado_recibir", json!({"venta": id, "personaje": "Betota"}), "corte de prueba");
    f.s.w.mercado.corte = None;
    f.s.llenar("Betito", &[]);
    f.beto.bien(&mut f.s, "mercado_recibir", json!({"venta": id, "personaje": "Betito"}));
    assert_eq!((f.s.guardados("Betito", obj), f.s.guardados("Betota", obj), f.s.estado(id)), (0, 5, Estado::Vendida));
    // Cuando hace lugar llega sola. Un lugar es también la pila del mismo objeto.
    f.s.llenar("Betito", &lleno);
    let id = f.cobrada(4, "l3");
    f.aprueba(id);
    let mut casi = lleno.clone();
    casi[7] = (obj, 1);
    f.s.llenar("Betito", &casi);
    f.s.w.mercado_revisar();
    assert_eq!((f.s.guardados("Betito", obj), f.s.estado(id)), (5, Estado::Vendida));
}

#[test]
fn que_se_puede_publicar() {
    let mut f = feria();
    let obj = f.obj;
    let busca = |f: &Feria, c: &dyn Fn(&ao_data::objs::ObjData) -> bool| (1..=f.s.w.data.objs.num()).find(|&i| f.s.w.obj(i).is_ok_and(c)).unwrap();
    let newbie = busca(&f, &|o| o.newbie == 1);
    let faccion = busca(&f, &|o| o.real == 1 && o.newbie == 0);
    let oro = busca(&f, &|o| o.obj_type == 5);
    // D-664: las armas del Cofre de la Legión se venden por oro y no por plata.
    let cofre = busca(&f, &|o| o.sin_mercado);
    f.s.llenar("Anita", &[(obj, 50), (newbie, 1), (faccion, 1), (oro, 100), (cofre, 1)]);
    let r = f.ana.bien(&mut f.s, "mercado_boveda", json!({"personaje": "anita"}));
    let no: Vec<bool> = r["cosas"].as_array().unwrap().iter().map(|c| c["no"].is_null()).collect();
    assert_eq!(no, [true, false, false, false, false], "{r}");
    f.beto.mal(&mut f.s, "mercado_boveda", json!({"personaje": "Anita"}), "no es de tu cuenta");
    let con = |k: &str, v: Value| {
        let mut p = publicar(obj, 1, "q");
        p[k] = v;
        p
    };
    let mut de = |p: Value, t: &str| f.ana.mal(&mut f.s, "mercado_publicar", p, t);
    for (i, o, t) in [(2, newbie, "newbie"), (3, faccion, "facción"), (4, oro, "no se puede vender"), (5, cofre, "por oro en el juego")] {
        let mut p = con("lugar", json!(i));
        p["objeto"] = json!(o);
        de(p, t);
    }
    de(con("acepto", json!(false)), "mayor de 18");
    de(con("personaje", json!("Betito")), "no es de tu cuenta");
    de(con("personaje", json!("../Charfile/Anita")), "no es de tu cuenta");
    for x in [0, 41, -1, 100_000] {
        de(con("lugar", json!(x)), "ya no está en esa casilla");
    }
    for x in [0, -5, 51, 32_767] {
        de(con("cantidad", json!(x)), "ya no está en esa casilla");
    }
    de(con("cantidad", json!(65_537)), "Esa venta cambió");
    de(con("objeto", json!(otro_que(obj))), "ya no está en esa casilla");
    for x in [0, 99, -5000, 5_000_001] {
        de(con("precio", json!(x)), "El precio va de $100 a $5.000.000");
    }
    de(con("alias", json!("a b c d e f")), "alias");
    de(con("titular", json!("X")), "titular");
    de(con("pedido", json!("")), "Recargá");
    assert_eq!((f.s.saldo("ANA"), f.s.guardados("Anita", obj)), (100, 50));
    // Con 100 créditos alcanza para tres.
    for i in 0..3 {
        f.publica(1, &format!("t{i}"));
    }
    f.ana.mal(&mut f.s, "mercado_publicar", publicar(obj, 1, "t3"), "hacen falta 30 créditos");
    f.s.w.premium.libro.as_mut().unwrap().acreditar("ANA", Bolsillo::Regalo, 1000, "prueba", "", "", None, 1).unwrap();
    for i in 3..10 {
        f.publica(1, &format!("t{i}"));
    }
    f.ana.mal(&mut f.s, "mercado_publicar", publicar(obj, 1, "t10"), "Ya tenés 10 publicaciones");
    // Un personaje con ventas abiertas no se borra: es a donde vuelven.
    assert!(f.s.w.premium.libro.as_ref().unwrap().venta_abierta_con("ANA", "ANITA").unwrap());
}

fn otro_que(o: i16) -> i16 {
    o + 1
}

#[test]
fn los_plazos() {
    let mut f = feria();
    // Sin pagar en 2 horas vuelve a la venta. A la tercera, no reserva más por una semana.
    let id = f.publica(5, "v1");
    for i in 0..3 {
        f.reserva(id);
        f.s.pasan(2 * 3600 - 60);
        assert_eq!(f.s.estado(id), Estado::Reservada);
        if i == 0 {
            f.beto.bien(&mut f.s, "mercado_cancelar", json!({"venta": id}));
        }
        f.s.pasan(120);
        assert_eq!(f.s.estado(id), Estado::Venta);
    }
    f.beto.mal(&mut f.s, "mercado_reservar", json!({"venta": id, "personaje": "Betito", "acepto": true}), "3 reservas sin pagar");
    f.s.pasan(7 * DIA + 60);
    f.reserva(id);
    f.beto.bien(&mut f.s, "mercado_pagar", pago(id, "123456"));
    // El vendedor no contesta en un día: lo decide el staff, aunque después confirme.
    f.s.pasan(DIA + 60);
    assert_eq!(f.s.estado(id), Estado::Reclamo);
    f.ana.bien(&mut f.s, "mercado_cobre", json!({"venta": id, "si": true}));
    assert_eq!(f.s.estado(id), Estado::Confirmada);
    f.s.pasan(60 * DIA);
    assert_eq!(f.s.estado(id), Estado::Confirmada, "pagada no vence nunca");
    f.aprueba(id);
    // A los 30 días sin vender vuelve, con la comisión.
    let saldo = f.s.saldo("ANA");
    let otra = f.publica(5, "v2");
    f.s.pasan(30 * DIA - 60);
    assert_eq!(f.s.estado(otra), Estado::Venta);
    f.s.pasan(120);
    assert_eq!((f.s.estado(otra), f.s.saldo("ANA"), f.s.guardados("Anita", f.obj)), (Estado::Retirada, saldo, 45));
    f.cuadra("vencida");
    // A los 90 de terminada se borran el comprobante y los nombres.
    let foto = f.s.save.join(format!("Mercado/{id}-1.jpg"));
    assert!(foto.is_file());
    f.s.pasan(61 * DIA);
    assert!(!foto.is_file());
    let v = f.s.w.premium.libro.as_ref().unwrap().venta(id).unwrap().unwrap();
    assert!(v.alias.is_empty() && v.titular.is_empty() && v.pagador.is_empty() && v.nombre.len() > 1, "{v:?}");
}

#[test]
fn los_reclamos() {
    let mut f = feria();
    let id = f.publica(5, "r1");
    f.reserva(id);
    // Comprobantes que no sirven.
    for (k, v, t) in [
        ("pagador", json!("x"), "titular"),
        ("operacion", json!("12"), "número de operación"),
        ("imagen", json!("no es base64!"), "imagen"),
        ("imagen", json!(base64::engine::general_purpose::STANDARD.encode("<svg onload=alert(1)>")), "imagen"),
        ("imagen", json!(""), "imagen"),
    ] {
        let mut p = pago(id, "999888");
        p[k] = v;
        f.beto.mal(&mut f.s, "mercado_pagar", p, t);
    }
    f.dora.mal(&mut f.s, "mercado_pagar", pago(id, "999888"), "Esa venta cambió");
    f.beto.bien(&mut f.s, "mercado_pagar", pago(id, "999888"));
    f.beto.mal(&mut f.s, "mercado_cobre", json!({"venta": id, "si": true}), "Esa venta cambió");
    f.ana.bien(&mut f.s, "mercado_cobre", json!({"venta": id, "si": false}));
    assert_eq!(f.s.estado(id), Estado::Reclamo);
    // El staff pide otro comprobante; hablan, y lo rechaza con falta.
    f.dora.mal(&mut f.s, "mercado_resolver", json!({"venta": id, "que": "datos"}), "Escribí el motivo");
    f.dora.bien(&mut f.s, "mercado_resolver", json!({"venta": id, "que": "datos", "nota": "Subí uno donde se vea la fecha"}));
    assert_eq!(f.beto.mia(&mut f.s, id)["nota"], "Subí uno donde se vea la fecha");
    f.beto.bien(&mut f.s, "mercado_decir", json!({"venta": id, "texto": "Es de hoy <b>a la tarde</b>"}));
    f.beto.bien(&mut f.s, "mercado_pagar", pago(id, "999888"));
    for _ in 0..3 {
        f.beto.bien(&mut f.s, "mercado_pagar", pago(id, "999888"));
    }
    f.beto.mal(&mut f.s, "mercado_pagar", pago(id, "999888"), "varios comprobantes");
    f.ana.mal(&mut f.s, "mercado_resolver", json!({"venta": id, "que": "aprobar"}), "Esa venta cambió");
    let pasos = f.dora.todo(&mut f.s)["revisar"][0]["pasos"].to_string();
    assert!(pasos.contains("Es de hoy") && pasos.contains("El comprador"), "{pasos}");
    f.dora.bien(&mut f.s, "mercado_resolver", json!({"venta": id, "que": "rechazar", "falta": true, "nota": "El comprobante es falso"}));
    assert_eq!(f.s.estado(id), Estado::Venta);
    f.cuadra("rechazada");
    // Lo que escribió Beto no puede quedar como dicho por el staff.
    let pasos = f.ana.mia(&mut f.s, id)["pasos"].clone();
    let dijo = |t: &str| pasos.as_array().unwrap().iter().find(|p| p["que"].as_str().unwrap().contains(t)).unwrap()["quien"].clone();
    assert_eq!((dijo("Es de hoy"), dijo("sube el comprobante"), dijo("es falso"), dijo("pide: ")), (json!("Otro comprador"), json!("Otro comprador"), json!("El staff"), json!("El staff")), "{pasos}");
    // Vuelve a la venta sin rastros de Beto para el que la compre después, y su comprobante no lo ve nadie.
    f.beto.mal(&mut f.s, "mercado_comprobante", json!({"venta": id}), "ya no está");
    f.dora.bien(&mut f.s, "mercado_reservar", json!({"venta": id, "personaje": "Dorita", "acepto": true}));
    let v = f.dora.mia(&mut f.s, id);
    assert!(!v.to_string().contains("Es de hoy") && !v.to_string().contains("falso"), "{v}");
    f.dora.mal(&mut f.s, "mercado_comprobante", json!({"venta": id}), "ya no está");
    // El número de operación ya quedó usado por esta venta; en otra no sirve.
    let otra = f.publica(5, "r2");
    f.reserva(otra);
    f.beto.mal(&mut f.s, "mercado_pagar", pago(otra, "999888"), "ya se usó en otra compra");
    // Dora es del staff, pero no en su propia compra.
    f.dora.bien(&mut f.s, "mercado_pagar", pago(id, "555444"));
    f.ana.bien(&mut f.s, "mercado_cobre", json!({"venta": id, "si": true}));
    f.dora.mal(&mut f.s, "mercado_resolver", json!({"venta": id, "que": "aprobar"}), "en la que participás");
    // Con tres reclamos perdidos no usa más el mercado.
    for i in 0..2 {
        let v = f.publica(1, &format!("r{}", 5 + i));
        if i == 0 {
            f.beto.bien(&mut f.s, "mercado_cancelar", json!({"venta": otra}));
        }
        f.reserva(v);
        f.beto.bien(&mut f.s, "mercado_pagar", pago(v, &format!("77000{i}")));
        f.ana.bien(&mut f.s, "mercado_cobre", json!({"venta": v, "si": false}));
        f.s.w.premium.libro.as_mut().unwrap().acreditar("ANA", Bolsillo::Regalo, 30, "prueba", "", "", None, 1).unwrap();
        f.dora.bien(&mut f.s, "mercado_resolver", json!({"venta": v, "que": "rechazar", "falta": true, "nota": "No llegó"}));
    }
    assert!(f.beto.todo(&mut f.s)["no_puede"].as_str().unwrap().contains("perdió varios reclamos"));
    f.beto.mal(&mut f.s, "mercado_reservar", json!({"venta": otra, "personaje": "Betito", "acepto": true}), "perdió varios reclamos");
}

/// Aunque la cuenta tenga apagado el código, vender y comprar lo piden una vez por sesión.
#[test]
fn hace_falta_el_codigo_del_mail() {
    let mut f = feria();
    let id = f.publica(5, "c1");
    vb6compat::ini::write_var(&f.s.save.join("Cuentas/BETO.cnt"), "SEGURIDAD", "Codigo", Some("0")).unwrap();
    f.s.mails();
    let mut n = Navegador::nuevo("10.1.1.50");
    assert_eq!(n.entra(&mut f.s, "beto", "secreta")["adentro"], true);
    // Mirar, sí.
    assert_eq!(n.todo(&mut f.s)["venta"][0]["id"], id);
    let datos = json!({"venta": id, "personaje": "Betito", "acepto": true});
    let r = n.pide(&mut f.s, "mercado_reservar", datos.clone());
    assert_eq!(r["codigo"], json!({"para": 5, "correo": "b***@e***.com"}), "{r}");
    assert_eq!(f.s.estado(id), Estado::Venta);
    let c = f.s.codigo();
    n.bien(&mut f.s, "codigo", json!({"codigo": c}));
    n.bien(&mut f.s, "mercado_reservar", datos);
    assert_eq!(f.s.estado(id), Estado::Reservada);
    // En otra sesión lo vuelve a pedir; sin el mail confirmado no se puede.
    vb6compat::ini::write_var(&f.s.save.join("Cuentas/BETO.cnt"), "SEGURIDAD", "MailOk", Some("")).unwrap();
    let mut n = Navegador::nuevo("10.1.1.51");
    n.entra(&mut f.s, "beto", "secreta");
    n.mal(&mut f.s, "mercado_pagar", pago(id, "123456"), "confirmá tu mail");
    // Sin sesión, nada.
    for a in ["mercado", "mercado_boveda", "mercado_publicar", "mercado_resolver", "mercado_comprobante"] {
        assert_eq!(Navegador::nuevo("10.1.1.52").pide(&mut f.s, a, json!({"venta": id}))["afuera"], true, "{a}");
    }
}

/// Si el que aprueba no existe todavía, nadie puede crear ese personaje y quedarse con el permiso.
#[test]
fn el_nombre_del_que_aprueba_no_lo_toma_cualquiera() {
    let mut f = feria();
    let nuevo = |s: &mut Srv, pj: &str| {
        s.w.accept(40, "10.6.0.40");
        s.enviar(40, &ClientPacket::ConnectAccount { user_name: "beto".into(), user_password: "secreta".into() });
        s.enviar(
            40,
            &ClientPacket::LoginNewChar {
                user_name: pj.into(),
                account: "beto".into(),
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
        let esta = s.save.join(format!("Charfile/{}.chr", pj.to_uppercase())).is_file();
        s.sale(40);
        esta
    };
    vb6compat::ini::write_var(&f.s.save.join("Cuentas/BETO.cnt"), "SEGURIDAD", "Codigo", Some("0")).unwrap();
    assert!(!nuevo(&mut f.s, "zulma"));
    assert!(nuevo(&mut f.s, "Zulmita"));
}

#[test]
fn la_espera_despues_de_cambiar_el_mail() {
    let mut f = feria_con("[mercado]\nespera_dias = 7\n");
    let hoy = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    vb6compat::ini::write_var(&f.s.save.join("Cuentas/ANA.cnt"), "SEGURIDAD", "MailDesde", Some(&hoy.to_string())).unwrap();
    f.ana.mal(&mut f.s, "mercado_publicar", publicar(f.obj, 1, "e1"), "se habilita en 7 días");
    f.s.pasan(7 * DIA + 5);
    f.publica(1, "e1");
}

/// Con el mercado o la tienda apagados: lo que nadie reservó vuelve y lo que está en marcha se termina.
#[test]
fn apagarlo_devuelve_todo() {
    for apagar in ["[mercado]\nactivo = false\n", "[premium]\nactivo = false\n"] {
        let mut f = feria();
        let libre = f.publica(5, "a1");
        let en_marcha = f.cobrada(7, "a2");
        f.s.toml.push_str(apagar);
        f.s.se_cae();
        assert_eq!(f.s.guardados("Anita", f.obj), 43, "{apagar}");
        if apagar.contains("premium") {
            // Sin la tienda no hay libro: el mercado no contesta, y no se pierde nada.
            f.ana = Navegador::nuevo("10.1.1.1");
            f.ana.entra(&mut f.s, "ana", "secreta");
            let c = f.s.codigo();
            f.ana.pide(&mut f.s, "codigo", json!({"codigo": c}));
            f.ana.mal(&mut f.s, "mercado", json!({}), "cerrado");
            f.ana.mal(&mut f.s, "mercado_publicar", publicar(f.obj, 1, "a3"), "no está disponible");
            f.s.toml = f.s.toml.replace(apagar, "");
            f.s.se_cae();
        }
        assert_eq!((f.s.estado(libre), f.s.estado(en_marcha), f.s.saldo("ANA")), (Estado::Retirada, Estado::Confirmada, 70), "{apagar}");
        f.cuadra(apagar);
        f.dora = Navegador::listo(&mut f.s, "10.1.1.3", "dora");
        f.aprueba(en_marcha);
        assert_eq!(f.s.guardados("Betito", f.obj), 7);
        f.cuadra(apagar);
    }
}

/// D-647: el respaldo trae la copia del libro y no el libro. Con la tienda apagada también se devuelve lo que estaba en venta.
#[test]
fn un_respaldo_con_la_tienda_apagada_devuelve_lo_que_estaba_en_venta() {
    let mut f = feria();
    f.publica(5, "a1");
    assert_eq!(f.s.guardados("Anita", f.obj), 45);
    let copia = f.s.save.join("Dat/creditos-copia.db");
    f.s.w.premium.libro.as_ref().unwrap().copiar(&copia).unwrap();
    f.s.w.premium.libro = None;
    for x in ["creditos.db", "creditos.db-wal", "creditos.db-shm"] {
        let _ = std::fs::remove_file(f.s.save.join(x));
    }
    f.s.toml.push_str("[premium]\nactivo = false\n");
    f.s.se_cae();
    assert_eq!(f.s.guardados("Anita", f.obj), 50);
}

// ------------------------------------------------------------------ personajes (D-566)

const CARA: i32 = 7;

impl Srv {
    fn tocar(&self, pj: &str, cosas: &[(&str, &str, &str)]) {
        let p = self.save.join(format!("Charfile/{}.chr", pj.to_uppercase()));
        let mut f = ProfileFile::load(&p);
        for (s, k, v) in cosas {
            f.set(s, k, Some(v));
        }
        f.save(&p).unwrap();
    }

    fn lista(&self, cuenta: &str) -> Vec<String> {
        let f = ProfileFile::load(&self.save.join(format!("Cuentas/{cuenta}.cnt")));
        let n: usize = f.get("PJS", "NumPjs").parse().unwrap();
        (1..=n).map(|i| f.get("PJS", &format!("PJ{i}"))).collect()
    }

    /// Quiere entrar al juego. `Err`: lo que le contestaron.
    fn intenta(&mut self, conn: i32, cuenta: &str, pj: &str) -> Result<(), String> {
        let f = self.save.join(format!("Cuentas/{}.cnt", cuenta.to_uppercase()));
        vb6compat::ini::write_var(&f, "SEGURIDAD", "Codigo", Some("0")).unwrap();
        self.dichos.remove(&conn);
        self.w.accept(conn, &format!("10.6.0.{conn}"));
        self.enviar(conn, &ClientPacket::ConnectAccount { user_name: cuenta.into(), user_password: "secreta".into() });
        self.enviar(conn, &ClientPacket::LoginExistingChar { user_name: pj.into(), cuenta: cuenta.into() });
        vb6compat::ini::write_var(&f, "SEGURIDAD", "Codigo", Some("1")).unwrap();
        if self.w.usuario_conectado(pj) > 0 {
            self.sale(conn);
            return Ok(());
        }
        Err(self.dichos.remove(&conn).unwrap_or_default())
    }

    /// Lo que le contestan al que quiere borrar un personaje.
    fn borra(&mut self, conn: i32, cuenta: &str, pj: &str) -> String {
        let f = self.save.join(format!("Cuentas/{}.cnt", cuenta.to_uppercase()));
        vb6compat::ini::write_var(&f, "SEGURIDAD", "Codigo", Some("0")).unwrap();
        self.w.accept(conn, &format!("10.6.0.{conn}"));
        self.enviar(conn, &ClientPacket::ConnectAccount { user_name: cuenta.into(), user_password: "secreta".into() });
        vb6compat::ini::write_var(&f, "SEGURIDAD", "Codigo", Some("1")).unwrap();
        let ui = self.w.users.iter().position(|u| u.conn_id == conn).unwrap() as i16;
        self.w.borrar_personaje(ui, &format!("{pj}|secreta"));
        self.w.flush_buffer(ui);
        self.drain();
        self.sale(conn);
        assert!(self.save.join(format!("Charfile/{}.chr", pj.to_uppercase())).is_file());
        self.dichos.remove(&conn).unwrap_or_default()
    }

    fn congelado(&self, pj: &str) -> String {
        self.chr(pj).get("MERCADO", "Congelado")
    }

    fn acredita(&mut self, cuenta: &str, n: i64) {
        self.w.premium.libro.as_mut().unwrap().acreditar(cuenta, Bolsillo::Regalo, n, "prueba", "", "", None, 1).unwrap();
    }
}

fn publicar_a(pj: &str, pedido: &str) -> Value {
    json!({"personaje": pj, "precio": 90000, "alias": "ana.paz.mp", "titular": "Ana Paz", "pedido": pedido, "acepto": true})
}

/// La feria, con Anita lista para vender: nivel 30 y todo lo que puede tener de su dueña.
fn feria_de_personajes(mas: &str) -> Feria {
    let mut f = feria_con(mas);
    f.s.acredita("ANA", 200);
    let cara = f.s.save.join(format!("Caras/{CARA}.cara"));
    std::fs::create_dir_all(cara.parent().unwrap()).unwrap();
    std::fs::write(&cara, b"dibujo").unwrap();
    f.s.tocar(
        "Anita",
        &[
            ("STATS", "ELV", "30"),
            ("STATS", "GLD", "1234"),
            ("CONTACTO", "Email", "ana@example.com"),
            ("INIT", "LastIP1", "10.6.0.2 - 01-01-2026:10:00:00"),
            ("INIT", "LastIP2", "10.6.0.3 - 01-01-2026:10:00:00"),
            ("CARA", "Id", &CARA.to_string()),
            ("CARA", "Puesta", "1"),
            ("ASPECTOS", "Puestos", "3,4"),
            ("ASPECTOS", "Colores", "3:5"),
            ("FAMILIAR", "Nombre", "Copito"),
        ],
    );
    for (n, t) in [("Amigos/ANITA.txt", "Betito\r\n"), ("Amigos/BETITO.txt", "Anita\r\nDorita\r\n"), ("Casamientos.txt", "Anita\tDorita\r\n")] {
        let p = f.s.save.join(n);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, t).unwrap();
    }
    // Los casamientos se leen al arrancar.
    f.s.se_cae();
    f.ana = Navegador::listo(&mut f.s, "10.1.1.1", "ana");
    f.beto = Navegador::listo(&mut f.s, "10.1.1.2", "beto");
    f.dora = Navegador::listo(&mut f.s, "10.1.1.3", "dora");
    f.s.w.correo_sistema("Anita", "Betito", "un secreto de Ana", None, 0);
    f
}

impl Feria {
    fn vende(&mut self, pj: &str, pedido: &str) -> i64 {
        self.ana.bien(&mut self.s, "mercado_publicar_personaje", publicar_a(pj, pedido));
        self.ana.todo(&mut self.s)["mias"][0]["id"].as_i64().unwrap()
    }

    /// Reservado, pagado y cobrado: sólo falta el staff.
    fn cobrado(&mut self, pj: &str, pedido: &str) -> i64 {
        let id = self.vende(pj, pedido);
        self.beto.bien(&mut self.s, "mercado_reservar", json!({"venta": id, "acepto": true}));
        self.beto.bien(&mut self.s, "mercado_pagar", pago(id, &format!("OP{pedido}00000")));
        self.ana.bien(&mut self.s, "mercado_cobre", json!({"venta": id, "si": true}));
        id
    }

    /// Anita está en una sola cuenta, y congelada si y sólo si su venta no terminó.
    fn anita_cuadra(&self, id: i64, donde: &str) {
        let (a, b) = (self.s.lista("ANA"), self.s.lista("BETO"));
        let en = |l: &[String]| l.iter().filter(|p| *p == "Anita").count();
        let vendida = self.s.estado(id) == Estado::Vendida;
        assert_eq!((en(&a), en(&b)), if vendida { (0, 1) } else { (1, 0) }, "{donde}: ANA {a:?}, BETO {b:?}");
        let c = if self.s.estado(id).abierta() { id.to_string() } else { String::new() };
        assert_eq!(self.s.congelado("Anita"), c, "{donde}");
        // Lo suyo va siempre con ella.
        assert_eq!((self.s.guardados("Anita", self.obj), self.s.chr("Anita").get("STATS", "GLD")), (COSAS as i32, "1234".into()), "{donde}");
    }

    /// No queda nada de Ana.
    fn anita_limpia(&self, donde: &str) {
        let c = self.s.chr("Anita");
        for (s, k) in [("CONTACTO", "Email"), ("INIT", "LastIP1"), ("INIT", "LastIP2"), ("CARA", "Id"), ("ASPECTOS", "Puestos"), ("ASPECTOS", "Colores")] {
            assert_eq!(c.get(s, k), "", "{donde}: [{s}] {k}");
        }
        assert_eq!(c.get("FAMILIAR", "Nombre"), "Copito", "{donde}");
        let hay = |n: &str| std::fs::read_to_string(self.s.save.join(n)).unwrap_or_default();
        assert!(!self.s.save.join(format!("Caras/{CARA}.cara")).exists(), "{donde}");
        assert!(!hay("Correo/ANITA.txt").contains("secreto") && hay("Amigos/ANITA.txt").is_empty(), "{donde}");
        assert_eq!((hay("Amigos/BETITO.txt").trim(), hay("Casamientos.txt").trim()), ("Dorita", ""), "{donde}");
    }
}

#[test]
fn un_personaje_de_punta_a_punta() {
    let mut f = feria_de_personajes("");
    let saldo = f.s.saldo("ANA");
    let id = f.vende("anita", "p1");
    f.anita_cuadra(id, "en venta");
    assert_eq!(f.s.saldo("ANA"), saldo - 150);
    assert_eq!(f.ana.bien(&mut f.s, "mercado_publicar_personaje", publicar_a("Anita", "p1"))["mensaje"], "Ya estaba publicado.");
    assert_eq!(f.s.saldo("ANA"), saldo - 150);
    // Se ve lo que se compra, sin la cara de la dueña, su cuenta ni su alias.
    let t = f.beto.todo(&mut f.s);
    let v = &t["venta"][0];
    let p = &v["personaje"];
    assert!(v["nombre"].as_str().unwrap().starts_with("Anita (") && v["nombre"].as_str().unwrap().ends_with(", nivel 30)"), "{v}");
    assert!(p["nivel"] == 30 && p["oro"] == 1234 && p["dibujo"]["cara"] == "" && p["dibujo"]["cuerpo"].as_i64().unwrap() > 0, "{v}");
    let texto = t.to_string();
    assert!(!texto.contains("ana.paz.mp") && !texto.contains("Ana Paz") && !texto.contains("\"ANA\"") && t["objetos"] == json!([]), "{texto}");
    let r = f.beto.bien(&mut f.s, "mercado_personaje", json!({"venta": id}));
    let ficha = &r["ficha"];
    assert!(ficha["boveda"][0]["cantidad"] == COSAS && ficha["mascota"].is_null() == (f.s.chr("Anita").get("FAMILIAR", "Tipo") == "0"), "{r}");
    assert!(ficha["inventario"].as_array().unwrap().iter().any(|x| x["puesto"] == true) && ficha["atributos"][0][0] == "Fuerza", "{r}");
    assert!(!r.to_string().contains("example.com") && !r.to_string().contains("10.6.0"), "{r}");
    // Nadie juega con ella, ni la borra, ni la usa para otra cosa del mercado.
    let e = f.s.intenta(40, "ana", "Anita").unwrap_err();
    assert!(e.contains("está en venta"), "{e}");
    let t = f.ana.todo(&mut f.s);
    assert!(t["personajes"] == json!([]) && f.ana.pide(&mut f.s, "resumen", json!({}))["personajes"][0]["en_venta"] == true, "{t}");
    f.ana.mal(&mut f.s, "mercado_publicar", publicar(f.obj, 1, "p2"), "Anita está en venta");
    f.ana.mal(&mut f.s, "mercado_reservar", json!({"venta": id, "acepto": true}), "Es una venta tuya");
    // Reservada, la ficha la ven los dos y el staff.
    f.beto.bien(&mut f.s, "mercado_reservar", json!({"venta": id, "acepto": true}));
    assert_eq!(f.beto.mia(&mut f.s, id)["es_personaje"], true);
    f.ana.mal(&mut f.s, "mercado_retirar", json!({"venta": id}), "Ya está reservado");
    for n in [&mut f.ana, &mut f.beto, &mut f.dora] {
        n.bien(&mut f.s, "mercado_personaje", json!({"venta": id}));
    }
    f.s.cuenta(50, "caro", &["Carito"]);
    let mut caro = Navegador::listo(&mut f.s, "10.1.1.9", "caro");
    caro.mal(&mut f.s, "mercado_personaje", json!({"venta": id}), "ya no está");
    caro.mal(&mut f.s, "mercado_personaje", json!({"personaje": "Anita"}), "ya no está");
    f.beto.bien(&mut f.s, "mercado_pagar", pago(id, "1234567"));
    f.ana.bien(&mut f.s, "mercado_cobre", json!({"venta": id, "si": true}));
    f.anita_cuadra(id, "antes de aprobar");
    assert!(f.s.chr("Anita").get("CONTACTO", "Email").contains("ana@"), "hasta que se vende no se borra nada");
    f.s.mails();
    assert_eq!(f.aprueba(id)["mensaje"], "Aprobada y entregada.");
    f.anita_cuadra(id, "vendida");
    f.anita_limpia("vendida");
    assert_eq!((f.s.lista("ANA"), f.s.lista("BETO"), f.s.saldo("ANA")), (vec![], vec!["Betito".into(), "Betota".into(), "Anita".to_string()], saldo - 150));
    let m = f.s.mails();
    assert!(m.iter().any(|m| m.starts_with("ana@") && m.contains("Se vendió Anita")) && m.iter().any(|m| m.starts_with("beto@") && m.contains("ya está en tu cuenta")), "{m:?}");
    // Lo que le avisan a Ana no le llega a Anita, que ya no es de ella.
    let cartas = f.s.w.correo_leer("Anita");
    assert!(!cartas.iter().any(|c| c.texto.contains("Se vendió")), "{cartas:?}");
    assert!(f.s.intenta(41, "ana", "Anita").unwrap_err().contains("no es de su cuenta"));
    f.s.intenta(42, "beto", "Anita").unwrap();
    f.anita_cuadra(id, "después de jugar");
    // No se revende por 30 días.
    f.s.acredita("BETO", 500);
    f.beto.mal(&mut f.s, "mercado_publicar_personaje", publicar_a("Anita", "b1"), "Cambió de dueño hace poco. Se puede volver a vender en 30 días");
    f.s.pasan(30 * DIA + 60);
    f.beto.bien(&mut f.s, "mercado_publicar_personaje", publicar_a("Anita", "b1"));
}

#[test]
fn si_se_apaga_con_un_personaje() {
    // Al ponerlo en venta.
    for corte in CORTES {
        let que = format!("publicar, {corte:?}");
        let mut f = feria_de_personajes("");
        let saldo = f.s.saldo("ANA");
        f.s.w.mercado.corte = Some(corte);
        f.ana.mal(&mut f.s, "mercado_publicar_personaje", publicar_a("Anita", "x1"), "corte de prueba");
        f.s.se_cae();
        let salio = corte == Corte::Guardado;
        assert_eq!((f.s.estado(1), f.s.saldo("ANA")), if salio { (Estado::Venta, saldo - 150) } else { (Estado::Anulada, saldo) }, "{que}");
        f.anita_cuadra(1, &que);
        assert_eq!(f.s.intenta(40, "ana", "Anita").is_err(), salio, "{que}");
    }
    // Al retirarlo.
    for corte in CORTES {
        let que = format!("retirar, {corte:?}");
        let mut f = feria_de_personajes("");
        let saldo = f.s.saldo("ANA");
        let id = f.vende("Anita", "x2");
        f.s.w.mercado.corte = Some(corte);
        f.ana.mal(&mut f.s, "mercado_retirar", json!({"venta": id}), "corte de prueba");
        f.s.se_cae();
        assert_eq!((f.s.estado(id), f.s.saldo("ANA")), (Estado::Retirada, saldo), "{que}");
        f.anita_cuadra(id, &que);
        // Volvió con todo lo suyo.
        assert_eq!(f.s.chr("Anita").get("CARA", "Id"), CARA.to_string(), "{que}");
        f.s.intenta(40, "ana", "Anita").unwrap();
    }
}

#[test]
fn si_se_apaga_al_cambiar_de_dueno() {
    for corte in [Corte::Anotado, Corte::EnLasDos, Corte::SinGuardar, Corte::Guardado] {
        let que = format!("entregar, {corte:?}");
        let mut f = feria_de_personajes("");
        let id = f.cobrado("Anita", "x3");
        f.s.w.mercado.corte = Some(corte);
        assert!(f.aprueba(id)["mensaje"].as_str().unwrap().contains("Todavía no se entregó"), "{que}");
        // Si quedó en el medio no entra ninguno de los dos.
        if corte != Corte::Guardado {
            assert!(f.s.intenta(40, "ana", "Anita").is_err() && f.s.intenta(41, "beto", "Anita").is_err(), "{que}");
        }
        f.s.se_cae();
        assert_eq!(f.s.estado(id), Estado::Vendida, "{que}");
        for vuelta in ["", ", otra vez"] {
            f.anita_cuadra(id, &format!("{que}{vuelta}"));
            f.anita_limpia(&format!("{que}{vuelta}"));
            f.s.w.mercado_revisar();
            f.s.se_cae();
        }
        f.s.intenta(42, "beto", "Anita").unwrap();
        assert!(f.s.intenta(43, "ana", "Anita").is_err(), "{que}");
    }
}

#[test]
fn que_personaje_se_puede_vender() {
    let mut f = feria_de_personajes("");
    let obj = f.obj;
    let chr = f.s.save.join("Charfile/ANITA.chr");
    let bueno = std::fs::read(&chr).unwrap();
    for (sec, k, v, t) in [
        ("STATS", "ELV", "24".to_string(), "desde el nivel 25"),
        ("FLAGS", "Ban", "1".into(), "baneado"),
        ("COUNTERS", "Pena", "5".into(), "preso"),
        ("GUILD", "GUILDINDEX", "1".into(), "clan"),
        ("BovedaExtra", "Obj41", format!("{obj}-1"), "pestañas compradas"),
        ("Inventory", "Obj7", "2124-1-0".into(), "Juramento del León, que no se vende por plata"),
        ("Inventory", "Obj30", "2137-1-0".into(), "no se vende por plata"),
        ("BancoInventory", "Obj4", "2136-1".into(), "no se vende por plata"),
    ] {
        f.s.tocar("Anita", &[(sec, k, &v)]);
        f.ana.mal(&mut f.s, "mercado_publicar_personaje", publicar_a("Anita", "q"), t);
        let r = f.ana.bien(&mut f.s, "mercado_mios", json!({}));
        assert!(r["mios"][0]["no"].as_str().unwrap().contains(t), "{r}");
        std::fs::write(&chr, &bueno).unwrap();
    }
    assert!(f.ana.bien(&mut f.s, "mercado_mios", json!({}))["mios"][0]["no"].is_null());
    f.dora.mal(&mut f.s, "mercado_publicar_personaje", publicar_a("Dorita", "q"), "Es del staff");
    f.beto.mal(&mut f.s, "mercado_publicar_personaje", publicar_a("Anita", "q"), "no es de tu cuenta");
    // Jugando no.
    f.s.juega(40, "ana", "Anita");
    f.ana.mal(&mut f.s, "mercado_publicar_personaje", publicar_a("Anita", "q"), "Está jugando");
    f.s.sale(40);
    // Con algo sin terminar tampoco: una venta, una carta con algo adentro, una subasta.
    let id = f.publica(1, "o1");
    f.ana.mal(&mut f.s, "mercado_publicar_personaje", publicar_a("Anita", "q"), "ventas o compras del mercado");
    f.ana.bien(&mut f.s, "mercado_retirar", json!({"venta": id}));
    f.s.w.correo_sistema("Anita", "Banco", "tu premio", None, 500);
    f.ana.mal(&mut f.s, "mercado_publicar_personaje", publicar_a("Anita", "q"), "sin retirar en sus cartas");
    f.s.w.correo_guardar("Anita", &[]);
    let lote = ao_game::casa_subastas::LoteCasa { id: 1, vendedor: "Betito".into(), ofertante: "ANITA".into(), obj, cant: 1, oferta: 10, ..Default::default() };
    f.s.w.sociales.casa.cargada = true;
    f.s.w.sociales.casa.lotes.push(lote);
    f.ana.mal(&mut f.s, "mercado_publicar_personaje", publicar_a("Anita", "q"), "subasta");
    f.s.w.sociales.casa.lotes.clear();
    // Los créditos, el precio y las reglas, como con un objeto.
    for (k, v, t) in [("precio", json!(99), "El precio va"), ("alias", json!("x"), "alias"), ("acepto", json!(false), "mayor de 18"), ("pedido", json!(""), "Recargá")] {
        let mut p = publicar_a("Anita", "q");
        p[k] = v;
        f.ana.mal(&mut f.s, "mercado_publicar_personaje", p, t);
    }
    f.s.w.opts.mercado_comision_personaje = 5000;
    f.ana.mal(&mut f.s, "mercado_publicar_personaje", publicar_a("Anita", "q"), "hacen falta 5000 créditos");
    f.s.w.opts.mercado_personajes = false;
    f.ana.mal(&mut f.s, "mercado_publicar_personaje", publicar_a("Anita", "q"), "no se venden personajes");
    assert_eq!(f.s.congelado("Anita"), "");
}

#[test]
fn la_cuenta_que_compra_sin_lugar() {
    let mut f = feria_de_personajes("");
    f.s.w.opts.max_personajes_cuenta = 2;
    let id = f.vende("Anita", "l1");
    f.beto.mal(&mut f.s, "mercado_reservar", json!({"venta": id, "acepto": true}), "no entra otro personaje: tiene 2, y el tope es 2");
    assert!(f.beto.todo(&mut f.s)["sin_lugar"].is_string());
    // Reservó con lugar y lo ocupó después: espera, congelada.
    f.s.w.opts.max_personajes_cuenta = 3;
    f.beto.bien(&mut f.s, "mercado_reservar", json!({"venta": id, "acepto": true}));
    assert!(f.beto.todo(&mut f.s)["sin_lugar"].as_str().unwrap().contains("1 por llegar"));
    f.beto.bien(&mut f.s, "mercado_pagar", pago(id, "1234567"));
    f.ana.bien(&mut f.s, "mercado_cobre", json!({"venta": id, "si": true}));
    f.s.w.opts.max_personajes_cuenta = 2;
    assert!(f.aprueba(id)["mensaje"].as_str().unwrap().contains("Todavía no se entregó"));
    f.s.pasan(3 * DIA);
    assert_eq!(f.s.estado(id), Estado::Aprobada);
    f.anita_cuadra(id, "sin lugar");
    assert!(f.s.chr("Anita").get("CONTACTO", "Email").contains("ana@"));
    f.beto.mal(&mut f.s, "mercado_recibir", json!({"venta": id}), "no entra otro personaje");
    f.s.w.opts.max_personajes_cuenta = 3;
    f.beto.bien(&mut f.s, "mercado_recibir", json!({"venta": id}));
    f.anita_cuadra(id, "con lugar");
    f.anita_limpia("con lugar");
}

#[test]
fn lo_que_no_se_le_hace_a_uno_congelado() {
    let mut f = feria_de_personajes("");
    let id = f.vende("Anita", "c1");
    // Los avisos de Ana van a otro personaje suyo o a ninguno, y al vencer vuelve sola.
    f.beto.bien(&mut f.s, "mercado_reservar", json!({"venta": id, "acepto": true}));
    f.beto.bien(&mut f.s, "mercado_cancelar", json!({"venta": id}));
    assert!(!f.s.w.correo_leer("Anita").iter().any(|c| c.emisor == "Mercado"));
    // Se volvió a un respaldo del libro donde esa venta no está: no queda congelada para siempre.
    f.s.tocar("Anita", &[("MERCADO", "Congelado", "999")]);
    f.s.intenta(40, "ana", "Anita").unwrap();
    assert_eq!(f.s.congelado("Anita"), "");
    f.s.tocar("Anita", &[("MERCADO", "Congelado", &id.to_string())]);
    f.s.pasan(31 * DIA);
    assert_eq!(f.s.estado(id), Estado::Retirada);
    f.anita_cuadra(id, "vencida");
    f.s.intenta(41, "ana", "Anita").unwrap();
    // Sin la tienda no hay libro: el que está en marcha no entra, y el que nadie reservó vuelve.
    for (en_marcha, apagar) in [(false, "[mercado]\nactivo = false\n"), (false, "[premium]\nactivo = false\n"), (true, "[premium]\nactivo = false\n")] {
        let mut f = feria_de_personajes("");
        let id = if en_marcha { f.cobrado("Anita", "a1") } else { f.vende("Anita", "a1") };
        f.s.toml.push_str(apagar);
        f.s.se_cae();
        assert_eq!(f.s.intenta(40, "ana", "Anita").is_err(), en_marcha, "{apagar}");
        f.s.toml = f.s.toml.replace(apagar, "");
        f.s.se_cae();
        assert_eq!(f.s.estado(id), if en_marcha { Estado::Confirmada } else { Estado::Retirada }, "{apagar}");
        f.anita_cuadra(id, apagar);
    }
}

// ------------------------------------------------------------------ cuando algo sale mal (D-569)

impl Feria {
    /// Los números de lo que Beto ve en venta.
    fn a_la_vista(&mut self) -> Vec<i64> {
        self.beto.todo(&mut self.s)["venta"].as_array().unwrap().iter().map(|v| v["id"].as_i64().unwrap()).collect()
    }

    fn vendida(&mut self, n: i64, pedido: &str) -> i64 {
        let id = self.cobrada(n, pedido);
        assert_eq!(self.aprueba(id)["ok"], true);
        assert_eq!(self.s.estado(id), Estado::Vendida);
        id
    }

    fn reclamos(&self, cuenta: &str) -> i64 {
        self.s.w.premium.libro.as_ref().unwrap().historial_mercado(cuenta, 0, 0).unwrap().reclamos
    }

    /// Lo que ve cada uno de su primer reclamo.
    fn reclamo_de(&mut self, quien: char) -> Value {
        let n = if quien == 'a' { &mut self.ana } else { &mut self.beto };
        n.todo(&mut self.s)["reclamos"][0].clone()
    }
}

/// Después de cambiar la contraseña, en el juego o en la web, no se vende por una semana.
#[test]
fn el_freno_por_cambiar_la_contrasena() {
    let mut f = feria();
    let id = f.publica(5, "f1");
    let otra = f.publica(5, "f2");
    f.reserva(otra);
    assert_eq!(f.a_la_vista(), [id]);
    f.s.juega(40, "ana", "Anita");
    f.s.mails();
    f.s.enviar(40, &ClientPacket::ChangePassword { old_pass: "nada".into(), new_pass: "otraclave".into() });
    assert!(f.s.mails().is_empty() && f.a_la_vista() == [id]);
    f.s.enviar(40, &ClientPacket::ChangePassword { old_pass: "secreta".into(), new_pass: "secreta".into() });
    let m = f.s.mails();
    assert!(m.len() == 1 && m[0].starts_with("ana@example.com\nCambió la contraseña") && m[0].contains("desde el juego (IP 10.6.0.40)") && m[0].contains("por 7 días"), "{m:?}");
    f.s.sale(40);
    // La sesión de la web se cerró; vuelve a entrar y ve por qué no puede.
    f.ana = Navegador::listo(&mut f.s, "10.1.1.1", "ana");
    f.ana.mal(&mut f.s, "mercado_publicar", publicar(f.obj, 1, "f3"), "Cambiaste la contraseña hace poco. Por seguridad, vas a poder vender de nuevo en 7 días");
    let t = f.ana.todo(&mut f.s);
    assert!(t["no_puede"].is_null() && t["freno"].as_str().unwrap().contains("7 días"), "{t}");
    assert!(f.ana.mia(&mut f.s, id)["pausa"].is_string() && f.ana.mia(&mut f.s, otra)["pausa"].is_null());
    // Lo que nadie reservó está en pausa; lo reservado sigue, y el staff se entera.
    assert!(f.a_la_vista().is_empty());
    f.beto.mal(&mut f.s, "mercado_reservar", json!({"venta": id, "personaje": "Betito", "acepto": true}), "está en pausa");
    f.beto.bien(&mut f.s, "mercado_pagar", pago(otra, "123456"));
    f.ana.bien(&mut f.s, "mercado_cobre", json!({"venta": otra, "si": true}));
    let r = f.dora.todo(&mut f.s)["revisar"][0].clone();
    assert!(r["ojo"][0].as_str().unwrap().starts_with("Quien vende cambió la contraseña hace"), "{r}");
    // Comprar y retirar lo suyo, sí.
    f.ana.bien(&mut f.s, "mercado_retirar", json!({"venta": id}));
    f.s.pasan(7 * DIA + 5);
    let id = f.publica(1, "f4");
    assert_eq!(f.a_la_vista(), [id]);
    f.cuadra("freno");
    // Desde la web es igual, y también si cambia el mail por otro. Confirmar el primero no es un cambio.
    let cnt = f.s.save.join("Cuentas/BETO.cnt");
    let lee = |k: &str| ProfileFile::load(&cnt).get("SEGURIDAD", k);
    assert_eq!((lee("ClaveDesde"), lee("MailCambio")), (String::new(), String::new()));
    f.s.mails();
    f.beto.pide(&mut f.s, "clave", json!({"actual": "secreta", "nueva": "nuevaclave"}));
    let c = f.s.codigo();
    f.beto.bien(&mut f.s, "codigo", json!({"codigo": c}));
    let m = f.s.mails();
    assert!(m.iter().any(|m| m.contains("desde la web (IP 10.1.1.2)")), "{m:?}");
    assert!(!lee("ClaveDesde").is_empty() && lee("MailCambio").is_empty());
    f.beto.pide(&mut f.s, "mail", json!({"mail": "nuevo@example.com"}));
    for _ in 0..2 {
        let c = f.s.codigo();
        f.beto.bien(&mut f.s, "codigo", json!({"codigo": c}));
    }
    assert!(!lee("MailCambio").is_empty() && ProfileFile::load(&cnt).get("BETO", "Mail") == "nuevo@example.com");
    // Se puede apagar.
    let mut f = feria_con("[mercado]\nfreno_dias = 0\n");
    vb6compat::ini::write_var(&f.s.save.join("Cuentas/ANA.cnt"), "SEGURIDAD", "ClaveDesde", Some(&f.s.hoy().to_string())).unwrap();
    f.publica(1, "f5");
}

impl Srv {
    fn hoy(&self) -> i64 {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64
    }
}

/// La pantalla del banco de cada uno la ven él y el staff.
#[test]
fn las_capturas_de_un_reclamo() {
    let mut f = feria();
    let id = f.publica(5, "k1");
    f.reserva(id);
    f.ana.mal(&mut f.s, "mercado_decir", json!({"venta": id, "imagen": foto(9)}), "más capturas");
    f.beto.bien(&mut f.s, "mercado_pagar", pago(id, "123456"));
    f.ana.bien(&mut f.s, "mercado_cobre", json!({"venta": id, "si": false}));
    f.ana.mal(&mut f.s, "mercado_decir", json!({"venta": id}), "Escribí algo o elegí una captura");
    f.ana.mal(&mut f.s, "mercado_decir", json!({"venta": id, "imagen": "bm8="}), "No se pudo leer la captura");
    f.ana.bien(&mut f.s, "mercado_decir", json!({"venta": id, "texto": "No hay nada", "imagen": foto(7)}));
    f.beto.bien(&mut f.s, "mercado_decir", json!({"venta": id, "imagen": foto(8)}));
    let captura = |v: &Value| v["pasos"].as_array().unwrap().iter().filter(|p| p["que"] == "manda una captura").map(|p| p["captura"].clone()).collect::<Vec<_>>();
    assert_eq!(captura(&f.ana.mia(&mut f.s, id)), [json!(1), Value::Null]);
    assert_eq!(captura(&f.beto.mia(&mut f.s, id)), [Value::Null, json!(2)]);
    assert_eq!(captura(&f.dora.todo(&mut f.s)["revisar"][0]), [json!(1), json!(2)]);
    let ver = |n: i64| json!({"venta": id, "captura": n});
    let imagen = |n: u8| json!(format!("data:image/jpeg;base64,{}", foto(n)));
    assert_eq!(f.ana.bien(&mut f.s, "mercado_captura", ver(1))["imagen"], imagen(7));
    f.beto.mal(&mut f.s, "mercado_captura", ver(1), "ya no está");
    f.ana.mal(&mut f.s, "mercado_captura", ver(2), "ya no está");
    assert_eq!(f.dora.bien(&mut f.s, "mercado_captura", ver(2))["imagen"], imagen(8));
    for n in [0, 3, -1] {
        f.dora.mal(&mut f.s, "mercado_captura", ver(n), "ya no está");
    }
    for _ in 0..2 {
        f.ana.bien(&mut f.s, "mercado_decir", json!({"venta": id, "imagen": foto(7)}));
    }
    f.ana.mal(&mut f.s, "mercado_decir", json!({"venta": id, "imagen": foto(7)}), "el máximo es 3");
    // Se borran con todo lo demás.
    f.dora.bien(&mut f.s, "mercado_resolver", json!({"venta": id, "que": "aprobar", "falta": true}));
    let archivo = |n: i64| f.s.save.join(format!("Mercado/{id}-c{n}.jpg"));
    let todas: Vec<PathBuf> = (1..=4).map(archivo).collect();
    assert!(todas.iter().all(|p| p.is_file()));
    f.s.pasan(91 * DIA);
    assert!(!todas.iter().any(|p| p.is_file()));
}

/// Vendió, cobró y le desconocieron el pago: un objeto no vuelve, pero el que lo hizo queda marcado.
#[test]
fn reclamo_por_una_venta_terminada() {
    let mut f = feria();
    let id = f.vendida(5, "t1");
    assert!(f.ana.mia(&mut f.s, id)["reclamable"] == true && f.beto.mia(&mut f.s, id)["reclamable"] == false);
    let reclamar = json!({"venta": id, "texto": "Desconoció el pago", "imagen": foto(5)});
    f.beto.mal(&mut f.s, "mercado_reclamar", reclamar.clone(), "Esa venta cambió");
    f.dora.mal(&mut f.s, "mercado_reclamar", reclamar.clone(), "Esa venta cambió");
    f.ana.mal(&mut f.s, "mercado_reclamar", json!({"venta": id, "imagen": foto(5)}), "Contá qué pasó");
    f.s.mails();
    f.ana.bien(&mut f.s, "mercado_reclamar", reclamar.clone());
    let m = f.s.mails();
    assert!(m.iter().any(|m| m.starts_with("beto@") && m.contains("le sacaron la plata")) && m.iter().any(|m| m.starts_with("dora@") && m.contains(&format!("reclamo por la venta {id}"))), "{m:?}");
    f.ana.mal(&mut f.s, "mercado_reclamar", reclamar, "Esa venta cambió");
    assert_eq!(f.ana.mia(&mut f.s, id)["reclamable"], false);
    // Cada uno ve lo suyo, sin la cuenta del otro.
    let (a, b) = (f.reclamo_de('a'), f.reclamo_de('b'));
    let r = a["id"].as_i64().unwrap();
    assert!(a["mio"] == true && b["mio"] == false && a["abierto"] == true && a["del_vendedor"] == true, "{a}");
    assert_eq!((a["pasos"][1]["captura"].clone(), b["pasos"][1]["captura"].clone(), b["pasos"][0]["quien"].clone()), (json!(1), Value::Null, json!("El vendedor")));
    assert!(!b.to_string().contains("ANA") && !a.to_string().contains("BETO"), "{a} {b}");
    f.beto.bien(&mut f.s, "mercado_reclamo_decir", json!({"reclamo": r, "texto": "Yo no fui", "imagen": foto(6)}));
    f.beto.mal(&mut f.s, "mercado_captura", json!({"reclamo": r, "captura": 1}), "ya no está");
    // El staff lo ve completo y pide algo más.
    let x = f.dora.todo(&mut f.s)["resolver"][0].clone();
    assert!(x["vendedor"]["cuenta"] == "ANA" && x["comprador"]["cuenta"] == "BETO" && x["se_devuelve"] == false && x["de_la_venta"].as_array().unwrap().len() > 5, "{x}");
    f.dora.bien(&mut f.s, "mercado_captura", json!({"reclamo": r, "captura": 2}));
    let resolver = |que: &str, nota: &str| json!({"reclamo": r, "que": que, "nota": nota, "falta": true});
    f.ana.mal(&mut f.s, "mercado_reclamo_resolver", resolver("razon", "x"), "Esa venta cambió");
    f.dora.mal(&mut f.s, "mercado_reclamo_resolver", resolver("razon", ""), "Escribí el motivo");
    f.dora.mal(&mut f.s, "mercado_reclamo_resolver", resolver("nada", "x"), "No se entiende");
    f.dora.bien(&mut f.s, "mercado_reclamo_resolver", resolver("datos", "Mostrá los movimientos"));
    let p = f.reclamo_de('b')["pasos"].as_array().unwrap().last().unwrap().clone();
    assert!(p["quien"] == "El staff" && p["que"] == "pide: Mostrá los movimientos", "{p}");
    f.dora.mal(&mut f.s, "mercado_reclamo_resolver", json!({"reclamo": r, "que": "razon", "devolver": true, "nota": "x"}), "Sólo se puede devolver un personaje");
    f.s.mails();
    f.dora.bien(&mut f.s, "mercado_reclamo_resolver", resolver("razon", "Se ve que la sacó"));
    assert_eq!((f.reclamos("beto"), f.reclamos("ana"), f.s.estado(id)), (1, 0, Estado::Vendida));
    let m = f.s.mails();
    assert!(["ana@", "beto@"].iter().all(|q| m.iter().any(|m| m.starts_with(q) && m.contains("a favor de quien reclamó: Se ve que la sacó"))), "{m:?}");
    let b = f.reclamo_de('b');
    assert!(b["abierto"] == false && b["razon"] == true && b["nota"] == "Se ve que la sacó", "{b}");
    f.dora.mal(&mut f.s, "mercado_reclamo_resolver", resolver("razon", "x"), "Esa venta cambió");
    f.ana.mal(&mut f.s, "mercado_reclamo_decir", json!({"reclamo": r, "texto": "gracias"}), "Esa venta cambió");
    // Beto ve la marca que le quedó.
    let t = f.beto.todo(&mut f.s);
    assert!(t["marcas"][0]["que"] == "Reclamo perdido" && t["marcas"][0]["cuenta_por"] == "365 días" && f.ana.todo(&mut f.s)["marcas"] == json!([]), "{t}");
    f.cuadra("reclamo");
    // A los 30 días ya no se puede reclamar, y el resuelto deja de mostrarse.
    let otra = f.vendida(5, "t2");
    f.s.pasan(30 * DIA + 60);
    f.ana.mal(&mut f.s, "mercado_reclamar", json!({"venta": otra, "texto": "tarde"}), "Esa venta cambió");
    assert_eq!(f.beto.todo(&mut f.s)["reclamos"], json!([]));
}

/// Pagó de verdad y se la rechazaron: puede reclamar aunque la venta siga con otro.
#[test]
fn reclamo_de_una_compra_rechazada() {
    let mut f = feria();
    let id = f.publica(5, "z1");
    f.reserva(id);
    f.beto.bien(&mut f.s, "mercado_pagar", pago(id, "123456"));
    f.ana.bien(&mut f.s, "mercado_cobre", json!({"venta": id, "si": false}));
    f.dora.bien(&mut f.s, "mercado_resolver", json!({"venta": id, "que": "rechazar", "nota": "No le llegó"}));
    let t = f.beto.todo(&mut f.s);
    assert!(t["rechazos"][0]["id"] == id && t["rechazos"][0]["motivo"] == "No le llegó" && t["mias"] == json!([]), "{t}");
    assert_eq!(f.ana.todo(&mut f.s)["rechazos"], json!([]));
    f.beto.bien(&mut f.s, "mercado_reclamar", json!({"venta": id, "texto": "Le llegó, tengo el movimiento", "imagen": foto(3)}));
    assert_eq!(f.beto.todo(&mut f.s)["rechazos"], json!([]));
    let r = f.reclamo_de('b')["id"].as_i64().unwrap();
    // La compra Dora, que es del staff: del reclamo no se entera por la venta, y lo puede resolver porque no participa.
    let x = f.dora.todo(&mut f.s)["resolver"][0]["de_la_venta"].as_array().unwrap().iter().find_map(|p| p["comprobante"].as_i64()).unwrap();
    f.dora.bien(&mut f.s, "mercado_comprobante", json!({"venta": id, "comprobante": x}));
    f.ana.mal(&mut f.s, "mercado_comprobante", json!({"venta": id, "comprobante": x}), "ya no está");
    f.dora.bien(&mut f.s, "mercado_reservar", json!({"venta": id, "personaje": "Dorita", "acepto": true}));
    f.dora.mal(&mut f.s, "mercado_comprobante", json!({"venta": id, "comprobante": x}), "ya no está");
    assert!(!f.dora.mia(&mut f.s, id).to_string().contains("tengo el movimiento"));
    let x = f.dora.todo(&mut f.s)["resolver"][0].clone();
    assert!(x["comprador"]["cuenta"] == "BETO" && x["vendedor"]["cuenta"] == "ANA" && x["participo"] == false && x["se_devuelve"] == false, "{x}");
    assert_eq!(f.reclamo_de('a')["pasos"][0]["quien"], "El comprador");
    f.dora.bien(&mut f.s, "mercado_reclamo_resolver", json!({"reclamo": r, "que": "razon", "falta": true, "nota": "La plata llegó: devolvésela"}));
    assert_eq!((f.reclamos("ana"), f.reclamos("beto"), f.s.estado(id)), (1, 0, Estado::Reservada));
    f.cuadra("rechazada");
}

/// Un personaje sí vuelve, se apague cuando se apague el servidor.
#[test]
fn vuelve_el_personaje() {
    for corte in [None, Some(Corte::Anotado), Some(Corte::Congelado), Some(Corte::EnLasDos), Some(Corte::SinGuardar), Some(Corte::Guardado)] {
        let que = format!("{corte:?}");
        let mut f = feria_de_personajes("");
        let saldo = f.s.saldo("ANA");
        let id = f.cobrado("Anita", "d1");
        assert_eq!(f.aprueba(id)["ok"], true);
        f.ana.bien(&mut f.s, "mercado_reclamar", json!({"venta": id, "texto": "Desconoció el pago"}));
        let r = f.reclamo_de('a')["id"].as_i64().unwrap();
        // Mientras tanto no lo puede vender ni borrar, aunque pasen los 30 días.
        f.s.pasan(31 * DIA);
        f.s.acredita("BETO", 500);
        f.beto.mal(&mut f.s, "mercado_publicar_personaje", publicar_a("Anita", "b1"), "un reclamo sin resolver");
        assert!(f.s.borra(41, "beto", "Anita").contains("sin terminar en el mercado"), "{que}");
        // Beto está jugando con ella: sale en el momento, con lo que tenga.
        f.s.juega(42, "beto", "Anita");
        f.s.w.mercado.corte = corte;
        let m = f.dora.bien(&mut f.s, "mercado_reclamo_resolver", json!({"reclamo": r, "que": "razon", "devolver": true, "falta": true, "nota": "Se ve"}))["mensaje"].clone();
        assert_eq!(m, if corte.is_none() { json!("Resuelto: Anita volvió a quien lo vendía.") } else { json!("Resuelto. Anita todavía no volvió: corte de prueba") }, "{que}");
        if corte != Some(Corte::Anotado) {
            assert_eq!(f.s.w.usuario_conectado("Anita"), 0, "{que}");
        }
        if corte.is_some() {
            f.s.se_cae();
            f.ana = Navegador::listo(&mut f.s, "10.1.1.1", "ana");
        }
        for vuelta in 0..2 {
            let que = format!("{que}, vuelta {vuelta}");
            assert_eq!(f.s.estado(id), Estado::Deshecha, "{que}");
            assert_eq!((f.s.lista("ANA"), f.s.lista("BETO")), (vec!["Anita".to_string()], vec!["Betito".into(), "Betota".into()]), "{que}");
            assert_eq!((f.s.congelado("Anita"), f.s.saldo("ANA"), f.reclamos("beto")), (String::new(), saldo, 1), "{que}");
            f.s.w.mercado_revisar();
        }
        assert_eq!(f.s.guardados("Anita", f.obj), COSAS as i32, "{que}");
        assert!(f.s.intenta(43, "beto", "Anita").is_err(), "{que}");
        f.s.intenta(44, "ana", "Anita").unwrap();
        // Es suya de nuevo: la puede volver a vender.
        f.ana.bien(&mut f.s, "mercado_publicar_personaje", publicar_a("Anita", "d2"));
    }
}

#[test]
fn si_el_personaje_no_puede_volver() {
    let mut f = feria_de_personajes("");
    let id = f.cobrado("Anita", "n1");
    f.aprueba(id);
    f.ana.bien(&mut f.s, "mercado_reclamar", json!({"venta": id, "texto": "Desconoció el pago"}));
    let r = f.reclamo_de('a')["id"].as_i64().unwrap();
    let devolver = json!({"reclamo": r, "que": "razon", "devolver": true, "nota": "Se ve"});
    // Beto la borró antes del reclamo, o ya no está: no se resuelve a medias.
    let cnt = f.s.save.join("Cuentas/BETO.cnt");
    let antes = std::fs::read(&cnt).unwrap();
    vb6compat::ini::write_var(&cnt, "PJS", "NumPjs", Some("2")).unwrap();
    f.dora.mal(&mut f.s, "mercado_reclamo_resolver", devolver.clone(), "ya no está en la cuenta de quien lo compró");
    assert_eq!(f.reclamo_de('a')["abierto"], true);
    std::fs::write(&cnt, antes).unwrap();
    // Ana no tiene lugar: queda congelada hasta que haga.
    f.s.w.opts.max_personajes_cuenta = 3;
    f.s.cuenta(60, "relleno", &["Rellenita"]);
    let ana = f.s.save.join("Cuentas/ANA.cnt");
    for (k, v) in [("NumPjs", "3"), ("PJ1", "Uno"), ("PJ2", "Dos"), ("PJ3", "Tres")] {
        vb6compat::ini::write_var(&ana, "PJS", k, Some(v)).unwrap();
    }
    let m = f.dora.bien(&mut f.s, "mercado_reclamo_resolver", devolver)["mensaje"].clone();
    assert!(m.as_str().unwrap().contains("todavía no volvió") && m.as_str().unwrap().contains("tiene 3, y el tope es 3"), "{m}");
    assert_eq!((f.s.estado(id), f.s.congelado("Anita")), (Estado::Deshaciendo, id.to_string()));
    assert!(f.s.intenta(42, "beto", "Anita").is_err());
    f.s.w.opts.max_personajes_cuenta = 4;
    f.ana.bien(&mut f.s, "mercado_recibir", json!({"venta": id}));
    assert_eq!((f.s.estado(id), f.s.lista("ANA").pop().unwrap(), f.reclamos("beto")), (Estado::Deshecha, "Anita".to_string(), 0));
}

#[test]
fn las_marcas_y_los_bloqueos() {
    let mut f = feria();
    let id = f.publica(5, "m1");
    for _ in 0..3 {
        f.reserva(id);
        f.beto.bien(&mut f.s, "mercado_cancelar", json!({"venta": id}));
    }
    f.beto.mal(&mut f.s, "mercado_reservar", json!({"venta": id, "personaje": "Betito", "acepto": true}), "3 reservas sin pagar");
    // El staff lo busca por un personaje y le saca una.
    for (accion, datos) in [("mercado_cuenta", json!({"de": "ana"})), ("mercado_marca", json!({"marca": 1, "motivo": "x"})), ("mercado_bloquear", json!({"de": "ana", "bloquea": true, "motivo": "x"}))] {
        assert_eq!(f.beto.pide(&mut f.s, accion, datos)["ok"], false, "{accion}");
    }
    for nadie in ["", "Nadie", "../ANA", "ANA/../BETO"] {
        f.dora.mal(&mut f.s, "mercado_cuenta", json!({"de": nadie}), "No hay ninguna cuenta");
    }
    let c = f.dora.bien(&mut f.s, "mercado_cuenta", json!({"de": "betota"}));
    assert!(c["de"]["cuenta"] == "BETO" && c["nombres"] == json!(["Betito", "Betota"]) && c["marcas"].as_array().unwrap().len() == 3 && c["bloqueo"].is_null(), "{c}");
    let marca = c["marcas"][0]["id"].clone();
    f.dora.mal(&mut f.s, "mercado_marca", json!({"marca": marca, "motivo": ""}), "Escribí por qué");
    f.dora.bien(&mut f.s, "mercado_marca", json!({"marca": marca, "motivo": "Se le cortó internet"}));
    f.dora.mal(&mut f.s, "mercado_marca", json!({"marca": marca, "motivo": "otra vez"}), "Esa venta cambió");
    assert_eq!(f.dora.bien(&mut f.s, "mercado_cuenta", json!({"de": "beto"}))["marcas"][0]["quitada"], "Se le cortó internet");
    assert_eq!(f.beto.todo(&mut f.s)["marcas"].as_array().unwrap().len(), 2);
    f.reserva(id);
    // Bloqueada, no hace nada nuevo y lo suyo no se vende; lo empezado se termina.
    f.beto.bien(&mut f.s, "mercado_pagar", pago(id, "123456"));
    let otra = f.publica(5, "m2");
    f.s.mails();
    let bloquear = |si: bool, motivo: &str| json!({"de": "Anita", "bloquea": si, "motivo": motivo});
    f.dora.mal(&mut f.s, "mercado_bloquear", bloquear(true, " "), "Escribí el motivo");
    f.dora.mal(&mut f.s, "mercado_bloquear", json!({"de": "dora", "bloquea": true, "motivo": "x"}), "Es tu cuenta");
    f.dora.bien(&mut f.s, "mercado_bloquear", bloquear(true, "Vende cosas robadas"));
    assert!(f.s.mails().iter().any(|m| m.starts_with("ana@") && m.contains("Vende cosas robadas")));
    assert!(f.a_la_vista().is_empty() && f.ana.todo(&mut f.s)["no_puede"].as_str().unwrap().contains("Vende cosas robadas"));
    f.ana.mal(&mut f.s, "mercado_publicar", publicar(f.obj, 1, "m3"), "afuera del mercado");
    f.ana.bien(&mut f.s, "mercado_cobre", json!({"venta": id, "si": true}));
    assert!(f.dora.todo(&mut f.s)["revisar"][0]["ojo"][0].as_str().unwrap().contains("bloqueado"));
    assert_eq!(f.aprueba(id)["ok"], true);
    f.dora.bien(&mut f.s, "mercado_bloquear", bloquear(false, "Aclarado"));
    f.dora.mal(&mut f.s, "mercado_bloquear", bloquear(false, "Aclarado"), "Esa venta cambió");
    assert_eq!(f.a_la_vista(), [otra]);
    f.cuadra("bloqueo");
}

/// Lo que espera al staff más de un día se recuerda una vez por día, y un reinicio no lo repite.
#[test]
fn se_le_recuerda_al_staff() {
    let mut f = feria();
    let avisos = |s: &Srv| s.mails().into_iter().filter(|m| m.contains("Hace más de un día")).collect::<Vec<_>>();
    let id = f.vendida(5, "w1");
    f.ana.bien(&mut f.s, "mercado_reclamar", json!({"venta": id, "texto": "No me pagó"}));
    f.cobrada(5, "w2");
    f.s.pasan(DIA - 60);
    assert!(avisos(&f.s).is_empty());
    f.s.pasan(120);
    let m = avisos(&f.s);
    assert!(m.len() == 1 && m[0].starts_with("dora@") && m[0].contains("1 venta pagada y 1 reclamo."), "{m:?}");
    f.s.pasan(3600);
    f.s.se_cae();
    f.s.w.mercado_revisar();
    assert!(avisos(&f.s).is_empty());
    f.s.pasan(DIA);
    assert_eq!(avisos(&f.s).len(), 1);
}

/// D-646: el que iba a recibir un objeto volvió a otra cuenta por un reclamo: el objeto espera a que elijan otro.
#[test]
fn no_se_entrega_en_otra_cuenta() {
    let mut f = feria_de_personajes("");
    let id = f.cobrado("Anita", "e1");
    assert_eq!(f.aprueba(id)["ok"], true);
    // Beto compra algo para que lo reciba Anita, que ahora es suya.
    f.s.cuenta(60, "carla", &["Carlita"]);
    f.s.acredita("CARLA", 200);
    f.s.llenar("Carlita", &[(f.obj, 5)]);
    let mut carla = Navegador::listo(&mut f.s, "10.1.1.4", "carla");
    let mut algo = publicar(f.obj, 5, "e2");
    algo["personaje"] = json!("Carlita");
    carla.bien(&mut f.s, "mercado_publicar", algo);
    let cosa = carla.todo(&mut f.s)["mias"][0]["id"].as_i64().unwrap();
    let antes = f.s.guardados("Anita", f.obj);
    f.beto.bien(&mut f.s, "mercado_reservar", json!({"venta": cosa, "personaje": "Anita", "acepto": true}));
    f.beto.bien(&mut f.s, "mercado_pagar", pago(cosa, "OPe200000"));
    carla.bien(&mut f.s, "mercado_cobre", json!({"venta": cosa, "si": true}));
    f.ana.bien(&mut f.s, "mercado_reclamar", json!({"venta": id, "texto": "Desconoció el pago"}));
    let r = f.reclamo_de('a')["id"].as_i64().unwrap();
    f.dora.bien(&mut f.s, "mercado_reclamo_resolver", json!({"reclamo": r, "que": "razon", "devolver": true, "nota": "Se ve"}));
    f.aprueba(cosa);
    assert_eq!((f.s.estado(cosa), f.s.guardados("Anita", f.obj)), (Estado::Aprobada, antes));
    // A la dueña de Anita no la traba.
    assert!(!f.s.w.premium.libro.as_ref().unwrap().venta_abierta_con("ANA", "Anita").unwrap());
    f.beto.bien(&mut f.s, "mercado_recibir", json!({"venta": cosa, "personaje": "Betito"}));
    assert_eq!((f.s.estado(cosa), f.s.guardados("Betito", f.obj)), (Estado::Vendida, 5));
}

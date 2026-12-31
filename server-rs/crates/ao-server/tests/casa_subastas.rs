//! Casa de subastas (D-445, P-16): publicar, ofertar (con devolución al superado), comprar ya,
//! cancelar, vencer con y sin ofertas, guardado entre reinicios y los casos que no se pueden,
//! sobre los datos reales con `datos-editados/` encima y con el cliente nuevo de verdad.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};

use ao_game::world::{NetCmd, World};
use ao_protocol::extra::{estado_lote, LoteSubasta};
use ao_protocol::{decode_server, ByteQueue, ClientPacket, DecodedServer, PaqueteExtra, PaqueteExtraCliente, ServerPacket};
use ao_server::config::Config;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// `Servidor/` (sin `Codigo/`) con `datos-editados/` encima (como `alineacion.rs`).
fn datos_combinados() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dst = std::env::temp_dir().join(format!("coverao-casa-datos-{}", std::process::id()));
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

#[allow(dead_code)]
#[derive(Default, Debug)]
struct Salida {
    msgs: Vec<String>,
    /// (consola, texto) de cada `ConsoleMsg`.
    consolas: Vec<(u8, String)>,
    extras: Vec<PaqueteExtra>,
    show_correo: bool,
}

impl Salida {
    fn dice(&self, t: &str) -> bool {
        self.msgs.iter().any(|m| m.contains(t))
    }
}

#[allow(dead_code)]
impl Srv {
    fn nuevo(compat: &str) -> Srv {
        static N: AtomicU32 = AtomicU32::new(0);
        let n = N.fetch_add(1, Ordering::SeqCst);
        let save = std::env::temp_dir().join(format!("coverao-casa-{}-{n}", std::process::id()));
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
                        ServerPacket::ShowCorreo => out.show_correo = true,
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

/// Un objeto común que se puede mandar y subastar (no de newbie, se cae al morir).
fn obj_comun(w: &World) -> i16 {
    (1..500)
        .find(|&i| {
            w.obj(i).map(|o| o.newbie != 1 && !o.name.is_empty() && o.obj_type == 1).unwrap_or(false)
                && w.item_se_cae(i).unwrap_or(false)
        })
        .expect("sin objeto común")
}

fn compat_casa() -> &'static str {
    "correo = true\nsubastas = true\ncasa_subastas = true"
}

impl Srv {
    /// Le da `cant` de `oi` a `ui` y devuelve la casilla.
    fn dar(&mut self, ui: i16, oi: i16, cant: i16) -> u8 {
        assert!(self.w.meter_item_en_inventario(ui, ao_game::inv::Obj { obj_index: oi, amount: cant }));
        (1..=25u8).find(|&i| self.w.users[ui as usize].invent.slot(i as i32).unwrap().obj_index == oi).unwrap()
    }

    /// Adelanta la hora de la casa y pasa un segundo.
    fn adelantar_horas(&mut self, h: i64) {
        self.w.sociales.casa.desfase_s += h * 3600;
        self.w.pasar_segundo();
    }

    fn id_de(&self, vendedor: &str) -> i32 {
        self.w.sociales.casa.lotes.iter().find(|l| l.vendedor == vendedor).map(|l| l.id).expect("sin lote")
    }
}

/// Los lotes del último `CasaSubastas` que llegó (y si abría la ventana).
fn casa(m: &Salida) -> Option<(bool, Vec<LoteSubasta>)> {
    m.extras.iter().rev().find_map(|p| match p {
        PaqueteExtra::CasaSubastas { abrir, lotes, .. } => Some((*abrir, lotes.clone())),
        _ => None,
    })
}

fn tiene_carta(w: &World, quien: &str, obj: i16, cant: i16, oro: i32) -> bool {
    w.correo_leer(quien).iter().any(|c| c.emisor == "Subastador" && c.obj == obj && c.cant == cant && c.oro == oro)
}

#[test]
fn publicar_ofertar_superar_vencer_y_guardar() {
    let mut s = Srv::nuevo(compat_casa());
    let (ca, a) = s.pj(1, "Uno", true);
    let (cb, b) = s.pj(2, "Dos", true);
    let (cc, c) = s.pj(3, "Tres", true);
    let oi = obj_comun(&s.w);
    let slot = s.dar(a, oi, 10);
    s.w.users[a as usize].stats.gld = 1000;
    let m = s.cmd(ca, &format!("CASA PUBLICAR {slot} 4 1000 5000 12"));
    assert!(m.dice("Para publicar tenés que hacer clic en el Subastador."), "{m:?}");
    s.npc_al_lado(a, 16);
    // Casos que no se pueden.
    assert!(s.cmd(ca, &format!("CASA PUBLICAR {slot} 4 1000 5000 7")).dice("Duración incorrecta."));
    assert!(s.cmd(ca, &format!("CASA PUBLICAR {slot} 4 1000 1000 12")).dice("mayor que el inicial"));
    assert!(s.cmd(ca, &format!("CASA PUBLICAR {slot} 11 1000 0 12")).dice("No tenés esa cantidad."));
    assert!(s.cmd(ca, &format!("CASA PUBLICAR {slot} 4 0 0 12")).dice("mayor a cero"));
    assert!(s.w.sociales.casa.lotes.is_empty());
    // Publica: 2 % de 1000 = 20 de comisión.
    let m = s.cmd(ca, &format!("CASA PUBLICAR {slot} 4 1000 5000 12"));
    assert!(m.dice("Publicaste 4 "), "{m:?}");
    assert_eq!(s.w.users[a as usize].stats.gld, 980);
    assert_eq!(s.w.users[a as usize].invent.slot(slot as i32).unwrap().amount, 6);
    let id = s.id_de("Uno");
    // La ventana: para Dos el lote no es suyo; para Uno sí.
    let (abrir, lotes) = casa(&s.cmd(cb, "CASA ABRIR")).expect("sin casa");
    assert!(abrir);
    assert_eq!((lotes.len(), lotes[0].id, lotes[0].cantidad, lotes[0].estado, lotes[0].minima), (1, id, 4, estado_lote::NINGUNO, 1000));
    assert!(lotes[0].restante_s > 11 * 3600 && lotes[0].compra_ya == 5000);
    assert_eq!(casa(&s.cmd(ca, "CASA LISTA")).unwrap().1[0].estado, estado_lote::MIO);
    // Ofertas.
    s.w.users[b as usize].stats.gld = 5000;
    s.w.users[c as usize].stats.gld = 5000;
    assert!(s.cmd(ca, &format!("CASA OFERTAR {id} 2000")).dice("No podés ofertar en tu propia subasta."));
    assert!(s.cmd(cb, &format!("CASA OFERTAR {id} 900")).dice("al menos 1000"));
    assert!(s.cmd(cb, &format!("CASA OFERTAR {id} 9000")).dice("No tenés esa cantidad de oro encima."));
    assert!(s.cmd(cb, "CASA OFERTAR 999 1000").dice("Esa subasta ya no existe."));
    s.cmd(cb, &format!("CASA OFERTAR {id} 1000"));
    assert_eq!(s.w.users[b as usize].stats.gld, 4000);
    assert!(s.cmd(cc, &format!("CASA OFERTAR {id} 1020")).dice("al menos 1050"));
    s.cmd(cc, &format!("CASA OFERTAR {id} 1500"));
    assert_eq!(s.w.users[c as usize].stats.gld, 3500);
    // A Dos le vuelve el oro por correo, le avisan y su ventana abierta se actualiza.
    assert!(tiene_carta(&s.w, "Dos", 0, 0, 1000));
    let m = s.drain(cb);
    assert!(m.dice("Superaron tu oferta"), "{m:?}");
    assert_eq!(casa(&m).expect("no se actualizó").1[0].estado, estado_lote::SUPERADO);
    assert_eq!(casa(&s.cmd(cc, "CASA LISTA")).unwrap().1[0].estado, estado_lote::GANANDO);
    // Sobrevive a un reinicio.
    let guardada = std::fs::read_to_string(s.save.join("Subastas/casa.txt")).unwrap();
    assert!(guardada.contains("\tTres\t") && guardada.contains("\t1500\t"), "{guardada}");
    let desfase = s.w.sociales.casa.desfase_s;
    s.w.sociales.casa = Default::default();
    s.w.sociales.casa.desfase_s = desfase;
    let lotes = casa(&s.cmd(cb, "CASA LISTA")).unwrap().1;
    assert_eq!((lotes[0].oferta, lotes[0].ofertas, lotes[0].minima), (1500, 2, 1575));
    // Vence: el objeto a Tres y el oro, menos el 5 %, a Uno.
    s.adelantar_horas(13);
    assert!(s.w.sociales.casa.lotes.is_empty());
    assert!(tiene_carta(&s.w, "Tres", oi, 4, 0));
    assert!(tiene_carta(&s.w, "Uno", 0, 0, 1425));
    assert!(s.drain(cc).dice("¡Ganaste 4 "));
    // Queda en el historial de los dos.
    let m = s.cmd(ca, "CASA LISTA");
    match m.extras.iter().rev().find(|p| matches!(p, PaqueteExtra::CasaSubastas { .. })) {
        Some(PaqueteExtra::CasaSubastas { historial, .. }) => {
            assert_eq!((historial.len(), historial[0].precio, historial[0].otro.as_str()), (1, 1500, "Tres"));
        }
        otro => panic!("{otro:?}"),
    }
}

#[test]
fn comprar_ya_devuelve_la_oferta_anterior() {
    let mut s = Srv::nuevo(compat_casa());
    let (ca, a) = s.pj(1, "Uno", true);
    let (cb, b) = s.pj(2, "Dos", true);
    let (cc, c) = s.pj(3, "Tres", true);
    let oi = obj_comun(&s.w);
    let slot = s.dar(a, oi, 10);
    s.w.users[a as usize].stats.gld = 1000;
    s.npc_al_lado(a, 16);
    s.cmd(ca, &format!("CASA PUBLICAR {slot} 2 1000 5000 6"));
    assert_eq!(s.w.users[a as usize].stats.gld, 990);
    let id = s.id_de("Uno");
    s.w.users[b as usize].stats.gld = 5000;
    s.w.users[c as usize].stats.gld = 6000;
    s.cmd(cb, &format!("CASA OFERTAR {id} 1000"));
    s.cmd(cc, &format!("CASA COMPRAR {id}"));
    assert!(s.w.sociales.casa.lotes.is_empty());
    assert_eq!(s.w.users[c as usize].stats.gld, 1000);
    assert!(tiene_carta(&s.w, "Dos", 0, 0, 1000));
    assert!(tiene_carta(&s.w, "Tres", oi, 2, 0));
    assert!(tiene_carta(&s.w, "Uno", 0, 0, 4750));
    // Una oferta que llega al "comprar ya" compra (y paga sólo el "comprar ya").
    s.cmd(ca, &format!("CASA PUBLICAR {slot} 1 100 300 6"));
    let id = s.id_de("Uno");
    s.cmd(cb, &format!("CASA OFERTAR {id} 400"));
    assert!(s.w.sociales.casa.lotes.is_empty());
    assert_eq!(s.w.users[b as usize].stats.gld, 3700);
    assert!(tiene_carta(&s.w, "Dos", oi, 1, 0));
    // Sin "comprar ya" no se puede comprar.
    s.cmd(ca, &format!("CASA PUBLICAR {slot} 1 100 0 6"));
    let id = s.id_de("Uno");
    assert!(s.cmd(cb, &format!("CASA COMPRAR {id}")).dice("no tiene \"comprar ya\""));
}

/// D-648: quien va ganando sube su oferta, o compra ya, pagando sólo la diferencia y sin avisos falsos.
#[test]
fn subir_la_propia_oferta_paga_la_diferencia() {
    let mut s = Srv::nuevo(compat_casa());
    let (ca, a) = s.pj(1, "Uno", true);
    let (cb, b) = s.pj(2, "Dos", true);
    let oi = obj_comun(&s.w);
    let slot = s.dar(a, oi, 10);
    s.w.users[a as usize].stats.gld = 1000;
    s.npc_al_lado(a, 16);
    s.cmd(ca, &format!("CASA PUBLICAR {slot} 2 1000 5000 6"));
    let id = s.id_de("Uno");
    s.w.users[b as usize].stats.gld = 1100;
    s.cmd(cb, &format!("CASA OFERTAR {id} 1000"));
    assert_eq!(s.w.users[b as usize].stats.gld, 100);
    assert!(s.cmd(cb, &format!("CASA OFERTAR {id} 1200")).dice("No tenés esa cantidad"));
    let m = s.cmd(cb, &format!("CASA OFERTAR {id} 1050"));
    assert!(m.dice("Ofertaste 1050") && !m.dice("Superaron"), "{m:?}");
    let l = &s.w.sociales.casa.lotes[0];
    assert_eq!((s.w.users[b as usize].stats.gld, l.oferta, l.ofertante.as_str()), (50, 1050, "Dos"));
    s.w.users[b as usize].stats.gld = 3950;
    s.cmd(cb, &format!("CASA COMPRAR {id}"));
    assert!(s.w.sociales.casa.lotes.is_empty());
    assert_eq!(s.w.users[b as usize].stats.gld, 0);
    assert!(tiene_carta(&s.w, "Dos", oi, 2, 0) && tiene_carta(&s.w, "Uno", 0, 0, 4750));
    assert!(s.w.correo_leer("Dos").iter().all(|c| c.oro == 0));
}

#[test]
fn vence_sin_ofertas_y_cancelar() {
    let mut s = Srv::nuevo(compat_casa());
    let (ca, a) = s.pj(1, "Uno", true);
    let (cb, b) = s.pj(2, "Dos", true);
    let oi = obj_comun(&s.w);
    let slot = s.dar(a, oi, 10);
    s.w.users[a as usize].stats.gld = 1000;
    s.npc_al_lado(a, 16);
    s.cmd(ca, &format!("CASA PUBLICAR {slot} 3 500 0 6"));
    s.adelantar_horas(5);
    assert_eq!(s.w.sociales.casa.lotes.len(), 1);
    s.adelantar_horas(2);
    assert!(s.w.sociales.casa.lotes.is_empty());
    assert!(tiene_carta(&s.w, "Uno", oi, 3, 0));
    assert!(s.drain(ca).dice("terminó sin ofertas"));
    // Cancelar: sólo el vendedor y sin ofertas.
    s.cmd(ca, &format!("CASA PUBLICAR {slot} 2 500 0 24"));
    let id = s.id_de("Uno");
    assert!(s.cmd(cb, &format!("CASA CANCELAR {id}")).dice("Sólo el vendedor"));
    s.cmd(ca, &format!("CASA CANCELAR {id}"));
    assert!(s.w.sociales.casa.lotes.is_empty());
    assert!(tiene_carta(&s.w, "Uno", oi, 2, 0));
    s.cmd(ca, &format!("CASA PUBLICAR {slot} 1 500 0 24"));
    let id = s.id_de("Uno");
    s.w.users[b as usize].stats.gld = 1000;
    s.cmd(cb, &format!("CASA OFERTAR {id} 500"));
    assert!(s.cmd(ca, &format!("CASA CANCELAR {id}")).dice("con ofertas"));
    // Una oferta a último momento estira la subasta.
    s.w.sociales.casa.lotes[0].vence = s.w.casa_ahora() + 10;
    s.w.users[b as usize].stats.gld = 1000;
    s.cmd(cb, &format!("CASA OFERTAR {id} 600"));
    assert!(s.w.sociales.casa.lotes[0].vence >= s.w.casa_ahora() + 100);
}

#[test]
fn objetos_y_jugadores_que_no_pueden() {
    let mut s = Srv::nuevo(compat_casa());
    let (ca, a) = s.pj(1, "Uno", true);
    let oi = obj_comun(&s.w);
    let slot = s.dar(a, oi, 50);
    s.npc_al_lado(a, 16);
    // Sin oro para la comisión.
    s.w.users[a as usize].stats.gld = 5;
    assert!(s.cmd(ca, &format!("CASA PUBLICAR {slot} 1 100 0 6")).dice("para la comisión"));
    s.w.users[a as usize].stats.gld = 100_000;
    // Equipado.
    s.w.users[a as usize].invent.object[slot as usize - 1].equipped = 1;
    assert!(s.cmd(ca, &format!("CASA PUBLICAR {slot} 1 100 0 6")).dice("equipado"));
    s.w.users[a as usize].invent.object[slot as usize - 1].equipped = 0;
    // De newbie.
    let newbie = (1..2000).find(|&i| s.w.obj(i).map(|o| o.newbie == 1 && !o.name.is_empty()).unwrap_or(false)).expect("sin objeto newbie");
    let sn = s.dar(a, newbie, 1);
    assert!(s.cmd(ca, &format!("CASA PUBLICAR {sn} 1 100 0 6")).dice("no se puede subastar"));
    // Nivel bajo.
    s.w.users[a as usize].stats.elv = 5;
    assert!(s.cmd(ca, &format!("CASA PUBLICAR {slot} 1 100 0 6")).dice("nivel 10"));
    s.w.users[a as usize].stats.elv = 20;
    // Hasta 10 abiertas por jugador.
    for _ in 0..10 {
        assert!(s.cmd(ca, &format!("CASA PUBLICAR {slot} 1 100 0 6")).dice("Publicaste"));
    }
    assert!(s.cmd(ca, &format!("CASA PUBLICAR {slot} 1 100 0 6")).dice("Ya tenés 10 subastas"));
    assert_eq!(s.w.sociales.casa.lotes.len(), 10);
}

#[test]
fn subastador_abre_la_ventana_y_sin_la_opcion_no() {
    let mut s = Srv::nuevo(compat_casa());
    let (ca, a) = s.pj(1, "Uno", true);
    let n = s.npc_al_lado(a, 16);
    let p = s.w.npcs[n as usize].pos;
    s.w.tile_mut(p.map, p.x, p.y).unwrap().npc_index = n;
    s.w.accion(a, p.map, p.x, p.y).unwrap();
    let (abrir, lotes) = casa(&s.drain(ca)).expect("no abrió la casa");
    assert!(abrir && lotes.is_empty());
    // `/SUBASTA` también la abre; con el cliente viejo, un resumen por consola.
    assert!(casa(&s.cmd(ca, "SUBASTA")).unwrap().0);
    let (cv, v) = s.pj(2, "Viejo", false);
    let _ = v;
    s.w.casa_abrir(s.w.sock_slots[&cv]);
    let m = s.drain(cv);
    assert!(casa(&m).is_none() && m.dice("cliente nuevo"), "{m:?}");
    // Sin la opción, no.
    let mut s = Srv::nuevo("correo = true\nsubastas = true\ncasa_subastas = false");
    let (ca, _) = s.pj(1, "Uno", true);
    assert!(s.cmd(ca, "CASA ABRIR").dice("no está habilitado"));
}

/// D-587: cascos y escudos son armaduras con `SubTipo`; en la casa van con su tipo, para los filtros.
#[test]
fn cascos_y_escudos_en_su_filtro() {
    let mut s = Srv::nuevo(compat_casa());
    let (ca, a) = s.pj(1, "Uno", true);
    s.npc_al_lado(a, 16);
    for (sub, tipo) in [(0, 3u8), (1, 17), (2, 16)] {
        let oi = (1..2000)
            .find(|&i| {
                s.w.obj(i).is_ok_and(|o| o.newbie != 1 && !o.name.is_empty() && (o.obj_type, o.sub_tipo) == (3, sub))
                    && s.w.item_se_cae(i).unwrap_or(false)
            })
            .expect("sin objeto");
        let slot = s.dar(a, oi, 1);
        s.w.users[a as usize].stats.gld = 1000;
        s.cmd(ca, &format!("CASA PUBLICAR {slot} 1 100 0 6"));
        let (_, lotes) = casa(&s.cmd(ca, "CASA LISTA")).expect("sin lista");
        let lote = lotes.iter().find(|l| l.obj == oi).expect("sin lote");
        assert_eq!(lote.tipo, tipo, "{}", lote.nombre);
    }
}

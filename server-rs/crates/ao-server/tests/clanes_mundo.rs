//! Los clanes del Mundo con roles, oro, bóveda, registro, mejoras y sede (D-530, P-139, P-142 y P-143),
//! sobre los datos reales con `datos-editados/` encima y con el protocolo del cliente nuevo.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};

use ao_game::world::{NetCmd, World};
use ao_data::maps::WorldPos;
use ao_game::clanes_mundo::NPC_MAESTRE_CLANES;
use ao_protocol::clan::{movimiento, puede, rol, Ventana, SIN_TOPE};
use ao_protocol::{decode_server, ByteQueue, ClientPacket, DecodedServer, PaqueteExtra, PaqueteExtraCliente, ServerPacket};
use ao_server::config::Config;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// `Servidor/` (sin `Codigo/`) con `datos-editados/` encima (como `alineacion.rs`).
fn datos_combinados() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dst = std::env::temp_dir().join(format!("coverao-clanm-datos-{}", std::process::id()));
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
    /// Mapa de cada `ChangeMap`.
    mapas: Vec<i16>,
}

impl Salida {
    fn dice(&self, t: &str) -> bool {
        self.msgs.iter().any(|m| m.contains(t))
    }

    /// La última ventana de clan que llegó.
    fn ventana(&self) -> Option<&Ventana> {
        self.extras.iter().rev().find_map(|e| match e {
            PaqueteExtra::ClanMundo(v) => Some(&**v),
            _ => None,
        })
    }

    fn boveda(&self) -> Option<Vec<(u8, i16, i32)>> {
        self.extras.iter().rev().find_map(|e| match e {
            PaqueteExtra::ClanBoveda(b) => Some(b.iter().map(|c| (c.lugar, c.obj, c.cantidad)).collect()),
            _ => None,
        })
    }
}

#[allow(dead_code)]
impl Srv {
    fn nuevo(compat: &str) -> Srv {
        static N: AtomicU32 = AtomicU32::new(0);
        let n = N.fetch_add(1, Ordering::SeqCst);
        let save = std::env::temp_dir().join(format!("coverao-clanm-{}-{n}", std::process::id()));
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
                        ServerPacket::ChangeMap { map, .. } => out.mapas.push(map),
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

    /// Lleva al personaje al lado de un Maestre de Clanes de Ullathorpe.
    fn al_maestre(&mut self, ui: i16) -> i16 {
        let n = (1..=self.w.last_npc)
            .find(|&i| {
                let n = &self.w.npcs[i as usize];
                n.flags.npc_active && n.npc_type == NPC_MAESTRE_CLANES && n.pos.map == 1
            })
            .expect("Ullathorpe tiene su Maestre");
        let p = self.w.npcs[n as usize].pos;
        let mut q = WorldPos::default();
        self.w.closest_legal_pos(WorldPos { y: p.y + 1, ..p }, &mut q, false, true).unwrap();
        self.w.warp_user_char(ui, q.map, q.x, q.y, false).unwrap();
        n
    }

    fn lejos(&mut self, ui: i16) {
        self.w.warp_user_char(ui, 1, 50, 50, false).unwrap();
    }

    /// Deja a `ui` en `b` y sin ejército.
    fn bando(&mut self, ui: i16, b: Bando) {
        let f = &mut self.w.users[ui as usize].faccion;
        (f.armada_real, f.milicia, f.fuerzas_caos) = (0, 0, 0);
        (f.ciudadano, f.republicano, f.renegado) = ((b == Bando::Ciudadano) as u8, (b == Bando::Republicano) as u8, (b == Bando::Renegado) as u8);
    }

    /// D-612: los clanes son de los ejércitos. Al que no está en ninguno lo enlista en la Armada.
    fn enlistar(&mut self, ui: i16) {
        let f = &mut self.w.users[ui as usize].faccion;
        if f.fuerzas_caos == 0 && f.milicia == 0 {
            f.armada_real = 1;
        }
    }

    /// Le da todo lo que hace falta y funda `nombre` con el formulario del juego.
    fn fundar(&mut self, (c, ui): (i32, i16), nombre: &str) -> i16 {
        let r = self.w.data.fundar_clan.clone().unwrap();
        if self.w.opts.clanes_de_faccion {
            self.enlistar(ui);
        }
        let u = &mut self.w.users[ui as usize];
        u.stats.elv = r.nivel;
        u.stats.user_skills[16] = r.liderazgo;
        u.stats.gld = r.oro;
        for (o, n) in r.objetos {
            assert!(self.w.meter_item_en_inventario(ui, ao_game::inv::Obj { amount: n, obj_index: o }));
        }
        self.enviar(c, &ClientPacket::GuildFundate { clan_type: if self.w.opts.clanes_de_faccion { ao_protocol::clan::FUNDAR_DE_MI_EJERCITO } else { 2 } });
        self.enviar(
            c,
            &ClientPacket::CreateNewGuild { desc: "d".into(), guild_name: nombre.into(), site: String::new(), codex: "uno".into() },
        );
        let gi = self.w.users[ui as usize].guild_index;
        assert!(gi > 0, "se fundó");
        gi
    }

    /// `quien` pide entrar a `clan` y `(c, _)` lo acepta.
    fn entra(&mut self, c: i32, quien: (i32, i16), clan: &str) -> Salida {
        self.enlistar(quien.1);
        let u = &mut self.w.users[quien.1 as usize];
        u.stats.elv = 25;
        let nombre = u.name.clone();
        let o = self.enviar(quien.0, &ClientPacket::GuildRequestMembership { guild: clan.into(), application: "hola".into() });
        assert!(o.dice("Tu solicitud ha sido enviada"), "{:?}", o.msgs);
        self.enviar(c, &ClientPacket::GuildAcceptNewMember { user_name: nombre })
    }

    fn dias(&mut self, d: i64) {
        self.w.sociales.clanes.desfase_s += d * 86_400;
    }

    fn oro(&self, ui: i16) -> i32 {
        self.w.users[ui as usize].stats.gld
    }

    fn cuantos(&self, ui: i16, obj: i16) -> i32 {
        self.w.users[ui as usize].invent.object.iter().filter(|o| o.obj_index == obj).map(|o| o.amount as i32).sum()
    }

    fn slot_de(&self, ui: i16, obj: i16) -> usize {
        self.w.users[ui as usize].invent.object.iter().position(|o| o.obj_index == obj).expect("lo lleva") + 1
    }

    fn dar(&mut self, ui: i16, obj: i16, n: i16) {
        assert!(self.w.meter_item_en_inventario(ui, ao_game::inv::Obj { amount: n, obj_index: obj }));
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Bando {
    Ciudadano,
    Republicano,
    Renegado,
}

/// Dos objetos que se pueden guardar: uno caro y uno barato.
fn objetos(w: &World) -> (i16, i16) {
    let sirve = |i: i16, caro: bool| {
        w.obj(i).is_ok_and(|o| {
            o.newbie != 1 && o.real != 1 && o.caos != 1 && o.milicia != 1 && !o.name.is_empty() && (o.valor >= 1000) == caro && o.valor > 0
        }) && w.item_se_cae(i).unwrap_or(false)
            && !(36..=38).contains(&i) // con pociones se nace
    };
    let caro = (1..1500).find(|&i| sirve(i, true)).unwrap();
    (caro, (1..1500).find(|&i| sirve(i, false)).unwrap())
}

const COMPAT: &str = "clanes_con_roles = true";

#[test]
fn fundar_entrar_y_roles() {
    let mut s = Srv::nuevo(COMPAT);
    let ana = s.pj(1, "Ana", true);
    let beto = s.pj(2, "Beto", true);
    let caro = s.pj(3, "Caro", true);
    // Sin clan: los requisitos, y ninguno de los once clanes que venían con los datos (sus líderes no existen).
    let n = s.al_maestre(ana.1);
    let p = s.w.npcs[n as usize].pos;
    let o = s.enviar(ana.0, &ClientPacket::DoubleClick { x: p.x as u8, y: p.y as u8 });
    let v = o.ventana().expect("el Maestre abre la ventana");
    assert!(v.abrir && v.cerca && v.nombre.is_empty() && v.clanes.is_empty());
    assert_eq!(v.requisitos.len(), 8);
    assert!(v.requisitos.iter().all(|r| !r.cumple));

    let gi = s.fundar(ana, "Los Halcones");
    let o = s.cmd(ana.0, "CLAN ABRIR");
    let v = o.ventana().unwrap();
    assert_eq!((v.nombre.as_str(), v.rol, v.oro, v.cupo, v.lugares, v.espera), ("Los Halcones", rol::LIDER, 0, 20, 20, 0));
    assert_eq!((v.mejoras.len(), v.miembros.len(), v.clanes.len()), (6, 1, 1));
    assert_eq!(v.mio().oro, SIN_TOPE);

    // El botón Clanes del cliente abre la misma ventana.
    assert!(s.enviar(ana.0, &ClientPacket::RequestGuildLeaderInfo).ventana().is_some());

    // Beto entra de Recluta; Caro no puede aceptar a nadie porque también lo es.
    s.entra(ana.0, beto, "Los Halcones");
    s.entra(ana.0, caro, "Los Halcones");
    let v = s.cmd(beto.0, "CLAN").ventana().cloned().unwrap();
    assert_eq!((v.rol, v.espera, v.miembros.len()), (rol::RECLUTA, 3, 3));
    assert!(v.solicitudes.is_empty());
    let dani = s.pj(4, "Dani", true);
    s.w.users[dani.1 as usize].stats.elv = 25;
    s.enlistar(dani.1);
    s.enviar(dani.0, &ClientPacket::GuildRequestMembership { guild: "Los Halcones".into(), application: "x".into() });
    assert!(s.enviar(caro.0, &ClientPacket::GuildAcceptNewMember { user_name: "Dani".into() }).dice("No eres el líder"));
    assert!(s.enviar(caro.0, &ClientPacket::GuildKickMember { user_name: "Beto".into() }).dice("No puedes expulsar"));

    // Ana nombra Oficial a Beto, que ya puede aceptar, ascender reclutas y editar las noticias.
    let o = s.cmd(ana.0, "CLAN ROL 3 Beto");
    assert!(o.dice("Beto ahora es Oficial del clan."), "{:?}", o.msgs);
    assert_eq!(o.ventana().unwrap().miembros[1].rol, rol::OFICIAL);
    assert_eq!(s.cmd(beto.0, "CLAN").ventana().unwrap().solicitudes, ["Dani"]);
    s.enviar(beto.0, &ClientPacket::GuildAcceptNewMember { user_name: "Dani".into() });
    assert_eq!(s.w.users[dani.1 as usize].guild_index, gi);
    assert!(s.cmd(beto.0, "CLAN ROL 2 Caro").dice("Caro ahora es Miembro"));
    assert!(s.cmd(beto.0, "CLAN ROL 3 Caro").dice("Tu rol en el clan no te deja"));
    assert!(s.cmd(beto.0, "CLAN ROL 2 Ana").dice("Tu rol en el clan no te deja"));
    s.enviar(beto.0, &ClientPacket::GuildUpdateNews { unused: "Hoy a las 22".into() });
    assert_eq!(s.cmd(caro.0, "CLAN").ventana().unwrap().noticias, "Hoy a las 22");
    assert!(s.enviar(beto.0, &ClientPacket::GuildDeclareWar { guild: "Los Halcones".into() }).dice("No eres el líder"));
    // Un solo Segundo.
    s.cmd(ana.0, "CLAN ROL 4 Caro");
    assert!(s.cmd(ana.0, "CLAN ROL 4 Beto").dice("ya tiene un Segundo"));
    // El Segundo echa al Oficial, no al líder.
    assert!(s.enviar(caro.0, &ClientPacket::GuildKickMember { user_name: "Ana".into() }).dice("No puedes expulsar"));
    s.enviar(caro.0, &ClientPacket::GuildKickMember { user_name: "Beto".into() });
    assert_eq!(s.w.users[beto.1 as usize].guild_index, 0);

    // El líder no se va sin dejar el mando; el fundador que ya no manda, sí.
    assert!(s.enviar(ana.0, &ClientPacket::GuildLeave).dice("Sos el líder"));
    assert!(s.cmd(ana.0, "CLAN MANDO Dani").dice("Dani es el nuevo líder"));
    assert_eq!(s.w.guild_leader(gi), "Dani");
    assert_eq!(s.cmd(ana.0, "CLAN").ventana().unwrap().rol, rol::MIEMBRO, "ya había un Segundo");
    assert!(s.enviar(ana.0, &ClientPacket::GuildLeave).dice("Dejas el clan."));
    assert_eq!(s.w.users[ana.1 as usize].guild_index, 0);
    // Sin elecciones.
    assert!(s.enviar(dani.0, &ClientPacket::GuildOpenElections).dice("Ya no hay elecciones"));
    assert!(s.enviar(dani.0, &ClientPacket::GuildVote { vote: "Caro".into() }).dice("Ya no hay elecciones"));

    // Todo quedó anotado, y sigue al reiniciar.
    let o = s.cmd(dani.0, "CLAN REGISTRO");
    let que: Vec<u8> = o
        .extras
        .iter()
        .find_map(|e| if let PaqueteExtra::ClanRegistro(l) = e { Some(l.iter().map(|r| r.que).collect()) } else { None })
        .unwrap();
    assert_eq!(que[..3], [movimiento::SALIO, movimiento::ROL, movimiento::ECHADO]);
    assert_eq!(*que.last().unwrap(), movimiento::ENTRO);
    s.salir(dani.0);
    s.salir(caro.0);
    let cfg = Config::from_toml(&format!("data_dir = {:?}\nsave_dir = {:?}\n[compat]\n{COMPAT}\n", datos_combinados(), s.save)).unwrap();
    s.w = ao_server::build_world(&cfg).unwrap();
    let (c, _) = s.reentrar(4, "Dani");
    s.drain(c);
    let v = s.cmd(c, "CLAN").ventana().cloned().unwrap();
    assert_eq!((v.rol, v.miembros.len(), v.noticias.as_str()), (rol::LIDER, 2, "Hoy a las 22"));
    assert_eq!((v.miembros[1].nombre.as_str(), v.miembros[1].rol, v.miembros[1].conectado), ("Caro", rol::SEGUNDO, false));
}

#[test]
fn oro_con_topes_por_dia_y_mejoras() {
    let mut s = Srv::nuevo(COMPAT);
    let ana = s.pj(1, "Ana", true);
    let beto = s.pj(2, "Beto", true);
    let gi = s.fundar(ana, "Los Halcones");
    s.entra(ana.0, beto, "Los Halcones");
    s.w.users[ana.1 as usize].stats.gld = 30_000_000;
    s.w.users[ana.1 as usize].stats.banco = 5_000_000;
    s.lejos(ana.1);
    assert!(s.cmd(ana.0, "CLAN DEPOSITAR 1000").dice("al lado del puesto de Clanes"));
    s.al_maestre(ana.1);
    s.al_maestre(beto.1);
    // Lo que no alcanza encima sale del banco.
    let v = s.cmd(ana.0, "CLAN DEPOSITAR 32000000").ventana().cloned();
    assert!(v.is_none(), "no tenía la ventana abierta");
    assert_eq!((s.oro(ana.1), s.w.users[ana.1 as usize].stats.banco), (0, 3_000_000));
    assert!(s.cmd(ana.0, "CLAN DEPOSITAR 3000001").dice("No tenés esa cantidad"));
    s.cmd(ana.0, "CLAN DEPOSITAR -5");
    s.cmd(ana.0, "CLAN RETIRAR -5");
    assert_eq!(s.oro(ana.1), 0);
    let base = s.cmd(ana.0, "CLAN").ventana().unwrap().oro;

    // Recluta: nada. Oficial: 250.000 por día y a los tres días.
    assert!(s.cmd(beto.0, "CLAN RETIRAR 1").dice("te falta 3 días"));
    s.dias(3);
    assert!(s.cmd(beto.0, "CLAN RETIRAR 1").dice("Tu rol en el clan no puede sacar eso"));
    s.cmd(ana.0, "CLAN ROL 3 Beto");
    assert!(s.cmd(beto.0, "CLAN RETIRAR 1").dice("te falta 3 días"), "subir de rol también espera");
    s.dias(3);
    let antes = s.oro(beto.1);
    s.cmd(beto.0, "CLAN RETIRAR 200000");
    assert!(s.cmd(beto.0, "CLAN RETIRAR 50001").dice("hasta 50.000 de oro"));
    s.cmd(beto.0, "CLAN RETIRAR 50000");
    assert_eq!(s.oro(beto.1) - antes, 250_000);
    assert!(s.cmd(beto.0, "CLAN RETIRAR 1").dice("hasta 0 de oro"));
    s.dias(1);
    s.cmd(beto.0, "CLAN RETIRAR 1");
    assert_eq!(s.oro(beto.1) - antes, 250_001);
    assert_eq!(s.w.bienes(gi).unwrap().oro, base - 250_001);

    // El líder cambia lo que puede cada rol.
    assert!(s.cmd(beto.0, "CLAN PERMISO 3 63 -1 -1").dice("Sólo el líder"));
    let o = s.cmd(ana.0, &format!("CLAN PERMISO 3 {} 5 1000000", puede::VER_BOVEDA | puede::VER_REGISTRO));
    assert_eq!(o.ventana().unwrap().permisos[2].oro, 1_000_000);
    s.cmd(beto.0, "CLAN RETIRAR 999999");
    assert_eq!(s.oro(beto.1) - antes, 1_250_000);
    s.cmd(ana.0, "CLAN PERMISO 5 0 0 0");
    assert_eq!(s.w.bienes(gi).unwrap().permiso(rol::LIDER).puede, puede::TODOS, "al líder no se le toca");

    // Mejoras: las paga la caja y las compran el líder o el Segundo.
    assert!(s.cmd(beto.0, "CLAN MEJORAR 0").dice("las compran el líder"));
    let caja = s.w.bienes(gi).unwrap().oro;
    let v = s.cmd(ana.0, "CLAN MEJORAR 0").ventana().cloned().unwrap();
    assert_eq!((v.lugares, v.cupo, v.oro, v.mejoras.len()), (40, 20, caja - 10_000_000, 5));
    s.cmd(ana.0, "CLAN MEJORAR 1");
    assert_eq!(s.w.clan_cupo(gi).unwrap(), 30);
    assert!(s.cmd(ana.0, "CLAN MEJORAR 0").dice("necesita 25.000.000"));

    // El cupo se respeta.
    s.w.data.reglas_clan.cupo[1].0 = 2;
    let caro = s.pj(3, "Caro", true);
    s.w.users[caro.1 as usize].stats.elv = 25;
    assert!(s.enviar(caro.0, &ClientPacket::GuildRequestMembership { guild: "Los Halcones".into(), application: "x".into() }).dice("lleno"));
}

#[test]
fn boveda_sin_perder_ni_duplicar() {
    let mut s = Srv::nuevo(COMPAT);
    let ana = s.pj(1, "Ana", true);
    let beto = s.pj(2, "Beto", true);
    let gi = s.fundar(ana, "Los Halcones");
    s.entra(ana.0, beto, "Los Halcones");
    s.cmd(ana.0, "CLAN ROL 2 Beto");
    s.dias(3);
    s.al_maestre(ana.1);
    s.al_maestre(beto.1);
    let (caro, barato) = objetos(&s.w);
    s.dar(ana.1, caro, 10);
    s.dar(ana.1, barato, 900);
    s.cmd(ana.0, "CLAN");
    s.cmd(beto.0, "CLAN");
    let slot = s.slot_de(ana.1, caro);
    let o = s.cmd(ana.0, &format!("CLAN METER {slot} 6"));
    assert_eq!(o.boveda().unwrap(), [(1, caro, 6)]);
    let slot = s.slot_de(ana.1, barato);
    s.cmd(ana.0, &format!("CLAN METER {slot} 9999"));
    assert_eq!((s.cuantos(ana.1, caro), s.cuantos(ana.1, barato)), (4, 0));
    // El personaje ya está grabado sin las cosas y el clan con ellas.
    let chr = std::fs::read_to_string(s.w.paths.charfile("Ana")).unwrap_or_else(|_| {
        String::from_utf8_lossy(&std::fs::read(s.w.paths.charfile("Ana")).unwrap()).to_string()
    });
    assert!(chr.contains(&format!("={caro}-4-")), "el charfile");
    let json = std::fs::read_to_string(s.w.paths.save(&format!("guilds/bienes-{gi}.json"))).unwrap();
    assert!(json.contains(&format!("[{caro},6]")) && json.contains(&format!("[{barato},900]")), "{json}");

    // Beto, Miembro: 3 objetos por día; los baratos cuentan de a cien.
    s.cmd(beto.0, "CLAN SACAR 1 2");
    assert!(s.cmd(beto.0, "CLAN SACAR 1 2").dice("podés sacar 1 objetos más"));
    let o = s.cmd(beto.0, "CLAN SACAR 2 100");
    assert_eq!(o.boveda().unwrap(), [(1, caro, 4), (2, barato, 800)]);
    assert!(s.cmd(beto.0, "CLAN SACAR 2 1").dice("Hoy ya no podés"));
    assert_eq!((s.cuantos(beto.1, caro), s.cuantos(beto.1, barato)), (2, 100));
    assert_eq!(s.cmd(beto.0, "CLAN VER").ventana().unwrap().objetos_hoy, 3);
    // Pedir de más saca lo que hay; de un lugar vacío, nada.
    s.cmd(ana.0, "CLAN SACAR 1 500");
    s.cmd(ana.0, "CLAN SACAR 1 1");
    s.cmd(ana.0, "CLAN SACAR 99 1");
    s.cmd(ana.0, "CLAN SACAR 0 1");
    assert_eq!(s.cuantos(ana.1, caro), 8);
    let total: i32 = s.w.bienes(gi).unwrap().boveda.iter().filter(|c| c.0 == barato).map(|c| c.1).sum();
    assert_eq!(total + s.cuantos(beto.1, barato) + s.cuantos(ana.1, barato), 900);

    // Acomodar.
    assert_eq!(s.cmd(ana.0, "CLAN MOVER 2 20").boveda().unwrap(), [(20, barato, 800)]);
    s.cmd(ana.0, "CLAN MOVER 20 21");
    assert_eq!(s.w.bienes(gi).unwrap().boveda[19], (barato, 800), "21 está fuera de la bóveda");

    // Lo que no entra: equipado, de newbie y los que no se caen.
    let slot = s.slot_de(ana.1, caro);
    s.w.users[ana.1 as usize].invent.object[slot - 1].equipped = 1;
    assert!(s.cmd(ana.0, &format!("CLAN METER {slot} 1")).dice("Primero desequipalo"));
    s.w.users[ana.1 as usize].invent.object[slot - 1].equipped = 0;
    let newbie = (1..1500).find(|&i| s.w.obj(i).is_ok_and(|o| o.newbie == 1)).unwrap();
    s.dar(ana.1, newbie, 1);
    let slot = s.slot_de(ana.1, newbie);
    assert!(s.cmd(ana.0, &format!("CLAN METER {slot} 1")).dice("no se puede guardar"));
    // Llena.
    s.w.data.reglas_clan.boveda[0].0 = 1;
    s.w.bienes(gi).unwrap().boveda = vec![(barato, 10_000)];
    let slot = s.slot_de(ana.1, caro);
    assert!(s.cmd(ana.0, &format!("CLAN METER {slot} 1")).dice("está llena"));
    assert_eq!(s.cuantos(ana.1, caro), 8);
    // Con el inventario lleno no se saca nada (ni se pierde).
    let max = s.w.users[beto.1 as usize].invent.max_slots as usize;
    for i in 0..max {
        s.w.users[beto.1 as usize].invent.object[i].obj_index = caro;
        s.w.users[beto.1 as usize].invent.object[i].amount = 10_000;
    }
    s.dias(1);
    assert!(s.cmd(beto.0, "CLAN SACAR 1 10").dice("No podes cargar mas objetos"));
    assert_eq!(s.w.bienes(gi).unwrap().boveda, [(barato, 10_000)]);
    // Muerto o de lejos, tampoco.
    s.lejos(ana.1);
    assert!(s.cmd(ana.0, "CLAN SACAR 1 1").dice("al lado del puesto de Clanes"));
}

#[test]
fn ausencia_disolver_y_faccion() {
    let mut s = Srv::nuevo(COMPAT);
    let ana = s.pj(1, "Ana", true);
    let beto = s.pj(2, "Beto", true);
    let caro = s.pj(3, "Caro", true);
    let gi = s.fundar(ana, "Los Halcones");
    s.entra(ana.0, beto, "Los Halcones");
    s.entra(ana.0, caro, "Los Halcones");
    s.cmd(ana.0, "CLAN ROL 3 Caro");
    s.salir(ana.0);
    s.dias(29);
    s.w.clanes_por_ausencia().unwrap();
    assert_eq!(s.w.guild_leader(gi), "Ana");
    s.dias(2);
    s.w.clanes_por_ausencia().unwrap();
    assert_eq!(s.w.guild_leader(gi), "Caro", "el Oficial antes que el más antiguo");
    assert!(s.cmd(beto.0, "CLAN DISOLVER SI").dice("Sólo el líder"));

    // Caro deja la Armada con nivel para estar en ella: el clan no la puede tener y manda el que sigue.
    s.w.users[caro.1 as usize].faccion.armada_real = 0;
    s.w.users[caro.1 as usize].stats.elv = 40;
    let r = s.w.m_validar_permanencia(caro.1, true).unwrap();
    assert_eq!(r, (false, false, true));
    assert_eq!((s.w.users[caro.1 as usize].guild_index, s.w.guild_leader(gi).as_str()), (0, "Ana"), "la que quedó de Segundo");
    let (c, ui) = s.reentrar(1, "Ana");
    s.drain(c);
    assert_eq!(s.w.users[ui as usize].guild_index, gi);
    s.enviar(c, &ClientPacket::GuildKickMember { user_name: "Beto".into() });
    // Sola: se queda con el clan, que toma su alineación, y puede volver a entrar.
    s.w.users[ui as usize].faccion.armada_real = 0;
    s.w.users[ui as usize].faccion.fuerzas_caos = 1;
    assert_eq!(s.w.m_validar_permanencia(ui, true).unwrap(), (true, false, false));
    assert_eq!((s.w.users[ui as usize].guild_index, s.w.guild_alignment(gi).as_str()), (gi, "Legión oscura"));

    // Con algo adentro no se disuelve.
    s.w.bienes(gi).unwrap().oro = 5;
    assert!(s.cmd(c, "CLAN DISOLVER SI").dice("Antes de disolver"));
    s.w.bienes(gi).unwrap().oro = 0;
    s.cmd(c, "CLAN DISOLVER");
    assert_eq!(s.w.users[ui as usize].guild_index, gi, "hay que confirmarlo");
    s.cmd(c, "CLAN ABRIR");
    let o = s.cmd(c, "CLAN DISOLVER SI");
    assert_eq!(s.w.users[ui as usize].guild_index, 0);
    assert!(o.ventana().unwrap().nombre.is_empty() && o.ventana().unwrap().clanes.is_empty());
    s.w.users[beto.1 as usize].stats.elv = 25;
    assert!(s
        .enviar(beto.0, &ClientPacket::GuildRequestMembership { guild: "Los Halcones".into(), application: "x".into() })
        .dice("ya no existe"));
}

/// D-645: si faltan el líder y el que le sigue, manda el primero que juega, y no va y viene entre ellos. El Segundo también ofrece la paz.
#[test]
fn el_mando_pasa_a_uno_que_juegue() {
    let mut s = Srv::nuevo(COMPAT);
    let (ana, beto, caro) = (s.pj(1, "Ana", true), s.pj(2, "Beto", true), s.pj(3, "Caro", true));
    let gi = s.fundar(ana, "Los Halcones");
    s.entra(ana.0, beto, "Los Halcones");
    s.entra(ana.0, caro, "Los Halcones");
    s.cmd(ana.0, "CLAN ROL 4 Beto");
    s.salir(ana.0);
    s.salir(beto.0);
    s.salir(caro.0);
    s.dias(20);
    let caro = s.reentrar(3, "Caro");
    s.salir(caro.0);
    s.dias(12);
    for _ in 0..3 {
        s.w.clanes_por_ausencia().unwrap();
        assert_eq!(s.w.guild_leader(gi), "Caro");
    }
    // Sin nadie que juegue no cambia nada.
    s.dias(40);
    for _ in 0..3 {
        s.w.clanes_por_ausencia().unwrap();
        assert_eq!(s.w.guild_leader(gi), "Caro");
    }
}

/// D-612 (P-286): "los clanes sólo son de faccionarios: armadas, milicianos y caos. Varias facciones en un mismo clan no".
#[test]
fn solo_los_ejercitos_y_de_a_uno() {
    let mut s = Srv::nuevo(COMPAT);
    let ana = s.pj(1, "Ana", true);
    let beto = s.pj(2, "Beto", true);
    let r = s.w.data.fundar_clan.clone().unwrap();
    // Con todo lo demás, pero sin ejército: ni con el botón nuevo ni eligiendo la alineación con el cliente viejo.
    let u = &mut s.w.users[ana.1 as usize];
    (u.stats.elv, u.stats.user_skills[16], u.stats.gld) = (r.nivel, r.liderazgo, r.oro);
    for (o, n) in r.objetos {
        s.dar(ana.1, o, n);
    }
    let v = s.cmd(ana.0, "CLAN").ventana().cloned().unwrap();
    let sin_cumplir: Vec<&str> = v.requisitos.iter().filter(|r| !r.cumple).map(|r| r.texto.as_str()).collect();
    assert!(sin_cumplir.contains(&"Estar en la Armada, la Milicia o el Caos"), "{sin_cumplir:?}");
    for t in [1, 2, 3, ao_protocol::clan::FUNDAR_DE_MI_EJERCITO] {
        s.enviar(ana.0, &ClientPacket::GuildFundate { clan_type: t });
        s.enviar(ana.0, &ClientPacket::CreateNewGuild { desc: "d".into(), guild_name: "Nadie".into(), site: String::new(), codex: "uno".into() });
        assert_eq!(s.w.users[ana.1 as usize].guild_index, 0, "tipo {t}");
    }
    // Miliciana: su clan es de la Milicia y a los de otro bando no los deja entrar.
    s.w.users[ana.1 as usize].faccion.milicia = 1;
    let gi = s.fundar(ana, "Los Halcones");
    s.bando(beto.1, Bando::Ciudadano);
    assert_eq!(s.cmd(ana.0, "CLAN").ventana().unwrap().alineacion, "Milicia");
    for (armada, caos) in [(0, 0), (1, 0), (0, 1)] {
        let f = &mut s.w.users[beto.1 as usize];
        (f.stats.elv, f.faccion.armada_real, f.faccion.fuerzas_caos) = (25, armada, caos);
        let o = s.enviar(beto.0, &ClientPacket::GuildRequestMembership { guild: "Los Halcones".into(), application: "x".into() });
        assert!(o.dice("Ese clan es sólo para los de su ejército: Milicia. Antes del nivel 40 alcanza con ser republicano."), "{:?}", o.msgs);
    }
    let f = &mut s.w.users[beto.1 as usize].faccion;
    (f.fuerzas_caos, f.milicia) = (0, 1);
    s.entra(ana.0, beto, "Los Halcones");
    assert_eq!(s.w.users[beto.1 as usize].guild_index, gi);
}

/// D-665: antes del 40 se entra con sólo ser del bando; el que llega adentro se queda, y el líder tiene que ser del ejército.
#[test]
fn antes_del_40_alcanza_con_el_bando() {
    let mut s = Srv::nuevo(COMPAT);
    let [ana, beto, caro, dani, eva, fede] = [(1, "Ana"), (2, "Beto"), (3, "Caro"), (4, "Dani"), (5, "Eva"), (6, "Fede")].map(|(k, n)| s.pj(k, n, true));
    let gi = s.fundar(ana, "Los Halcones");
    let pide = |s: &mut Srv, q: (i32, i16), nivel: u8, b: Bando| {
        s.bando(q.1, b);
        s.w.users[q.1 as usize].stats.elv = nivel;
        s.enviar(q.0, &ClientPacket::GuildRequestMembership { guild: "Los Halcones".into(), application: "x".into() })
    };
    // De otro bando, newbie o con nivel para enlistarse, no.
    for (nivel, b) in [(30, Bando::Republicano), (30, Bando::Renegado), (12, Bando::Ciudadano), (40, Bando::Ciudadano), (50, Bando::Ciudadano)] {
        let o = pide(&mut s, beto, nivel, b);
        assert!(!o.dice("Tu solicitud ha sido enviada"), "nivel {nivel}: {:?}", o.msgs);
    }
    // Beto entra jugando y Caro desconectado; a Dani, que cambió de bando mientras esperaba, no lo acepta nadie.
    for (q, nivel) in [(beto, 13), (caro, 39), (dani, 30)] {
        assert!(pide(&mut s, q, nivel, Bando::Ciudadano).dice("Tu solicitud ha sido enviada"));
    }
    s.bando(dani.1, Bando::Renegado);
    s.salir(caro.0);
    s.salir(dani.0);
    for n in ["Beto", "Caro", "Dani"] {
        let o = s.enviar(ana.0, &ClientPacket::GuildAcceptNewMember { user_name: n.into() });
        assert_eq!(o.dice("no está en el ejército de tu clan"), n == "Dani", "{n}: {:?}", o.msgs);
    }
    let adentro = |s: &mut Srv| s.cmd(ana.0, "CLAN").ventana().unwrap().miembros.len();
    assert_eq!(adentro(&mut s), 3);
    let lider = |s: &mut Srv| s.w.clan(gi).unwrap().get_leader().trim().to_uppercase();
    // Sin estar en el ejército no manda, juegue o no, si hay otro que sí.
    s.bando(fede.1, Bando::Ciudadano);
    s.enlistar(fede.1);
    s.w.users[fede.1 as usize].stats.elv = 45;
    s.enviar(fede.0, &ClientPacket::GuildRequestMembership { guild: "Los Halcones".into(), application: "x".into() });
    s.enviar(ana.0, &ClientPacket::GuildAcceptNewMember { user_name: "Fede".into() });
    for n in ["Beto", "Caro"] {
        assert!(s.cmd(ana.0, &format!("CLAN MANDO {n}")).dice("Todavía no está en el ejército del clan"), "{n}");
    }
    // Si no hay ninguno, se le deja a cualquiera, y ése también lo puede dejar.
    s.enviar(ana.0, &ClientPacket::GuildKickMember { user_name: "Fede".into() });
    s.cmd(ana.0, "CLAN MANDO Beto");
    assert_eq!(lider(&mut s), "BETO");
    assert!(s.cmd(beto.0, "CLAN MANDO Caro").dice("Todavía no está en el ejército del clan"), "está Ana");
    s.w.users[ana.1 as usize].stats.elv = 36;
    s.bando(ana.1, Bando::Ciudadano);
    assert_eq!(s.w.m_validar_permanencia(ana.1, true).unwrap(), (true, false, false));
    s.cmd(beto.0, "CLAN MANDO Caro");
    assert_eq!(lider(&mut s), "CARO");
    s.enlistar(ana.1);
    s.w.m_validar_permanencia(ana.1, true).unwrap();
    let caro = s.reentrar(3, "Caro");
    s.cmd(caro.0, "CLAN MANDO Ana");
    assert_eq!(lider(&mut s), "ANA");
    s.salir(caro.0);
    // Llegan al 40 adentro: se quedan, también al volver a entrar.
    let caro = s.reentrar(3, "Caro");
    for q in [beto, caro] {
        assert_eq!(s.w.users[q.1 as usize].guild_index, gi);
        s.w.users[q.1 as usize].stats.elv = 41;
        assert_eq!(s.w.m_validar_permanencia(q.1, true).unwrap(), (true, false, false));
    }
    s.salir(caro.0);
    let caro = s.reentrar(3, "Caro");
    assert_eq!(s.w.users[caro.1 as usize].guild_index, gi);
    // Beto se enlista y después deserta: ahí sí queda afuera. Caro cambia de bando: también.
    s.enlistar(beto.1);
    assert!(s.w.m_validar_permanencia(beto.1, true).unwrap().0);
    s.w.users[beto.1 as usize].faccion.armada_real = 0;
    assert!(!s.w.m_validar_permanencia(beto.1, true).unwrap().0);
    s.bando(caro.1, Bando::Republicano);
    assert!(!s.w.m_validar_permanencia(caro.1, true).unwrap().0);
    assert_eq!(adentro(&mut s), 1);
    // Si el líder deja el ejército, manda el que sigue en él aunque sea el más nuevo; si no hay ninguno, el que sigue.
    for (q, b) in [(beto, false), (eva, true)] {
        s.w.users[q.1 as usize].stats.elv = 30;
        s.bando(q.1, Bando::Ciudadano);
        if b {
            s.enlistar(q.1);
        }
        let n = s.w.users[q.1 as usize].name.clone();
        assert!(s.enviar(q.0, &ClientPacket::GuildRequestMembership { guild: "Los Halcones".into(), application: "x".into() }).dice("Tu solicitud ha sido enviada"));
        s.enviar(ana.0, &ClientPacket::GuildAcceptNewMember { user_name: n });
        s.dias(1);
    }
    s.cmd(ana.0, "CLAN ROL 3 Beto");
    s.cmd(ana.0, "CLAN ROL 2 Eva");
    // Con menos de 40 se queda en el clan, sin el mando; volver a enlistarse no se lo devuelve.
    s.w.users[ana.1 as usize].stats.elv = 36;
    s.bando(ana.1, Bando::Ciudadano);
    assert_eq!(s.w.m_validar_permanencia(ana.1, true).unwrap(), (true, false, true));
    assert_eq!((lider(&mut s).as_str(), s.w.users[ana.1 as usize].guild_index), ("EVA", gi));
    s.enlistar(ana.1);
    assert_eq!(s.w.m_validar_permanencia(ana.1, true).unwrap(), (true, false, false));
    // Lo mismo si deja el ejército y sale del juego antes de que se la mire.
    s.cmd(eva.0, "CLAN MANDO Ana");
    assert_eq!(lider(&mut s), "ANA");
    s.bando(ana.1, Bando::Ciudadano);
    s.salir(ana.0);
    assert_eq!(lider(&mut s), "EVA");
    let ana = s.reentrar(1, "Ana");
    assert_eq!((s.w.users[ana.1 as usize].guild_index, lider(&mut s).as_str()), (gi, "EVA"));
    s.bando(ana.1, Bando::Renegado);
    assert!(!s.w.m_validar_permanencia(ana.1, true).unwrap().0);
    assert_eq!(lider(&mut s), "EVA");
    s.bando(eva.1, Bando::Renegado);
    assert!(!s.w.m_validar_permanencia(eva.1, true).unwrap().0);
    assert_eq!(lider(&mut s), "BETO");
    assert!(s.w.m_validar_permanencia(beto.1, true).unwrap().0);
}

/// Los clanes de antes conservan todo, pero no suman gente hasta que el líder los pasa a su ejército con todos adentro.
#[test]
fn un_clan_de_antes_pasa_a_un_ejercito() {
    let mut s = Srv::nuevo(&format!("{COMPAT}\nclanes_de_faccion = false"));
    let ana = s.pj(1, "Ana", true);
    let beto = s.pj(2, "Beto", true);
    let caro = s.pj(3, "Caro", true);
    let gi = s.fundar(ana, "Los Halcones");
    s.w.users[beto.1 as usize].stats.elv = 25;
    s.enviar(beto.0, &ClientPacket::GuildRequestMembership { guild: "Los Halcones".into(), application: "x".into() });
    s.enviar(ana.0, &ClientPacket::GuildAcceptNewMember { user_name: "Beto".into() });
    assert_eq!(s.w.users[beto.1 as usize].guild_index, gi);
    s.w.bienes(gi).unwrap().oro = 1234;

    s.w.opts.clanes_de_faccion = true;
    let v = s.cmd(ana.0, "CLAN").ventana().cloned().unwrap();
    assert_eq!((v.alineacion.as_str(), v.oro, v.miembros.len()), (ao_protocol::clan::SIN_EJERCITO, 1234, 2));
    // Enlistarse no lo echa, y nadie nuevo entra.
    s.enlistar(beto.1);
    assert_eq!(s.w.m_validar_permanencia(beto.1, true).unwrap(), (true, false, false));
    s.enlistar(caro.1);
    s.w.users[caro.1 as usize].stats.elv = 25;
    let o = s.enviar(caro.0, &ClientPacket::GuildRequestMembership { guild: "Los Halcones".into(), application: "x".into() });
    assert!(o.dice("no es de ningún ejército"), "{:?}", o.msgs);
    // Lo pasa el líder, enlistado, y con todos en el mismo ejército (también los que no están conectados).
    assert!(s.cmd(beto.0, "CLAN EJERCITO").dice("Sólo el líder"));
    assert!(s.cmd(ana.0, "CLAN EJERCITO").dice("Primero tenés que estar vos en un ejército"));
    s.w.users[ana.1 as usize].faccion.milicia = 1;
    let o = s.cmd(ana.0, "CLAN EJERCITO");
    assert!(o.dice("Faltan: Beto"), "{:?}", o.msgs);
    assert_eq!(s.cmd(ana.0, "CLAN").ventana().unwrap().alineacion, ao_protocol::clan::SIN_EJERCITO);
    let f = &mut s.w.users[ana.1 as usize].faccion;
    (f.milicia, f.armada_real) = (0, 1);
    s.salir(beto.0);
    let o = s.cmd(ana.0, "CLAN EJERCITO");
    assert!(o.dice("¡El clan ahora es de un ejército: Armada"), "{:?}", o.msgs);
    let v = s.cmd(ana.0, "CLAN").ventana().cloned().unwrap();
    assert_eq!((v.oro, v.miembros.len()), (1234, 2));
    assert!(s.cmd(ana.0, "CLAN EJERCITO").dice("ya es de un ejército"));
    s.entra(ana.0, caro, "Los Halcones");
    assert_eq!(s.w.users[caro.1 as usize].guild_index, gi);
}

#[test]
fn sede_del_clan() {
    let mut s = Srv::nuevo(COMPAT);
    let ana = s.pj(1, "Ana", true);
    let beto = s.pj(2, "Beto", true);
    let caro = s.pj(3, "Caro", true);
    let gi = s.fundar(ana, "Los Halcones");
    s.entra(ana.0, beto, "Los Halcones");
    let otro = s.fundar(caro, "Lobos");
    let mapas = s.w.num_maps();
    assert_eq!((mapas, s.w.data.reglas_clan.sede_mapa), (859, 859));
    s.lejos(ana.1);
    assert!(s.cmd(ana.0, "CLAN SEDE").dice("al lado del puesto de Clanes"));
    for u in [ana.1, beto.1, caro.1] {
        s.al_maestre(u);
    }
    for c in [ana.0, beto.0, caro.0] {
        s.drain(c);
    }
    let puerta = s.w.users[ana.1 as usize].pos;
    let o = s.cmd(ana.0, "CLAN SEDE");
    assert_eq!(o.mapas, [859], "al cliente se le dice el mapa que tiene");
    let sede = s.w.users[ana.1 as usize].pos.map;
    assert_eq!((sede, s.w.num_maps(), s.w.sede_de(sede)), (860, 860, Some(gi)));
    assert_eq!(s.w.map_info(sede).unwrap().name, "Sede de Los Halcones");
    assert!(!s.w.map_info(sede).unwrap().pk, "nadie pelea adentro");
    s.cmd(beto.0, "CLAN SEDE");
    s.cmd(caro.0, "CLAN SEDE");
    assert_eq!(s.w.users[beto.1 as usize].pos.map, sede, "los del clan, juntos");
    assert_eq!(s.w.users[caro.1 as usize].pos.map, 861);
    assert_eq!(s.w.sede_de(861), Some(otro));
    // Adentro hay un Maestre, un banquero, un subastador, un sacerdote y dos que venden comida y bebida.
    let tipos: Vec<i32> = s.w.npcs.iter().filter(|n| n.flags.npc_active && n.pos.map == sede).map(|n| n.npc_type).collect();
    assert_eq!((tipos.len(), tipos.contains(&NPC_MAESTRE_CLANES), tipos.contains(&4)), (6, true, true));

    // Si se guarda ahí adentro, queda donde entró.
    let nombre = s.w.users[ana.1 as usize].name.clone();
    s.w.save_user(ana.1, &nombre, "", "");
    let guardado = vb6compat::ini::get_var(&s.w.paths.charfile("Ana"), "INIT", "Position");
    assert_eq!(guardado, format!("{}-{}-{}", puerta.map, puerta.x, puerta.y));
    // Se sale caminando por el portón del sur, o con el botón.
    s.w.warp_user_char(ana.1, sede, 49, 93, false).unwrap();
    s.w.do_tile_events(ana.1, sede, 49, 94);
    assert_eq!(s.w.users[ana.1 as usize].pos.map, puerta.map);
    s.cmd(caro.0, "CLAN SALIRSEDE");
    assert_eq!(s.w.users[caro.1 as usize].pos.map, puerta.map);
    // Al que echan, lo sacan.
    s.enviar(ana.0, &ClientPacket::GuildKickMember { user_name: "Beto".into() });
    assert_eq!(s.w.users[beto.1 as usize].pos.map, puerta.map);
    // Peleando no se entra.
    s.al_maestre(ana.1);
    s.w.marcar_combate(ana.1);
    assert!(s.cmd(ana.0, "CLAN SEDE").dice("Estás en combate"));
    s.pasar_ms(10_001);
    s.cmd(ana.0, "CLAN SEDE");
    assert_eq!((s.w.users[ana.1 as usize].pos.map, s.w.num_maps()), (sede, 861), "se reusa");
    s.w.world_save();
}

#[test]
fn apagado_o_con_el_cliente_viejo() {
    let mut s = Srv::nuevo("clanes_con_roles = false");
    let ana = s.pj(1, "Ana", true);
    assert!(s.cmd(ana.0, "CLAN ABRIR").dice("no está habilitad"));
    let o = s.enviar(ana.0, &ClientPacket::RequestGuildLeaderInfo);
    assert!(o.ventana().is_none());
    let mut s = Srv::nuevo(COMPAT);
    let viejo = s.pj(1, "Ana", false);
    let n = s.al_maestre(viejo.1);
    let p = s.w.npcs[n as usize].pos;
    assert!(s.enviar(viejo.0, &ClientPacket::DoubleClick { x: p.x as u8, y: p.y as u8 }).dice("con el cliente nuevo"));
}

/// D-647: `/CERRARCLAN` seguía siendo el del VB6: borraba el clan con el oro y la bóveda adentro y cortaba la conexión.
#[test]
fn cerrar_clan_no_pierde_los_bienes() {
    let mut s = Srv::nuevo(COMPAT);
    let ana = s.pj(1, "Ana", true);
    let gi = s.fundar(ana, "Los Halcones");
    s.w.bienes(gi).unwrap().oro = 5;
    let o = s.enviar(ana.0, &ClientPacket::CloseGuild);
    assert!(o.ventana().is_some() && s.w.sock_slots.contains_key(&ana.0), "{:?}", o.msgs);
    assert_eq!((s.w.users[ana.1 as usize].guild_index, s.w.guild_leader(gi).as_str(), s.w.bienes(gi).unwrap().oro), (gi, "Ana", 5));
    // El cliente viejo no tiene la ventana: valen las mismas reglas, y además tiene que estar solo.
    let viejo = s.pj(2, "Viejo", false);
    let gv = s.fundar(viejo, "Los Zorros");
    let beto = s.pj(3, "Beto", true);
    s.entra(viejo.0, beto, "Los Zorros");
    assert!(s.enviar(viejo.0, &ClientPacket::CloseGuild).dice("echar a todos los miembros"));
    s.enviar(viejo.0, &ClientPacket::GuildKickMember { user_name: "Beto".into() });
    s.w.bienes(gv).unwrap().oro = 5;
    assert!(s.enviar(viejo.0, &ClientPacket::CloseGuild).dice("Antes de disolver el clan"));
    assert_eq!(s.w.users[viejo.1 as usize].guild_index, gv);
    s.w.bienes(gv).unwrap().oro = 0;
    s.enviar(viejo.0, &ClientPacket::CloseGuild);
    assert!(s.w.users[viejo.1 as usize].guild_index == 0 && s.w.sock_slots.contains_key(&viejo.0));
    // El nombre de un clan disuelto no se vuelve a usar, y lo dice.
    let r = s.w.data.fundar_clan.clone().unwrap();
    s.enlistar(beto.1);
    let u = &mut s.w.users[beto.1 as usize];
    (u.stats.elv, u.stats.user_skills[16], u.stats.gld) = (r.nivel, r.liderazgo, r.oro);
    for (o, n) in r.objetos {
        s.dar(beto.1, o, n);
    }
    for (nombre, motivo) in [("Los Zorros", "fue de un clan que ya no existe"), ("Los Halcones", "Ya existe un clan")] {
        s.enviar(beto.0, &ClientPacket::GuildFundate { clan_type: ao_protocol::clan::FUNDAR_DE_MI_EJERCITO });
        let o = s.enviar(
            beto.0,
            &ClientPacket::CreateNewGuild { desc: "d".into(), guild_name: nombre.into(), site: String::new(), codex: "uno".into() },
        );
        assert!(o.dice(motivo), "{nombre}: {:?}", o.msgs);
        assert_eq!((s.w.users[beto.1 as usize].guild_index, s.oro(beto.1)), (0, r.oro));
    }
}

/// D-647: lo que no tiene precio (gemas, equipo de criaturas) cuenta de a uno para el tope diario; las flechas, de a cien.
#[test]
fn lo_que_no_tiene_precio_cuenta_de_a_uno() {
    const GEMA_LUNAR: i16 = 406;
    const FLECHA_INCENDIARIA: i16 = 1084;
    const INVISIBILIDAD: i16 = 1096;
    let mut s = Srv::nuevo(COMPAT);
    let ana = s.pj(1, "Ana", true);
    let beto = s.pj(2, "Beto", true);
    s.fundar(ana, "Los Halcones");
    s.entra(ana.0, beto, "Los Halcones");
    s.cmd(ana.0, "CLAN ROL 2 Beto");
    s.dias(3);
    s.al_maestre(ana.1);
    s.al_maestre(beto.1);
    s.dar(ana.1, GEMA_LUNAR, 5);
    s.dar(ana.1, FLECHA_INCENDIARIA, 50);
    s.dar(ana.1, INVISIBILIDAD, 50);
    for (o, n) in [(GEMA_LUNAR, 5), (FLECHA_INCENDIARIA, 50), (INVISIBILIDAD, 50)] {
        let slot = s.slot_de(ana.1, o);
        let r = s.cmd(ana.0, &format!("CLAN METER {slot} {n}"));
        assert_eq!(s.cuantos(ana.1, o), 0, "{:?}", r.msgs);
    }
    let r = s.cmd(beto.0, "CLAN SACAR 1 5");
    assert!(r.dice("Hoy podés sacar 3 objetos más"), "{:?}", r.msgs);
    assert_eq!(s.cuantos(beto.1, GEMA_LUNAR), 0);
    s.cmd(beto.0, "CLAN SACAR 3 50");
    s.cmd(beto.0, "CLAN SACAR 2 50");
    s.cmd(beto.0, "CLAN SACAR 1 1");
    assert_eq!((s.cuantos(beto.1, INVISIBILIDAD), s.cuantos(beto.1, FLECHA_INCENDIARIA), s.cuantos(beto.1, GEMA_LUNAR)), (50, 50, 1));
    assert!(s.cmd(beto.0, "CLAN SACAR 1 1").dice("Hoy ya no podés"));
}

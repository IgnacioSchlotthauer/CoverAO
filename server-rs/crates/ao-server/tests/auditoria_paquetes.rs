//! Auditoría 2, punto 32: cobertura de paquetes cliente→servidor.
//!
//! Para cada ID de `ClientPacketID` (0..247) se arma el paquete "mínimo" (todos los campos en
//! 0 / strings vacíos), se lo manda a un personaje recién creado (como usuario común y como
//! Dios) y se registra si el servidor cerró la conexión y si respondió algo. Los cierres
//! esperados son los mismos que hace el VB6 con esos datos (cada uno está justificado en
//! `docs-migracion/AUDITORIA-2.md`); cualquier otro cierre es un error del port.
//!
//! Además se verifica la numeración del `Hunter AO.exe` (D-064): con `cliente_sin_hogar` cada
//! ID ≥ 74 que manda el exe se decodifica como el paquete del fuente con ID + 1.

use std::collections::BTreeMap;
use std::path::PathBuf;

use ao_data::consts::player_type;
use ao_game::world::{NetCmd, World};
use ao_protocol::{ByteQueue, ClientPacket, Reader, ServerPacket};
use ao_server::config::Config;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Servidor")
}

fn bytes_of(p: &ClientPacket) -> Vec<u8> {
    let mut q = ByteQueue::with_capacity(usize::MAX);
    p.encode(&mut q).unwrap();
    q.as_slice().to_vec()
}

/// Paquete con todos los campos en cero (strings vacíos).
fn paquete_minimo(id: u8) -> Option<ClientPacket> {
    let ceros = [0u8; 64];
    let mut r = Reader::new(&ceros);
    ClientPacket::decode_body(id, &mut r).ok().flatten()
}

struct Srv {
    w: World,
    next_conn: i32,
    abiertas: Vec<i32>,
    save: PathBuf,
}

impl Drop for Srv {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.save);
    }
}

impl Srv {
    fn nuevo(tag: &str, sin_hogar: bool) -> Srv {
        let save =
            std::env::temp_dir().join(format!("coverao-audit-paq-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&save);
        let toml = format!(
            "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n[compat]\nlimite_conexiones_ip = false\ncliente_sin_hogar = {sin_hogar}\n",
            data_dir(),
            save
        );
        let cfg = Config::from_toml(&toml).unwrap();
        Srv {
            w: ao_server::build_world(&cfg).unwrap(),
            next_conn: 1,
            abiertas: Vec::new(),
            save,
        }
    }

    /// Procesa la salida; devuelve los paquetes mandados a `conn`.
    fn drain(&mut self, conn: i32) -> Vec<ServerPacket> {
        let mut out = Vec::new();
        for c in self.w.take_outbox() {
            match c {
                NetCmd::Send(k, b) if k == conn => {
                    let mut r = Reader::new(&b);
                    while let Ok(Some(p)) = ServerPacket::decode(&mut r) {
                        out.push(p);
                    }
                }
                NetCmd::Close(k) => {
                    self.abiertas.retain(|&x| x != k);
                    self.w.closed(k);
                }
                _ => {}
            }
        }
        out
    }

    fn conectar(&mut self) -> i32 {
        let conn = self.next_conn;
        self.next_conn += 1;
        let ip = format!("10.1.{}.{}", (conn >> 8) & 255, conn & 255);
        self.w.accept(conn, &ip);
        self.abiertas.push(conn);
        self.drain(conn);
        conn
    }

    fn enviar(&mut self, conn: i32, p: &ClientPacket) -> Vec<ServerPacket> {
        self.enviar_bytes(conn, &bytes_of(p))
    }

    fn enviar_bytes(&mut self, conn: i32, b: &[u8]) -> Vec<ServerPacket> {
        self.w.data(conn, b);
        self.drain(conn)
    }

    /// Cuenta + personaje nuevo por protocolo, alejado del punto de entrada.
    fn pj(&mut self, n: u32, dios: bool) -> (i32, i16) {
        let cuenta = format!("audcta{n}");
        let c = self.conectar();
        self.enviar(
            c,
            &ClientPacket::CreateNewAccount {
                user_name: cuenta.clone(),
                user_password: "clave".into(),
                user_email: format!("{cuenta}@example.com"),
                user_answer: "r".into(),
                user_question: 1,
            },
        );
        let c = self.conectar();
        self.enviar(
            c,
            &ClientPacket::ConnectAccount {
                user_name: cuenta.clone(),
                user_password: "clave".into(),
            },
        );
        let mut nombre = String::from("Audit");
        let mut k = n;
        loop {
            nombre.push((b'a' + (k % 26) as u8) as char);
            k /= 26;
            if k == 0 {
                break;
            }
        }
        self.enviar(
            c,
            &ClientPacket::LoginNewChar {
                user_name: nombre,
                account: cuenta,
                race: 1,
                gender: 1,
                class: 1,
                skills: [0u8; 27],
                homeland: 1,
                fuerza: 18,
                agilidad: 18,
                // D-079: 6..18 y suma <= 70 (reparto de 40 puntos desde 6).
                carisma: 6,
                constitucion: 10,
                inteligencia: 18,
                cabeza: 1,
            },
        );
        assert!(self.abiertas.contains(&c), "no se pudo crear el PJ {n}");
        let ui = self.w.sock_slots[&c];
        // Lejos del punto de entrada (un login encima expulsa al que estaba).
        let p = self.w.users[ui as usize].pos;
        'buscar: for dy in 0..12i16 {
            for dx in 0..12i16 {
                let (x, y) = (p.x - 6 + dx + (n as i16 % 5), p.y - 6 + dy);
                if (x, y) != (p.x, p.y)
                    && self.w.legal_pos(p.map, x, y, false, true).unwrap_or(false)
                {
                    let _ = self.w.warp_user_char(ui, p.map, x, y, false);
                    break 'buscar;
                }
            }
        }
        if dios {
            self.w.users[ui as usize].flags.privilegios = player_type::DIOS;
        }
        self.drain(c);
        (c, ui)
    }
}

/// IDs que el VB6 también corta con el paquete mínimo, y por qué (ver AUDITORIA-2.md).
fn cierre_esperado(id: u8, dios: bool) -> Option<&'static str> {
    match (id, dios) {
        // HandleIncomingData: un paquete de login con el usuario ya logueado ⇒ CloseSocket.
        (0..=3, _) => Some("login con usuario ya logueado (Protocol.bas:507)"),
        // CharIndexToUserIndex(0) = INVALID_INDEX y `UserList(0).flags.Privilegios` ⇒ error 9.
        (5, _) => Some("Whisper a CharIndex 0: UserList(0) (Protocol.bas:1522)"),
        // `DestUsu > 0 And UserList(DestUsu)...` sin comercio ⇒ UserList(0), error 9. Con
        // `[compat] ignorar_fin_comercio_sin_comercio` (D-087, por defecto) ya no cierra.
        (16, _) => Some("UserCommerceEnd sin comercio: UserList(0) (Protocol.bas:1929, A2-01)"),
        // AceptarComercioUsu sin comercio (R-045).
        (18, _) => Some("UserCommerceOk sin comercio: R-045"),
        // UseInvItem(UserIndex, 0): `.Invent.Object(0)` ⇒ error 9 (InvUsuario.bas:920).
        (26, _) => Some("UseItem slot 0: Invent.Object(0) (InvUsuario.bas:920)"),
        // /TELEPLOC sin target: WarpUserChar al mapa 0 ⇒ error 9.
        (123, true) => Some("/TELEPLOC sin target: mapa 0 (Protocol.bas HandleWarpMeToTarget)"),
        // /ZMOTD vacío: ReDim MOTD(1 To 0) ⇒ error 9 (R-098).
        (201, true) => Some("/ZMOTD vacío: R-098"),
        // /ACC y /RACC 0: OpenNPC(0) ⇒ error.
        (203 | 204, true) => Some("/ACC 0: OpenNPC(0)"),
        // /APAGAR: cierra todas las conexiones (D-052).
        (207, true) => Some("/APAGAR cierra todo (D-052)"),
        _ => None,
    }
}

/// Nombre de la variante de un paquete del servidor (`ConsoleMsg`, `ChatOverHead`, ...).
fn nombre(p: &ServerPacket) -> String {
    let d = format!("{p:?}");
    d.split(|c: char| !c.is_alphanumeric())
        .next()
        .unwrap_or("")
        .to_string()
}

#[test]
fn cada_paquete_tiene_handler_y_no_corta() {
    let mut s = Srv::nuevo("cobertura", false);
    let mut n = 0u32;
    // (id, dios) → resultado: "CIERRA" o la lista de paquetes de respuesta.
    let mut res: BTreeMap<(u8, bool), String> = BTreeMap::new();
    let mut inesperados = Vec::new();
    for dios in [false, true] {
        for id in 0u8..=247 {
            let Some(p) = paquete_minimo(id) else {
                panic!("el ID {id} no decodifica con campos en cero");
            };
            assert_eq!(p.id(), id);
            n += 1;
            let (c, _ui) = s.pj(n, dios);
            let resp = s.enviar(c, &p);
            let cerro = !s.abiertas.contains(&c);
            let r = if cerro {
                if cierre_esperado(id, dios).is_none() {
                    inesperados.push((id, ClientPacket::name_of(id), dios));
                }
                "CIERRA".to_string()
            } else {
                let mut v: Vec<String> = resp.iter().map(nombre).collect();
                v.dedup();
                if v.is_empty() {
                    "-".to_string()
                } else {
                    v.join(",")
                }
            };
            res.insert((id, dios), r);
            if !cerro {
                s.w.close_socket(s.w.sock_slots[&c], true);
                s.drain(c);
            }
            // Un GM pudo haber restringido el servidor (`/RESTRINGIR`).
            s.w.data.server_ini.server_solo_gms = 0;
        }
    }
    if std::env::var("AUDIT_TABLA").is_ok() {
        for id in 0u8..=247 {
            eprintln!(
                "| {id} | {} | {} | {} |",
                ClientPacket::name_of(id).unwrap_or("?"),
                res[&(id, false)],
                res[&(id, true)]
            );
        }
    }
    assert!(
        inesperados.is_empty(),
        "cierres inesperados: {inesperados:?}"
    );
}

/// D-064: con `cliente_sin_hogar` el ID `k` ≥ 74 que manda el exe se lee como el `k + 1` del
/// fuente, con el mismo cuerpo; los IDs < 74 no cambian y `/HOGAR` (74) no es alcanzable.
#[test]
fn numeracion_del_exe_sin_hogar() {
    use ao_protocol::{decode_client_compat, Decoded};
    for raw in 0u8..=246 {
        let fuente = if raw >= 74 { raw + 1 } else { raw };
        let p = paquete_minimo(fuente).expect("paquete del fuente");
        let mut b = bytes_of(&p);
        b[0] = raw;
        match decode_client_compat(&b, true) {
            Decoded::Packet(q, len) => {
                assert_eq!(q.id(), fuente, "raw {raw}");
                assert_eq!(len, b.len(), "raw {raw} consume todo el paquete");
            }
            otro => panic!("raw {raw}: {otro:?}"),
        }
    }
    // El exe no tiene un ID 247 (su enum termina en 246 = Beta del fuente).
    assert!(matches!(
        decode_client_compat(&[247], true),
        Decoded::Unknown(247)
    ));
}

/// D-064 + R-007: `IdleCount` se resetea según el ID del enum del servidor. Con el exe, el
/// 244 es `Death` (245) y no lo resetea; el 243 (`Duelo` = 244) sí.
#[test]
fn idle_count_con_numeracion_del_exe() {
    let mut s = Srv::nuevo("idle", true);
    let (c, ui) = s.pj(1, false);
    for (raw, resetea) in [(243u8, true), (244u8, false), (245u8, false)] {
        s.w.users[ui as usize].counters.idle_count = 7;
        let p = paquete_minimo(raw + 1).unwrap();
        let mut b = bytes_of(&p);
        b[0] = raw;
        s.enviar_bytes(c, &b);
        assert!(s.abiertas.contains(&c), "raw {raw}");
        let idle = s.w.users[ui as usize].counters.idle_count;
        assert_eq!(idle == 0, resetea, "raw {raw}: idle {idle}");
    }
}

/// D-416: `/MOD <nick> ORO` acepta hasta MAXORO (90 millones); el VB6 cortaba en 5 millones.
#[test]
fn mod_oro_hasta_maxoro() {
    let mut s = Srv::nuevo("modoro", false);
    let (c, ui) = s.pj(1, true);
    let nick = s.w.users[ui as usize].name.clone();
    let mut modo = |s: &mut Srv, v: &str| {
        s.enviar(c, &ClientPacket::EditChar { user_name: nick.clone(), opcion: 1, arg1: v.into(), arg2: String::new() });
        s.w.users[ui as usize].stats.gld
    };
    assert_eq!(modo(&mut s, "30000000"), 30_000_000);
    assert_eq!(modo(&mut s, "90000000"), 90_000_000);
    // Más que MAXORO, no.
    assert_eq!(modo(&mut s, "90000001"), 90_000_000);
}

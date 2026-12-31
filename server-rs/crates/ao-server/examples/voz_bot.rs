//! Un jugador de mentira que habla por el chat de voz, para probar el cliente con alguien al lado:
//!
//!     cargo run --example voz_bot -- 127.0.0.1:7666 cuenta clave Personaje voz.raw [segundos [modo [texto...]]]
//!
//! `voz.raw`: 16 bits, mono, 48 kHz, sin cabecera; se repite. Crea la cuenta y el personaje si no
//! existen. Habla 4 segundos y calla 2, y muestra a quiénes oye. `modo`: 0 susurrar, 1 hablar (si no se
//! dice), 2 gritar, 3 al clan, 4 al grupo. Cada `texto` se escribe una vez, uno cada 4 segundos: por
//! el canal del clan (`c:hola`), del grupo (`g:`) o de la facción (`f:`).

use ao_protocol::voz::modo;
use ao_protocol::{decode_server, ByteQueue, ClientPacket, DecodedServer, PaqueteExtra, PaqueteExtraCliente, ServerPacket};
use ao_voz::dispositivo::simulado::Simulado;
use ao_voz::{Motor, Orden};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::Arc;
use std::time::{Duration, Instant};

fn bytes(p: &ClientPacket) -> Vec<u8> {
    let mut q = ByteQueue::with_capacity(usize::MAX);
    p.encode(&mut q).expect("paquete");
    q.as_slice().to_vec()
}

/// Lee durante `t` y pasa cada paquete a `f`; termina antes si `f` devuelve `true` o si el servidor
/// corta.
fn leer(s: &mut TcpStream, b: &mut Vec<u8>, t: Duration, mut f: impl FnMut(DecodedServer) -> bool) {
    s.set_read_timeout(Some(Duration::from_millis(50))).expect("socket");
    let fin = Instant::now() + t;
    let mut x = [0u8; 8192];
    while Instant::now() < fin {
        match s.read(&mut x) {
            Ok(0) => return,
            Ok(n) => b.extend_from_slice(&x[..n]),
            Err(_) => {}
        }
        loop {
            let (p, n) = match decode_server(b) {
                DecodedServer::Packet(p, n) => (DecodedServer::Packet(p, 0), n),
                DecodedServer::Extra(p, n) => (DecodedServer::Extra(p, 0), n),
                _ => break,
            };
            b.drain(..n);
            if f(p) {
                return;
            }
        }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let [dir, cuenta, clave, nombre, archivo, resto @ ..] = &a[..] else {
        eprintln!("uso: voz_bot IP:PUERTO CUENTA CLAVE PERSONAJE voz.raw [segundos [modo [texto...]]]");
        std::process::exit(2);
    };
    let dir: SocketAddr = dir.parse().expect("dirección IP:PUERTO");
    let segundos: u64 = resto.first().and_then(|s| s.parse().ok()).unwrap_or(60);
    let modo: u8 = resto.get(1).and_then(|s| s.parse().ok()).unwrap_or(modo::HABLAR);
    let mut textos = resto.iter().skip(2);
    let mut sigue = 4.0;
    let pcm = std::fs::read(archivo).expect("archivo de voz");
    let mic: Vec<f32> =
        pcm.chunks_exact(2).map(|c| f32::from(i16::from_le_bytes([c[0], c[1]])) / 32_768.0).collect();

    let mut s = TcpStream::connect(dir).expect("conectar");
    let crear = ClientPacket::CreateNewAccount {
        user_name: cuenta.clone(),
        user_password: clave.clone(),
        user_email: format!("{cuenta}@example.com"),
        user_answer: "r".into(),
        user_question: 1,
    };
    s.write_all(&bytes(&crear)).expect("cuenta");
    leer(&mut s, &mut Vec::new(), Duration::from_secs(1), |_| false);

    let mut voz = None;
    // Primero como personaje existente; si no entra, se crea.
    for nuevo in [false, true] {
        let mut b = Vec::new();
        s = TcpStream::connect(dir).expect("conectar");
        s.write_all(&ao_protocol::hola_cliente_nuevo()).expect("hola");
        let entrar = ClientPacket::ConnectAccount { user_name: cuenta.clone(), user_password: clave.clone() };
        s.write_all(&bytes(&entrar)).expect("entrar");
        leer(&mut s, &mut b, Duration::from_secs(5), |p| matches!(p, DecodedServer::Packet(ServerPacket::ShowAccount, _)));
        let p = if nuevo {
            ClientPacket::LoginNewChar {
                user_name: nombre.clone(),
                account: cuenta.clone(),
                race: 1,
                gender: 1,
                class: 3,
                skills: [0; 27],
                homeland: 1,
                fuerza: 18,
                agilidad: 18,
                carisma: 6,
                constitucion: 10,
                inteligencia: 18,
                cabeza: 1,
            }
        } else {
            ClientPacket::LoginExistingChar { user_name: nombre.clone(), cuenta: cuenta.clone() }
        };
        s.write_all(&bytes(&p)).expect("personaje");
        let (mut mapa, mut x0, mut y0) = (0, 0, 0);
        leer(&mut s, &mut b, Duration::from_secs(3), |p| {
            match p {
                DecodedServer::Packet(ServerPacket::ChangeMap { map, .. }, _) => mapa = map,
                DecodedServer::Packet(ServerPacket::CharacterCreate { name, x, y, .. }, _) if name.starts_with(nombre.as_str()) => {
                    (x0, y0) = (x, y);
                }
                DecodedServer::Packet(ServerPacket::ErrorMsg { message }, _) => eprintln!("servidor: {message}"),
                DecodedServer::Extra(PaqueteExtra::Voz { puerto, token, alcances }, _) => voz = Some((puerto, token, alcances)),
                _ => {}
            }
            false
        });
        if voz.is_some() {
            println!("{nombre} en el mapa {mapa}, {x0} {y0}");
            break;
        }
    }
    let (puerto, token, alcances) = voz.expect("el servidor no tiene voz o el personaje no entró");
    let sim = Simulado { mic: Arc::new(mic), ..Default::default() };
    let m = Motor::nuevo(move || Box::new(sim)).expect("motor");
    m.mandar(Orden::Conectar { servidor: SocketAddr::new(dir.ip(), puerto), token, alcances });
    let t0 = Instant::now();
    let (mut hablo, mut vio) = (false, String::new());
    while t0.elapsed() < Duration::from_secs(segundos) {
        leer(&mut s, &mut Vec::new(), Duration::from_millis(100), |_| false);
        s.set_nonblocking(true).expect("socket");
        if matches!(s.peek(&mut [0]), Ok(0)) {
            println!("El servidor cortó.");
            return;
        }
        s.set_nonblocking(false).expect("socket");
        let toca = t0.elapsed().as_secs() % 6 < 4;
        if toca != hablo {
            hablo = toca;
            m.mandar(Orden::Hablar(toca.then_some(modo)));
        }
        if t0.elapsed().as_secs_f32() > sigue {
            sigue += 4.0;
            if let Some((canal, t)) = textos.next().and_then(|t| t.split_once(':')) {
                let b = match canal {
                    "c" => bytes(&ClientPacket::GuildMessage { chat: t.into() }),
                    "g" => bytes(&ClientPacket::PartyMessage { chat: t.into() }),
                    _ => PaqueteExtraCliente::Comando { texto: format!("FMSG {t}") }.bytes(),
                };
                s.write_all(&b).expect("texto");
            }
        }
        let e = m.estado();
        let v = format!("conectado {} oye {:?} {}", e.conectado, e.hablan, e.error_microfono);
        if v != vio {
            println!("{:5.1} s: {v}", t0.elapsed().as_secs_f32());
            vio = v;
        }
    }
}

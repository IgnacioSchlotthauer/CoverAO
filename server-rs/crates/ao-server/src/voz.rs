//! D-531: reparto del chat de voz. Un socket UDP en el mismo número de puerto del juego recibe lo
//! que dice cada uno y se lo reenvía, sin tocar el audio, a los que están cerca. Corre en su propia
//! tarea: del loop de juego sólo lee una [`Foto`] de dónde está cada uno, y le avisa quién habló.
//!
//! Nada de lo que llega se contesta si no trae la clave de una sesión en juego, y no se le manda audio a
//! una dirección que no demostró que recibe ([`Reparto::prueba`]), así que no sirve para rebotar tráfico
//! contra otro.

use ao_game::voz::Persona;
use ao_protocol::voz::{modo::es_canal, Alcances, DelCliente, DelServidor, CUADROS_POR_SEGUNDO, MAX_DATAGRAMA};
use std::collections::HashMap;
use std::hash::{BuildHasher, RandomState};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::UdpSocket;
use tokio::sync::{mpsc, watch};

/// Dónde está cada uno, según el loop de juego.
#[derive(Debug, Default)]
pub struct Foto {
    pub personas: Vec<Persona>,
    por_token: HashMap<u64, usize>,
}

impl Foto {
    pub fn nueva(personas: Vec<Persona>) -> Self {
        let por_token = personas.iter().enumerate().map(|(i, p)| (p.token, i)).collect();
        Self { personas, por_token }
    }
    fn de(&self, token: u64) -> Option<&Persona> {
        self.por_token.get(&token).map(|i| &self.personas[*i])
    }
}

/// La punta del loop de juego.
pub struct Enlace {
    foto: watch::Sender<Arc<Foto>>,
    hablo: mpsc::Receiver<u64>,
}

impl Enlace {
    /// Una vez por vuelta del timer de juego.
    pub fn vuelta(&mut self, world: &mut ao_game::world::World) {
        while let Ok(t) = self.hablo.try_recv() {
            world.voz_hablo(t);
        }
        self.foto.send_replace(Arc::new(Foto::nueva(world.voz_foto())));
    }
}

/// Alguien deja de contar como que habla después de esto (ms).
const CALLADO: u64 = 400;
/// Sin noticias del cliente, se olvida su dirección (ms).
const OLVIDAR: u64 = 60_000;
/// Cuadros que se pueden mandar de golpe (la red a veces los junta).
const RAFAGA: f32 = 20.0;

struct Canal {
    dir: SocketAddr,
    escucha: bool,
    canales: bool,
    visto: u64,
    /// Cuadros que todavía puede mandar.
    cupo: f32,
    cupo_t: u64,
    /// Último aviso al juego de que habló.
    avisado: Option<u64>,
    /// A quiénes está oyendo: clave, cuándo fue el último cuadro y distancia al cuadrado.
    oye: Vec<(u64, u64, i32)>,
}

pub struct Reparto {
    alcances: Alcances,
    max_voces: usize,
    canales: HashMap<u64, Canal>,
    limpieza: u64,
    /// Al azar en cada arranque.
    secreto: RandomState,
}

impl Reparto {
    pub fn nuevo(alcances: Alcances, max_voces: u8) -> Self {
        Self { alcances, max_voces: max_voces.max(1) as usize, canales: HashMap::new(), limpieza: 0, secreto: RandomState::new() }
    }

    /// Lo que tiene que devolver quien diga estar en `de`: en UDP el remitente se puede falsear, pero
    /// el que falsea no ve la respuesta.
    fn prueba(&self, de: SocketAddr) -> u32 {
        self.secreto.hash_one(de) as u32
    }

    /// Atiende un datagrama que llegó a los `ahora` ms. `manda(dirección, datagrama)` envía.
    /// Devuelve la clave de quien empezó a hablar (o sigue, una vez por segundo).
    pub fn recibir(
        &mut self,
        ahora: u64,
        de: SocketAddr,
        b: &[u8],
        foto: &Foto,
        mut manda: impl FnMut(SocketAddr, &[u8]),
    ) -> Option<u64> {
        if ahora >= self.limpieza {
            self.limpieza = ahora + 5_000;
            self.canales.retain(|t, c| ahora < c.visto + OLVIDAR && foto.de(*t).is_some());
        }
        match DelCliente::leer(b)? {
            DelCliente::Hola { token, eco, escucha, canales, prueba } => {
                foto.de(token)?;
                let buena = self.prueba(de);
                manda(de, &DelServidor::Listo { eco, prueba: buena }.escribir());
                if prueba != buena {
                    return None;
                }
                let c = self.canales.entry(token).or_insert_with(|| Canal {
                    dir: de,
                    escucha,
                    canales,
                    visto: ahora,
                    cupo: RAFAGA,
                    cupo_t: ahora,
                    avisado: None,
                    oye: Vec::new(),
                });
                (c.dir, c.escucha, c.canales, c.visto) = (de, escucha, canales, ahora);
                None
            }
            DelCliente::Chau { token } => {
                if self.canales.get(&token).is_some_and(|c| c.dir == de) {
                    self.canales.remove(&token);
                }
                None
            }
            DelCliente::Voz { token, cuadro } => {
                let yo = foto.de(token)?;
                let c = self.canales.get_mut(&token).filter(|c| c.dir == de)?;
                c.visto = ahora;
                // Un poco más de lo que manda el cliente: el reloj de cada placa de sonido difiere.
                let por_ms = CUADROS_POR_SEGUNDO as f32 * 1.1 / 1000.0;
                c.cupo = (c.cupo + (ahora - c.cupo_t) as f32 * por_ms).min(RAFAGA);
                c.cupo_t = ahora;
                if c.cupo < 1.0 {
                    return None;
                }
                c.cupo -= 1.0;
                if yo.mudo {
                    return None;
                }
                if es_canal(cuadro.modo) {
                    // D-534: por un canal no se entera nadie de afuera, así que tampoco descubre.
                    for p in foto.personas.iter().filter(|p| p.comparte_canal(yo, cuadro.modo)) {
                        let Some(o) = self.canales.get_mut(&p.token).filter(|o| o.canales) else { continue };
                        // Los suyos van antes que los que están cerca.
                        if o.anotar(token, ahora, -1, self.max_voces) {
                            manda(o.dir, &DelServidor::Canal { char_index: yo.char_index, nombre: &yo.nombre, cuadro }.escribir());
                        }
                    }
                    return None;
                }
                let aviso = c.avisado.map_or(true, |t| ahora >= t + 1_000);
                if aviso {
                    c.avisado = Some(ahora);
                }
                let r = i32::from(self.alcances[cuadro.modo as usize]);
                for p in foto.personas.iter().filter(|p| p.puede_oir(yo)) {
                    let (dx, dy) = (i32::from(yo.x) - i32::from(p.x), i32::from(yo.y) - i32::from(p.y));
                    let d2 = dx * dx + dy * dy;
                    // r² + r: el círculo de radio r + 1/2, en enteros.
                    if d2 > r * r + r {
                        continue;
                    }
                    let Some(o) = self.canales.get_mut(&p.token).filter(|o| o.escucha) else { continue };
                    if !o.anotar(token, ahora, d2, self.max_voces) {
                        continue;
                    }
                    let v = DelServidor::Voz {
                        char_index: yo.char_index,
                        dx: dx as i8,
                        dy: dy as i8,
                        cuadro,
                    };
                    manda(o.dir, &v.escribir());
                }
                aviso.then_some(token)
            }
        }
    }
}

impl Canal {
    /// ¿Entra esta voz entre las que oye? Si ya hay `max`, entra sólo si está más cerca que alguna.
    fn anotar(&mut self, quien: u64, ahora: u64, d2: i32, max: usize) -> bool {
        self.oye.retain(|o| o.0 != quien && ahora < o.1 + CALLADO);
        if self.oye.len() >= max {
            let (i, lejos) = self.oye.iter().enumerate().map(|(i, o)| (i, o.2)).max_by_key(|x| x.1).expect("hay");
            if lejos <= d2 {
                return false;
            }
            self.oye.swap_remove(i);
        }
        self.oye.push((quien, ahora, d2));
        true
    }
}

/// Pone a andar el reparto sobre un socket ya abierto.
pub fn arrancar(socket: UdpSocket, alcances: Alcances, max_voces: u8) -> (Enlace, tokio::task::JoinHandle<()>) {
    let (foto_tx, foto) = watch::channel(Arc::new(Foto::default()));
    // Si el juego se atrasa, los avisos de más se pierden sin consecuencias.
    let (hablo_tx, hablo) = mpsc::channel(256);
    let tarea = tokio::spawn(async move {
        let t0 = std::time::Instant::now();
        let mut r = Reparto::nuevo(alcances, max_voces);
        let mut b = [0u8; MAX_DATAGRAMA + 1];
        loop {
            let (n, de) = match socket.recv_from(&mut b).await {
                Ok(x) => x,
                Err(e) => {
                    // Un cliente que se fue (ICMP). No es un problema, pero que no gire en vacío.
                    tracing::debug!("voz: {e}");
                    tokio::task::yield_now().await;
                    continue;
                }
            };
            let foto = foto.borrow().clone();
            let ahora = t0.elapsed().as_millis() as u64;
            let hablo = r.recibir(ahora, de, &b[..n], &foto, |a, d| {
                // Con el buffer lleno se pierde un cuadro: mejor que atrasar a los demás.
                let _ = socket.try_send_to(d, a);
            });
            if let Some(t) = hablo {
                let _ = hablo_tx.try_send(t);
            }
        }
    });
    (Enlace { foto: foto_tx, hablo }, tarea)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ao_protocol::voz::{modo, Cuadro, ALCANCES};

    fn p(token: u64, x: i16, y: i16) -> Persona {
        Persona {
            token,
            char_index: token as i16 * 10,
            mapa: 1,
            x,
            y,
            muerto: false,
            mudo: false,
            equipo: None,
            callados: vec![],
            clan: 0,
            grupo: 0,
            nombre: format!("P{token}"),
        }
    }
    fn dir(n: u64) -> SocketAddr {
        ([10, 0, 0, n as u8], 5000).into()
    }
    /// Todos conectados y escuchando.
    fn listo(personas: Vec<Persona>) -> (Reparto, Foto) {
        let mut r = Reparto::nuevo(ALCANCES, 6);
        let foto = Foto::nueva(personas);
        for q in &foto.personas {
            let mut n = 0;
            // La primera vez se entera de la prueba; la segunda la devuelve.
            let mut prueba = 0;
            for _ in 0..2 {
                assert!(!r.canales.contains_key(&q.token));
                let h = DelCliente::Hola { token: q.token, eco: 5, escucha: true, canales: true, prueba }.escribir();
                r.recibir(0, dir(q.token), &h, &foto, |a, d| {
                    let Some(DelServidor::Listo { eco: 5, prueba: p }) = DelServidor::leer(d) else { panic!() };
                    assert_eq!(a, dir(q.token));
                    assert!(d.len() <= h.len(), "no agranda lo que le mandan");
                    prueba = p;
                    n += 1;
                });
            }
            assert_eq!(n, 2);
            assert!(r.canales.contains_key(&q.token));
        }
        (r, foto)
    }
    /// Quiénes oyen a `quien`, con dx y dy.
    fn oyen(r: &mut Reparto, foto: &Foto, ahora: u64, quien: u64, modo: u8) -> Vec<(u64, i8, i8)> {
        let c = Cuadro { sec: 1, modo, fin: false, audio: &[1, 2, 3] };
        let mut v = vec![];
        r.recibir(ahora, dir(quien), &DelCliente::Voz { token: quien, cuadro: c }.escribir(), foto, |a, d| {
            let Some(DelServidor::Voz { char_index, dx, dy, cuadro }) = DelServidor::leer(d) else { panic!() };
            assert_eq!((char_index, cuadro), (quien as i16 * 10, c));
            let SocketAddr::V4(a) = a else { panic!() };
            v.push((u64::from(a.ip().octets()[3]), dx, dy));
        });
        v.sort();
        v
    }

    #[test]
    fn cada_modo_llega_hasta_su_alcance() {
        let (mut r, f) = listo(vec![p(1, 50, 50), p(2, 53, 50), p(3, 50, 42), p(4, 38, 50), p(5, 50, 63), {
            Persona { mapa: 2, ..p(6, 50, 50) }
        }]);
        assert_eq!(oyen(&mut r, &f, 0, 1, modo::SUSURRAR), [(2, -3, 0)]);
        assert_eq!(oyen(&mut r, &f, 0, 1, modo::HABLAR), [(2, -3, 0), (3, 0, 8)]);
        assert_eq!(oyen(&mut r, &f, 0, 1, modo::GRITAR), [(2, -3, 0), (3, 0, 8), (4, 12, 0)]);
    }

    #[test]
    fn muertos_equipos_callados_y_sancionados() {
        let (mut r, f) = listo(vec![
            p(1, 50, 50),
            Persona { muerto: true, ..p(2, 50, 50) },
            Persona { muerto: true, ..p(3, 50, 50) },
            Persona { callados: vec![1], ..p(4, 50, 50) },
            Persona { mudo: true, ..p(5, 50, 50) },
        ]);
        let quienes = |v: Vec<(u64, i8, i8)>| v.iter().map(|x| x.0).collect::<Vec<_>>();
        // El muerto oye a los vivos; a él sólo lo oyen los muertos.
        assert_eq!(quienes(oyen(&mut r, &f, 0, 1, 1)), [2, 3, 5]);
        assert_eq!(quienes(oyen(&mut r, &f, 0, 2, 1)), [3]);
        assert_eq!(quienes(oyen(&mut r, &f, 0, 5, 1)), [] as [u64; 0]);

        let eq = |t, e| Persona { equipo: Some((7, e)), ..p(t, 50, 50) };
        let (mut r, f) = listo(vec![eq(1, 0), eq(2, 0), eq(3, 1)]);
        assert_eq!(quienes(oyen(&mut r, &f, 0, 1, 1)), [2]);
    }

    #[test]
    fn los_canales_llegan_a_los_suyos_esten_donde_esten() {
        let de = |t, clan, grupo| Persona { clan, grupo, ..p(t, 50, 50) };
        let (mut r, f) = listo(vec![
            de(1, 7, 3),
            Persona { mapa: 200, muerto: true, ..de(2, 7, 0) },
            de(3, 8, 3),
            de(4, 0, 0),
            Persona { callados: vec![1], ..de(5, 7, 3) },
            de(6, 0, 0),
        ]);
        let mut decir = |quien: u64, modo| {
            let c = Cuadro { sec: 1, modo, fin: false, audio: &[7] };
            let mut v = Vec::new();
            let aviso = r.recibir(0, dir(quien), &DelCliente::Voz { token: quien, cuadro: c }.escribir(), &f, |a, d| {
                let Some(DelServidor::Canal { char_index, nombre, cuadro }) = DelServidor::leer(d) else { panic!() };
                assert_eq!((char_index, nombre, cuadro), (quien as i16 * 10, format!("P{quien}").as_str(), c));
                let SocketAddr::V4(a) = a else { panic!() };
                v.push(a.ip().octets()[3]);
            });
            // Por un canal no se descubre al oculto.
            assert_eq!(aviso, None);
            v.sort();
            v
        };
        assert_eq!(decir(1, modo::CLAN), [2], "ni otro clan ni el que lo calló");
        assert_eq!(decir(1, modo::GRUPO), [3]);
        assert_eq!(decir(2, modo::CLAN), [1, 5]);
        // Sin clan ni grupo no lo oye nadie, tampoco los otros que no tienen.
        assert!(decir(4, modo::CLAN).is_empty() && decir(4, modo::GRUPO).is_empty());
        // El que apagó los canales sigue oyendo a los de cerca.
        let h = DelCliente::Hola { token: 2, eco: 1, escucha: true, canales: false, prueba: r.prueba(dir(2)) };
        r.recibir(0, dir(2), &h.escribir(), &f, |_, _| {});
        let c = Cuadro { sec: 1, modo: modo::CLAN, fin: false, audio: &[7] };
        r.recibir(0, dir(1), &DelCliente::Voz { token: 1, cuadro: c }.escribir(), &f, |_, _| panic!("lo apagó"));
    }

    #[test]
    fn sin_clave_o_desde_otro_lado_no_pasa_nada() {
        let (mut r, f) = listo(vec![p(1, 50, 50), p(2, 50, 50)]);
        let nada = |_: SocketAddr, _: &[u8]| panic!("no tenía que mandar nada");
        let c = Cuadro { sec: 1, modo: 1, fin: false, audio: &[1] };
        assert_eq!(r.recibir(0, dir(9), &DelCliente::Hola { token: 99, eco: 1, escucha: true, canales: true, prueba: 0 }.escribir(), &f, nada), None);
        assert_eq!(r.recibir(0, dir(9), &DelCliente::Voz { token: 1, cuadro: c }.escribir(), &f, nada), None);
        assert_eq!(r.recibir(0, dir(9), &DelCliente::Chau { token: 1 }.escribir(), &f, nada), None);
        assert_eq!(r.recibir(0, dir(9), &[0xC2; 300], &f, nada), None);
        assert_eq!(r.recibir(0, dir(9), &[], &f, nada), None);
        // Con la clave buena pero diciendo estar en otro lado: la voz no se desvía para ahí.
        let h = DelCliente::Hola { token: 2, eco: 1, escucha: true, canales: true, prueba: r.prueba(dir(2)) }.escribir();
        r.recibir(0, dir(9), &h, &f, |_, _| {});
        assert_eq!(oyen(&mut r, &f, 0, 1, 1), [(2, 0, 0)], "el de verdad sigue");
        // Se va del juego: su clave deja de servir aunque el cliente siga mandando.
        let f = Foto::nueva(vec![p(2, 50, 50)]);
        assert!(oyen(&mut r, &f, 0, 1, 1).is_empty());
        r.recibir(6_000, dir(9), &[], &f, nada);
        assert_eq!(r.canales.len(), 1);
    }

    #[test]
    fn el_que_apago_escuchar_no_recibe() {
        let (mut r, f) = listo(vec![p(1, 50, 50), p(2, 50, 50)]);
        let h = DelCliente::Hola { token: 2, eco: 1, escucha: false, canales: true, prueba: r.prueba(dir(2)) };
        r.recibir(0, dir(2), &h.escribir(), &f, |_, _| {});
        assert!(oyen(&mut r, &f, 0, 1, 1).is_empty());
        assert_eq!(oyen(&mut r, &f, 0, 2, 1).len(), 1, "pero puede hablar");
    }

    #[test]
    fn se_oyen_las_seis_voces_mas_cercanas() {
        // El 1 escucha; los demás están cada vez más lejos.
        let mut v = vec![p(1, 50, 50)];
        v.extend((2..=9).map(|t| p(t, 50 + t as i16 - 1, 50)));
        let (mut r, f) = listo(v);
        let lo_oye_el_1 = |r: &mut Reparto, t: u64, quien| oyen(r, &f, t, quien, 1).iter().any(|x| x.0 == 1);
        // Primero hablan los de más lejos: entran seis.
        for t in 4..=9 {
            assert!(lo_oye_el_1(&mut r, 0, t));
        }
        // Uno más cercano desplaza al más lejano.
        assert!(lo_oye_el_1(&mut r, 40, 2));
        assert!(!lo_oye_el_1(&mut r, 40, 9));
        assert!(lo_oye_el_1(&mut r, 40, 8));
        // Cuando los otros se callan, el lejano se vuelve a oír.
        assert!(lo_oye_el_1(&mut r, 1_000, 9));
    }

    #[test]
    fn no_se_puede_mandar_de_mas() {
        let (mut r, f) = listo(vec![p(1, 50, 50), p(2, 50, 50)]);
        let n: usize = (0..1_000).map(|i| oyen(&mut r, &f, i, 1, 1).len()).sum();
        // En un segundo: la ráfaga más lo que se junta.
        assert!((45..=49).contains(&n), "{n}");
        // Hablando normal no se pierde nada.
        let (mut r, f) = listo(vec![p(1, 50, 50), p(2, 50, 50)]);
        let n: usize = (0..500).map(|i| oyen(&mut r, &f, i * 40, 1, 1).len()).sum();
        assert_eq!(n, 500);
    }

    #[test]
    fn avisa_quien_habla_una_vez_por_segundo() {
        let (mut r, f) = listo(vec![p(1, 50, 50)]);
        let c = Cuadro { sec: 1, modo: 1, fin: false, audio: &[1] };
        let b = DelCliente::Voz { token: 1, cuadro: c }.escribir();
        let avisos: Vec<u64> = (0..75u64)
            .map(|i| i * 40)
            .filter(|t| r.recibir(*t, dir(1), &b, &f, |_, _| {}).is_some())
            .collect();
        assert_eq!(avisos, [0, 1_000, 2_000]);
    }
}

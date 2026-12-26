//! El hilo de la voz: micrófono → Opus → red, y red → mezcla → parlantes. El juego le manda
//! [`Orden`]es y lee el [`Estado`]; nunca espera por él, así que no le saca cuadros por segundo.
//!
//! El micrófono y los parlantes se abren recién cuando hacen falta y se sueltan al rato de no usarse.

use crate::codec::{Codificador, CUADRO, HZ};
use crate::dispositivo::{Aparatos, Entrada, Salida};
use crate::mezcla::{volumen, Mezcla};
use ao_protocol::voz::{modo::es_canal, Alcances, Cuadro, DelCliente, DelServidor, MAX_DATAGRAMA};
use nnnoiseless::DenoiseState;
use std::collections::HashMap;
use std::net::{SocketAddr, UdpSocket};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Lo que se puede elegir en Opciones.
#[derive(Debug, Clone, PartialEq)]
pub struct Ajustes {
    /// Escuchar a los que están cerca.
    pub escuchar: bool,
    /// Escuchar los canales del clan y del grupo (D-534).
    pub canales: bool,
    /// Volumen general de las voces (1 = 100 %).
    pub volumen: f32,
    /// Ganancia propia del micrófono (1 = 100 %).
    pub ganancia: f32,
    pub quitar_ruido: bool,
    /// Nombre del aparato; vacío = el de Windows.
    pub microfono: String,
    pub parlantes: String,
}

impl Default for Ajustes {
    fn default() -> Self {
        Self {
            escuchar: true,
            canales: true,
            volumen: 1.0,
            ganancia: 1.0,
            quitar_ruido: true,
            microfono: String::new(),
            parlantes: String::new(),
        }
    }
}

pub enum Orden {
    Ajustar(Ajustes),
    /// Empezar a usar la voz de esta partida.
    Conectar { servidor: SocketAddr, token: u64, alcances: Alcances },
    Desconectar,
    /// `Some(modo)`: la tecla de hablar está apretada.
    Hablar(Option<u8>),
    /// Escucharse a uno mismo (Opciones → Probar micrófono).
    Probar(bool),
    /// Volumen propio de una persona (1 = 100 %, 0 = callada).
    VolumenDe(i16, f32),
    /// Volver a buscar micrófonos y parlantes.
    Buscar,
    Cerrar,
}

/// Alguien que habla ahora.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Habla {
    pub char_index: i16,
    pub modo: u8,
    /// Sólo por un canal: puede estar en otro mapa, donde el juego no sabe quién es. Si no, vacío.
    pub nombre: Arc<str>,
}

#[derive(Debug, Clone, Default)]
pub struct Estado {
    /// El servidor contesta por UDP.
    pub conectado: bool,
    pub ping_ms: Option<u32>,
    /// Quiénes se están oyendo.
    pub hablan: Vec<Habla>,
    /// Se está mandando lo que digo, y cómo.
    pub hablo: Option<u8>,
    /// Nivel del micrófono, 0 a 1.
    pub nivel: f32,
    pub error_microfono: String,
    pub error_parlantes: String,
    pub microfonos: Vec<String>,
    pub parlantes: Vec<String>,
    /// Tiempo de trabajo del hilo, en % de un núcleo.
    pub uso: f32,
}

/// La voz en marcha. Al soltarla, el hilo termina.
pub struct Motor {
    ordenes: Sender<Orden>,
    estado: Arc<Mutex<Estado>>,
    hilo: Option<std::thread::JoinHandle<()>>,
}

impl Motor {
    /// `aparatos` se llama en el hilo de la voz (en Windows, COM se inicializa por hilo).
    pub fn nuevo(aparatos: impl FnOnce() -> Box<dyn Aparatos> + Send + 'static) -> std::io::Result<Self> {
        let (tx, rx) = std::sync::mpsc::channel();
        let estado = Arc::new(Mutex::new(Estado::default()));
        let e = estado.clone();
        let hilo = std::thread::Builder::new()
            .name("voz".into())
            .spawn(move || Hilo::nuevo(aparatos(), e).correr(rx))?;
        Ok(Self { ordenes: tx, estado, hilo: Some(hilo) })
    }

    pub fn mandar(&self, o: Orden) {
        let _ = self.ordenes.send(o);
    }

    pub fn estado(&self) -> Estado {
        self.estado.lock().map(|e| e.clone()).unwrap_or_default()
    }
}

impl Drop for Motor {
    fn drop(&mut self) {
        self.mandar(Orden::Cerrar);
        if let Some(h) = self.hilo.take() {
            let _ = h.join();
        }
    }
}

/// Sin uso, los aparatos se sueltan después de esto (ms).
const SOLTAR: u64 = 15_000;
/// Al soltar la tecla se sigue un ratito, para no comerse la última sílaba (ms).
const COLA: u64 = 200;
/// Lo que se tiene escrito por adelantado en los parlantes: 60 ms.
const ADELANTO: usize = HZ * 60 / 1000;
const BLOQUE: usize = HZ / 100;
/// Quién soy yo cuando me escucho en la prueba del micrófono.
const YO: i16 = i16::MIN;

struct Red {
    socket: UdpSocket,
    token: u64,
    alcances: Alcances,
    /// Próximo `Hola` y último `Listo` (ms).
    hola: u64,
    listo: Option<u64>,
    /// Lo que el servidor pide que se le devuelva para creer que esta dirección es la nuestra.
    prueba: u32,
}

struct Hilo {
    aparatos: Box<dyn Aparatos>,
    estado: Arc<Mutex<Estado>>,
    e: Estado,
    t0: Instant,
    aj: Ajustes,
    red: Option<Red>,
    mezcla: Mezcla,
    volumenes: HashMap<i16, f32>,
    /// Cómo se llaman los que hablaron por un canal.
    nombres: HashMap<i16, Arc<str>>,
    entrada: Option<Box<dyn Entrada>>,
    salida: Option<Box<dyn Salida>>,
    entrada_usada: u64,
    salida_usada: u64,
    cod: Option<Codificador>,
    ruido: Box<DenoiseState<'static>>,
    pcm: Vec<f32>,
    tecla: Option<u8>,
    /// Hasta cuándo se manda después de soltar la tecla, y con qué modo.
    cola: Option<(u64, u8)>,
    probar: bool,
    sec: u16,
    /// Ganancia automática.
    auto: f32,
}

impl Hilo {
    fn nuevo(aparatos: Box<dyn Aparatos>, estado: Arc<Mutex<Estado>>) -> Self {
        Self {
            aparatos,
            estado,
            e: Estado::default(),
            t0: Instant::now(),
            aj: Ajustes::default(),
            red: None,
            mezcla: Mezcla::default(),
            volumenes: HashMap::new(),
            nombres: HashMap::new(),
            entrada: None,
            salida: None,
            entrada_usada: 0,
            salida_usada: 0,
            cod: None,
            ruido: DenoiseState::new(),
            pcm: Vec::new(),
            tecla: None,
            cola: None,
            probar: false,
            sec: 0,
            auto: 1.0,
        }
    }

    fn correr(mut self, rx: Receiver<Orden>) {
        let (mut ocupado, mut medir) = (Duration::ZERO, Instant::now());
        loop {
            // Con audio en juego, vueltas de 5 ms; si no, de 25: casi no se despierta.
            let activo = self.entrada.is_some() || self.salida.is_some() || self.mezcla.activa();
            let espera = Duration::from_millis(if activo { 5 } else { 25 });
            let mut o = match rx.recv_timeout(espera) {
                Ok(o) => Some(o),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => return,
            };
            let t = Instant::now();
            while let Some(x) = o {
                if matches!(x, Orden::Cerrar) {
                    self.desconectar();
                    return;
                }
                self.orden(x);
                o = rx.try_recv().ok();
            }
            let ahora = self.t0.elapsed().as_millis() as u64;
            self.recibir(ahora);
            self.microfono(ahora);
            self.parlantes(ahora);
            ocupado += t.elapsed();
            if medir.elapsed() >= Duration::from_secs(1) {
                self.e.uso = 100.0 * ocupado.as_secs_f32() / medir.elapsed().as_secs_f32();
                (ocupado, medir) = (Duration::ZERO, Instant::now());
            }
            self.publicar(ahora);
        }
    }

    fn orden(&mut self, o: Orden) {
        match o {
            Orden::Ajustar(a) => {
                if a.microfono != self.aj.microfono {
                    self.entrada = None;
                }
                if a.parlantes != self.aj.parlantes {
                    self.salida = None;
                }
                if (a.escuchar, a.canales) != (self.aj.escuchar, self.aj.canales) {
                    if let Some(r) = self.red.as_mut() {
                        r.hola = 0; // Que el servidor se entere ya.
                    }
                }
                self.aj = a;
            }
            Orden::Conectar { servidor, token, alcances } => {
                self.desconectar();
                let aqui: SocketAddr = if servidor.is_ipv4() {
                    ([0, 0, 0, 0], 0).into()
                } else {
                    (std::net::Ipv6Addr::UNSPECIFIED, 0).into()
                };
                // `connect`: el sistema descarta lo que no venga del servidor.
                let s = UdpSocket::bind(aqui).and_then(|s| {
                    s.connect(servidor)?;
                    s.set_nonblocking(true)?;
                    Ok(s)
                });
                if let Ok(socket) = s {
                    self.red = Some(Red { socket, token, alcances, hola: 0, listo: None, prueba: 0 });
                }
            }
            Orden::Desconectar => self.desconectar(),
            Orden::Hablar(m) => {
                if let (None, Some(antes)) = (m, self.tecla) {
                    self.cola = Some((self.t0.elapsed().as_millis() as u64 + COLA, antes));
                }
                if m.is_some() {
                    self.cola = None;
                }
                self.tecla = m;
            }
            Orden::Probar(p) => self.probar = p,
            Orden::VolumenDe(c, v) => {
                self.volumenes.insert(c, v.clamp(0.0, 2.0));
            }
            Orden::Buscar => (self.e.microfonos, self.e.parlantes) = self.aparatos.nombres(),
            Orden::Cerrar => {}
        }
    }

    fn desconectar(&mut self) {
        if let Some(r) = self.red.take() {
            let _ = r.socket.send(&DelCliente::Chau { token: r.token }.escribir());
        }
        self.mezcla = Mezcla::default();
        self.volumenes.clear();
        self.nombres.clear();
        self.e.conectado = false;
        self.e.ping_ms = None;
    }

    fn recibir(&mut self, ahora: u64) {
        let Some(r) = self.red.as_mut() else { return };
        if ahora >= r.hola {
            let hola = DelCliente::Hola {
                token: r.token,
                eco: ahora as u32,
                escucha: self.aj.escuchar,
                canales: self.aj.canales,
                prueba: r.prueba,
            };
            let _ = r.socket.send(&hola.escribir());
            // Sin respuesta se insiste cada 2 s; ya conectado, cada 10 mantiene abierto el router.
            r.hola = ahora + if r.listo.is_some() { 10_000 } else { 2_000 };
        }
        if r.listo.is_some_and(|l| ahora > l + 25_000) {
            r.listo = None;
            self.e.ping_ms = None;
        }
        let mut b = [0u8; MAX_DATAGRAMA + 1];
        // Con tope por vuelta: ni una inundación deja al hilo sin atender el audio.
        for _ in 0..256 {
            let n = match r.socket.recv(&mut b) {
                Ok(n) => n,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(_) => continue, // Windows avisa así que el puerto está cerrado.
            };
            match DelServidor::leer(&b[..n]) {
                Some(DelServidor::Listo { prueba, .. }) if prueba != r.prueba => {
                    r.prueba = prueba;
                    r.hola = 0; // Devolverla ya.
                }
                Some(DelServidor::Listo { eco, .. }) => {
                    r.listo = Some(ahora);
                    self.e.ping_ms = Some((ahora as u32).wrapping_sub(eco));
                }
                Some(DelServidor::Voz { char_index, dx, dy, cuadro }) if self.aj.escuchar => {
                    let mio = self.volumenes.get(&char_index).copied().unwrap_or(1.0);
                    if mio > 0.0 {
                        let (i, d) = volumen(&r.alcances, cuadro.modo, dx, dy);
                        self.mezcla.recibir(ahora, char_index, &cuadro, (i * mio, d * mio));
                    }
                }
                Some(DelServidor::Canal { char_index, nombre, cuadro }) if self.aj.canales => {
                    if self.nombres.get(&char_index).map_or(true, |n| **n != *nombre) {
                        self.nombres.insert(char_index, nombre.into());
                    }
                    let mio = self.volumenes.get(&char_index).copied().unwrap_or(1.0);
                    if mio > 0.0 {
                        self.mezcla.recibir(ahora, char_index, &cuadro, (mio, mio));
                    }
                }
                _ => {}
            }
        }
        self.e.conectado = r.listo.is_some();
    }

    fn microfono(&mut self, ahora: u64) {
        if self.cola.is_some_and(|(hasta, _)| ahora >= hasta) {
            let modo = self.cola.take().map_or(0, |c| c.1);
            self.mandar_cuadro(ahora, modo, true);
        }
        let modo = self.tecla.or(self.cola.map(|c| c.1)).filter(|_| self.red.is_some());
        self.e.hablo = modo;
        if modo.is_none() && !self.probar {
            self.pcm.clear();
            self.e.nivel = 0.0;
            if let Some(en) = self.entrada.as_mut() {
                // Se descarta lo que entró sin apretar la tecla.
                if ahora > self.entrada_usada + SOLTAR || en.leer(&mut self.pcm).is_err() {
                    self.entrada = None;
                }
                self.pcm.clear();
            }
            return;
        }
        if self.entrada.is_none() {
            // Tras un error se reintenta una vez por segundo.
            if !self.e.error_microfono.is_empty() && ahora < self.entrada_usada + 1_000 {
                return;
            }
            self.entrada_usada = ahora;
            match self.aparatos.microfono(&self.aj.microfono) {
                Ok(x) => {
                    self.entrada = Some(x);
                    self.e.error_microfono.clear();
                }
                Err(x) => self.e.error_microfono = x,
            }
        }
        let Some(en) = self.entrada.as_mut() else { return };
        self.entrada_usada = ahora;
        if let Err(x) = en.leer(&mut self.pcm) {
            self.e.error_microfono = x;
            self.entrada = None;
            return;
        }
        while self.pcm.len() >= CUADRO {
            self.mandar_cuadro(ahora, modo.unwrap_or(1), false);
        }
    }

    /// Saca un cuadro del micrófono, lo limpia, lo codifica y lo manda. `fin`: con lo que haya.
    fn mandar_cuadro(&mut self, ahora: u64, modo: u8, fin: bool) {
        let mut q = [0f32; CUADRO];
        let n = self.pcm.len().min(CUADRO);
        for (a, b) in q.iter_mut().zip(self.pcm.drain(..n)) {
            *a = b;
        }
        self.limpiar(&mut q);
        if self.cod.is_none() {
            self.cod = Codificador::nuevo();
        }
        let Some(audio) = self.cod.as_mut().and_then(|c| c.codificar(&q)) else { return };
        let cuadro = Cuadro { sec: self.sec, modo, fin, audio: &audio };
        self.sec = self.sec.wrapping_add(1);
        if self.probar {
            let v = self.aj.volumen.max(0.01).recip().min(1.0);
            self.mezcla.recibir(ahora, YO, &cuadro, (v, v));
        } else if let Some(r) = &self.red {
            let _ = r.socket.send(&DelCliente::Voz { token: r.token, cuadro }.escribir());
        }
    }

    fn limpiar(&mut self, q: &mut [f32; CUADRO]) {
        if self.aj.quitar_ruido {
            // RNNoise trabaja con cuadros de 10 ms y muestras de la escala de 16 bits.
            let mut sale = [0f32; DenoiseState::FRAME_SIZE];
            for c in q.chunks_exact_mut(DenoiseState::FRAME_SIZE) {
                c.iter_mut().for_each(|v| *v *= 32_767.0);
                self.ruido.process_frame(&mut sale, c);
                for (a, b) in c.iter_mut().zip(sale) {
                    *a = b / 32_767.0;
                }
            }
        }
        // Volumen parejo: cada micrófono graba a un nivel distinto. Sólo se ajusta con voz.
        let rms = (q.iter().map(|v| v * v).sum::<f32>() / CUADRO as f32).sqrt();
        if rms > 0.004 {
            let quiere = (0.12 / rms).clamp(0.3, 8.0);
            self.auto += (quiere - self.auto) * if quiere < self.auto { 0.5 } else { 0.1 };
        }
        let g = self.auto * self.aj.ganancia;
        let mut pico = 0f32;
        for v in q.iter_mut() {
            *v = (*v * g).clamp(-0.95, 0.95);
            pico = pico.max(v.abs());
        }
        self.e.nivel = pico.max(self.e.nivel * 0.8);
    }

    fn parlantes(&mut self, ahora: u64) {
        if self.mezcla.activa() {
            if self.salida.is_none() {
                if !self.e.error_parlantes.is_empty() && ahora < self.salida_usada + 1_000 {
                    self.descartar(ahora);
                    return;
                }
                match self.aparatos.parlantes(&self.aj.parlantes) {
                    Ok(x) => {
                        self.salida = Some(x);
                        self.e.error_parlantes.clear();
                    }
                    Err(x) => self.e.error_parlantes = x,
                }
            }
            self.salida_usada = ahora;
        } else if ahora > self.salida_usada + SOLTAR {
            self.salida = None;
        }
        let Some(sa) = self.salida.as_mut() else { return };
        let r = sa.pendiente().and_then(|mut p| {
            let mut b = [0f32; BLOQUE * 2];
            while p + BLOQUE <= ADELANTO && self.mezcla.activa() {
                self.mezcla.mezclar(ahora, self.aj.volumen, &mut b);
                sa.escribir(&b)?;
                p += BLOQUE;
            }
            Ok(())
        });
        if let Err(x) = r {
            // Desenchufaron los auriculares, por ejemplo: se vuelve a abrir el que quede.
            self.e.error_parlantes = x;
            self.salida = None;
        }
    }

    /// Sin parlantes, lo que llega no se tiene que acumular.
    fn descartar(&mut self, ahora: u64) {
        self.mezcla.hablantes.retain(|_, h| ahora < h.visto + 300);
    }

    fn publicar(&mut self, ahora: u64) {
        self.e.hablan.clear();
        self.e.hablan.extend(
            self.mezcla
                .hablantes
                .iter()
                .filter(|(c, h)| **c != YO && ahora < h.visto + 300)
                .map(|(c, h)| Habla {
                    char_index: *c,
                    modo: h.modo,
                    nombre: self.nombres.get(c).filter(|_| es_canal(h.modo)).cloned().unwrap_or_default(),
                }),
        );
        if let Ok(mut g) = self.estado.lock() {
            g.clone_from(&self.e);
        }
    }
}

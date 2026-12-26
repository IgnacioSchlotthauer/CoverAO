//! C-228: arenas y batallas por equipos del battle (D-510). La ventana de colas (`/COLA`, el botón
//! "Partidas" o el Maestro de Arenas de la base), el marcador, la cuenta regresiva, el resultado y
//! los nombres de aliados y rivales de otro color.

use crate::app::{nombre_clase, App, Vid};
use crate::oscuro::{O_APAGADO, O_DORADO, O_TEXTO, O_TITULO};
use crate::ui::{self, r, Alin, Trazo, R};
use ao_protocol::battle::{estado_cola, estado_jugador, fase, miles, FilaMarcador, InfoCola, Modo, EMPATE};
use ao_protocol::PaqueteExtra;
use macroquad::prelude::*;
use std::collections::HashMap;

/// Con la ventana abierta se vuelve a pedir cada tantos segundos.
const REFRESCO: f64 = 5.0;
/// Segundos que se ve "¡A pelear!".
const SEG_A_PELEAR: f64 = 1.2;

/// Azul y rojo, como los llama el servidor.
pub const EQUIPOS: [(&str, Color); 2] =
    [("Azul", Color::new(0.45, 0.72, 1.0, 1.0)), ("Rojo", Color::new(1.0, 0.45, 0.40, 1.0))];
/// El color del nombre de un aliado y de un rival sobre su personaje.
const ALIADO: Color = Color::new(0.45, 1.0, 0.55, 1.0);
const RIVAL: Color = Color::new(1.0, 0.42, 0.36, 1.0);

/// Lo último que se supo de las colas.
#[derive(Debug, Clone, PartialEq)]
pub struct Cola {
    pub estado: u8,
    pub modo: Option<Modo>,
    /// Los que lleva esperando, o los que faltan para poder anotarse, cuando llegó.
    pub segundos: i16,
    pub modos: Vec<InfoCola>,
    pub llego: f64,
}

impl Cola {
    pub fn nueva(p: PaqueteExtra, ahora: f64) -> Option<(bool, Self)> {
        let PaqueteExtra::BattleCola { abrir, estado, modo, segundos, modos } = p else { return None };
        Some((abrir, Self { estado, modo: Modo::de(modo), segundos, modos, llego: ahora }))
    }

    /// Los segundos de ahora: esperando sube, penado baja.
    pub fn seg(&self, ahora: f64) -> i32 {
        let pasaron = (ahora - self.llego).max(0.0) as i32;
        match self.estado {
            estado_cola::ESPERANDO => self.segundos as i32 + pasaron,
            _ => (self.segundos as i32 - pasaron).max(0),
        }
    }
}

/// La partida que se está jugando.
#[derive(Debug, Clone, PartialEq)]
pub struct Marcador {
    pub modo: Modo,
    pub fase: u8,
    pub segundos: i16,
    pub puntos: [i16; 2],
    pub meta: i16,
    pub ronda: u8,
    pub propio: u8,
    pub ganador: u8,
    pub filas: Vec<FilaMarcador>,
    pub llego: f64,
    /// Cuándo empezó la pelea de esta ronda.
    pub pelea: Option<f64>,
}

impl Marcador {
    /// `None`: ya no juega ninguna, o es de un modo que este cliente no conoce.
    pub fn nuevo(p: PaqueteExtra, antes: Option<&Self>, ahora: f64) -> Option<Self> {
        let PaqueteExtra::BattleMarcador { modo, fase, segundos, puntos, meta, ronda, propio, ganador, filas } = p else {
            return None;
        };
        if filas.is_empty() {
            return None;
        }
        let sigue = antes.filter(|a| a.fase == fase::PELEA && a.ronda == ronda).and_then(|a| a.pelea);
        let pelea = (fase == fase::PELEA).then(|| sigue.unwrap_or(ahora));
        Some(Self { modo: Modo::de(modo)?, fase, segundos, puntos, meta, ronda, propio, ganador, filas, llego: ahora, pelea })
    }

    /// Lo que falta para que termine la fase, hacia arriba: la cuenta va 5, 4, 3, 2, 1.
    pub fn quedan(&self, ahora: f64) -> i32 {
        (self.segundos as f64 - (ahora - self.llego)).ceil().max(0.0) as i32
    }

    fn yo(&self) -> usize {
        self.propio.min(1) as usize
    }

    /// "Ronda 2" o "Batalla por equipos", para la cuenta regresiva.
    fn titulo(&self) -> String {
        if self.modo.de_equipos() {
            format!("Sos del equipo {}", EQUIPOS[self.yo()].0.to_lowercase())
        } else {
            format!("Ronda {}", self.ronda)
        }
    }

    fn resultado(&self) -> (&'static str, Color) {
        match self.ganador {
            EMPATE => ("Empate", O_TITULO),
            g if g == self.propio => ("¡Victoria!", Color::new(1.0, 0.86, 0.35, 1.0)),
            _ => ("Derrota", RIVAL),
        }
    }

    /// Los que tienen el nombre de otro color: `(en mayúsculas, color)`.
    pub fn colores(&self) -> HashMap<String, Color> {
        self.filas
            .iter()
            .map(|f| (f.nombre.to_uppercase(), if f.equipo == self.propio { ALIADO } else { RIVAL }))
            .collect()
    }
}

/// "1:05".
pub fn reloj(seg: i32) -> String {
    format!("{}:{:02}", seg / 60, seg % 60)
}

/// Lo que se cuenta de cada modo en su tarjeta.
fn describir(m: Modo, i: &InfoCola) -> String {
    match m {
        Modo::Uno => "Vos contra un rival de tu nivel, al mejor de tres rondas. Mueve tu Elo.".into(),
        Modo::Dos => {
            "En pareja, al mejor de tres rondas. Si estás en un grupo de dos, entran juntos. Mueve tu Elo.".into()
        }
        Modo::Equipos => format!(
            "Dos equipos y cada muerte es un punto. Hacen falta {} jugadores. Con tu grupo van del mismo lado.",
            i.minimo
        ),
        _ => crate::objetivos::describir(m).into(),
    }
}

/// La ventana de colas abierta.
#[derive(Debug, Clone)]
pub struct VCola {
    /// Cuándo se pidió por última vez.
    pedido: f64,
}

impl App {
    /// Abre (o cierra, si ya estaba) la ventana de colas.
    pub fn abrir_cola(&mut self) {
        if self.v.cola.take().is_none() {
            self.v.cola = Some(VCola { pedido: f64::MIN });
        }
    }

    pub fn recibir_cola(&mut self, p: PaqueteExtra) {
        let Some((abrir, c)) = Cola::nueva(p, get_time()) else { return };
        // Empezó la partida: que la ventana no tape la pelea.
        if c.estado == estado_cola::JUGANDO {
            self.v.cola = None;
        } else if abrir && self.v.cola.is_none() {
            self.v.cola = Some(VCola { pedido: get_time() });
            self.v.al_frente(Vid::Cola);
        }
        self.battle.cola = Some(c);
    }

    pub fn recibir_marcador(&mut self, p: PaqueteExtra) {
        let nuevo = Marcador::nuevo(p, self.battle.marcador.as_ref(), get_time());
        if nuevo.is_some() && self.battle.marcador.is_none() {
            self.v.cola = None;
            self.v.torneo = None;
            self.v.bandos = None;
            self.v.clanes = None;
            self.battle.cola = None;
        }
        self.mundo.colores_nombre = nuevo.as_ref().map(Marcador::colores).unwrap_or_default();
        self.battle.marcador = nuevo;
    }

    // ---------------------------------------------------------------- la ventana

    pub fn v_cola(&mut self) {
        let Some(mut v) = self.v.cola.take() else { return };
        let ahora = get_time();
        if ahora - v.pedido > REFRESCO {
            v.pedido = ahora;
            self.comando_extra("COLA VER");
            if self.battle.torneo.as_ref().is_some_and(|t| t.estado == ao_protocol::battle::estado_torneo::INSCRIPCION) {
                self.comando_extra("TORNEO VER");
            }
        }
        let a = r(90.0, 24.0, 620.0, 552.0);
        let (cerrar, y0) = self.ventana_oscura(a, "Partidas del Battle");
        let (x0, ancho) = (a.x + 18.0, a.w - 36.0);
        let cola = self.battle.cola.clone();
        let mut y = y0;
        let (texto, color) = match &cola {
            None => ("Buscando las colas...".to_string(), O_APAGADO),
            Some(c) => match (c.estado, c.modo) {
                (estado_cola::ESPERANDO, Some(m)) if m.es_evento() => {
                    (format!("Estás anotado en la {}: a la hora vas directo.", m.nombre()), O_TITULO)
                }
                (estado_cola::ESPERANDO, Some(m)) => {
                    (format!("Esperando rivales para {}: {}.", m.nombre(), reloj(c.seg(ahora))), O_TITULO)
                }
                (estado_cola::PENADO, _) => {
                    (format!("Abandonaste una partida: podés volver a anotarte en {}.", reloj(c.seg(ahora))), RIVAL)
                }
                (estado_cola::JUGANDO, _) => ("Estás jugando una partida.".to_string(), O_TITULO),
                _ => ("Anotate y seguí con lo tuyo: cuando haya rivales, vas directo a la partida.".to_string(), O_TEXTO),
            },
        };
        self.ui.texto_caja(&texto, r(x0, y, ancho, 18.0), Alin::Centro, 13.0, color, false, Trazo::Sombra);
        y += 26.0;
        let w = (ancho - 20.0) / 3.0;
        for (i, m) in [Modo::Uno, Modo::Dos, Modo::Equipos].into_iter().enumerate() {
            let info = cola.as_ref().and_then(|c| c.modos.get(i).copied());
            self.pa_tarjeta(r(x0 + i as f32 * (w + 10.0), y, w, 226.0), m, info, cola.as_ref());
        }
        y += 236.0;
        self.pa_evento(r(x0, y, ancho, 58.0), cola.as_ref(), ahora);
        y += 64.0;
        self.pa_torneo(r(x0, y, ancho, 58.0), ahora);
        y += 66.0;
        // Lo que no tiene cola.
        for (i, (t, ayuda, cmd)) in [
            ("Coliseo", "Todos contra todos, cuando querés", "BATALLA"),
            ("Novatos", "El Coliseo sin equipo caro", "BATALLA NOVATOS"),
            ("Guerra de bandos", "El Alba contra el Ocaso", "BANDO"),
            ("Ranking", "Los mejores en cada cosa", "RANKING"),
            ("Títulos", "Tu título, tu color y tu nombre", "TITULOS"),
            ("Clanes", "El tuyo, los demás y los desafíos", "CLAN"),
        ]
        .into_iter()
        .enumerate()
        {
            let b = r(x0 + (i % 3) as f32 * (w + 10.0), y + (i / 3) as f32 * 47.0, w, 24.0);
            if self.ui.boton_oscuro(b, t, true) {
                self.son.wav_nombre("click", 0);
                match cmd {
                    "TITULOS" => self.abrir_titulos(),
                    "RANKING" => self.abrir_ranking(),
                    _ => self.comando_extra(cmd),
                }
            }
            self.ui.texto_caja(ayuda, r(b.x, b.y + 25.0, w, 15.0), Alin::Centro, 11.0, O_APAGADO, false, Trazo::Sombra);
        }
        self.fin_oscuro();
        if cerrar || self.ui.escape {
            self.ui.escape = false;
            return;
        }
        // `COLA` puede haberla cerrado al empezar una partida.
        self.v.cola = Some(v);
    }

    fn pa_tarjeta(&mut self, a: R, m: Modo, info: Option<InfoCola>, cola: Option<&Cola>) {
        let en_esta = cola.is_some_and(|c| c.estado == estado_cola::ESPERANDO && c.modo == Some(m));
        self.ui.rect(a, Color::new(0.0, 0.0, 0.0, 0.45));
        self.ui.borde(a, if en_esta { O_TITULO } else { O_DORADO });
        let i = info.unwrap_or_default();
        let (x, w) = (a.x + 10.0, a.w - 20.0);
        self.ui.texto_caja(m.nombre(), r(x, a.y + 8.0, w, 18.0), Alin::Centro, 14.0, O_TITULO, true, Trazo::Sombra);
        let mut y = a.y + 32.0;
        for l in self.ui.envolver(&describir(m, &i), w, 12.0) {
            self.ui.texto_caja(&l, r(x, y, w, 15.0), Alin::Centro, 12.0, O_TEXTO, false, Trazo::Sombra);
            y += 15.0;
        }
        let mut datos = vec![
            ("En la cola", format!("{} de {}", i.en_cola, i.minimo)),
            ("Partidas en juego", i.partidas.to_string()),
            ("Ganaste y perdiste", format!("{} y {}", i.ganadas, i.perdidas)),
        ];
        if m.con_elo() {
            datos.push(("Tu Elo", miles(i.elo as i32)));
        }
        let mut y = a.y + a.h - 40.0 - datos.len() as f32 * 16.0;
        for (t, n) in datos {
            let c = r(x, y, w, 16.0);
            self.ui.texto_caja(t, c, Alin::Izq, 12.0, O_APAGADO, false, Trazo::Sombra);
            let n = if info.is_some() { n } else { "—".into() };
            self.ui.texto_caja(&n, c, Alin::Der, 12.0, O_TEXTO, true, Trazo::Sombra);
            y += 16.0;
        }
        let b = r(x, a.y + a.h - 34.0, w, 26.0);
        let puede = cola.is_some_and(|c| [estado_cola::LIBRE, estado_cola::ESPERANDO].contains(&c.estado));
        if self.ui.boton_oscuro(b, if en_esta { "Salir de la cola" } else { "Anotarme" }, puede) {
            self.son.wav_nombre("click", 0);
            self.comando_extra(if en_esta { "COLA SALIR".to_string() } else { format!("COLA {}", m.clave()) });
        }
    }

    /// El evento anunciado, con su botón, o cuándo son.
    fn pa_evento(&mut self, a: R, cola: Option<&Cola>, ahora: f64) {
        let e = self.battle.eventos.clone();
        let modo = e.as_ref().and_then(|e| e.modo);
        let en_esta = modo.is_some() && cola.is_some_and(|c| c.estado == estado_cola::ESPERANDO && c.modo == modo);
        self.ui.rect(a, Color::new(0.0, 0.0, 0.0, 0.45));
        self.ui.borde(a, if modo.is_some() { O_TITULO } else { O_DORADO });
        let (titulo, abajo) = match (&e, modo) {
            (Some(e), Some(m)) => {
                let hay = cola.and_then(|c| c.modos.get(m as usize)).map_or(0, |i| i.en_cola);
                let t = format!("Evento: {}, {}. Anotados: {hay} de {}.", e.nombre(), e.cuando(ahora), e.minimo);
                let que = if e.bandos {
                    "El Alba contra el Ocaso: cada muerte es un punto. Primero hay que tener bando (/BANDO)."
                } else {
                    crate::objetivos::describir(m)
                };
                (t, que.to_string())
            }
            (Some(e), None) if !e.horario.is_empty() => (
                format!("Eventos: todos los días {}", e.horario),
                "Batallas por la bandera y por la colina. La inscripción se abre acá un rato antes.".to_string(),
            ),
            _ => ("Eventos".to_string(), "Batallas por la bandera y por la colina, cuando las lance un GM.".to_string()),
        };
        let w = a.w - if modo.is_some() { 150.0 } else { 20.0 };
        self.ui.texto_caja(&titulo, r(a.x + 10.0, a.y + 5.0, w, 18.0), Alin::Izq, 13.0, O_TITULO, true, Trazo::Sombra);
        for (i, l) in self.ui.envolver(&abajo, w, 12.0).iter().take(2).enumerate() {
            let c = r(a.x + 10.0, a.y + 23.0 + i as f32 * 15.0, w, 15.0);
            self.ui.texto_caja(l, c, Alin::Izq, 12.0, O_TEXTO, false, Trazo::Sombra);
        }
        let Some(m) = modo else { return };
        let puede = cola.is_some_and(|c| [estado_cola::LIBRE, estado_cola::ESPERANDO].contains(&c.estado));
        let b = r(a.x + a.w - 134.0, a.y + 16.0, 124.0, 26.0);
        if self.ui.boton_oscuro(b, if en_esta { "Salir de la cola" } else { "Anotarme" }, puede) {
            self.son.wav_nombre("click", 0);
            self.comando_extra(if en_esta { "COLA SALIR".to_string() } else { format!("COLA {}", m.clave()) });
        }
    }

    // ---------------------------------------------------------------- sobre la vista

    /// Lo que va debajo de la barra de batalla: el marcador, o la espera en la cola. Devuelve el
    /// alto que ocupa.
    pub(crate) fn dibujar_partida(&mut self, vista: R, y: f32, ahora: f64) -> f32 {
        let Some(m) = self.battle.marcador.clone() else {
            let espera = self.battle.cola.as_ref().filter(|c| c.estado == estado_cola::ESPERANDO);
            let Some((c, modo)) = espera.and_then(|c| Some((c, c.modo?))) else {
                let t = self.battle.torneo.as_ref().and_then(|t| t.cartel(&self.user.nombre, ahora));
                return t.map_or(0.0, |t| self.pa_cartelito(vista, y, &[(t, O_TITULO)]));
            };
            let t = match self.battle.eventos.as_ref().filter(|e| e.modo == Some(modo)) {
                Some(e) => format!("{}: {}", e.nombre(), e.cuando(ahora)),
                None => format!("En la cola de {}: {}", modo.nombre(), reloj(c.seg(ahora))),
            };
            return self.pa_cartelito(vista, y, &[(t, O_TITULO)]);
        };
        let yo = m.yo();
        let nombres = if m.modo.de_equipos() { [EQUIPOS[yo].0, EQUIPOS[1 - yo].0] } else { ["Vos", "Rival"] };
        let nombres = if m.modo == Modo::Dos { ["Ustedes", "Rivales"] } else { nombres };
        let colores = if m.modo.de_equipos() { [EQUIPOS[yo].1, EQUIPOS[1 - yo].1] } else { [ALIADO, RIVAL] };
        let mut partes = vec![
            (format!("{} {}", nombres[0], m.puntos[yo]), colores[0]),
            ("a".to_string(), O_APAGADO),
            (format!("{} {}", m.puntos[1 - yo], nombres[1]), colores[1]),
        ];
        let resto = match (m.fase, m.modo) {
            (fase::PELEA, x) if x.de_equipos() => format!("hasta {} · {}", m.meta, reloj(m.quedan(ahora))),
            (fase::PELEA, _) => format!("ronda {} · {}", m.ronda, reloj(m.quedan(ahora))),
            _ => String::new(),
        };
        if !resto.is_empty() {
            partes.push((format!("· {resto}"), O_TEXTO));
        }
        let mut alto = self.pa_cartelito(vista, y, &partes);
        let abajo = self.renglon_objetivo(&m);
        if m.fase != fase::FIN && !abajo.is_empty() {
            alto += self.pa_cartelito(vista, y + alto, &abajo);
        }

        let cx = vista.x + vista.w / 2.0;
        let grande = |app: &App, t: &str, dy: f32, tam: f32, c: Color| {
            let w = app.ui.ancho_texto_ex(t, tam, true);
            app.ui.texto_contorno(t, cx - w / 2.0, vista.y + dy, tam, c, true);
        };
        match m.fase {
            fase::CUENTA => {
                grande(self, &m.titulo(), 78.0, 20.0, O_TITULO);
                let n = m.quedan(ahora);
                if n > 0 {
                    grande(self, &n.to_string(), 102.0, 44.0, WHITE);
                }
            }
            fase::PELEA if m.pelea.is_some_and(|t| ahora - t < SEG_A_PELEAR) => {
                grande(self, "¡A pelear!", 92.0, 30.0, Color::new(1.0, 0.86, 0.35, 1.0));
            }
            fase::FIN => {
                let (t, c) = m.resultado();
                grande(self, t, 60.0, 34.0, c);
                self.pa_tabla(vista, vista.y + 106.0, &m, ahora);
            }
            _ => {}
        }
        if m.fase != fase::FIN && is_key_down(KeyCode::Tab) && self.ui.foco.is_none() {
            self.pa_tabla(vista, vista.y + 60.0, &m, ahora);
        }
        alto
    }

    /// Un renglón centrado con fondo.
    fn pa_cartelito(&self, vista: R, y: f32, partes: &[(String, Color)]) -> f32 {
        let (tam, aire) = (12.0, 6.0);
        let ancho: f32 = partes.iter().map(|(t, _)| self.ui.ancho_texto_ex(t, tam, true) + aire).sum::<f32>() + 14.0;
        let a = r(vista.x + (vista.w - ancho) / 2.0, vista.y + y + 2.0, ancho, 19.0);
        self.ui.rect(a, Color::new(0.0, 0.0, 0.0, 0.60));
        self.ui.borde(a, Color::new(0.75, 0.60, 0.32, 0.80));
        let mut x = a.x + 10.0;
        for (t, c) in partes {
            self.ui.texto_ex(t, x, a.y + 3.0, tam, *c, true);
            x += self.ui.ancho_texto_ex(t, tam, true) + aire;
        }
        21.0
    }

    /// Los dos equipos, el propio a la izquierda, del que más mató al que menos.
    fn pa_tabla(&self, vista: R, y: f32, m: &Marcador, ahora: f64) {
        const FILA: f32 = 16.0;
        let lado = |e: u8| {
            let mut v: Vec<&FilaMarcador> = m.filas.iter().filter(|f| f.equipo == e).collect();
            v.sort_by_key(|f| (-f.muertes, f.recibidas));
            v
        };
        let yo = m.yo() as u8;
        let lados = [lado(yo), lado(1 - yo)];
        let n = lados.iter().map(Vec::len).max().unwrap_or(0) as f32;
        let ancho = (vista.w - 24.0).min(500.0);
        let a = r(vista.x + (vista.w - ancho) / 2.0, y, ancho, 44.0 + n * FILA);
        self.ui.rect(a, Color::new(0.03, 0.02, 0.02, 0.86));
        self.ui.borde(a, O_DORADO);
        let w = (ancho - 24.0) / 2.0;
        for (k, filas) in lados.iter().enumerate() {
            let e = if k == 0 { yo as usize } else { 1 - yo as usize };
            let x = a.x + 8.0 + k as f32 * (w + 8.0);
            let (t, c) = match (m.modo, k) {
                (x, _) if x.de_equipos() => (EQUIPOS[e].0, EQUIPOS[e].1),
                (Modo::Dos, 0) => ("Ustedes", ALIADO),
                (Modo::Dos, _) => ("Rivales", RIVAL),
                (_, 0) => ("Vos", ALIADO),
                _ => ("Rival", RIVAL),
            };
            let celda = |s: &str, dx: f32, y: f32, cw: f32, c: Color, al: Alin, neg: bool| {
                let s = self.ui.acortar(s, cw, 11.0);
                self.ui.texto_caja(&s, r(x + dx, y, cw, FILA), al, 11.0, c, neg, Trazo::Sombra);
            };
            let num = [(w - 100.0, "Mató"), (w - 67.0, "Murió"), (w - 34.0, "Asist.")];
            celda(&format!("{t}: {}", m.puntos[e]), 0.0, a.y + 6.0, w - 102.0, c, Alin::Izq, true);
            for (dx, t) in num {
                celda(t, dx, a.y + 6.0, 32.0, O_APAGADO, Alin::Der, false);
            }
            for (i, f) in filas.iter().enumerate() {
                let y = a.y + 26.0 + i as f32 * FILA;
                let mio = f.nombre.eq_ignore_ascii_case(&self.user.nombre);
                if mio {
                    self.ui.rect(r(x - 2.0, y, w + 4.0, FILA), ui::C_SELEC);
                }
                let (nota, c) = match f.estado {
                    estado_jugador::MUERTO => ("Caído", O_APAGADO),
                    estado_jugador::SE_FUE => ("Se fue", Color::new(0.5, 0.45, 0.4, 1.0)),
                    _ => (nombre_clase(f.clase), O_TEXTO),
                };
                celda(&f.nombre, 0.0, y, w - 162.0, c, Alin::Izq, mio);
                celda(nota, w - 160.0, y, 60.0, O_APAGADO, Alin::Izq, false);
                for ((dx, _), v) in num.into_iter().zip([f.muertes, f.recibidas, f.asistencias]) {
                    celda(&v.to_string(), dx, y, 32.0, c, Alin::Der, false);
                }
            }
        }
        let pie = if m.fase == fase::FIN {
            format!("Volvés a la base en {}", m.quedan(ahora))
        } else {
            match m.modo {
                Modo::Bandera => format!("Gana el primero que lleva {} banderas", m.meta),
                Modo::Equipos => format!("Gana el primero en llegar a {} muertes", m.meta),
                Modo::Colina => format!("Gana el primero en llegar a {} puntos", m.meta),
                _ => format!("Gana el primero en {} rondas", m.meta),
            }
        };
        self.ui.texto_caja(&pie, r(a.x, a.y + a.h - 17.0, a.w, 14.0), Alin::Centro, 11.0, O_APAGADO, false, Trazo::Sombra);
    }
}

/// `cola [estado] [evento]` y `marcador MODO FASE` de la demostración: con datos de mentira.
pub fn demo_cola(app: &mut App, arg: &str) {
    app.battle.activo = true;
    let info = |en_cola, partidas, minimo, elo| InfoCola { en_cola, partidas, minimo, elo, ganadas: 12, perdidas: 7 };
    let n: Vec<u8> = arg.split_whitespace().filter_map(|x| x.parse().ok()).collect();
    let evento = n.get(1).copied();
    app.recibir_evento(PaqueteExtra::BattleEvento {
        modo: evento.unwrap_or(ao_protocol::battle::SIN_EVENTO),
        segundos: 492,
        minimo: 10,
        horario: "a las 19 y a las 22".into(),
    });
    app.recibir_cola(PaqueteExtra::BattleCola {
        abrir: true,
        estado: n.first().copied().unwrap_or(0),
        modo: evento.unwrap_or(0),
        segundos: 42,
        modos: vec![info(1, 2, 2, 1542), info(3, 0, 4, 1500), info(6, 1, 8, 0), info(3, 0, 10, 0), info(4, 0, 8, 0)],
    });
    crate::torneo::demo(app, "1 5");
    app.v.torneo = None;
    if let Some(v) = app.v.cola.as_mut() {
        v.pedido = f64::MAX;
    }
}

pub fn demo_marcador(app: &mut App, arg: &str) {
    let n: Vec<u8> = arg.split_whitespace().filter_map(|x| x.parse().ok()).collect();
    let (modo, fase) = (n.first().copied().unwrap_or(0), n.get(1).copied().unwrap_or(1));
    let por_lado = [1, 2, 8, 10, 10][modo.min(4) as usize];
    app.battle.activo = true;
    let filas = (0..por_lado * 2)
        .map(|i| FilaMarcador {
            equipo: (i % 2) as u8,
            nombre: if i == 0 { app.user.nombre.clone() } else { format!("Personaje{i}") },
            clase: [3, 2, 1, 9, 10, 17][i % 6],
            estado: [0, 0, 1, 0, 2][i % 5],
            muertes: (14 - i as i16).max(0),
            recibidas: 3 + i as i16,
            asistencias: i as i16 % 4,
        })
        .collect();
    let (puntos, meta) = [([1, 0], 2), ([1, 0], 2), ([32, 27], 50), ([2, 1], 3), ([84, 61], 120)][modo.min(4) as usize];
    app.recibir_marcador(PaqueteExtra::BattleMarcador {
        modo,
        fase,
        segundos: [4, 133, 8][fase.min(2) as usize],
        puntos,
        meta,
        ronda: 2,
        propio: 0,
        ganador: if fase == 2 { 0 } else { 255 },
        filas,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn marcador(fase: u8, ronda: u8, propio: u8, ganador: u8) -> PaqueteExtra {
        let f = |equipo, nombre: &str| FilaMarcador { equipo, nombre: nombre.into(), ..Default::default() };
        PaqueteExtra::BattleMarcador {
            modo: 0,
            fase,
            segundos: 5,
            puntos: [1, 0],
            meta: 2,
            ronda,
            propio,
            ganador,
            filas: vec![f(0, "Ana"), f(1, "Beto")],
        }
    }

    #[test]
    fn cuenta_y_resultado() {
        let m = Marcador::nuevo(marcador(0, 1, 1, 255), None, 10.0).unwrap();
        let v: Vec<i32> = [10.0, 10.1, 11.0, 14.9, 15.0, 20.0].iter().map(|t| m.quedan(*t)).collect();
        assert_eq!(v, [5, 5, 4, 1, 0, 0]);
        assert_eq!((m.titulo().as_str(), m.pelea), ("Ronda 1", None));
        // "¡A pelear!" una vez por ronda, aunque llegue otro marcador de la misma.
        let p = Marcador::nuevo(marcador(1, 1, 1, 255), Some(&m), 15.0).unwrap();
        let q = Marcador::nuevo(marcador(1, 1, 1, 255), Some(&p), 30.0).unwrap();
        assert_eq!((p.pelea, q.pelea), (Some(15.0), Some(15.0)));
        assert_eq!(Marcador::nuevo(marcador(1, 2, 1, 255), Some(&q), 60.0).unwrap().pelea, Some(60.0));
        let fin = |g| Marcador::nuevo(marcador(2, 2, 1, g), None, 0.0).unwrap().resultado().0;
        assert_eq!((fin(1), fin(0), fin(EMPATE)), ("¡Victoria!", "Derrota", "Empate"));
        let c = m.colores();
        assert_eq!((c["BETO"], c["ANA"]), (ALIADO, RIVAL));
    }

    #[test]
    fn se_termina() {
        let PaqueteExtra::BattleMarcador { modo, fase, segundos, puntos, meta, ronda, propio, ganador, .. } = marcador(2, 1, 0, 0)
        else {
            unreachable!()
        };
        let vacio = |modo, filas| PaqueteExtra::BattleMarcador { modo, fase, segundos, puntos, meta, ronda, propio, ganador, filas };
        assert!(Marcador::nuevo(vacio(modo, vec![]), None, 0.0).is_none());
        assert_eq!(Marcador::nuevo(vacio(3, vec![FilaMarcador::default()]), None, 0.0).unwrap().modo, Modo::Bandera);
        assert!(Marcador::nuevo(vacio(9, vec![FilaMarcador::default()]), None, 0.0).is_none(), "un modo de un servidor más nuevo");
    }

    #[test]
    fn espera() {
        let c = |estado| {
            let p = PaqueteExtra::BattleCola { abrir: false, estado, modo: 1, segundos: 50, modos: vec![] };
            Cola::nueva(p, 100.0).unwrap().1
        };
        assert_eq!(c(estado_cola::ESPERANDO).seg(125.0), 75);
        assert_eq!((c(estado_cola::PENADO).seg(125.0), c(estado_cola::PENADO).seg(999.0)), (25, 0));
        assert_eq!((reloj(75), reloj(5), reloj(600)), ("1:15".into(), "0:05".into(), "10:00".into()));
    }
}

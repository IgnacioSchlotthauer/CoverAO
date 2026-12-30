//! C-238 (P-144): el chat de voz por cercanía del lado del juego: la tecla de hablar, quién está
//! hablando, la solapa *Voz* de Opciones y la ventana para bajarle el volumen o silenciar a alguien.
//! El micrófono, el sonido y la red son de `ao-voz`, en su propio hilo.

use crate::app::App;
use crate::oscuro::O_TEXTO;
use crate::ui::{self, r, Alin, R};
use ao_protocol::voz::{modo, Alcances};
use ao_voz::{Ajustes, Estado, Motor, Orden};
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::net::SocketAddr;

/// `[voz]` de `coverao.toml`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct CfgVoz {
    /// Escuchar a los que están cerca.
    pub escuchar: bool,
    /// Escuchar al clan y al grupo por sus canales (C-240).
    pub canales: bool,
    /// Volumen de las voces, 0 a 100 (70 es sin cambios).
    pub volumen: u8,
    /// Volumen del micrófono, 0 a 100 (50 es sin cambios).
    pub microfono: u8,
    pub quitar_ruido: bool,
    /// Nombre del aparato; vacío = el que tenga elegido Windows.
    pub entrada: String,
    pub salida: String,
    /// Volumen de cada persona (nombre en mayúsculas), 0 a 100. 0 = silenciada; el que no está, 100.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub personas: BTreeMap<String, u8>,
}

impl Default for CfgVoz {
    fn default() -> Self {
        Self {
            escuchar: true,
            canales: true,
            volumen: 70,
            microfono: 50,
            quitar_ruido: true,
            entrada: String::new(),
            salida: String::new(),
            personas: BTreeMap::new(),
        }
    }
}

impl CfgVoz {
    fn ajustes(&self) -> Ajustes {
        Ajustes {
            escuchar: self.escuchar,
            canales: self.canales,
            volumen: f32::from(self.volumen.min(100)) / 70.0,
            ganancia: f32::from(self.microfono.min(100)) / 50.0,
            quitar_ruido: self.quitar_ruido,
            microfono: self.entrada.clone(),
            parlantes: self.salida.clone(),
        }
    }
    fn de(&self, nombre: &str) -> u8 {
        self.personas.get(&nombre.to_uppercase()).copied().unwrap_or(100)
    }
    /// Guarda el volumen de alguien; lo normal no ocupa lugar.
    fn fijar(&mut self, nombre: &str, v: u8) {
        let k = nombre.to_uppercase();
        if v >= 100 {
            self.personas.remove(&k);
        } else {
            self.personas.insert(k, v);
        }
    }
}

/// Qué mandó el servidor en `PaqueteExtra::Voz`.
#[derive(Debug, Clone, Copy)]
struct Sesion {
    alcances: Alcances,
    desde: f64,
}

/// Alguien que se oyó hace poco.
struct Reciente {
    nombre: String,
    visto: f64,
}

#[derive(Default)]
pub struct Voz {
    motor: Option<Motor>,
    pub estado: Estado,
    leido: f64,
    ajustes: Option<Ajustes>,
    sesion: Option<Sesion>,
    /// Lo último que se le dijo al motor de la tecla, y desde cuándo está apretada.
    tecla: Option<u8>,
    desde: f64,
    /// Pasó el tope de tiempo: hay que soltar y volver a apretar.
    cansada: bool,
    /// Volumen mandado al motor por personaje (sin los que están en 100).
    volumenes: HashMap<i16, u8>,
    recientes: Vec<Reciente>,
    probando: bool,
    /// Ya se avisó por consola de este error.
    avisado: String,
}

/// Ventana *Chat de voz* (`/VOZ`).
#[derive(Default, Clone)]
pub struct VVoz {
    desde: usize,
}

/// Hablar de corrido más que esto suelta la tecla sola: por si quedó trabada (s).
const MAX_HABLAR: f64 = 60.0;
const RECIENTES: usize = 30;

/// Color de cada modo. Los del clan y el grupo, como su chat escrito.
pub fn color_modo(m: u8) -> Color {
    match m {
        modo::SUSURRAR => Color::from_rgba(150, 200, 235, 255),
        modo::GRITAR => Color::from_rgba(255, 140, 70, 255),
        modo::CLAN => crate::mensajes::Destino::Clan.color(),
        modo::GRUPO => crate::mensajes::Destino::Grupo.color(),
        _ => Color::from_rgba(255, 226, 130, 255),
    }
}

/// Parlante con ondas, de 15×11, para dibujar sobre el que habla. `#` contorno, `o` relleno.
const PARLANTE: [&str; 11] = [
    "    ###    #   ",
    "   ##o#  # ##  ",
    "####oo# ##  ## ",
    "#oo#oo#  ##  ##",
    "#oo#oo# # #  ##",
    "#oo#oo# # #  ##",
    "#oo#oo# # #  ##",
    "#oo#oo#  ##  ##",
    "####oo# ##  ## ",
    "   ##o#  # ##  ",
    "    ###    #   ",
];

/// Dibuja el parlante centrado en `x`, con la base en `y`. Las ondas laten con `t`.
pub fn dibujar_parlante(x: f32, y: f32, m: u8, t: f64) {
    let c = color_modo(m);
    let ondas = 1 + ((t * 5.0) as i64).rem_euclid(3) as usize;
    let (x0, y0) = ((x - 7.0).round(), (y - 11.0).round());
    let negro = Color::new(0.0, 0.0, 0.0, 0.85);
    let barra = |bx: f32, alto: f32| {
        let by = y0 + 5.5 - alto / 2.0;
        draw_rectangle(x0 + bx - 1.0, by - 1.0, 4.0, alto + 2.0, negro);
        draw_rectangle(x0 + bx, by, 2.0, alto, c);
    };
    for (j, fila) in PARLANTE.iter().enumerate() {
        for (i, l) in fila.bytes().take(7).enumerate() {
            match l {
                b'#' => draw_rectangle(x0 + i as f32, y0 + j as f32, 1.0, 1.0, negro),
                b'o' => draw_rectangle(x0 + i as f32, y0 + j as f32, 1.0, 1.0, c),
                _ => {}
            }
        }
    }
    for k in 0..ondas {
        barra(9.0 + k as f32 * 4.0, 3.0 + k as f32 * 3.0);
    }
}

impl App {
    /// El hilo de la voz, creándolo si hace falta.
    fn motor_voz(&mut self) -> Option<&Motor> {
        if self.voz.motor.is_none() {
            match Motor::nuevo(aparatos) {
                Ok(m) => {
                    self.voz.motor = Some(m);
                    self.voz.ajustes = None;
                }
                Err(e) => crate::registro::error(&format!("no se pudo iniciar la voz: {e}")),
            }
        }
        self.voz.motor.as_ref()
    }

    /// `PaqueteExtra::Voz`: el servidor tiene voz y ésta es la clave de la sesión.
    pub fn recibir_voz(&mut self, puerto: u16, token: u64, alcances: Alcances) {
        self.voz.sesion = None;
        let ip = self.red.as_ref().and_then(|x| x.ip_servidor());
        let (Some(ip), true) = (ip, puerto != 0) else { return };
        self.voz.sesion = Some(Sesion { alcances, desde: get_time() });
        self.voz.volumenes.clear();
        self.ajustar_voz();
        if let Some(m) = self.motor_voz() {
            m.mandar(Orden::Conectar { servidor: SocketAddr::new(ip, puerto), token, alcances });
        }
        let callados: Vec<String> =
            self.cfg.voz.personas.iter().filter(|p| *p.1 == 0).map(|p| p.0.clone()).take(50).collect();
        for n in callados {
            self.comando_extra(format!("VOZ CALLAR {n}"));
        }
    }

    /// Al salir del juego o cambiar de servidor.
    pub fn desconectar_voz(&mut self) {
        let v = &mut self.voz;
        v.sesion = None;
        v.tecla = None;
        v.volumenes.clear();
        v.estado.hablan.clear();
        v.estado.hablo = None;
        if let Some(m) = &v.motor {
            m.mandar(Orden::Hablar(None));
            m.mandar(Orden::Desconectar);
        }
    }

    /// Le pasa al motor lo elegido en Opciones, si cambió.
    fn ajustar_voz(&mut self) {
        let a = self.cfg.voz.ajustes();
        if self.voz.ajustes.as_ref() == Some(&a) {
            return;
        }
        if let Some(m) = self.motor_voz() {
            m.mandar(Orden::Ajustar(a.clone()));
            self.voz.ajustes = Some(a);
        }
    }

    /// Una vez por cuadro en el juego. `teclado`: las teclas son del juego (no se está escribiendo).
    pub fn atender_voz(&mut self, teclado: bool) {
        let ahora = get_time();
        if self.voz.motor.is_none() {
            return;
        }
        let quiere = self.modo_de_voz(teclado);
        let v = &mut self.voz;
        match quiere {
            None => v.cansada = false,
            Some(_) if v.tecla.is_none() && !v.cansada => v.desde = ahora,
            _ => {}
        }
        v.cansada |= quiere.is_some() && ahora > v.desde + MAX_HABLAR;
        let quiere = quiere.filter(|_| !v.cansada);
        if quiere != v.tecla {
            v.tecla = quiere;
            if let Some(m) = &v.motor {
                m.mandar(Orden::Hablar(quiere));
            }
        }
        if v.sesion.is_some() {
            self.ajustar_voz();
        }
        self.leer_voz(ahora);
        self.mundo.hablan.clear();
        let yo = self.voz.estado.hablo.filter(|_| self.voz.estado.conectado);
        self.mundo.hablan.extend(yo.map(|m| (self.mundo.user_char, m)));
        self.mundo.hablan.extend(self.voz.estado.hablan.iter().map(|h| (h.char_index, h.modo)));
    }

    /// ¿Está apretada una tecla de hablar, y con cuál de los modos?
    fn modo_de_voz(&self, teclado: bool) -> Option<u8> {
        self.voz.sesion?;
        // Con otra ventana de Windows adelante no: miniquad no se entera de que se soltó la tecla.
        if !teclado || !crate::pantalla::ventana_activa() {
            return None;
        }
        let t = &self.cfg.teclas;
        if self.abajo(&t.voz_clan) {
            return Some(modo::CLAN);
        } else if self.abajo(&t.voz_grupo) {
            return Some(modo::GRUPO);
        } else if !self.abajo(&t.voz) {
            return None;
        }
        Some(if is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift) {
            modo::GRITAR
        } else if is_key_down(KeyCode::LeftAlt) || is_key_down(KeyCode::RightAlt) {
            modo::SUSURRAR
        } else {
            modo::HABLAR
        })
    }

    /// Lee el estado del motor, unas veinte veces por segundo.
    fn leer_voz(&mut self, ahora: f64) {
        let Some(m) = &self.voz.motor else { return };
        if ahora < self.voz.leido + 0.05 {
            return;
        }
        self.voz.leido = ahora;
        self.voz.estado = m.estado();
        // Los que hablan y los que ya tienen un volumen puesto: el número de personaje pasa a otro
        // cuando el dueño se va, y no puede heredar el volumen (ni quedar silenciado).
        let hablan: Vec<i16> = self.voz.estado.hablan.iter().map(|h| h.char_index).collect();
        // Por un canal viene el nombre: puede estar en otro mapa.
        let canal: HashMap<i16, String> = (self.voz.estado.hablan.iter())
            .filter(|h| !h.nombre.is_empty())
            .map(|h| (h.char_index, h.nombre.to_string()))
            .collect();
        let mut mirar = hablan.clone();
        mirar.extend(self.voz.volumenes.keys().filter(|c| !hablan.contains(c)));
        for ci in mirar {
            let del_canal = canal.get(&ci);
            let nombre = del_canal.cloned().unwrap_or_else(|| self.nombre_pj(ci));
            let quiere = if nombre.is_empty() { 100 } else { self.cfg.voz.de(&nombre) };
            let v = &mut self.voz;
            if v.volumenes.get(&ci).copied().unwrap_or(100) != quiere {
                if let Some(m) = &v.motor {
                    m.mandar(Orden::VolumenDe(ci, f32::from(quiere) / 100.0));
                }
                if quiere == 100 {
                    v.volumenes.remove(&ci);
                } else {
                    v.volumenes.insert(ci, quiere);
                }
            }
            // La lista no dice quién es un invisible.
            let visible = del_canal.is_some() || self.mundo.personajes.get(&ci).is_some_and(|p| !p.invisible);
            if visible && !nombre.is_empty() && hablan.contains(&ci) {
                v.recientes.retain(|x| x.nombre != nombre);
                v.recientes.insert(0, Reciente { nombre, visto: ahora });
                v.recientes.truncate(RECIENTES);
            }
        }
        // Sin micrófono se avisa una vez, no en cada intento.
        let e = self.voz.estado.error_microfono.clone();
        if e.is_empty() {
            self.voz.avisado.clear();
        } else if self.voz.tecla.is_some() && e != self.voz.avisado {
            self.voz.avisado = e.clone();
            self.aviso(format!("Voz: {e}"));
        }
    }

    /// Abajo a la izquierda de la vista: si estoy hablando y quiénes se oyen.
    pub fn dibujar_voz(&mut self, vista: R) {
        let Some(s) = self.voz.sesion else { return };
        let v = &self.voz;
        let mut y = vista.y + vista.h - 20.0;
        let x = vista.x + 8.0;
        if let Some(m) = v.tecla.or(v.estado.hablo) {
            let nadie = match m {
                modo::CLAN if !self.mundo.personajes.get(&self.mundo.user_char).is_some_and(|p| if self.battle.activo { !p.clan.is_empty() } else { p.nombre.contains('<') }) => {
                    Some("No tenés clan: nadie te oye")
                }
                modo::GRUPO if self.mundo.party.is_empty() => Some("No estás en ningún grupo: nadie te oye"),
                _ => None,
            };
            let (t, c) = if let Some(t) = nadie {
                (t.to_string(), Color::from_rgba(255, 120, 100, 255))
            } else if v.estado.conectado {
                let como = ["Susurrando", "Hablando", "Gritando", "Hablando al clan", "Hablando al grupo"][m.min(4) as usize];
                (como.to_string(), color_modo(m))
            } else if get_time() < s.desde + 5.0 {
                ("Conectando la voz...".to_string(), ui::C_GRIS)
            } else {
                ("El servidor no contesta por voz".to_string(), Color::from_rgba(255, 120, 100, 255))
            };
            // Nivel del micrófono, para saber que está tomando.
            let b = r(x, y + 3.0, 44.0, 8.0);
            self.ui.rect(b, Color::new(0.0, 0.0, 0.0, 0.7));
            self.ui.rect(r(b.x + 1.0, b.y + 1.0, (b.w - 2.0) * v.estado.nivel.clamp(0.0, 1.0), b.h - 2.0), c);
            self.ui.borde(b, ui::C_BORDE_OSCURO);
            self.ui.texto_contorno(&t, x + 50.0, y, 12.0, c, true);
            y -= 16.0;
        }
        for h in v.estado.hablan.iter().take(6) {
            let p = self.mundo.personajes.get(&h.char_index);
            let nombre = match p {
                _ if !h.nombre.is_empty() => {
                    format!("{} ({})", h.nombre, if h.modo == modo::CLAN { "clan" } else { "grupo" })
                }
                Some(p) if !p.invisible => self.nombre_pj(h.char_index),
                _ => String::new(),
            };
            let t = if nombre.is_empty() { "Alguien cerca".to_string() } else { nombre };
            self.ui.texto_contorno(&format!("• {t}"), x, y, 12.0, color_modo(h.modo), false);
            y -= 14.0;
        }
    }

    /// Cambia el volumen de una persona (0 = silenciarla).
    pub fn volumen_de_voz(&mut self, nombre: &str, v: u8) {
        let antes = self.cfg.voz.de(nombre);
        self.cfg.voz.fijar(nombre, v);
        if (antes == 0) != (v == 0) {
            let que = if v == 0 { "CALLAR" } else { "ESCUCHAR" };
            self.comando_extra(format!("VOZ {que} {}", nombre.to_uppercase()));
        }
    }

    /// Texto de cómo está la conexión de voz, y si está bien.
    fn conexion_de_voz(&self) -> (String, bool) {
        let v = &self.voz;
        match (&v.sesion, v.estado.conectado) {
            (None, _) if !self.logged => ("Se conecta al entrar al juego.".into(), true),
            (None, _) => ("Este servidor no tiene chat de voz.".into(), false),
            (Some(_), true) => match v.estado.ping_ms {
                Some(p) => (format!("Conectado ({p} ms)."), true),
                None => ("Conectado.".into(), true),
            },
            (Some(s), false) if get_time() < s.desde + 5.0 => ("Conectando...".into(), true),
            _ => ("El servidor no contesta por voz.".into(), false),
        }
    }

    /// Ventana *Chat de voz*: a quiénes se oyó, con su volumen.
    pub fn v_voz(&mut self) {
        let Some(mut v) = self.v.voz.take() else { return };
        let a = r(170.0, 100.0, 460.0, 400.0);
        let (cerrar, y0) = self.ventana_oscura(a, "Chat de voz");
        let (x, w) = (a.x + 18.0, a.w - 36.0);
        let (t, bien) = self.conexion_de_voz();
        self.cm_texto(&t, r(x, y0, w - 150.0, 24.0), if bien { O_TEXTO } else { ui::C_ROJO }, Alin::Izq);
        let opciones = self.cm_boton(r(x + w - 140.0, y0, 140.0, 24.0), "Opciones de voz", true);

        // Primero los recientes; después los silenciados que no se oyeron.
        let mut filas: Vec<String> = self.voz.recientes.iter().map(|x| x.nombre.clone()).collect();
        for (n, _) in self.cfg.voz.personas.iter().filter(|p| *p.1 == 0) {
            if !filas.iter().any(|x| x.to_uppercase() == *n) {
                filas.push(n.clone());
            }
        }
        const ALTO: f32 = 30.0;
        let f = r(x, y0 + 34.0, w, a.y + a.h - y0 - 34.0 - 40.0);
        let entran = (f.h / ALTO) as usize;
        if f.contiene(self.ui.mouse) && self.ui.rueda != 0.0 {
            v.desde = if self.ui.rueda > 0.0 { v.desde.saturating_sub(1) } else { v.desde + 1 };
        }
        v.desde = v.desde.min(filas.len().saturating_sub(entran));
        if filas.is_empty() {
            let t = "Todavía no habló nadie. Cuando alguien hable, acá podés bajarle el volumen o silenciarlo.";
            for (k, l) in self.ui.envolver(t, w - 20.0, 13.0).iter().enumerate() {
                self.cm_texto(l, r(x, f.y + 20.0 + k as f32 * 18.0, w, 18.0), ui::C_GRIS, Alin::Centro);
            }
        }
        let ahora = get_time();
        for (i, n) in filas.iter().skip(v.desde).take(entran).enumerate() {
            let y = f.y + i as f32 * ALTO;
            self.cm_fila(r(x, y, w, ALTO - 3.0), false);
            let habla = self.voz.recientes.iter().any(|x| x.nombre == *n && ahora < x.visto + 0.5);
            let c = if habla { color_modo(modo::HABLAR) } else { O_TEXTO };
            let corto = self.ui.acortar(n, 150.0, 13.0);
            self.cm_texto(&corto, r(x + 10.0, y, 150.0, ALTO - 3.0), c, Alin::Izq);
            let mut vol = self.cfg.voz.de(n);
            let callado = vol == 0;
            if self.ui.deslizador(r(x + 168.0, y + 6.0, 104.0, 15.0), &mut vol, !callado) && !callado {
                // El 0 es silenciar, que se hace con el botón.
                self.volumen_de_voz(n, vol.max(5));
            }
            let t = if callado { "No lo oís".to_string() } else { format!("{vol}%") };
            self.cm_texto(&t, r(x + 278.0, y, 54.0, ALTO - 3.0), ui::C_GRIS, Alin::Izq);
            if self.cm_boton(r(x + w - 88.0, y + 2.0, 84.0, ALTO - 7.0), if callado { "Escuchar" } else { "Silenciar" }, true) {
                self.volumen_de_voz(n, if callado { 100 } else { 0 });
            }
        }
        let k = self.cfg.teclas.voz.clone();
        let (kc, kg) = (self.cfg.teclas.voz_clan.clone(), self.cfg.teclas.voz_grupo.clone());
        let [s, h, g] = self.voz.sesion.map_or(ao_protocol::voz::ALCANCES, |s| s.alcances);
        self.cm_texto(
            &format!("{k}: hablar ({h} pasos)   Shift+{k}: gritar ({g})   Alt+{k}: susurrar ({s})   {kc}: clan   {kg}: grupo"),
            r(x, a.y + a.h - 36.0, w, 20.0),
            ui::C_GRIS,
            Alin::Centro,
        );
        self.fin_oscuro();
        if cerrar || opciones {
            self.guardar_config();
        } else {
            self.v.voz = Some(v);
        }
        if opciones {
            self.abrir_opciones_voz();
        }
    }

    /// Abre Opciones en la solapa *Voz*.
    pub fn abrir_opciones_voz(&mut self) {
        self.v.opciones = Some(crate::app::VOpciones {
            cfg: self.cfg.clone(),
            pestana: crate::clasica_ventanas::SOLAPA_VOZ,
            ..Default::default()
        });
    }

    /// Solapa *Voz* de Opciones (la misma en las dos interfaces).
    pub(crate) fn op_voz(&mut self, o: &mut crate::app::VOpciones, c: R) {
        // Para la lista de aparatos y la prueba hace falta el motor aunque no se esté jugando.
        if self.voz.motor.is_none() {
            if let Some(m) = self.motor_voz() {
                m.mandar(Orden::Buscar);
            }
        }
        self.leer_voz(get_time());
        if self.voz.estado.microfonos.is_empty() && self.voz.estado.parlantes.is_empty() {
            // Puede que el motor ya estuviera andando y nunca se los hayan pedido.
            if let Some(m) = self.voz.motor.as_ref().filter(|_| (get_time() * 60.0) as i64 % 120 == 0) {
                m.mandar(Orden::Buscar);
            }
        }
        let e = self.voz.estado.clone();
        // Mientras se prueba, lo que se mueve acá se escucha en el momento.
        if self.voz.probando {
            let a = o.cfg.voz.ajustes();
            if self.voz.ajustes.as_ref() != Some(&a) {
                if let Some(m) = &self.voz.motor {
                    m.mandar(Orden::Ajustar(a.clone()));
                }
                self.voz.ajustes = Some(a);
            }
        }
        let v = &mut o.cfg.voz;
        let fila = |app: &mut App, y: f32, t: &str, n: &mut u8, hab: bool| {
            app.ui.texto(t, c.x + 14.0, y + 2.0, 12.0, ui::C_TEXTO);
            app.ui.deslizador(r(c.x + 170.0, y, c.w - 250.0, 18.0), n, hab);
            app.ui.texto(&format!("{n}%"), c.x + c.w - 66.0, y + 2.0, 12.0, ui::C_TEXTO);
        };
        let aparato = |app: &mut App, y: f32, t: &str, lista: &[String], elegido: &mut String| {
            app.ui.texto(t, c.x + 14.0, y + 4.0, 12.0, ui::C_TEXTO);
            let b = r(c.x + 170.0, y, c.w - 184.0, 21.0);
            let nombre = if elegido.is_empty() { "El de Windows" } else { elegido.as_str() };
            let corto = app.ui.acortar(nombre, b.w - 24.0, 12.0);
            if app.ui.boton(b, &corto) {
                *elegido = siguiente(lista, elegido);
            }
            app.ui.ayuda_si(b, "Un clic pasa al siguiente aparato conectado.");
        };

        let f = r(c.x, c.y, c.w, 100.0);
        self.ui.marco(f, "Escuchar");
        self.ui.casilla(f.x + 12.0, f.y + 18.0, "A los que hablan cerca", &mut v.escuchar);
        self.ui.casilla(f.x + 12.0 + f.w / 2.0, f.y + 18.0, "A mi clan y a mi grupo", &mut v.canales);
        fila(self, f.y + 42.0, "Volumen de las voces", &mut v.volumen, v.escuchar || v.canales);
        aparato(self, f.y + 68.0, "Parlantes", &e.parlantes, &mut v.salida);

        let f = r(c.x, c.y + 106.0, c.w, 170.0);
        self.ui.marco(f, "Hablar");
        let k = &o.cfg.teclas.voz;
        let t = if k.is_empty() {
            "Elegí la tecla para hablar en la solapa Controles.".to_string()
        } else {
            let (c, g) = (&o.cfg.teclas.voz_clan, &o.cfg.teclas.voz_grupo);
            format!("Mantené {k}: hablar. Shift+{k}: gritar. Alt+{k}: susurrar. {c}: al clan. {g}: al grupo.")
        };
        self.ui.texto(&t, f.x + 14.0, f.y + 20.0, 12.0, ui::C_TEXTO);
        fila(self, f.y + 42.0, "Volumen del micrófono", &mut v.microfono, true);
        aparato(self, f.y + 68.0, "Micrófono", &e.microfonos, &mut v.entrada);
        self.ui.casilla(f.x + 12.0, f.y + 97.0, "Quitar el ruido de fondo (ventilador, teclado)", &mut v.quitar_ruido);
        let b = r(f.x + 14.0, f.y + 124.0, 150.0, 26.0);
        if self.ui.boton(b, if self.voz.probando { "Terminar la prueba" } else { "Probar el micrófono" }) {
            let p = !self.voz.probando;
            self.probar_voz(p);
        }
        let error = if e.error_microfono.is_empty() { &e.error_parlantes } else { &e.error_microfono };
        if self.voz.probando && !error.is_empty() {
            let ls = self.ui.envolver(error, f.w - 190.0, 11.0);
            for (i, l) in ls.iter().take(3).enumerate() {
                self.ui.texto(l, f.x + 176.0, f.y + 120.0 + i as f32 * 14.0, 11.0, ui::C_ROJO);
            }
        } else if self.voz.probando {
            let n = r(f.x + 176.0, f.y + 124.0, f.w - 190.0, 12.0);
            self.ui.rect(n, Color::new(0.0, 0.0, 0.0, 0.75));
            self.ui.rect(r(n.x + 1.0, n.y + 1.0, (n.w - 2.0) * e.nivel.clamp(0.0, 1.0), n.h - 2.0), color_modo(modo::HABLAR));
            self.ui.texto("Hablá: te tenés que escuchar, y la barra se tiene que mover.", n.x, n.y + 16.0, 11.0, ui::C_GRIS);
        } else {
            self.ui.texto("Para escucharte a vos mismo, sin que te oiga nadie.", f.x + 176.0, f.y + 131.0, 11.0, ui::C_GRIS);
        }

        let y = c.y + 284.0;
        let (t, bien) = self.conexion_de_voz();
        self.ui.texto(&t, c.x + 14.0, y + 6.0, 12.0, if bien { ui::C_TEXTO } else { ui::C_ROJO });
        if self.logged && self.ui.boton(r(c.x + c.w - 164.0, y, 150.0, 24.0), "Volumen por persona") {
            self.v.voz = Some(Default::default());
            o.aceptar = true;
        }
    }

    /// Prende o apaga la prueba del micrófono.
    pub fn probar_voz(&mut self, p: bool) {
        if self.voz.probando == p {
            return;
        }
        self.voz.probando = p;
        if let Some(m) = &self.voz.motor {
            m.mandar(Orden::Probar(p));
        }
        if !p {
            // Vuelve a lo guardado (se haya aceptado o no).
            self.ajustar_voz();
        }
    }

    /// Una vez por cuadro, en cualquier pantalla: la prueba termina al salir de la solapa.
    pub fn cuidar_prueba_de_voz(&mut self) {
        let en_la_solapa =
            self.v.opciones.as_ref().is_some_and(|o| o.pestana == crate::clasica_ventanas::SOLAPA_VOZ);
        if self.voz.probando && !en_la_solapa {
            self.probar_voz(false);
        }
    }
}

/// El aparato que sigue a `elegido` en la lista; después del último, el de Windows ("").
fn siguiente(lista: &[String], elegido: &str) -> String {
    let i = if elegido.is_empty() {
        0
    } else {
        lista.iter().position(|x| x == elegido).map_or(lista.len(), |i| i + 1)
    };
    lista.get(i).cloned().unwrap_or_default()
}

/// Los aparatos de verdad o, en las pruebas, un micrófono que repite un archivo.
fn aparatos() -> Box<dyn ao_voz::dispositivo::Aparatos> {
    if std::env::var_os("COVERAO_PRUEBAS").is_some() {
        if let Some(b) = std::env::var_os("COVERAO_VOZ_MICROFONO").and_then(|p| std::fs::read(p).ok()) {
            // Muestras de 16 bits, mono, 48 kHz, sin cabecera.
            let mic = b.chunks_exact(2).map(|c| f32::from(i16::from_le_bytes([c[0], c[1]])) / 32_768.0).collect();
            return Box::new(ao_voz::dispositivo::simulado::Simulado {
                mic: std::sync::Arc::new(mic),
                ..Default::default()
            });
        }
    }
    ao_voz::dispositivo::del_sistema()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_volumen_de_cada_uno_se_guarda() {
        let mut c = crate::config::Config::default();
        c.voz.fijar("Prysthel", 0);
        c.voz.fijar("Ana", 40);
        c.voz.fijar("Beto", 100);
        let t = toml::to_string(&c).unwrap();
        let d: crate::config::Config = toml::from_str(&t).unwrap();
        assert_eq!((d.voz.de("prysthel"), d.voz.de("ANA"), d.voz.de("Beto")), (0, 40, 100));
        assert_eq!(d.voz.personas.len(), 2);
        // Un archivo de antes de la voz: escuchar prendido, y la tecla V.
        let d: crate::config::Config = toml::from_str("version = 3\n[teclas]\nusar = \"U\"\n").unwrap();
        assert!(d.voz.escuchar && d.voz.canales && d.teclas.voz == "V");
        assert_eq!((d.teclas.voz_clan.as_str(), d.teclas.voz_grupo.as_str()), ("B", "G"));
        let a = d.voz.ajustes();
        assert_eq!((a.volumen, a.ganancia), (1.0, 1.0));
    }

    #[test]
    fn los_aparatos_dan_la_vuelta() {
        let l = ["A".to_string(), "B".to_string()];
        assert_eq!(siguiente(&l, ""), "A");
        assert_eq!(siguiente(&l, "A"), "B");
        assert_eq!(siguiente(&l, "B"), "");
        assert_eq!(siguiente(&l, "desenchufado"), "");
        assert_eq!(siguiente(&[], ""), "");
    }

    #[test]
    fn el_dibujo_del_parlante_es_parejo() {
        assert!(PARLANTE.iter().all(|f| f.len() == 15));
        assert!((0..11).all(|i| PARLANTE[i] == PARLANTE[10 - i]));
    }
}

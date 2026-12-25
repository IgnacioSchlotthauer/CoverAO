//! C-234: los clanes del battle (D-522). La ventana (`/CLAN` o desde "Partidas") tiene dos solapas: el
//! clan propio, con su gente, los que piden entrar y el desafío, y la tabla de todos. El nombre del clan
//! de cada uno se ve abajo del suyo.

use crate::app::{nombre_clase, AlConfirmar, App, Vid};
use crate::oscuro::{O_APAGADO, O_DORADO, O_DORADO_OSC, O_TEXTO, O_TITULO};
use crate::partidas::reloj;
use crate::ui::{r, Alin, OpcCampo, Trazo, R};
use ao_protocol::battle::{estado_desafio, miles, rango_clan, DesafioClan, FilaClan, MiembroClan};
use ao_protocol::PaqueteExtra;
use macroquad::prelude::*;

/// Con la ventana abierta se vuelve a pedir cada tantos segundos.
const REFRESCO: f64 = 10.0;
/// El nombre del clan debajo del de cada personaje.
pub const COLOR_NOMBRE: Color = Color::new(0.62, 0.86, 0.78, 1.0);
/// Un miembro que está jugando.
const CONECTADO: Color = Color::new(0.45, 0.85, 0.45, 1.0);
const FILA: f32 = 20.0;
const FILA_TABLA: f32 = 24.0;

/// Lo que mandó el servidor.
#[derive(Debug, Clone, PartialEq)]
pub struct Clanes {
    propio: String,
    rango: u8,
    logros: Vec<String>,
    miembros: Vec<MiembroClan>,
    pedidos: Vec<String>,
    invitaciones: Vec<String>,
    pedido: String,
    desafio: DesafioClan,
    tabla: Vec<FilaClan>,
    precio: i32,
    maximo: u8,
    lados: [u8; 2],
    reglas: Vec<String>,
    /// Cuándo llegó, para que siga corriendo el reloj del desafío.
    llego: f64,
}

impl Clanes {
    pub fn nuevo(p: PaqueteExtra, ahora: f64) -> Option<(bool, Self)> {
        let PaqueteExtra::BattleClan {
            abrir,
            propio,
            rango,
            logros,
            miembros,
            pedidos,
            invitaciones,
            pedido,
            desafio,
            tabla,
            precio,
            maximo,
            lados,
            reglas,
        } = p
        else {
            return None;
        };
        Some((
            abrir,
            Self { propio, rango, logros, miembros, pedidos, invitaciones, pedido, desafio, tabla, precio, maximo, lados, reglas, llego: ahora },
        ))
    }

    fn manda(&self) -> bool {
        self.rango >= rango_clan::OFICIAL
    }

    /// Los segundos que quedan para aceptar el desafío o para anotarse.
    fn quedan(&self, ahora: f64) -> i32 {
        (self.desafio.segundos as i32 - (ahora - self.llego) as i32).max(0)
    }

    /// Lo que se lee del desafío.
    fn del_desafio(&self, ahora: f64) -> String {
        let d = &self.desafio;
        let (n, t) = (d.por_lado, reloj(self.quedan(ahora)));
        match d.estado {
            estado_desafio::NOS_DESAFIARON => format!("{} los desafía, {n} contra {n}. Hay {t} para contestar.", d.rival),
            estado_desafio::ESPERAMOS => format!("Desafiaron a {}, {n} contra {n}. Tienen {t} para contestar.", d.rival),
            estado_desafio::ANOTANDO => format!(
                "Desafío contra {}, {n} contra {n}. Se anotaron {} de los suyos y {} del otro. Quedan {t}.",
                d.rival, d.anotados[0], d.anotados[1]
            ),
            estado_desafio::JUGANDO => format!("El clan está jugando un desafío contra {}.", d.rival),
            _ if self.manda() => "No hay ningún desafío. Para lanzar uno, elegí un clan en la otra solapa.".into(),
            _ => "No hay ningún desafío. Los lanzan el líder y los oficiales.".into(),
        }
    }
}

/// La ventana abierta.
#[derive(Debug, Clone, Default)]
pub struct VClanes {
    /// Cuándo se pidió por última vez.
    pedido: f64,
    /// La solapa de todos los clanes.
    todos: bool,
    /// El miembro elegido.
    elegido: String,
    scroll: [usize; 3],
    invitar: String,
    fundar: String,
    /// De cuántos por lado es el desafío que se lanza (0: todavía no se tocó).
    lado: u8,
}

fn nombre_rango(n: u8) -> &'static str {
    match n {
        rango_clan::LIDER => "Líder",
        rango_clan::OFICIAL => "Oficial",
        _ => "",
    }
}

/// Hace cuánto que no juega.
fn hace(m: &MiembroClan) -> String {
    match m.dias {
        _ if m.conectado => "Jugando".into(),
        ..=0 => "Hoy".into(),
        1 => "Ayer".into(),
        n => format!("{n} días"),
    }
}

impl App {
    pub fn recibir_clanes(&mut self, p: PaqueteExtra) {
        let ahora = get_time();
        let Some((abrir, c)) = Clanes::nuevo(p, ahora) else { return };
        if abrir && self.v.clanes.is_none() {
            // Al que no tiene clan ni lo invitaron le sirve más ver los que hay.
            let todos = c.propio.is_empty() && c.invitaciones.is_empty() && !c.tabla.is_empty();
            self.v.clanes = Some(VClanes { pedido: ahora, todos, ..Default::default() });
            self.v.al_frente(Vid::Clanes);
        }
        self.battle.clanes = Some(c);
    }

    pub fn v_clanes(&mut self) {
        let Some(mut v) = self.v.clanes.take() else { return };
        let ahora = get_time();
        if ahora - v.pedido > REFRESCO {
            v.pedido = ahora;
            self.comando_extra("CLAN VER");
        }
        let a = r(60.0, 18.0, 680.0, 564.0);
        let (cerrar, y0) = self.ventana_oscura(a, "Clanes del Battle");
        let (x, w) = (a.x + 18.0, a.w - 36.0);
        for (i, t) in ["Mi clan", "Todos los clanes"].into_iter().enumerate() {
            if self.rk_solapa(r(x + i as f32 * 146.0, y0, 140.0, 24.0), t, v.todos == (i == 1)) {
                // Al cambiar se vuelve a pedir: puede haber uno nuevo.
                (v.todos, v.pedido) = (i == 1, f64::MIN);
            }
        }
        let c = r(x, y0 + 34.0, w, a.y + a.h - y0 - 34.0 - 14.0);
        match self.battle.clanes.clone() {
            None => self.cl_texto("Buscando los clanes...", r(c.x, c.y, c.w, 18.0), O_APAGADO, Alin::Centro),
            Some(d) if v.todos => self.cl_todos(c, &d, &mut v),
            Some(d) if d.propio.is_empty() => self.cl_sin_clan(c, &d, &mut v),
            Some(d) => self.cl_mio(c, &d, &mut v, ahora),
        }
        self.fin_oscuro();
        if cerrar || self.ui.escape {
            self.ui.escape = false;
            return;
        }
        self.v.clanes = Some(v);
    }

    // ---------------------------------------------------------------- mi clan

    fn cl_mio(&mut self, c: R, d: &Clanes, v: &mut VClanes, ahora: f64) {
        let mut y = c.y;
        self.ui.texto_caja(&d.propio, r(c.x, y, c.w, 20.0), Alin::Izq, 16.0, COLOR_NOMBRE, true, Trazo::Sombra);
        if let Some(f) = d.tabla.iter().find(|f| f.nombre == d.propio) {
            let t = format!("Semana: {}   Temporada: {}   Elo: {}   Desafíos: {} y {}", miles(f.semana), miles(f.temporada), miles(f.elo), f.ganados, f.perdidos);
            self.cl_texto(&t, r(c.x, y + 2.0, c.w, 18.0), O_TEXTO, Alin::Der);
        }
        y += 22.0;
        if !d.logros.is_empty() {
            let t = self.ui.acortar(&d.logros.join("  ·  "), c.w, 12.0);
            self.cl_texto(&t, r(c.x, y, c.w, 16.0), O_TITULO, Alin::Izq);
            y += 18.0;
        }

        // Los miembros.
        let w = 420.0;
        let abajo = c.y + c.h - 138.0;
        let titulo = format!("Miembros: {} de {}", d.miembros.len(), d.maximo);
        self.etiqueta_oscura(&titulo, c.x, y);
        for (t, x) in [("Semana", 282.0), ("Temporada", 350.0), ("Jugó", 410.0)] {
            self.cl_texto(t, r(c.x + x - 80.0, y, 80.0, 16.0), O_APAGADO, Alin::Der);
        }
        y += 18.0;
        let caja = r(c.x, y, w, abajo - y);
        for (i, f) in self.sb_filas(caja, d.miembros.len(), FILA, &mut v.scroll[0]) {
            let m = &d.miembros[i];
            if m.nombre == v.elegido {
                self.ui.rect(f, Color::new(1.0, 0.85, 0.45, 0.16));
            } else if f.contiene(self.ui.mouse) {
                self.ui.rect(f, Color::new(1.0, 0.9, 0.6, 0.07));
            }
            if self.ui.click && f.contiene(self.ui.mouse) {
                v.elegido = if m.nombre == v.elegido { String::new() } else { m.nombre.clone() };
            }
            let color = if m.nombre.eq_ignore_ascii_case(&self.user.nombre) {
                O_TITULO
            } else if m.conectado {
                O_TEXTO
            } else {
                O_APAGADO
            };
            if m.conectado {
                self.ui.rect(r(f.x + 3.0, f.y + 7.0, 6.0, 6.0), CONECTADO);
            }
            let clase = nombre_clase(m.clase);
            self.cl_texto(&self.ui.acortar(&m.nombre, 118.0, 12.0), r(f.x + 14.0, f.y, 118.0, FILA), color, Alin::Izq);
            let que = match nombre_rango(m.rango) {
                "" => clase.to_string(),
                g => format!("{clase}, {}", g.to_lowercase()),
            };
            self.cl_texto(&self.ui.acortar(&que, 104.0, 12.0), r(f.x + 134.0, f.y, 104.0, FILA), color, Alin::Izq);
            for (t, x) in [(miles(m.semana), 280.0), (miles(m.temporada), 348.0), (hace(m), 408.0)] {
                self.cl_texto(&t, r(f.x + x - 70.0, f.y, 70.0, FILA), color, Alin::Der);
            }
        }

        // A la derecha: lo que se hace con el elegido, los pedidos y salir.
        let (x, dw) = (c.x + w + 14.0, c.w - w - 14.0);
        self.cl_derecha(r(x, c.y + 24.0, dw, abajo - c.y - 24.0), d, v);
        self.cl_desafio(r(c.x, abajo + 10.0, c.w, 60.0), d, ahora);
        let mut y = abajo + 78.0;
        for regla in &d.reglas {
            y = self.cl_regla(regla, c.x, y, c.w, c.y + c.h);
        }
    }

    /// Un renglón de las reglas, con su viñeta. Devuelve dónde sigue el próximo.
    fn cl_regla(&mut self, t: &str, x: f32, mut y: f32, w: f32, hasta: f32) -> f32 {
        for (i, l) in self.ui.envolver(t, w - 12.0, 11.0).iter().enumerate() {
            if y + 13.0 > hasta {
                break;
            }
            if i == 0 {
                self.ui.rect(r(x + 1.0, y + 5.0, 4.0, 4.0), O_DORADO);
            }
            self.ui.texto_caja(l, r(x + 12.0, y, w - 12.0, 13.0), Alin::Izq, 11.0, O_APAGADO, false, Trazo::Sombra);
            y += 13.0;
        }
        y + 1.0
    }

    fn cl_derecha(&mut self, c: R, d: &Clanes, v: &mut VClanes) {
        let mut y = c.y;
        if d.manda() {
            self.etiqueta_oscura("Invitar a uno que esté jugando", c.x, y);
            y += 18.0;
            let o = OpcCampo { clave: false, max: 20, solo_numeros: false };
            self.ui.campo("clanes.invitar", r(c.x, y + 1.0, c.w - 70.0, 22.0), &mut v.invitar, o);
            let n = v.invitar.trim().to_string();
            if self.cl_boton(r(c.x + c.w - 64.0, y, 64.0, 24.0), "Invitar", !n.is_empty()) {
                self.comando_extra(format!("CLAN INVITAR {n}"));
                v.invitar.clear();
            }
            y += 32.0;
            self.etiqueta_oscura(&format!("Piden entrar: {}", d.pedidos.len()), c.x, y);
            y += 18.0;
            let caja = r(c.x, y, c.w, 72.0);
            for (i, f) in self.sb_filas(caja, d.pedidos.len(), 22.0, &mut v.scroll[1]) {
                let n = &d.pedidos[i];
                self.cl_texto(&self.ui.acortar(n, f.w - 72.0, 12.0), r(f.x + 4.0, f.y, f.w - 72.0, 22.0), O_TEXTO, Alin::Izq);
                for (k, (t, que)) in [("Sí", "ACEPTAR"), ("No", "RECHAZAR")].into_iter().enumerate() {
                    if self.cl_boton(r(f.x + f.w - 64.0 + k as f32 * 32.0, f.y + 1.0, 30.0, 20.0), t, true) {
                        self.comando_extra(format!("CLAN {que} {n}"));
                    }
                }
            }
            y += 82.0;
        }
        // Con el elegido.
        if let Some(m) = d.miembros.iter().find(|m| m.nombre == v.elegido) {
            let yo = m.nombre.eq_ignore_ascii_case(&self.user.nombre);
            if !yo && d.manda() {
                self.ui.texto_caja(&self.ui.acortar(&m.nombre, c.w, 13.0), r(c.x, y, c.w, 18.0), Alin::Izq, 13.0, O_TITULO, true, Trazo::Sombra);
                y += 20.0;
                let n = &m.nombre;
                let lider = d.rango == rango_clan::LIDER;
                let oficial = if m.rango == rango_clan::OFICIAL { "Quitar oficial" } else { "Hacer oficial" };
                let medio = (c.w - 6.0) / 2.0;
                if lider && self.cl_boton(r(c.x, y, medio, 24.0), oficial, true) {
                    self.comando_extra(format!("CLAN OFICIAL {n}"));
                }
                let x = if lider { c.x + medio + 6.0 } else { c.x };
                if self.cl_boton(r(x, y, medio, 24.0), "Sacar", d.rango > m.rango) {
                    let t = format!("¿Sacar a {n} del clan? Los puntos que sumó quedan.");
                    self.v.confirmar = Some((t, AlConfirmar::Extra(format!("CLAN ECHAR {n}"))));
                }
                y += 28.0;
                if lider && self.cl_boton(r(c.x, y, c.w, 24.0), "Darle el mando", true) {
                    let t = format!("¿Que {n} sea el líder de {}? Vos quedás como oficial.", d.propio);
                    self.v.confirmar = Some((t, AlConfirmar::Extra(format!("CLAN LIDER {n}"))));
                }
            }
        } else if d.manda() {
            self.cl_texto("Tocá a un miembro para ver", r(c.x, y, c.w, 15.0), O_APAGADO, Alin::Izq);
            self.cl_texto("qué se puede hacer.", r(c.x, y + 15.0, c.w, 15.0), O_APAGADO, Alin::Izq);
        }
        // Irse.
        let y = c.y + c.h - 24.0;
        let lider = d.rango == rango_clan::LIDER;
        let ancho = if lider { (c.w - 6.0) / 2.0 } else { c.w };
        if self.cl_boton(r(c.x, y, ancho, 24.0), "Salir", true) {
            let t = match (lider, d.miembros.len()) {
                (_, 1) => format!("¿Salir de {}? No queda nadie más: el clan se termina.", d.propio),
                (true, _) => format!("¿Salir de {}? El mando pasa a otro miembro.", d.propio),
                _ => format!("¿Salir de {}? Lo que sumaste queda para el clan.", d.propio),
            };
            self.v.confirmar = Some((t, AlConfirmar::Extra("CLAN SALIR".into())));
        }
        if lider && self.cl_boton(r(c.x + ancho + 6.0, y, ancho, 24.0), "Terminar clan", true) {
            let t = format!("¿Terminar {}? Se pierden los puntos, el Elo y el nombre, y no se puede volver atrás.", d.propio);
            self.v.confirmar = Some((t, AlConfirmar::Extra("CLAN DISOLVER SI".into())));
        }
    }

    fn cl_desafio(&mut self, a: R, d: &Clanes, ahora: f64) {
        let hay = d.desafio.estado != estado_desafio::NINGUNO;
        self.ui.rect(a, Color::new(0.0, 0.0, 0.0, 0.45));
        self.ui.borde(a, if hay { O_TITULO } else { O_DORADO_OSC });
        let botones: &[(&str, &str)] = match d.desafio.estado {
            estado_desafio::NOS_DESAFIARON if d.manda() => &[("Aceptar", "DESAFIO SI"), ("Rechazar", "DESAFIO NO")],
            estado_desafio::ESPERAMOS if d.manda() => &[("Cancelar", "DESAFIO NO")],
            estado_desafio::ANOTANDO if d.desafio.anotado && d.manda() => &[("No voy", "NOPELEAR"), ("Suspender", "DESAFIO NO")],
            estado_desafio::ANOTANDO if d.desafio.anotado => &[("No voy", "NOPELEAR")],
            estado_desafio::ANOTANDO if d.manda() => &[("Yo peleo", "PELEAR"), ("Suspender", "DESAFIO NO")],
            estado_desafio::ANOTANDO => &[("Yo peleo", "PELEAR")],
            _ => &[],
        };
        let w = a.w - 20.0 - botones.len() as f32 * 96.0;
        self.ui.texto_caja("Desafío", r(a.x + 10.0, a.y + 5.0, w, 17.0), Alin::Izq, 13.0, O_TITULO, true, Trazo::Sombra);
        for (i, l) in self.ui.envolver(&d.del_desafio(ahora), w, 12.0).iter().take(2).enumerate() {
            self.cl_texto(l, r(a.x + 10.0, a.y + 23.0 + i as f32 * 15.0, w, 15.0), O_TEXTO, Alin::Izq);
        }
        for (i, (t, que)) in botones.iter().enumerate() {
            let x = a.x + a.w - 10.0 - (botones.len() - i) as f32 * 96.0 + 6.0;
            if self.cl_boton(r(x, a.y + 17.0, 90.0, 26.0), t, true) {
                self.comando_extra(format!("CLAN {que}"));
            }
        }
    }

    // ---------------------------------------------------------------- sin clan

    fn cl_sin_clan(&mut self, c: R, d: &Clanes, v: &mut VClanes) {
        let mut y = c.y;
        self.ui.texto_caja("Todavía no estás en ningún clan.", r(c.x, y, c.w, 20.0), Alin::Centro, 14.0, O_TITULO, true, Trazo::Sombra);
        y += 28.0;
        self.etiqueta_oscura("Te invitaron", c.x, y);
        y += 18.0;
        let caja = r(c.x, y, c.w, 100.0);
        for (i, f) in self.sb_filas(caja, d.invitaciones.len(), FILA_TABLA, &mut v.scroll[1]) {
            let n = &d.invitaciones[i];
            self.cl_texto(n, r(f.x + 8.0, f.y, 300.0, f.h), COLOR_NOMBRE, Alin::Izq);
            for (k, (t, que)) in [("Entrar", "ENTRAR"), ("No, gracias", "NOENTRAR")].into_iter().enumerate() {
                if self.cl_boton(r(f.x + f.w - 196.0 + k as f32 * 98.0, f.y + 1.0, 94.0, f.h - 2.0), t, true) {
                    self.comando_extra(format!("CLAN {que} {n}"));
                }
            }
        }
        if d.invitaciones.is_empty() {
            self.cl_texto("Nadie por ahora. En la otra solapa podés pedir entrar a uno.", caja, O_APAGADO, Alin::Centro);
        }
        y += 110.0;
        if !d.pedido.is_empty() {
            let t = format!("Pediste entrar a {}. Lo tienen que aceptar el líder o un oficial.", d.pedido);
            self.cl_texto(&t, r(c.x, y, c.w, 16.0), O_TEXTO, Alin::Izq);
        }
        y += 28.0;
        self.etiqueta_oscura("Fundar uno", c.x, y);
        y += 18.0;
        let o = OpcCampo { clave: false, max: 20, solo_numeros: false };
        self.ui.campo("clanes.fundar", r(c.x, y + 1.0, 260.0, 22.0), &mut v.fundar, o);
        let n = v.fundar.trim().to_string();
        let alcanza = self.battle.barra.monedas >= d.precio;
        let b = r(c.x + 270.0, y, 190.0, 24.0);
        if !alcanza {
            self.ui.ayuda_si(b, "Todavía no te alcanzan las monedas.");
        }
        if self.cl_boton(b, &format!("Fundarlo: {} monedas", miles(d.precio)), alcanza && !n.is_empty()) {
            let t = format!("¿Fundar el clan {n} por {} monedas?", miles(d.precio));
            self.v.confirmar = Some((t, AlConfirmar::Extra(format!("CLAN FUNDAR {n}"))));
        }
        y += 28.0;
        let t = format!("El nombre lleva sólo letras y espacios. Entran hasta {} personajes.", d.maximo);
        self.cl_texto(&t, r(c.x, y, c.w, 16.0), O_APAGADO, Alin::Izq);
        y += 34.0;
        for regla in &d.reglas {
            y = self.cl_regla(regla, c.x, y, c.w, c.y + c.h) + 3.0;
        }
    }

    // ---------------------------------------------------------------- todos

    fn cl_todos(&mut self, c: R, d: &Clanes, v: &mut VClanes) {
        let mut y = c.y;
        let sin = d.propio.is_empty();
        let desafiar = !sin && d.manda();
        if desafiar {
            v.lado = v.lado.clamp(d.lados[0], d.lados[1].max(d.lados[0]));
            self.cl_texto("Desafíos de", r(c.x, y, 74.0, 22.0), O_TEXTO, Alin::Izq);
            if self.cl_boton(r(c.x + 78.0, y, 22.0, 22.0), "-", v.lado > d.lados[0]) {
                v.lado -= 1;
            }
            let t = format!("{0} contra {0}", v.lado);
            self.ui.texto_caja(&t, r(c.x + 102.0, y, 86.0, 22.0), Alin::Centro, 13.0, O_TITULO, true, Trazo::Sombra);
            if self.cl_boton(r(c.x + 190.0, y, 22.0, 22.0), "+", v.lado < d.lados[1]) {
                v.lado += 1;
            }
            y += 30.0;
        }
        let cols = [("Miembros", 236.0), ("Semana", 304.0), ("Temporada", 380.0), ("Elo", 434.0), ("Desafíos", 504.0)];
        self.cl_texto("Clan", r(c.x + 40.0, y, 120.0, 16.0), O_APAGADO, Alin::Izq);
        for (t, x) in cols {
            self.cl_texto(t, r(c.x + x - 80.0, y, 80.0, 16.0), O_APAGADO, Alin::Der);
        }
        self.ui.ayuda_si(r(c.x + 156.0, y, 80.0, 16.0), "Los que están jugando y los que son.");
        self.ui.ayuda_si(r(c.x + 424.0, y, 80.0, 16.0), "Ganados y perdidos en la temporada.");
        y += 18.0;
        let caja = r(c.x, y, c.w, c.y + c.h - y);
        for (i, f) in self.sb_filas(caja, d.tabla.len(), FILA_TABLA, &mut v.scroll[2]) {
            let k = &d.tabla[i];
            let mio = !sin && k.nombre == d.propio;
            if mio {
                self.ui.rect(f, Color::new(1.0, 0.85, 0.45, 0.12));
            }
            let color = if mio { O_TITULO } else { O_TEXTO };
            self.cl_texto(&(i + 1).to_string(), r(f.x, f.y, 26.0, f.h), O_APAGADO, Alin::Der);
            self.cl_texto(&self.ui.acortar(&k.nombre, 130.0, 12.0), r(f.x + 38.0, f.y, 130.0, f.h), color, Alin::Izq);
            let datos = [
                format!("{} de {}", k.conectados, k.miembros),
                miles(k.semana),
                miles(k.temporada),
                miles(k.elo),
                format!("{} y {}", k.ganados, k.perdidos),
            ];
            for (t, (_, x)) in datos.iter().zip(cols) {
                self.cl_texto(t, r(f.x + x - 82.0, f.y, 80.0, f.h), color, Alin::Der);
            }
            let b = r(f.x + f.w - 112.0, f.y + 1.0, 110.0, f.h - 2.0);
            if sin {
                if d.pedido == k.nombre {
                    self.cl_texto("Pediste entrar", b, O_APAGADO, Alin::Centro);
                } else {
                    let invito = d.invitaciones.contains(&k.nombre);
                    let lleno = k.miembros >= d.maximo;
                    let t = if invito { "Entrar" } else if lleno { "Está lleno" } else { "Pedir entrar" };
                    if self.cl_boton(b, t, !lleno) {
                        self.comando_extra(format!("CLAN ENTRAR {}", k.nombre));
                    }
                }
            } else if desafiar && !mio {
                let libre = d.desafio.estado == estado_desafio::NINGUNO;
                if self.cl_boton(b, "Desafiar", libre && k.miembros >= v.lado) {
                    let t = format!("¿Desafiar a {}, {} contra {}?", k.nombre, v.lado, v.lado);
                    self.v.confirmar = Some((t, AlConfirmar::Extra(format!("CLAN DESAFIAR {} {}", v.lado, k.nombre))));
                }
            }
        }
        if d.tabla.is_empty() {
            self.cl_texto("Todavía no hay ninguno. En la otra solapa podés fundar el primero.", caja, O_APAGADO, Alin::Centro);
        }
    }

    fn cl_boton(&mut self, a: R, t: &str, puede: bool) -> bool {
        let si = self.ui.boton_oscuro(a, t, puede);
        if si {
            self.son.wav_nombre("click", 0);
        }
        si
    }

    fn cl_texto(&self, s: &str, a: R, c: Color, al: Alin) {
        self.ui.texto_caja(s, a, al, 12.0, c, false, Trazo::Sombra);
    }
}

/// `clanes [rango] [estado del desafío] [todos]` de la demostración: con datos de mentira.
pub fn demo(app: &mut App, arg: &str) {
    app.battle.activo = true;
    app.battle.barra.monedas = 1800;
    let n: Vec<u8> = arg.split_whitespace().filter_map(|x| x.parse().ok()).collect();
    let n = |i: usize| n.get(i).copied().unwrap_or(0);
    app.recibir_clanes(de_mentira(n(0), n(1), &app.user.nombre));
    if let Some(v) = app.v.clanes.as_mut() {
        (v.pedido, v.todos) = (f64::MAX, n(2) == 1);
        v.elegido = "Morgolock".into();
    }
    for (i, (_, p)) in app.mundo.personajes.iter_mut().enumerate() {
        p.clan = if i % 2 == 0 { "Los Halcones".into() } else { "Lobos".into() };
    }
}

fn de_mentira(rango: u8, desafio: u8, yo: &str) -> PaqueteExtra {
    let con = rango != rango_clan::NINGUNO;
    let m = |nombre: &str, clase, r, conectado, semana, temporada, dias| MiembroClan { nombre: nombre.into(), clase, rango: r, conectado, semana, temporada, dias };
    let otro = |r| if rango == r { rango_clan::MIEMBRO } else { r };
    let fila = |nombre: &str, miembros, conectados, semana, temporada, elo, ganados, perdidos| FilaClan {
        nombre: nombre.into(),
        miembros,
        conectados,
        semana,
        temporada,
        elo,
        ganados,
        perdidos,
    };
    PaqueteExtra::BattleClan {
        abrir: true,
        propio: if con { "Los Halcones".into() } else { String::new() },
        rango,
        logros: if con { vec!["Mejor clan T1".into()] } else { vec![] },
        miembros: if con {
            vec![
                m(yo, 3, rango, true, 41, 388, 0),
                m("Rustico", 9, otro(rango_clan::LIDER), true, 60, 512, 0),
                m("Morgolock", 2, otro(rango_clan::OFICIAL), true, 22, 240, 0),
                m("Prudencia", 7, rango_clan::MIEMBRO, false, 12, 90, 1),
                m("Tomas Alba", 17, rango_clan::MIEMBRO, false, 0, 1104, 12),
            ]
        } else {
            vec![]
        },
        pedidos: if rango >= rango_clan::OFICIAL { vec!["Bernardita".into(), "Fausto el Gris".into()] } else { vec![] },
        invitaciones: if con { vec![] } else { vec!["Lobos".into()] },
        pedido: if con { String::new() } else { "Guardia del Norte".into() },
        desafio: DesafioClan {
            estado: desafio,
            rival: if desafio == 0 { String::new() } else { "Lobos".into() },
            por_lado: 3,
            segundos: 241,
            anotados: [2, 3],
            anotado: false,
        },
        tabla: vec![
            fila("Los Halcones", 5, 3, 135, 2334, 1562, 7, 3),
            fila("Lobos", 9, 4, 180, 2101, 1540, 6, 4),
            fila("Guardia del Norte", 15, 6, 96, 1730, 1488, 3, 5),
            fila("Sombras", 2, 0, 4, 310, 1500, 0, 0),
        ],
        precio: 1500,
        maximo: 15,
        lados: [2, 8],
        reglas: vec![
            "Suman para tu clan: cada muerte que paga de uno de afuera, 1; ganar una arena, 3; una batalla por equipos, 5; un evento o un desafío, 8; y un torneo, 15. Hasta 60 por día cada uno.".into(),
            "Los desafíos son de 2 contra 2 a 8 contra 8 y mueven el Elo de los clanes. Cuentan 2 por día contra el mismo clan.".into(),
            "El clan que más suma en la temporada les da un título a los que aportaron 60 o más.".into(),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lo_que_se_lee() {
        use estado_desafio::*;
        let de = |rango, estado| Clanes::nuevo(de_mentira(rango, estado, "Ana"), 100.0).unwrap().1;
        let c = de(rango_clan::OFICIAL, NOS_DESAFIARON);
        assert!(c.manda() && c.quedan(100.0) == 241 && c.quedan(141.5) == 200 && c.quedan(999.0) == 0);
        assert_eq!(c.del_desafio(101.0), "Lobos los desafía, 3 contra 3. Hay 4:00 para contestar.");
        let c = de(rango_clan::MIEMBRO, ANOTANDO);
        assert!(c.del_desafio(100.0).contains("Se anotaron 2 de los suyos y 3 del otro. Quedan 4:01."), "{}", c.del_desafio(100.0));
        assert!(!c.manda() && c.pedidos.is_empty());
        assert!(de(rango_clan::MIEMBRO, NINGUNO).del_desafio(0.0).contains("Los lanzan el líder"));
        assert!(de(rango_clan::LIDER, NINGUNO).del_desafio(0.0).contains("elegí un clan en la otra solapa"));
        let m = |conectado, dias| hace(&MiembroClan { conectado, dias, ..Default::default() });
        assert_eq!([m(true, 9), m(false, 0), m(false, 1), m(false, 12)], ["Jugando", "Hoy", "Ayer", "12 días"]);
        assert_eq!([0, 1, 2, 3].map(nombre_rango), ["", "", "Oficial", "Líder"]);
    }
}

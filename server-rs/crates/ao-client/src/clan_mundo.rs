//! C-237: la ventana de los clanes del Mundo (D-530). La abren el Maestre de Clanes y el botón "Clanes":
//! los miembros y sus roles, el oro, la bóveda (se arrastra desde el inventario), las mejoras, el
//! registro, los permisos de cada rol y los demás clanes. Sin clan, los que hay y lo que hace falta para
//! fundar uno.

use crate::app::*;
use crate::arrastre::{Destino, Origen};
use crate::datos_juego::miles;
use crate::grilla::{BLANCO, LADO};
use crate::oscuro::{O_APAGADO, O_DORADO, O_DORADO_OSC, O_TEXTO, O_TITULO};
use crate::ui::{self, r, Alin, OpcCampo, Trazo, R};
use ao_protocol::clan::{mejora, movimiento, puede, rol, EnBoveda, Miembro, OtroClan, Permiso, Renglon, Requisito, Ventana, SIN_TOPE};
use ao_protocol::{ClientPacket as C, PaqueteExtra};
use macroquad::prelude::*;

const FILA: f32 = 21.0;
const NOMBRE: Color = crate::clanes::COLOR_NOMBRE;
const BIEN: Color = Color::new(0.45, 0.85, 0.45, 1.0);
const MAL: Color = Color::new(1.0, 0.42, 0.36, 1.0);
/// Columnas de la bóveda del clan y del inventario.
const COLS_CLAN: usize = 10;
const COLS_INV: usize = 6;
const TEXTO: OpcCampo = OpcCampo { clave: false, max: 400, solo_numeros: false };
const NUMERO: OpcCampo = OpcCampo { clave: false, max: 10, solo_numeros: true };

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Solapa {
    #[default]
    Miembros,
    Oro,
    Boveda,
    Mejoras,
    Registro,
    Permisos,
    Clanes,
    Fundar,
}

const CON_CLAN: [(Solapa, &str); 7] = [
    (Solapa::Miembros, "Miembros"),
    (Solapa::Oro, "Oro"),
    (Solapa::Boveda, "Bóveda"),
    (Solapa::Mejoras, "Mejoras"),
    (Solapa::Registro, "Registro"),
    (Solapa::Permisos, "Permisos"),
    (Solapa::Clanes, "Otros clanes"),
];
const SIN_CLAN: [(Solapa, &str); 2] = [(Solapa::Clanes, "Clanes"), (Solapa::Fundar, "Fundar un clan")];

/// Lo que mandó el servidor.
#[derive(Debug, Clone, Default)]
pub struct ClanMundo {
    v: Ventana,
    /// Por lugar (desde 0).
    pub boveda: Vec<Option<EnBoveda>>,
    registro: Vec<Renglon>,
}

/// La ventana abierta.
#[derive(Debug, Clone, Default)]
pub struct VClanMundo {
    solapa: Solapa,
    miembro: String,
    clan: String,
    noticias: String,
    /// Lo que hay escrito en las noticias es del jugador: no lo pisa lo que llega.
    escribio: bool,
    cantidad: String,
    /// Objetos y oro por día de cada rol, como se escriben.
    topes: [[String; 2]; 5],
    scroll: [usize; 4],
    /// Dónde estaba y cuándo pidió la ventana por última vez: al moverse puede quedar lejos del Maestre.
    pedido: (i32, i32, f64),
}

fn tope(v: i32) -> String {
    if v == SIN_TOPE { "sin tope".into() } else { miles(v as i64) }
}

/// Lo que se escribe en el campo de un tope: vacío es sin tope.
fn tope_escrito(v: i32) -> String {
    if v == SIN_TOPE { String::new() } else { v.to_string() }
}

fn tope_leido(s: &str) -> i32 {
    let s = s.trim();
    if s.is_empty() { SIN_TOPE } else { s.parse::<i64>().unwrap_or(0).clamp(0, i32::MAX as i64) as i32 }
}

/// Lo que se lee de cuándo jugó por última vez.
fn visto(m: &Miembro) -> String {
    match m.dias {
        _ if m.conectado => "Jugando".into(),
        ..=0 => "Hoy".into(),
        1 => "Ayer".into(),
        n => format!("{n} días"),
    }
}

fn hace(min: i32) -> String {
    match min {
        ..=0 => "recién".into(),
        1..=59 => format!("{min} min"),
        60..=1439 => format!("{} h", min / 60),
        _ => format!("{} d", min / 1440),
    }
}

/// Un renglón del registro, y si el clan ganó algo (`Some(true)`) o lo perdió.
fn renglon(l: &Renglon) -> (String, Option<bool>) {
    let (q, d, n) = (&l.quien, &l.detalle, miles(l.cantidad as i64));
    match l.que {
        movimiento::DEPOSITO => (format!("{q} guardó {n} {d}"), Some(true)),
        movimiento::RETIRO => (format!("{q} sacó {n} {d}"), Some(false)),
        movimiento::DEPOSITO_ORO => (format!("{q} depositó {n} de oro"), Some(true)),
        movimiento::RETIRO_ORO => (format!("{q} retiró {n} de oro"), Some(false)),
        movimiento::MEJORA => (format!("{q} compró la mejora {d} por {n} de oro"), None),
        movimiento::ENTRO => (format!("{q} entró al clan"), None),
        movimiento::SALIO => (format!("{q} dejó el clan"), None),
        movimiento::ECHADO => (format!("{q} echó a {d}"), None),
        movimiento::ROL => (format!("{q} cambió un rol. {d}"), None),
        movimiento::PERMISOS => (format!("{q} cambió los permisos de {d}"), None),
        _ => (format!("{q}: {d}"), None),
    }
}

impl VClanMundo {
    /// Pone al día los campos con lo que llegó (`de_cero`: también lo que se estaba escribiendo).
    fn al_dia(&mut self, v: &Ventana, de_cero: bool) {
        if de_cero || !self.escribio {
            self.noticias = v.noticias.clone();
            self.escribio = false;
        }
        for (t, p) in self.topes.iter_mut().zip(&v.permisos) {
            *t = [tope_escrito(p.objetos), tope_escrito(p.oro)];
        }
        let solapas: &[(Solapa, &str)] = if v.nombre.is_empty() { &SIN_CLAN } else { &CON_CLAN };
        if !solapas.iter().any(|s| s.0 == self.solapa) {
            self.solapa = solapas[0].0;
        }
    }
}

impl App {
    pub fn recibir_clan_mundo(&mut self, p: PaqueteExtra) {
        match p {
            PaqueteExtra::ClanMundo(d) => {
                let cambio = d.nombre != self.clan_mundo.v.nombre;
                if cambio {
                    self.clan_mundo = ClanMundo::default();
                }
                if self.v.clan_mundo.is_none() && d.abrir {
                    self.v.clan_mundo = Some(VClanMundo::default());
                    self.v.al_frente(Vid::ClanMundo);
                    if let Some(v) = self.v.clan_mundo.as_mut() {
                        v.al_dia(&d, true);
                    }
                } else if let Some(v) = self.v.clan_mundo.as_mut() {
                    v.al_dia(&d, cambio);
                }
                self.clan_mundo.boveda.resize(d.lugares as usize, None);
                self.clan_mundo.v = *d;
            }
            PaqueteExtra::ClanBoveda(cosas) => {
                let n = (self.clan_mundo.v.lugares as usize).max(cosas.iter().map(|c| c.lugar as usize).max().unwrap_or(0));
                let mut b = vec![None; n];
                for c in cosas {
                    if let Some(l) = b.get_mut((c.lugar as usize).wrapping_sub(1)) {
                        *l = Some(c);
                    }
                }
                self.clan_mundo.boveda = b;
            }
            PaqueteExtra::ClanRegistro(l) => self.clan_mundo.registro = l,
            _ => {}
        }
    }

    /// Lo que hay en el lugar `i` (desde 0) de la bóveda del clan, como objeto.
    pub fn objeto_clan(&self, i: usize) -> Option<Item> {
        self.clan_mundo.boveda.get(i)?.as_ref().map(|c| Item {
            obj: c.obj,
            nombre: c.nombre.clone(),
            cantidad: c.cantidad,
            grh: c.grh as i16,
            puede_usar: true,
            ..Default::default()
        })
    }

    pub fn cerrar_clan_mundo(&mut self) {
        if self.v.clan_mundo.take().is_some() {
            self.comando_extra("CLAN CERRAR");
        }
    }

    pub fn v_clan_mundo(&mut self) {
        let Some(mut v) = self.v.clan_mundo.take() else { return };
        let (x, y, ahora) = (self.mundo.user_x, self.mundo.user_y, get_time());
        if (x, y) != (v.pedido.0, v.pedido.1) && ahora - v.pedido.2 > 1.0 {
            v.pedido = (x, y, ahora);
            self.comando_extra("CLAN VER");
        }
        let d = self.clan_mundo.v.clone();
        let sin = d.nombre.is_empty();
        let a = r(44.0, 14.0, 712.0, 572.0);
        let (cerrar, y0) = self.ventana_oscura(a, if sin { "Clanes" } else { &d.nombre });
        let (x, w) = (a.x + 18.0, a.w - 36.0);
        let mut y = y0;
        if !sin {
            let t = format!("Alineación: {}.   Tu rol: {}.", d.alineacion, rol::nombre(d.rol));
            self.cm_texto(&t, r(x, y - 3.0, w - 160.0, 24.0), O_TEXTO, Alin::Izq);
            if d.sede {
                let b = r(x + w - 150.0, y - 3.0, 150.0, 24.0);
                let (t, que) = if d.en_sede { ("Salir de la sede", "CLAN SALIRSEDE") } else { ("Ir a la sede", "CLAN SEDE") };
                let se_puede = d.en_sede || d.cerca;
                if !se_puede {
                    self.ui.ayuda_si(b, "Se entra desde cualquier puesto de Clanes: hay uno cerca del banquero de cada ciudad.");
                }
                if self.cm_boton(b, t, se_puede) {
                    self.comando_extra(que);
                }
            }
            y += 28.0;
            // D-612: un clan de antes, sin ejército.
            if d.alineacion == ao_protocol::clan::SIN_EJERCITO {
                let lider = d.rol == rol::LIDER;
                let t = if lider {
                    "Para sumar gente, pasalo: todos en tu ejército o, antes del 40, de tu bando."
                } else {
                    "No puede sumar gente hasta que el líder lo pase a su ejército."
                };
                self.cm_texto(t, r(x, y - 3.0, w - 160.0, 24.0), O_TITULO, Alin::Izq);
                if lider && self.cm_boton(r(x + w - 150.0, y - 3.0, 150.0, 24.0), "Pasar a mi ejército", true) {
                    self.comando_extra("CLAN EJERCITO");
                }
                y += 28.0;
            }
        }
        let solapas: &[(Solapa, &str)] = if sin { &SIN_CLAN } else { &CON_CLAN };
        let textos: Vec<&str> = solapas.iter().map(|s| s.1).collect();
        if let Some(i) = self.fila_solapas(r(x, y, w, 24.0), 146.0, &textos, solapas.iter().position(|s| s.0 == v.solapa)) {
            v.solapa = solapas[i].0;
            self.ui.foco = None;
            match v.solapa {
                Solapa::Boveda => self.comando_extra("CLAN BOVEDA"),
                Solapa::Registro => self.comando_extra("CLAN REGISTRO"),
                _ => {}
            }
        }
        y += 34.0;
        let c = r(x, y, w, a.y + a.h - y - 14.0);
        match v.solapa {
            Solapa::Miembros => self.cm_miembros(c, &d, &mut v),
            Solapa::Oro => self.cm_oro(c, &d, &mut v),
            Solapa::Boveda => self.cm_boveda(c, &d),
            Solapa::Mejoras => self.cm_mejoras(c, &d),
            Solapa::Registro => self.cm_registro(c, &d, &mut v),
            Solapa::Permisos => self.cm_permisos(c, &d, &mut v),
            Solapa::Clanes => self.cm_clanes(c, &d, &mut v),
            Solapa::Fundar => self.cm_fundar(c, &d),
        }
        self.fin_oscuro();
        self.v.clan_mundo = Some(v);
        if cerrar || self.ui.escape {
            self.ui.escape = false;
            self.ui.foco = None;
            self.cerrar_clan_mundo();
        }
    }

    // ---------------------------------------------------------------- miembros

    fn cm_miembros(&mut self, c: R, d: &Ventana, v: &mut VClanMundo) {
        let w = 420.0;
        let abajo = c.y + c.h - 128.0;
        self.etiqueta_oscura(&format!("Miembros: {} de {}", d.miembros.len(), d.cupo), c.x, c.y);
        for (t, x) in [("Nivel", 346.0), ("Jugó", 410.0)] {
            self.cm_texto(t, r(c.x + x - 80.0, c.y, 80.0, 16.0), O_APAGADO, Alin::Der);
        }
        let caja = r(c.x, c.y + 18.0, w, abajo - c.y - 18.0);
        for (i, f) in self.sb_filas(caja, d.miembros.len(), FILA, &mut v.scroll[0]) {
            let m = &d.miembros[i];
            self.cm_fila(f, m.nombre == v.miembro);
            if self.ui.click && !self.ui.click_usado && f.contiene(self.ui.mouse) {
                v.miembro = if m.nombre == v.miembro { String::new() } else { m.nombre.clone() };
            }
            if m.conectado {
                self.ui.rect(r(f.x + 3.0, f.y + 7.0, 6.0, 6.0), BIEN);
            }
            let color = match m.conectado {
                _ if m.nombre.eq_ignore_ascii_case(&self.user.nombre) => O_TITULO,
                true => O_TEXTO,
                false => O_APAGADO,
            };
            let clase = nombre_clase(m.clase);
            for (t, x, w) in [(m.nombre.as_str(), 14.0, 122.0), (rol::nombre(m.rol), 140.0, 108.0), (clase, 250.0, 66.0)] {
                self.cm_texto(&self.ui.acortar(t, w, 12.0), r(f.x + x, f.y, w, FILA), color, Alin::Izq);
            }
            self.cm_texto(&m.nivel.to_string(), r(f.x + 314.0, f.y, 30.0, FILA), color, Alin::Der);
            self.cm_texto(&visto(m), r(f.x + 344.0, f.y, 64.0, FILA), color, Alin::Der);
        }

        let mio = d.mio();
        let (x, w2) = (c.x + w + 14.0, c.w - w - 14.0);
        let mut y = c.y;
        if mio.puede & puede::SOLICITUDES != 0 {
            self.etiqueta_oscura(&format!("Piden entrar: {}", d.solicitudes.len()), x, y);
            y += 18.0;
            for (i, f) in self.sb_filas(r(x, y, w2, 92.0), d.solicitudes.len(), 22.0, &mut v.scroll[1]) {
                let n = &d.solicitudes[i];
                self.cm_texto(&self.ui.acortar(n, f.w - 112.0, 12.0), r(f.x + 4.0, f.y, f.w - 112.0, 22.0), O_TEXTO, Alin::Izq);
                let b = |k: usize, w: f32| r(f.x + f.w - 104.0 + k as f32 * 36.0, f.y + 1.0, w, 20.0);
                if self.cm_boton(b(0, 34.0), "Ver", true) {
                    self.enviar(C::GuildRequestJoinerInfo { user: n.clone() });
                }
                if self.cm_boton(b(1, 32.0), "Sí", d.miembros.len() < d.cupo as usize) {
                    self.enviar(C::GuildAcceptNewMember { user_name: n.clone() });
                }
                if self.cm_boton(b(2, 32.0), "No", true) {
                    self.enviar(C::GuildRejectNewMember { user_name: n.clone(), reason: "Solicitud rechazada.".into() });
                }
            }
            y += 102.0;
        }
        match d.miembros.iter().find(|m| m.nombre == v.miembro) {
            Some(m) => self.cm_elegido(r(x, y, w2, abajo - y), d, m),
            None => {
                for (i, l) in self.ui.envolver("Tocá a un miembro para ver qué podés hacer con él.", w2, 12.0).iter().enumerate() {
                    self.cm_texto(l, r(x, y + i as f32 * 15.0, w2, 15.0), O_APAGADO, Alin::Izq);
                }
            }
        }

        // Las noticias del clan y la salida.
        let y = abajo + 8.0;
        let edita = mio.puede & puede::NOTICIAS != 0;
        self.etiqueta_oscura("Noticias (se leen al entrar al juego)", c.x, y);
        if edita {
            let antes = v.noticias.clone();
            self.ui.campo("clanm.noticias", r(c.x, y + 18.0, c.w - 96.0, 22.0), &mut v.noticias, TEXTO);
            v.escribio |= antes != v.noticias;
            if self.cm_boton(r(c.x + c.w - 90.0, y + 17.0, 90.0, 24.0), "Guardar", v.escribio) {
                self.enviar(C::GuildUpdateNews { unused: v.noticias.clone() });
                v.escribio = false;
                self.ui.foco = None;
            }
        } else {
            let t = if d.noticias.trim().is_empty() { "No hay ninguna." } else { &d.noticias };
            for (i, l) in self.ui.envolver(t, c.w, 12.0).iter().take(3).enumerate() {
                self.cm_texto(l, r(c.x, y + 18.0 + i as f32 * 15.0, c.w, 15.0), O_TEXTO, Alin::Izq);
            }
        }
        let y = c.y + c.h - 26.0;
        if d.rol >= rol::SEGUNDO {
            if self.cm_boton(r(c.x, y, 130.0, 24.0), "Editar el códex", true) {
                self.v.fundar = Some(VFundar { paso: 2, ..Default::default() });
            }
            if self.cm_boton(r(c.x + 136.0, y, 130.0, 24.0), "Editar la web", true) {
                self.v.fundar = Some(VFundar { paso: 3, ..Default::default() });
            }
        }
        let b = r(c.x + c.w - 150.0, y, 150.0, 24.0);
        if d.rol == rol::LIDER {
            self.ui.ayuda_si(b, "Para irte del clan, primero dejale el mando a otro.\nPara disolverlo, la bóveda y el oro tienen que estar vacíos.");
            if self.cm_boton(b, "Disolver el clan", true) {
                let t = format!("¿Disolver {}? Quedan todos sin clan y no se puede volver atrás.", d.nombre);
                self.v.confirmar = Some((t, AlConfirmar::Extra("CLAN DISOLVER SI".into())));
            }
        } else if self.cm_boton(b, "Salir del clan", true) {
            self.v.confirmar = Some((format!("¿Salir de {}? Lo que guardaste queda para el clan.", d.nombre), AlConfirmar::Comando("/SALIRCLAN".into())));
        }
    }

    /// Lo que se puede hacer con el miembro elegido.
    fn cm_elegido(&mut self, a: R, d: &Ventana, m: &Miembro) {
        let n = &m.nombre;
        self.ui.texto_caja(&self.ui.acortar(n, a.w, 14.0), r(a.x, a.y, a.w, 18.0), Alin::Izq, 14.0, O_TITULO, true, Trazo::Sombra);
        self.cm_texto(rol::nombre(m.rol), r(a.x, a.y + 18.0, a.w, 15.0), O_TEXTO, Alin::Izq);
        if n.eq_ignore_ascii_case(&self.user.nombre) || m.rol >= d.rol {
            return;
        }
        let mio = d.mio();
        // El rol más alto al que lo puede llevar.
        let hasta = match d.rol {
            rol::LIDER => rol::SEGUNDO,
            rol::SEGUNDO => rol::OFICIAL,
            _ => rol::MIEMBRO,
        };
        let puede_cambiar = |de: u8, a: u8| a <= hasta && (de.max(a) > rol::MIEMBRO || mio.puede & puede::ASCENDER != 0);
        let mut y = a.y + 40.0;
        for (que, r2) in [("Ascender a", m.rol + 1), ("Bajar a", m.rol - 1)] {
            if !(rol::RECLUTA..=rol::SEGUNDO).contains(&r2) || !puede_cambiar(m.rol, r2) {
                continue;
            }
            if self.cm_boton(r(a.x, y, a.w, 24.0), &format!("{que} {}", rol::nombre(r2)), true) {
                self.comando_extra(format!("CLAN ROL {r2} {n}"));
            }
            y += 28.0;
        }
        if mio.puede & puede::ECHAR != 0 {
            if self.cm_boton(r(a.x, y, a.w, 24.0), "Echar del clan", true) {
                let t = format!("¿Echar a {n} del clan?");
                self.v.confirmar = Some((t, AlConfirmar::Extra(format!("CLAN ECHAR {n}"))));
            }
            y += 28.0;
        }
        if d.rol == rol::LIDER && self.cm_boton(r(a.x, y, a.w, 24.0), "Dejarle el mando", true) {
            let t = format!("¿Que {n} sea el líder de {}? Vos dejás de serlo.", d.nombre);
            self.v.confirmar = Some((t, AlConfirmar::Extra(format!("CLAN MANDO {n}"))));
        }
    }

    // ---------------------------------------------------------------- oro

    fn cm_oro(&mut self, c: R, d: &Ventana, v: &mut VClanMundo) {
        let mut y = c.y + 6.0;
        self.cm_texto("Oro del clan", r(c.x, y, c.w, 16.0), O_APAGADO, Alin::Centro);
        self.ui.texto_caja(&miles(d.oro as i64), r(c.x, y + 16.0, c.w, 34.0), Alin::Centro, 26.0, O_TITULO, true, Trazo::Sombra);
        y += 66.0;
        let tuyo = match self.v.oro_banco {
            Some(b) => format!("Tenés {} encima y {} en el banco.", miles(self.user.oro as i64), miles(b as i64)),
            None => format!("Tenés {} encima.", miles(self.user.oro as i64)),
        };
        self.cm_texto(&tuyo, r(c.x, y, c.w, 16.0), O_TEXTO, Alin::Centro);
        y += 30.0;
        if self.cm_lejos(c, y, d) {
            return;
        }
        let x = c.x + (c.w - 380.0) / 2.0;
        self.etiqueta_oscura("Cantidad", x, y + 4.0);
        self.ui.campo("clanm.oro", r(x + 70.0, y, 310.0, 24.0), &mut v.cantidad, NUMERO);
        y += 32.0;
        let todo = (self.user.oro as i64 + self.v.oro_banco.unwrap_or(0) as i64).min(i32::MAX as i64);
        let rapidas = [("100.000", 100_000), ("1.000.000", 1_000_000), ("10.000.000", 10_000_000), ("Todo lo mío", todo)];
        for (i, (t, n)) in rapidas.into_iter().enumerate() {
            if self.cm_boton(r(x + i as f32 * 96.0, y, 92.0, 22.0), t, true) {
                v.cantidad = n.to_string();
            }
        }
        y += 34.0;
        let n = v.cantidad.trim().parse::<i64>().unwrap_or(0).clamp(0, i32::MAX as i64);
        let quedan = self.cm_quedan(d, true);
        if self.cm_boton(r(x, y, 187.0, 28.0), "Depositar", n > 0 && n <= todo) {
            self.comando_extra(format!("CLAN DEPOSITAR {n}"));
            v.cantidad.clear();
        }
        let se_puede = n > 0 && n <= d.oro as i64 && quedan.alcanza(n);
        if self.cm_boton(r(x + 193.0, y, 187.0, 28.0), "Retirar", se_puede) {
            self.comando_extra(format!("CLAN RETIRAR {n}"));
            v.cantidad.clear();
        }
        y += 44.0;
        for l in ["Al depositar se usa primero el oro que llevás encima y después el del banco.", &self.cm_cuota(d, true)] {
            for l in self.ui.envolver(l, 480.0, 12.0) {
                self.cm_texto(&l, r(c.x, y, c.w, 16.0), O_APAGADO, Alin::Centro);
                y += 16.0;
            }
            y += 6.0;
        }
    }

    /// Lejos de un Maestre no se toca el oro ni la bóveda: lo dice y devuelve `true`.
    fn cm_lejos(&mut self, c: R, y: f32, d: &Ventana) -> bool {
        if d.cerca {
            return false;
        }
        self.cm_texto("Para guardar o sacar cosas, acercate a un puesto de Clanes.", r(c.x, y, c.w, 16.0), O_TITULO, Alin::Centro);
        self.cm_texto("Hay uno cerca del banquero de cada ciudad y otro en la sede del clan.", r(c.x, y + 18.0, c.w, 16.0), O_APAGADO, Alin::Centro);
        true
    }

    /// Lo que todavía puede sacar hoy (de oro o de objetos).
    fn cm_quedan(&self, d: &Ventana, oro: bool) -> Quedan {
        let p = d.mio();
        let (t, usado) = if oro { (p.oro, d.oro_hoy) } else { (p.objetos, d.objetos_hoy) };
        match t {
            SIN_TOPE => Quedan::SinTope,
            _ if d.espera > 0 => Quedan::Hasta(0),
            t => Quedan::Hasta((t as i64 - usado as i64).max(0)),
        }
    }

    fn cm_cuota(&self, d: &Ventana, oro: bool) -> String {
        let p = d.mio();
        let (t, que) = if oro { (p.oro, "de oro") } else { (p.objetos, "objetos") };
        match self.cm_quedan(d, oro) {
            Quedan::SinTope => "Podés sacar todo lo que quieras.".into(),
            _ if t == 0 => format!("Tu rol ({}) no puede sacar {}.", rol::nombre(d.rol), if oro { "oro" } else { "objetos" }),
            _ if d.espera > 0 => {
                let dias = if d.espera == 1 { "un día".to_string() } else { format!("{} días", d.espera) };
                format!("Vas a poder sacar hasta {} {que} por día. Te falta {dias}: se espera al entrar al clan y al subir de rol.", tope(t))
            }
            Quedan::Hasta(n) => format!("Hoy podés sacar hasta {} {que} más, de {} por día.", miles(n), tope(t)),
        }
    }

    // ---------------------------------------------------------------- bóveda

    fn cm_boveda(&mut self, c: R, d: &Ventana) {
        if d.mio().puede & puede::VER_BOVEDA == 0 {
            let t = format!("Tu rol ({}) no puede ver la bóveda.", rol::nombre(d.rol));
            self.cm_texto(&t, r(c.x, c.y + 60.0, c.w, 16.0), O_APAGADO, Alin::Centro);
            return;
        }
        let usados = self.clan_mundo.boveda.iter().flatten().count();
        let x_inv = c.x + c.w - COLS_INV as f32 * LADO;
        self.etiqueta_oscura(&format!("Bóveda del clan: {usados} de {} lugares", d.lugares), c.x, c.y);
        self.etiqueta_oscura("Tu inventario", x_inv, c.y);
        let y = c.y + 20.0;
        for i in 0..d.lugares as usize {
            let k = r(c.x + (i % COLS_CLAN) as f32 * LADO, y + (i / COLS_CLAN) as f32 * LADO, LADO, LADO);
            let it = self.objeto_clan(i);
            self.cm_casilla(k, it, Origen::Clan(i), Destino::Clan(i), d.cerca);
        }
        for i in 0..self.inv.len() {
            let k = r(x_inv + (i % COLS_INV) as f32 * LADO, y + (i / COLS_INV) as f32 * LADO, LADO, LADO);
            let it = self.inv.get(i).cloned();
            self.cm_casilla(k, it, Origen::Inventario(i), Destino::Inventario(i), d.cerca);
        }
        let y = c.y + c.h - 72.0;
        if self.cm_lejos(c, y, d) {
            return;
        }
        for (i, l) in [
            "Arrastrá de un lado al otro, o hacé doble clic. Con Shift va la pila entera.",
            &self.cm_cuota(d, false),
            "Las flechas, las pociones y lo que vale menos de 1.000 de oro cuentan de a 100; lo demás, de a uno.",
        ]
        .into_iter()
        .enumerate()
        {
            let l = self.ui.acortar(l, c.w, 12.0);
            self.cm_texto(&l, r(c.x, y + i as f32 * 18.0, c.w, 16.0), if i == 1 { O_TEXTO } else { O_APAGADO }, Alin::Izq);
        }
    }

    fn cm_casilla(&mut self, k: R, it: Option<Item>, origen: Origen, destino: Destino, cerca: bool) {
        self.fondo_casillero(k);
        let it = it.filter(|it| !it.vacio());
        if let Some(it) = &it {
            let n = it.cantidad.to_string();
            self.casillero(k, it.grh as i32, &it.nombre, (it.cantidad > 1).then_some((n.as_str(), BLANCO)), it.equipado.then_some("E"), false);
        }
        if cerca {
            self.destino_arrastre(k, destino);
            self.marca_destino(k);
        }
        if !k.contiene(self.ui.mouse) {
            return;
        }
        self.ui.borde(k, O_DORADO);
        let Some(it) = it else { return };
        if self.arrastre.is_none() {
            self.ayuda_item(&it, crate::info_objetos::Lugar::Boveda);
        }
        if cerca && self.ui.click && !self.ui.click_usado {
            self.ui.click_usado = true;
            if self.ui.doble_click {
                self.arrastre = None;
                let que = match origen {
                    Origen::Clan(i) => Cantidad::SacarClan(i as u8 + 1),
                    Origen::Inventario(i) => Cantidad::MeterClan(i as u8 + 1),
                    _ => return,
                };
                // C-265: no `pedir_cantidad_clan`: acá la ventana está sacada de `self.v` y creía que
                // estaba cerrada, así que el doble clic no hacía nada.
                let todo = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
                self.pedir_cantidad(que, todo);
            } else {
                self.empezar_arrastre_objeto(origen);
            }
        }
    }

    // ---------------------------------------------------------------- mejoras

    fn cm_mejoras(&mut self, c: R, d: &Ventana) {
        let t = format!("Se pagan con el oro del clan, que ahora tiene {}. Las compran el líder y el Segundo al mando.", miles(d.oro as i64));
        self.cm_texto(&t, r(c.x, c.y, c.w, 16.0), O_TEXTO, Alin::Izq);
        let ancho = (c.w - 16.0) / 2.0;
        let temas = [
            (mejora::BOVEDA, "Bóveda más grande", d.lugares, "lugares"),
            (mejora::CUPO, "Más miembros", d.cupo, "miembros"),
        ];
        for (i, (que, titulo, hoy, unidad)) in temas.into_iter().enumerate() {
            let a = r(c.x + i as f32 * (ancho + 16.0), c.y + 28.0, ancho, 230.0);
            self.ui.rect(a, Color::new(0.0, 0.0, 0.0, 0.45));
            self.ui.borde(a, O_DORADO_OSC);
            self.ui.texto_caja(titulo, r(a.x, a.y + 10.0, a.w, 20.0), Alin::Centro, 15.0, O_TITULO, true, Trazo::Sombra);
            self.cm_texto(&format!("Hoy: {hoy} {unidad}"), r(a.x, a.y + 34.0, a.w, 16.0), O_TEXTO, Alin::Centro);
            let faltan: Vec<_> = d.mejoras.iter().filter(|e| e.que == que).collect();
            if faltan.is_empty() {
                self.cm_texto("Ya no se puede mejorar más.", r(a.x, a.y + 100.0, a.w, 16.0), BIEN, Alin::Centro);
            }
            for (k, e) in faltan.iter().enumerate() {
                let y = a.y + 62.0 + k as f32 * 24.0;
                let color = if k == 0 { O_TEXTO } else { O_APAGADO };
                self.cm_texto(&format!("{} {unidad}", e.valor), r(a.x + 24.0, y, 120.0, 20.0), color, Alin::Izq);
                self.cm_texto(&format!("{} de oro", miles(e.oro as i64)), r(a.x + 130.0, y, a.w - 154.0, 20.0), color, Alin::Der);
            }
            if let Some(e) = faltan.first() {
                let b = r(a.x + 24.0, a.y + a.h - 44.0, a.w - 48.0, 28.0);
                let (manda, alcanza) = (d.rol >= rol::SEGUNDO, d.oro >= e.oro);
                if !manda {
                    self.ui.ayuda_si(b, "La compran el líder o el Segundo al mando.");
                } else if !alcanza {
                    self.ui.ayuda_si(b, "El clan todavía no tiene ese oro.");
                }
                if self.cm_boton(b, &format!("Pasar a {} {unidad}", e.valor), manda && alcanza) {
                    let t = format!("¿Gastar {} del oro del clan para tener {} {unidad}?", miles(e.oro as i64), e.valor);
                    self.v.confirmar = Some((t, AlConfirmar::Extra(format!("CLAN MEJORAR {que}"))));
                }
            }
        }
    }

    // ---------------------------------------------------------------- registro

    fn cm_registro(&mut self, c: R, d: &Ventana, v: &mut VClanMundo) {
        if d.mio().puede & puede::VER_REGISTRO == 0 {
            let t = format!("Tu rol ({}) no puede ver el registro.", rol::nombre(d.rol));
            self.cm_texto(&t, r(c.x, c.y + 60.0, c.w, 16.0), O_APAGADO, Alin::Centro);
            return;
        }
        let l = std::mem::take(&mut self.clan_mundo.registro);
        let caja = r(c.x, c.y, c.w, c.h);
        for (i, f) in self.sb_filas(caja, l.len(), FILA, &mut v.scroll[2]) {
            let (t, gano) = renglon(&l[i]);
            let color = match gano {
                Some(true) => BIEN,
                Some(false) => Color::new(0.95, 0.72, 0.42, 1.0),
                None => O_TEXTO,
            };
            self.cm_texto(&hace(l[i].hace_min), r(f.x + 4.0, f.y, 52.0, FILA), O_APAGADO, Alin::Der);
            self.cm_texto(&self.ui.acortar(&t, f.w - 74.0, 12.0), r(f.x + 68.0, f.y, f.w - 74.0, FILA), color, Alin::Izq);
        }
        if l.is_empty() {
            self.cm_texto("Todavía no pasó nada.", caja, O_APAGADO, Alin::Centro);
        }
        self.clan_mundo.registro = l;
    }

    // ---------------------------------------------------------------- permisos

    fn cm_permisos(&mut self, c: R, d: &Ventana, v: &mut VClanMundo) {
        let lider = d.rol == rol::LIDER;
        let t = if lider { "Tocá un cuadro para dar o sacar ese permiso." } else { "Los permisos los cambia el líder." };
        self.cm_texto(t, r(c.x, c.y, c.w, 16.0), O_TEXTO, Alin::Izq);
        let (x0, paso) = (c.x + 220.0, 112.0);
        let mut y = c.y + 26.0;
        let roles = rol::RECLUTA..=rol::SEGUNDO;
        for (k, ro) in roles.clone().enumerate() {
            let color = if ro == d.rol { O_TITULO } else { O_TEXTO };
            let n = if ro == rol::SEGUNDO { "Segundo" } else { rol::nombre(ro) };
            self.ui.texto_caja(n, r(x0 + k as f32 * paso, y, paso, 18.0), Alin::Centro, 13.0, color, true, Trazo::Sombra);
        }
        y += 24.0;
        for (i, (bit, t)) in puede::LISTA.into_iter().enumerate() {
            if i % 2 == 0 {
                self.ui.rect(r(c.x, y, c.w, 28.0), Color::new(1.0, 0.9, 0.6, 0.04));
            }
            self.cm_texto(t, r(c.x + 6.0, y, 212.0, 28.0), O_TEXTO, Alin::Izq);
            for (k, ro) in roles.clone().enumerate() {
                let p = d.permisos[ro as usize - 1];
                let mut si = p.puede & bit != 0;
                let q = r(x0 + (k as f32 + 0.5) * paso - 8.0, y + 6.0, 16.0, 16.0);
                self.ui.rect(q, Color::new(0.0, 0.0, 0.0, 0.7));
                self.ui.borde(q, if lider && q.contiene(self.ui.mouse) { O_TITULO } else { O_DORADO_OSC });
                if si {
                    self.ui.rect(r(q.x + 4.0, q.y + 4.0, 8.0, 8.0), BIEN);
                }
                if lider && self.ui.click && !self.ui.click_usado && q.contiene(self.ui.mouse) {
                    self.ui.click_usado = true;
                    si = !si;
                    self.son.wav_nombre("click", 0);
                    self.cm_mandar_permiso(ro, Permiso { puede: if si { p.puede | bit } else { p.puede & !bit }, ..p });
                }
            }
            y += 28.0;
        }
        y += 8.0;
        for (j, t) in ["Objetos que saca por día", "Oro que saca por día"].into_iter().enumerate() {
            self.cm_texto(t, r(c.x + 6.0, y, 212.0, 24.0), O_TEXTO, Alin::Izq);
            for (k, ro) in roles.clone().enumerate() {
                let caja = r(x0 + k as f32 * paso + 6.0, y + 1.0, paso - 12.0, 22.0);
                let p = d.permisos[ro as usize - 1];
                if lider {
                    self.ui.campo(&format!("clanm.tope{j}{k}"), caja, &mut v.topes[ro as usize - 1][j], NUMERO);
                } else {
                    self.cm_texto(&tope(if j == 0 { p.objetos } else { p.oro }), caja, O_TEXTO, Alin::Centro);
                }
            }
            y += 30.0;
        }
        if lider {
            let cambios: Vec<(u8, Permiso)> = roles
                .map(|ro| {
                    let [o, g] = &v.topes[ro as usize - 1];
                    (ro, Permiso { objetos: tope_leido(o), oro: tope_leido(g), ..d.permisos[ro as usize - 1] })
                })
                .filter(|(ro, p)| *p != d.permisos[*ro as usize - 1])
                .collect();
            self.cm_texto("Vacío es sin tope.", r(c.x + 6.0, y + 4.0, 200.0, 24.0), O_APAGADO, Alin::Izq);
            if self.cm_boton(r(c.x + c.w - 160.0, y + 4.0, 154.0, 24.0), "Guardar los topes", !cambios.is_empty()) {
                for (ro, p) in cambios {
                    self.cm_mandar_permiso(ro, p);
                }
                self.ui.foco = None;
            }
            y += 38.0;
        }
        let y = y + 8.0;
        for (i, t) in [
            "Al entrar al clan o subir de rol se esperan unos días antes de poder sacar algo.",
            "El líder puede todo. Entre los otros, cada uno manda sólo sobre los de rol más bajo.",
        ]
        .into_iter()
        .enumerate()
        {
            self.cm_texto(t, r(c.x + 6.0, y + i as f32 * 17.0, c.w, 16.0), O_APAGADO, Alin::Izq);
        }
    }

    fn cm_mandar_permiso(&mut self, ro: u8, p: Permiso) {
        self.comando_extra(format!("CLAN PERMISO {ro} {} {} {}", p.puede, p.objetos, p.oro));
    }

    // ---------------------------------------------------------------- los demás clanes

    fn cm_clanes(&mut self, c: R, d: &Ventana, v: &mut VClanMundo) {
        let sin = d.nombre.is_empty();
        let w = 470.0;
        for (t, x) in [("Clan", 8.0), ("Alineación", 200.0)] {
            self.cm_texto(t, r(c.x + x, c.y, 120.0, 16.0), O_APAGADO, Alin::Izq);
        }
        self.cm_texto("Miembros", r(c.x + 300.0, c.y, 76.0, 16.0), O_APAGADO, Alin::Der);
        let caja = r(c.x, c.y + 18.0, w, c.h - 18.0);
        for (i, f) in self.sb_filas(caja, d.clanes.len(), 24.0, &mut v.scroll[3]) {
            let k = &d.clanes[i];
            self.cm_fila(f, k.nombre == v.clan);
            if self.ui.click && !self.ui.click_usado && f.contiene(self.ui.mouse) {
                v.clan = k.nombre.clone();
            }
            let mio = k.nombre == d.nombre;
            let color = if mio { O_TITULO } else { NOMBRE };
            self.cm_texto(&self.ui.acortar(&k.nombre, 182.0, 12.0), r(f.x + 6.0, f.y, 182.0, f.h), color, Alin::Izq);
            self.cm_texto(&self.ui.acortar(&k.alineacion, 116.0, 12.0), r(f.x + 198.0, f.y, 116.0, f.h), O_TEXTO, Alin::Izq);
            self.cm_texto(&format!("{} de {}", k.miembros, k.cupo), r(f.x + 298.0, f.y, 76.0, f.h), O_TEXTO, Alin::Der);
            let (t, color) = match k.relacion {
                1 => ("En guerra", MAL),
                2 => ("Aliados", BIEN),
                _ if mio => ("El tuyo", O_TITULO),
                _ => ("", O_TEXTO),
            };
            self.cm_texto(t, r(f.x + 382.0, f.y, 74.0, f.h), color, Alin::Der);
        }
        if d.clanes.is_empty() {
            let t = if sin { "Todavía no hay ninguno. Podés fundar el primero." } else { "No hay ninguno." };
            self.cm_texto(t, caja, O_APAGADO, Alin::Centro);
        }
        let (x, w2) = (c.x + w + 14.0, c.w - w - 14.0);
        let mut y = c.y + 18.0;
        let mut boton = |app: &mut App, t: &str, puede: bool| {
            let si = app.cm_boton(r(x, y, w2, 26.0), t, puede);
            y += 31.0;
            si
        };
        let elegido = d.clanes.iter().find(|k| k.nombre == v.clan);
        let n = elegido.map(|k| k.nombre.clone()).unwrap_or_default();
        if boton(self, "Ver detalles", elegido.is_some()) {
            self.enviar(C::GuildRequestDetails { unused: n.clone() });
        }
        if sin {
            if boton(self, "Pedir ingreso", elegido.is_some_and(|k| k.miembros < k.cupo)) {
                self.v.solicitud_clan = Some((n, String::new()));
                self.ui.foco = Some(ui::id("sol.texto"));
            }
        } else if d.rol >= rol::SEGUNDO {
            let otro = elegido.filter(|k| k.nombre != d.nombre);
            if boton(self, "Declarar la guerra", otro.is_some_and(|k| k.relacion != 1)) {
                let t = format!("¿Declararle la guerra a {n}?");
                self.v.confirmar = Some((t, AlConfirmar::Extra(format!("CLAN GUERRA {n}"))));
            }
            if boton(self, "Ofrecer la paz", otro.is_some_and(|k| k.relacion == 1)) {
                self.enviar(C::GuildOfferPeace { guild: n.clone(), proposal: "Propuesta de paz".into() });
            }
            if boton(self, "Ofrecer alianza", otro.is_some_and(|k| k.relacion == 0)) {
                self.enviar(C::GuildOfferAlliance { guild: n, proposal: "Propuesta de alianza".into() });
            }
            for (t, titulo, alianza) in [("Ver las de paz", "Propuestas de paz", false), ("Ver las de alianza", "Propuestas de alianza", true)] {
                if boton(self, t, true) {
                    self.v.lista = Some(VLista { titulo: titulo.into(), items: vec![], sel: None, scroll: 0, tipo: TipoLista::Propuestas { alianza } });
                    self.enviar(if alianza { C::GuildAlliancePropList } else { C::GuildPeacePropList });
                }
            }
        }
    }

    // ---------------------------------------------------------------- fundar

    fn cm_fundar(&mut self, c: R, d: &Ventana) {
        self.etiqueta_oscura("Qué hace falta", c.x, c.y);
        let w = 350.0;
        for (i, q) in d.requisitos.iter().enumerate() {
            let f = r(c.x, c.y + 22.0 + i as f32 * 38.0, w, 36.0);
            self.ui.rect(f, Color::new(0.0, 0.0, 0.0, 0.45));
            self.ui.borde(f, if q.cumple { BIEN } else { O_DORADO_OSC });
            let x = if q.grh > 0 {
                self.grh_ui(q.grh, f.x + 4.0, f.y + 2.0, 32.0, 32.0, WHITE);
                44.0
            } else {
                12.0
            };
            self.cm_texto(&self.ui.acortar(&q.texto, w - x - 84.0, 12.0), r(f.x + x, f.y, w - x - 84.0, f.h), O_TEXTO, Alin::Izq);
            let (t, color) = if q.cumple { ("Listo", BIEN) } else { ("Te falta", MAL) };
            self.cm_texto(t, r(f.x + f.w - 82.0, f.y, 72.0, f.h), color, Alin::Der);
        }
        let (x, w2) = (c.x + w + 20.0, c.w - w - 20.0);
        self.etiqueta_oscura("Un clan, un ejército", x, c.y);
        let mut y = c.y + 22.0;
        for t in [
            "Los clanes son de los que están en la Armada Real, la Milicia o el Caos.",
            "El tuyo va a ser de tu ejército. Entran los de ese ejército y, si todavía no tienen nivel para enlistarse, los de tu bando.",
            "Con los clanes de los otros ejércitos podés hacer alianzas.",
        ] {
            for l in self.ui.envolver(t, w2, 12.0) {
                self.cm_texto(&l, r(x, y, w2, 15.0), O_TEXTO, Alin::Izq);
                y += 15.0;
            }
            y += 7.0;
        }
        y += 6.0;
        let listo = !d.requisitos.is_empty() && d.requisitos.iter().all(|q| q.cumple);
        if self.cm_boton(r(x, y, w2, 30.0), "Fundar el clan", listo) {
            self.enviar(C::GuildFundate { clan_type: ao_protocol::clan::FUNDAR_DE_MI_EJERCITO });
        }
        y += 42.0;
        for l in self.ui.envolver("Después elegís el nombre, la descripción y el códex. El oro y las gemas se gastan recién al terminar.", w2, 12.0) {
            self.cm_texto(&l, r(x, y, w2, 15.0), O_APAGADO, Alin::Izq);
            y += 15.0;
        }
    }

    // ---------------------------------------------------------------- piezas

    pub(crate) fn cm_fila(&mut self, f: R, elegida: bool) {
        if elegida {
            self.ui.rect(f, Color::new(1.0, 0.85, 0.45, 0.16));
        } else if f.contiene(self.ui.mouse) {
            self.ui.rect(f, Color::new(1.0, 0.9, 0.6, 0.07));
        }
    }

    pub(crate) fn cm_boton(&mut self, a: R, t: &str, puede: bool) -> bool {
        let si = self.ui.boton_oscuro(a, t, puede);
        if si {
            self.son.wav_nombre("click", 0);
        }
        si
    }

    pub(crate) fn cm_texto(&self, s: &str, a: R, c: Color, al: Alin) {
        self.ui.texto_caja(s, a, al, 12.0, c, false, Trazo::Sombra);
    }
}

/// Lo que todavía se puede sacar hoy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Quedan {
    SinTope,
    Hasta(i64),
}

impl Quedan {
    fn alcanza(self, n: i64) -> bool {
        match self {
            Quedan::SinTope => true,
            Quedan::Hasta(h) => n <= h,
        }
    }
}

/// `clanm [rol] [solapa] [lejos]` de la demostración: con datos de mentira.
pub fn demo(app: &mut App, arg: &str) {
    let n: Vec<u8> = arg.split_whitespace().filter_map(|x| x.parse().ok()).collect();
    let n = |i: usize| n.get(i).copied().unwrap_or(0);
    for p in de_mentira(n(0), n(2) == 0, &app.user.nombre) {
        app.recibir_clan_mundo(p);
    }
    let sin = app.clan_mundo.v.nombre.is_empty();
    if let Some(v) = app.v.clan_mundo.as_mut() {
        v.solapa = if sin { SIN_CLAN[(n(1) as usize).min(1)].0 } else { CON_CLAN[(n(1) as usize).min(6)].0 };
        v.miembro = "Morgolock".into();
        v.clan = "Lobos del Norte".into();
        v.cantidad = "250000".into();
    }
}

fn de_mentira(ro: u8, cerca: bool, yo: &str) -> Vec<PaqueteExtra> {
    let m = |nombre: &str, r: u8, clase, nivel, conectado, dias| Miembro { nombre: nombre.into(), rol: r, clase, nivel, conectado, dias };
    let otro = |r| if ro == r { rol::MIEMBRO } else { r };
    let k = |nombre: &str, alineacion: &str, miembros, cupo, relacion| OtroClan { nombre: nombre.into(), alineacion: alineacion.into(), miembros, cupo, relacion };
    let q = |texto: &str, grh, cumple| Requisito { texto: texto.into(), grh, cumple };
    let con = ro != rol::NINGUNO;
    let v = Ventana {
        abrir: true,
        cerca,
        nombre: if con { "Los Halcones".into() } else { String::new() },
        alineacion: if ro == rol::LIDER { ao_protocol::clan::SIN_EJERCITO.into() } else { "Milicia".into() },
        rol: ro,
        oro: 12_345_678,
        cupo: 30,
        lugares: 60,
        espera: if ro == rol::MIEMBRO { 2 } else { 0 },
        objetos_hoy: 4,
        oro_hoy: 100_000,
        permisos: ao_protocol::clan::PERMISOS_INICIALES,
        miembros: vec![
            m("Rustico", otro(rol::LIDER), 9, 50, true, 0),
            m("Prudencia", otro(rol::SEGUNDO), 7, 47, false, 1),
            m(yo, ro.max(1), 3, 41, true, 0),
            m("Morgolock", rol::MIEMBRO, 2, 38, true, 0),
            m("Tomas Alba", rol::MIEMBRO, 17, 33, false, 12),
            m("Nacho", rol::RECLUTA, 1, 18, false, 3),
        ],
        solicitudes: vec!["Pepe".into(), "Un Nombre Largo".into()],
        noticias: "El sábado a las 22 vamos por el Coloso de Zafiro. Traigan pociones.".into(),
        mejoras: vec![
            ao_protocol::clan::Escalon { que: mejora::BOVEDA, valor: 80, oro: 60_000_000 },
            ao_protocol::clan::Escalon { que: mejora::CUPO, valor: 40, oro: 10_000_000 },
            ao_protocol::clan::Escalon { que: mejora::CUPO, valor: 50, oro: 60_000_000 },
        ],
        sede: true,
        en_sede: false,
        clanes: vec![
            k("Los Halcones", "Milicia", 6, 30, 0),
            k("Lobos del Norte", "Armada Real", 18, 20, 1),
            k("La Hermandad", "Legión oscura", 9, 20, 2),
            k("Caminantes", "Sin ejército", 20, 20, 0),
        ],
        requisitos: vec![
            q("Estar en la Armada, la Milicia o el Caos", 0, false),
            q("Ser nivel 40", 0, true),
            q("90 skills en Liderazgo (tenés 42)", 0, false),
            q("30.000.000 de oro encima", 0, false),
            q("1 Gema Lunar", 609, true),
        ],
    };
    let e = |lugar, obj, cantidad, grh, nombre: &str| EnBoveda { lugar, obj, cantidad, grh, nombre: nombre.into() };
    let l = |hace_min, que, quien: &str, detalle: &str, cantidad| Renglon { hace_min, que, quien: quien.into(), detalle: detalle.into(), cantidad };
    vec![
        PaqueteExtra::ClanMundo(Box::new(v)),
        PaqueteExtra::ClanBoveda(vec![e(1, 37, 500, 541, "Poción azul"), e(2, 38, 1200, 542, "Poción roja"), e(14, 480, 1, 504, "Arco")]),
        PaqueteExtra::ClanRegistro(vec![
            l(0, movimiento::RETIRO, "Morgolock", "Poción azul", 100),
            l(12, movimiento::DEPOSITO_ORO, "Rustico", "", 1_000_000),
            l(70, movimiento::ROL, "Rustico", "Prudencia: Segundo al mando", 0),
            l(3000, movimiento::ENTRO, "Nacho", "", 0),
        ]),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lo_que_se_lee() {
        let l = |que| Renglon { hace_min: 0, que, quien: "Ana".into(), detalle: "Beto".into(), cantidad: 1500 };
        assert_eq!(renglon(&l(movimiento::RETIRO_ORO)), ("Ana retiró 1.500 de oro".into(), Some(false)));
        assert_eq!(renglon(&l(movimiento::ECHADO)).0, "Ana echó a Beto");
        assert_eq!((hace(0), hace(59), hace(61), hace(3000)), ("recién".into(), "59 min".into(), "1 h".into(), "2 d".into()));
        // Los topes van y vienen: vacío es sin tope.
        for t in [SIN_TOPE, 0, 250_000] {
            assert_eq!(tope_leido(&tope_escrito(t)), t);
        }
        assert_eq!(tope_leido("99999999999"), i32::MAX);
        assert!(Quedan::Hasta(5).alcanza(5) && !Quedan::Hasta(5).alcanza(6));
    }

    #[test]
    fn las_solapas_siguen_al_clan() {
        let mut v = VClanMundo { solapa: Solapa::Boveda, ..Default::default() };
        let mut d = Ventana { nombre: "A".into(), noticias: "hola".into(), ..Default::default() };
        v.al_dia(&d, false);
        assert_eq!((v.solapa, v.noticias.as_str()), (Solapa::Boveda, "hola"));
        // Lo que se está escribiendo no se pisa.
        (v.noticias, v.escribio) = ("chau".into(), true);
        v.al_dia(&d, false);
        assert_eq!(v.noticias, "chau");
        d.nombre.clear();
        v.al_dia(&d, true);
        assert_eq!((v.solapa, v.noticias.as_str()), (Solapa::Clanes, "hola"));
    }
}

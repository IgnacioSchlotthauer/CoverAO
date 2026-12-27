//! C-257: el código por mail al entrar a la cuenta (D-561, `ao-game/src/codigos.rs`).
//!
//! Con la contraseña bien, el servidor pregunta si conoce esta computadora. La marca que la identifica es un número al azar
//! que inventa el cliente, uno por servidor y cuenta: queda en `equipos-conocidos.txt` si el jugador marcó "Recordar", o
//! sólo en memoria hasta cerrar el juego. Si no la conoce, hay que escribir el código que llega por mail.
//!
//! Todo se maneja en Opciones, Cuenta: prenderlo, apagarlo y cambiar el mail.

use std::path::Path;

use ao_protocol::extra::paso_codigo;
use macroquad::prelude::*;

use crate::app::*;
use crate::oscuro::O_APAGADO;
use crate::ui::{self, r, Alin, OpcCampo, Trazo, R};

const ARCHIVO: &str = "equipos-conocidos.txt";
/// Antes de poder pedir otro.
const REENVIAR: f64 = 46.0;
const ANCHO: f32 = 420.0;

/// Cómo está la cuenta, para Opciones.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Estado {
    pub correo: String,
    pub confirmado: bool,
    pub activo: bool,
    pub disponible: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ventana {
    Escribir,
    Confirmar,
    /// Cambiar el mail, desde Opciones.
    Cambiar,
}

#[derive(Default)]
pub struct Codigo {
    ventana: Option<Ventana>,
    para: u8,
    pub estado: Option<Estado>,
    /// Ya se le preguntó al servidor cómo está.
    pedido: bool,
    aviso: String,
    campo: String,
    /// Sin la tilde de "Recordar esta computadora": igual hace falta la contraseña, así que viene puesta.
    no_recordar: bool,
    reenviar: f64,
    /// La marca que se mandó con el código que se está probando.
    probando: Option<String>,
    /// Las que valen hasta cerrar el juego: (servidor y cuenta, marca).
    memoria: Vec<(String, String)>,
}

impl Codigo {
    pub fn abierto(&self) -> bool {
        self.ventana.is_some()
    }

    /// Se cortó la conexión: lo que se estaba escribiendo ya no sirve.
    pub fn sin_conexion(&mut self) {
        (self.ventana, self.estado, self.pedido, self.probando) = (None, None, false, None);
        self.aviso.clear();
        self.campo.clear();
    }
}

fn guardada(archivo: &Path, quien: &str) -> Option<String> {
    std::fs::read_to_string(archivo).ok()?.lines().find_map(|l| {
        let (marca, q) = l.split_once(' ')?;
        (q == quien && marca.len() == 32).then(|| marca.to_string())
    })
}

fn guardar(archivo: &Path, quien: &str, marca: &str) -> std::io::Result<()> {
    let antes = std::fs::read_to_string(archivo).unwrap_or_default();
    let mut t: String = antes.lines().filter(|l| l.split_once(' ').is_some_and(|(_, q)| q != quien)).map(|l| format!("{l}\n")).collect();
    t.push_str(&format!("{marca} {quien}\n"));
    std::fs::write(archivo, t)
}

/// ¿Tiene pinta de mail? El servidor lo revisa mejor.
fn parece_mail(m: &str) -> bool {
    m.split_once('@').is_some_and(|(u, d)| !u.is_empty() && d.contains('.') && !d.starts_with('.') && !d.ends_with('.')) && !m.contains(char::is_whitespace)
}

impl App {
    /// De qué servidor y qué cuenta es la marca.
    fn equipo_de(&self) -> String {
        format!("{} {}", self.sello.direccion(), self.cuenta.trim().to_uppercase())
    }

    pub fn recibir_codigo(&mut self, paso: u8, para: u8, estado: Estado, aviso: String) {
        self.codigo.para = para;
        self.codigo.aviso = aviso;
        self.codigo.estado = Some(estado);
        match paso {
            paso_codigo::CERRAR => {
                if let Some(m) = self.codigo.probando.take().filter(|_| para <= 1) {
                    let quien = self.equipo_de();
                    if !self.codigo.no_recordar {
                        if let Err(e) = guardar(&self.ruta_cfg.with_file_name(ARCHIVO), &quien, &m) {
                            crate::registro::error(&format!("no se pudo recordar esta computadora: {e}"));
                        }
                    }
                    self.codigo.memoria.retain(|(q, _)| *q != quien);
                    self.codigo.memoria.push((quien, m));
                }
                self.codigo_ventana(None);
            }
            paso_codigo::EQUIPO => {
                let quien = self.equipo_de();
                let m = self.codigo.memoria.iter().find(|(q, _)| *q == quien).map(|(_, m)| m.clone());
                match m.or_else(|| guardada(&self.ruta_cfg.with_file_name(ARCHIVO), &quien)) {
                    Some(m) => self.comando_con_clave(format!("EQUIPO {m}")),
                    None => self.comando_con_clave("CODIGO ENVIAR".into()),
                }
            }
            paso_codigo::ESCRIBIR => {
                if self.codigo.ventana != Some(Ventana::Escribir) {
                    self.codigo_ventana(Some(Ventana::Escribir));
                    self.codigo.reenviar = get_time() + REENVIAR;
                }
                self.codigo.probando = None;
                self.codigo.campo.clear();
            }
            paso_codigo::CONFIRMAR => {
                if self.codigo.ventana != Some(Ventana::Confirmar) {
                    self.codigo_ventana(Some(Ventana::Confirmar));
                }
            }
            _ => {
                // El error de cambiar el mail se ve en su ventana; lo demás, en un cartel.
                if self.codigo.ventana != Some(Ventana::Cambiar) {
                    self.codigo_ventana(None);
                    let m = std::mem::take(&mut self.codigo.aviso);
                    if !m.is_empty() {
                        self.mensaje(m);
                    }
                }
            }
        }
    }

    fn codigo_ventana(&mut self, v: Option<Ventana>) {
        self.codigo.ventana = v;
        self.codigo.campo.clear();
        self.ui.foco = v.map(|_| ui::id("codigo.campo"));
    }

    fn codigo_probar(&mut self) {
        let c = self.codigo.campo.trim().to_string();
        if c.len() != 6 {
            self.codigo.aviso = "El código tiene seis números.".into();
            return;
        }
        if self.codigo.para > 1 {
            return self.comando_con_clave(format!("CODIGO {c}"));
        }
        let marca: String = match ao_protocol::sellado::azar::<16>() {
            Ok(b) => ao_protocol::sellado::a_hex(&b),
            Err(e) => {
                crate::registro::error(&format!("sin números al azar: {e}"));
                return self.comando_con_clave(format!("CODIGO {c}"));
            }
        };
        self.comando_con_clave(format!("CODIGO {c} {marca} {}", u8::from(!self.codigo.no_recordar)));
        self.codigo.probando = Some(marca);
    }

    fn renglones(&self, t: &str, x: f32, y: f32, w: f32, color: Color) -> f32 {
        let v = self.ui.envolver(t, w, 12.0);
        for (i, l) in v.iter().enumerate() {
            self.ui.texto_caja(l, r(x, y + i as f32 * 15.0, w, 15.0), Alin::Izq, 12.0, color, false, Trazo::Sombra);
        }
        y + v.len() as f32 * 15.0
    }

    /// La ventana del código, encima de cualquier pantalla.
    pub fn dialogo_codigo(&mut self) {
        let Some(v) = self.codigo.ventana else { return };
        self.ui.rect(r(0.0, 0.0, ui::ANCHO, ui::ALTO), Color::new(0.0, 0.0, 0.0, 0.55));
        let estado = self.codigo.estado.clone().unwrap_or_default();
        let (titulo, texto) = match v {
            Ventana::Escribir => {
                let que = ["entrar desde esta computadora", "confirmar tu mail", "cambiar el mail", "apagar el código por mail"];
                let que = que[usize::from(self.codigo.para).min(3)];
                (
                    "Código por mail",
                    format!("Para {que}, escribí los seis números que te mandamos a {}. Si no te llegan, mirá en correo no deseado.", estado.correo),
                )
            }
            Ventana::Confirmar if estado.correo.is_empty() => (
                "Protegé tu cuenta",
                "Con un código por mail nadie entra a tu cuenta desde otra computadora, aunque sepa tu contraseña. Escribí tu mail para activarlo.".to_string(),
            ),
            Ventana::Confirmar => (
                "Protegé tu cuenta",
                format!(
                    "Con un código por mail nadie entra a tu cuenta desde otra computadora, aunque sepa tu contraseña. Tu mail es {}. Si está bien, dejá el campo vacío; si no, escribí el correcto.",
                    estado.correo
                ),
            ),
            Ventana::Cambiar => ("Cambiar el mail", format!("Primero te mandamos un código a {} y después otro al mail nuevo.", estado.correo)),
        };
        let renglones = self.ui.envolver(&texto, ANCHO - 56.0, 12.0).len() as f32;
        let alto = if v == Ventana::Escribir { 218.0 } else { 196.0 } + renglones * 15.0;
        let a = r(((800.0 - ANCHO) / 2.0).round(), ((600.0 - alto) / 2.0).round(), ANCHO, alto);
        let (mut cerrar, y0) = self.ventana_oscura(a, titulo);
        let (x, w) = (a.x + 28.0, a.w - 56.0);
        let mut y = self.renglones(&texto, x, y0, w, O_APAGADO) + 10.0;
        self.etiqueta_oscura(if v == Ventana::Escribir { "Código" } else { "Mail" }, x, y);
        let mut campo = std::mem::take(&mut self.codigo.campo);
        let antes = campo.len();
        let escribir = v == Ventana::Escribir;
        let ancho = if escribir { 120.0 } else { w };
        let opc = OpcCampo { clave: false, max: if escribir { 6 } else { 100 }, solo_numeros: escribir };
        let mut listo = self.ui.campo("codigo.campo", r(x, y + 17.0, ancho, 24.0), &mut campo, opc);
        if campo.len() != antes {
            self.codigo.aviso.clear();
        }
        self.codigo.campo = campo;
        if escribir {
            let falta = self.codigo.reenviar - get_time();
            let t = if falta > 0.0 { format!("Mandar otro ({falta:.0})") } else { "Mandar otro".into() };
            if self.ui.boton_ex(r(x + w - 150.0, y + 16.0, 150.0, 26.0), &t, falta <= 0.0) {
                self.comando_con_clave("CODIGO ENVIAR".into());
                self.codigo.reenviar = get_time() + REENVIAR;
            }
        }
        y += 50.0;
        if escribir && self.codigo.para <= 1 {
            let mut si = !self.codigo.no_recordar;
            self.ui.casilla(x, y, "Recordar esta computadora por 60 días", &mut si);
            self.codigo.no_recordar = !si;
        }
        y += if escribir { 22.0 } else { 4.0 };
        if !self.codigo.aviso.is_empty() {
            let m = self.codigo.aviso.clone();
            self.aviso_oscuro(&m, r(x, y, w, 26.0), 0);
        }
        let yb = a.y + a.h - 48.0;
        let mut no_quiero = false;
        let no = match v {
            Ventana::Escribir => {
                let no = self.ui.boton(r(x, yb, 120.0, 30.0), "Cancelar");
                listo |= self.ui.boton(r(x + w - 150.0, yb, 150.0, 30.0), ["Entrar", "Confirmar", "Seguir", "Apagar"][usize::from(self.codigo.para).min(3)]);
                no
            }
            Ventana::Confirmar => {
                let no = self.ui.boton(r(x, yb, 96.0, 30.0), "Ahora no");
                no_quiero = self.ui.boton(r(x + 104.0, yb, 110.0, 30.0), "No lo quiero");
                listo |= self.ui.boton(r(x + w - 142.0, yb, 142.0, 30.0), "Mandar código");
                no
            }
            Ventana::Cambiar => {
                let no = self.ui.boton(r(x, yb, 120.0, 30.0), "Cancelar");
                listo |= self.ui.boton(r(x + w - 150.0, yb, 150.0, 30.0), "Mandar código");
                no
            }
        };
        cerrar |= no || self.ui.escape;
        self.fin_oscuro();
        self.ui.click_usado = true;
        self.ui.escape = false;
        if cerrar {
            self.codigo_ventana(None);
            if escribir {
                self.comando_con_clave("CODIGO CANCELAR".into());
                if self.codigo.para == 0 {
                    self.desconectar();
                    self.volver_al_login();
                }
            }
        } else if no_quiero {
            self.comando_con_clave("CODIGOMAIL NO".into());
        } else if listo && escribir {
            self.codigo_probar();
        } else if listo {
            let m = self.codigo.campo.trim().to_string();
            if m.is_empty() && v == Ventana::Confirmar && !estado.correo.is_empty() {
                self.comando_con_clave("MAILCUENTA ACTUAL".into());
            } else if parece_mail(&m) {
                self.comando_con_clave(format!("MAILCUENTA {m}"));
            } else {
                self.codigo.aviso = "Escribí tu mail completo, por ejemplo nombre@gmail.com.".into();
            }
        }
    }

    /// El recuadro de Opciones, Cuenta.
    pub(crate) fn op_codigo(&mut self, f: R) {
        self.ui.marco(f, "Código por mail");
        let jugando = self.pantalla == Pantalla::Juego && self.logged;
        if jugando && !self.codigo.pedido && !self.battle.activo {
            self.codigo.pedido = true;
            self.comando_con_clave("MAILCUENTA".into());
        }
        let e = self.codigo.estado.clone().unwrap_or_default();
        let texto = if self.battle.activo {
            "Se cambia entrando al mundo, no desde el Battlemap.".into()
        } else if !jugando {
            "Entrá al juego con un personaje para verlo o cambiarlo.".into()
        } else if !e.disponible {
            "Este servidor todavía no manda mails.".into()
        } else if e.confirmado && e.activo {
            format!("Prendido. Desde una computadora nueva se pide un código que llega a {}.", e.correo)
        } else if e.confirmado {
            format!("Apagado. Alcanza con la contraseña para entrar. Tu mail es {}.", e.correo)
        } else {
            "Apagado: falta confirmar tu mail. Alcanza con la contraseña para entrar.".into()
        };
        for (k, l) in self.ui.envolver(&texto, f.w - 28.0, 12.0).iter().enumerate().take(2) {
            self.ui.texto(l, f.x + 14.0, f.y + 22.0 + k as f32 * 15.0, 12.0, ui::C_TEXTO);
        }
        let anda = jugando && e.disponible && !self.battle.activo;
        let y = f.y + 58.0;
        if self.ui.boton_ex(r(f.x + 14.0, y, 170.0, 26.0), if e.activo && e.confirmado { "Apagar" } else { "Prender" }, anda) {
            self.comando_con_clave(format!("CODIGOMAIL {}", if e.activo && e.confirmado { "NO" } else { "SI" }));
        }
        if self.ui.boton_ex(r(f.x + 194.0, y, 170.0, 26.0), "Cambiar el mail", anda && e.confirmado) {
            self.codigo.aviso.clear();
            self.codigo_ventana(Some(Ventana::Cambiar));
        }
        let nota = "Si prestás la cuenta podés apagarlo, o pasarle el código a quien entra.";
        self.ui.texto(nota, f.x + 14.0, y + 34.0, 11.0, ui::C_GRIS);
    }

    /// Para ver las ventanas sin un servidor que mande mails (`/PROBARVENTANA CODIGO n`).
    pub(crate) fn probar_codigo(&mut self, n: &str) {
        let e = Estado { correo: "j***@g***.com".into(), confirmado: n != "3", activo: true, disponible: true };
        let aviso = if n == "5" { "El código no es ese. Te quedan 4 intentos." } else { "" };
        self.codigo.pedido = true;
        match n {
            "3" => self.recibir_codigo(paso_codigo::CONFIRMAR, 0, e, String::new()),
            "4" => {
                self.recibir_codigo(paso_codigo::ESTADO, 0, e, String::new());
                self.codigo_ventana(Some(Ventana::Cambiar));
            }
            "6" => self.recibir_codigo(paso_codigo::ESTADO, 0, e, String::new()),
            _ => self.recibir_codigo(paso_codigo::ESCRIBIR, 0, e, aviso.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recuerda_una_marca_por_cuenta() {
        let p = std::env::temp_dir().join(format!("coverao-equipos-{}.txt", std::process::id()));
        let _ = std::fs::remove_file(&p);
        let (a, b, c) = ("a".repeat(32), "b".repeat(32), "c".repeat(32));
        assert_eq!(guardada(&p, "srv:1 ANA"), None);
        guardar(&p, "srv:1 ANA", &a).unwrap();
        guardar(&p, "srv:1 MI CUENTA", &b).unwrap();
        guardar(&p, "srv:1 ANA", &c).unwrap();
        assert_eq!((guardada(&p, "srv:1 ANA"), guardada(&p, "srv:1 MI CUENTA"), guardada(&p, "srv:2 ANA")), (Some(c), Some(b), None));
        std::fs::write(&p, "corta srv:1 ANA\n").unwrap();
        assert_eq!(guardada(&p, "srv:1 ANA"), None);
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn mails() {
        assert!(parece_mail("a@b.com"));
        for m in ["", "a", "@b.com", "a@b", "a@.com", "a@b.", "a b@c.com"] {
            assert!(!parece_mail(m), "{m}");
        }
    }
}

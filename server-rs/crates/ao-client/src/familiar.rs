//! Panel del familiar (D-350, C-190), como `frmFamiliar` de CoverAO Expansiones: retrato y
//! nombre a la izquierda; nivel, golpe y las barras de experiencia y salud a la derecha;
//! "Habilidades especiales" abajo, y los botones Invocar / Retirar.
//!
//! El servidor manda `PaqueteExtra::Familiar` al entrar y cada vez que algo cambia; con
//! `abrir` (al escribir `/FAMILIAR`) abre la ventana. Los botones contestan con `Comando`
//! "FAMILIAR INVOCAR" / "FAMILIAR RETIRAR" (el mismo casteo de 3 s que el hechizo "Llamado al
//! familiar"). Se abre con `/FAMILIAR` o desde el menú de la pluma del chat en la clásica.

use macroquad::prelude::*;

use crate::app::*;
use crate::clasica_ventanas::{centrado, sub};
use crate::ui;
use ao_protocol::extra::{estado_familiar, InfoFamiliar};

/// La ventana abierta.
#[derive(Debug, Clone, Default)]
pub struct VFamiliar;

/// Qué botones se pueden apretar: (Invocar, Retirar).
pub fn botones_familiar(d: &InfoFamiliar) -> (bool, bool) {
    match d.estado {
        estado_familiar::RETIRADO => (true, false),
        estado_familiar::INVOCADO => (false, true),
        _ => (false, false),
    }
}

/// Estado en palabras.
pub fn texto_estado(d: &InfoFamiliar) -> &'static str {
    match d.estado {
        estado_familiar::SIN_FAMILIAR => "Sólo magos, druidas y cazadores tienen familiar.",
        estado_familiar::RETIRADO => "Descansando",
        estado_familiar::INVOCADO => "A tu lado",
        estado_familiar::INVOCANDO => "Acudiendo a tu llamado...",
        estado_familiar::MUERTO => "Incapacitado: llévalo a la Veterinaria",
        _ => "",
    }
}

/// Textos de las barras: ("exp/siguiente", "vida/máxima").
pub fn textos_barras(d: &InfoFamiliar) -> (String, String) {
    let exp = if d.exp_siguiente > 0 { format!("{}/{}", d.exp, d.exp_siguiente) } else { "Nivel máximo".to_string() };
    (exp, format!("{}/{}", d.min_hp.max(0), d.max_hp))
}

/// Corta `t` en renglones de como mucho `max` caracteres (por palabras).
pub fn renglones(t: &str, max: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut linea = String::new();
    for p in t.split_whitespace() {
        if !linea.is_empty() && linea.chars().count() + 1 + p.chars().count() > max {
            out.push(std::mem::take(&mut linea));
        }
        if !linea.is_empty() {
            linea.push(' ');
        }
        linea.push_str(p);
    }
    if !linea.is_empty() {
        out.push(linea);
    }
    out
}

impl App {
    /// `/FAMILIAR`: abre la ventana y pide el estado al servidor.
    pub fn abrir_familiar(&mut self) {
        self.v.familiar = Some(VFamiliar);
        self.comando_extra("FAMILIAR");
    }

    pub fn v_familiar(&mut self) {
        use crate::ui::r;
        let Some(v) = self.v.familiar.take() else { return };
        let a = centrado(420.0, 330.0);
        if self.ventana(a, "Familiar") || self.ui.escape {
            self.ui.escape = false;
            self.ui.foco = None;
            return;
        }
        let d = self.v.datos_familiar.clone().unwrap_or_default();
        // Retrato.
        let caja = sub(a, 14.0, 12.0, 130.0, 150.0);
        self.ui.rect(caja, Color::from_rgba(12, 28, 30, 255));
        self.ui.borde(caja, ui::C_BORDE_OSCURO);
        if d.cuerpo > 0 {
            let dentro = r(caja.x + 2.0, caja.y + 2.0, caja.w - 4.0, caja.h - 4.0);
            self.dibujar_criatura_en(d.cuerpo as i32, d.cabeza as i32, dentro, dentro);
        }
        let n = sub(a, 14.0, 168.0, 130.0, 22.0);
        self.ui.rect(n, Color::new(0.0, 0.0, 0.0, 0.35));
        let nombre = if d.nombre.is_empty() { "-".to_string() } else { d.nombre.clone() };
        self.ui.texto_caja(&nombre, n, ui::Alin::Centro, 12.0, BLACK, true, ui::Trazo::Plano);
        self.ui.texto_caja(&d.tipo, sub(a, 14.0, 190.0, 130.0, 16.0), ui::Alin::Centro, 10.0, ui::C_GRIS, false, ui::Trazo::Plano);
        // Datos.
        let x = 160.0;
        self.ui.texto(&format!("Nivel: {}", d.nivel), a.x + x, a.y + 14.0, 13.0, BLACK);
        self.ui.texto(&format!("Golpe: {}/{}", d.min_hit, d.max_hit), a.x + x, a.y + 36.0, 13.0, BLACK);
        let (texp, thp) = textos_barras(&d);
        self.ui.texto("Experiencia", a.x + x, a.y + 62.0, 12.0, BLACK);
        let max_exp = if d.exp_siguiente > 0 { d.exp_siguiente as f32 } else { 1.0 };
        let val_exp = if d.exp_siguiente > 0 { d.exp as f32 } else { 1.0 };
        self.ui.barra(sub(a, x, 78.0, 244.0, 16.0), val_exp, max_exp, Color::from_rgba(200, 170, 40, 255), &texp);
        self.ui.texto("Salud", a.x + x, a.y + 104.0, 12.0, BLACK);
        self.ui.barra(sub(a, x, 120.0, 244.0, 16.0), d.min_hp.max(0) as f32, d.max_hp.max(1) as f32, Color::from_rgba(190, 30, 30, 255), &thp);
        self.ui.texto(texto_estado(&d), a.x + x, a.y + 146.0, 11.0, ui::C_GRIS);
        // Botones.
        let (inv, ret) = botones_familiar(&d);
        if self.ui.boton_ex(sub(a, x, 166.0, 118.0, 24.0), "Invocar", inv) {
            self.comando_extra("FAMILIAR INVOCAR");
        }
        if self.ui.boton_ex(sub(a, x + 126.0, 166.0, 118.0, 24.0), "Retirar", ret) {
            self.comando_extra("FAMILIAR RETIRAR");
        }
        // Habilidades especiales.
        let f = sub(a, 8.0, 214.0, a.w - 16.0, 106.0);
        self.ui.marco(f, "Habilidades especiales");
        let mut y = f.y + 20.0;
        for l in renglones(&d.habilidad, 62) {
            self.ui.texto(&l, f.x + 10.0, y, 11.0, BLACK);
            y += 14.0;
        }
        self.ui.texto("/FAMILIAR NOMBRE x pone el nombre (una vez).", f.x + 10.0, f.y + f.h - 20.0, 10.0, ui::C_GRIS);
        if self.v.familiar.is_none() {
            self.v.familiar = Some(v);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn estado_del_panel() {
        let mut d = InfoFamiliar {
            estado: estado_familiar::RETIRADO,
            nombre: "Chispa".into(),
            tipo: "Elemental de fuego".into(),
            nivel: 3,
            exp: 50,
            exp_siguiente: 180,
            min_hp: 30,
            max_hp: 43,
            ..Default::default()
        };
        assert_eq!(botones_familiar(&d), (true, false));
        assert_eq!(textos_barras(&d), ("50/180".into(), "30/43".into()));
        d.estado = estado_familiar::INVOCADO;
        assert_eq!(botones_familiar(&d), (false, true));
        assert_eq!(texto_estado(&d), "A tu lado");
        d.estado = estado_familiar::INVOCANDO;
        assert_eq!(botones_familiar(&d), (false, false));
        d.estado = estado_familiar::MUERTO;
        d.min_hp = 0;
        assert_eq!(botones_familiar(&d), (false, false));
        assert!(texto_estado(&d).contains("Veterinaria"));
        d.nivel = 50;
        d.exp_siguiente = 0;
        assert_eq!(textos_barras(&d).0, "Nivel máximo");
        assert_eq!(botones_familiar(&InfoFamiliar::default()), (false, false));
        assert_eq!(renglones("uno dos tres cuatro", 8), vec!["uno dos", "tres", "cuatro"]);
    }
}

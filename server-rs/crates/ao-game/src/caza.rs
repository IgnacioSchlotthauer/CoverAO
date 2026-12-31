//! Daño contra criaturas (D-511) y manuales de caza (D-512). Nada de esto está en el VB6.
//!
//! - D-511: `[MODDAÑOCRIATURAS]` de `Balance.dat` multiplica por clase el daño de golpes, flechas
//!   y hechizos **sólo contra criaturas**. El dueño del juego pidió que todas las clases tarden
//!   parecido en subir de nivel; como no toca las peleas entre jugadores, no cambia quién le
//!   gana a quién.
//! - D-512: los manuales de caza (`TecnicaCaza=1..10` en `obj.dat`) son para las clases sin magia
//!   lo que los pergaminos de caza para las mágicas: uno cada 5 niveles, cada uno pide el
//!   anterior y suma [`BONO_POR_TECNICA`] % de daño contra criaturas. Se guarda en
//!   `[Caza] Tecnica` del charfile.
//!
//! No cuentan contra las mascotas, invocaciones y familiares de otros jugadores.

use ao_data::consts::obj_type as ot;
use vb6compat::VbResult;

use crate::send::font;
use crate::world::World;

/// % de daño contra criaturas que suma cada manual de caza.
pub const BONO_POR_TECNICA: i32 = 2;
/// Cantidad de manuales.
pub const TECNICA_MAX: u8 = 10;

/// `d` por el factor `f`, redondeado; el daño que no es positivo queda igual.
pub fn dano_por_factor(d: i32, f: f64) -> i32 {
    if d <= 0 || f == 1.0 {
        return d;
    }
    (d as f64 * f).round().min(i32::MAX as f64) as i32
}

impl World {
    /// Por cuánto se multiplica el daño de `ui` contra el NPC `ni` (1 contra usuarios, contra
    /// las criaturas de otro jugador o con `[compat] caza_por_clase` apagado).
    pub fn factor_contra_criatura(&self, ui: i16, ni: i16) -> f64 {
        if ni <= 0 || ui <= 0 {
            return 1.0;
        }
        self.factor_de_clase(ui, ni) * self.factor_cazadora(ui, ni) // D-644
    }

    fn factor_de_clase(&self, ui: i16, ni: i16) -> f64 {
        if !self.opts.caza_por_clase {
            return 1.0;
        }
        if self.npcs.get(ni as usize).map_or(true, |n| n.maestro_user > 0) {
            return 1.0;
        }
        let u = &self.users[ui as usize];
        let clase = if u.clase > 0 && u.clase as usize <= self.data.balance.mod_clase.len() {
            self.data.balance.mod_clase(u.clase as u8).dano_criaturas
        } else {
            0.0
        };
        // Se limita por si el dato está mal escrito.
        let clase = if clase <= 0.0 { 1.0 } else { clase.clamp(0.1, 10.0) };
        let tecnica = u.stats.tecnica_caza.min(TECNICA_MAX) as i32 * BONO_POR_TECNICA;
        clase * (100 + tecnica) as f64 / 100.0
    }

    /// Por qué `ui` no puede aprender el manual `oi` (ya lo sabe, le falta el anterior o su
    /// clase no lo usa). `None` si puede o si `oi` no es un manual.
    pub fn manual_no_sirve(&self, ui: i16, oi: i16) -> Option<String> {
        let n = self.obj(oi).ok().filter(|o| o.obj_type == ot::OT_LIBROS)?.tecnica_caza;
        if n == 0 {
            return None;
        }
        let sabe = self.users[ui as usize].stats.tecnica_caza;
        if !self.opts.caza_por_clase {
            Some("Los manuales de caza están desactivados en este servidor.".into())
        } else if !self.clase_puede_usar_item(ui, oi) {
            Some("Tu clase no aprende de los manuales de caza.".into())
        } else if sabe >= n {
            Some("Ya aprendiste todo lo que enseña este manual.".into())
        } else if sabe + 1 < n {
            Some(match self.nombre_del_manual(sabe + 1) {
                Some(m) => format!("Primero tenés que aprender el {m}."),
                None => "Primero tenés que aprender el manual anterior.".into(),
            })
        } else {
            None
        }
    }

    fn nombre_del_manual(&self, n: u8) -> Option<String> {
        (1..=self.data.objs.num()).find_map(|i| {
            self.data
                .objs
                .get(i as i32)
                .ok()
                .filter(|o| o.obj_type == ot::OT_LIBROS && o.tecnica_caza == n)
                .map(|o| o.name.clone())
        })
    }

    /// Usar un libro: si es un manual de caza que le sirve, lo aprende y se gasta. Los demás
    /// libros no hacen nada, como en el VB6.
    pub fn usar_manual(&mut self, ui: i16, slot: u8, oi: i16) -> VbResult<()> {
        let n = self.obj(oi)?.tecnica_caza;
        if n == 0 {
            return Ok(());
        }
        if let Some(m) = self.manual_no_sirve(ui, oi) {
            self.write_console_msg(1, ui, &m, font::INFO);
            return Ok(());
        }
        let nombre = self.obj(oi)?.name.clone();
        self.users[ui as usize].stats.tecnica_caza = n;
        self.quitar_user_inv_item(ui, slot, 1)?;
        self.update_user_inv(false, ui, slot)?;
        self.write_console_msg(
            1,
            ui,
            &format!(
                "Aprendiste el {nombre}: ahora hacés {} % más de daño contra las criaturas.",
                n as i32 * BONO_POR_TECNICA
            ),
            font::INFO,
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_factor_redondea_y_no_toca_el_dano_nulo() {
        assert_eq!(dano_por_factor(100, 1.0), 100);
        assert_eq!(dano_por_factor(101, 1.5), 152);
        assert_eq!(dano_por_factor(0, 2.0), 0);
        assert_eq!(dano_por_factor(-5, 2.0), -5);
        assert_eq!(dano_por_factor(i32::MAX, 2.0), i32::MAX);
    }
}

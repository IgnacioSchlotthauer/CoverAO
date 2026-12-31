//! Armaduras de facción a la venta (D-268, pedido del dueño): las ropas de 1ª y 2ª Jerarquía
//! (`obj.dat` 1500-1593, `Real=1` / `Caos=1` / `Milicia=1`) se venden en los intendentes de
//! cada ejército (NPC 621-625) a quien pertenece al ejército y tiene el rango: la 1ª con sólo
//! estar enlistado (enlistarse ya pide muertes) y la 2ª desde el rango en el que el noble la
//! regala (`RecompensaArmadaReal`/`RecompensaCaos` rango 6, `RecompensaMilicia` rango 4). Con
//! `corregir_facciones` (D-410) también el nivel de la armadura (40 la 1ª, 43 la 2ª). El
//! regalo del VB6 al enlistarse y al subir de rango se mantiene; la venta sirve para reponerla
//! y para tener la de otra raza o la otra de 2ª. Tampoco se pueden vender a un NPC (antes las
//! de la Milicia sí: con `Valor` > 0 serían oro gratis).
//!
//! Con `rangos_faccion_v2` (D-465) la 1ª pide el rango 3 y la 2ª el 6 en los tres ejércitos, y
//! las armas, cascos y escudos de facción el de su `RangoFaccion=`.

use crate::facciones::{matados_armada, matados_caos, matados_milicia};
use crate::world::World;

/// Ejército dueño de una armadura de facción.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ejercito {
    Armada,
    Milicia,
    Caos,
}

impl Ejercito {
    fn nombre(self) -> &'static str {
        match self {
            Ejercito::Armada => "la Armada de la Sagrada Orden",
            Ejercito::Milicia => "la Milicia Republicana",
            Ejercito::Caos => "las Fuerzas del Caos",
        }
    }

    /// Rango desde el que se recibe (y se puede comprar) la ropa de 2ª Jerarquía.
    fn rango_segunda(self) -> u8 {
        match self {
            Ejercito::Milicia => 4,
            _ => 6,
        }
    }
}

impl World {
    /// Ejército de una armadura de facción, o `None` si el objeto no es de facción.
    pub fn ejercito_de_obj(&self, oi: i16) -> Option<Ejercito> {
        let o = self.obj(oi).ok()?;
        if o.real == 1 {
            Some(Ejercito::Armada)
        } else if o.caos == 1 {
            Some(Ejercito::Caos)
        } else if o.milicia == 1 {
            Some(Ejercito::Milicia)
        } else {
            None
        }
    }

    /// Rango que da (y con el que se compra) la ropa de 1.ª o 2.ª jerarquía de `e`. D-465: 3 y 6
    /// para los tres; antes, con sólo enlistarse y 6 (Milicia 4).
    pub fn rango_de_jerarquia(&self, e: Ejercito, jerarquia: u8) -> u8 {
        match (self.opts.rangos_faccion_v2, jerarquia >= 2) {
            (true, false) => crate::rangos_faccion::RANGO_PRIMERA,
            (true, true) => crate::rangos_faccion::RANGO_SEGUNDA,
            (false, false) => 1,
            (false, true) => e.rango_segunda(),
        }
    }

    /// Muertes que cuentan para las recompensas del ejército (las mismas sumas que
    /// `recompensa_armada_real`, `recompensa_milicia` y `recompensa_caos`).
    fn matados_para_recompensa(&self, ui: i16, e: Ejercito) -> i32 {
        let f = &self.users[ui as usize].faccion;
        let s = |v: &[i16]| v.iter().map(|&x| x as i32).sum::<i32>();
        match e {
            Ejercito::Armada => {
                s(&[f.renegados_matados, f.caos_matados, f.milicianos_matados, f.republicanos_matados])
            }
            Ejercito::Milicia => {
                let base = s(&[f.renegados_matados, f.armada_matados, f.ciudadanos_matados]);
                if self.opts.alineacion {
                    base + f.caos_matados as i32
                } else {
                    base
                }
            }
            Ejercito::Caos => {
                if self.opts.corregir_facciones {
                    s(&[
                        f.renegados_matados,
                        f.armada_matados,
                        f.ciudadanos_matados,
                        f.milicianos_matados,
                        f.republicanos_matados,
                    ])
                } else {
                    s(&[f.renegados_matados, f.caos_matados, f.milicianos_matados, f.republicanos_matados])
                }
            }
        }
    }

    /// Muertes que hacen falta para pasar de `rango - 1` a `rango`.
    fn umbral_rango(&self, e: Ejercito, rango: u8) -> i32 {
        let r = rango.saturating_sub(1);
        (match e {
            Ejercito::Armada => matados_armada(r),
            Ejercito::Caos => matados_caos(r),
            Ejercito::Milicia if self.opts.corregir_facciones => matados_milicia(r),
            Ejercito::Milicia => matados_armada(r),
        }) as i32
    }

    /// ¿`ui` puede comprar la armadura de facción `oi`? Si no, le explica por qué. Objetos que
    /// no son de facción, o con la opción apagada: siempre sí.
    pub fn puede_comprar_faccionaria(&mut self, ui: i16, oi: i16) -> bool {
        if !self.opts.armaduras_faccion_venta {
            return true;
        }
        let Some(e) = self.ejercito_de_obj(oi) else { return true };
        let f = &self.users[ui as usize].faccion;
        let miembro = match e {
            Ejercito::Armada => f.armada_real == 1,
            Ejercito::Milicia => f.milicia == 1,
            Ejercito::Caos => f.fuerzas_caos == 1,
        };
        if !miembro {
            let que = if self.obj(oi).is_ok_and(|o| o.rango_faccion > 0) { "este equipo" } else { "esta armadura" };
            let m = format!("Sólo los miembros de {} pueden comprar {que}. Enlistate frente al noble con /ENLISTAR.", e.nombre());
            self.info(ui, &m);
            return false;
        }
        let (jerarquia, nivel) = self.obj(oi).map(|o| (o.jerarquia, o.min_elv)).unwrap_or((1, 0));
        // D-410 (`corregir_facciones`): no se vende una armadura que todavía no puede vestir
        // (`MinELV`: 40 la 1.ª jerarquía, 43 la 2.ª).
        let elv = self.users[ui as usize].stats.elv;
        let falta_nivel = self.opts.corregir_facciones && nivel > elv;
        let rango = self.users[ui as usize].faccion.rango;
        if self.opts.rangos_faccion_v2 {
            // D-465: por rango (el del objeto o el de la jerarquía de la armadura) y nivel.
            let propio = self.obj(oi).map(|o| o.rango_faccion).unwrap_or(0);
            let req = if propio > 0 { propio } else { self.rango_de_jerarquia(e, jerarquia) };
            let m = if rango < req {
                format!(
                    "Esto es para {} (rango {req}) o más: sos {} (rango {rango}). Con /INFORMACION frente al noble ves qué te falta para ascender.",
                    e.titulo(req),
                    e.titulo(rango)
                )
            } else if nivel > elv {
                format!("Esto es para el nivel {nivel} o más (tenés el {elv}).")
            } else {
                return true;
            };
            self.info(ui, &m);
            return false;
        }
        let req = e.rango_segunda();
        if jerarquia < 2 || rango >= req {
            if falta_nivel {
                let m = format!("Esta armadura es para el nivel {nivel} o más (tenés el {elv}).");
                self.info(ui, &m);
                return false;
            }
            return true;
        }
        let falta = self.umbral_rango(e, req) - self.matados_para_recompensa(ui, e);
        let m = if falta > 0 {
            format!(
                "Las armaduras de 2ª Jerarquía son para el rango {req} o más (tenés el {rango}). Te faltan matar {falta} enemigos y pedirle tu recompensa al noble (/RECOMPENSA)."
            )
        } else {
            format!(
                "Las armaduras de 2ª Jerarquía son para el rango {req} o más (tenés el {rango}). Ya mataste suficientes enemigos: pedile tu recompensa al noble (/RECOMPENSA)."
            )
        };
        self.info(ui, &m);
        false
    }
}

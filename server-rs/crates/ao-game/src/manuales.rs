//! D-656 (P-332): los manuales de experiencia de la Tienda Legión.
//!
//! Cada uno suma un tanto por ciento a la experiencia que dan las criaturas, durante unas horas. Son del personaje y sólo corren
//! cazando: cada vez que una criatura da experiencia se abre un minuto, y el tiempo se descuenta mientras está abierto. No se
//! suman entre sí: se usa el mejor y los demás esperan.

use crate::send::font;
use crate::world::World;
use ao_creditos::Compra;
use ao_data::tienda::{Producto, Tipo};
use std::collections::BTreeMap;
use vb6compat::ini::ProfileFile;

/// Lo más que puede sumar, en %.
pub const TOPE: i32 = 25;
/// Cuánto sigue corriendo después de la última experiencia.
const ABIERTO_S: i32 = 60;
/// Lo que se puede juntar de un mismo manual.
const JUNTAR_S: i32 = 30 * 3600;
/// Con cuánto avisa que se termina.
const AVISO_S: i32 = 600;
const SEC: &str = "MANUALES";

/// Los de un personaje.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Manuales {
    /// Lo que suma cada uno, en %, y los segundos que le quedan.
    pub quedan: BTreeMap<i32, i32>,
    /// La última compra que se aplicó: un corte no la aplica dos veces.
    compra: i64,
    /// Centésimas de punto que todavía no llegaron a uno.
    resto: i32,
    /// Segundos que faltan para que deje de correr.
    abierto: i32,
}

impl Manuales {
    pub(crate) fn leer(f: &ProfileFile) -> Self {
        let quedan = f
            .get(SEC, "Quedan")
            .split(',')
            .filter_map(|x| {
                let (por, s) = x.split_once(':')?;
                Some((por.trim().parse().ok()?, s.trim().parse().ok()?))
            })
            .filter(|&(por, s): &(i32, i32)| (1..=TOPE).contains(&por) && s > 0)
            .collect();
        Self { quedan, compra: f.get(SEC, "Compra").trim().parse().unwrap_or(0), ..Default::default() }
    }

    /// Las claves del charfile.
    pub(crate) fn claves(&self) -> [(&'static str, &'static str, String); 2] {
        let q = self.quedan.iter().map(|(p, s)| format!("{p}:{s}")).collect::<Vec<_>>().join(",");
        [(SEC, "Quedan", q), (SEC, "Compra", if self.compra > 0 { self.compra.to_string() } else { String::new() })]
    }

    /// El que está en uso: cuánto suma y los segundos que le quedan.
    pub fn en_uso(&self) -> Option<(i32, i32)> {
        self.quedan.last_key_value().map(|(&p, &s)| (p, s))
    }
}

/// "7 h 30 min", "12 min".
pub(crate) fn duracion(s: i32) -> String {
    let min = (s + 59) / 60;
    match (min / 60, min % 60) {
        (0, m) => format!("{m} min"),
        (h, 0) => format!("{h} h"),
        (h, m) => format!("{h} h {m} min"),
    }
}

impl World {
    /// Lo que cobra `ui` cuando una criatura le da `exp`, con su manual, y lo que se agrega al mensaje. Va después de
    /// [`World::exp_por_desnivel`]: ni la chance de un cofre ni la parte de los compañeros cambian.
    pub(crate) fn con_manual(&mut self, ui: i16, exp: i32) -> (i32, String) {
        let nada = (exp, String::new());
        if exp <= 0 || self.en_battle() || self.users[ui as usize].stats.elv >= self.nivel_maximo() {
            return nada;
        }
        let m = &mut self.users[ui as usize].premium.manuales;
        let Some((por, _)) = m.en_uso() else { return nada };
        m.abierto = ABIERTO_S;
        let t = exp as i64 * por.min(TOPE) as i64 + m.resto as i64;
        m.resto = (t % 100) as i32;
        let mas = (t / 100) as i32;
        if mas == 0 {
            return nada;
        }
        (exp.saturating_add(mas), format!(" ({mas} del manual)"))
    }

    /// Una vez por segundo: corre el que está en uso, si está cazando.
    pub(crate) fn manual_segundo(&mut self, ui: i16) {
        let m = &mut self.users[ui as usize].premium.manuales;
        if m.abierto == 0 {
            return;
        }
        m.abierto -= 1;
        let Some((por, s)) = m.en_uso() else { return };
        if s > 1 {
            m.quedan.insert(por, s - 1);
            if s - 1 == AVISO_S {
                self.write_console_msg(1, ui, &format!("Te quedan {} de caza con tu manual de +{por} % de experiencia.", duracion(AVISO_S)), font::INFO);
            }
            return;
        }
        m.quedan.remove(&por);
        let sigue = m.en_uso().map_or(String::new(), |(p, s)| format!(" Ahora sigue el de +{p} %, con {}.", duracion(s)));
        self.write_console_msg(1, ui, &format!("Se terminó tu manual de +{por} % de experiencia.{sigue}"), font::INFO);
    }

    /// Lo que se agrega a la descripción en la tienda, y por qué no se puede comprar ahora.
    pub(crate) fn manual_en_tienda(&self, ui: i16, p: &Producto) -> (String, Option<String>) {
        let u = &self.users[ui as usize];
        let tiene = u.premium.manuales.quedan.get(&p.cuanto).copied().unwrap_or(0);
        let texto = if tiene > 0 { format!(" Te quedan {}.", duracion(tiene)) } else { String::new() };
        let no = if self.en_battle() {
            Some("En el Battle no se gana experiencia.".to_string())
        } else if u.stats.elv >= self.nivel_maximo() {
            Some("Ya tenés el nivel máximo.".into())
        } else if tiene + p.horas * 3600 > JUNTAR_S {
            Some(format!("Te quedan {}: se juntan hasta {}.", duracion(tiene), duracion(JUNTAR_S)))
        } else {
            None
        };
        (texto, no)
    }

    /// Le da a `ui` las horas de la `compra`. El personaje se guarda antes de marcarla como usada: si el servidor se cae en el
    /// medio, al volver a entrar se ve que ya las tiene. Una `recien` hecha se suma siempre: con el libro restaurado de una copia
    /// los números vuelven a empezar más abajo.
    pub(crate) fn manual_aplicar(&mut self, ui: i16, compra: i64, recien: bool, (por, horas): (i32, i32)) {
        let m = &mut self.users[ui as usize].premium.manuales;
        if recien || compra > m.compra {
            m.compra = compra;
            *m.quedan.entry(por).or_default() += horas * 3600;
            self.guardar_ahora(ui);
        }
        self.con_libro(|l| l.marcar_usada(compra));
    }

    /// Al terminar de entrar: aplica los que se cobraron y no llegaron, y dice lo que queda.
    pub(crate) fn manual_al_entrar(&mut self, ui: i16) {
        let (cuenta, nombre) = (self.cuenta_de_usuario(ui), self.users[ui as usize].name.clone());
        let suya = |c: &Compra| c.cuenta == cuenta && c.personaje.eq_ignore_ascii_case(&nombre);
        for c in self.con_libro(|l| l.pendientes(&[Tipo::Manual.texto()])).unwrap_or_default().into_iter().filter(suya) {
            if let Some((por, horas)) = self.data.tienda.producto(c.producto as i16).map(|p| (p.cuanto, p.horas)) {
                self.manual_aplicar(ui, c.id, false, (por, horas));
            }
        }
        let u = &self.users[ui as usize];
        if let Some((por, s)) = u.premium.manuales.en_uso().filter(|_| u.stats.elv < self.nivel_maximo()) {
            self.write_console_msg(1, ui, &format!("Tu manual suma {por} % de experiencia al cazar: te quedan {}.", duracion(s)), font::INFO);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn se_dice_cuanto_queda() {
        assert_eq!([36_000, 27_000, 3_601, 60, 1].map(duracion), ["10 h", "7 h 30 min", "1 h 1 min", "1 min", "1 min"]);
    }

    #[test]
    fn se_guardan_y_se_leen() {
        let f = |s: &str| ProfileFile::parse(&s.replace('\n', "\r\n"));
        let m = Manuales::leer(&f("[MANUALES]\nQuedan=10:500, 25:36000,40:9,15:0,x\nCompra=77\n"));
        assert_eq!(m.quedan, BTreeMap::from([(10, 500), (25, 36_000)]));
        assert_eq!(m.en_uso(), Some((25, 36_000)));
        assert_eq!(m.claves().map(|c| c.2), ["10:500,25:36000", "77"]);
        assert_eq!(Manuales::leer(&f("")), Manuales::default());
        assert_eq!(Manuales::default().claves().map(|c| c.2), ["", ""]);
    }
}

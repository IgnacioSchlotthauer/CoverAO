//! Los skills acompañan al nivel (D-552, pedido del dueño del juego: que suban de a poco y que lo que pide
//! un objeto se pueda tener en el nivel que pide). Nada de esto está en el VB6:
//!
//! - `[compat] skills_tope_nivel`: los puntos libres respetan el tope por nivel de `SubirSkill`
//!   (`LevelSkill`), salvo en los oficios. El que ya estaba por encima no pierde nada.
//! - `[compat] skills_al_ritmo_del_nivel`: los skills que se usan en cada golpe, hechizo o meditación
//!   llegaban al tope del nivel en dos minutos. Los puntos del nivel actual se reparten en el primer
//!   tercio de lo que dura; los atrasados suben tan rápido como siempre.
//! - `[compat] navegacion_alcanzable`: con el `ModNavegacion` del VB6 la Barca pedía 80 puntos (nivel 32) y
//!   la Galera y el Galeón 110 y 130, que no existen. Piden su `MinSkill`, y un cuarto menos a
//!   pescadores y mercenarios, que en el VB6 pagaban la mitad.

use crate::pelea_bajos::horas_de_nivel;
use crate::trabajo::mod_navegacion;
use crate::world::World;
use ao_data::consts::{class, level_skill, skill};
use ao_data::objs::ObjData;

/// Golpes o hechizos por hora de caza (uno cada 1,4 s la mitad del tiempo).
const INTENTOS_POR_HORA: f64 = 1300.0;
/// Parte del nivel en la que se consiguen sus puntos.
const PARTE_DEL_NIVEL: f64 = 1.0 / 3.0;

fn se_usa_todo_el_tiempo(sk: u8) -> bool {
    use skill::*;
    matches!(sk, TACTICAS | ARMAS | ARTES | APUNALAR | ARROJADIZAS | PROYECTILES | MAGIA | MEDITAR)
}

/// Uno en cuántos intentos sube un punto de los que agrega el nivel `n`.
fn prob_del_nivel(n: u8) -> i32 {
    let puntos = level_skill(n) - if n > 1 { level_skill(n - 1) } else { 0 };
    (horas_de_nivel(n) * PARTE_DEL_NIVEL * INTENTOS_POR_HORA / puntos.max(1) as f64).round() as i32
}

impl World {
    /// La probabilidad (`1 / prob`) de subir `sk`, que hoy vale `valor`.
    pub(crate) fn prob_al_ritmo_del_nivel(&self, sk: u8, valor: u8, nivel: u8, prob: i32) -> i32 {
        let de_este_nivel = nivel <= 1 || valor as i16 >= level_skill(nivel - 1);
        if self.opts.skills_al_ritmo_del_nivel && se_usa_todo_el_tiempo(sk) && de_este_nivel {
            prob.max(prob_del_nivel(nivel))
        } else {
            prob
        }
    }

    /// Navegación que `clase` necesita para usar el barco.
    pub fn navegacion_que_pide(&self, clase: i32, barco: &ObjData) -> i32 {
        let min = barco.min_skill as i32;
        if !self.opts.navegacion_alcanzable {
            // `ModNave As Long` (Trabajo.bas:119): 2,3 redondea a 2 y 1,2 a 1.
            min * mod_navegacion(clase).round() as i32
        } else if clase == class::PESCADOR as i32 || clase == class::MERCENARIO as i32 {
            min * 3 / 4
        } else {
            min
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ao_protocol::skills;

    #[test]
    fn la_tabla_es_la_del_vb6() {
        for n in 1..=50 {
            assert_eq!(skills::tope_por_nivel(n) as i16, level_skill(n), "nivel {n}");
        }
        assert!((skill::PESCA..=skill::SASTRERIA).all(skills::es_oficio));
        assert!(!skills::es_oficio(skill::LIDERAZGO) && !skills::es_oficio(skill::NAVEGACION));
    }

    /// Los puntos de cada nivel llevan un tercio del nivel, nunca menos que en el VB6.
    #[test]
    fn a_que_ritmo_suben() {
        assert_eq!([1, 5, 10, 20, 30, 40].map(prob_del_nivel), [22, 116, 520, 722, 1408, 1083]);
    }
}

//! Lo que el cliente nuevo y el servidor tienen que saber igual de los skills (D-552). Los números son los
//! de `eSkill` (Declares.bas).

/// `LevelSkill` (General.bas:221-270): hasta cuánto llega un skill en cada nivel.
const TOPE: [u8; 40] = [
    3, 5, 7, 10, 13, 15, 17, 20, 23, 25, 27, 30, 33, 35, 37, 40, 43, 45, 47, 50, 53, 55, 57, 60, 63, 65, 67, 70, 73, 75, 77, 80,
    83, 85, 87, 90, 93, 95, 97, 100,
];

pub fn tope_por_nivel(nivel: u8) -> u8 {
    TOPE.get((nivel.max(1) - 1) as usize).copied().unwrap_or(100)
}

/// El primer nivel en el que se puede tener `puntos` en un skill (0: en ninguno).
pub fn nivel_para(puntos: i32) -> u8 {
    TOPE.iter().position(|&t| t as i32 >= puntos).map_or(0, |i| i as u8 + 1)
}

/// Pesca, Minería, Talar, Botánica, Herrería, Carpintería, Alquimia y Sastrería: al repartir puntos no
/// tienen tope por nivel, para que un trabajador no tenga que cazar hasta el 40 para vivir de su oficio.
pub fn es_oficio(skill: u8) -> bool {
    (18..=25).contains(&skill)
}

/// Hasta dónde se puede llevar un skill repartiendo puntos.
pub fn tope_al_repartir(skill: u8, nivel: u8) -> u8 {
    if es_oficio(skill) { 100 } else { tope_por_nivel(nivel) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn topes() {
        assert_eq!([0, 1, 8, 10, 40, 60].map(tope_por_nivel), [3, 3, 20, 25, 100, 100]);
        assert_eq!([0, 3, 4, 25, 38, 100, 101].map(nivel_para), [1, 1, 2, 10, 16, 40, 0]);
        assert_eq!((tope_al_repartir(2, 8), tope_al_repartir(18, 8), tope_al_repartir(26, 8)), (20, 100, 20));
    }
}

//! `Dat/Balance.dat`: port de `LoadBalance` (FileIO.bas:605-646), leído con `GetVar`.
//!
//! `LoadBalance` no tiene `On Error`: un error se propaga a `Main` (`On Error Resume Next`),
//! que sigue con la siguiente sentencia. Por eso [`load_balance`] llena `Balance` in situ y
//! devuelve el error dejando cargado lo previo.

use crate::consts::{LISTA_CLASES, LISTA_RAZAS, NUMCLASES, NUMRAZAS};
use crate::conv::vi;
use crate::paths::DataPaths;
use vb6compat::ini::ProfileFile;
use vb6compat::num::csng;
use vb6compat::strings::val;
use vb6compat::VbResult;

/// `ModClase` (Declares.bas): todos `Double`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ModClase {
    pub evasion: f64,
    pub ataque_armas: f64,
    pub ataque_proyectiles: f64,
    pub dano_armas: f64,
    pub dano_proyectiles: f64,
    pub dano_wrestling: f64,
    pub escudo: f64,
    /// D-457 (no está en el VB6): velocidad de golpe, hechizos y flechas de la clase
    /// (`MODVELGOLPE`, `MODVELHECHIZO`, `MODVELFLECHAS`). El intervalo de `Server.ini` se
    /// divide por esto; 0 (sin la clave) = 1, como el VB6.
    pub vel_golpe: f64,
    pub vel_hechizo: f64,
    pub vel_flechas: f64,
    /// D-511 (no está en el VB6): multiplica el daño de la clase (golpes, flechas y hechizos)
    /// sólo contra criaturas (`MODDAÑOCRIATURAS`); 0 (sin la clave) = 1. Entre jugadores no
    /// cuenta: empareja lo que tarda cada clase en subir de nivel sin tocar el PvP.
    pub dano_criaturas: f64,
}

/// `ModRaza` (Declares.bas:901): todos `Single`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ModRaza {
    pub fuerza: f32,
    pub agilidad: f32,
    pub inteligencia: f32,
    pub carisma: f32,
    pub constitucion: f32,
}

/// Globales cargadas por `LoadBalance`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Balance {
    /// `ModClase(1 To NUMCLASES)` (índice 0 = clase 1).
    pub mod_clase: [ModClase; NUMCLASES as usize],
    /// `ModRaza(1 To NUMRAZAS)`.
    pub mod_raza: [ModRaza; NUMRAZAS as usize],
    /// `ModVida(1 To NUMCLASES) As Double`.
    pub mod_vida: [f64; NUMCLASES as usize],
    /// `DistribucionEnteraVida(1 To 5) As Integer`.
    pub distribucion_entera_vida: [i16; 5],
    /// `DistribucionSemienteraVida(1 To 4) As Integer`.
    pub distribucion_semientera_vida: [i16; 4],
    /// `PorcentajeRecuperoMana As Integer` (Admin.bas:80).
    pub porcentaje_recupero_mana: i16,
    /// `ExponenteNivelParty As Single`.
    pub exponente_nivel_party: f32,
}

impl Balance {
    /// `ModClase(clase)`; `clase` 1-based.
    pub fn mod_clase(&self, clase: u8) -> &ModClase {
        &self.mod_clase[clase as usize - 1]
    }
    /// `ModRaza(raza)`; `raza` 1-based.
    pub fn mod_raza(&self, raza: u8) -> &ModRaza {
        &self.mod_raza[raza as usize - 1]
    }
}

/// `LoadBalance`.
pub fn load_balance(paths: &DataPaths, b: &mut Balance) -> VbResult<()> {
    let p = ProfileFile::load(&paths.data("Dat/Balance.dat"));
    load_balance_from(&p, b)
}

/// `LoadBalance` sobre un perfil ya leído.
pub fn load_balance_from(p: &ProfileFile, b: &mut Balance) -> VbResult<()> {
    let d = |s: &str, k: &str| val(&p.get(s, k));
    for (i, clase) in LISTA_CLASES.iter().enumerate() {
        let m = &mut b.mod_clase[i];
        m.evasion = d("MODEVASION", clase);
        m.ataque_armas = d("MODATAQUEARMAS", clase);
        m.ataque_proyectiles = d("MODATAQUEPROYECTILES", clase);
        m.dano_armas = d("MODDAÑOARMAS", clase);
        m.dano_proyectiles = d("MODDAÑOPROYECTILES", clase);
        m.dano_wrestling = d("MODDAÑOWRESTLING", clase);
        m.escudo = d("MODESCUDO", clase);
        m.vel_golpe = d("MODVELGOLPE", clase);
        m.vel_hechizo = d("MODVELHECHIZO", clase);
        m.vel_flechas = d("MODVELFLECHAS", clase);
        m.dano_criaturas = d("MODDAÑOCRIATURAS", clase);
    }
    for (i, raza) in LISTA_RAZAS.iter().enumerate() {
        let m = &mut b.mod_raza[i];
        m.fuerza = csng(d("MODRAZA", &format!("{raza}Fuerza")))?;
        m.agilidad = csng(d("MODRAZA", &format!("{raza}Agilidad")))?;
        m.inteligencia = csng(d("MODRAZA", &format!("{raza}Inteligencia")))?;
        m.carisma = csng(d("MODRAZA", &format!("{raza}Carisma")))?;
        m.constitucion = csng(d("MODRAZA", &format!("{raza}Constitucion")))?;
    }
    for (i, clase) in LISTA_CLASES.iter().enumerate() {
        b.mod_vida[i] = d("MODVIDA", clase);
    }
    for i in 1..=5 {
        b.distribucion_entera_vida[i - 1] = vi(&p.get("DISTRIBUCION", &format!("E{i}")))?;
    }
    for i in 1..=4 {
        b.distribucion_semientera_vida[i - 1] = vi(&p.get("DISTRIBUCION", &format!("S{i}")))?;
    }
    b.porcentaje_recupero_mana = vi(&p.get("EXTRA", "PorcentajeRecuperoMana"))?;
    b.exponente_nivel_party = csng(d("PARTY", "ExponenteNivelParty"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::consts::{class, race};

    #[test]
    fn balance_real() {
        let p = DataPaths::new(
            concat!(env!("CARGO_MANIFEST_DIR"), "/../../../Servidor"),
            "/nonexistent",
        );
        let mut b = Balance::default();
        load_balance(&p, &mut b).unwrap();
        assert_eq!(b.mod_raza(race::HUMANO).fuerza, 2.0);
        assert_eq!(b.mod_raza(race::ENANO).inteligencia, -7.0);
        assert_eq!(b.mod_raza(race::ORCO).constitucion, 3.0);
        assert_eq!(b.mod_clase(class::MAGO).evasion, 0.2);
        assert_eq!(b.mod_clase(class::CARPINTERO).evasion, 10.0);
        assert_eq!(b.mod_clase(class::GUERRERO).ataque_armas, 1.0);
        assert_eq!(b.mod_clase(class::CAZADOR).ataque_armas, 0.6);
        assert_eq!(b.mod_vida[class::PALADIN as usize - 1], 9.5);
        assert_eq!(b.distribucion_entera_vida, [20; 5]);
        assert_eq!(b.distribucion_semientera_vida, [25; 4]);
        assert_eq!(b.porcentaje_recupero_mana, 20);
        assert_eq!(b.exponente_nivel_party, 1.75_f32);
    }
}

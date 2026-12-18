//! `Rnd` / `Randomize` de VB6 y `RandomNumber` del servidor.
//!
//! VB6 usa un generador lineal congruencial de 24 bits:
//! `seed = (seed * &H43FD43FD + &HC39EC3) And &HFFFFFF`, `Rnd = seed / 2^24` (Single).
//! La semilla inicial (sin `Randomize`) es `&H50000`. El servidor de CoverAO **nunca llama a
//! `Randomize`** (ver MIGRATION_LOG D-006), así que arranca siempre desde esa semilla.

/// Semilla inicial de VB6 cuando no se llamó a `Randomize`.
pub const VB_DEFAULT_SEED: u32 = 0x50000;

/// Generador `Rnd` de VB6.
#[derive(Debug, Clone)]
pub struct VbRng {
    seed: u32,
}

impl Default for VbRng {
    fn default() -> Self {
        Self::new()
    }
}

impl VbRng {
    /// Generador en el estado inicial de VB6 (semilla `&H50000`).
    pub fn new() -> Self {
        Self {
            seed: VB_DEFAULT_SEED,
        }
    }

    /// Generador con una semilla interna arbitraria (24 bits).
    pub fn with_seed(seed: u32) -> Self {
        Self {
            seed: seed & 0xFF_FFFF,
        }
    }

    /// Estado interno actual.
    pub fn seed(&self) -> u32 {
        self.seed
    }

    /// `Rnd` (equivalente a `Rnd(1)`): siguiente número en [0, 1) como `Single`.
    pub fn rnd(&mut self) -> f32 {
        self.seed = (self
            .seed
            .wrapping_mul(0x43FD_43FD)
            .wrapping_add(0x00C3_9EC3))
            & 0xFF_FFFF;
        self.seed as f32 / 16_777_216.0
    }

    /// `Rnd(0)`: repite el último número generado.
    pub fn rnd_last(&self) -> f32 {
        self.seed as f32 / 16_777_216.0
    }

    /// Aproximación de `Randomize numero` (mezcla los bits altos del `Double` en la semilla).
    /// ⚠ No verificada contra VB6 y **no usada**: el servidor original nunca llama a `Randomize`.
    pub fn randomize_with(&mut self, number: f64) {
        let bits = number.to_bits();
        let hi = (bits >> 32) as u32;
        let mixed = (hi ^ (hi >> 16)) & 0xFFFF;
        self.seed = (self.seed & 0xFF) | (mixed << 8);
    }

    /// `RandomNumber(LowerBound, UpperBound)` de Matematicas.bas:49 tal cual:
    /// `RandomNumber = Fix(Rnd * (UpperBound - LowerBound + 1)) + LowerBound`.
    ///
    /// `Rnd` es `Single` y `(Upper - Lower + 1)` es `Long`: VB6 promueve `Single * Long` a
    /// `Double`. El resultado se asigna a `Long` (el valor ya es entero).
    pub fn random_number(&mut self, lower: i32, upper: i32) -> i32 {
        let span = (upper as i64 - lower as i64 + 1) as f64;
        let r = self.rnd() as f64;
        let v = (r * span).trunc() + lower as f64;
        v as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secuencia_conocida_vb6() {
        // Primeros valores de Rnd en VB6 sin Randomize.
        let mut r = VbRng::new();
        assert_eq!(r.rnd(), 0.705_547_5);
        assert_eq!(r.rnd(), 0.533_424);
        assert_eq!(r.rnd(), 0.579_518_6);
        assert_eq!(r.rnd_last(), 0.579_518_6);
    }

    #[test]
    fn random_number_rango() {
        // Matematicas.bas:55 — con la primera Rnd (0.7055475) en [1,10]: Fix(7.055)+1 = 8
        let mut r = VbRng::new();
        assert_eq!(r.random_number(1, 10), 8);
        // Segunda (0.533424) en [0, 99]: Fix(53.34) = 53
        assert_eq!(r.random_number(0, 99), 53);
        let mut r = VbRng::new();
        for _ in 0..10_000 {
            let v = r.random_number(5, 7);
            assert!((5..=7).contains(&v));
        }
        // Rango invertido como en VB6: no entra en pánico.
        let mut r = VbRng::new();
        let _ = r.random_number(10, 1);
    }
}

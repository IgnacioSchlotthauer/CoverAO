//! Modo Battlemap en el cliente (C-220 en adelante). El servidor de batalla avisa con
//! `PaqueteExtra::ModoBattle` en cuanto llega el saludo; sin ese aviso nada de esto se ve.

use ao_protocol::PaqueteExtra;
use std::collections::VecDeque;

/// Segundos que se ve cada aviso de muerte.
pub const SEG_AVISO: f64 = 6.0;
/// Avisos de muerte a la vez.
pub const MAX_AVISOS: usize = 5;

/// La barra de batalla (`PaqueteExtra::BattleBarra`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Barra {
    pub monedas: i32,
    pub racha: i16,
    pub muertes: i32,
    pub muertes_recibidas: i32,
}

/// Una muerte para la lista de arriba a la derecha (`PaqueteExtra::BattleAviso`).
#[derive(Debug, Clone, PartialEq)]
pub struct Aviso {
    pub asesino: String,
    pub victima: String,
    pub monedas: i32,
    pub motivo: String,
    /// `get_time()` en el que deja de verse.
    pub hasta: f64,
}

/// Lo que se sabe del battle en esta conexión.
#[derive(Debug, Default)]
pub struct Estado {
    /// El servidor es el battle.
    pub activo: bool,
    pub barra: Barra,
    pub avisos: VecDeque<Aviso>,
}

impl Estado {
    /// Atiende los paquetes del battle.
    pub fn recibir(&mut self, p: PaqueteExtra, ahora: f64) {
        self.limpiar(ahora);
        match p {
            PaqueteExtra::ModoBattle => self.activo = true,
            PaqueteExtra::BattleBarra { monedas, racha, muertes, muertes_recibidas } => {
                self.barra = Barra { monedas, racha, muertes, muertes_recibidas };
            }
            PaqueteExtra::BattleAviso { asesino, victima, monedas, motivo } => {
                self.avisos.push_back(Aviso { asesino, victima, monedas, motivo, hasta: ahora + SEG_AVISO });
                while self.avisos.len() > MAX_AVISOS {
                    self.avisos.pop_front();
                }
            }
            _ => {}
        }
    }

    /// Saca los avisos vencidos.
    pub fn limpiar(&mut self, ahora: f64) {
        self.avisos.retain(|a| a.hasta > ahora);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recibe_y_vence() {
        let mut e = Estado::default();
        assert!(!e.activo);
        e.recibir(PaqueteExtra::ModoBattle, 0.0);
        e.recibir(PaqueteExtra::BattleBarra { monedas: 90, racha: 3, muertes: 5, muertes_recibidas: 2 }, 0.0);
        assert!(e.activo);
        assert_eq!(e.barra, Barra { monedas: 90, racha: 3, muertes: 5, muertes_recibidas: 2 });
        for i in 0..7 {
            let p = PaqueteExtra::BattleAviso {
                asesino: format!("A{i}"),
                victima: "B".into(),
                monedas: 10,
                motivo: String::new(),
            };
            e.recibir(p, i as f64);
        }
        assert_eq!(e.avisos.len(), MAX_AVISOS);
        assert_eq!(e.avisos[0].asesino, "A2");
        e.limpiar(9.0);
        assert_eq!(e.avisos.len(), 3);
    }
}

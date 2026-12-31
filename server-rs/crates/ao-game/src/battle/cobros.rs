//! Monedas que alguien tiene que cobrar y puede no estar conectado (D-519): el premio de un torneo,
//! la inscripción que se devuelve, lo de la guerra de bandos. Al que está se le pagan en el momento;
//! al que no, quedan anotadas en `[BATTLE] PorCobrar` de su personaje y las cobra al entrar.

use super::stats::Dato;
use super::Jugador;
use crate::send::font;
use crate::world::World;
use ao_protocol::battle::miles;
use vb6compat::ini::ProfileFile;

/// Por qué se devuelve la inscripción de un torneo que quedó por la mitad al reiniciarse el servidor.
const TORNEO_CORTADO: &str = "el torneo no terminó y te devuelve la inscripción";

/// Una deuda.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cobro {
    pub monedas: i32,
    /// Se ganó peleando: suma en las estadísticas. Una devolución, no.
    pub premio: bool,
    /// "ganaste el torneo": va detrás de "Cobraste 100 monedas: ".
    pub motivo: String,
}

impl Cobro {
    /// `100;1;ganaste el torneo`.
    fn texto(&self) -> String {
        format!("{};{};{}", self.monedas, i32::from(self.premio), self.motivo.replace(['|', '\r', '\n'], " "))
    }

    fn de(t: &str) -> Option<Self> {
        let mut p = t.splitn(3, ';');
        let monedas = p.next()?.trim().parse().ok().filter(|n| *n > 0)?;
        Some(Self { monedas, premio: p.next()?.trim() == "1", motivo: p.next()?.to_string() })
    }
}

impl Jugador {
    pub(super) fn leer_cobros(&mut self, f: &ProfileFile, sec: &str) {
        self.por_cobrar = f.get(sec, "PorCobrar").split('|').filter_map(Cobro::de).collect();
        // Los personajes se leen al arrancar: si tenía algo pagado, ese torneo ya no existe.
        let pagado: i32 = f.get(sec, "Inscripcion").trim().parse().unwrap_or(0);
        if pagado > 0 {
            self.por_cobrar.push(Cobro { monedas: pagado, premio: false, motivo: TORNEO_CORTADO.into() });
        }
        self.inscripcion = 0;
    }

    pub(super) fn escribir_cobros(&self, f: &mut ProfileFile, sec: &str) {
        let v: Vec<String> = self.por_cobrar.iter().map(Cobro::texto).collect();
        f.set(sec, "PorCobrar", Some(&v.join("|")));
        f.set(sec, "Inscripcion", Some(&self.inscripcion.to_string()));
    }
}

impl World {
    /// Le paga a `nombre`, ahora o cuando entre.
    pub(super) fn battle_pagarle(&mut self, nombre: &str, c: Cobro) {
        if c.monedas <= 0 {
            return;
        }
        let ui = self.usuario_conectado(nombre);
        let Some(b) = &mut self.battle else { return };
        b.jugador(nombre).por_cobrar.push(c);
        if ui > 0 && self.users[ui as usize].flags.user_logged {
            self.battle_cobrar_lo_que_le_deben(ui);
            self.battle_mandar_barra(ui);
        } else {
            self.battle_guardar_de(nombre);
        }
    }

    /// Cobra lo que tenga anotado y guarda el personaje, para que no lo pueda cobrar dos veces.
    pub(super) fn battle_cobrar_lo_que_le_deben(&mut self, ui: i16) {
        let Some(j) = self.battle_jugador(ui) else { return };
        let (cobros, congelado) = (std::mem::take(&mut j.por_cobrar), j.congelado);
        if cobros.is_empty() {
            return;
        }
        for c in cobros {
            if c.premio && congelado {
                continue;
            }
            if c.premio {
                self.battle_contar(ui, Dato::Ganadas, c.monedas as i64);
            }
            self.battle_mover_monedas(ui, c.monedas, &c.motivo);
            self.write_console_msg(1, ui, &format!("Cobraste {} monedas: {}.", miles(c.monedas), c.motivo), font::GUILD);
        }
        self.battle_guardar_personaje(ui);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn se_guardan_y_se_leen() {
        let c = |monedas, premio, motivo: &str| Cobro { monedas, premio, motivo: motivo.into() };
        let mut j = Jugador { por_cobrar: vec![c(1440, true, "ganaste el torneo; bien"), c(5, false, "a|b")], ..Default::default() };
        let mut f = ProfileFile::parse("");
        j.escribir_cobros(&mut f, "BATTLE");
        let mut k = Jugador::default();
        k.leer_cobros(&f, "BATTLE");
        assert_eq!(k.por_cobrar, [c(1440, true, "ganaste el torneo; bien"), c(5, false, "a b")]);
        // Anotado en un torneo cuando se cortó el proceso.
        j.inscripcion = 100;
        j.escribir_cobros(&mut f, "BATTLE");
        k.leer_cobros(&f, "BATTLE");
        assert_eq!((k.por_cobrar.len(), k.por_cobrar[2].monedas, k.por_cobrar[2].premio, k.inscripcion), (3, 100, false, 0));
        k.leer_cobros(&ProfileFile::parse("[BATTLE]\nPorCobrar=x|-5;1;y|\n"), "BATTLE");
        assert!(k.por_cobrar.is_empty());
    }
}

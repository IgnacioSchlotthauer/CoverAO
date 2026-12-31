//! El cierre de cada semana del battle (D-520): el lunes a la hora de reinicio, los que más mataron se
//! llevan el aura de la semana. La guerra de bandos y la semana de los clanes se cierran en el mismo momento (`bandos.rs`
//! y `clanes.rs`).

use super::stats::Dato;
use super::Battle;
use crate::send::font;
use crate::world::World;
use ao_protocol::battle::miles;
use vb6compat::ini::ProfileFile;

/// Cuántos se llevan el aura de la semana.
const MEJORES: usize = 3;

impl Battle {
    /// Los que más mataron en la semana `semana`: `(clave, nombre, muertes)`.
    fn mejores_de_la_semana(&self, semana: i32) -> Vec<(String, String, i64)> {
        let mut v: Vec<(&String, &str, i64, i64)> = self
            .jugadores
            .iter()
            .filter(|(_, j)| j.en_ranking())
            .filter_map(|(c, j)| Some((c, j.ficha.nombre.as_str(), j.registro.de_la_semana(semana)?)))
            .map(|(c, nombre, n)| (c, nombre, n[Dato::Muertes], n[Dato::Recibidas]))
            .filter(|x| x.2 >= self.datos.aura_semana as i64)
            .collect();
        // Como en la tabla: si empatan, el que murió menos.
        v.sort_by(|a, b| b.2.cmp(&a.2).then(a.3.cmp(&b.3)).then_with(|| a.1.cmp(b.1)));
        v.into_iter().take(MEJORES).map(|x| (x.0.clone(), x.1.to_string(), x.2)).collect()
    }
}

impl World {
    pub(super) fn battle_leer_semana(&mut self) {
        let f = ProfileFile::load(&self.paths.save("Battle/Estado.dat"));
        let n = f.get("SEMANA", "Cerrada").trim().parse().unwrap_or(0);
        if let Some(b) = &mut self.battle {
            b.semana_cerrada = n;
        }
    }

    /// Cada segundo: si empezó otra semana, cierra la anterior.
    pub(super) fn battle_semana_segundo(&mut self) {
        let anterior = self.battle_fechas().semana - 1;
        let Some(b) = &mut self.battle else { return };
        if b.semana_cerrada >= anterior {
            return;
        }
        let primera = b.semana_cerrada == 0;
        b.semana_cerrada = anterior;
        // La primera vez no hay ninguna que cerrar.
        if !primera {
            self.battle_cerrar_semana(anterior);
            self.battle_cerrar_bandos(anterior);
            self.battle_cerrar_clanes(anterior);
        }
        // Después de los premios: si el proceso se corta en el medio se cierra otra vez, y da lo mismo.
        self.battle_guardar_estado("SEMANA", &[("Cerrada", anterior)]);
    }

    fn battle_cerrar_semana(&mut self, semana: i32) {
        let hoy = self.battle_fechas();
        let Some(b) = &mut self.battle else { return };
        let mejores = b.mejores_de_la_semana(semana);
        for (clave, ..) in &mejores {
            b.jugador(clave).adornos.premiar_semana(hoy);
        }
        for (clave, _, mato) in &mejores {
            self.battle_guardar_de(clave);
            let ui = self.usuario_conectado(clave);
            if ui > 0 {
                let m = format!("Fuiste de los que más mataron en la semana ({} muertes): llevás su aura hasta el lunes. Se cambia en /TITULOS.", miles(*mato as i32));
                self.write_console_msg(1, ui, &m, font::GUILD);
            }
        }
        if !mejores.is_empty() {
            let v: Vec<String> = mejores.iter().map(|m| format!("{} ({})", m.1, miles(m.2 as i32))).collect();
            self.battle_anunciar(&format!("los que más mataron en la semana: {}.", v.join(", ")));
            self.append_log("Battle-Semanas.log", &[format!("{} semana {semana}: {}", self.fecha_hora(), v.join(", "))]);
        }
        // También a los que se les venció la de la anterior.
        for ui in 1..=self.last_user {
            if self.users[ui as usize].flags.user_logged {
                self.battle_avisar_adorno(ui);
            }
        }
    }
}

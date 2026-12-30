//! D-430 (`[compat] invocaciones_con_tiempos`): tiempos de las invocaciones, pedido del dueño
//! ("no tiene cds para castear invocaciones, lo que provoca que pueda castear un montón
//! juntas"):
//!
//! - El llamado al familiar tarda [`TIEMPO_FAMILIAR_MS`] (antes 3 s) y las demás invocaciones
//!   (`Tipo=4` de `Hechizos.dat`: elementales, Implorar ayuda, Sirviente invisible...)
//!   [`TIEMPO_INVOCACION_MS`] (antes eran instantáneas). Moverse, recibir daño o morir las
//!   corta, como el llamado al familiar (D-350). El maná se cobra al terminar.
//! - No se encadenan: mientras invoca no puede empezar otra, y entre el comienzo de una y el
//!   de la siguiente pasa al menos su tiempo (también si la anterior se cortó).
//! - Las criaturas invocadas duran [`DURACION_MAX_MS`] y se desvanecen (sin contar como
//!   muertas). Reemplaza el contador `TiempoExistencia` de `IntervaloInvocacion` (1001 tics
//!   del timer del juego, que sólo corría con el dueño vivo).
//! - Si matan una invocación o al familiar, el dueño espera [`ESPERA_TRAS_MUERTE_MS`] para
//!   volver a invocar cualquier cosa (criaturas o familiar).
//! - Se respeta el máximo de mascotas (`MAXMASCOTAS`): con el máximo ni empieza.

use crate::send::font;
use crate::world::World;
use ao_data::consts::{trigger, MAXMASCOTAS};
use ao_data::maps::WorldPos;
use vb6compat::VbResult;

/// Llamado al familiar.
pub const TIEMPO_FAMILIAR_MS: i32 = 5000;
/// Las demás invocaciones.
pub const TIEMPO_INVOCACION_MS: i32 = 3000;
/// Cuánto vive una criatura invocada.
pub const DURACION_MAX_MS: i32 = 60_000;
/// Espera para volver a invocar después de que maten una invocación o al familiar.
pub const ESPERA_TRAS_MUERTE_MS: i32 = 15_000;

/// Una invocación en curso.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvocacionPendiente {
    /// Índice del hechizo en `Hechizos.dat` y slot del libro desde el que se tiró.
    pub hechizo: i16,
    pub slot: i16,
    /// Baldosa elegida.
    pub destino: WorldPos,
    pub inicio: i32,
    /// Dónde estaba el que invoca (moverse la corta).
    pub pos: WorldPos,
    /// Su vida (bajar de acá la corta; si se cura, sube).
    pub hp: i16,
}

/// Estado de invocaciones de un personaje (no se guarda).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EstadoInvocaciones {
    pub pendiente: Option<InvocacionPendiente>,
    /// Comienzo de la última invocación de criaturas.
    pub ultima_invocacion: Option<i32>,
    /// Comienzo del último llamado al familiar.
    pub ultimo_familiar: Option<i32>,
    /// Hasta cuándo no puede invocar porque le mataron una invocación o el familiar.
    pub espera_hasta: Option<i32>,
    /// Criaturas invocadas vivas: (índice del NPC, cuándo apareció).
    pub invocadas: Vec<(i16, i32)>,
}

/// Segundos (redondeando para arriba) de `ms`.
fn segundos(ms: i32) -> i32 {
    (ms.max(0) + 999) / 1000
}

impl World {
    /// Tiempo del llamado al familiar.
    pub fn tiempo_llamado_familiar(&self) -> i32 {
        if self.opts.invocaciones_con_tiempos {
            TIEMPO_FAMILIAR_MS
        } else {
            crate::familiares::TIEMPO_INVOCACION_MS
        }
    }

    /// Cuánto le falta a `ui` para poder invocar (0: puede): la espera tras una muerte y la
    /// del comienzo de la invocación anterior del mismo tipo (`familiar` o criaturas).
    fn espera_invocar(&self, ui: i16, familiar: bool) -> i32 {
        let ahora = self.tactual();
        let e = &self.users[ui as usize].invocacion;
        let tras_muerte = e.espera_hasta.map_or(0, |t| t.wrapping_sub(ahora));
        let (ultima, cada) = if familiar {
            (e.ultimo_familiar, TIEMPO_FAMILIAR_MS)
        } else {
            (e.ultima_invocacion, TIEMPO_INVOCACION_MS)
        };
        let entre = ultima.map_or(0, |t| cada - ahora.wrapping_sub(t));
        tras_muerte.max(entre).max(0)
    }

    /// Antes de llamar al familiar: `false` (y el aviso) si todavía no puede. Anota el comienzo.
    pub fn puede_llamar_familiar(&mut self, ui: i16) -> bool {
        if !self.opts.invocaciones_con_tiempos {
            return true;
        }
        if self.users[ui as usize].invocacion.pendiente.is_some() {
            self.write_console_msg(1, ui, "Ya estás invocando.", font::INFO);
            return false;
        }
        let falta = self.espera_invocar(ui, true);
        if falta > 0 {
            self.aviso_espera(ui, falta);
            return false;
        }
        self.users[ui as usize].invocacion.ultimo_familiar = Some(self.tactual());
        true
    }

    fn aviso_espera(&mut self, ui: i16, falta: i32) {
        let m = format!("Debes esperar {} segundos para volver a invocar.", segundos(falta));
        self.write_console_msg(1, ui, &m, font::INFO);
    }

    /// `HandleHechizoTerreno` de una invocación (`Tipo=4`) con la opción: empieza el casteo.
    /// No cobra nada; al terminar, [`World::invocaciones_juego`] la tira de verdad.
    pub fn empezar_invocacion(&mut self, ui: i16, uh: i16) -> VbResult<()> {
        let (pos, hp, slot, destino, invocando_familiar) = {
            let u = &self.users[ui as usize];
            let f = &u.flags;
            (
                u.pos,
                u.stats.min_hp,
                f.hechizo,
                WorldPos { map: f.target_map, x: f.target_x, y: f.target_y },
                u.familiar.invocando.is_some(),
            )
        };
        if !self.battle_puede_invocar(ui) {
            return Ok(());
        }
        if self.users[ui as usize].invocacion.pendiente.is_some() || invocando_familiar {
            self.write_console_msg(1, ui, "Ya estás invocando.", font::INFO);
            return Ok(());
        }
        if self.users[ui as usize].nro_mascotas >= MAXMASCOTAS as i16 {
            self.write_console_msg(1, ui, "No puedes controlar más criaturas.", font::INFO);
            return Ok(());
        }
        let segura = !self.map_info(pos.map)?.pk || self.tile(pos.map, pos.x, pos.y)?.trigger == trigger::ZONASEGURA as i32;
        if segura {
            self.write_console_msg(1, ui, "En zona segura no puedes invocar criaturas.", font::INFO);
            return Ok(());
        }
        let falta = self.espera_invocar(ui, false);
        if falta > 0 {
            self.aviso_espera(ui, falta);
            return Ok(());
        }
        let ahora = self.tactual();
        let sp = self.data.spells.get(uh as i32)?.clone();
        self.decir_palabras_magicas(&sp.palabras_magicas, ui);
        let e = &mut self.users[ui as usize].invocacion;
        e.ultima_invocacion = Some(ahora);
        e.pendiente = Some(InvocacionPendiente { hechizo: uh, slot, destino, inicio: ahora, pos, hp });
        let m = format!(
            "Invocando... ({} segundos; moverte o recibir daño lo interrumpe)",
            segundos(TIEMPO_INVOCACION_MS)
        );
        self.write_console_msg(1, ui, &m, font::INFO);
        Ok(())
    }

    /// Cada tic del juego: termina o corta las invocaciones en curso y hace desvanecer a las
    /// criaturas invocadas que cumplieron [`DURACION_MAX_MS`].
    pub fn invocaciones_juego(&mut self) {
        if !self.opts.invocaciones_con_tiempos {
            return;
        }
        let ahora = self.tactual();
        for ui in 1..=self.last_user {
            if self.users[ui as usize].invocacion.pendiente.is_some() {
                self.seguir_invocacion(ui, ahora);
            }
            if !self.users[ui as usize].invocacion.invocadas.is_empty() {
                self.vencer_invocadas(ui, ahora);
            }
        }
    }

    fn seguir_invocacion(&mut self, ui: i16, ahora: i32) {
        let Some(inv) = self.users[ui as usize].invocacion.pendiente else { return };
        let u = &self.users[ui as usize];
        if !u.flags.user_logged {
            self.users[ui as usize].invocacion.pendiente = None;
            return;
        }
        let cortada = if u.flags.muerto != 0 {
            Some("Tu invocación se interrumpió.")
        } else if u.pos != inv.pos {
            Some("Te moviste: la invocación se interrumpió.")
        } else if u.stats.min_hp < inv.hp {
            Some("Te golpearon: la invocación se interrumpió.")
        } else {
            None
        };
        if let Some(m) = cortada {
            self.users[ui as usize].invocacion.pendiente = None;
            self.write_console_msg(1, ui, m, font::INFO);
            return;
        }
        let hp = u.stats.min_hp;
        if let Some(p) = self.users[ui as usize].invocacion.pendiente.as_mut() {
            p.hp = p.hp.max(hp);
        }
        if ahora.wrapping_sub(inv.inicio) < TIEMPO_INVOCACION_MS {
            return;
        }
        self.users[ui as usize].invocacion.pendiente = None;
        if let Err(e) = self.terminar_invocacion(ui, inv) {
            tracing::error!("terminar_invocacion: {e:?}");
        }
    }

    /// Tira la invocación de verdad, desde el mismo slot y sobre la baldosa elegida (si el
    /// libro cambió, no hace nada).
    fn terminar_invocacion(&mut self, ui: i16, inv: InvocacionPendiente) -> VbResult<()> {
        if self.users[ui as usize].stats.hechizo(inv.slot as i32).ok() != Some(inv.hechizo) {
            return Ok(());
        }
        let antes = {
            let f = &mut self.users[ui as usize].flags;
            let antes = (f.hechizo, f.target_map, f.target_x, f.target_y);
            f.hechizo = inv.slot;
            f.target_map = inv.destino.map;
            f.target_x = inv.destino.x;
            f.target_y = inv.destino.y;
            antes
        };
        let r = self.terminar_invocacion_en(ui, inv.hechizo);
        let f = &mut self.users[ui as usize].flags;
        f.hechizo = antes.0;
        f.target_map = antes.1;
        f.target_x = antes.2;
        f.target_y = antes.3;
        r
    }

    fn terminar_invocacion_en(&mut self, ui: i16, uh: i16) -> VbResult<()> {
        if !self.puede_lanzar(ui, uh)? {
            return Ok(());
        }
        let antes = self.invisibilidad_antes_de_lanzar(ui); // D-426: el maná se cobra recién acá
        // Las palabras mágicas ya se dijeron al empezar.
        self.terminando_invocacion = true;
        self.palabras_dichas = true;
        let r = self.handle_hechizo_terreno(ui, uh);
        self.palabras_dichas = false;
        self.terminando_invocacion = false;
        r?;
        self.invisibilidad_despues_de_lanzar(ui, uh, antes)
    }

    /// Gancho de `HechizoInvocacion`: anota la criatura recién invocada.
    pub fn invocacion_aparecio(&mut self, ui: i16, ni: i16) {
        if self.opts.invocaciones_con_tiempos {
            let ahora = self.tactual();
            self.users[ui as usize].invocacion.invocadas.push((ni, ahora));
        }
    }

    fn vencer_invocadas(&mut self, ui: i16, ahora: i32) {
        let lista = std::mem::take(&mut self.users[ui as usize].invocacion.invocadas);
        let mut quedan = Vec::with_capacity(lista.len());
        for (ni, t) in lista {
            let sigue = self.users[ui as usize].mascotas_index.contains(&ni)
                && self.npcs.get(ni as usize).is_some_and(|n| n.flags.npc_active && n.maestro_user == ui);
            if !sigue {
                continue;
            }
            if ahora.wrapping_sub(t) < DURACION_MAX_MS {
                quedan.push((ni, t));
                continue;
            }
            let nombre = self.npcs[ni as usize].name.clone();
            // Desvanecerse no es morir: sin la espera de ESPERA_TRAS_MUERTE_MS.
            self.quitar_npc(ni);
            self.write_console_msg(1, ui, &format!("Tu {nombre} se desvanece."), font::INFO);
        }
        self.users[ui as usize].invocacion.invocadas.extend(quedan);
    }

    /// Gancho de `MuereNpc` (antes de sacarlo): si era una invocación (`TiempoExistencia`) o
    /// el familiar de alguien, su dueño espera [`ESPERA_TRAS_MUERTE_MS`] para volver a invocar.
    pub fn invocacion_muerta(&mut self, ni: i16) {
        if !self.opts.invocaciones_con_tiempos {
            return;
        }
        let (amo, invocada, nombre) = {
            let n = &self.npcs[ni as usize];
            (n.maestro_user, n.contadores.tiempo_existencia > 0, n.name.clone())
        };
        let ui = match self.duenio_familiar(ni) {
            Some(ui) => ui,
            None if amo > 0 && invocada => amo,
            None => return,
        };
        if !self.users[ui as usize].flags.user_logged {
            return;
        }
        let hasta = self.tactual().wrapping_add(ESPERA_TRAS_MUERTE_MS);
        let e = &mut self.users[ui as usize].invocacion;
        e.espera_hasta = Some(hasta);
        e.invocadas.retain(|&(n, _)| n != ni);
        let m = format!(
            "{nombre} murió: debes esperar {} segundos para volver a invocar.",
            segundos(ESPERA_TRAS_MUERTE_MS)
        );
        self.write_console_msg(1, ui, &m, font::INFO);
    }
}

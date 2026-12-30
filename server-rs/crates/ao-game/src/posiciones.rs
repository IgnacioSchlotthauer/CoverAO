//! D-422 (`[compat] posiciones_validas`): nadie queda parado en una baldosa bloqueada ni
//! comparte baldosa con una criatura.
//!
//! - **Respawn sobre un usuario**: `CrearNPC` (MODULO_NPCs.bas:349) pone a las criaturas con
//!   `PosOrig=1` (y a las de las invasiones) en su posición original sin mirar si hay alguien
//!   parado ahí: la criatura aparecía encima del usuario. Con la opción se usa la baldosa legal
//!   más cercana a la original (`ClosestLegalPos`); la original queda guardada para el próximo
//!   respawn.
//! - **Warps a una baldosa bloqueada**: `WarpUserChar` no mira el bloqueo. El staff con
//!   Shift + click (`WarpChar "YO"`, como el `MainViewPic_Click` del cliente VB6) o `/TELEP`
//!   podía caer en una pared o en el negro de afuera de un dungeon; clickeando la cabeza del
//!   propio personaje (la baldosa de arriba) se avanzaba una baldosa hacia el norte por click,
//!   atravesando paredes (mapa 833, 54,23). Con la opción, un warp a una baldosa bloqueada o
//!   fuera del área jugable termina en la baldosa libre más cercana.
//! - **Al entrar y cada segundo**: si el usuario está en una baldosa bloqueada o fuera de los
//!   bordes (charfile viejo, mapa editado) o una criatura quedó encima suyo, se lo lleva a la
//!   baldosa libre más cercana.

use ao_data::maps::WorldPos;
use vb6compat::VbResult;

use crate::send::font;
use crate::world::World;

/// Radio máximo de búsqueda de una baldosa libre (todo el mapa: se busca en anillos y se
/// corta en el primero con una libre).
const RADIO_BUSQUEDA: i16 = 100;

impl World {
    /// ¿Puede estar parado un usuario en `(x, y)`? Dentro de los bordes y sin bloqueo (no mira
    /// quién está ahí).
    pub fn baldosa_caminable(&self, map: i16, x: i16, y: i16) -> bool {
        self.in_map_bounds(map, x, y) && self.tile(map, x, y).map(|t| t.blocked != 1).unwrap_or(false)
    }

    /// La baldosa libre (sin bloqueo, sin usuario salvo `ui`, sin criatura, sin portal) más
    /// cercana a `(x, y)`, sin contar `(x, y)`. Prefiere agua si `agua`, tierra si no; si no hay
    /// ninguna de esa clase, cualquiera.
    pub fn baldosa_libre_cercana(
        &self,
        ui: i16,
        map: i16,
        x: i16,
        y: i16,
        agua: bool,
    ) -> VbResult<Option<(i16, i16)>> {
        for exigir_clase in [true, false] {
            for r in 1..=RADIO_BUSQUEDA {
                let mut mejor: Option<(i32, i16, i16)> = None;
                for ty in (y - r)..=(y + r) {
                    for tx in (x - r)..=(x + r) {
                        if (tx - x).abs() != r && (ty - y).abs() != r {
                            continue;
                        }
                        if !self.baldosa_caminable(map, tx, ty) {
                            continue;
                        }
                        let t = self.tile(map, tx, ty)?;
                        if (t.user_index != 0 && t.user_index != ui) || t.npc_index != 0 || t.tile_exit.map != 0 {
                            continue;
                        }
                        if exigir_clase && self.hay_agua(map, tx, ty) != agua {
                            continue;
                        }
                        let d = ((tx - x) as i32).pow(2) + ((ty - y) as i32).pow(2);
                        if mejor.map_or(true, |(m, _, _)| d < m) {
                            mejor = Some((d, tx, ty));
                        }
                    }
                }
                if let Some((_, bx, by)) = mejor {
                    return Ok(Some((bx, by)));
                }
            }
        }
        Ok(None)
    }

    /// Destino de un warp de `ui`: el pedido si se puede estar parado ahí; si está bloqueado o
    /// fuera de los bordes, la baldosa libre más cercana (si no hay ninguna, el pedido).
    pub fn destino_warp_valido(&self, ui: i16, map: i16, x: i16, y: i16) -> VbResult<(i16, i16)> {
        if !self.opts.posiciones_validas || !self.mapa_valido(map) {
            return Ok((x, y));
        }
        if self.baldosa_caminable(map, x, y) {
            let otro = self.tile(map, x, y)?.user_index;
            if otro == 0 || otro == ui {
                return Ok((x, y));
            }
            // D-648: ocupada por otro jugador: la de al lado, en tierra o en agua como la pedida.
            let agua = self.hay_agua(map, x, y);
            return Ok(self.baldosa_libre_cercana(ui, map, x, y, agua)?.unwrap_or((x, y)));
        }
        let b = self.borders;
        let (cx, cy) = (x.clamp(b.min_x, b.max_x), y.clamp(b.min_y, b.max_y));
        let agua = self.puede_atravesar_agua(ui);
        if self.baldosa_caminable(map, cx, cy) {
            let t = self.tile(map, cx, cy)?;
            if (t.user_index == 0 || t.user_index == ui) && t.npc_index == 0 {
                return Ok((cx, cy));
            }
        }
        Ok(self.baldosa_libre_cercana(ui, map, cx, cy, agua)?.unwrap_or((x, y)))
    }

    /// Dónde aparece una criatura que vuelve a su posición original `orig`: ahí si es legal
    /// (`LegalPosNPC`: sin bloqueo, sin usuario vivo, sin criatura), si no la legal más cercana
    /// (`ClosestLegalPos`). Sin la opción, `orig` (como el VB6).
    pub fn posicion_respawn_npc(&self, orig: WorldPos, puede_agua: bool, puede_tierra: bool) -> VbResult<WorldPos> {
        if !self.opts.posiciones_validas || self.legal_pos_npc(orig.map, orig.x, orig.y, puede_agua)? {
            return Ok(orig);
        }
        let mut np = WorldPos::default();
        self.closest_legal_pos(orig, &mut np, puede_agua, puede_tierra)?;
        if np.x == 0 || np.y == 0 {
            self.closest_legal_pos(orig, &mut np, puede_agua, true)?;
        }
        if np.x == 0 || np.y == 0 {
            return Ok(orig);
        }
        Ok(WorldPos { map: orig.map, x: np.x, y: np.y })
    }

    /// ¿Está `ui` en una baldosa donde no debería (bloqueada, fuera de los bordes o con una
    /// criatura encima)?
    fn posicion_invalida(&self, ui: i16) -> bool {
        let p = self.users[ui as usize].pos;
        if !self.mapa_valido(p.map) {
            return false;
        }
        if !self.baldosa_caminable(p.map, p.x, p.y) {
            return true;
        }
        self.tile(p.map, p.x, p.y).map(|t| t.npc_index != 0).unwrap_or(false)
    }

    /// Al entrar (antes de crear el personaje en el mapa): si la posición guardada está
    /// bloqueada o fuera de los bordes, la baldosa libre más cercana.
    pub fn corregir_posicion_al_entrar(&mut self, ui: i16) -> VbResult<()> {
        if !self.opts.posiciones_validas {
            return Ok(());
        }
        let p = self.users[ui as usize].pos;
        if !self.mapa_valido(p.map) || self.baldosa_caminable(p.map, p.x, p.y) {
            return Ok(());
        }
        let (x, y) = self.destino_warp_valido(ui, p.map, p.x, p.y)?;
        if (x, y) != (p.x, p.y) {
            tracing::warn!(
                "D-422: {} entraba en {}-{}-{} (bloqueada), se lo pone en {x},{y}",
                self.users[ui as usize].name,
                p.map,
                p.x,
                p.y
            );
            let u = &mut self.users[ui as usize];
            u.pos.x = x;
            u.pos.y = y;
        }
        Ok(())
    }

    /// Cada segundo: el usuario en una baldosa bloqueada, fuera de los bordes o debajo de una
    /// criatura va a la baldosa libre más cercana.
    pub fn posiciones_segundo(&mut self) {
        if !self.opts.posiciones_validas {
            return;
        }
        for ui in 1..=self.last_user {
            if !self.users[ui as usize].flags.user_logged || !self.posicion_invalida(ui) {
                continue;
            }
            let p = self.users[ui as usize].pos;
            let agua = self.puede_atravesar_agua(ui);
            let destino = match self.baldosa_libre_cercana(ui, p.map, p.x.clamp(1, 100), p.y.clamp(1, 100), agua) {
                Ok(Some(d)) => d,
                _ => continue,
            };
            tracing::warn!(
                "D-422: {} estaba en {}-{}-{} (bloqueada o con una criatura), se lo lleva a {},{}",
                self.users[ui as usize].name,
                p.map,
                p.x,
                p.y,
                destino.0,
                destino.1
            );
            if let Err(e) = self.warp_user_char(ui, p.map, destino.0, destino.1, false) {
                tracing::error!("posiciones_segundo: {e}");
                continue;
            }
            self.write_console_msg(
                1,
                ui,
                "Estabas en un lugar inválido: se te movió al lugar libre más cercano.",
                font::INFO,
            );
        }
    }
}

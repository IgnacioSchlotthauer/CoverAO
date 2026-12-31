//! Port de `AI_NPC.bas`, `FindDirection`/`Rodeado`/`PuedeNpc` (GameLogic.bas) y los
//! timers `TIMER_AI` / `npcataca` de `frmMain.frm`.

use crate::consts::{ELEMENTALFUEGO, RANGO_VISION_X, RANGO_VISION_Y};
use crate::gamelogic::head_to_pos;
use crate::inv::distancia;
use crate::npc::tipo_ai;
use crate::send::font;
use crate::world::World;
use ao_data::consts::{heading, npc_type};
use ao_data::maps::WorldPos;
use vb6compat::num::sgn;
use vb6compat::VbResult;

/// `Distance` (Matematicas.bas:41): distancia euclídea.
pub fn distance(x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
    ((y1 - y2).powi(2) + (x1 - x2).powi(2)).sqrt()
}

/// (signo X, signo Y, paso frontal, dirección, alternativa A, dir A, alternativa B, dir B).
type EjeFindDirection = (i16, i16, (i16, i16), u8, (i16, i16), u8, (i16, i16), u8);

/// Valores de un `For i = a To b Step s` de VB6.
fn vb_for(a: i32, b: i32, step: i32) -> Vec<i32> {
    let mut v = Vec::new();
    let mut i = a;
    if step > 0 {
        while i <= b {
            v.push(i);
            i += step;
        }
    } else {
        while i >= b {
            v.push(i);
            i += step;
        }
    }
    v
}

/// Signos (NS, EO) según la dirección de un NPC inmovilizado (AI_NPC.bas:219).
fn signos(h: i32) -> (i16, i16) {
    match h as u8 {
        heading::NORTH => (-1, 0),
        heading::EAST => (0, 1),
        heading::SOUTH => (1, 0),
        heading::WEST => (0, -1),
        _ => (0, 0),
    }
}

/// D-291: cada cuántos tics de IA (~380 ms) pega el veneno a una criatura (~3 s).
pub const VENENO_NPC_CADA: i16 = 8;
/// D-291: cuánto dura el veneno en una criatura, en tics de IA (~30 s).
pub const VENENO_NPC_TICS: i16 = 80;
/// D-649: lo más que saca, por punto de fuerza, la parte del veneno que va por la vida de la criatura si vino de
/// una flecha (con fuerza 2 son unos 30 por segundo, como el fuego). Una sola flecha cada medio minuto le sacaba
/// 135 por segundo a una criatura de 40.500 de vida: el Cazador subía el doble de rápido desde el nivel 40.
pub const VENENO_DE_FLECHA_TOPE: i32 = 40;

impl World {
    /// `PuedeNpc` (GameLogic.bas:1229). Sin chequeo de límites (error 9 fuera del mapa).
    pub fn puede_npc(&self, map: i16, x: i16, y: i16) -> VbResult<bool> {
        let t = self.tile(map, x, y)?;
        Ok(t.npc_index == 0 && t.blocked == 0 && t.user_index == 0)
    }

    /// `Rodeado` (GameLogic.bas:1218): el original consulta cuatro veces el mismo
    /// tile `(X + 1, Y)` (R-041).
    pub fn rodeado(&self, pos: WorldPos) -> VbResult<bool> {
        Ok(!self.puede_npc(pos.map, pos.x + 1, pos.y)?)
    }

    /// `FindDirection` (GameLogic.bas:940). 0 si no hay que moverse.
    pub fn find_direction(&mut self, npci: i16, target: WorldPos) -> VbResult<u8> {
        use heading::{EAST, NORTH, SOUTH, WEST};
        let (pos, old) = {
            let n = self.npc(npci as i32)?;
            (n.pos, n.old_pos)
        };
        let x = pos.x - target.x;
        let y = pos.y - target.y;
        let (sx, sy) = (sgn(x as f64), sgn(y as f64));
        if sx == 0 && sy == 0 {
            return Ok(0);
        }
        if distancia(pos, target) == 1 {
            return Ok(0);
        }
        if self.rodeado(target)? {
            return Ok(0);
        }
        let m = pos.map;
        let p = |w: &World, dx: i16, dy: i16| w.puede_npc(m, pos.x + dx, pos.y + dy);

        // Ejes puros: Sur, Norte, Oeste, Este.
        let ejes: [EjeFindDirection; 4] = [
            (0, -1, (0, 1), SOUTH, (-1, 0), WEST, (1, 0), EAST),
            (0, 1, (0, -1), NORTH, (-1, 0), WEST, (1, 0), EAST),
            (1, 0, (-1, 0), WEST, (0, -1), NORTH, (0, 1), SOUTH),
            (-1, 0, (1, 0), EAST, (0, -1), NORTH, (0, 1), SOUTH),
        ];
        for (ex, ey, (fx, fy), fh, (ax, ay), ah, (bx, by), bh) in ejes {
            if sx == ex && sy == ey {
                if !p(self, fx, fy)? {
                    if self.rng.random_number(1, 10) > 5 {
                        return Ok(if p(self, ax, ay)? { ah } else { bh });
                    } else {
                        return Ok(if p(self, bx, by)? { bh } else { ah });
                    }
                }
                return Ok(fh);
            }
        }

        // NW
        if sx == 1 && sy == 1 {
            let mut puede_x = p(self, -1, 0)?;
            let mut puede_y = p(self, 0, 1)?;
            if puede_x && puede_y {
                puede_x = old.x != pos.x - 1;
                puede_y = old.y != pos.y - 1;
                if puede_x && puede_y {
                    return Ok(if self.rng.random_number(1, 20) < 10 {
                        WEST
                    } else {
                        NORTH
                    });
                } else if puede_x {
                    return Ok(WEST);
                } else if puede_y {
                    return Ok(NORTH);
                }
            }
            return Ok(if !puede_y || old.y == pos.y - 1 {
                WEST
            } else {
                NORTH
            });
        }
        // NE
        if sx == -1 && sy == 1 {
            let mut puede_x = p(self, 1, 0)?;
            let mut puede_y = p(self, 0, 1)?;
            if puede_x && puede_y {
                puede_x = old.x != pos.x + 1;
                puede_y = old.y != pos.y - 1;
                if puede_x && puede_y {
                    return Ok(if self.rng.random_number(1, 20) < 10 {
                        EAST
                    } else {
                        NORTH
                    });
                } else if puede_x {
                    return Ok(EAST);
                } else if puede_y {
                    return Ok(NORTH);
                }
            }
            return Ok(if !puede_y || old.y == pos.y - 1 {
                EAST
            } else {
                NORTH
            });
        }
        // SW
        if sx == 1 && sy == -1 {
            let mut puede_x = p(self, -1, 0)?;
            let mut puede_y = p(self, 0, 1)?;
            if puede_x && puede_y {
                puede_x = old.x != pos.x - 1;
                puede_y = old.y != pos.y + 1;
                if puede_x && puede_y {
                    return Ok(if self.rng.random_number(1, 20) < 10 {
                        WEST
                    } else {
                        SOUTH
                    });
                } else if puede_x {
                    return Ok(WEST);
                } else if puede_y {
                    return Ok(SOUTH);
                }
            }
            return Ok(if !puede_y || old.y == pos.y + 1 {
                WEST
            } else {
                SOUTH
            });
        }
        // SE: única rama que puede caer al bloque "no pudo en nada".
        if sx == -1 && sy == -1 {
            let mut puede_x = p(self, 1, 0)?;
            let mut puede_y = p(self, 0, 1)?;
            if puede_x && puede_y {
                puede_x = old.x != pos.x + 1;
                puede_y = old.y != pos.y + 1;
                if puede_x && puede_y {
                    return Ok(if self.rng.random_number(1, 20) < 10 {
                        EAST
                    } else {
                        SOUTH
                    });
                } else if puede_x {
                    return Ok(EAST);
                } else if puede_y {
                    return Ok(SOUTH);
                }
            }
            if !puede_y && old.y == pos.y + 1 {
                return Ok(EAST);
            } else if puede_y && old.y != pos.y + 1 {
                return Ok(SOUTH);
            }
            let _ = p(self, -1, 0)?;
            let puede_y = p(self, 0, -1)?;
            return Ok(if !puede_y || old.y == pos.y - 1 {
                WEST
            } else {
                NORTH
            });
        }
        Ok(0)
    }

    /// `EfectoParalisisNpc` (General.bas:1040).
    pub fn efecto_paralisis_npc(&mut self, ni: i16) {
        let n = &mut self.npcs[ni as usize];
        if n.contadores.paralisis > 0 {
            n.contadores.paralisis -= 1;
        } else {
            n.flags.paralizado = 0;
            n.flags.inmovilizado = 0;
            self.se_solto(ni); // D-537
        }
    }

    /// D-291: veneno en criaturas. El VB6 marcaba `Envenenado` y no hacía nada; acá cada
    /// [`VENENO_NPC_CADA`] tics de IA saca `1..5 × fuerza` más medio por ciento de la vida máxima
    /// por punto de fuerza, durante [`VENENO_NPC_TICS`] tics. No mata: deja al menos 1 de vida
    /// (la muerte por veneno no tiene a quién darle la experiencia).
    pub fn efecto_veneno_npc(&mut self, ni: i16) {
        let fuerza = self.npcs[ni as usize].flags.envenenado as i32;
        if fuerza == 0 || self.jefe_protegido(ni) {
            return;
        }
        let tirada = self.rng.random_number(1, 5);
        // D-524: a un jefe el veneno no le saca un porcentaje de la vida.
        let por_vida = if self.es_jefe(ni) { 0 } else { self.npcs[ni as usize].stats.max_hp * fuerza / 200 };
        let n = &mut self.npcs[ni as usize];
        let por_vida = if n.contadores.veneno_de_flecha { por_vida.min(VENENO_DE_FLECHA_TOPE * fuerza) } else { por_vida };
        if n.contadores.veneno_restante <= 0 {
            n.flags.envenenado = 0;
            n.contadores.veneno = 0;
            return;
        }
        n.contadores.veneno_restante -= 1;
        n.contadores.veneno += 1;
        if n.contadores.veneno < VENENO_NPC_CADA {
            return;
        }
        n.contadores.veneno = 0;
        let dano = tirada * fuerza + por_vida;
        n.stats.min_hp = (n.stats.min_hp - dano).max(1);
    }

    /// `npcataca_Timer` (frmMain.frm:730).
    /// Con `npc_golpe_sin_doble` (D-431) sólo habilita a los que pegaron hace al menos
    /// `IntervaloNpcPuedeAtacar` (la IA habilita a los demás cuando se cumple).
    pub fn npc_ataca_timer(&mut self) {
        let (por_npc, ahora, iv) = (self.opts.npc_golpe_sin_doble, self.tactual(), self.data.server_ini.intervalos.npc_ataca);
        for i in 1..=self.last_npc {
            let n = &mut self.npcs[i as usize];
            if !por_npc || n.ultimo_ataque.map_or(true, |t| ahora.wrapping_sub(t) >= iv) {
                n.can_attack = 1;
            }
        }
    }

    /// D-431: antes de la IA de un NPC, lo habilita si ya pasó su intervalo desde su último
    /// ataque; devuelve si estaba habilitado (para anotar el ataque después).
    fn habilitar_ataque(&mut self, ni: i16) -> bool {
        if !self.opts.npc_golpe_sin_doble {
            return false;
        }
        let (ahora, iv) = (self.tactual(), self.data.server_ini.intervalos.npc_ataca);
        let n = &mut self.npcs[ni as usize];
        if n.can_attack == 0 && n.ultimo_ataque.is_some_and(|t| ahora.wrapping_sub(t) >= iv) {
            n.can_attack = 1;
        }
        n.can_attack == 1
    }

    /// `TIMER_AI_Timer` (frmMain.frm:773).
    pub fn timer_ai(&mut self) {
        if self.haciendo_bk || self.en_pausa {
            return;
        }
        let last = self.last_npc;
        for ni in 1..=last {
            if let Err(e) = self.timer_ai_npc(ni) {
                let (name, map) = {
                    let n = &self.npcs[ni as usize];
                    (n.name.clone(), n.pos.map)
                };
                tracing::error!("Error en TIMER_AI_Timer {name} mapa:{map} ({e:?})");
                self.muere_npc(ni, 0);
                return;
            }
        }
    }

    fn timer_ai_npc(&mut self, ni: i16) -> VbResult<()> {
        if !self.npcs[ni as usize].flags.npc_active {
            return Ok(());
        }
        let podia = self.habilitar_ataque(ni);
        let r = self.timer_ai_npc_inner(ni);
        self.avisar_estado_npc(ni);
        if podia && self.npcs[ni as usize].flags.npc_active && self.npcs[ni as usize].can_attack == 0 {
            self.npcs[ni as usize].ultimo_ataque = Some(self.tactual());
        }
        r
    }

    fn timer_ai_npc_inner(&mut self, ni: i16) -> VbResult<()> {
        self.efecto_veneno_npc(ni);
        if self.npcs[ni as usize].flags.paralizado == 1 {
            self.efecto_paralisis_npc(ni);
            return Ok(());
        }
        let e_p = self.es_pretoriano(ni);
        if e_p > 0 {
            // praetorians.bas no se porta: los NPCs 900-904 no existen en NPCs.dat (D-028).
            tracing::warn!("IA pretoriana ({e_p}) no portada para el NPC {ni}");
            return Ok(());
        }
        if self.npcs[ni as usize].flags.inmovilizado == 1 {
            self.efecto_paralisis_npc(ni);
        }
        let mapa = self.npcs[ni as usize].pos.map;
        if mapa > 0
            && self.map_info(mapa)?.num_users > 0
            && self.npcs[ni as usize].movement != tipo_ai::ESTATICO
        {
            self.npc_ai(ni);
        }
        Ok(())
    }

    /// `NPCAI` (AI_NPC.bas:680). Ante un error el NPC se quita y se respawnea.
    pub fn npc_ai(&mut self, ni: i16) {
        if let Err(e) = self.npc_ai_inner(ni) {
            let mi_npc = self.npcs[ni as usize].clone();
            tracing::error!(
                "NPCAI {} {} {} mapa:{} x:{} y:{} Mov:{} TargU:{} TargN:{} ({e:?})",
                mi_npc.name,
                mi_npc.maestro_user,
                mi_npc.maestro_npc,
                mi_npc.pos.map,
                mi_npc.pos.x,
                mi_npc.pos.y,
                mi_npc.movement,
                mi_npc.target,
                mi_npc.target_npc
            );
            self.quitar_npc(ni);
            if let Err(e) = self.respawn_npc(&mi_npc) {
                tracing::error!("ReSpawnNpc tras NPCAI: {e:?}");
            }
        }
    }

    fn npc_ai_inner(&mut self, ni: i16) -> VbResult<()> {
        // D-120: los guardias de las ciudades por facción defienden la ciudad.
        if self.guardia_defensor(ni) {
            return self.defensa_guardia_ai(ni);
        }
        // D-524: un jefe va contra el que más daño le hizo.
        if self.es_jefe(ni) && self.jefe_ai(ni)? {
            return Ok(());
        }
        // D-537: escapa, viene porque la llamaron o cura a otra.
        if self.astuta_ai(ni)? {
            return Ok(());
        }
        // D-621: va contra el primero que le pegó.
        let foco = self.foco_ai(ni)?;
        if foco == Some(true) {
            return Ok(());
        }
        let (maestro, tipo, hostile, alin) = {
            let n = &self.npcs[ni as usize];
            (n.maestro_user, n.npc_type, n.hostile, n.stats.alineacion)
        };
        if maestro == 0 && foco.is_none() {
            if tipo == npc_type::GUARDIA_REAL as i32 {
                self.guardias_ai(ni, false)?;
            } else if tipo == npc_type::GUARDIAS_CAOS as i32 {
                self.guardias_ai(ni, true)?;
            } else if hostile != 0 && alin != 0 {
                self.hostil_malvado_ai(ni)?;
            } else if hostile != 0 && alin == 0 {
                self.hostil_bueno_ai(ni)?;
            }
        }

        let (movement, inmov, tipo) = {
            let n = &self.npcs[ni as usize];
            (n.movement, n.flags.inmovilizado, n.npc_type)
        };
        match movement {
            tipo_ai::MUEVE_AL_AZAR => {
                if inmov == 1 {
                    return Ok(());
                }
                if self.rng.random_number(1, 12) == 3 {
                    let h = self
                        .rng
                        .random_number(heading::NORTH as i32, heading::WEST as i32);
                    self.move_npc_char(ni, h as u8);
                }
                if tipo == npc_type::GUARDIA_REAL as i32 {
                    self.persigue_criminal(ni)?;
                } else if tipo == npc_type::GUARDIAS_CAOS as i32 {
                    self.persigue_ciudadano(ni)?;
                }
            }
            tipo_ai::NPC_MALO_ATACA_USERS_BUENOS => self.ir_usuario_cercano(ni)?,
            tipo_ai::NPC_DEFENSA => self.seguir_agresor(ni)?,
            tipo_ai::GUARDIAS_ATACAN_CRIMINALES => self.persigue_criminal(ni)?,
            tipo_ai::SIGUE_AMO => {
                if inmov == 1 {
                    return Ok(());
                }
                self.seguir_amo(ni)?;
            }
            tipo_ai::NPC_ATACA_NPC => self.ai_npc_ataca_npc(ni)?,
            tipo_ai::NPC_PATHFINDING => {
                if inmov == 1 {
                    return Ok(());
                }
                if self.opts.caminan_bien && self.opts.foco_al_primero {
                    // Contra quién va lo decidió `foco_ai`: sin nadie, pasea como las demás.
                    if self.rng.random_number(0, 10) == 0 {
                        let h = self.rng.random_number(heading::NORTH as i32, heading::WEST as i32);
                        self.move_npc_char(ni, h as u8);
                    }
                    return Ok(());
                }
                if self.re_calculate_path(ni)? {
                    self.path_finding_ai(ni)?;
                    if self.npcs[ni as usize].pfinfo.no_path {
                        let h = self
                            .rng
                            .random_number(heading::NORTH as i32, heading::WEST as i32);
                        self.move_npc_char(ni, h as u8);
                    }
                } else if !self.path_end(ni) {
                    self.follow_path(ni)?;
                } else {
                    self.npcs[ni as usize].pfinfo.path_lenght = 0;
                }
            }
            _ => {}
        }
        Ok(())
    }

    pub(crate) fn mirar(&mut self, ni: i16, h: u8) {
        let (b, hd) = {
            let n = &self.npcs[ni as usize];
            (n.ch.body, n.ch.head)
        };
        if self.opts.caminan_bien && self.npcs[ni as usize].ch.heading == h as i32 {
            return; // El paquete, además, le borra el efecto que tenga encima.
        }
        self.change_npc_char(ni, b, hd, h as i32);
    }

    /// Posición vecina en `headingloop` si el NPC puede mirar hacia ahí.
    pub(crate) fn vecino(&self, ni: i16, h: u8) -> Option<WorldPos> {
        let n = &self.npcs[ni as usize];
        if n.flags.inmovilizado == 0 || h as i32 == n.ch.heading || self.opts.inmovilizada_se_defiende {
            let mut p = n.pos;
            head_to_pos(h as i32, &mut p);
            if self.in_map_bounds(p.map, p.x, p.y) {
                return Some(p);
            }
        }
        None
    }

    /// `GuardiasAI` (AI_NPC.bas:63).
    fn guardias_ai(&mut self, ni: i16, del_caos: bool) -> VbResult<()> {
        for h in heading::NORTH..=heading::WEST {
            let Some(p) = self.vecino(ni, h) else {
                continue;
            };
            let ui = self.tile(p.map, p.x, p.y)?.user_index;
            if ui <= 0 {
                continue;
            }
            let (muerto, perseg) = {
                let u = self.user(ui as i32)?;
                (u.flags.muerto, u.flags.admin_perseguible)
            };
            if muerto != 0 || !perseg {
                continue;
            }
            let (attacked_by, follow) = {
                let n = &self.npcs[ni as usize];
                (n.flags.attacked_by, n.flags.follow)
            };
            // VB6: `esRene` (guardia real) / `Not esRene` (guardia del caos); con ciudades por
            // facción (D-075), los de las facciones enemigas de la ciudad.
            let objetivo = self.guardia_enemigo(ni, ui, del_caos);
            if objetivo || (attacked_by == ui && !follow) {
                if self.npc_ataca_user(ni, ui)? {
                    self.mirar(ni, h);
                }
                return Ok(());
            }
        }
        self.restore_old_movement(ni);
        Ok(())
    }

    /// `HostilMalvadoAI` (AI_NPC.bas:119).
    fn hostil_malvado_ai(&mut self, ni: i16) -> VbResult<()> {
        for h in heading::NORTH..=heading::WEST {
            let Some(p) = self.vecino(ni, h) else {
                continue;
            };
            let (ui, npci) = {
                let t = self.tile(p.map, p.x, p.y)?;
                (t.user_index, t.npc_index)
            };
            if ui > 0 {
                if self.user(ui as i32)?.flags.muerto == 0 {
                    let (lanza, doble) = {
                        let n = &self.npcs[ni as usize];
                        (n.flags.lanza_spells, n.flags.ataca_doble)
                    };
                    if lanza != 0 {
                        if doble != 0 && self.rng.random_number(0, 1) != 0 {
                            if self.npc_ataca_user(ni, ui)? {
                                self.mirar(ni, h);
                            }
                            return Ok(());
                        }
                        self.mirar(ni, h);
                        self.npc_lanza_un_spell(ni, ui)?;
                    }
                    if self.npc_ataca_user(ni, ui)? {
                        self.mirar(ni, h);
                    }
                    return Ok(());
                }
            } else if npci > 0 {
                let (amo, par) = {
                    let o = self.npc(npci as i32)?;
                    (o.maestro_user, o.flags.paralizado)
                };
                if amo > 0 && par == 0 {
                    self.mirar(ni, h);
                    self.npc_ataca_npc(ni, npci, false)?;
                    return Ok(());
                }
            }
        }
        self.restore_old_movement(ni);
        Ok(())
    }

    /// `HostilBuenoAI` (AI_NPC.bas:177).
    fn hostil_bueno_ai(&mut self, ni: i16) -> VbResult<()> {
        for h in heading::NORTH..=heading::WEST {
            let Some(p) = self.vecino(ni, h) else {
                continue;
            };
            let ui = self.tile(p.map, p.x, p.y)?.user_index;
            if ui > 0 && ui == self.npcs[ni as usize].flags.attacked_by {
                let (muerto, perseg) = {
                    let u = self.user(ui as i32)?;
                    (u.flags.muerto, u.flags.admin_perseguible)
                };
                if muerto == 0 && perseg {
                    if self.npcs[ni as usize].flags.lanza_spells > 0 {
                        self.npc_lanza_un_spell(ni, ui)?;
                    }
                    if self.npc_ataca_user(ni, ui)? {
                        self.mirar(ni, h);
                    }
                    return Ok(());
                }
            }
        }
        self.restore_old_movement(ni);
        Ok(())
    }

    fn usuarios_del_mapa(&self, map: i16) -> Vec<i16> {
        self.conn_groups
            .get(map as usize)
            .cloned()
            .unwrap_or_default()
    }

    /// Hacia dónde ve la criatura inmovilizada: sólo adelante (VB6) o, con `inmovilizada_se_defiende` (D-593), para todos
    /// lados.
    fn mira_quieta(&self, ni: i16) -> Option<(i16, i16)> {
        (!self.opts.inmovilizada_se_defiende).then(|| signos(self.npcs[ni as usize].ch.heading))
    }

    /// `(Abs(dx) <= RANGO_X [And Sgn(dx) = EO], Abs(dy) <= RANGO_Y [And Sgn(dy) = NS])`.
    pub(crate) fn en_vision(&self, ni: i16, ui: i16, signo: Option<(i16, i16)>) -> bool {
        let np = self.npcs[ni as usize].pos;
        let up = self.users[ui as usize].pos;
        let (dx, dy) = (up.x - np.x, up.y - np.y);
        let mut ok = dx.abs() <= RANGO_VISION_X && dy.abs() <= RANGO_VISION_Y;
        if let Some((ns, eo)) = signo {
            ok = ok && sgn(dx as f64) == eo && sgn(dy as f64) == ns;
        }
        ok
    }

    pub(crate) fn visible_vivo(&self, ui: i16) -> bool {
        let f = &self.users[ui as usize].flags;
        f.muerto == 0 && f.invisible == 0 && f.oculto == 0
    }

    /// D-414: un paso del familiar hacia `target`. `FindDirection` no sirve para seguir al
    /// dueño: no se mueve si la baldosa al este del dueño está ocupada (`Rodeado`). Prueba
    /// primero el eje con más distancia, después el otro y por último los perpendiculares,
    /// sin volver a la baldosa de la que vino.
    pub(crate) fn paso_familiar(&mut self, ni: i16, target: WorldPos) -> VbResult<()> {
        use heading::{EAST, NORTH, SOUTH, WEST};
        if self.opts.caminan_bien {
            return self.dar_paso(ni, target, 1).map(|_| ());
        }
        let (pos, old) = {
            let n = &self.npcs[ni as usize];
            (n.pos, n.old_pos)
        };
        let (dx, dy) = (target.x - pos.x, target.y - pos.y);
        let hx = if dx > 0 { (EAST, 1i16) } else { (WEST, -1) };
        let hy = if dy > 0 { (SOUTH, 1i16) } else { (NORTH, -1) };
        let mut orden: Vec<(u8, i16, i16)> = Vec::with_capacity(4);
        let ex = (hx.0, hx.1, 0);
        let ey = (hy.0, 0, hy.1);
        if dx.abs() >= dy.abs() {
            if dx != 0 {
                orden.push(ex);
            }
            if dy != 0 {
                orden.push(ey);
            }
            orden.push((NORTH, 0, -1));
            orden.push((SOUTH, 0, 1));
        } else {
            if dy != 0 {
                orden.push(ey);
            }
            if dx != 0 {
                orden.push(ex);
            }
            orden.push((WEST, -1, 0));
            orden.push((EAST, 1, 0));
        }
        for (h, mx, my) in orden {
            let (nx, ny) = (pos.x + mx, pos.y + my);
            if nx == old.x && ny == old.y && old.map == pos.map {
                continue;
            }
            if self.puede_npc(pos.map, nx, ny)? {
                self.move_npc_char(ni, h);
                return Ok(());
            }
        }
        Ok(())
    }

    /// Como [`World::moverse_hacia`], contra el que pelea.
    pub(crate) fn moverse_contra(&mut self, ni: i16, ui: i16) -> VbResult<()> {
        if self.opts.caminan_bien {
            return self.paso_contra(ni, ui).map(|_| ());
        }
        self.moverse_hacia(ni, self.users[ui as usize].pos)
    }

    pub(crate) fn moverse_hacia(&mut self, ni: i16, target: WorldPos) -> VbResult<()> {
        if self.opts.caminan_bien {
            return self.dar_paso(ni, target, 1).map(|_| ());
        }
        let h = self.find_direction(ni, target)?;
        self.move_npc_char(ni, h);
        Ok(())
    }

    /// `IrUsuarioCercano` (AI_NPC.bas:211).
    fn ir_usuario_cercano(&mut self, ni: i16) -> VbResult<()> {
        let (inmov, map) = {
            let n = &self.npcs[ni as usize];
            (n.flags.inmovilizado, n.pos.map)
        };
        let lista = self.usuarios_del_mapa(map);
        if inmov == 1 {
            let s = self.mira_quieta(ni);
            for ui in lista {
                // El VB6 les tiraba también a los invisibles.
                let blanco = if s.is_some() {
                    self.users[ui as usize].flags.muerto == 0
                } else {
                    self.visible_vivo(ui) && self.users[ui as usize].flags.admin_perseguible
                };
                if self.en_vision(ni, ui, s) && blanco {
                    if self.npcs[ni as usize].flags.lanza_spells != 0 {
                        self.npc_lanza_un_spell(ni, ui)?;
                    }
                    return Ok(());
                }
            }
        } else {
            for ui in lista {
                if self.en_vision(ni, ui, None) {
                    if self.visible_vivo(ui) && self.users[ui as usize].flags.admin_perseguible {
                        if self.npcs[ni as usize].flags.lanza_spells != 0 {
                            self.npc_lanza_un_spell(ni, ui)?;
                        }
                        self.perseguir(ni, ui)?;
                        return Ok(());
                    }
                    self.users[ui as usize].flags.admin_perseguible = true;
                }
            }
            if self.rng.random_number(0, 10) == 0 {
                let h = self
                    .rng
                    .random_number(heading::NORTH as i32, heading::WEST as i32);
                self.move_npc_char(ni, h as u8);
            }
        }
        self.restore_old_movement(ni);
        Ok(())
    }

    /// Ataque cuerpo a cuerpo de mascotas/defensores si están al lado
    /// (`If Distancia(...) <= 1 Then If Numero <> 92 Then NpcAtacaUser`).
    fn golpe_si_adyacente(&mut self, ni: i16, ui: i16) -> VbResult<()> {
        let (np, num) = {
            let n = &self.npcs[ni as usize];
            (n.pos, n.numero)
        };
        let up = self.users[ui as usize].pos;
        if distancia(up, np) <= 1 && num != 92 {
            if self.opts.caminan_bien {
                self.mirar_a(ni, up);
            }
            self.npc_ataca_user(ni, ui)?;
        }
        Ok(())
    }

    /// `SeguirAgresor` (AI_NPC.bas:287).
    fn seguir_agresor(&mut self, ni: i16) -> VbResult<()> {
        let (par, inmov, map) = {
            let n = &self.npcs[ni as usize];
            (n.flags.paralizado, n.flags.inmovilizado, n.pos.map)
        };
        let lista = self.usuarios_del_mapa(map);
        if par == 1 || inmov == 1 {
            let s = self.mira_quieta(ni);
            for ui in lista {
                if !self.en_vision(ni, ui, s)
                    || ui != self.npcs[ni as usize].flags.attacked_by
                {
                    continue;
                }
                let amo = self.npcs[ni as usize].maestro_user;
                if amo > 0 {
                    let ab = self.npcs[ni as usize].flags.attacked_by;
                    let ciuda_amo = self.user(amo as i32)?.faccion.ciudadano != 0;
                    let ciuda_ab = self.user(ab as i32)?.faccion.ciudadano != 0;
                    if ciuda_amo && ciuda_ab {
                        self.write_console_msg(
                            1,
                            amo,
                            "Las mascotas no atacaran a usuario de tu mismo bando.",
                            font::INFO,
                        );
                        self.flush_buffer(amo);
                        self.npcs[ni as usize].flags.attacked_by = 0;
                        return Ok(());
                    }
                }
                if self.visible_vivo(ui) {
                    let lanza = self.npcs[ni as usize].flags.lanza_spells;
                    if amo == 0 {
                        if lanza > 0 {
                            self.npc_lanza_un_spell(ni, ui)?;
                        } else {
                            self.golpe_si_adyacente(ni, ui)?;
                        }
                    } else if lanza > 0 {
                        if self.rng.random_number(1, 10) < 5 {
                            self.npc_lanza_un_spell(ni, ui)?;
                        } else {
                            self.golpe_si_adyacente(ni, ui)?;
                        }
                    } else {
                        self.golpe_si_adyacente(ni, ui)?;
                    }
                    return Ok(());
                }
            }
        } else {
            for ui in lista {
                if !self.en_vision(ni, ui, None) || ui != self.npcs[ni as usize].flags.attacked_by {
                    continue;
                }
                let amo = self.npcs[ni as usize].maestro_user;
                if amo > 0 {
                    let (seguro, armada) = {
                        let a = self.user(amo as i32)?;
                        (a.flags.seguro, a.faccion.armada_real == 1)
                    };
                    if !self.criminal(amo) && !self.criminal(ui) && (seguro || armada) {
                        self.write_console_msg(
                            1,
                            amo,
                            "La mascota no atacará a ciudadanos si eres miembro de la Armada Real o tienes el seguro activado",
                            font::INFO,
                        );
                        self.flush_buffer(amo);
                        self.npcs[ni as usize].flags.attacked_by = 0;
                        self.follow_amo(ni);
                        return Ok(());
                    }
                }
                if self.visible_vivo(ui) {
                    let bolo = if self.npcs[ni as usize].flags.lanza_spells > 0 {
                        self.rng.random_number(1, 10) > 5
                    } else {
                        false
                    };
                    if bolo {
                        self.npc_lanza_un_spell(ni, ui)?;
                    } else {
                        self.golpe_si_adyacente(ni, ui)?;
                    }
                    self.perseguir(ni, ui)?;
                    return Ok(());
                }
            }
        }
        self.restore_old_movement(ni);
        Ok(())
    }

    /// `RestoreOldMovement` (AI_NPC.bas:435).
    pub(crate) fn restore_old_movement(&mut self, ni: i16) {
        let n = &mut self.npcs[ni as usize];
        n.flags.attacked_by = 0;
        if n.maestro_user > 0 {
            // D-647: la mascota o el familiar vuelve con su dueño. Se quedaba parado donde terminó la pelea.
            self.follow_amo(ni);
            return;
        }
        n.movement = n.flags.old_movement;
        n.hostile = n.flags.old_hostil;
    }

    /// `PersigueCiudadano` (AI_NPC.bas:445). No mira `AdminPerseguible`. Con ciudades por
    /// facción (D-075) persigue a los enemigos de la facción de la ciudad.
    fn persigue_ciudadano(&mut self, ni: i16) -> VbResult<()> {
        let map = self.npcs[ni as usize].pos.map;
        for ui in self.usuarios_del_mapa(map) {
            if self.en_vision(ni, ui, None)
                && self.guardia_enemigo(ni, ui, true)
                && self.visible_vivo(ui)
            {
                if self.npcs[ni as usize].flags.lanza_spells > 0 {
                    self.npc_lanza_un_spell(ni, ui)?;
                }
                // El VB6 la dejaba caminar inmovilizada.
                if self.opts.inmovilizada_se_defiende && self.npcs[ni as usize].flags.inmovilizado == 1 {
                    return Ok(());
                }
                let up = self.users[ui as usize].pos;
                self.moverse_hacia(ni, up)?;
                return Ok(());
            }
        }
        self.restore_old_movement(ni);
        Ok(())
    }

    /// `PersigueCriminal` (AI_NPC.bas:478). Con ciudades por facción (D-075) persigue a los
    /// enemigos de la facción de la ciudad.
    fn persigue_criminal(&mut self, ni: i16) -> VbResult<()> {
        let (inmov, map) = {
            let n = &self.npcs[ni as usize];
            (n.flags.inmovilizado, n.pos.map)
        };
        let signo = if inmov == 1 { self.mira_quieta(ni) } else { None };
        for ui in self.usuarios_del_mapa(map) {
            if self.en_vision(ni, ui, signo)
                && self.guardia_enemigo(ni, ui, false)
                && self.visible_vivo(ui)
                && self.users[ui as usize].flags.admin_perseguible
            {
                if self.npcs[ni as usize].flags.lanza_spells > 0 {
                    self.npc_lanza_un_spell(ni, ui)?;
                }
                if inmov == 1 || self.npcs[ni as usize].flags.inmovilizado == 1 {
                    return Ok(());
                }
                let up = self.users[ui as usize].pos;
                self.moverse_hacia(ni, up)?;
                return Ok(());
            }
        }
        self.restore_old_movement(ni);
        Ok(())
    }

    /// `SeguirAmo` (AI_NPC.bas:555).
    fn seguir_amo(&mut self, ni: i16) -> VbResult<()> {
        let (target, target_npc, amo, np) = {
            let n = &self.npcs[ni as usize];
            (n.target, n.target_npc, n.maestro_user, n.pos)
        };
        if target == 0 && target_npc == 0 {
            let up = self.user(amo as i32)?.pos;
            // D-414: el familiar sigue al dueño aunque se le adelante (camina a 200 ms y la IA
            // corre cada 380 ms): sin pedir que esté en su rango de visión ni que sea visible
            // para él, y con un segundo paso si quedó a más de 5 baldosas, para que no se quede
            // atrás y termine "teletransportándose" a los 14.
            if self.opts.familiares && self.duenio_familiar(ni) == Some(amo) {
                let u = &self.users[amo as usize];
                if up.map == np.map && u.flags.muerto == 0 && distancia(np, up) > 2 {
                    if self.opts.caminan_bien {
                        self.dar_paso(ni, up, 2)?;
                        if distancia(self.npcs[ni as usize].pos, up) > 3 {
                            let cuando = self.tactual().wrapping_add(crate::pasos::MEDIO_TURNO_MS);
                            self.users[amo as usize].familiar.segundo_paso = Some(cuando);
                        }
                        return Ok(());
                    }
                    self.paso_familiar(ni, up)?;
                    let np2 = self.npcs[ni as usize].pos;
                    if distancia(np2, up) > 5 {
                        self.paso_familiar(ni, up)?;
                    }
                    return Ok(());
                }
            } else if self.en_vision(ni, amo, None)
                && self.visible_vivo(amo)
                && distancia(np, up) > 3
            {
                self.moverse_hacia(ni, up)?;
                return Ok(());
            }
        }
        self.restore_old_movement(ni);
        Ok(())
    }

    /// Cuerpo común de `AiNpcAtacaNpc` al encontrar a su objetivo en `(x, y)`.
    fn atacar_target_npc(&mut self, ni: i16, objetivo: i16) -> VbResult<()> {
        if self.npcs[ni as usize].numero == ELEMENTALFUEGO {
            self.npc_lanza_un_spell_sobre_npc(ni, objetivo)?;
            if self.npc(objetivo as i32)?.npc_type == npc_type::DRAGON as i32 {
                self.npcs[objetivo as usize].can_attack = 1;
                self.npc_lanza_un_spell_sobre_npc(objetivo, ni)?;
            }
        } else {
            let (a, b) = (self.npcs[ni as usize].pos, self.npc(objetivo as i32)?.pos);
            if distancia(a, b) <= 1 {
                if self.opts.caminan_bien {
                    self.mirar_a(ni, b);
                }
                self.npc_ataca_npc(ni, objetivo, true)?;
            }
        }
        Ok(())
    }

    /// `AiNpcAtacaNpc` (AI_NPC.bas:582).
    fn ai_npc_ataca_npc(&mut self, ni: i16) -> VbResult<()> {
        let (inmov, h, pos) = {
            let n = &self.npcs[ni as usize];
            (n.flags.inmovilizado, n.ch.heading, n.pos)
        };
        let b = self.borders;
        let en_borde = |x: i32, y: i32| {
            x >= b.min_x as i32 && x <= b.max_x as i32 && y >= b.min_y as i32 && y <= b.max_y as i32
        };
        if self.opts.caminan_bien {
            // Va derecho a su objetivo: el recorrido del VB6 sólo miraba 6 baldosas a cada lado.
            let objetivo = self.npcs[ni as usize].target_npc as i16;
            let a_la_vista = objetivo > 0 && {
                let o = self.npc(objetivo as i32)?;
                o.flags.npc_active
                    && o.pos.map == pos.map
                    && ((o.pos.x - pos.x).abs() <= RANGO_VISION_X && (o.pos.y - pos.y).abs() <= RANGO_VISION_Y || self.da_la_vuelta_por(ni, -objetivo))
            };
            if a_la_vista {
                self.atacar_target_npc(ni, objetivo)?;
                let n = &self.npcs[ni as usize];
                if n.flags.npc_active && n.flags.inmovilizado == 0 && n.target_npc == objetivo as i32 && self.npcs[objetivo as usize].flags.npc_active {
                    self.paso_contra(ni, -objetivo)?;
                }
                return Ok(());
            }
        } else if inmov == 1 && !self.opts.inmovilizada_se_defiende {
            let (ns, eo) = signos(h);
            let ys = vb_for(
                pos.y as i32,
                (pos.y + ns * RANGO_VISION_Y) as i32,
                if ns == 0 { 1 } else { ns as i32 },
            );
            let xs = vb_for(
                pos.x as i32,
                (pos.x + eo * RANGO_VISION_X) as i32,
                if eo == 0 { 1 } else { eo as i32 },
            );
            for &y in &ys {
                for &x in &xs {
                    if !en_borde(x, y) {
                        continue;
                    }
                    let n2 = self.tile(pos.map, x as i16, y as i16)?.npc_index;
                    if n2 > 0 && self.npcs[ni as usize].target_npc == n2 as i32 {
                        self.atacar_target_npc(ni, n2)?;
                        return Ok(());
                    }
                }
            }
        } else {
            // El original usa RANGO_VISION_Y también para el eje X.
            for y in (pos.y - RANGO_VISION_Y)..=(pos.y + RANGO_VISION_Y) {
                for x in (pos.x - RANGO_VISION_Y)..=(pos.x + RANGO_VISION_Y) {
                    if !en_borde(x as i32, y as i32) {
                        continue;
                    }
                    let n2 = self.tile(pos.map, x, y)?.npc_index;
                    if n2 > 0 && self.npcs[ni as usize].target_npc == n2 as i32 {
                        self.atacar_target_npc(ni, n2)?;
                        if self.npcs[ni as usize].flags.inmovilizado == 1 {
                            return Ok(());
                        }
                        if self.npcs[ni as usize].target_npc == 0 {
                            return Ok(());
                        }
                        let cur = self.tile(pos.map, x, y)?.npc_index;
                        let tp = self.npc(cur as i32)?.pos;
                        self.moverse_hacia(ni, tp)?;
                        return Ok(());
                    }
                }
            }
        }
        // `If Not bNoEsta`: sólo se llega acá si no se encontró al objetivo.
        if self.npcs[ni as usize].maestro_user > 0 {
            self.follow_amo(ni);
        } else {
            let n = &mut self.npcs[ni as usize];
            n.movement = n.flags.old_movement;
            n.hostile = n.flags.old_hostil;
        }
        Ok(())
    }

    /// `UserNear` (AI_NPC.bas:770).
    fn user_near(&self, ni: i16) -> VbResult<bool> {
        let n = &self.npcs[ni as usize];
        let u = self.user(n.pfinfo.target_user as i32)?;
        let d = distance(
            n.pos.x as f64,
            n.pos.y as f64,
            u.pos.x as f64,
            u.pos.y as f64,
        );
        Ok(d.floor() <= 1.0)
    }

    /// `ReCalculatePath` (AI_NPC.bas:777).
    fn re_calculate_path(&self, ni: i16) -> VbResult<bool> {
        let pf = &self.npcs[ni as usize].pfinfo;
        if pf.path_lenght == 0 {
            return Ok(true);
        }
        let near = self.user_near(ni)?;
        Ok(!near && pf.path_lenght == pf.cur_pos - 1)
    }

    /// `PathEnd` (AI_NPC.bas:788).
    fn path_end(&self, ni: i16) -> bool {
        let pf = &self.npcs[ni as usize].pfinfo;
        pf.cur_pos == pf.path_lenght
    }

    /// `FollowPath` (AI_NPC.bas:796).
    pub(crate) fn follow_path(&mut self, ni: i16) -> VbResult<()> {
        let (map, cur, step) = {
            let n = &self.npcs[ni as usize];
            let cur = n.pfinfo.cur_pos;
            let step = usize::try_from(cur)
                .ok()
                .and_then(|c| n.pfinfo.path.get(c).copied())
                .ok_or(vb6compat::VbError::SubscriptOutOfRange)?;
            (n.pos.map, cur, step)
        };
        // Coordenadas invertidas: Path.Y es la X del mapa.
        let tmp = WorldPos {
            map,
            x: step.1,
            y: step.0,
        };
        self.moverse_hacia(ni, tmp)?;
        self.npcs[ni as usize].pfinfo.cur_pos = cur + 1;
        Ok(())
    }

    /// `PathFindingAI` (AI_NPC.bas:817).
    fn path_finding_ai(&mut self, ni: i16) -> VbResult<()> {
        let pos = self.npcs[ni as usize].pos;
        let b = self.borders;
        for y in (pos.y - 10)..=(pos.y + 10) {
            for x in (pos.x - 10)..=(pos.x + 10) {
                if x > b.min_x && x < b.max_x && y > b.min_y && y < b.max_y {
                    let ui = self.tile(pos.map, x, y)?.user_index;
                    if ui > 0 {
                        let (ok, up) = {
                            let u = self.user(ui as i32)?;
                            (
                                u.flags.muerto == 0
                                    && u.flags.invisible == 0
                                    && u.flags.oculto == 0
                                    && u.flags.admin_perseguible,
                                u.pos,
                            )
                        };
                        if ok {
                            let pf = &mut self.npcs[ni as usize].pfinfo;
                            pf.target = (up.y, up.x);
                            pf.target_user = ui;
                            self.seek_path(ni)?;
                            return Ok(());
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// `NpcLanzaUnSpell` (AI_NPC.bas:857).
    pub fn npc_lanza_un_spell(&mut self, ni: i16, ui: i16) -> VbResult<()> {
        // D-524: un jefe ve a los invisibles y la Orbe de Inhibición (651) no lo frena.
        let jefe = self.es_jefe(ni);
        {
            let f = &self.users[ui as usize].flags;
            if !jefe && (f.invisible == 1 || f.oculto == 1) {
                return Ok(());
            }
        }
        if !jefe && self.tiene_objetos(651, 1, ui) {
            return Ok(());
        }
        if self.opts.hechizos_npc_variados {
            // D-423: sobre todo daño, poco control y nunca sobre alguien ya paralizado; sin
            // nada útil no gasta el turno (pega si está al lado).
            if self.npcs[ni as usize].can_attack == 0 {
                return Ok(());
            }
            let f = &self.users[ui as usize].flags;
            let obj = crate::hechizos_npc::ObjetivoHechizo {
                paralizado: f.paralizado == 1 || f.inmovilizado == 1,
                estupido: f.estupidez == 1,
                es_npc: false,
            };
            let Some(spell) = self.elegir_hechizo_npc(ni, obj) else {
                return Ok(());
            };
            self.contar_hechizo_npc(ni, spell);
            return self.npc_lanza_spell_sobre_user(ni, ui, spell);
        }
        let k = self
            .rng
            .random_number(1, self.npcs[ni as usize].flags.lanza_spells as i32);
        let spell = self.spell_de_npc(ni, k)?;
        self.npc_lanza_spell_sobre_user(ni, ui, spell)
    }

    /// `NpcLanzaUnSpellSobreNpc` (AI_NPC.bas:866).
    pub fn npc_lanza_un_spell_sobre_npc(&mut self, ni: i16, target: i16) -> VbResult<()> {
        if self.opts.hechizos_npc_variados {
            // D-423: como contra usuarios.
            if self.npcs[ni as usize].can_attack == 0 {
                return Ok(());
            }
            let t = &self.npcs[target as usize].flags;
            let obj = crate::hechizos_npc::ObjetivoHechizo {
                paralizado: t.paralizado == 1 || t.inmovilizado == 1,
                estupido: true,
                es_npc: true,
            };
            let Some(spell) = self.elegir_hechizo_npc(ni, obj) else {
                return Ok(());
            };
            self.contar_hechizo_npc(ni, spell);
            return self.npc_lanza_spell_sobre_npc(ni, target, spell);
        }
        let k = self
            .rng
            .random_number(1, self.npcs[ni as usize].flags.lanza_spells as i32);
        let spell = self.spell_de_npc(ni, k)?;
        self.npc_lanza_spell_sobre_npc(ni, target, spell)
    }

    /// `Npclist(ni).Spells(k)` con límites `1 To LanzaSpells`.
    fn spell_de_npc(&self, ni: i16, k: i32) -> VbResult<i16> {
        let n = &self.npcs[ni as usize];
        if k < 1 {
            return Err(vb6compat::VbError::SubscriptOutOfRange);
        }
        n.spells
            .get((k - 1) as usize)
            .copied()
            .ok_or(vb6compat::VbError::SubscriptOutOfRange)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distancia_euclidea() {
        // Matematicas.bas:41 — Int(Distance) <= 1 ⇒ UserNear (AI_NPC.bas:774)
        assert_eq!(distance(10.0, 10.0, 13.0, 14.0), 5.0);
        assert!(distance(10.0, 10.0, 11.0, 11.0).floor() <= 1.0);
        assert!(distance(10.0, 10.0, 12.0, 10.0).floor() > 1.0);
    }

    #[test]
    fn for_con_step() {
        // AI_NPC.bas:612 — For Y = .Pos.Y To .Pos.Y + SignoNS*6 Step SignoNS
        assert_eq!(vb_for(50, 44, -1), vec![50, 49, 48, 47, 46, 45, 44]);
        assert_eq!(vb_for(50, 50, 1), vec![50]);
        assert!(vb_for(50, 44, 1).is_empty());
    }

    #[test]
    fn signos_inmovil() {
        // AI_NPC.bas:219-233
        assert_eq!(signos(heading::NORTH as i32), (-1, 0));
        assert_eq!(signos(heading::WEST as i32), (0, -1));
        assert_eq!(signos(0), (0, 0));
    }
}

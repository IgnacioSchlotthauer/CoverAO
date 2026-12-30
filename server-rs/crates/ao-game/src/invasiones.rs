//! Defensa de las ciudades de facción como evento:
//!
//! - D-281 (`[compat] guardias_matables`): un guardia de facción muerto por un jugador no
//!   reaparece al instante (`ReSpawnNpc` del VB6) sino a los [`GUARDIA_REAPARECE_SEG`].
//! - D-282 (`[compat] invasiones`): cada tanto una horda de criaturas invade una ciudad de
//!   facción; los guardias y los jugadores la defienden. Ni el VB6 ni CoverAO V0.9 tienen
//!   invasiones (no hay nada parecido en sus fuentes): es un evento nuevo, pedido por los
//!   jugadores.

use ao_data::ciudades::Faccion;
use ao_data::maps::WorldPos;
use ao_protocol::ServerPacket;

use crate::send::{font, SendTarget};
use crate::world::World;
use vb6compat::VbResult;

/// D-281: segundos que tarda en volver a su puesto un guardia de facción muerto por un jugador.
pub const GUARDIA_REAPARECE_SEG: i32 = 300;

/// D-282: minutos entre invasiones (se sortea entre el 75 % y el 125 %).
pub const INVASION_CADA_MIN: i32 = 180;
/// D-282: minutos que dura una invasión si nadie mata a la horda (después se retira).
pub const INVASION_DURA_MIN: i32 = 15;
/// D-282: segundos entre el primer aviso y la llegada de la horda.
pub const INVASION_AVISO_SEG: i32 = 60;
/// D-282: criaturas de la horda: (`NPCs.dat`, cuántas). Orcos (350 de vida), dos jefes orcos
/// (600) y un Lord Orco (1420): pelea para un grupo de jugadores de nivel 25-40, con los guardias
/// de la ciudad de su lado.
pub const HORDA: [(i16, usize); 4] = [(522, 3), (523, 3), (524, 2), (555, 1)];
/// D-282: radio alrededor del centro del mapa donde aparece la horda.
pub const HORDA_RADIO: i32 = 10;

/// Guardia (o jefe con `ReapareceMin`, D-509) esperando para reaparecer en su puesto.
#[derive(Debug, Clone)]
pub struct GuardiaPendiente {
    pub numero: i16,
    pub map: i16,
    pub orig: WorldPos,
    pub segundos: i32,
}

/// Invasión en curso.
#[derive(Debug, Clone, Default)]
pub struct Invasion {
    pub map: i16,
    pub ciudad: String,
    /// Segundos hasta que llega la horda (aviso previo); 0 = ya llegó.
    pub llega_en: i32,
    /// Segundos que le quedan a la horda antes de retirarse.
    pub resta: i32,
    /// NPCs de la horda (índice y número, para no confundirlos con otro que ocupe el slot).
    pub horda: Vec<(i16, i16)>,
    /// Criaturas que mató cada jugador (nombre, muertes).
    pub defensores: Vec<(String, i32)>,
}

/// Estado de los eventos de defensa de ciudades.
#[derive(Debug, Clone, Default)]
pub struct EstadoInvasiones {
    pub guardias: Vec<GuardiaPendiente>,
    pub invasion: Option<Invasion>,
    /// Segundos hasta la próxima invasión (0 = sin sortear todavía).
    pub proxima: i32,
}

impl World {
    /// D-281: ¿el NPC muerto `mi` (un guardia de facción sin amo) se programa para reaparecer
    /// más tarde? Si es así, avisa al mapa y devuelve `true` (el llamador no hace el respawn).
    pub(crate) fn guardia_muerto_reaparece_luego(
        &mut self,
        faccion: Option<Faccion>,
        numero: i16,
        map: i16,
        orig: WorldPos,
        ui: i16,
    ) -> bool {
        if !self.opts.guardias_matables || faccion.is_none() || ui <= 0 {
            return false;
        }
        self.invasiones.guardias.push(GuardiaPendiente {
            numero,
            map,
            orig,
            segundos: GUARDIA_REAPARECE_SEG,
        });
        let ciudad = self
            .ciudad_faccion(map)
            .map(|c| c.ciudad.clone())
            .filter(|c| !c.is_empty())
            .unwrap_or_else(|| "la ciudad".to_string());
        let nombre = self.users[ui as usize].name.clone();
        self.send_data(
            SendTarget::ToMap,
            map,
            &ServerPacket::ConsoleMsg {
                chat: format!("¡{nombre} mató a un guardia de {ciudad}!"),
                console: 1,
                font_index: font::FIGHT,
            },
        );
        true
    }

    /// D-509: un jefe con `ReapareceMin=` vuelve recién a esa cantidad de minutos, aunque tenga
    /// `ReSpawn=1` (que en el VB6 lo dejaba sin volver hasta reiniciar el servidor).
    pub(crate) fn jefe_reaparece_luego(&mut self, mi: &crate::npc::Npc) -> bool {
        // D-646: el que trajo un GM sin pedir que vuelva no tiene lugar propio (`orig`), y volvía para siempre en cualquier parte.
        if mi.flags.reaparece_min <= 0 || mi.orig.map == 0 && mi.flags.respawn != 0 {
            return false;
        }
        self.invasiones.guardias.push(GuardiaPendiente {
            numero: mi.numero,
            map: mi.pos.map,
            orig: mi.orig,
            segundos: mi.flags.reaparece_min as i32 * 60,
        });
        true
    }

    /// D-509: avisa a todos que volvió un jefe con `ReapareceMin`.
    fn anunciar_jefe(&mut self, numero: i16, map: i16) {
        let Some(nombre) = self.npcs.iter().find(|n| n.flags.npc_active && n.numero == numero && n.flags.reaparece_min > 0).map(|n| n.name.clone()) else {
            return;
        };
        let lugar = self.map_info(map).map(|m| m.name.trim().to_string()).unwrap_or_default();
        let donde = if lugar.is_empty() { String::new() } else { format!(" en {lugar}") };
        self.anunciar_invasion(&format!("¡{nombre} volvió a aparecer{donde}!"));
    }

    /// D-281 y D-282: un segundo de juego.
    pub fn invasiones_segundo(&mut self) {
        if !self.invasiones.guardias.is_empty() {
            let mut listos = Vec::new();
            self.invasiones.guardias.retain_mut(|g| {
                g.segundos -= 1;
                if g.segundos <= 0 {
                    listos.push(g.clone());
                    false
                } else {
                    true
                }
            });
            for g in listos {
                if let Err(e) = self.crear_npc(g.numero, g.map, g.orig) {
                    tracing::error!("No reapareció el NPC {} en {}: {e}", g.numero, g.map);
                } else {
                    self.anunciar_jefe(g.numero, g.map);
                }
            }
        }
        if self.opts.invasiones {
            self.invasion_segundo();
        }
    }

    fn anunciar_invasion(&mut self, texto: &str) {
        self.send_data(
            SendTarget::ToAll,
            0,
            &ServerPacket::ConsoleMsg {
                chat: texto.to_string(),
                console: 1,
                font_index: font::GUILD,
            },
        );
    }

    fn sortear_proxima(&mut self) {
        let pct = self.rng.random_number(75, 125);
        self.invasiones.proxima = (INVASION_CADA_MIN * 60 * pct / 100).max(1);
    }

    /// D-282: mapas que se pueden invadir: los de las ciudades de facción (no las neutrales).
    pub fn mapas_invadibles(&self) -> Vec<i16> {
        let mut v: Vec<i16> = self
            .data
            .ciudades_faccion
            .iter()
            .filter(|(m, c)| c.faccion != Faccion::Neutral && self.mapa_valido(**m))
            .map(|(m, _)| *m)
            .collect();
        v.sort();
        v
    }

    /// D-282: empieza una invasión en `map` (aviso ahora, la horda llega en
    /// [`INVASION_AVISO_SEG`]). `false` si ya hay una o el mapa no es de una ciudad de facción.
    pub fn iniciar_invasion(&mut self, map: i16) -> bool {
        if self.invasiones.invasion.is_some() || !self.mapas_invadibles().contains(&map) {
            return false;
        }
        let ciudad = self
            .ciudad_faccion(map)
            .map(|c| c.ciudad.clone())
            .filter(|c| !c.is_empty())
            .unwrap_or_else(|| format!("el mapa {map}"));
        self.anunciar_invasion(&format!(
            "¡Una horda de orcos marcha hacia {ciudad}! Llegará en {} segundos.",
            INVASION_AVISO_SEG
        ));
        self.invasiones.invasion = Some(Invasion {
            map,
            ciudad,
            llega_en: INVASION_AVISO_SEG,
            resta: INVASION_DURA_MIN * 60,
            horda: Vec::new(),
            defensores: Vec::new(),
        });
        true
    }

    fn llega_la_horda(&mut self) {
        let Some(inv) = self.invasiones.invasion.clone() else { return };
        let mut horda = Vec::new();
        for (numero, cuantos) in HORDA {
            for _ in 0..cuantos {
                let x = 50 + self.rng.random_number(-HORDA_RADIO, HORDA_RADIO) as i16;
                let y = 50 + self.rng.random_number(-HORDA_RADIO, HORDA_RADIO) as i16;
                let p = WorldPos { map: inv.map, x, y };
                match self.spawn_npc(numero, p, true, false) {
                    Ok(ni) if ni > 0 => horda.push((ni, numero)),
                    _ => {}
                }
            }
        }
        self.anunciar_invasion(&format!(
            "¡La horda de orcos invade {} (mapa {})! ¡A defender la ciudad!",
            inv.ciudad, inv.map
        ));
        if let Some(i) = self.invasiones.invasion.as_mut() {
            i.horda = horda;
        }
    }

    /// ¿El NPC `ni` es de la horda en curso?
    pub fn es_de_la_horda(&self, ni: i16) -> bool {
        let n = &self.npcs[ni as usize];
        self.invasiones
            .invasion
            .as_ref()
            .is_some_and(|i| n.flags.npc_active && i.horda.iter().any(|&(h, num)| h == ni && num == n.numero))
    }

    /// D-282: el jugador `ui` mató al NPC `ni` (antes de sacarlo del mapa): si era de la horda
    /// se le cuenta.
    pub(crate) fn invasion_npc_muerto(&mut self, ni: i16, ui: i16) {
        if !self.es_de_la_horda(ni) {
            return;
        }
        let nombre = (ui > 0).then(|| self.users[ui as usize].name.clone());
        if let Some(inv) = self.invasiones.invasion.as_mut() {
            inv.horda.retain(|&(h, _)| h != ni);
            if let Some(n) = nombre {
                match inv.defensores.iter_mut().find(|(d, _)| *d == n) {
                    Some(d) => d.1 += 1,
                    None => inv.defensores.push((n, 1)),
                }
            }
        }
    }

    fn invasion_segundo(&mut self) {
        let Some(inv) = self.invasiones.invasion.as_mut() else {
            if self.invasiones.proxima <= 0 {
                self.sortear_proxima();
                return;
            }
            self.invasiones.proxima -= 1;
            if self.invasiones.proxima == 0 {
                self.sortear_proxima();
                let mapas = self.mapas_invadibles();
                if self.num_users > 0 && !mapas.is_empty() {
                    let i = self.rng.random_number(0, mapas.len() as i32 - 1) as usize;
                    self.iniciar_invasion(mapas[i]);
                }
            }
            return;
        };
        if inv.llega_en > 0 {
            inv.llega_en -= 1;
            if inv.llega_en == 0 {
                self.llega_la_horda();
            }
            return;
        }
        inv.resta -= 1;
        let resta = inv.resta;
        // Los que ya no están (muertos por un guardia, por ejemplo).
        let horda = inv.horda.clone();
        let vivos: Vec<(i16, i16)> = horda
            .into_iter()
            .filter(|&(h, num)| {
                let n = &self.npcs[h as usize];
                n.flags.npc_active && n.numero == num
            })
            .collect();
        let inv = self.invasiones.invasion.as_mut().expect("invasión");
        inv.horda = vivos.clone();
        if vivos.is_empty() {
            let inv = self.invasiones.invasion.take().expect("invasión");
            let mejor = inv.defensores.iter().max_by_key(|(_, k)| *k).cloned();
            let texto = match mejor {
                Some((n, k)) => format!(
                    "¡{} resistió la invasión! El mejor defensor fue {n}, con {k} orcos.",
                    inv.ciudad
                ),
                None => format!("¡{} resistió la invasión!", inv.ciudad),
            };
            self.anunciar_invasion(&texto);
            self.sortear_proxima();
        } else if resta <= 0 {
            let inv = self.invasiones.invasion.take().expect("invasión");
            for (h, _) in vivos {
                self.quitar_npc(h);
            }
            self.anunciar_invasion(&format!("La horda de orcos se retiró de {}.", inv.ciudad));
            self.sortear_proxima();
        }
    }

    /// D-282: el guardia defensor `ni` sin intrusos busca orcos de la horda que vea y los
    /// ataca. Devuelve si hizo algo.
    pub(crate) fn guardia_contra_la_horda(&mut self, ni: i16) -> VbResult<bool> {
        let Some(inv) = self.invasiones.invasion.as_ref() else { return Ok(false) };
        let np = self.npcs[ni as usize].pos;
        if inv.map != np.map {
            return Ok(false);
        }
        let objetivo = inv
            .horda
            .iter()
            .map(|&(h, _)| h)
            .filter(|&h| self.es_de_la_horda(h) && self.guardia_ve_y_alcanza(ni, self.npcs[h as usize].pos))
            .min_by_key(|&h| crate::inv::distancia(np, self.npcs[h as usize].pos));
        let Some(h) = objetivo else { return Ok(false) };
        let hp = self.npcs[h as usize].pos;
        if crate::inv::distancia(np, hp) <= 1 {
            if self.npcs[ni as usize].can_attack == 1 {
                if self.opts.caminan_bien {
                    self.mirar_a(ni, hp);
                }
                self.npc_ataca_npc(ni, h, true)?;
                if self.npcs[h as usize].stats.min_hp <= 0 && self.npcs[h as usize].flags.npc_active {
                    self.muere_npc(h, 0);
                }
            }
        } else if self.npcs[ni as usize].flags.inmovilizado == 0 {
            self.guardia_paso_hacia(ni, hp)?;
        }
        Ok(true)
    }
}

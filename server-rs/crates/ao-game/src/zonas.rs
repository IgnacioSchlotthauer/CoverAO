//! D-536 (`[compat] jefes_ataques_zona`): ataques de los jefes que caen en el piso.
//!
//! Los jefes sólo pegaban y tiraban hechizos a uno. Con la opción, el que tenga `ZonaTipo=` en
//! `NPCs.dat` marca cada tanto unas baldosas y recién después de `ZonaAviso` milisegundos les pasa
//! algo a los que siguen ahí: siempre se puede salir caminando.
//!
//! | Clave | Qué hace |
//! |---|---|
//! | `ZonaTipo` | [`VENENO`], [`CEGUERA`], [`FUEGO`] o [`TEMBLOR`]; sin esto, nada de lo demás corre |
//! | `ZonaForma` | 1: a los pies del que ataca; 2: alrededor del jefe; 3: una franja desde el jefe hacia el que ataca; 4: a los pies de cada uno |
//! | `ZonaRadio` | casillas desde el centro (en la franja, a cada lado) |
//! | `ZonaCada` | segundos entre uno y otro |
//! | `ZonaAviso` | milisegundos desde que se marca hasta que cae ([`AVISO_MS`]) |
//! | `ZonaDano` | % de su vida máxima que pierde el que se queda |
//! | `ZonaDura` | segundos que el piso sigue haciendo daño (veneno y fuego) |
//! | `ZonaFrase`, `FuriaFrase` | lo que dice al marcar y al enfurecerse |
//! | `ZonaFuria` | con ese % de vida o menos los tira más seguido, y los de forma 1 también caen a los pies de otro |
//!
//! Mientras espera que caiga, el jefe se queda quieto. El daño es un porcentaje de la vida y no
//! lo frenan ni la armadura ni los accesorios: se evita saliendo. Al que está paralizado, que no
//! puede, le hace la mitad. El veneno saca [`VENENO_PCT`] % por segundo hasta que se termina o se
//! cura (poción violeta, Curar veneno).
//! Las baldosas viajan en [`PaqueteExtra::Zona`]; un cliente viejo sólo ve la frase del jefe.

use ao_data::maps::WorldPos;
use ao_protocol::extra::{PaqueteExtra, VERSION_ZONA};
use ao_protocol::ServerPacket;
use vb6compat::VbResult;

use crate::send::{font, Datos, SendTarget};
use crate::world::World;

pub const VENENO: u8 = 1;
pub const CEGUERA: u8 = 2;
pub const FUEGO: u8 = 3;
/// Sólo el golpe, sin dejar nada.
pub const TEMBLOR: u8 = 4;

pub const A_LOS_PIES: u8 = 1;
pub const ALREDEDOR: u8 = 2;
pub const FRANJA: u8 = 3;
pub const A_TODOS: u8 = 4;

/// Aviso si `NPCs.dat` no dice otra cosa.
pub const AVISO_MS: i32 = 1800;
/// Lo que espera un jefe desde que empieza la pelea hasta el primero.
const PRIMERO_MS: i32 = 5000;
/// Largo de la franja en casillas.
const LARGO_FRANJA: i16 = 7;
/// A cuántos les cae a la vez con la forma 4.
const MAX_BLANCOS: usize = 5;
/// Cuánto dura el veneno de una zona (segundos) y qué % de la vida máxima saca cada segundo.
pub const VENENO_S: i16 = 8;
pub const VENENO_PCT: i32 = 2;
/// Cuánto dura la ceguera de una zona.
const CEGUERA_MS: i32 = 3500;
const INTERVALO_JUEGO_MS: i32 = 40;

/// Lo que dice `NPCs.dat` y cómo viene la pelea.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AtaqueZona {
    pub tipo: u8,
    pub forma: u8,
    pub radio: i16,
    pub cada: i32,
    pub aviso: i32,
    pub dano: i32,
    pub dura: i32,
    pub furia: i64,
    pub frase: String,
    pub frase_furia: String,
    /// Cuándo tiró el último (`tactual`).
    pub ultimo: Option<i32>,
    pub furioso: bool,
}

/// Una zona marcada en el piso.
#[derive(Debug, Clone)]
pub struct Zona {
    pub id: i16,
    pub npc: i16,
    /// `Npc::nacio` del jefe: si cambió, el lugar ya es de otra criatura.
    nacio: u32,
    pub map: i16,
    pub tipo: u8,
    pub baldosas: Vec<(u8, u8)>,
    dano: i32,
    /// Cuándo se marcó, cuándo cae y cuándo se va (`tactual`).
    pub marcada: i32,
    pub cae: i32,
    pub termina: i32,
    pub cayo: bool,
    proximo: i32,
}

fn llego(ahora: i32, cuando: i32) -> bool {
    ahora.wrapping_sub(cuando) >= 0
}

/// Disco de radio `r`: 9 casillas con 1, 21 con 2, 37 con 3.
fn disco(c: (i16, i16), r: i16) -> impl Iterator<Item = (i16, i16)> {
    (-r..=r)
        .flat_map(move |dy| (-r..=r).map(move |dx| (dx, dy)))
        .filter(move |(dx, dy)| dx * dx + dy * dy <= r * r + 1)
        .map(move |(dx, dy)| (c.0 + dx, c.1 + dy))
}

/// Franja de [`LARGO_FRANJA`] casillas desde `a` (sin incluirla) hacia `b`, con `r` a cada lado.
fn franja(a: (i16, i16), b: (i16, i16), r: i16) -> Vec<(i16, i16)> {
    let (vx, vy) = ((b.0 - a.0) as f32, (b.1 - a.1) as f32);
    let largo = vx.hypot(vy).max(1.0);
    let (vx, vy) = (vx / largo, vy / largo);
    let l = LARGO_FRANJA + r;
    (-l..=l)
        .flat_map(|dy| (-l..=l).map(move |dx| (dx, dy)))
        .filter(|&(dx, dy)| {
            let (x, y) = (dx as f32, dy as f32);
            let (adelante, costado) = (x * vx + y * vy, (x * vy - y * vx).abs());
            adelante > 0.5 && adelante <= LARGO_FRANJA as f32 + 0.5 && costado <= r as f32 + 0.3
        })
        .map(|(dx, dy)| (a.0 + dx, a.1 + dy))
        .collect()
}

impl World {
    /// Marca una zona si a `ni` ya le toca. `true`: gastó el turno.
    pub(crate) fn zona_turno(&mut self, ni: i16, ui: i16) -> VbResult<bool> {
        let z = &self.npcs[ni as usize].zona;
        if !self.opts.jefes_ataques_zona || z.tipo == 0 || z.cada <= 0 {
            return Ok(false);
        }
        let ahora = self.tactual();
        let n = &self.npcs[ni as usize];
        let vida = n.stats.min_hp as i64 * 100 / n.stats.max_hp.max(1) as i64;
        let cada = if n.zona.furioso { z.cada * 2000 / 3 } else { z.cada * 1000 };
        let Some(ultimo) = z.ultimo else {
            self.npcs[ni as usize].zona.ultimo = Some(ahora.wrapping_sub(cada - PRIMERO_MS));
            return Ok(false);
        };
        // Mientras cae el que marcó, ni camina ni pega.
        if self.zonas.iter().any(|m| m.npc == ni && !m.cayo) {
            return Ok(true);
        }
        if vida <= z.furia && !z.furioso {
            let frase = z.frase_furia.clone();
            let z = &mut self.npcs[ni as usize].zona;
            (z.furioso, z.ultimo) = (true, Some(ahora.wrapping_sub(cada)));
            self.jefe_dice(ni, &frase);
            return Ok(true);
        }
        if ahora.wrapping_sub(ultimo) < cada {
            return Ok(false);
        }
        let z = z.clone();
        let blancos = self.blancos_de_zona(ni, ui, &z);
        self.marcar_zona(ni, &z, &blancos, ahora);
        self.npcs[ni as usize].zona.ultimo = Some(ahora);
        self.jefe_dice(ni, &z.frase);
        Ok(true)
    }

    /// Dónde cae: el que ataca y, según la forma o si está furioso, los que tiene a la vista.
    fn blancos_de_zona(&self, ni: i16, ui: i16, z: &AtaqueZona) -> Vec<WorldPos> {
        let mut quienes = vec![ui];
        let cuantos = match z.forma {
            A_TODOS => MAX_BLANCOS,
            A_LOS_PIES if z.furioso => 2,
            _ => 1,
        };
        if cuantos > 1 {
            let map = self.npcs[ni as usize].pos.map;
            for &u in self.conn_groups.get(map as usize).into_iter().flatten() {
                let f = &self.users[u as usize].flags;
                if quienes.len() < cuantos && u != ui && f.user_logged && f.muerto == 0 && self.en_vision(ni, u, None) {
                    quienes.push(u);
                }
            }
        }
        quienes.into_iter().map(|u| self.users[u as usize].pos).collect()
    }

    /// Una sola zona aunque sean varios `blancos`: al que está donde se juntan dos le cae una vez.
    fn marcar_zona(&mut self, ni: i16, z: &AtaqueZona, blancos: &[WorldPos], ahora: i32) {
        let n = &self.npcs[ni as usize];
        let (p, nacio) = (n.pos, n.nacio);
        let mut casillas: Vec<(i16, i16)> = match z.forma {
            ALREDEDOR => disco((p.x, p.y), z.radio).collect(),
            FRANJA => blancos.iter().flat_map(|b| franja((p.x, p.y), (b.x, b.y), z.radio)).collect(),
            _ => blancos.iter().flat_map(|b| disco((b.x, b.y), z.radio)).collect(),
        };
        casillas.sort_unstable();
        casillas.dedup();
        let baldosas: Vec<(u8, u8)> = casillas
            .into_iter()
            .filter(|&(x, y)| self.in_map_bounds(p.map, x, y) && self.tile(p.map, x, y).is_ok_and(|t| t.blocked == 0))
            .map(|(x, y)| (x as u8, y as u8))
            .collect();
        if baldosas.is_empty() {
            return;
        }
        let aviso = if z.aviso > 0 { z.aviso } else { AVISO_MS };
        let dura = if matches!(z.tipo, CEGUERA | TEMBLOR) { 0 } else { z.dura * 1000 };
        self.zona_id = self.zona_id % i16::MAX + 1;
        let cae = ahora.wrapping_add(aviso);
        let zona = Zona {
            id: self.zona_id,
            npc: ni,
            nacio,
            map: p.map,
            tipo: z.tipo,
            baldosas,
            dano: z.dano,
            marcada: ahora,
            cae,
            termina: cae.wrapping_add(dura),
            cayo: false,
            proximo: cae.wrapping_add(1000),
        };
        self.mandar_zona(&zona, aviso, dura);
        self.zonas.push(zona);
    }

    fn mandar_zona(&mut self, z: &Zona, aviso: i32, dura: i32) {
        let b = PaqueteExtra::Zona {
            id: z.id,
            tipo: z.tipo,
            aviso_ms: aviso.clamp(0, i16::MAX as i32) as i16,
            dura_ms: dura.clamp(0, i16::MAX as i32) as i16,
            baldosas: if aviso > 0 { z.baldosas.clone() } else { Vec::new() },
        }
        .bytes();
        self.send_datos(SendTarget::ToMap, z.map, Datos::PorVersion { version: VERSION_ZONA, nuevo: &b, viejo: &[] });
    }

    /// Hace caer las zonas a las que les llegó la hora y saca las que terminaron. Corre en
    /// `GameTimer`, cada 40 ms.
    pub(crate) fn zonas_juego(&mut self) {
        let ahora = self.tactual();
        if ahora.wrapping_sub(self.veneno_fuerte_tic) >= 1000 {
            self.veneno_fuerte_tic = ahora;
            self.veneno_de_zona();
        }
        if self.zonas.is_empty() {
            return;
        }
        let mut quedan = Vec::new();
        for mut z in std::mem::take(&mut self.zonas) {
            let n = &self.npcs[z.npc as usize];
            if !n.flags.npc_active || n.nacio != z.nacio {
                self.mandar_zona(&z, 0, 0); // murió el jefe: se borra
                continue;
            }
            if !z.cayo && llego(ahora, z.cae) {
                z.cayo = true;
                self.cae_zona(&z, z.dano, true);
            } else if z.cayo && llego(ahora, z.proximo) {
                z.proximo = z.proximo.wrapping_add(1000);
                self.cae_zona(&z, if z.tipo == FUEGO { (z.dano / 3).max(1) } else { 0 }, false);
            }
            if !z.cayo || !llego(ahora, z.termina) {
                quedan.push(z);
            }
        }
        self.zonas = quedan;
    }

    fn cae_zona(&mut self, z: &Zona, dano: i32, primera: bool) {
        if primera {
            if let Some(&(x, y)) = z.baldosas.get(z.baldosas.len() / 2) {
                let wave = crate::sonidos::ZONA[(z.tipo as usize - 1).min(3)];
                self.play_wave(SendTarget::ToNPCArea, z.npc, wave, x as i16, y as i16);
            }
        }
        let nombre = self.npcs[z.npc as usize].name.trim().to_string();
        for &(x, y) in &z.baldosas {
            let ui = self.tile(z.map, x as i16, y as i16).map_or(0, |t| t.user_index);
            if ui > 0 && self.zona_alcanza(ui) {
                if let Err(e) = self.zona_golpea(ui, z.tipo, dano, &nombre) {
                    tracing::error!("Error en la zona de {nombre} sobre {ui} ({e:?})");
                }
            }
        }
    }

    fn zona_alcanza(&self, ui: i16) -> bool {
        let f = &self.users[ui as usize].flags;
        f.user_logged && f.muerto == 0 && f.privilegios & ao_data::consts::player_type::USER != 0
    }

    fn zona_golpea(&mut self, ui: i16, tipo: u8, dano: i32, nombre: &str) -> VbResult<()> {
        self.marcar_combate(ui);
        if dano > 0 {
            let f = &self.users[ui as usize].flags;
            let dano = if f.paralizado == 1 || f.inmovilizado == 1 { dano / 2 } else { dano };
            let que = match tipo {
                VENENO => "El veneno",
                CEGUERA => "El destello",
                TEMBLOR => "El temblor",
                _ => "El fuego",
            };
            self.perder_vida_pct(ui, dano.max(1), &format!("{que} de {nombre} te sacó"))?;
            if self.users[ui as usize].flags.muerto != 0 {
                return Ok(());
            }
        }
        let u = &mut self.users[ui as usize];
        match tipo {
            VENENO => {
                let nuevo = u.counters.veneno_fuerte == 0;
                (u.flags.envenenado, u.counters.veneno_fuerte) = (u.flags.envenenado.max(1), VENENO_S);
                if nuevo {
                    self.write_console_msg(1, ui, "¡Te envenenó! Salí del charco y curate el veneno.", font::VENENO);
                }
            }
            CEGUERA => {
                u.flags.ceguera = 1;
                u.counters.ceguera = u.counters.ceguera.max((CEGUERA_MS / INTERVALO_JUEGO_MS) as i16);
                self.write(ui, &ServerPacket::Blind);
                self.write_console_msg(1, ui, "¡Te cegó!", font::FIGHT);
            }
            _ => {}
        }
        Ok(())
    }

    fn perder_vida_pct(&mut self, ui: i16, pct: i32, texto: &str) -> VbResult<()> {
        let st = &mut self.users[ui as usize].stats;
        let dano = (st.max_hp as i32 * pct / 100).max(1);
        st.min_hp = (st.min_hp as i32 - dano).max(0) as i16;
        let murio = st.min_hp < 1;
        self.write_console_msg(1, ui, &format!("{texto} {dano} puntos de vida."), font::FIGHT);
        self.write_update_user_stats(ui)?;
        if murio {
            self.user_die(ui);
        }
        Ok(())
    }

    /// Un segundo de veneno fuerte para los que lo tengan; curarse el veneno lo corta.
    fn veneno_de_zona(&mut self) {
        for ui in 1..=self.last_user {
            let u = &mut self.users[ui as usize];
            if u.counters.veneno_fuerte == 0 {
                continue;
            }
            if u.flags.envenenado == 0 || u.flags.muerto != 0 || !u.flags.user_logged {
                u.counters.veneno_fuerte = 0;
                continue;
            }
            u.counters.veneno_fuerte -= 1;
            if u.counters.veneno_fuerte == 0 {
                u.flags.envenenado = 0;
            }
            if let Err(e) = self.perder_vida_pct(ui, VENENO_PCT, "El veneno te sacó") {
                tracing::error!("Error en el veneno de {ui} ({e:?})");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tamanos_de_disco() {
        assert_eq!([1, 2, 3].map(|r| disco((50, 50), r).count()), [9, 21, 37]);
    }

    #[test]
    fn la_franja_sale_del_jefe_hacia_el_blanco() {
        let f = franja((50, 50), (54, 50), 1);
        assert_eq!(f.len(), 21);
        assert!(f.contains(&(51, 49)) && f.contains(&(57, 51)) && !f.contains(&(50, 50)) && !f.contains(&(49, 50)));
        let d = franja((50, 50), (46, 46), 1);
        assert!(d.contains(&(46, 46)) && d.contains(&(47, 46)) && !d.contains(&(51, 51)) && !d.contains(&(46, 50)));
    }
}

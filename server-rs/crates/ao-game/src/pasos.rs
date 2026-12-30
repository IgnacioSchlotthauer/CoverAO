//! Cómo camina una criatura hacia su objetivo (P-333, D-655, `[compat] caminan_bien`).
//!
//! El `FindDirection` del VB6 mira una sola baldosa adelante, se queda parado si la baldosa al este del objetivo está ocupada
//! (R-041) y para ir al norte pregunta por la del sur. Acá cada paso sale de buscar el camino más corto hasta quedar al lado, con
//! las paredes, el agua y las otras criaturas como obstáculos: rodea lo que tenga en el medio y se reparte alrededor del objetivo.

use crate::consts::{RANGO_VISION_X, RANGO_VISION_Y};
use crate::gamelogic::head_to_pos;
use crate::world::World;
use ao_data::consts::heading;
use ao_data::maps::WorldPos;
use std::collections::VecDeque;
use vb6compat::VbResult;

/// Cuánto más allá del objetivo se busca, y hasta dónde como mucho (baldosas desde la criatura).
const MARGEN: i16 = 8;
const RADIO_MAXIMO: i16 = 24;
/// Rodeo que acepta para esquivar a otra criatura. Si es más largo, espera detrás.
const RODEO: u16 = 8;
/// Cuántos pasos puede tener la vuelta a una pared en la que pierde de vista a su objetivo, y hasta cuándo se acuerda de él.
const VUELTA: u16 = 24;
const VUELTA_MS: i32 = 10_000;
/// Pasos que mira para alejarse.
const PASOS_ALEJARSE: u16 = 5;
/// D-655: lo que tarda el familiar entre sus dos pasos cuando corre detrás del dueño.
pub const MEDIO_TURNO_MS: i32 = 190;

fn ve(a: WorldPos, b: WorldPos) -> bool {
    a.map == b.map && (a.x - b.x).abs() <= RANGO_VISION_X && (a.y - b.y).abs() <= RANGO_VISION_Y
}

fn lejos(a: WorldPos, b: WorldPos) -> i16 {
    (a.x - b.x).abs() + (a.y - b.y).abs()
}

/// Lo que encontró la búsqueda.
#[derive(Clone, Copy)]
struct Camino {
    /// El primer paso (0: ya está donde quiere).
    rumbo: u8,
    largo: u16,
    /// Terminó donde quería, no en lo más cerca que pudo.
    llega: bool,
    /// En algún paso deja de ver adonde va.
    sale: bool,
}

/// Con qué reglas se busca el camino.
#[derive(Clone, Copy, PartialEq)]
enum Por {
    /// Lo que está libre ahora.
    Libre,
    /// Sólo las paredes: ni criaturas ni jugadores.
    Mapa,
    /// Lo que está libre y desde donde se ve adonde va.
    AlaVista,
}

/// Una baldosa alcanzable: dónde, el primer paso para ir, a cuántos pasos y si en el camino deja de ver adonde va.
type Alcanzada = (WorldPos, u8, u16, bool);

/// Hacia dónde mira `de` para ver a `a`.
pub(crate) fn rumbo_hacia(de: WorldPos, a: WorldPos) -> u8 {
    let (dx, dy) = (a.x - de.x, a.y - de.y);
    match (dx.abs() > dy.abs(), dx > 0, dy > 0) {
        (true, true, _) => heading::EAST,
        (true, false, _) => heading::WEST,
        (false, _, true) => heading::SOUTH,
        _ => heading::NORTH,
    }
}

impl World {
    /// ¿`ni` puede pisar `p`? Las reglas de `MoveNPCChar`. Con `solo_mapa` no cuentan ni las criaturas ni los jugadores.
    fn puede_pisar(&self, ni: i16, p: WorldPos, solo_mapa: bool) -> VbResult<bool> {
        let f = &self.npcs[ni as usize].flags;
        let (agua, sin_tierra) = (f.agua_valida == 1, f.tierra_invalida == 1);
        let mapa_ok = if solo_mapa {
            self.in_map_bounds(p.map, p.x, p.y) && {
                let t = self.tile(p.map, p.x, p.y)?;
                t.blocked != 1 && t.trigger != crate::gamelogic::TRIGGER_POSINVALIDA
            }
        } else {
            self.legal_pos_npc(p.map, p.x, p.y, agua)?
        };
        let moja = || self.hay_agua(p.map, p.x, p.y);
        Ok(mapa_ok && (agua || !moja()) && (!sin_tierra || moja()))
    }

    /// Recorre lo que `ni` alcanza caminando, de más cerca a más lejos, hasta que `corta` diga basta. Primero prueba seguir derecho
    /// y después el lado que más falta: así no hace zigzag.
    fn recorrer(&self, ni: i16, hacia: WorldPos, radio: i16, por: Por, mut corta: impl FnMut(Alcanzada) -> bool) -> VbResult<()> {
        let n = &self.npcs[ni as usize];
        let (desde, mira) = (n.pos, n.ch.heading as u8);
        let mut orden = [heading::NORTH, heading::EAST, heading::SOUTH, heading::WEST];
        let hacia_el = |h: u8| {
            let mut p = desde;
            head_to_pos(h as i32, &mut p);
            lejos(p, hacia) < lejos(desde, hacia)
        };
        let directo = rumbo_hacia(desde, hacia);
        orden.sort_by_key(|&h| (!hacia_el(h), h != mira, h != directo));
        let lado = 2 * radio as usize + 1;
        let indice = |p: WorldPos| (p.y - desde.y + radio) as usize * lado + (p.x - desde.x + radio) as usize;
        let mut visto = vec![false; lado * lado];
        visto[indice(desde)] = true;
        let mut cola: VecDeque<Alcanzada> = VecDeque::from([(desde, 0, 0, false)]);
        while let Some(a) = cola.pop_front() {
            if corta(a) {
                return Ok(());
            }
            let (p, primero, pasos, sale) = a;
            for h in orden {
                let mut q = p;
                head_to_pos(h as i32, &mut q);
                if (q.x - desde.x).abs() > radio || (q.y - desde.y).abs() > radio || visto[indice(q)] {
                    continue;
                }
                visto[indice(q)] = true;
                let lo_ve = ve(q, hacia);
                if (lo_ve || por != Por::AlaVista) && self.puede_pisar(ni, q, por == Por::Mapa)? {
                    cola.push_back((q, if primero == 0 { h } else { primero }, pasos + 1, sale || !lo_ve));
                }
            }
        }
        Ok(())
    }

    /// El camino más corto hasta quedar a `cerca` baldosas de `donde` o, si no hay, hasta lo más cerca que se pueda.
    fn camino(&self, ni: i16, donde: WorldPos, cerca: i16, por: Por) -> VbResult<Camino> {
        let desde = self.npcs[ni as usize].pos;
        let radio = ((donde.x - desde.x).abs().max((donde.y - desde.y).abs()) + MARGEN).min(RADIO_MAXIMO);
        let mut mejor = (i16::MAX, Camino { rumbo: 0, largo: 0, llega: false, sale: false });
        self.recorrer(ni, donde, radio, por, |(p, rumbo, largo, sale)| {
            let d = lejos(p, donde);
            if d < mejor.0 {
                mejor = (d, Camino { rumbo, largo, llega: d <= cerca, sale });
            }
            mejor.1.llega
        })?;
        Ok(mejor.1)
    }

    /// El camino para quedar a `cerca` baldosas de `donde` (`rumbo` 0: se queda donde está).
    fn elegir_camino(&self, ni: i16, donde: WorldPos, cerca: i16) -> VbResult<Camino> {
        let desde = self.npcs[ni as usize].pos;
        if desde.map != donde.map || lejos(desde, donde) <= cerca {
            return Ok(Camino { rumbo: 0, largo: 0, llega: true, sale: false });
        }
        let libre = self.camino(ni, donde, cerca, Por::Libre)?;
        let derecho = lejos(desde, donde).max(0) as u16;
        if libre.llega && libre.largo <= derecho + RODEO {
            return Ok(libre);
        }
        // Le cierran el paso otros: si dando toda la vuelta es mucho más largo, hace cola.
        let pared = self.camino(ni, donde, cerca, Por::Mapa)?;
        if !pared.llega || libre.llega && libre.largo <= pared.largo + RODEO {
            return Ok(libre);
        }
        let mut p = desde;
        head_to_pos(pared.rumbo as i32, &mut p);
        Ok(if self.puede_pisar(ni, p, false)? { pared } else { Camino { rumbo: 0, ..pared } })
    }

    /// Un paso hacia `donde`. Devuelve si se movió.
    pub(crate) fn dar_paso(&mut self, ni: i16, donde: WorldPos, cerca: i16) -> VbResult<bool> {
        let h = self.elegir_camino(ni, donde, cerca)?.rumbo;
        Ok(h != 0 && self.pisar(ni, h))
    }

    /// Un paso hacia `quien`, con el que pelea (usuario, o el negativo de una mascota). Si para llegar tiene que dar la vuelta y
    /// perderlo de vista, va igual y no se lo olvida; si la vuelta es larga, se acerca lo que puede sin dejar de verlo.
    pub(crate) fn paso_contra(&mut self, ni: i16, quien: i16) -> VbResult<bool> {
        let donde = if quien > 0 { self.users[quien as usize].pos } else { self.npcs[-quien as usize].pos };
        let desde = self.npcs[ni as usize].pos;
        let mut c = self.elegir_camino(ni, donde, 1)?;
        if ve(desde, donde) {
            let ahora = self.tactual();
            let n = &mut self.npcs[ni as usize];
            n.foco.vuelta = None;
            if c.sale {
                if self.opts.foco_al_primero && n.maestro_user == 0 && c.llega && c.largo <= VUELTA {
                    n.foco.vuelta = Some((quien, ahora.wrapping_add(VUELTA_MS)));
                } else {
                    c = self.camino(ni, donde, 1, Por::AlaVista)?;
                }
            }
        }
        Ok(c.rumbo != 0 && self.pisar(ni, c.rumbo))
    }

    /// ¿`ni` está dando la vuelta a una pared para llegar a `quien`? Mientras tanto pelea con él aunque no lo vea.
    pub(crate) fn da_la_vuelta_por(&self, ni: i16, quien: i16) -> bool {
        let n = &self.npcs[ni as usize];
        n.foco.vuelta.is_some_and(|(q, hasta)| {
            let p = if quien > 0 { self.users[quien as usize].pos } else { self.npcs[-quien as usize].pos };
            q == quien
                && hasta.wrapping_sub(self.tactual()) > 0
                && p.map == n.pos.map
                && (p.x - n.pos.x).abs() <= 2 * RANGO_VISION_X
                && (p.y - n.pos.y).abs() <= 2 * RANGO_VISION_Y
        })
    }

    fn pisar(&mut self, ni: i16, h: u8) -> bool {
        let a = self.npcs[ni as usize].pos;
        self.move_npc_char(ni, h);
        let b = self.npcs[ni as usize].pos;
        (a.x, a.y) != (b.x, b.y)
    }

    /// Un paso hacia el lugar de los alrededores que quede más lejos de `de`, sin pasarle por al lado. La que guarda distancia
    /// `sigue_peleando` y no sale de su vista; la que huye, sí. `false`: no tiene por dónde.
    pub(crate) fn paso_atras(&mut self, ni: i16, de: WorldPos, sigue_peleando: bool) -> VbResult<bool> {
        let desde = self.npcs[ni as usize].pos;
        let hoy = lejos(desde, de);
        let mut mejor = (hoy, 0u8);
        self.recorrer(ni, de, PASOS_ALEJARSE as i16, Por::Libre, |(p, rumbo, pasos, _)| {
            let mut uno = desde;
            head_to_pos(rumbo as i32, &mut uno);
            let sirve = !sigue_peleando || (p.x - de.x).abs() < RANGO_VISION_X && (p.y - de.y).abs() < RANGO_VISION_Y;
            if pasos > 0 && sirve && lejos(p, de) > mejor.0 && lejos(uno, de) >= hoy.min(2) {
                mejor = (lejos(p, de), rumbo);
            }
            pasos > PASOS_ALEJARSE
        })?;
        Ok(mejor.1 != 0 && self.pisar(ni, mejor.1))
    }

    /// Se da vuelta para mirar a `donde`.
    pub(crate) fn mirar_a(&mut self, ni: i16, donde: WorldPos) {
        let p = self.npcs[ni as usize].pos;
        if p.map == donde.map && (p.x, p.y) != (donde.x, donde.y) {
            self.mirar(ni, rumbo_hacia(p, donde));
        }
    }

    /// Los familiares que corren detrás del dueño dan el segundo paso a mitad del turno, y no los dos juntos.
    pub(crate) fn segundos_pasos(&mut self) {
        let ahora = self.tactual();
        for ui in 1..=self.last_user {
            let f = &mut self.users[ui as usize].familiar;
            let Some(cuando) = f.segundo_paso else { continue };
            if ahora.wrapping_sub(cuando) < 0 {
                continue;
            }
            f.segundo_paso = None;
            let (ni, up) = (f.npc, self.users[ui as usize].pos);
            let sigue = ni > 0 && {
                let n = &self.npcs[ni as usize];
                n.flags.npc_active && n.maestro_user == ui && n.movement == crate::npc::tipo_ai::SIGUE_AMO && n.flags.paralizado == 0 && n.flags.inmovilizado == 0
            };
            if sigue && self.dar_paso(ni, up, 2).is_err() {
                self.log_error("Segundo paso del familiar");
            }
        }
    }
}

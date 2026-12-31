//! Lo que pega en área (P-281 y P-293). Nada de esto está en el VB6.
//!
//! - D-635: las armas con `GolpeEnArea` en `obj.dat` (las hachas y la Flecha Eléctrica) le sacan esa parte del golpe a las
//!   criaturas pegadas al objetivo. Es para cazar: nunca toca a jugadores, a sus criaturas, a guardias ni a jefes.
//! - D-637: los hechizos que dañan en área tienen `EsperaAreaMs` en `Hechizos.dat`: después de uno hay que esperar para
//!   tirar cualquier otro. Los que curan en área, no.

use ao_data::consts::class;
use ao_data::maps::WorldPos;
use ao_data::spells::Hechizo;
use ao_protocol::extra::VERSION_ESPERA_HECHIZOS;
use ao_protocol::{PaqueteExtra, ServerPacket};
use vb6compat::VbResult;

use crate::consts::FXSANGRE;
use crate::habilidades::falta;
use crate::send::{font, SendTarget};
use crate::world::World;

/// A cuántas criaturas alcanza, además de la golpeada.
pub const MAX_ALCANZADAS: usize = 3;
/// El de las descargas eléctricas (`Proyectil eléctrico`).
const FX_ELECTRICO: i16 = 25;
/// Con el macro apretado el aviso de cuánto falta sale una vez por segundo.
const AVISO_MS: u32 = 1000;

impl World {
    /// Qué parte del golpe de `ui` va a las de al lado, en %, y con qué dibujo se ve.
    fn parte_en_area(&self, ui: i16) -> Option<(i32, i16)> {
        let u = &self.users[ui as usize];
        let arma = u.invent.weapon_eqp_obj_index;
        if !self.opts.golpe_en_area || arma <= 0 {
            return None;
        }
        let o = self.obj(arma).ok()?;
        let (o, clases, fx) = if o.proyectil == 1 && u.invent.municion_eqp_obj_index > 0 {
            (self.obj(u.invent.municion_eqp_obj_index).ok()?, &[class::CAZADOR][..], FX_ELECTRICO)
        } else {
            (o, &[class::GUERRERO, class::MERCENARIO, class::GLADIADOR][..], FXSANGRE)
        };
        let va = o.golpe_en_area > 0 && clases.iter().any(|&c| c as i32 == u.clase);
        va.then_some((o.golpe_en_area.min(100) as i32, fx))
    }

    /// ¿El golpe a otra alcanza también a `ni`?
    fn alcanzable_en_area(&self, ni: i16) -> bool {
        let n = &self.npcs[ni as usize];
        n.flags.npc_active
            && n.attackable != 0
            && n.hostile != 0
            && n.stats.min_hp > 0
            && n.maestro_user == 0
            && !self.es_jefe(ni)
            && self.faccion_guardia(ni).is_none()
    }

    /// D-635: `ui` le sacó `dano` a la criatura `ni`, que estaba en `donde`.
    pub(crate) fn golpe_en_area(&mut self, ui: i16, ni: i16, donde: WorldPos, dano: i32) -> VbResult<()> {
        let Some((pct, fx)) = self.parte_en_area(ui) else { return Ok(()) };
        if dano <= 0 {
            return Ok(());
        }
        let mut otras = Vec::new();
        for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0), (1, -1), (1, 1), (-1, 1), (-1, -1)] {
            let (x, y) = (donde.x + dx, donde.y + dy);
            if otras.len() < MAX_ALCANZADAS && self.in_map_bounds(donde.map, x, y) {
                let n = self.tile(donde.map, x, y)?.npc_index;
                if n > 0 && n != ni && self.alcanzable_en_area(n) {
                    otras.push(n);
                }
            }
        }
        if otras.is_empty() {
            return Ok(());
        }
        let parte = (dano as i64 * pct as i64 / 100).max(1) as i32;
        let mut dichas = Vec::new();
        for n in otras {
            self.npc_atacado(n, ui)?;
            let ci = self.npcs[n as usize].ch.char_index;
            dichas.push(self.npcs[n as usize].name.clone());
            self.write_dano_over_head(ui, parte, ci);
            self.send_data(SendTarget::ToNPCArea, n, &ServerPacket::CreateFX { char_index: ci, fx, fx_loops: 0 });
            self.criatura_pierde_vida(ui, n, parte)?;
            self.criatura_sin_vida(ui, n)?;
        }
        // La atacada es la elegida, no la última que tocó (el familiar va contra esa, D-429).
        if self.npcs[ni as usize].flags.npc_active && self.npcs[ni as usize].flags.attacked_by == ui {
            self.users[ui as usize].flags.npc_atacado = ni;
        }
        let a_quien = match dichas.split_last() {
            Some((u, r)) if !r.is_empty() => format!("{} y {u}", r.join(", ")),
            _ => dichas.concat(),
        };
        self.write_console_msg(2, ui, &format!("Tu golpe también alcanza a {a_quien} por {parte}."), font::FIGHT);
        Ok(())
    }

    // ------------------------------------------------------------------ hechizos

    /// ¿Es de los que dañan en área y esperan?
    fn espera_de_area(&self, sp: &Hechizo) -> u32 {
        if self.opts.espera_hechizos_area && self.es_hechizo_de_area(sp) {
            sp.espera_area_ms.max(0) as u32
        } else {
            0
        }
    }

    /// Si `uh` es de área y todavía hay que esperar, avisa cuánto y devuelve `true`. No cobra nada.
    pub(crate) fn hechizo_de_area_espera(&mut self, ui: i16, uh: i16) -> bool {
        let Ok(sp) = self.data.spells.get(uh as i32) else { return false };
        if self.espera_de_area(sp) == 0 {
            return false;
        }
        let ahora = self.get_tick_count();
        let e = &mut self.users[ui as usize].habilidades;
        let queda = e.esperas.area.map_or(0, |t| falta(t, ahora));
        if queda == 0 {
            return false;
        }
        if e.avisado.map_or(true, |t| ahora.wrapping_sub(t) >= AVISO_MS) {
            e.avisado = Some(ahora);
            self.write_console_msg(1, ui, &format!("Podés lanzar otro hechizo de área en {} s.", queda.div_ceil(1000)), font::INFO);
        }
        true
    }

    /// Acaba de lanzar `sp`.
    pub(crate) fn empezar_espera_de_area(&mut self, ui: i16, sp: &Hechizo) {
        let ms = self.espera_de_area(sp);
        if ms > 0 {
            self.users[ui as usize].habilidades.esperas.area = Some(self.get_tick_count().wrapping_add(ms));
            self.enviar_espera_de_area(ui);
        }
    }

    /// Los de área que tiene en el libro y cuánto les falta, para la sombra sobre sus íconos.
    pub(crate) fn enviar_espera_de_area(&mut self, ui: i16) {
        let u = &self.users[ui as usize];
        if !u.cliente_nuevo || u.cliente_nuevo_version < VERSION_ESPERA_HECHIZOS {
            return;
        }
        let espera_ms = u.habilidades.esperas.area.map_or(0, |t| falta(t, self.get_tick_count())) as i32;
        let hechizos = u.stats.user_hechizos.iter().copied().filter(|&h| h > 0 && self.data.spells.get(h as i32).is_ok_and(|sp| self.espera_de_area(sp) > 0));
        let b = PaqueteExtra::EsperaHechizos { espera_ms, hechizos: hechizos.collect() }.bytes();
        self.write_raw(ui, &b);
    }
}

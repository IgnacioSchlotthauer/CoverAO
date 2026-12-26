//! D-426 (`[compat] invisibilidad_arcana`): invisibilidad arcana de los magos y cuándo se
//! vuelve a ser visible.
//!
//! - Los hechizos con `AutoLanzar=1` (V0.9 Protocol.bas:2185) se lanzan sobre uno mismo apenas
//!   se eligen: `HandleWork` de magia los lanza en vez de pedir objetivo (`WorkRequestTarget`),
//!   así el cliente no queda esperando un clic.
//! - La invisibilidad de un hechizo con `InvisibilidadArcana=1` dura `IntervaloInvisible × 2`
//!   y no se rompe al lanzar hechizos.
//! - La invisibilidad común se rompe al lanzar cualquier hechizo que no sea de invisibilidad, y
//!   cualquiera (también la arcana) al golpear o disparar con arco o arrojadizas, como el
//!   `UsuarioAtacaNpc` de V0.9 (SistemaCombate.bas:898). Sin la opción, como el VB6: nada la
//!   rompe hasta que se acaba el tiempo.
//! - D-509: con el Anillo de Invisibilidad puesto (`EfectoMagico=20`) no se termina por tiempo,
//!   pero pasado el tiempo normal la sostiene sólo el anillo: se rompe con cualquier hechizo
//!   (también la arcana), al golpear y al trabajar, y al quitarse el anillo se vuelve a ser
//!   visible enseguida.

use crate::send::{font, SendTarget};
use crate::world::World;
use ao_data::objs::efecto_magico;
use ao_protocol::ServerPacket;
use vb6compat::VbResult;

/// Lo que se mira antes de lanzar un hechizo para saber si después hay que romper la
/// invisibilidad común (ver [`World::invisibilidad_antes_de_lanzar`]).
#[derive(Debug, Clone, Copy)]
pub struct AntesDeLanzar {
    comun: bool,
    man: i16,
    sta: i16,
}

impl World {
    /// Hechizo del casillero elegido (`flags.hechizo`) si tiene `AutoLanzar` y la opción está.
    pub fn hechizo_elegido_auto_lanzar(&self, ui: i16) -> bool {
        if !self.opts.invisibilidad_arcana {
            return false;
        }
        let u = &self.users[ui as usize];
        let slot = u.flags.hechizo;
        if slot < 1 || slot as usize > u.stats.user_hechizos.len() {
            return false;
        }
        let uh = u.stats.user_hechizos[(slot - 1) as usize];
        uh > 0
            && self
                .data
                .spells
                .get(uh as i32)
                .is_ok_and(|h| h.auto_lanzar == 1)
    }

    /// `AutoLanzar` (V0.9 `HandleCastSpell`): lanza el hechizo elegido sobre uno mismo, con los
    /// mismos chequeos que el clic de magia (mapa sin magia, intervalos).
    pub fn lanzar_hechizo_automatico(&mut self, ui: i16) -> VbResult<()> {
        {
            let u = &self.users[ui as usize];
            if u.flags.muerto == 1 || u.flags.descansar || u.flags.meditando {
                return Ok(());
            }
        }
        let map = self.users[ui as usize].pos.map;
        if self.map_info(map)?.magia_sin_efecto > 0 {
            self.write_console_msg(
                1,
                ui,
                "Una fuerza oscura te impide canalizar tu energía",
                font::FIGHT,
            );
            return Ok(());
        }
        if !self.intervalo_permite_usar_arcos(ui, false) {
            return Ok(());
        }
        if self.opts.combo_estricto {
            if !self.intervalo_permite_hechizo_combo(ui) {
                return Ok(());
            }
        } else if !self.intervalo_permite_golpe_magia(ui, true)
            && !self.intervalo_permite_lanzar_spell(ui, true)
        {
            return Ok(());
        }
        let h = self.users[ui as usize].flags.hechizo;
        {
            let f = &mut self.users[ui as usize].flags;
            f.target_user = ui;
            f.target_npc = 0;
        }
        self.lanzar_hechizo(h, ui)?;
        self.users[ui as usize].flags.hechizo = 0;
        Ok(())
    }

    /// `IntervaloInvisible` (en pasos del timer de usuarios) que dura la invisibilidad actual.
    pub fn duracion_invisibilidad(&self, ui: i16) -> i16 {
        let iv = self.data.server_ini.intervalos.intervalo_invisible;
        if self.opts.invisibilidad_arcana && self.users[ui as usize].flags.invisible_arcana {
            iv.saturating_mul(2)
        } else {
            iv
        }
    }

    /// D-509: ¿ya pasó el tiempo normal y la invisibilidad sigue sólo por el anillo?
    pub fn invisibilidad_sostenida(&self, ui: i16) -> bool {
        let u = &self.users[ui as usize];
        u.flags.invisible == 1
            && u.counters.invisibilidad >= self.duracion_invisibilidad(ui)
            && self.anillo_con(ui, efecto_magico::SOSTIENE_INVISIBILIDAD)
    }

    /// D-509: pescar, talar, minar, fundir, fabricar, juntar hierbas, robar o domar con el Anillo
    /// de Invisibilidad puesto rompe la invisibilidad.
    pub fn invisibilidad_al_trabajar(&mut self, ui: i16) {
        let f = &self.users[ui as usize].flags;
        if f.invisible == 1
            && f.admin_invisible == 0
            && self.anillo_con(ui, efecto_magico::SOSTIENE_INVISIBILIDAD)
        {
            self.romper_invisibilidad(ui);
        }
    }

    /// Antes de `LanzarHechizo`: si es invisible con la invisibilidad común (y no un GM con
    /// `/INVISIBLE`), con el maná y la energía para saber después si el hechizo se lanzó.
    pub fn invisibilidad_antes_de_lanzar(&self, ui: i16) -> AntesDeLanzar {
        let u = &self.users[ui as usize];
        AntesDeLanzar {
            comun: self.opts.invisibilidad_arcana
                && u.flags.invisible == 1
                && (!u.flags.invisible_arcana || self.invisibilidad_sostenida(ui))
                && u.flags.admin_invisible == 0,
            man: u.stats.min_man,
            sta: u.stats.min_sta,
        }
    }

    /// Después de `LanzarHechizo`: lanzar un hechizo (que gastó maná o energía y no es de
    /// invisibilidad) rompe la invisibilidad común.
    pub fn invisibilidad_despues_de_lanzar(
        &mut self,
        ui: i16,
        uh: i16,
        antes: AntesDeLanzar,
    ) -> VbResult<()> {
        if !antes.comun {
            return Ok(());
        }
        let es_invisibilidad = self.data.spells.get(uh as i32)?.invisibilidad == 1;
        let u = &self.users[ui as usize];
        let lanzo = u.stats.min_man != antes.man || u.stats.min_sta != antes.sta;
        if lanzo && !es_invisibilidad && u.flags.invisible == 1 {
            self.romper_invisibilidad(ui);
        }
        Ok(())
    }

    /// Golpear o disparar rompe cualquier invisibilidad de hechizo (V0.9 `UsuarioAtacaNpc`).
    pub fn invisibilidad_al_atacar(&mut self, ui: i16) {
        let sosten = self.anillo_con(ui, efecto_magico::SOSTIENE_INVISIBILIDAD);
        let f = &self.users[ui as usize].flags;
        if (self.opts.invisibilidad_arcana || sosten) && f.invisible == 1 && f.admin_invisible == 0 {
            self.romper_invisibilidad(ui);
        }
    }

    /// Deja de ser invisible ya (como al terminar `EfectoInvisibilidad`).
    pub fn romper_invisibilidad(&mut self, ui: i16) {
        let u = &mut self.users[ui as usize];
        u.flags.invisible = 0;
        u.flags.invisible_arcana = false;
        u.counters.invisibilidad = 0;
        if u.flags.oculto == 0 {
            let ci = u.ch.char_index;
            self.write_console_msg(1, ui, "¡Has vuelto a ser visible!", font::INFO);
            self.send_data(
                SendTarget::ToPCArea,
                ui,
                &ServerPacket::SetInvisible {
                    char_index: ci,
                    invisible: false,
                },
            );
        }
    }
}

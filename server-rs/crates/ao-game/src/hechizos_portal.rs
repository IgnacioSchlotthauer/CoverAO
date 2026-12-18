//! D-250 (`[compat] portal_planar`): hechizo "Portal planar" (`Tipo=5`, el 53 de
//! `Hechizos.dat`), como CoverAO V0.9 (`modHechizos.bas` `HechizoCreateTelep` 1971-2050,
//! `General.bas` `PasarSegundotelep` 1861-1946 y `ControlarPortalLum` 1954-1990).
//!
//! Se tira sobre una baldosa libre (sin objeto, sin salida, sin bloqueo) del mapa del lanzador,
//! en un mapa inseguro que no sea la cárcel ni el destino. A los 5 segundos, si el lanzador
//! sigue vivo en ese mapa y la baldosa sigue libre, aparece el portal (objeto 672 "Teleport a
//! Intermundia") con una salida a `TeleportMap/X/Y` del hechizo (Intermundia, mapa 49, como
//! V0.9); cualquiera que lo pise viaja. A los 15 segundos se cierra. Un lanzador tiene un portal
//! a la vez. Si muere, se desconecta o cambia de mapa antes de que abra, el portal se cancela
//! (V0.9 lo hace en `UserDie`, `CloseSocket` y `WarpUserChar`; acá en el siguiente segundo).
//!
//! Diferencias con V0.9: no exige que el hechizo sea el número 53 (sirve cualquier `Tipo=5`),
//! el destino sale del hechizo y no de `Ciudades.dat`, y al grabar un mapa (`/GRABAR`, backup)
//! se cierran sus portales para que la salida no quede guardada.

use crate::send::font;
use crate::world::World;
use ao_data::consts::trigger;
use ao_data::spells::Hechizo;
use vb6compat::VbResult;

/// `Tipo=5` de `Hechizos.dat` (`TipoHechizo.uCreateTelep` de V0.9).
pub const TIPO_CREATE_TELEP: i32 = 5;
/// Objeto que marca el portal ("Teleport a Intermundia", `ObjType=19`).
pub const OBJ_PORTAL: i16 = 672;
/// Intermundia de V0.9 (`Ciudades.dat` `[INTERMUNDIA]`), si el hechizo no dice adónde.
pub const INTERMUNDIA: (i16, i16, i16) = (49, 50, 50);
/// Segundos hasta que se abre y hasta que se cierra.
pub const SEG_ABRE: u8 = 5;
pub const SEG_CIERRA: u8 = 15;

/// Un portal en curso.
#[derive(Debug, Clone, Default)]
pub struct Portal {
    /// Lanzador y su conexión (si el slot cambia de dueño, el portal se cierra).
    pub ui: i16,
    pub conn_id: i32,
    pub map: i16,
    pub x: i16,
    pub y: i16,
    pub destino: (i16, i16, i16),
    pub segundos: u8,
    pub abierto: bool,
}

impl World {
    pub fn baldosa_para_portal(&self, map: i16, x: i16, y: i16) -> bool {
        if !self.in_map_bounds(map, x, y) || !self.legal_pos(map, x, y, false, true).unwrap_or(false) {
            return false;
        }
        match self.tile(map, x, y) {
            Ok(t) => t.obj_info.obj_index == 0 && t.tile_exit.map == 0 && t.blocked == 0,
            Err(_) => false,
        }
    }

    /// V0.9: ni en la cárcel, ni en el destino, ni en un mapa seguro (`Pk = False`). Acá el
    /// mapa seguro es `Pk=0`/`Seguro=1` o la zona segura (trigger 4) de las ciudades.
    fn lugar_permite_portal(&self, map: i16, x: i16, y: i16, destino: i16) -> bool {
        let segura = self
            .tile(map, x, y)
            .map(|t| t.trigger == trigger::ZONASEGURA as i32)
            .unwrap_or(true);
        map != crate::worldsave::PRISION.map
            && map != destino
            && !segura
            && self.map_info(map).map(|i| i.pk && i.seguro != 1).unwrap_or(false)
    }

    /// `HechizoCreateTelep`: empieza el portal en la baldosa elegida.
    pub fn hechizo_portal(&mut self, ui: i16, sp: &Hechizo, b: &mut bool) -> VbResult<()> {
        let destino = if sp.teleport_map > 0 {
            (sp.teleport_map, sp.teleport_x, sp.teleport_y)
        } else {
            INTERMUNDIA
        };
        let (pos, tm, tx, ty, conn) = {
            let u = &self.users[ui as usize];
            (u.pos, u.flags.target_map, u.flags.target_x, u.flags.target_y, u.conn_id)
        };
        if self.users[ui as usize].counters.pena > 0
            || !self.lugar_permite_portal(pos.map, pos.x, pos.y, destino.0)
            || (tm == pos.map && !self.lugar_permite_portal(tm, tx, ty, destino.0))
        {
            self.write_console_msg(1, ui, "No puedes crear un portal en este mapa.", font::INFO);
            return Ok(());
        }
        if tm != pos.map || !self.baldosa_para_portal(tm, tx, ty) {
            self.write_console_msg(1, ui, "No hay lugar ahí para crear un portal.", font::INFO);
            return Ok(());
        }
        if let Some(p) = self.portales.iter().find(|p| p.ui == ui && p.conn_id == conn) {
            let faltan = SEG_CIERRA.saturating_sub(p.segundos);
            self.write_console_msg(
                1,
                ui,
                &format!("Debes esperar {faltan} segundos para crear otro portal."),
                font::INFO,
            );
            return Ok(());
        }
        if sp.wav != 0 {
            self.play_wave(crate::send::SendTarget::ToPCArea, ui, sp.wav as i32, tx, ty);
        }
        self.decir_palabras_magicas(&sp.palabras_magicas, ui);
        if !sp.hechizero_msg.is_empty() {
            self.write_console_msg(1, ui, &sp.hechizero_msg, font::FIGHT);
        }
        self.portales.push(Portal {
            ui,
            conn_id: conn,
            map: tm,
            x: tx,
            y: ty,
            destino,
            segundos: 0,
            abierto: false,
        });
        *b = true;
        Ok(())
    }

    /// `PasarSegundotelep`: abre los portales a los 5 s y los cierra a los 15 s.
    pub fn portales_segundo(&mut self) {
        let mut i = 0;
        while i < self.portales.len() {
            let mut p = self.portales[i].clone();
            p.segundos = p.segundos.saturating_add(1);
            let u = &self.users[p.ui as usize];
            let sigue = u.flags.user_logged && u.conn_id == p.conn_id && u.flags.muerto == 0;
            let quitar = if !sigue || p.segundos >= SEG_CIERRA {
                true
            } else if !p.abierto && p.segundos >= SEG_ABRE {
                let en_mapa = self.users[p.ui as usize].pos.map == p.map;
                if en_mapa
                    && self.lugar_permite_portal(p.map, p.x, p.y, p.destino.0)
                    && self.baldosa_para_portal(p.map, p.x, p.y)
                {
                    self.abrir_portal(&p);
                    p.abierto = true;
                    false
                } else {
                    self.write_console_msg(1, p.ui, "El portal se ha cerrado.", font::INFO);
                    true
                }
            } else {
                false
            };
            if quitar {
                self.cerrar_portal(&p);
                self.portales.remove(i);
            } else {
                self.portales[i] = p;
                i += 1;
            }
        }
    }

    fn abrir_portal(&mut self, p: &Portal) {
        if let Ok(t) = self.tile_mut(p.map, p.x, p.y) {
            t.tile_exit.map = p.destino.0;
            t.tile_exit.x = p.destino.1;
            t.tile_exit.y = p.destino.2;
        }
        let _ = self.make_obj(crate::inv::Obj { obj_index: OBJ_PORTAL, amount: 1 }, p.map, p.x, p.y);
        self.write_console_msg(1, p.ui, "Has abierto un portal planar.", font::INFO);
    }

    /// `ControlarPortalLum`: saca la salida y el objeto de un portal abierto.
    fn cerrar_portal(&mut self, p: &Portal) {
        if !p.abierto {
            return;
        }
        let es_el_portal = self
            .tile(p.map, p.x, p.y)
            .map(|t| t.tile_exit.map == p.destino.0 && t.tile_exit.x == p.destino.1 && t.tile_exit.y == p.destino.2)
            .unwrap_or(false);
        if es_el_portal {
            if let Ok(t) = self.tile_mut(p.map, p.x, p.y) {
                t.tile_exit.map = 0;
                t.tile_exit.x = 0;
                t.tile_exit.y = 0;
            }
        }
        if self.tile(p.map, p.x, p.y).map(|t| t.obj_info.obj_index == OBJ_PORTAL).unwrap_or(false) {
            let _ = self.erase_obj(10_000, p.map, p.x, p.y);
        }
    }

    /// Cierra los portales del mapa `map` (antes de grabarlo).
    pub fn cerrar_portales_del_mapa(&mut self, map: i16) {
        let (cerrar, quedan): (Vec<Portal>, Vec<Portal>) =
            std::mem::take(&mut self.portales).into_iter().partition(|p| p.map == map);
        self.portales = quedan;
        for p in cerrar {
            self.cerrar_portal(&p);
        }
    }
}

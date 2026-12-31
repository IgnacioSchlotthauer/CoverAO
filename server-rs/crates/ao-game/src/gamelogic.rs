//! Port de `GameLogic.bas` (posiciones legales, búsqueda de usuarios, eventos de tiles)
//! y de algunas utilidades de `General.bas`/`TCP.bas`.

use crate::send::font;
use crate::world::World;
use ao_data::consts::{player_type, LIMITE_NEWBIE};
use ao_data::maps::WorldPos;
use vb6compat::VbResult;

/// `eHeading` (Declares.bas:366).
pub mod heading {
    pub const NORTH: i32 = 1;
    pub const EAST: i32 = 2;
    pub const SOUTH: i32 = 3;
    pub const WEST: i32 = 4;
}

/// `eTrigger.POSINVALIDA` (Declares.bas:197).
pub const TRIGGER_POSINVALIDA: i32 = 3;

/// `eOBJType` usados en esta capa (Declares.bas:508-526).
pub mod obj_type {
    pub const ARBOLES: i32 = 4;
    pub const PUERTAS: i32 = 6;
    pub const CARTELES: i32 = 8;
    pub const FOROS: i32 = 10;
    pub const TELEPORT: i32 = 19;
    pub const YACIMIENTO: i32 = 22;
}

/// `HeadtoPos` (GameLogic.bas:406).
pub fn head_to_pos(head: i32, pos: &mut WorldPos) {
    match head {
        heading::NORTH => pos.y -= 1,
        heading::SOUTH => pos.y += 1,
        heading::EAST => pos.x += 1,
        heading::WEST => pos.x -= 1,
        _ => {}
    }
}

/// `InvertHeading` (Modulo_UsUaRiOs.bas:723). Un heading inválido devuelve 0 (valor por
/// defecto de la función en VB).
pub fn invert_heading(h: i32) -> i32 {
    match h {
        heading::EAST => heading::WEST,
        heading::WEST => heading::EAST,
        heading::SOUTH => heading::NORTH,
        heading::NORTH => heading::SOUTH,
        _ => 0,
    }
}

/// `EsObjetoFijo` (GameLogic.bas:1246).
pub fn es_objeto_fijo(t: i32) -> bool {
    t == obj_type::FOROS
        || t == obj_type::CARTELES
        || t == obj_type::ARBOLES
        || t == obj_type::YACIMIENTO
}

/// `HayAgua` sobre un tile (General.bas:99).
pub fn graphic_es_agua(g1: i16, g2: i16) -> bool {
    ((1505..=1520).contains(&g1) || (5665..=5680).contains(&g1) || (13547..=13562).contains(&g1))
        && g2 == 0
}

/// Para qué se mira una baldosa ([`World::look_at_tile_con`], D-503).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mira {
    /// Un clic para ver qué hay: como en el VB6.
    Normal,
    /// Una flecha o un arma arrojadiza.
    Ataque,
    /// Un hechizo (su número).
    Hechizo(i16),
}

impl World {
    /// `InMapBounds` (GameLogic.bas:237).
    pub fn in_map_bounds(&self, map: i16, x: i16, y: i16) -> bool {
        let b = self.borders;
        !((map <= 0 || map > self.num_maps())
            || x < b.min_x
            || x > b.max_x
            || y < b.min_y
            || y > b.max_y)
    }

    /// `HayAgua` (General.bas:99). `Graphic(1)`/`Graphic(2)` = `graphic[0]`/`graphic[1]`.
    pub fn hay_agua(&self, map: i16, x: i16, y: i16) -> bool {
        if map > 0 && map < self.num_maps() + 1 && x > 0 && x < 101 && y > 0 && y < 101 {
            match self.tile(map, x, y) {
                Ok(t) => graphic_es_agua(t.graphic[0], t.graphic[1]),
                Err(_) => false,
            }
        } else {
            false
        }
    }

    /// `LegalPos` (GameLogic.bas:425).
    pub fn legal_pos(
        &self,
        map: i16,
        x: i16,
        y: i16,
        puede_agua: bool,
        puede_tierra: bool,
    ) -> VbResult<bool> {
        if !self.in_map_bounds(map, x, y) {
            return Ok(false);
        }
        let t = self.tile(map, x, y)?;
        let libre = t.blocked != 1 && t.user_index == 0 && t.npc_index == 0;
        Ok(if puede_agua && puede_tierra {
            libre
        } else if puede_tierra && !puede_agua {
            libre && !self.hay_agua(map, x, y)
        } else if puede_agua && !puede_tierra {
            libre && self.hay_agua(map, x, y)
        } else {
            false
        })
    }

    /// `MoveToLegalPos` (GameLogic.bas:458): un "casper" (usuario muerto) no bloquea.
    pub fn move_to_legal_pos(
        &self,
        map: i16,
        x: i16,
        y: i16,
        puede_agua: bool,
        puede_tierra: bool,
    ) -> VbResult<bool> {
        if !self.in_map_bounds(map, x, y) {
            return Ok(false);
        }
        let t = self.tile(map, x, y)?;
        let ui = t.user_index;
        let is_dead = if ui > 0 {
            self.user(ui as i32)?.flags.muerto == 1
        } else {
            false
        };
        let libre = t.blocked != 1 && (ui == 0 || is_dead) && t.npc_index == 0;
        Ok(if puede_agua && puede_tierra {
            libre
        } else if puede_tierra && !puede_agua {
            libre && !self.hay_agua(map, x, y)
        } else if puede_agua && !puede_tierra {
            libre && self.hay_agua(map, x, y)
        } else {
            false
        })
    }

    /// `LegalPosNPC` (GameLogic.bas:577).
    pub fn legal_pos_npc(&self, map: i16, x: i16, y: i16, agua_valida: bool) -> VbResult<bool> {
        if !self.in_map_bounds(map, x, y) {
            return Ok(false);
        }
        let t = self.tile(map, x, y)?;
        let ui = t.user_index;
        let is_dead = if ui > 0 {
            self.user(ui as i32)?.flags.muerto == 1
        } else {
            false
        };
        let base = t.blocked != 1
            && (ui == 0 || is_dead)
            && t.npc_index == 0
            && t.trigger != TRIGGER_POSINVALIDA;
        Ok(if !agua_valida {
            base && !self.hay_agua(map, x, y)
        } else {
            base
        })
    }

    /// `ClosestLegalPos` (GameLogic.bas:247). Los valores iniciales de `npos.x/y` cuentan:
    /// si ya son legales no se busca (igual que el `Do While` del VB6).
    pub fn closest_legal_pos(
        &self,
        pos: WorldPos,
        npos: &mut WorldPos,
        puede_agua: bool,
        puede_tierra: bool,
    ) -> VbResult<()> {
        self.closest_pos_impl(pos, npos, puede_agua, puede_tierra, false)
    }

    /// `ClosestStablePos` (GameLogic.bas:294): como `ClosestLegalPos` pero evita portales.
    /// Nota: VB evalúa `MapData(nPos.Map, tX, tY).TileExit` aunque `LegalPos` sea falso, así
    /// que con `tX`/`tY` fuera de 1..100 da error 9 (se propaga como en el VB6).
    pub fn closest_stable_pos(&self, pos: WorldPos, npos: &mut WorldPos) -> VbResult<()> {
        self.closest_pos_impl(pos, npos, false, true, true)
    }

    fn closest_pos_impl(
        &self,
        pos: WorldPos,
        npos: &mut WorldPos,
        puede_agua: bool,
        puede_tierra: bool,
        estable: bool,
    ) -> VbResult<()> {
        let mut not_found = false;
        let mut loop_c: i32 = 0;
        npos.map = pos.map;
        while !self.legal_pos(pos.map, npos.x, npos.y, puede_agua, puede_tierra)? {
            if loop_c > 12 {
                not_found = true;
                break;
            }
            // Integer ByVal: tX/tY son Long pero entran como Integer a LegalPos.
            let (py, px) = (pos.y as i32, pos.x as i32);
            'found: for ty in (py - loop_c)..=(py + loop_c) {
                for tx in (px - loop_c)..=(px + loop_c) {
                    let mut ok =
                        self.legal_pos(npos.map, tx as i16, ty as i16, puede_agua, puede_tierra)?;
                    if estable {
                        let exit_map = self.tile(npos.map, tx as i16, ty as i16)?.tile_exit.map;
                        ok = ok && exit_map == 0;
                    }
                    if ok {
                        npos.x = tx as i16;
                        npos.y = ty as i16;
                        // tX = Pos.X + LoopC: tY = Pos.Y + LoopC ⇒ salen ambos For.
                        break 'found;
                    }
                }
            }
            loop_c += 1;
        }
        if not_found {
            npos.x = 0;
            npos.y = 0;
        }
        Ok(())
    }

    /// `HayPCarea` (TCP.bas:769).
    pub fn hay_pc_area(&self, pos: WorldPos) -> VbResult<bool> {
        let b = self.borders;
        for y in (pos.y - b.min_y + 1)..=(pos.y + b.min_y - 1) {
            for x in (pos.x - b.min_x + 1)..=(pos.x + b.min_x - 1) {
                if x > 0 && y > 0 && x < 101 && y < 101 && self.tile(pos.map, x, y)?.user_index > 0
                {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// `NameIndex` (GameLogic.bas:339).
    pub fn name_index(&self, name: &str) -> i16 {
        if name.is_empty() {
            return 0;
        }
        let name = if name.contains('+') {
            name.replace('+', " ").to_uppercase()
        } else {
            name.to_string()
        };
        let target = name.to_uppercase();
        for i in 1..=self.max_users {
            if self.users[i as usize].name.to_uppercase() == target {
                return i;
            }
        }
        0
    }

    /// `CheckForSameIP` (GameLogic.bas:366).
    pub fn check_for_same_ip(&self, user_index: i16, ip: &str) -> bool {
        (1..=self.max_users).any(|i| {
            let u = &self.users[i as usize];
            u.flags.user_logged && u.ip == ip && i != user_index
        })
    }

    /// `CheckForSameName` (GameLogic.bas:381). Marca al otro usuario como saliendo.
    pub fn check_for_same_name(&mut self, name: &str) -> bool {
        let target = name.to_uppercase();
        let Some(i) = (1..=self.last_user).find(|&i| {
            let u = &self.users[i as usize];
            u.flags.user_logged && u.name.to_uppercase() == target
        }) else {
            return false;
        };
        // D-648: en medio de una pelea sale como con /SALIR: a la vista y con la espera de siempre (D-437).
        let en_combate = self.espera_combate_runa(i) > 0;
        if en_combate {
            self.cerrar_usuario(i);
        }
        let c = &mut self.users[i as usize].counters;
        (c.saliendo, c.salir) = (true, if en_combate { c.salir.max(1) } else { 1 });
        true
    }

    /// `EsNewbie`.
    pub fn es_newbie(&self, ui: i16) -> bool {
        self.users[ui as usize].stats.elv <= LIMITE_NEWBIE
    }

    /// `EsGM`.
    pub fn es_gm(&self, ui: i16) -> bool {
        self.users[ui as usize].flags.privilegios
            & (player_type::ADMIN
                | player_type::DIOS
                | player_type::SEMI_DIOS
                | player_type::CONSEJERO)
            != 0
    }

    /// `esArmada`.
    pub fn es_armada(&self, ui: i16) -> bool {
        self.users[ui as usize].faccion.armada_real == 1
    }

    /// `esCaos`.
    pub fn es_caos(&self, ui: i16) -> bool {
        self.users[ui as usize].faccion.fuerzas_caos == 1
    }

    /// `esRene` / `criminal`.
    pub fn criminal(&self, ui: i16) -> bool {
        self.users[ui as usize].faccion.renegado != 0
    }

    /// `PuedeAtravesarAgua` (Modulo_UsUaRiOs.bas:640).
    pub fn puede_atravesar_agua(&self, ui: i16) -> bool {
        let f = &self.users[ui as usize].flags;
        f.navegando == 1 || f.vuela == 1
    }

    /// `DoTileEvents` (GameLogic.bas:76). Los errores se loguean (Errhandler).
    pub fn do_tile_events(&mut self, ui: i16, map: i16, x: i16, y: i16) {
        if let Err(e) = self.do_tile_events_inner(ui, map, x, y) {
            tracing::error!("Error en DotileEvents. Error: {} - Desc: {}", e.number(), e);
        }
    }

    fn do_tile_events_inner(&mut self, ui: i16, map: i16, x: i16, y: i16) -> VbResult<()> {
        if !self.in_map_bounds(map, x, y) {
            return Ok(());
        }
        let t = self.tile(map, x, y)?;
        let mut fx_flag = false;
        if t.obj_info.obj_index > 0 {
            fx_flag =
                self.data.objs.get(t.obj_info.obj_index as i32)?.obj_type == obj_type::TELEPORT;
        }
        let exit = t.tile_exit;
        // D-530: de la sede de un clan se sale por donde se entró.
        if exit.map > 0 && self.sede_de(map).is_some() {
            return self.sede_salir(ui);
        }
        if !(exit.map > 0 && exit.map <= self.num_maps()) {
            return Ok(());
        }
        let restringir = self.map_info(exit.map)?.restringir.to_uppercase();
        let (permitido, msg, fx_rechazo) = match restringir.as_str() {
            "NEWBIE" => (
                self.es_newbie(ui) || self.es_gm(ui),
                "Mapa exclusivo para newbies.",
                false,
            ),
            "ARMADA" => (
                self.es_armada(ui) || self.es_gm(ui),
                "Mapa exclusivo para miembros del ejército Real",
                fx_flag,
            ),
            "CAOS" => (
                self.es_caos(ui) || self.es_gm(ui),
                "Mapa exclusivo para miembros de la Horda.",
                fx_flag,
            ),
            "FACCION" => (
                self.es_armada(ui) || self.es_caos(ui) || self.es_gm(ui),
                "Solo se permite entrar al Mapa si eres miembro de alguna Facción",
                fx_flag,
            ),
            _ => (true, "", false),
        };
        if permitido {
            let agua = self.puede_atravesar_agua(ui);
            if self.legal_pos(exit.map, exit.x, exit.y, agua, true)? {
                self.warp_user_char(ui, exit.map, exit.x, exit.y, fx_flag)?;
            } else {
                let mut npos = WorldPos::default();
                self.closest_legal_pos(exit, &mut npos, false, true)?;
                if npos.x != 0 && npos.y != 0 {
                    self.warp_user_char(ui, npos.map, npos.x, npos.y, fx_flag)?;
                }
            }
        } else {
            self.write_console_msg(1, ui, msg, font::INFO);
            let mut npos = WorldPos::default();
            let upos = self.users[ui as usize].pos;
            self.closest_stable_pos(upos, &mut npos)?;
            if npos.x != 0 && npos.y != 0 {
                self.warp_user_char(ui, npos.map, npos.x, npos.y, fx_rechazo)?;
            }
        }
        // La criatura deja de reconocer al usuario.
        let an = self.users[ui as usize].flags.atacado_por_npc;
        if an > 0 {
            self.npc_mut_checked(an as i32)?;
            self.restore_old_movement(an);
        }
        let an = self.users[ui as usize].flags.npc_atacado;
        if an > 0 {
            let uname = self.users[ui as usize].name.clone();
            let n = self.npc_mut_checked(an as i32)?;
            if n.flags.attacked_first_by == uname {
                n.flags.attacked_first_by.clear();
            }
        }
        let u = &mut self.users[ui as usize];
        u.flags.atacado_por_npc = 0;
        u.flags.npc_atacado = 0;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heading_y_pos() {
        // GameLogic.bas:406
        let mut p = WorldPos {
            map: 1,
            x: 50,
            y: 50,
        };
        head_to_pos(heading::NORTH, &mut p);
        assert_eq!((p.x, p.y), (50, 49));
        head_to_pos(heading::EAST, &mut p);
        assert_eq!((p.x, p.y), (51, 49));
        head_to_pos(9, &mut p);
        assert_eq!((p.x, p.y), (51, 49));
        assert_eq!(invert_heading(heading::NORTH), heading::SOUTH);
        assert_eq!(invert_heading(heading::EAST), heading::WEST);
        assert_eq!(invert_heading(0), 0);
    }

    #[test]
    fn agua() {
        // General.bas:99
        assert!(graphic_es_agua(1505, 0));
        assert!(graphic_es_agua(13562, 0));
        assert!(!graphic_es_agua(1505, 7));
        assert!(!graphic_es_agua(1521, 0));
        assert!(es_objeto_fijo(obj_type::ARBOLES));
        assert!(!es_objeto_fijo(obj_type::PUERTAS));
    }
}
/// `MostrarCantidad` (GameLogic.bas:1237).
pub fn mostrar_cantidad(obj_type: i32) -> bool {
    use ao_data::consts::obj_type as ot;
    obj_type != ot::OT_PUERTAS
        && obj_type != ot::OT_FOROS
        && obj_type != ot::OT_CARTELES
        && obj_type != ot::OT_ARBOLES
        && obj_type != ot::OT_YACIMIENTO
        && obj_type != ot::OT_TELEPORT
}

/// Estado de un NPC según la Supervivencia del que lo mira (GameLogic.bas:822-868).
/// Si el que mira está muerto el original deja el estatus vacío (lo maneja el llamador).
pub fn estatus_npc(supervivencia: u8, min_hp: i32, max_hp: i32) -> String {
    let (hp, mx) = (min_hp as f64, max_hp as f64);
    let s = supervivencia;
    if s <= 10 {
        "(Dudoso) ".into()
    } else if s <= 20 {
        if hp < mx / 2.0 {
            "(Herido) "
        } else {
            "(Sano) "
        }
        .into()
    } else if s <= 30 {
        if hp < mx * 0.5 {
            "(Malherido) "
        } else if hp < mx * 0.75 {
            "(Herido) "
        } else {
            "(Sano) "
        }
        .into()
    } else if s <= 40 {
        if hp < mx * 0.25 {
            "(Muy malherido) "
        } else if hp < mx * 0.5 {
            "(Herido) "
        } else if hp < mx * 0.75 {
            "(Levemente herido) "
        } else {
            "(Sano) "
        }
        .into()
    } else if s < 60 {
        if hp < mx * 0.05 {
            "(Agonizando) "
        } else if hp < mx * 0.1 {
            "(Casi muerto) "
        } else if hp < mx * 0.25 {
            "(Muy Malherido) "
        } else if hp < mx * 0.5 {
            "(Herido) "
        } else if hp < mx * 0.75 {
            "(Levemente herido) "
        } else if hp < mx {
            "(Sano) "
        } else {
            "(Intacto) "
        }
        .into()
    } else {
        format!("({min_hp}/{max_hp}) ")
    }
}

impl World {
    /// `InRangoVision` (GameLogic.bas:212).
    pub fn in_rango_vision(&self, ui: i16, x: i16, y: i16) -> bool {
        let p = self.users[ui as usize].pos;
        let (bx, by) = (self.borders.min_x, self.borders.min_y);
        x > p.x - bx && x < p.x + bx && y > p.y - by && y < p.y + by
    }

    fn limpiar_target(&mut self, ui: i16) {
        let f = &mut self.users[ui as usize].flags;
        f.target_npc = 0;
        f.target_npc_tipo = ao_data::consts::npc_type::COMUN as i32;
        f.target_user = 0;
        f.target_obj = 0;
        f.target_obj_map = 0;
        f.target_obj_x = 0;
        f.target_obj_y = 0;
    }

    /// `LookatTile` (GameLogic.bas:633): responde al click del usuario sobre el mapa.
    pub fn look_at_tile(&mut self, ui: i16, map: i16, x: i16, y: i16) -> VbResult<()> {
        self.look_at_tile_con(ui, map, x, y, Mira::Normal)
    }

    /// D-503: el VB6 (`LookatTile`) elige primero al que está una baldosa más abajo de la que se
    /// clickeó, porque su cabeza la tapa. Apuntando a los pies de un enemigo con uno mismo o un
    /// fantasma parado justo debajo, el hechizo o la flecha salían contra uno mismo o contra el
    /// muerto. ¿Hay que saltear a `abajo` y quedarse con el que está en la baldosa del clic?
    fn saltear_al_de_abajo(&self, ui: i16, abajo: i16, map: i16, x: i16, y: i16, mira: Mira) -> VbResult<bool> {
        let (ofensivo, revive) = match mira {
            Mira::Normal => return Ok(false),
            Mira::Ataque => (true, false),
            Mira::Hechizo(h) => match self.data.spells.get(h as i32) {
                Ok(sp) => (sp.ofensivo(), sp.revivir > 0 || sp.resucita > 0),
                Err(_) => return Ok(false),
            },
        };
        let molesta = (abajo == ui && ofensivo) || (self.user(abajo as i32)?.flags.muerto == 1 && !revive);
        if !self.opts.clic_al_blanco || !molesta {
            return Ok(false);
        }
        let t = self.tile(map, x, y)?;
        if t.npc_index > 0 {
            return Ok(true);
        }
        let otro = t.user_index;
        Ok(otro > 0 && otro != abajo && {
            let f = &self.user(otro as i32)?.flags;
            f.muerto == 0 && f.admin_invisible == 0 && f.invisible == 0 && f.oculto == 0
        })
    }

    fn dice_a_donde_lleva(&self, mira: Mira) -> bool {
        self.opts.clic_en_portal && matches!(mira, Mira::Normal)
    }

    /// D-624: a qué mapa lleva la salida que se clickeó, o la de una baldosa más abajo (el dibujo del portal tapa las dos).
    fn decir_a_donde_lleva(&mut self, ui: i16, map: i16, x: i16, y: i16) -> VbResult<()> {
        let hay = |w: &World, y: i16| w.in_map_bounds(map, x, y) && w.tile(map, x, y).is_ok_and(|t| t.tile_exit.map > 0);
        let Some(y) = [y, y + 1].into_iter().find(|&y| hay(self, y)) else {
            return Ok(());
        };
        let t = self.tile(map, x, y)?;
        let (a, oi) = (t.tile_exit.map, t.obj_info.obj_index);
        if a > self.num_maps() || self.sede_de(map).is_some() {
            return Ok(());
        }
        let portal = oi > 0 && self.obj(oi)?.obj_type == ao_data::consts::obj_type::OT_TELEPORT;
        let que = if portal { "Este portal lleva" } else { "Por acá se va" };
        let info = self.map_info(a)?;
        let nombre = info.name.trim();
        let donde = match nombre {
            "" => "a un lugar sin nombre".to_string(),
            n if a == map => format!("a otra parte de {n}"),
            n => format!("a {n}"),
        };
        let quien = if info.restringir.eq_ignore_ascii_case("NEWBIE") { " (sólo entran novatos)" } else { "" };
        self.info(ui, &format!("{que} {donde}{quien}."));
        Ok(())
    }

    pub fn look_at_tile_con(&mut self, ui: i16, map: i16, x: i16, y: i16, mira: Mira) -> VbResult<()> {
        use crate::consts::{RANGO_VISION_X, RANGO_VISION_Y};
        use ao_data::consts::{
            npc_type, obj_type as ot, skill, LISTA_CLASES, LISTA_RAZAS, Y_MAX_MAP_SIZE,
        };
        use vb6compat::VbError;

        let upos = self.users[ui as usize].pos;
        if (upos.y - y).abs() > RANGO_VISION_Y || (upos.x - x).abs() > RANGO_VISION_X {
            return Ok(());
        }
        if !self.in_map_bounds(map, x, y) {
            // FoundSomething siempre es 0 en esta rama.
            self.limpiar_target(ui);
            return Ok(());
        }
        let mut found_something = false;
        let mut found_char = 0u8;
        let mut temp: i16 = 0;
        {
            let f = &mut self.users[ui as usize].flags;
            f.target_map = map;
            f.target_x = x;
            f.target_y = y;
        }
        let es_puerta =
            |w: &World, oi: i16| -> VbResult<bool> { Ok(w.obj(oi)?.obj_type == ot::OT_PUERTAS) };
        let mut target_obj: Option<(i16, i16)> = None;
        if self.tile(map, x, y)?.obj_info.obj_index > 0 {
            target_obj = Some((x, y));
        } else if self.tile(map, x + 1, y)?.obj_info.obj_index > 0 {
            if es_puerta(self, self.tile(map, x + 1, y)?.obj_info.obj_index)? {
                target_obj = Some((x + 1, y));
            }
        } else if self.tile(map, x + 1, y + 1)?.obj_info.obj_index > 0 {
            if es_puerta(self, self.tile(map, x + 1, y + 1)?.obj_info.obj_index)? {
                target_obj = Some((x + 1, y + 1));
            }
        } else if self.tile(map, x, y + 1)?.obj_info.obj_index > 0
            && es_puerta(self, self.tile(map, x, y + 1)?.obj_info.obj_index)?
        {
            target_obj = Some((x, y + 1));
        }
        if let Some((ox, oy)) = target_obj {
            found_something = true;
            let (oi, amount) = {
                let t = self.tile(map, ox, oy)?;
                (t.obj_info.obj_index, t.obj_info.amount)
            };
            {
                let f = &mut self.users[ui as usize].flags;
                f.target_obj_map = map;
                f.target_obj_x = ox;
                f.target_obj_y = oy;
                f.target_obj = oi;
            }
            let (name, tipo, fijo) = {
                let o = self.obj(oi)?;
                // D-661: de lo que no se puede agarrar (buzones, lápidas, antorchas) tampoco se dice cuántos hay.
                (o.name.clone(), o.obj_type, o.agarrable == 1)
            };
            let msg = if mostrar_cantidad(tipo) && !fijo {
                format!("{name} ({amount})")
            } else {
                name
            };
            if tipo != ot::OT_TELEPORT || !self.dice_a_donde_lleva(mira) || self.tile(map, ox, oy)?.tile_exit.map <= 0 {
                self.write_console_msg(1, ui, &msg, font::INFO);
            }
        }

        if y < Y_MAX_MAP_SIZE {
            let t = self.tile(map, x, y + 1)?;
            if t.user_index > 0 {
                temp = t.user_index;
                found_char = 1;
            }
            if t.npc_index > 0 {
                temp = t.npc_index;
                found_char = 2;
            }
        }
        if found_char == 1 && self.saltear_al_de_abajo(ui, temp, map, x, y, mira)? {
            found_char = 0;
        }
        if found_char == 0 {
            let t = self.tile(map, x, y)?;
            if t.user_index > 0 {
                temp = t.user_index;
                found_char = 1;
            }
            if t.npc_index > 0 {
                temp = t.npc_index;
                found_char = 2;
            }
        }

        if found_char == 0 && self.dice_a_donde_lleva(mira) {
            self.decir_a_donde_lleva(ui, map, x, y)?;
        }

        if found_char == 1 {
            let me_priv = self.users[ui as usize].flags.privilegios;
            let t = self.user(temp as i32)?;
            if t.flags.admin_invisible == 0 || me_priv & player_type::DIOS != 0 {
                let mut ft = font::TALK;
                let stat: String;
                if t.desc_rm.is_empty() && t.show_name {
                    let clase = LISTA_CLASES
                        .get((t.clase - 1) as usize)
                        .ok_or(VbError::SubscriptOutOfRange)?;
                    let raza = LISTA_RAZAS
                        .get((t.raza - 1) as usize)
                        .ok_or(VbError::SubscriptOutOfRange)?;
                    let mut s = format!("({clase} {raza} Nivel ");
                    if self.users[ui as usize].stats.elv as i32 + 7 < t.stats.elv as i32 {
                        s.push_str("?? ");
                    } else {
                        s.push_str(&format!("{} ", t.stats.elv));
                    }
                    let (hp, mx) = (t.stats.min_hp as f64, t.stats.max_hp as f64);
                    s.push_str(if hp < mx * 0.05 {
                        "| Muerto"
                    } else if hp < mx * 0.1 {
                        "| Casi muerto"
                    } else if hp < mx * 0.5 {
                        "| Malherido"
                    } else if hp < mx * 0.75 {
                        "| Herido"
                    } else if hp < mx {
                        "| Levemente Herido"
                    } else {
                        "| Intacto"
                    });
                    s.push_str(if t.flags.comerciando {
                        " | Comerciando)"
                    } else {
                        ")"
                    });
                    let fc = t.faccion;
                    if fc.armada_real == 1 {
                        s.push_str(&format!(
                            " <Sagrada Orden> <{}>",
                            crate::facciones::titulo_real(fc.rango)
                        ));
                    } else if fc.fuerzas_caos == 1 {
                        s.push_str(&format!(
                            " <Fuerzas del caos> <{}>",
                            crate::facciones::titulo_caos(fc.rango)
                        ));
                    } else if fc.milicia == 1 {
                        s.push_str(&format!(
                            " <Milicia Republicana> <{}>",
                            self.titulo_de_milicia(fc.rango)
                        ));
                    }
                    if t.guild_index > 0 {
                        s.push_str(&format!(" <{}>", self.guild_name(t.guild_index)));
                    }
                    // D-206: la pareja, como el `CharacterInfo` de V0.9.
                    if self.opts.casamiento {
                        if let Some(p) = self.pareja_de(&t.name) {
                            s.push_str(&format!(" <Casado con {p}>"));
                        }
                    }
                    s = match &t.desc {
                        Some(d) if !d.is_empty() => format!("{} {} - {}", t.name, s, d),
                        _ => format!("{} {}", t.name, s),
                    };
                    let p = t.flags.privilegios;
                    if p & player_type::USER == 0 {
                        s.push_str(" <Dungeon Master>");
                        if p == player_type::DIOS {
                            s.push_str("~232~225~0~1~0");
                        } else if p == player_type::SEMI_DIOS {
                            ft = font::GM;
                        } else if p == player_type::CONSEJERO {
                            ft = font::CONSE;
                        }
                    } else if fc.ciudadano == 1 && fc.armada_real != 1 {
                        s.push_str(" <Imperial> ~0~0~255~1~0");
                        ft = font::CITIZEN;
                    } else if fc.renegado == 1 && fc.fuerzas_caos != 1 {
                        s.push_str(" <Renegado> ~128~128~128~1~0");
                    } else if fc.republicano == 1 && fc.milicia != 1 {
                        s.push_str(" <Republicano> ~255~128~0~1~0");
                        ft = font::CITIZEN;
                    } else if fc.milicia == 1 {
                        s.push_str("~255~128~0~1~0");
                    } else if fc.fuerzas_caos == 1 {
                        s.push_str("~190~0~0~1~0");
                    } else if fc.armada_real == 1 {
                        s.push_str("~0~190~200~1~0");
                    }
                    stat = s;
                } else {
                    stat = t.desc_rm.clone();
                    ft = font::INFOBOLD;
                }
                if !stat.is_empty() {
                    self.write_console_msg(1, ui, &stat, ft);
                }
                found_something = true;
                let f = &mut self.users[ui as usize].flags;
                f.target_user = temp;
                f.target_npc = 0;
                f.target_npc_tipo = npc_type::COMUN as i32;
            }
        }

        if found_char == 2 {
            let (me_priv, muerto, superv) = {
                let u = &self.users[ui as usize];
                (
                    u.flags.privilegios,
                    u.flags.muerto,
                    u.stats.skill(skill::SUPERVIVENCIA),
                )
            };
            let n = self.npc(temp as i32)?;
            let estatus =
                if me_priv & (player_type::SEMI_DIOS | player_type::DIOS | player_type::ADMIN) != 0
                {
                    format!("({}/{}) ", n.stats.min_hp, n.stats.max_hp)
                } else if muerto == 0 {
                    estatus_npc(superv, n.stats.min_hp, n.stats.max_hp)
                } else {
                    String::new()
                };
            let (desc, ci, amo, name, first, tipo) = (
                n.desc.clone(),
                n.ch.char_index,
                n.maestro_user,
                n.name.clone(),
                n.flags.attacked_first_by.clone(),
                n.npc_type,
            );
            if desc.chars().count() > 1 {
                self.write(
                    ui,
                    &crate::usuarios::chat_over_head(&desc, ci, crate::usuarios::VB_WHITE),
                );
            } else if temp == self.centinela_npc_index {
                self.centinela_send_clave(ui)?;
            } else if amo > 0 {
                let amo_name = self.user(amo as i32)?.name.clone();
                self.write_console_msg(
                    1,
                    ui,
                    &format!("{estatus}{name} es mascota de {amo_name}"),
                    font::INFO,
                );
            } else {
                self.write_console_msg(1, ui, &format!("{estatus}{name}."), font::INFO);
                if me_priv & (player_type::DIOS | player_type::ADMIN) != 0 {
                    self.write_console_msg(
                        1,
                        ui,
                        &format!("Le pegó primero: {first}."),
                        font::INFO,
                    );
                }
            }
            found_something = true;
            let f = &mut self.users[ui as usize].flags;
            f.target_npc_tipo = tipo;
            f.target_npc = temp;
            f.target_user = 0;
            f.target_obj = 0;
        }

        if found_char == 0 {
            let f = &mut self.users[ui as usize].flags;
            f.target_npc = 0;
            f.target_npc_tipo = npc_type::COMUN as i32;
            f.target_user = 0;
        }
        if !found_something {
            self.limpiar_target(ui);
        }
        Ok(())
    }
}

#[cfg(test)]
mod look_tests {
    use super::*;

    #[test]
    fn estatus() {
        // GameLogic.bas:822 — Supervivencia 0..10: "(Dudoso) "
        assert_eq!(estatus_npc(5, 1, 100), "(Dudoso) ");
        // GameLogic.bas:825 — 11..20: MinHP < MaxHP / 2
        assert_eq!(estatus_npc(15, 49, 100), "(Herido) ");
        assert_eq!(estatus_npc(15, 50, 100), "(Sano) ");
        // GameLogic.bas:856 — 41..59: 100% → Intacto
        assert_eq!(estatus_npc(59, 100, 100), "(Intacto) ");
        assert_eq!(estatus_npc(45, 4, 100), "(Agonizando) ");
        // GameLogic.bas:870 — >= 60 muestra los números
        assert_eq!(estatus_npc(60, 7, 30), "(7/30) ");
        assert!(!mostrar_cantidad(ao_data::consts::obj_type::OT_PUERTAS));
    }
}

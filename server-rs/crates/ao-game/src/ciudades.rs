//! Ciudades de hogar elegidas con `/HOGAR` (D-074) y ciudades por facción (D-075). No existen
//! en el VB6: ver MIGRATION_LOG.

use crate::inv::distancia;
use crate::send::font;
use crate::usuarios::{chat_over_head, VB_WHITE};
use crate::world::World;
use ao_data::ciudades::{ciudad_de_mapa, normalizar, CiudadMapa, Faccion};
use ao_data::consts::{npc_type, trigger};
use ao_data::maps::WorldPos;
use std::collections::VecDeque;
use vb6compat::VbResult;

/// D-380: casilla donde se puede caer con la runa: transitable, en tierra, sin salida y sin
/// trigger de posición inválida.
fn transitable(t: &ao_data::maps::MapBlock, agua: bool) -> bool {
    t.blocked != 1 && !agua && t.tile_exit.map == 0 && t.trigger != trigger::POSINVALIDA as i32
}

/// D-380: casilla al aire libre: ni techada (`Trigger` 1 o >= 20, las casas de CoverAO) ni de
/// pelea o antipiquete.
fn al_aire_libre(trig: i32) -> bool {
    !(trig == trigger::BAJOTECHO as i32
        || trig >= 20
        || trig == trigger::ANTIPIQUETE as i32
        || trig == trigger::ZONAPELEA as i32)
}

/// Distancia máxima al sacerdote para `/HOGAR`: la misma que usa el sacerdote para resucitar y
/// curar (`HandleResucitate`/`HandleHeal`, Protocol.bas:4949/4986).
pub const DISTANCIA_SACERDOTE: i32 = 10;

impl World {
    /// D-380 (`[compat] runa_centro_ciudad`): a dónde lleva la runa en la ciudad de `punto` (el
    /// de Ciudades.Dat). El objetivo es `CentroX`/`CentroY` de esa ciudad o, si no los tiene,
    /// (50, 50). Se recorren caminando las casillas unidas al punto de la ciudad (así nunca se
    /// cae del otro lado de una muralla, en una isla o adentro de una casa cerrada) y se elige
    /// la libre (sin usuario ni NPC) al aire libre más cercana al objetivo; con la del medio
    /// ocupada, la siguiente: los que llegan juntos quedan uno al lado del otro. Si no hay
    /// ninguna, el punto de la ciudad.
    pub fn centro_de_ciudad(&self, punto: WorldPos) -> VbResult<WorldPos> {
        let map = punto.map;
        if !self.in_map_bounds(map, punto.x, punto.y) {
            return Ok(punto);
        }
        let (ox, oy) = self
            .data
            .ciudades
            .iter()
            .find(|c| c.map == map && c.x == punto.x && c.y == punto.y)
            .or_else(|| self.data.ciudades.iter().find(|c| c.map == map))
            .and_then(|c| c.centro)
            .unwrap_or((50, 50));
        let idx = |x: i16, y: i16| ((y - 1) as usize) * 100 + (x - 1) as usize;
        let mut visto = vec![false; 100 * 100];
        let mut cola = VecDeque::new();
        // Si el punto de la ciudad no es transitable (p. ej. sobre una salida), se arranca de los
        // vecinos que sí lo son.
        let mut semillas = vec![(punto.x, punto.y)];
        semillas.extend(
            [(1, 0), (-1, 0), (0, 1), (0, -1)].map(|(dx, dy)| (punto.x + dx, punto.y + dy)),
        );
        for (x, y) in semillas {
            if (1..=100).contains(&x) && (1..=100).contains(&y) && !visto[idx(x, y)] {
                let t = self.tile(map, x, y)?;
                if transitable(t, self.hay_agua(map, x, y)) {
                    visto[idx(x, y)] = true;
                    cola.push_back((x, y));
                }
            }
        }
        let mut mejor: Option<(i32, i16, i16)> = None;
        while let Some((x, y)) = cola.pop_front() {
            let t = self.tile(map, x, y)?;
            if transitable(t, self.hay_agua(map, x, y))
                && t.user_index == 0
                && t.npc_index == 0
                && al_aire_libre(t.trigger)
            {
                let d = (x as i32 - ox as i32).pow(2) + (y as i32 - oy as i32).pow(2);
                if mejor.map_or(true, |m| (d, y, x) < m) {
                    mejor = Some((d, y, x));
                }
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x + dx, y + dy);
                if (1..=100).contains(&nx) && (1..=100).contains(&ny) && !visto[idx(nx, ny)] {
                    visto[idx(nx, ny)] = true;
                    let t = self.tile(map, nx, ny)?;
                    // Una puerta cerrada (bloquea su casilla y la de la izquierda) se abre: se
                    // pasa por ella, pero no se cae ahí (no es transitable).
                    if transitable(t, self.hay_agua(map, nx, ny)) || self.es_puerta(map, nx, ny)? {
                        cola.push_back((nx, ny));
                    }
                }
            }
        }
        Ok(mejor.map_or(punto, |(_, y, x)| WorldPos { map, x, y }))
    }

    /// D-380: casilla de una puerta (`ObjType` 6) o la de su izquierda, que la puerta cerrada
    /// también bloquea.
    fn es_puerta(&self, map: i16, x: i16, y: i16) -> VbResult<bool> {
        for px in [x, x + 1] {
            if (1..=100).contains(&px) {
                let o = self.tile(map, px, y)?.obj_info.obj_index;
                if o > 0
                    && self
                        .data
                        .objs
                        .get(o as i32)
                        .is_ok_and(|d| d.obj_type == ao_data::consts::obj_type::OT_PUERTAS)
                {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// Bando del usuario, como lo muestra `LookatTile` (GameLogic.bas:756-800): la Armada es de
    /// la Sagrada Orden aunque tenga `Ciudadano = 0`, las Fuerzas del Caos son del Caos aunque
    /// tengan `Renegado = 0` y la Milicia es republicana aunque tenga `Republicano = 0`.
    pub fn bando(&self, ui: i16) -> Option<Faccion> {
        let f = &self.users[ui as usize].faccion;
        if f.armada_real == 1 {
            Some(Faccion::Real)
        } else if f.fuerzas_caos == 1 {
            Some(Faccion::Caos)
        } else if f.milicia == 1 {
            Some(Faccion::Milicia)
        } else if f.ciudadano != 0 {
            Some(Faccion::Real)
        } else if f.renegado != 0 {
            Some(Faccion::Caos)
        } else if f.republicano != 0 {
            Some(Faccion::Milicia)
        } else {
            None
        }
    }

    /// Entrada de la tabla de facciones del mapa, si la opción está activa.
    pub fn ciudad_faccion(&self, map: i16) -> Option<&CiudadMapa> {
        if !self.opts.ciudades_faccion {
            return None;
        }
        self.data.ciudades_faccion.get(&map)
    }

    /// `true` si el usuario no puede ser atacado por otros jugadores donde está: en una ciudad
    /// segura de su facción o en una ciudad neutral (D-075).
    pub fn protegido_en_ciudad(&self, ui: i16) -> bool {
        let map = self.users[ui as usize].pos.map;
        match self.ciudad_faccion(map) {
            Some(c) if c.segura => {
                c.faccion == Faccion::Neutral || self.bando(ui) == Some(c.faccion)
            }
            _ => false,
        }
    }

    /// Facción de un guardia (`NpcType` 2 o 8): la de la ciudad donde está. `None` si el mapa
    /// no tiene facción (o es neutral): el guardia se comporta como en el VB6.
    pub fn faccion_guardia(&self, ni: i16) -> Option<Faccion> {
        let n = &self.npcs[ni as usize];
        if n.npc_type != npc_type::GUARDIA_REAL as i32
            && n.npc_type != npc_type::GUARDIAS_CAOS as i32
        {
            return None;
        }
        self.ciudad_faccion(n.pos.map)
            .map(|c| c.faccion)
            .filter(|f| *f != Faccion::Neutral)
    }

    /// D-093: código de color del nombre de un NPC: 12 Sagrada Orden, 13 Caos, 14 Milicia
    /// (los de `UserTypeColor` + 10, para que el cliente distinga NPC de usuarios; el cliente
    /// viejo no los conoce y los deja en blanco, con sonido de pasos como a los NPC); 0 = blanco. Los guardias, por la facción de su ciudad (o la
    /// propia si el mapa no tiene); los NPC no hostiles de una ciudad por facción, por la de la
    /// ciudad. Las criaturas y los NPC de ciudades neutrales quedan en blanco.
    pub fn color_npc(&self, ni: i16, map: i16) -> u8 {
        if !self.opts.colores_npc {
            return 0;
        }
        let n = &self.npcs[ni as usize];
        let de_ciudad = self.ciudad_faccion(map).map(|c| c.faccion);
        let f = if n.npc_type == npc_type::GUARDIA_REAL as i32 {
            de_ciudad
                .filter(|f| *f != Faccion::Neutral)
                .or(Some(Faccion::Real))
        } else if n.npc_type == npc_type::GUARDIAS_CAOS as i32 {
            de_ciudad
                .filter(|f| *f != Faccion::Neutral)
                .or(Some(Faccion::Caos))
        } else if n.hostile == 0 {
            de_ciudad
        } else {
            None
        };
        match f {
            Some(Faccion::Real) => 12,
            Some(Faccion::Caos) => 13,
            Some(Faccion::Milicia) => 14,
            _ => 0,
        }
    }

    /// ¿El guardia `ni` tiene que atacar (o perseguir) al usuario `ui`? Con facción de ciudad,
    /// a los de las otras dos facciones (D-075). Si no, como el VB6: el guardia real a los
    /// renegados (`esRene`) y el del caos a los que no lo son.
    pub fn guardia_enemigo(&self, ni: i16, ui: i16, del_caos: bool) -> bool {
        match self.faccion_guardia(ni) {
            Some(f) => self.bando(ui).is_some_and(|b| b != f),
            None => self.criminal(ui) != del_caos,
        }
    }

    /// D-088: ¿el usuario es enemigo de la ciudad del mapa `map`? Misma tabla que los guardias
    /// (`guardia_enemigo`): en una ciudad de la Sagrada Orden lo son los renegados y los
    /// republicanos, en una de la Milicia los renegados y los ciudadanos, en una del Caos los
    /// ciudadanos y los republicanos. Las neutrales y los mapas sin facción no tienen enemigos.
    pub fn enemigo_de_ciudad(&self, ui: i16, map: i16) -> Option<String> {
        let c = self.ciudad_faccion(map)?;
        if c.faccion == Faccion::Neutral {
            return None;
        }
        let b = self.bando(ui)?;
        (b != c.faccion).then(|| {
            if c.ciudad.is_empty() {
                "esta ciudad".to_string()
            } else {
                c.ciudad.clone()
            }
        })
    }

    /// D-088 (`[compat] sacerdotes_faccion`): si el sacerdote del mapa `map` no atiende al
    /// usuario por ser enemigo de su ciudad, se lo dice y devuelve `true`.
    pub fn sacerdote_rechaza(&mut self, ui: i16, map: i16) -> bool {
        if !self.opts.sacerdotes_faccion {
            return false;
        }
        let Some(ciudad) = self.enemigo_de_ciudad(ui, map) else {
            return false;
        };
        self.write_console_msg(
            1,
            ui,
            &format!("El sacerdote no atiende a los enemigos de {ciudad}."),
            font::INFO,
        );
        true
    }

    /// D-463 (`[compat] comerciantes_faccion`): si el NPC `ni` (comerciante o veterinaria) no
    /// atiende al usuario por ser enemigo de su ciudad, se lo dice y devuelve `true`. Los
    /// piratas atienden a todos (si no, un enemigo quedaría encerrado en la isla): los limita
    /// [`Self::pasaje_a_ciudad_enemiga`].
    pub fn npc_rechaza_enemigo(&mut self, ui: i16, ni: i16) -> bool {
        let n = &self.npcs[ni as usize];
        if !self.opts.comerciantes_faccion || n.npc_type == crate::inv::NPC_TRANSPORTADOR {
            return false;
        }
        let (map, ci) = (n.pos.map, n.ch.char_index);
        let Some(ciudad) = self.enemigo_de_ciudad(ui, map) else {
            return false;
        };
        let p = chat_over_head(&format!("No atiendo a los enemigos de {ciudad}."), ci, VB_WHITE);
        self.write(ui, &p);
        true
    }

    /// D-463 (`[compat] pasajes_faccion`): si el pasaje lleva a una ciudad enemiga del usuario,
    /// se lo dice y devuelve `true`.
    pub fn pasaje_a_ciudad_enemiga(&mut self, ui: i16, hasta_map: i32) -> bool {
        if !self.opts.pasajes_faccion {
            return false;
        }
        let Some(ciudad) = i16::try_from(hasta_map)
            .ok()
            .and_then(|m| self.enemigo_de_ciudad(ui, m))
        else {
            return false;
        };
        self.write_console_msg(
            1,
            ui,
            &format!("No llevamos a los enemigos de {ciudad}: sólo puedes viajar a ciudades de tu facción o neutrales."),
            font::INFO,
        );
        true
    }

    /// D-089: ciudad de hogar por defecto de la facción del usuario (índice de `Ciudades.Dat`,
    /// desde 1): renegado → Rinkel, Sagrada Orden (ciudadano o Armada) → Nix, Milicia
    /// (republicano o miliciano) → Illiandor, Caos → Orac. Ojo: `bando` pone a los renegados y
    /// a las Fuerzas del Caos en el mismo bando; acá se separan.
    pub fn hogar_de_faccion(&self, ui: i16) -> Option<usize> {
        let f = &self.users[ui as usize].faccion;
        let nombre = if f.fuerzas_caos == 1 {
            "Orac"
        } else {
            match self.bando(ui)? {
                Faccion::Real => "Nix",
                Faccion::Milicia => "Illiandor",
                Faccion::Caos => "Rinkel",
                Faccion::Neutral => return None,
            }
        };
        let n = normalizar(nombre);
        self.data
            .ciudades
            .iter()
            .position(|c| normalizar(&c.nombre) == n)
            .map(|i| i + 1)
    }

    /// D-089: `Hogar` del usuario si sirve para su facción; si no (fuera de `Ciudades.Dat` o una
    /// ciudad de una facción enemiga), la ciudad por defecto de su facción.
    pub fn hogar_valido(&self, ui: i16) -> Option<usize> {
        let h = self.users[ui as usize].hogar;
        let actual = (h >= 1)
            .then(|| self.data.ciudades.get(h as usize - 1))
            .flatten();
        if !self.opts.hogar_por_faccion || !self.opts.ciudades_faccion {
            return actual.map(|_| h as usize);
        }
        match actual {
            Some(c) if self.enemigo_de_ciudad(ui, c.map).is_none() => Some(h as usize),
            _ => self
                .hogar_de_faccion(ui)
                .or_else(|| actual.map(|_| h as usize)),
        }
    }

    /// Zona segura para usar la runa vivo. El VB6 sólo mira `MapInfo.Pk` (InvUsuario.bas:801);
    /// con ciudades por facción también cuentan las baldosas de zona segura (trigger 4) y las
    /// ciudades donde el usuario está protegido (D-075).
    /// D-425: anota que el usuario dio o recibió un golpe o hechizo hostil ahora.
    pub fn marcar_combate(&mut self, ui: i16) {
        if ui <= 0 || ui as usize >= self.users.len() {
            return;
        }
        let t = self.get_tick_count();
        self.users[ui as usize].flags.ultimo_combate = Some(t);
    }

    /// D-425: milisegundos que faltan para que pasen 10 s desde el último combate (0 si ya
    /// pasaron o nunca peleó).
    pub fn espera_combate_runa(&self, ui: i16) -> u32 {
        const ESPERA_MS: u32 = 10_000;
        match self.users[ui as usize].flags.ultimo_combate {
            Some(t) => ESPERA_MS.saturating_sub(self.get_tick_count().wrapping_sub(t)),
            None => 0,
        }
    }

    /// D-437: zona segura *para el propio usuario*, para salir sin espera: mapa no pk, zona
    /// segura del mapa, ciudad segura para su facción (o neutral), o el staff en una ciudad
    /// segura. A diferencia de la runa (D-425), una ciudad enemiga no cuenta.
    pub fn en_zona_segura_salir(&self, ui: i16) -> bool {
        let p = self.users[ui as usize].pos;
        let Ok(mi) = self.map_info(p.map) else { return false };
        if !mi.pk {
            return true;
        }
        let zona = self.tile(p.map, p.x, p.y).map(|t| t.trigger == trigger::ZONASEGURA as i32).unwrap_or(false);
        if zona {
            return true;
        }
        if !self.opts.ciudades_faccion {
            return false;
        }
        self.protegido_en_ciudad(ui) || (self.es_gm(ui) && self.ciudad_faccion(p.map).is_some_and(|c| c.segura))
    }

    pub fn en_zona_segura_runa(&self, ui: i16) -> VbResult<bool> {
        let p = self.users[ui as usize].pos;
        // D-425: en cualquier ciudad, sea de la facción que sea (el combate se mira aparte).
        if self.opts.runa_cualquier_ciudad
            && self.ciudad_faccion(p.map).is_some_and(|c| !c.ciudad.is_empty())
        {
            return Ok(true);
        }
        if !self.map_info(p.map)?.pk {
            return Ok(true);
        }
        if !self.opts.ciudades_faccion {
            return Ok(false);
        }
        // D-414: el staff no tiene facción propia (`bando` = None) y solo contaba como protegido
        // en las ciudades neutrales; para él vale cualquier ciudad segura.
        let staff_en_ciudad = self.es_gm(ui)
            && self.ciudad_faccion(p.map).is_some_and(|c| c.segura);
        Ok(
            self.tile(p.map, p.x, p.y)?.trigger == trigger::ZONASEGURA as i32
                || self.protegido_en_ciudad(ui)
                || staff_en_ciudad,
        )
    }

    /// Mensaje de la runa usada fuera de zona segura. Con ciudades por facción dice dónde sí
    /// se puede usar (las ciudades seguras para su bando y las neutrales), porque el texto del
    /// VB6 ("debes estar en Zona Segura") no lo explica y casi ningún mapa es zona segura.
    pub fn mensaje_runa_sin_zona_segura(&self, ui: i16) -> String {
        if !self.opts.ciudades_faccion {
            return "Para poder utilizar este objeto debes estar en Zona Segura...!".to_string();
        }
        if self.opts.runa_cualquier_ciudad {
            return "La runa solo se puede usar dentro de una ciudad. Estando muerto funciona desde cualquier lugar.".to_string();
        }
        let bando = self.bando(ui);
        let mut propias: Vec<String> = Vec::new();
        let mut neutrales: Vec<String> = Vec::new();
        for c in self.data.ciudades_faccion.values() {
            if !c.segura || c.ciudad.is_empty() {
                continue;
            }
            let lista = if c.faccion == Faccion::Neutral {
                &mut neutrales
            } else if bando == Some(c.faccion) {
                &mut propias
            } else {
                continue;
            };
            if !lista.contains(&c.ciudad) {
                lista.push(c.ciudad.clone());
            }
        }
        propias.sort();
        neutrales.sort();
        let mut s = String::from(
            "La runa solo se puede usar dentro de una ciudad segura para vos",
        );
        if !propias.is_empty() {
            s.push_str(&format!(" (de tu facción: {})", propias.join(", ")));
        }
        if !neutrales.is_empty() {
            s.push_str(&format!(" o en una neutral ({})", neutrales.join(", ")));
        }
        s.push_str(". Estando muerto funciona desde cualquier lugar.");
        s
    }

    /// Índice (el valor de `Hogar`, desde 1) de la ciudad de hogar a la que pertenece `map`.
    pub fn indice_ciudad_de_mapa(&self, map: i16) -> Option<usize> {
        ciudad_de_mapa(&self.data.ciudades, &self.data.ciudades_faccion, map)
    }

    /// Nombre para mostrar de la ciudad de hogar `idx`: el de la tabla de facciones (con
    /// tildes) si alguna entrada la nombra, si no el de la sección de Ciudades.Dat.
    pub fn nombre_ciudad(&self, idx: usize) -> String {
        let Some(c) = self.data.ciudades.get(idx.wrapping_sub(1)) else {
            return String::new();
        };
        let n = normalizar(&c.nombre);
        self.data
            .ciudades_faccion
            .values()
            .find(|e| normalizar(&e.ciudad) == n)
            .map(|e| e.ciudad.clone())
            .unwrap_or_else(|| c.nombre.clone())
    }

    /// `true` si `map` es de la misma ciudad que el punto `ciudad` (mismo mapa o misma `Ciudad=`
    /// en la tabla de facciones).
    pub fn mapa_de_la_ciudad(&self, ciudad: WorldPos, map: i16) -> bool {
        if map == ciudad.map {
            return true;
        }
        let t = &self.data.ciudades_faccion;
        match (t.get(&ciudad.map), t.get(&map)) {
            (Some(a), Some(b)) => {
                !a.ciudad.is_empty() && normalizar(&a.ciudad) == normalizar(&b.ciudad)
            }
            _ => false,
        }
    }

    /// ¿El último NPC cliqueado es un sacerdote activo a [`DISTANCIA_SACERDOTE`] o menos? (La
    /// condición de `/HOGAR` para elegir hogar, D-074.)
    pub fn sacerdote_seleccionado(&self, ui: i16) -> bool {
        let u = &self.users[ui as usize];
        let tn = u.flags.target_npc;
        (tn > 0)
            .then(|| self.npcs.get(tn as usize))
            .flatten()
            .filter(|n| n.flags.npc_active && n.npc_type == npc_type::REVIVIDOR as i32)
            .is_some_and(|n| distancia(u.pos, n.pos) <= DISTANCIA_SACERDOTE)
    }

    /// `/HOGAR` con `[compat] hogar_sacerdote` (D-074): con un sacerdote seleccionado (el
    /// último NPC cliqueado, `flags.TargetNPC`) a 10 baldosas o menos, la ciudad de ese
    /// sacerdote pasa a ser el hogar. Vivo o muerto.
    pub fn elegir_hogar(&mut self, ui: i16) -> VbResult<()> {
        const CLIC: &str = "Primero hacé clic en un sacerdote.";
        let tn = self.users[ui as usize].flags.target_npc;
        let sacerdote = (tn > 0)
            .then(|| self.npcs.get(tn as usize))
            .flatten()
            .filter(|n| n.flags.npc_active && n.npc_type == npc_type::REVIVIDOR as i32)
            .map(|n| n.pos);
        let Some(npos) = sacerdote else {
            self.write_console_msg(1, ui, CLIC, font::INFO);
            return Ok(());
        };
        if distancia(self.users[ui as usize].pos, npos) > DISTANCIA_SACERDOTE {
            self.write_console_msg(1, ui, CLIC, font::INFO);
            return Ok(());
        }
        if self.sacerdote_rechaza(ui, npos.map) {
            return Ok(());
        }
        let Some(idx) = self.indice_ciudad_de_mapa(npos.map) else {
            self.write_console_msg(
                1,
                ui,
                "Este sacerdote no pertenece a ninguna ciudad.",
                font::INFO,
            );
            return Ok(());
        };
        self.users[ui as usize].hogar = idx as i32;
        let nombre = self.nombre_ciudad(idx);
        self.write_console_msg(1, ui, &format!("Tu nuevo hogar es {nombre}."), font::INFO);
        Ok(())
    }
}

//! Port de `Acciones.bas` (doble click sobre el mapa) y de `HandleForumPost`.
//!
//! Todas las rutinas del original usan `On Error Resume Next`. Se replica el efecto real
//! donde importa (ver R-048); un tile fuera del mapa se trata como vacío.

use crate::ai_npc::distance;
use crate::consts::RANGO_VISION_X;
use crate::consts::RANGO_VISION_Y;
use crate::inv::{distancia, Obj};
use crate::send::{font, SendTarget};
use crate::usuarios::{chat_over_head, VB_WHITE};
use crate::world::World;
use ao_data::consts::{npc_type, obj_type as ot, skill, trigger};
use ao_data::maps::WorldPos;
use ao_protocol::ServerPacket;
use vb6compat::{VbError, VbResult};

/// `FOGATA` (Declares.bas:293).
pub const FOGATA: i16 = 63;
/// `MAX_MENSAJES_FORO` (Declares.bas:241).
pub const MAX_MENSAJES_FORO: i16 = 35;
/// `SND_PUERTA`.
const SND_PUERTA: u8 = crate::consts::snd::PUERTA;

/// Lee los campos de un archivo como `Input #` de VB6: separados por coma o fin de línea,
/// con comillas opcionales y espacios iniciales/finales recortados.
pub fn input_fields(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    let n = chars.len();
    while i < n {
        while i < n && (chars[i] == ' ' || chars[i] == '\t') {
            i += 1;
        }
        let mut campo = String::new();
        if i < n && chars[i] == '"' {
            i += 1;
            while i < n && chars[i] != '"' {
                campo.push(chars[i]);
                i += 1;
            }
            i += 1; // comilla de cierre
            while i < n && chars[i] != ',' && chars[i] != '\r' && chars[i] != '\n' {
                i += 1;
            }
        } else {
            while i < n && chars[i] != ',' && chars[i] != '\r' && chars[i] != '\n' {
                campo.push(chars[i]);
                i += 1;
            }
            let t = campo.trim_end_matches([' ', '\t']).len();
            campo.truncate(t);
        }
        out.push(campo);
        if i < n && chars[i] == ',' {
            i += 1;
        } else {
            if i < n && chars[i] == '\r' {
                i += 1;
            }
            if i < n && chars[i] == '\n' {
                i += 1;
            }
        }
    }
    out
}

/// `NpcType` de la Veterinaria en `NPCs.dat` (tabla de Imperium, Declares.bas:322-335).
pub const NPC_VETERINARIA: i32 = 11;

impl World {
    fn obj_en(&self, map: i16, x: i16, y: i16) -> i16 {
        self.tile(map, x, y)
            .map(|t| t.obj_info.obj_index)
            .unwrap_or(0)
    }

    /// `Accion` (Acciones.bas:44).
    pub fn accion(&mut self, ui: i16, map: i16, x: i16, y: i16) -> VbResult<()> {
        let pos = self.users[ui as usize].pos;
        if (pos.y - y).abs() > RANGO_VISION_Y || (pos.x - x).abs() > RANGO_VISION_X {
            return Ok(());
        }
        if !self.in_map_bounds(map, x, y) {
            return Ok(());
        }
        let mut ni = self.tile(map, x, y)?.npc_index;
        // D-078: el sprite del NPC ocupa también la baldosa de arriba; como `LookatTile`
        // (GameLogic.bas:706).
        if ni <= 0 && self.opts.corregir_resucitar && self.in_map_bounds(map, x, y + 1) {
            let abajo = self.tile(map, x, y + 1)?.npc_index;
            if abajo > 0 {
                ni = abajo;
            }
        }
        if ni > 0 {
            self.users[ui as usize].flags.target_npc = ni;
            // D-350: click derecho sobre una criatura manda al familiar a atacarla.
            if self.familiar_mandar_atacar(ui, ni) {
                return Ok(());
            }
            if self.en_battle() && self.battle_accion_npc(ui, ni)? {
                return Ok(());
            }
            return self.accion_npc(ui, ni);
        }
        // D-485: en el battle no se abren puertas ni se usan pozos, foros o buzones.
        if self.en_battle() {
            return Ok(());
        }
        let candidatos = [
            (x, y, true),
            (x + 1, y, false),
            (x + 1, y + 1, false),
            (x, y + 1, false),
        ];
        for (cx, cy, todo) in candidatos {
            let oi = self.obj_en(map, cx, cy);
            if oi <= 0 {
                continue;
            }
            self.users[ui as usize].flags.target_obj = oi;
            let tipo = self.obj(oi)?.obj_type;
            match tipo {
                ot::OT_PUERTAS => self.accion_para_puerta(map, cx, cy, ui),
                ot::OT_CARTELES if todo => self.accion_para_cartel(map, cx, cy, ui),
                ot::OT_FOROS if todo => self.accion_para_foro(map, cx, cy, ui),
                ot::OT_CORREO if todo => self.accion_para_correo(map, cx, cy, ui),
                ot::OT_POZOS if todo && self.opts.pozos => self.accion_para_pozo(map, cx, cy, ui)?,
                ot::OT_LENA
                    if todo
                        && oi == crate::trabajo::FOGATA_APAG
                        && self.users[ui as usize].flags.muerto == 0 =>
                {
                    self.accion_para_ramita(map, cx, cy, ui);
                }
                _ => {}
            }
            break;
        }
        Ok(())
    }

    pub fn accion_npc(&mut self, ui: i16, ni: i16) -> VbResult<()> {
        // D-192: hablar con el NPC de un objetivo de misión (cualquier tipo de NPC).
        let hablo = self.quest_hablar(ui, ni);
        let n = self.npc(ni as i32)?;
        let (comercia, tipo, npos, nfac, ci) = (
            n.comercia,
            n.npc_type,
            n.pos,
            n.flags.faccion,
            n.ch.char_index,
        );
        let upos = self.users[ui as usize].pos;
        if comercia == 1 {
            if self.users[ui as usize].flags.muerto == 1 {
                self.write_console_msg(1, ui, "¡¡Estas muerto!!", font::INFO);
                return Ok(());
            }
            if self.users[ui as usize].flags.comerciando {
                return Ok(());
            }
            if distancia(npos, upos) > 3 {
                self.write_console_msg(1, ui, "Estas demasiado lejos del vendedor.", font::INFO);
                return Ok(());
            }
            if self.npc_rechaza_enemigo(ui, ni) {
                return Ok(());
            }
            self.iniciar_comercio_npc(ui)?;
        } else if tipo == npc_type::BANQUERO as i32 {
            if self.users[ui as usize].flags.muerto == 1 {
                self.write_console_msg(1, ui, "Estas muerto", font::INFO);
                return Ok(());
            }
            if self.users[ui as usize].flags.comerciando {
                return Ok(());
            }
            if distancia(npos, upos) > 3 {
                self.write_console_msg(1, ui, "Estas demasiado lejos del vendedor.", font::INFO);
                return Ok(());
            }
            self.iniciar_deposito(ui);
        } else if (tipo == npc_type::REVIVIDOR as i32
            || tipo == npc_type::RESUCITADOR_NEWBIE as i32)
            // D-141: un NPC hostil no hace de sacerdote.
            && !(self.opts.sacerdotes_no_hostiles && self.npcs[ni as usize].hostile != 0)
        {
            if distancia(upos, npos) > 10 {
                self.write_console_msg(
                    1,
                    ui,
                    "El sacerdote no puede curarte debido a que estas demasiado lejos.",
                    font::INFO,
                );
                return Ok(());
            }
            // D-088: el sacerdote de una ciudad de facción no atiende a sus enemigos.
            if self.sacerdote_rechaza(ui, npos.map) {
                return Ok(());
            }
            let rev = tipo == npc_type::REVIVIDOR as i32;
            if self.users[ui as usize].flags.muerto == 1 && (rev || self.es_newbie(ui)) {
                if self.opts.corregir_resucitar && !self.users[ui as usize].flags.resucitando {
                    self.users[ui as usize].flags.resucitar_completo = true;
                    self.write_console_msg(1, ui, "El sacerdote te está resucitando...", font::INFO);
                }
                self.revivir_usuario(ui);
            }
            if self.opts.sacerdote_con_espera {
                if self.users[ui as usize].flags.muerto == 0 && (rev || self.es_newbie(ui)) {
                    self.sacerdote_cura(ui);
                }
            } else if rev || self.es_newbie(ui) {
                let st = &mut self.users[ui as usize].stats;
                st.min_hp = st.max_hp;
                self.write_update_user_stats(ui)?;
            }
        } else if tipo == crate::subastas::NPC_SUBASTADOR && self.opts.casa_subastas && self.opts.subastas {
            // D-445: el Subastador abre la casa de subastas del cliente nuevo.
            if distancia(upos, npos) > 3 {
                self.write_console_msg(1, ui, "Estás demasiado lejos del Subastador.", font::INFO);
                return Ok(());
            }
            self.casa_abrir(ui);
        } else if tipo == crate::compras::NPC_PROVEEDOR {
            self.proveedor_hablar(ui);
        } else if tipo == crate::premium::NPC_TIENDA {
            self.tienda_hablar_vendedor(ui, ni);
        } else if tipo == crate::clanes_mundo::NPC_MAESTRE_CLANES && self.opts.clanes_con_roles {
            self.clan_hablar_maestre(ui, ni)?;
        } else if tipo == NPC_VETERINARIA && (self.opts.veterinaria_cura || self.opts.familiares) {
            if distancia(upos, npos) > 3 {
                self.write_console_msg(1, ui, "Estas lejos.", font::INFO);
                return Ok(());
            }
            if self.users[ui as usize].flags.muerto == 1 {
                self.write_console_msg(1, ui, "¡¡Estas muerto!!", font::INFO);
                return Ok(());
            }
            if self.npc_rechaza_enemigo(ui, ni) {
                return Ok(());
            }
            // D-350: primero el familiar; las mascotas comunes, si hay.
            let familiar = self.familiar_veterinaria(ui, ci);
            if self.opts.veterinaria_cura && (!familiar || self.users[ui as usize].nro_mascotas > 0) {
                self.veterinaria(ui, ci);
            }
        } else if (tipo == crate::quests::NPC_PRESENTADOR_QUEST || tipo == crate::quests::NPC_OBJETIVO_QUEST)
            && self.opts.quests
        {
            // D-191: los presentadores de misiones (y los objetivos de misión que además las
            // dan o las cobran) abren la ventana de misiones del cliente nuevo.
            if !(hablo && tipo == crate::quests::NPC_OBJETIVO_QUEST) {
                return self.accion_presentador_quest(ui, ni);
            }
        } else if tipo == 18 {
            if distancia(upos, npos) > 3 {
                self.write_console_msg(1, ui, "Estas lejos.", font::INFO);
                return Ok(());
            }
            if self.opts.alineacion {
                // D-094: perdón de V0.9 en vez del chequeo roto del VB6 (R-048).
                return self.convertidor(ui, ci, nfac);
            }
            if nfac == 1 {
                // R-048: el original mira `UserList(tempIndex)` (¡el índice del NPC!). Con
                // `Resume Next`, si ese índice no es un usuario válido el `If` da error y se
                // ejecuta su cuerpo.
                let mato = match self.user(ni as i32) {
                    Ok(u) => u.faccion.armada_matados > 0 || u.faccion.ciudadanos_matados > 0,
                    Err(_) => true,
                };
                if mato {
                    self.write(
                        ui,
                        &chat_over_head(
                            "Has asesinado ciudadanos del Imperio. Si realmente quieres regresar, una parte de tu alma sera necesaria. Tu experiencia para subir al siguiente nivel sera aumentada en 0.7%, escribiendo /PERDON",
                            ci,
                            VB_WHITE,
                        ),
                    );
                    return Ok(());
                }
                if let Ok(u) = self.user_mut(ni as i32) {
                    u.faccion.rango = 0;
                }
                let f = &mut self.users[ui as usize].faccion;
                f.renegado = 0;
                f.ciudadano = 1;
                f.republicano = 0;
                self.send_char_status(ui);
            } else if nfac == 2 {
                let f = &self.users[ui as usize].faccion;
                if f.milicianos_matados > 0 || f.republicanos_matados > 0 {
                    self.write(
                        ui,
                        &chat_over_head(
                            "Has asesinado ciudadanos de la Republica. Si realmente quieres regresar, una parte de tu alma sera necesaria. Tu experiencia para subir al siguiente nivel sera aumentada en 0.7%, escribiendo /PERDON",
                            ci,
                            VB_WHITE,
                        ),
                    );
                    return Ok(());
                }
                let f = &mut self.users[ui as usize].faccion;
                f.rango = 0;
                f.renegado = 0;
                f.ciudadano = 0;
                f.republicano = 1;
                self.send_char_status(ui);
            }
        }
        Ok(())
    }

    fn send_char_status(&mut self, ui: i16) {
        let ci = self.users[ui as usize].ch.char_index;
        let color = self.user_type_color(ui);
        self.send_data(
            SendTarget::ToPCArea,
            ui,
            &ServerPacket::CharStatus {
                char_index: ci,
                priv_: color as i16,
            },
        );
    }

    /// `AccionParaCorreo` (Acciones.bas:204).
    fn accion_para_correo(&mut self, map: i16, x: i16, y: i16, ui: i16) {
        let p = WorldPos { map, x, y };
        if distancia(p, self.users[ui as usize].pos) > 2 {
            self.write_console_msg(1, ui, "Estas demasiado lejos.", font::INFO);
            return;
        }
        if self.users[ui as usize].flags.muerto == 1 {
            self.write_console_msg(1, ui, "¡¡Estas muerto!!", font::INFO);
            return;
        }
        if self.opts.correo {
            // D-177: la bandeja del correo de V0.9.
            self.correo_abrir(ui, p);
            return;
        }
        self.write(ui, &ServerPacket::ShowCorreo);
    }

    fn foro_base(&self, oi: i16) -> Option<String> {
        let id = self.obj(oi).ok()?.foro_id.to_uppercase();
        Some(format!("foros\\{id}"))
    }

    /// `AccionParaForo` (Acciones.bas:225). Los foros se leen de la carpeta de guardado.
    fn accion_para_foro(&mut self, map: i16, x: i16, y: i16, ui: i16) {
        let p = WorldPos { map, x, y };
        if distancia(p, self.users[ui as usize].pos) > 2 {
            self.write_console_msg(1, ui, "Estas demasiado lejos.", font::INFO);
            return;
        }
        let oi = self.obj_en(map, x, y);
        if let Some(base) = self.foro_base(oi) {
            let f = self.paths.save(&format!("{base}.for"));
            if f.exists() {
                let num =
                    vb6compat::strings::val(&vb6compat::ini::get_var(&f, "INFO", "CantMSG")) as i32;
                for i in 1..=num {
                    let pf = self.paths.save(&format!("{base}{i}.for"));
                    // Resume Next: un post que no existe deja tit/men con lo anterior; acá
                    // simplemente se manda vacío.
                    let bytes = std::fs::read(&pf).unwrap_or_default();
                    let campos = input_fields(&vb6compat::encoding::decode_cp1252(&bytes));
                    let mut it = campos.into_iter();
                    let tit = it.next().unwrap_or_default();
                    let mut men = String::new();
                    for c in it {
                        men.push_str("\r\n");
                        men.push_str(&c);
                    }
                    self.write(
                        ui,
                        &ServerPacket::AddForumMsg {
                            title: tit,
                            message: men,
                        },
                    );
                }
            }
        }
        self.write(ui, &ServerPacket::ShowForumForm);
    }

    /// `HandleForumPost` (Protocol.bas:3271).
    pub fn handle_forum_post(&mut self, ui: i16, title: &str, msg: &str) -> VbResult<()> {
        let to = self.users[ui as usize].flags.target_obj;
        if to <= 0 {
            return Ok(());
        }
        let Some(base) = self.foro_base(to) else {
            return Err(VbError::SubscriptOutOfRange);
        };
        let file = self.paths.save(&format!("{base}.for"));
        let mut count: i32 = 0;
        if file.exists() {
            count =
                vb6compat::strings::val(&vb6compat::ini::get_var(&file, "INFO", "CantMSG")) as i32;
            if count > MAX_MENSAJES_FORO as i32 {
                for i in 1..=count {
                    std::fs::remove_file(self.paths.save(&format!("{base}{i}.for")))
                        .map_err(|_| VbError::FileNotFound)?;
                }
                std::fs::remove_file(&file).map_err(|_| VbError::FileNotFound)?;
                count = 0;
            }
        }
        let post = self.paths.save(&format!("{base}{}.for", count + 1));
        if let Some(dir) = post.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let mut data = vb6compat::encoding::encode_cp1252(title);
        data.extend_from_slice(b"\r\n");
        data.extend_from_slice(&vb6compat::encoding::encode_cp1252(msg));
        data.extend_from_slice(b"\r\n");
        std::fs::write(&post, data).map_err(|_| VbError::FileNotFound)?;
        vb6compat::ini::write_var(&file, "INFO", "CantMSG", Some(&(count + 1).to_string()))
            .map_err(|_| VbError::FileNotFound)?;
        Ok(())
    }

    /// `AccionParaPuerta` (Acciones.bas:267).
    fn accion_para_puerta(&mut self, map: i16, x: i16, y: i16, ui: i16) {
        let p = self.users[ui as usize].pos;
        if distance(p.x as f64, p.y as f64, x as f64, y as f64) > 2.0 {
            self.write_console_msg(1, ui, "Estas demasiado lejos.", font::INFO);
            return;
        }
        let oi = self.obj_en(map, x, y);
        let Ok(d) = self.obj(oi) else {
            return;
        };
        if d.llave != 0 {
            self.write_console_msg(1, ui, "La puerta esta cerrada con llave.", font::INFO);
            return;
        }
        let (nuevo, bloqueo) = if d.cerrada == 1 {
            (d.index_abierta, 0u8)
        } else {
            (d.index_cerrada, 1u8)
        };
        // D-452: en el VB6 la puerta se cerraba con alguien parado en ella y ese
        // personaje quedaba sobre una baldosa bloqueada, desde la que igual podía salir.
        if bloqueo == 1 && self.opts.puerta_no_cierra_ocupada {
            let ocupada = [(x, y), (x - 1, y)].iter().any(|&(bx, by)| {
                self.tile(map, bx, by).is_ok_and(|t| t.user_index > 0 || t.npc_index > 0)
            });
            if ocupada {
                self.write_console_msg(1, ui, "No podés cerrar la puerta: hay alguien en el medio.", font::INFO);
                return;
            }
        }
        if let Ok(t) = self.tile_mut(map, x, y) {
            t.obj_info.obj_index = nuevo;
        }
        if let Ok(grh) = self.obj(nuevo).map(|o| o.grh_index) {
            if let Ok(pk) = self.object_create_packet(grh, x, y, nuevo) {
                self.send_to_area_by_pos(map, x, y, &pk);
            }
        }
        for (bx, by) in [(x, y), (x - 1, y)] {
            if let Ok(t) = self.tile_mut(map, bx, by) {
                t.blocked = bloqueo;
            }
        }
        if bloqueo == 0 {
            self.bloquear(true, map, x, y, false);
            self.bloquear(true, map, x - 1, y, false);
        } else {
            self.bloquear(true, map, x - 1, y, true);
            self.bloquear(true, map, x, y, true);
        }
        self.play_wave_pc_area(ui, SND_PUERTA, x, y);
        self.users[ui as usize].flags.target_obj = self.obj_en(map, x, y);
    }

    /// D-461: `AccionParaPozos` de CoverAO V0.9 (Acciones.bas:438): el Pozo Mágico
    /// (`Subtipo=1`) llena el maná y el Pozo de Agua (`Subtipo=2`), la sed.
    fn accion_para_pozo(&mut self, map: i16, x: i16, y: i16, ui: i16) -> VbResult<()> {
        let oi = self.obj_en(map, x, y);
        let sub = self.obj(oi)?.sub_tipo;
        let pos = self.users[ui as usize].pos;
        if self.users[ui as usize].flags.muerto == 1 {
            self.write_console_msg(1, ui, "¡¡Estás muerto!!", font::INFO);
            return Ok(());
        }
        if distancia(WorldPos { map, x, y }, pos) > 3 {
            self.write_console_msg(1, ui, "Estás demasiado lejos.", font::INFO);
            return Ok(());
        }
        let st = &mut self.users[ui as usize].stats;
        let texto = match sub {
            1 if st.max_man <= 0 => "El agua del pozo tiene magia, pero no sabés usarla.",
            1 if st.min_man < st.max_man => {
                st.min_man = st.max_man;
                "Bebés del pozo mágico y recuperás todo el maná."
            }
            1 => "Ya tenés todo el maná.",
            2 if st.min_agu < st.max_agu => {
                st.min_agu = st.max_agu;
                self.users[ui as usize].flags.sed = 0;
                "Bebés del pozo y se te va la sed."
            }
            2 => "No tenés sed.",
            _ => return Ok(()),
        };
        if texto.starts_with("Bebés") {
            if sub == 1 {
                let v = self.users[ui as usize].stats.min_man;
                self.write(ui, &ServerPacket::UpdateMana { min_man: v });
            } else {
                self.write_update_hunger_and_thirst(ui)?;
            }
            self.play_wave_pc_area(ui, crate::consts::snd::BEBER, pos.x, pos.y);
        }
        self.write_console_msg(1, ui, texto, font::INFO);
        Ok(())
    }

    /// `AccionParaCartel` (Acciones.bas:321).
    fn accion_para_cartel(&mut self, map: i16, x: i16, y: i16, ui: i16) {
        let oi = self.obj_en(map, x, y);
        if let Ok(d) = self.obj(oi) {
            if d.obj_type == 8 && !d.texto.is_empty() {
                let p = ServerPacket::ShowSignal {
                    texto: d.texto.clone(),
                    grh_secundario: d.grh_secundario,
                };
                self.write(ui, &p);
            }
        }
    }

    /// `AccionParaRamita` (Acciones.bas:334).
    fn accion_para_ramita(&mut self, map: i16, x: i16, y: i16, ui: i16) {
        let p = WorldPos { map, x, y };
        if distancia(p, self.users[ui as usize].pos) > 2 {
            self.write_console_msg(1, ui, "Estas demasiado lejos.", font::INFO);
            return;
        }
        let zs = self
            .tile(map, x, y)
            .map(|t| t.trigger == trigger::ZONASEGURA as i32)
            .unwrap_or(false);
        let pk = self.map_info(map).map(|m| m.pk).unwrap_or(true);
        if zs || !pk {
            self.write_console_msg(1, ui, "En zona segura no puedes hacer fogatas.", font::INFO);
            return;
        }
        let sup = self.users[ui as usize].stats.user_skills[skill::SUPERVIVENCIA as usize - 1];
        let suerte = suerte_ramita(sup);
        let exito = self.rng.random_number(1, suerte as i32);
        if exito == 1 {
            let umap = self.users[ui as usize].pos.map;
            let zona = self
                .map_info(umap)
                .map(|m| m.zona.clone())
                .unwrap_or_default();
            if zona != "CIUDAD" {
                let obj = Obj {
                    obj_index: FOGATA,
                    amount: 1,
                };
                self.write_console_msg(1, ui, "Has prendido la fogata.", font::INFO);
                if let Err(e) = self.make_obj(obj, map, x, y) {
                    tracing::debug!("AccionParaRamita MakeObj: {}", e);
                }
                self.trash_collector.push(WorldPos { map, x, y });
            } else {
                self.write_console_msg(
                    1,
                    ui,
                    "La ley impide realizar fogatas en las ciudades.",
                    font::INFO,
                );
                return;
            }
        } else {
            self.write_console_msg(1, ui, "No has podido hacer fuego.", font::INFO);
        }
        if let Err(e) = self.subir_skill(ui, skill::SUPERVIVENCIA) {
            tracing::debug!("AccionParaRamita SubirSkill: {}", e);
        }
    }

    /// `LimpiarMundo` (General.bas:134): borra las fogatas del `TrashCollector`.
    /// `SecurityIp.IpSecurityMantenimientoLista` se porta con la seguridad de IPs (fase 6).
    pub fn limpiar_mundo(&mut self) {
        while let Some(p) = self.trash_collector.pop() {
            if let Err(e) = self.erase_obj(1, p.map, p.x, p.y) {
                tracing::error!("Error producido en el sub LimpiarMundo: {}", e);
                return;
            }
        }
        // `SecurityIp.IpSecurityMantenimientoLista`.
        self.ip_intervalos.clear();
    }

    /// `IpSecurityAceptarNuevaConexion` (SecurityIp.bas:99): una conexión por IP cada
    /// `IntervaloEntreConexiones` (1000 ms). La tabla se vacía en `LimpiarMundo`.
    pub fn ip_security_aceptar_nueva_conexion(&mut self, ip: &str) -> bool {
        let now = self.get_tick_count() as i64;
        match self.ip_intervalos.get_mut(ip) {
            Some(t) => {
                if *t + 1000 <= now {
                    *t = now;
                    true
                } else {
                    false
                }
            }
            None => {
                self.ip_intervalos.insert(ip.to_string(), now);
                true
            }
        }
    }
}

/// `Suerte` de `AccionParaRamita` (Acciones.bas:356). Con skill 0 o 1 ninguna rama aplica
/// y `Suerte` queda en 0 ⇒ `RandomNumber(1, 0)` siempre da 1 (R-048). La tercera condición
/// es `Skill >= 10 And Skill`, que con `True = -1` es verdadera para todo skill >= 10.
pub fn suerte_ramita(sup: u8) -> u8 {
    if sup > 1 && sup < 6 {
        3
    } else if (6..=10).contains(&sup) {
        2
    } else if sup >= 10 {
        1
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_como_vb() {
        assert_eq!(input_fields("hola\r\nmundo\r\n"), vec!["hola", "mundo"]);
        assert_eq!(input_fields("a, b\r\n"), vec!["a", "b"]);
        assert_eq!(input_fields("\"x, y\"\r\nz"), vec!["x, y", "z"]);
        assert_eq!(input_fields("  t  \r\n"), vec!["t"]);
    }

    /// Acciones.bas:356.
    #[test]
    fn ramita() {
        assert_eq!(suerte_ramita(0), 0);
        assert_eq!(suerte_ramita(1), 0);
        assert_eq!(suerte_ramita(2), 3);
        assert_eq!(suerte_ramita(6), 2);
        assert_eq!(suerte_ramita(10), 2);
        assert_eq!(suerte_ramita(11), 1);
        assert_eq!(suerte_ramita(100), 1);
    }

    /// `RandomNumber(1, 0)` = `Fix(Rnd * 0) + 1` = 1.
    #[test]
    fn random_cero() {
        let mut r = vb6compat::rnd::VbRng::default();
        for _ in 0..10 {
            assert_eq!(r.random_number(1, 0), 1);
        }
    }
}

//! Port de `modHechizos.bas`: lanzamiento de hechizos por usuarios y NPCs.
//!
//! Se respeta el orden de los bloques `If Hechizos(H).X = 1 Then` del original: un
//! mismo hechizo puede tener varios efectos y cada `Exit Sub` corta el resto.

use crate::consts::*;
use crate::inv::porcentaje;
use crate::pelea_bajos::Paralizador;
use crate::send::{font, SendTarget};
use crate::usuarios::chat_over_head;
use crate::world::World;
use ao_data::consts::{attr, class, gender, npc_type, player_type, skill, trigger, MAXMASCOTAS};
use ao_data::maps::WorldPos;
use ao_data::spells::Hechizo;
use ao_protocol::ServerPacket;
use vb6compat::num::{cint, clng, long_to_byte, long_to_int};
use vb6compat::{VbError, VbResult};

/// `HELEMENTAL_FUEGO` / `HELEMENTAL_TIERRA` (modHechizos.bas:32).
pub const HELEMENTAL_FUEGO: i16 = 26;
pub const HELEMENTAL_TIERRA: i16 = 28;

/// `RGB(128, 128, 0)` de `DecirPalabrasMagicas` (modHechizos.bas:226).
pub const COLOR_PALABRAS_MAGICAS: i32 = 128 + 128 * 256;

/// `TipoHechizo` (Declares.bas:234).
pub mod tipo_hechizo {
    pub const PROPIEDADES: i32 = 1;
    pub const ESTADO: i32 = 2;
    pub const MATERIALIZA: i32 = 3;
    pub const INVOCACION: i32 = 4;
    /// `Tipo = 7` de `Hechizos.dat` ("Materializar: Comida/Bebida"). No está en el `Enum`
    /// del VB6 (D-101).
    pub const MATERIALIZA_ITEM: i32 = 7;
}

/// D-523: ¿es un hechizo de ayuda? (el que ayuda a alguien que pelea se mete en la pelea).
pub fn es_ayuda(sp: &Hechizo) -> bool {
    [
        sp.sube_h_p,
        sp.sube_mana,
        sp.sube_sta,
        sp.sube_agilidad,
        sp.sube_fuerza,
        sp.remover_paralisis,
        sp.remover_estupidez,
        sp.cura_veneno,
        sp.invisibilidad,
        sp.bendicion,
        sp.revivir,
        sp.sanacion,
        sp.sube_tipo,
    ]
    .contains(&1)
}

/// `TargetType` (Declares.bas:226).
pub mod target_type {
    pub const USUARIOS: i32 = 1;
    pub const NPC: i32 = 2;
    pub const USUARIOS_Y_NPC: i32 = 3;
    pub const TERRENO: i32 = 4;
}

const MSG_AYUDA_SEGURO: &str =
    "Para ayudar criminales debes sacarte el seguro ya que te volverás criminal como ellos";
const MSG_ARMADA: &str = "Los Armadas no pueden ayudar a los Criminales";
/// D-260: hechizo de ayuda sobre alguien de otro bando (`PuedeAyudar` de V0.9).
const MSG_OTRO_BANDO: &str = "No podés ayudar a alguien de otro bando.";

// ------------------------------------------------------------------ fórmulas puras

/// `daño = daño + Porcentaje(daño, mult * ELV)` (modHechizos.bas:1131, 1471, 1505).
pub fn dano_mas_nivel(dano: i32, mult: i32, elv: u8) -> VbResult<i32> {
    let p = porcentaje(dano, mult * elv as i32)?;
    dano.checked_add(p).ok_or(VbError::Overflow)
}

/// Bonificación/penalidad por arma al dañar NPCs (modHechizos.bas:1147-1157).
/// `arma` es `None` sin arma equipada, o `Some(StaffDamageBonus)`.
pub fn dano_arma_vs_npc(dano: i32, arma: Option<i16>) -> VbResult<i32> {
    match arma {
        Some(b) if b > 0 => dano.checked_add(b as i32).ok_or(VbError::Overflow),
        Some(_) => clng(dano as f64 - dano as f64 * 0.1),
        None => clng(dano as f64 - dano as f64 * 0.2),
    }
}

/// `StaffAffected` para magos contra usuarios (modHechizos.bas:1509-1515).
pub fn dano_baculo_mago(dano: i32, arma: Option<i16>) -> VbResult<i32> {
    match arma {
        Some(b) => {
            let f = long_to_int(b as i32 + 70)?;
            let num = dano.checked_mul(f as i32).ok_or(VbError::Overflow)?;
            clng(num as f64 / 100.0)
        }
        None => clng(dano as f64 * 0.7),
    }
}

/// Laúd/flauta mágica: `daño = daño * 1.04` (modHechizos.bas:1161, 1519).
pub fn dano_laud(dano: i32) -> VbResult<i32> {
    clng(dano as f64 * 1.04)
}

/// Vida del resucitador: `MinHP * (1 - ELV * 0.015)` (modHechizos.bas:930).
pub fn vida_tras_resucitar(min_hp: i16, elv_resucitado: u8) -> VbResult<i16> {
    cint(min_hp as f64 * (1.0 - elv_resucitado as f64 * 0.015))
}

/// Maná luego de lanzar: `MinMAN - ManaRequerido [* factor]` con piso 0
/// (modHechizos.bas:416-423, 455-461).
pub fn mana_tras_lanzar(min_man: i16, mana_req: i16, factor: Option<f64>) -> VbResult<i16> {
    let v = match factor {
        Some(f) => cint(min_man as f64 - mana_req as f64 * f)?,
        None => long_to_int(min_man as i32 - mana_req as i32)?,
    };
    Ok(if v < 0 { 0 } else { v })
}

/// Chequeo de maná de `PuedeLanzar` (modHechizos.bas:283): Integer × Single.
pub fn mana_suficiente(min_man: i16, mana_req: i16, druid_bonus: f32) -> bool {
    (min_man as f32) >= mana_req as f32 * druid_bonus
}

/// `IntervaloParalizado / 3` asignado a un Integer (modHechizos.bas:955).
pub fn duracion_ceguera(intervalo_paralizado: i16) -> VbResult<i16> {
    cint(intervalo_paralizado as f64 / 3.0)
}

impl World {
    fn hechizo_de(&self, h: i16) -> VbResult<Hechizo> {
        Ok(self.data.spells.get(h as i32)?.clone())
    }

    /// Índice del hechizo seleccionado: `UserHechizos(flags.Hechizo)`.
    fn hechizo_seleccionado(&self, ui: i16) -> VbResult<i16> {
        let u = &self.users[ui as usize];
        u.stats.hechizo(u.flags.hechizo as i32)
    }

    pub(crate) fn fx_y_particula_pc(&mut self, ui: i16, sp: &Hechizo) {
        let (ci, pos) = {
            let u = &self.users[ui as usize];
            (u.ch.char_index, u.pos)
        };
        self.play_wave(SendTarget::ToPCArea, ui, sp.wav as i32, pos.x, pos.y);
        if sp.fx_grh != 0 {
            self.send_data(
                SendTarget::ToPCArea,
                ui,
                &ServerPacket::CreateFX {
                    char_index: ci,
                    fx: sp.fx_grh,
                    fx_loops: sp.loops as i16,
                },
            );
        }
        if sp.particle != 0 {
            self.send_data(
                SendTarget::ToPCArea,
                ui,
                &ServerPacket::CharParticleCreate {
                    particle: sp.particle,
                    char_index: ci,
                },
            );
        }
    }

    /// `NpcLanzaSpellSobreUser` (modHechizos.bas:36).
    pub fn npc_lanza_spell_sobre_user(&mut self, ni: i16, ui: i16, spell: i16) -> VbResult<()> {
        if self.npc(ni as i32)?.can_attack == 0 {
            return Ok(());
        }
        let jefe = self.es_jefe(ni); // D-524
        {
            let f = &self.users[ui as usize].flags;
            if !jefe && (f.invisible == 1 || f.oculto == 1) {
                return Ok(());
            }
        }
        if !self.battle_criatura_puede(ni, ui) {
            return Ok(());
        }
        let map = self.users[ui as usize].pos.map;
        if self.map_info(map)?.magia_sin_efecto > 0 {
            return Ok(());
        }
        self.npcs[ni as usize].can_attack = 0;
        let sp = self.hechizo_de(spell)?;
        let npc_name = self.npcs[ni as usize].name.clone();
        if sp.sube_h_p != 1 {
            self.marcar_combate(ui);
            // D-505: Orbe de Inhibición: deshace 35 de cada 100 hechizos de las criaturas (en
            // Imperium Clásico, `NpcLanzaSpellSobreUser`, modHechizos.bas:69, todos).
            if !jefe && self.anillo_con(ui, ao_data::objs::efecto_magico::MAGICAS_NO_ATACAN) && self.rng.random_number(1, 100) <= 35 {
                self.write_console_msg(2, ui, &format!("Tu orbe deshace el hechizo de {npc_name}."), font::FIGHT);
                return Ok(());
            }
        }

        if sp.sube_h_p == 1 {
            let dano = long_to_int(self.rng.random_number(sp.min_h_p as i32, sp.max_h_p as i32))?;
            self.fx_y_particula_pc(ui, &sp);
            {
                let st = &mut self.users[ui as usize].stats;
                st.min_hp = long_to_int(st.min_hp as i32 + dano as i32)?;
                if st.min_hp > st.max_hp {
                    st.min_hp = st.max_hp;
                }
            }
            // D-291: el original decía "te ha quitado" también al curar (Ely, NPC 88).
            self.write_console_msg(
                1,
                ui,
                &format!("{npc_name} te ha curado {dano} puntos de vida."),
                font::FIGHT,
            );
            self.write_update_user_stats(ui)?;
        } else if sp.sube_h_p == 2
            && self.users[ui as usize].flags.privilegios & player_type::USER != 0
        {
            let mut dano =
                long_to_int(self.rng.random_number(sp.min_h_p as i32, sp.max_h_p as i32))?;
            let (casco, anillo) = {
                let inv = &self.users[ui as usize].invent;
                (inv.casco_eqp_obj_index, inv.anillo_eqp_obj_index)
            };
            if casco > 0 {
                let (mn, mx) = {
                    let o = self.obj(casco)?;
                    (o.defensa_magica_min, o.defensa_magica_max)
                };
                let r = self.rng.random_number(mn as i32, mx as i32);
                dano = long_to_int(dano as i32 - r)?;
            }
            if anillo > 0 {
                let (mn, mx) = {
                    let o = self.obj(anillo)?;
                    (o.defensa_magica_min, o.defensa_magica_max)
                };
                let r = self.rng.random_number(mn as i32, mx as i32);
                dano = long_to_int(dano as i32 - r)?;
            }
            dano = long_to_int(self.reducir_dano_magico(ui, dano as i32)?)?;
            if dano < 0 {
                dano = 0;
            }
            self.subir_resistencia(ui)?;
            self.fx_y_particula_pc(ui, &sp);
            {
                let st = &mut self.users[ui as usize].stats;
                st.min_hp = long_to_int(st.min_hp as i32 - dano as i32)?;
            }
            self.battle_dano_de_criatura(ni, ui, dano as i32);
            self.write_console_msg(
                1,
                ui,
                &format!("{npc_name} te ha quitado {dano} puntos de vida."),
                font::FIGHT,
            );
            self.write_update_user_stats(ui)?;
            if self.users[ui as usize].stats.min_hp < 1 {
                self.users[ui as usize].stats.min_hp = 0;
                self.user_die(ui);
                let amo = self.npcs[ni as usize].maestro_user;
                // En el battle ya se la cobró el dueño (`battle_dano_de_criatura`).
                if amo > 0 && !self.en_battle() {
                    // Statistics.StoreFrag no portado (D-026).
                    self.contar_muerte(ui, amo)?;
                    self.act_stats(ui, amo);
                }
            }
        } else if sp.sube_h_p == 2 && self.opts.hechizos_npc_variados {
            // D-423: al staff no le saca vida (como el VB6), pero ve que le tiraron daño.
            self.fx_y_particula_pc(ui, &sp);
            self.write_console_msg(
                1,
                ui,
                &format!("{npc_name} te lanzó {} (sos staff: no te saca vida).", sp.nombre),
                font::FIGHT,
            );
        }

        if (sp.paraliza == 1 || sp.inmoviliza == 1)
            && self.users[ui as usize].flags.paralizado == 0
            && !self.en_pausa_de_paralisis(ui)
        {
            self.fx_y_particula_pc(ui, &sp);
            if self.users[ui as usize].invent.anillo_eqp_obj_index == SUPERANILLO {
                self.write_console_msg(
                    1,
                    ui,
                    " Tu anillo rechaza los efectos del hechizo.",
                    font::FIGHT,
                );
                return Ok(());
            }
            let amo = self.npcs[ni as usize].maestro_user;
            let quien = if amo > 0 { Paralizador::Usuario(amo) } else { Paralizador::Npc(ni) };
            let ip = self.tics_de_paralisis(quien, ui, self.tics_de_hechizo(&sp));
            let u = &mut self.users[ui as usize];
            if sp.inmoviliza == 1 {
                u.flags.inmovilizado = 1;
            }
            u.flags.paralizado = 1;
            u.counters.paralisis = ip;
            self.write(ui, &ServerPacket::ParalizeOK);
        }

        // D-291: "Terror" del Rey Dragón (66) baja fuerza, agilidad y energía. El VB6 no miraba
        // esos campos en los hechizos de NPC y el hechizo no hacía nada. Como el de los
        // jugadores: el atributo vuelve solo al terminar `DuracionEfecto` (700 tics).
        if self.users[ui as usize].flags.privilegios & player_type::USER != 0 {
            let mut tocado = false;
            for (sube, mn, mx, at) in [
                (sp.sube_agilidad, sp.min_agilidad, sp.max_agilidad, attr::AGILIDAD),
                (sp.sube_fuerza, sp.min_fuerza, sp.max_fuerza, attr::FUERZA),
            ] {
                if sube != 2 {
                    continue;
                }
                let idx = (at - 1) as usize;
                let d = self.rng.random_number(mn.min(mx) as i32, mn.max(mx) as i32);
                let t = &mut self.users[ui as usize];
                t.flags.tomo_pocion = true;
                t.flags.duracion_efecto = 700;
                let v = (t.stats.user_atributos[idx] as i32 - d).max(MINATRIBUTOS as i32) as u8;
                t.stats.user_atributos[idx] = v;
                self.write(
                    ui,
                    &if at == attr::AGILIDAD {
                        ServerPacket::Agilidad { user_atributos: v }
                    } else {
                        ServerPacket::Fuerza { user_atributos: v }
                    },
                );
                tocado = true;
            }
            if sp.sube_sta == 2 {
                let d = self.rng.random_number(sp.min_sta.min(sp.max_sta) as i32, sp.min_sta.max(sp.max_sta) as i32);
                let st = &mut self.users[ui as usize].stats;
                st.min_sta = (st.min_sta as i32 - d).max(0) as i16;
                tocado = true;
            }
            if tocado {
                self.fx_y_particula_pc(ui, &sp);
                self.write_console_msg(
                    1,
                    ui,
                    &format!("{npc_name} te ha debilitado con {}.", sp.nombre),
                    font::FIGHT,
                );
                self.write_update_user_stats(ui)?;
            }
        }

        if sp.estupidez == 1 && self.users[ui as usize].flags.estupidez == 0 {
            self.fx_y_particula_pc(ui, &sp);
            if self.users[ui as usize].invent.anillo_eqp_obj_index == SUPERANILLO {
                self.write_console_msg(
                    1,
                    ui,
                    " Tu anillo rechaza los efectos del hechizo.",
                    font::FIGHT,
                );
                return Ok(());
            }
            let iv = self.data.server_ini.intervalos.intervalo_invisible;
            let u = &mut self.users[ui as usize];
            u.flags.estupidez = 1;
            u.counters.ceguera = iv;
            self.write(ui, &ServerPacket::Dumb);
        }
        Ok(())
    }

    /// `NpcLanzaSpellSobreNpc` (modHechizos.bas:155). Daño y, desde D-291, parálisis.
    pub fn npc_lanza_spell_sobre_npc(&mut self, ni: i16, target: i16, spell: i16) -> VbResult<()> {
        if self.npc(ni as i32)?.can_attack == 0 {
            return Ok(());
        }
        self.npc(target as i32)?;
        if self.mascota_contra_protegido(ni, target) {
            return Ok(()); // D-535
        }
        self.npcs[ni as usize].can_attack = 0;
        let sp = self.hechizo_de(spell)?;
        if sp.sube_h_p == 2 {
            let dano = long_to_int(self.rng.random_number(sp.min_h_p as i32, sp.max_h_p as i32))?;
            let (ci, pos) = {
                let n = self.npc(target as i32)?;
                (n.ch.char_index, n.pos)
            };
            self.play_wave(SendTarget::ToNPCArea, target, sp.wav as i32, pos.x, pos.y);
            if sp.fx_grh != 0 {
                self.send_data(
                    SendTarget::ToNPCArea,
                    target,
                    &ServerPacket::CreateFX {
                        char_index: ci,
                        fx: sp.fx_grh,
                        fx_loops: sp.loops as i16,
                    },
                );
            }
            if sp.particle != 0 {
                self.send_data(
                    SendTarget::ToNPCArea,
                    target,
                    &ServerPacket::CharParticleCreate {
                        particle: sp.particle,
                        char_index: ci,
                    },
                );
            }
            let n = &mut self.npcs[target as usize];
            n.stats.min_hp = n
                .stats
                .min_hp
                .checked_sub(dano as i32)
                .ok_or(VbError::Overflow)?;
            if n.stats.min_hp < 1 {
                n.stats.min_hp = 0;
                let amo = self.npcs[ni as usize].maestro_user;
                self.muere_npc(target, if amo > 0 { amo } else { 0 });
            }
        }
        // D-291: parálisis e inmovilización entre criaturas (guardias contra bichos, mascotas).
        // El VB6 sólo aplicaba el daño y el turno del hechizo se perdía. Respeta
        // `AfectaParalisis` como los hechizos de los jugadores.
        if (sp.paraliza == 1 || sp.inmoviliza == 1)
            && self.npcs[target as usize].flags.npc_active
            && !self.npc_inmune_a_paralisis(target)
            && !self.npc_ya_quieta(target)
        {
            let ip = self.tics_de_hechizo_npc(&sp);
            let n = &mut self.npcs[target as usize];
            if sp.paraliza == 1 {
                n.flags.paralizado = 1;
            } else {
                n.flags.inmovilizado = 1;
            }
            n.contadores.paralisis = ip;
        }
        Ok(())
    }

    /// `DecirPalabrasMagicas` (modHechizos.bas:222). `On Error Resume Next`.
    pub fn decir_palabras_magicas(&mut self, s: &str, ui: i16) {
        // D-145: en un hechizo de área se dicen una sola vez.
        if self.palabras_dichas || self.tiene_objetos(755, 1, ui) || self.anillo_de_silencio(ui) {
            return;
        }
        let ci = self.users[ui as usize].ch.char_index;
        self.send_data(
            SendTarget::ToPCArea,
            ui,
            &chat_over_head(s, ci, COLOR_PALABRAS_MAGICAS),
        );
    }

    /// `PuedeLanzar` (modHechizos.bas:236).
    ///
    /// Ojo (R-036): con `NeedAnillo > 0` y un anillo cuyo poder es *menor* al
    /// requerido devuelve `True` sin revisar skill, stamina ni maná.
    pub fn puede_lanzar(&mut self, ui: i16, h: i16) -> VbResult<bool> {
        if self.users[ui as usize].flags.muerto != 0 {
            self.write_console_msg(
                1,
                ui,
                "No podes lanzar hechizos porque estas muerto.",
                font::INFO,
            );
            return Ok(false);
        }
        let sp = self.hechizo_de(h)?;
        if self.pasado_de_nivel(ui, sp.nivel_maximo, &sp.nombre) {
            return Ok(false);
        }
        if sp.need_anillo > 0 {
            let anillo = self.users[ui as usize].invent.anillo_eqp_obj_index;
            if anillo > 1 {
                if self.obj(anillo)?.anillo_power < sp.need_anillo {
                    return Ok(true);
                }
            } else {
                self.write_console_msg(
                    1,
                    ui,
                    "Para lanzar Ese hechizo Debes Tener un Anillo Espectral o un Anillo de las Penumbras.",
                    font::INFO,
                );
                return Ok(false);
            }
        }
        let u = &self.users[ui as usize];
        if (u.stats.skill(skill::MAGIA) as i16) < sp.min_skill {
            self.write_console_msg(
                1,
                ui,
                "No tenes suficientes puntos de magia para lanzar este hechizo.",
                font::INFO,
            );
            return Ok(false);
        }
        if u.stats.min_sta < sp.sta_requerido {
            let msg = if u.genero == gender::HOMBRE as i32 {
                "Estás muy cansado para lanzar este hechizo."
            } else {
                "Estás muy cansada para lanzar este hechizo."
            };
            self.write_console_msg(1, ui, msg, font::INFO);
            return Ok(false);
        }
        let bonus: f32 = if sp.tipo == tipo_hechizo::INVOCACION && self.es_druida_con_flauta(ui) {
            0.7
        } else {
            1.0
        };
        if !mana_suficiente(u.stats.min_man, sp.mana_requerido, bonus) {
            self.write_console_msg(1, ui, "No tenes suficiente mana.", font::INFO);
            return Ok(false);
        }
        Ok(true)
    }

    /// Tics que paraliza o inmoviliza un hechizo: `DuracionMs` (D-523) o `IntervaloParalizado`.
    pub(crate) fn tics_de_hechizo(&self, sp: &ao_data::spells::Hechizo) -> i16 {
        if sp.duracion_ms > 0 {
            (sp.duracion_ms / crate::pelea_bajos::TIC_MS).clamp(1, i16::MAX as i32) as i16
        } else {
            self.data.server_ini.intervalos.intervalo_paralizado
        }
    }

    /// `HechizoTerrenoEstado` (modHechizos.bas:300).
    pub fn hechizo_terreno_estado(&mut self, ui: i16, b: &mut bool) -> VbResult<()> {
        let (px, py, pm) = {
            let f = &self.users[ui as usize].flags;
            (f.target_x, f.target_y, f.target_map)
        };
        let h = self.hechizo_seleccionado(ui)?;
        let sp = self.hechizo_de(h)?;
        if sp.remueve_invisibilidad_parcial == 1 {
            *b = true;
            for tx in (px - 8)..=(px + 8) {
                for ty in (py - 8)..=(py + 8) {
                    if !self.in_map_bounds(pm, tx, ty) {
                        continue;
                    }
                    let tui = self.tile(pm, tx, ty)?.user_index;
                    if tui > 0 {
                        let (inv, adm, ci) = {
                            let t = &self.users[tui as usize];
                            (t.flags.invisible, t.flags.admin_invisible, t.ch.char_index)
                        };
                        // D-505: a quien lleva la Sortija de la Verdad no se lo detecta.
                        let sortija = self.anillo_con(tui, ao_data::objs::efecto_magico::NADIE_DETECTA);
                        if inv == 1 && adm == 0 && !sortija {
                            if sp.fx_grh != 0 {
                                self.send_data(
                                    SendTarget::ToPCArea,
                                    ui,
                                    &ServerPacket::CreateFX {
                                        char_index: ci,
                                        fx: sp.fx_grh,
                                        fx_loops: sp.loops as i16,
                                    },
                                );
                            }
                            if sp.particle != 0 {
                                self.send_data(
                                    SendTarget::ToPCArea,
                                    ui,
                                    &ServerPacket::CharParticleCreate {
                                        particle: sp.particle,
                                        char_index: ci,
                                    },
                                );
                            }
                        }
                    }
                }
            }
            self.info_hechizo(ui)?;
        }
        Ok(())
    }

    /// `FreeMascotaIndex` (Trabajo.bas:592): 0 si no hay lugar.
    pub fn free_mascota_index(&self, ui: i16) -> i16 {
        let u = &self.users[ui as usize];
        for j in 1..=MAXMASCOTAS {
            if u.mascotas_type[(j - 1) as usize] == 0 {
                return j as i16;
            }
        }
        0
    }

    /// `HechizoInvocacion` (modHechizos.bas:347).
    pub fn hechizo_invocacion(&mut self, ui: i16, b: &mut bool) -> VbResult<()> {
        if !self.battle_puede_invocar(ui) {
            return Ok(());
        }
        if self.users[ui as usize].nro_mascotas >= MAXMASCOTAS as i16 {
            return Ok(());
        }
        let pos = self.users[ui as usize].pos;
        let segura = !self.map_info(pos.map)?.pk
            || self.tile(pos.map, pos.x, pos.y)?.trigger == trigger::ZONASEGURA as i32;
        if segura {
            self.write_console_msg(
                1,
                ui,
                "En zona segura no puedes invocar criaturas.",
                font::INFO,
            );
            return Ok(());
        }
        let target = {
            let f = &self.users[ui as usize].flags;
            WorldPos {
                map: f.target_map,
                x: f.target_x,
                y: f.target_y,
            }
        };
        let h = self.hechizo_seleccionado(ui)?;
        let sp = self.hechizo_de(h)?;
        let mut tiempo = self.data.server_ini.intervalos.intervalo_invocacion as i32;
        if self.opts.invocaciones_con_tiempos {
            tiempo = tiempo.max(1);
        }
        for _ in 1..=sp.cant {
            if self.users[ui as usize].nro_mascotas >= MAXMASCOTAS as i16 {
                break;
            }
            let ind = self.spawn_npc(sp.num_npc, target, true, false)?;
            if ind <= 0 {
                return Ok(());
            }
            self.users[ui as usize].nro_mascotas += 1;
            let index = self.free_mascota_index(ui);
            if !(1..=MAXMASCOTAS as i16).contains(&index) {
                return Err(VbError::SubscriptOutOfRange);
            }
            let numero = self.npcs[ind as usize].numero;
            {
                let u = &mut self.users[ui as usize];
                u.mascotas_index[(index - 1) as usize] = ind;
                u.mascotas_type[(index - 1) as usize] = numero;
            }
            {
                let n = &mut self.npcs[ind as usize];
                n.maestro_user = ui;
                // D-430: con tiempos dura `DURACION_MAX_MS` por reloj; el contador sólo marca
                // que es invocada (no se descuenta).
                n.contadores.tiempo_existencia = tiempo;
                n.give_gld = 0;
            }
            self.invocacion_aparecio(ui, ind);
            self.follow_amo(ind);
        }
        self.info_hechizo(ui)?;
        *b = true;
        Ok(())
    }

    /// Descuenta maná y stamina tras un lanzamiento exitoso.
    fn cobrar_hechizo(&mut self, ui: i16, sp: &Hechizo, factor: Option<f64>) -> VbResult<()> {
        let st = &mut self.users[ui as usize].stats;
        st.min_man = mana_tras_lanzar(st.min_man, sp.mana_requerido, factor)?;
        st.min_sta = long_to_int(st.min_sta as i32 - sp.sta_requerido as i32)?;
        if st.min_sta < 0 {
            st.min_sta = 0;
        }
        Ok(())
    }

    fn es_druida_con_flauta(&self, ui: i16) -> bool {
        self.users[ui as usize].clase == class::DRUIDA as i32 && self.tiene_flauta_magica(ui)
    }

    /// Laúd mágico: el 696 equipado como anillo (VB6) o, con `instrumentos_v09` (D-142), el
    /// "Laúd" 469 equipado en el lugar del anillo (D-342; antes bastaba tenerlo en el
    /// inventario y cualquier clase sumaba el ×1,04).
    pub fn tiene_laud_magico(&self, ui: i16) -> bool {
        if self.opts.instrumentos_v09 {
            self.users[ui as usize].invent.anillo_eqp_obj_index == LAUD_V09
        } else {
            self.users[ui as usize].invent.anillo_eqp_obj_index == LAUDMAGICO
        }
    }

    /// D-146 (`resistencia_magica`): resta del daño de un hechizo la `ResistenciaMagica` del
    /// casco, escudo, armadura, anillo y montura de `tu` (V0.9 modHechizos.bas:1493-1509) y
    /// después `(skill Resistencia + 1) / 4` % (Imperium Clásico modHechizos.bas:3059). Sin la
    /// opción devuelve `dano` tal cual. El llamador pone el piso en 0.
    pub fn reducir_dano_magico(&self, tu: i16, dano: i32) -> VbResult<i32> {
        if !self.opts.resistencia_magica {
            return Ok(dano);
        }
        let mut d = dano;
        let u = &self.users[tu as usize];
        let inv = &u.invent;
        // La montura sólo protege montado (el índice puede quedar puesto al desmontar).
        let montura = if u.flags.montando == 1 { inv.montura_obj_index } else { 0 };
        for oi in [
            inv.casco_eqp_obj_index,
            inv.escudo_eqp_obj_index,
            inv.armour_eqp_obj_index,
            inv.anillo_eqp_obj_index,
            montura,
        ] {
            if oi > 0 {
                d -= self.obj(oi)?.resistencia_magica as i32;
            }
        }
        // D-453: la de un hechizo (Prevención del mal).
        d -= self.users[tu as usize].flags.rm_hechizo.max(0) as i32;
        if d > 0 {
            let sk = self.users[tu as usize].stats.skill(skill::RESISTENCIA) as i32;
            d -= porcentaje(d, (sk + 1) / 4)?;
        }
        // D-505: Anillo de Defensa Mágica: `CuantoAumento` % menos.
        if d > 0 && self.anillo_con(tu, ao_data::objs::efecto_magico::DISMINUYE_GOLPE) {
            let menos = self.obj(self.users[tu as usize].invent.anillo_eqp_obj_index)?.cuanto_aumento as i32;
            d -= porcentaje(d, menos.clamp(0, 100))?;
        }
        Ok(d)
    }

    /// D-146: la skill Resistencia Mágica sube al recibir el daño de un hechizo (V0.9
    /// modHechizos.bas:186, :1522).
    fn subir_resistencia(&mut self, tu: i16) -> VbResult<()> {
        if self.opts.resistencia_magica {
            self.subir_skill(tu, skill::RESISTENCIA)?;
        }
        Ok(())
    }

    /// Flauta mágica: la 208 equipada como anillo (VB6) o, con `instrumentos_v09` (D-142), la
    /// "Flauta" 540 equipada en el lugar del anillo (D-342).
    pub fn tiene_flauta_magica(&self, ui: i16) -> bool {
        if self.opts.instrumentos_v09 {
            self.users[ui as usize].invent.anillo_eqp_obj_index == FLAUTA_V09
        } else {
            self.users[ui as usize].invent.anillo_eqp_obj_index == FLAUTAMAGICA
        }
    }

    /// `HandleHechizoTerreno` (modHechizos.bas:398).
    pub fn handle_hechizo_terreno(&mut self, ui: i16, uh: i16) -> VbResult<()> {
        if !self.users[ui as usize].flags.modo_combate {
            self.write_console_msg(
                1,
                ui,
                "Debes estar en modo de combate para lanzar este hechizo.",
                font::INFO,
            );
            return Ok(());
        }
        let sp = self.hechizo_de(uh)?;
        let mut b = false;
        match sp.tipo {
            // D-430: con tiempos, primero el casteo de 3 s (`invocaciones.rs`).
            tipo_hechizo::INVOCACION if self.opts.invocaciones_con_tiempos && !self.terminando_invocacion => {
                self.empezar_invocacion(ui, uh)?
            }
            tipo_hechizo::INVOCACION => self.hechizo_invocacion(ui, &mut b)?,
            tipo_hechizo::ESTADO => self.hechizo_terreno_estado(ui, &mut b)?,
            tipo_hechizo::MATERIALIZA_ITEM if self.opts.hechizo_materializar => {
                self.hechizo_materializa(ui, &sp, &mut b)?
            }
            crate::hechizos_portal::TIPO_CREATE_TELEP if self.opts.portal_planar => {
                self.hechizo_portal(ui, &sp, &mut b)?
            }
            _ => {}
        }
        if b {
            self.subir_skill(ui, skill::MAGIA)?;
            let factor = self.es_druida_con_flauta(ui).then_some(0.7);
            self.cobrar_hechizo(ui, &sp, factor)?;
            self.write_update_user_stats(ui)?;
        }
        Ok(())
    }

    /// D-101: `HechizoMaterializa` de InmortalAO (INM/modHechizos.bas:2105-2146): crea una
    /// unidad del objeto del hechizo en la baldosa elegida, si está libre (sin objeto, sin
    /// salida y sin bloqueo). El objeto sale de `IndiceDeItem` de `Hechizos.dat` (InmortalAO lo
    /// decide por el nombre del hechizo: 1 manzana, 43 botella de agua; son los mismos).
    fn hechizo_materializa(
        &mut self,
        ui: i16,
        sp: &ao_data::spells::Hechizo,
        b: &mut bool,
    ) -> VbResult<()> {
        let (m, x, y) = {
            let f = &self.users[ui as usize].flags;
            (f.target_map, f.target_x, f.target_y)
        };
        let oi = sp.indice_de_item;
        if oi <= 0 || oi > self.data.objs.num() || !self.in_map_bounds(m, x, y) {
            return Ok(());
        }
        if m != self.users[ui as usize].pos.map {
            return Ok(());
        }
        let t = self.tile(m, x, y)?;
        if t.obj_info.obj_index != 0 || t.tile_exit.map != 0 || t.blocked != 0 {
            self.write_console_msg(1, ui, "No hay lugar ahí para materializar.", font::INFO);
            return Ok(());
        }
        self.play_wave(SendTarget::ToPCArea, ui, sp.wav as i32, x, y);
        self.make_obj(
            crate::inv::Obj {
                obj_index: oi,
                amount: 1,
            },
            m,
            x,
            y,
        )?;
        if !sp.hechizero_msg.is_empty() {
            self.write_console_msg(1, ui, &sp.hechizero_msg, font::FIGHT);
        }
        *b = true;
        Ok(())
    }

    /// `HandleHechizoUsuario` (modHechizos.bas:436).
    pub fn handle_hechizo_usuario(&mut self, ui: i16, uh: i16) -> VbResult<()> {
        if !self.users[ui as usize].flags.modo_combate {
            self.write_console_msg(
                1,
                ui,
                "Debes estar en modo de combate para lanzar este hechizo.",
                font::INFO,
            );
            return Ok(());
        }
        let sp = self.hechizo_de(uh)?;
        let mut b = false;
        match sp.tipo {
            tipo_hechizo::ESTADO => self.hechizo_estado_usuario(ui, &mut b)?,
            tipo_hechizo::PROPIEDADES => self.hechizo_prop_usuario(ui, &mut b)?,
            _ => {}
        }
        if b {
            self.subir_skill(ui, skill::MAGIA)?;
            let factor = (self.es_druida_con_flauta(ui) && sp.mimetiza == 1).then_some(0.5);
            self.cobrar_hechizo(ui, &sp, factor)?;
            self.write_update_user_stats(ui)?;
            let tu = self.users[ui as usize].flags.target_user;
            self.user(tu as i32)?;
            if es_ayuda(&sp) {
                self.anotar_ayuda(ui, tu); // D-523
            }
            self.write_update_user_stats(tu)?;
            self.users[ui as usize].flags.target_user = 0;
        }
        Ok(())
    }

    /// `HandleHechizoNPC` (modHechizos.bas:474).
    pub fn handle_hechizo_npc(&mut self, ui: i16, uh: i16) -> VbResult<()> {
        let sp = self.hechizo_de(uh)?;
        let tn = self.users[ui as usize].flags.target_npc;
        let mut b = false;
        match sp.tipo {
            tipo_hechizo::ESTADO => self.hechizo_estado_npc(tn, uh, &mut b, ui)?,
            tipo_hechizo::PROPIEDADES => self.hechizo_prop_npc(uh, tn, ui, &mut b)?,
            _ => {}
        }
        self.avisar_estado_npc(tn);
        if b {
            self.subir_skill(ui, skill::MAGIA)?;
            self.users[ui as usize].flags.target_npc = 0;
            let factor = (self.es_druida_con_flauta(ui) && sp.mimetiza == 1).then_some(0.5);
            self.cobrar_hechizo(ui, &sp, factor)?;
            self.write_update_user_stats(ui)?;
        }
        Ok(())
    }

    /// `LanzarHechizo` (modHechizos.bas:506). D-426: los `AutoLanzar` van siempre sobre uno
    /// mismo y lanzar rompe la invisibilidad común (`invisibilidad_arcana`).
    pub fn lanzar_hechizo(&mut self, index: i16, ui: i16) -> VbResult<()> {
        let uh = self.users[ui as usize].stats.hechizo(index as i32)?;
        if self.opts.invisibilidad_arcana && self.hechizo_de(uh)?.auto_lanzar == 1 {
            let f = &mut self.users[ui as usize].flags;
            f.target_user = ui;
            f.target_npc = 0;
        }
        let antes = self.invisibilidad_antes_de_lanzar(ui);
        self.lanzar_hechizo_sin_invisibilidad(ui, uh)?;
        self.invisibilidad_despues_de_lanzar(ui, uh, antes)
    }

    fn lanzar_hechizo_sin_invisibilidad(&mut self, ui: i16, uh: i16) -> VbResult<()> {
        let sp_v09 = self.hechizo_de(uh)?;
        // D-350: "Llamado al familiar" (`Tipo=6`) y "Resucitar familiar" (`ResucitaFamiliar`).
        if self.opts.familiares
            && (sp_v09.tipo == crate::familiares::TIPO_HECHIZO_FAMILIAR || sp_v09.resucita_familiar == 1)
        {
            if self.puede_lanzar(ui, uh)? {
                if sp_v09.resucita_familiar == 1 {
                    self.familiar_hechizo_resucitar(ui, uh)?;
                } else {
                    self.familiar_hechizo(ui, uh)?;
                }
            }
            return Ok(());
        }
        // D-145: metamorfosis (siempre sobre uno mismo) y hechizos de área.
        let especial = self.opts.hechizos_v09
            && (sp_v09.metamorfosis == 1 || self.es_hechizo_de_area(&sp_v09));
        if especial && self.puede_lanzar(ui, uh)? {
            if sp_v09.metamorfosis == 1 {
                self.lanzar_metamorfosis(ui, uh)?;
            } else {
                self.lanzar_hechizo_area(ui, uh)?;
            }
        } else if !especial && self.puede_lanzar(ui, uh)? {
            let sp_target = sp_v09.target;
            let (tu, tn, my) = {
                let u = &self.users[ui as usize];
                (u.flags.target_user, u.flags.target_npc, u.pos.y)
            };
            let lejos = |w: &mut World| {
                w.write_console_msg(
                    1,
                    ui,
                    "Estas demasiado lejos para lanzar este hechizo.",
                    font::WARNING,
                );
            };
            match sp_target {
                target_type::USUARIOS => {
                    if tu > 0 {
                        if (self.user(tu as i32)?.pos.y - my).abs() <= RANGO_VISION_Y {
                            self.handle_hechizo_usuario(ui, uh)?;
                        } else {
                            lejos(self);
                        }
                    } else {
                        self.write_console_msg(
                            1,
                            ui,
                            "Este hechizo actúa solo sobre usuarios.",
                            font::INFO,
                        );
                    }
                }
                target_type::NPC => {
                    if tn > 0 {
                        if (self.npc(tn as i32)?.pos.y - my).abs() <= RANGO_VISION_Y {
                            self.handle_hechizo_npc(ui, uh)?;
                        } else {
                            lejos(self);
                        }
                    } else {
                        self.write_console_msg(
                            1,
                            ui,
                            "Este hechizo solo afecta a los npcs.",
                            font::INFO,
                        );
                    }
                }
                target_type::USUARIOS_Y_NPC => {
                    if tu > 0 {
                        if (self.user(tu as i32)?.pos.y - my).abs() <= RANGO_VISION_Y {
                            self.handle_hechizo_usuario(ui, uh)?;
                        } else {
                            lejos(self);
                        }
                    } else if tn > 0 {
                        if (self.npc(tn as i32)?.pos.y - my).abs() <= RANGO_VISION_Y {
                            self.handle_hechizo_npc(ui, uh)?;
                        } else {
                            lejos(self);
                        }
                    } else {
                        self.write_console_msg(1, ui, "Target invalido.", font::INFO);
                    }
                }
                target_type::TERRENO => self.handle_hechizo_terreno(ui, uh)?,
                _ => {}
            }
        }
        let c = &mut self.users[ui as usize].counters;
        if c.trabajando != 0 {
            c.trabajando -= 1;
        }
        if c.ocultando != 0 {
            c.ocultando -= 1;
        }
        Ok(())
    }

    /// Patrón repetido "ayudar a un criminal" de `HechizoEstadoUsuario` y
    /// `HechizoPropUsuario`. Devuelve `true` si hay que cortar (`b = False: Exit Sub`).
    fn bloquea_ayuda_criminal(
        &mut self,
        ui: i16,
        tu: i16,
        msg_armada: &str,
        volver_criminal: bool,
    ) -> VbResult<bool> {
        if self.trigger_zona_pelea(ui, tu) != trigger6::PERMITE
            && self.ayuda_bloqueada_por_bando(ui, tu)
        {
            self.write_console_msg(1, ui, MSG_OTRO_BANDO, font::INFO);
            return Ok(true);
        }
        if self.trigger_zona_pelea(ui, tu) != trigger6::PERMITE
            && self.criminal(tu)
            && !self.criminal(ui)
        {
            if self.es_armada(ui) {
                self.write_console_msg(1, ui, msg_armada, font::INFO);
                return Ok(true);
            }
            if self.users[ui as usize].flags.seguro {
                self.write_console_msg(1, ui, MSG_AYUDA_SEGURO, font::INFO);
                return Ok(true);
            }
            if volver_criminal {
                self.volver_criminal(ui)?;
            }
        }
        Ok(false)
    }

    /// `If UserList(UI).flags.Privilegios And User Then If Not UserList(tU)...` —
    /// un usuario común no puede usar el hechizo sobre un GM.
    fn user_sobre_gm(&self, ui: i16, tu: i16) -> bool {
        self.users[ui as usize].flags.privilegios & player_type::USER != 0
            && self.users[tu as usize].flags.privilegios & player_type::USER == 0
    }

    fn no_atacarse(&mut self, ui: i16, tu: i16) -> bool {
        if ui == tu {
            self.write_console_msg(1, ui, "No puedes atacarte a vos mismo.", font::FIGHT);
            return true;
        }
        false
    }

    /// `HechizoEstadoUsuario` (modHechizos.bas:581).
    pub fn hechizo_estado_usuario(&mut self, ui: i16, b: &mut bool) -> VbResult<()> {
        let h = self.hechizo_seleccionado(ui)?;
        let tu = self.users[ui as usize].flags.target_user;
        self.user(tu as i32)?;
        let sp = self.hechizo_de(h)?;

        if sp.invisibilidad == 1 {
            if self.users[tu as usize].flags.muerto == 1 {
                self.write_console_msg(1, ui, "¡Está muerto!", font::INFO);
                *b = false;
                return Ok(());
            }
            if self.users[tu as usize].counters.saliendo {
                if ui != tu {
                    self.write_console_msg(1, ui, "¡El hechizo no tiene efecto!", font::INFO);
                } else {
                    self.write_console_msg(
                        1,
                        ui,
                        "¡No puedes ponerte invisible mientras te encuentres saliendo!",
                        font::WARNING,
                    );
                }
                *b = false;
                return Ok(());
            }
            let tmap = self.users[tu as usize].pos.map;
            if self.map_info(tmap)?.invi_sin_efecto > 0 {
                self.write_console_msg(1, ui, "¡La invisibilidad no funciona aquí!", font::INFO);
                *b = false;
                return Ok(());
            }
            if self.bloquea_ayuda_criminal(
                ui,
                tu,
                "Los miembros de la armada real no pueden ayudar a los criminales",
                true,
            )? {
                *b = false;
                return Ok(());
            }
            if self.user_sobre_gm(ui, tu) {
                return Ok(());
            }
            if self.battle_a_la_vista(ui, tu) {
                *b = false;
                return Ok(());
            }
            {
                // D-426: la arcana de los magos (dura el doble y no se rompe al lanzar).
                let arcana = self.opts.invisibilidad_arcana && sp.invisibilidad_arcana == 1;
                let t = &mut self.users[tu as usize];
                if arcana {
                    t.counters.invisibilidad = 0;
                }
                t.flags.invisible = 1;
                t.flags.invisible_arcana = arcana;
            }
            let ci = self.users[tu as usize].ch.char_index;
            self.send_data(
                SendTarget::ToPCArea,
                tu,
                &ServerPacket::SetInvisible {
                    char_index: ci,
                    invisible: true,
                },
            );
            self.info_hechizo(ui)?;
            *b = true;
        }

        // D-291: `Envenena=2` (Envenenar) y `Envenena=5` (Veneno crítico) son la fuerza del
        // veneno; el VB6 sólo aceptaba 1 y esos dos hechizos no hacían nada.
        if sp.envenena != 0 {
            if self.no_atacarse(ui, tu) {
                return Ok(());
            }
            if !self.puede_atacar(ui, tu)? {
                return Ok(());
            }
            self.usuario_atacado_por_usuario(ui, tu)?;
            let f = &mut self.users[tu as usize].flags;
            f.envenenado = f.envenenado.max(intensidad_veneno(sp.envenena));
            self.info_hechizo(ui)?;
            *b = true;
        }

        if sp.cura_veneno == 1 {
            if self.users[tu as usize].flags.muerto == 1 {
                self.write_console_msg(1, ui, "¡Está muerto!", font::INFO);
                *b = false;
                return Ok(());
            }
            if self.bloquea_ayuda_criminal(ui, tu, MSG_ARMADA, false)? {
                *b = false;
                return Ok(());
            }
            if self.user_sobre_gm(ui, tu) {
                return Ok(());
            }
            if std::mem::take(&mut self.users[tu as usize].flags.envenenado) != 0 {
                self.battle_ayuda(ui, tu, 0);
            }
            self.info_hechizo(ui)?;
            *b = true;
        }

        if sp.maldicion == 1 {
            if self.no_atacarse(ui, tu) {
                return Ok(());
            }
            if !self.puede_atacar(ui, tu)? {
                return Ok(());
            }
            self.usuario_atacado_por_usuario(ui, tu)?;
            self.users[tu as usize].flags.maldicion = 1;
            self.info_hechizo(ui)?;
            *b = true;
        }

        if sp.remover_maldicion == 1 {
            self.users[tu as usize].flags.maldicion = 0;
            self.info_hechizo(ui)?;
            *b = true;
        }

        if sp.bendicion == 1 {
            self.users[tu as usize].flags.bendicion = 1;
            self.info_hechizo(ui)?;
            *b = true;
        }

        if sp.paraliza == 1 || sp.inmoviliza == 1 {
            if self.no_atacarse(ui, tu) {
                return Ok(());
            }
            if self.users[tu as usize].flags.paralizado == 0 {
                if !self.puede_atacar(ui, tu)? || self.pausa_avisada(ui, tu) {
                    return Ok(());
                }
                self.usuario_atacado_por_usuario(ui, tu)?;
                self.info_hechizo(ui)?;
                *b = true;
                if self.users[tu as usize].invent.anillo_eqp_obj_index == SUPERANILLO {
                    self.write_console_msg(
                        1,
                        tu,
                        " Tu anillo rechaza los efectos del hechizo.",
                        font::FIGHT,
                    );
                    self.write_console_msg(1, ui, " ¡El hechizo no tiene efecto!", font::FIGHT);
                    self.flush_buffer(tu);
                    return Ok(());
                }
                let ip = self.tics_de_paralisis(Paralizador::Usuario(ui), tu, self.tics_de_hechizo(&sp));
                // D-523: entre jugadores sólo se inmoviliza; la parálisis es para las criaturas.
                let inmoviliza = sp.inmoviliza == 1 || self.opts.pelea_niveles_bajos;
                let t = &mut self.users[tu as usize];
                if inmoviliza {
                    t.flags.inmovilizado = 1;
                }
                t.flags.paralizado = 1;
                t.counters.paralisis = ip;
                self.write(tu, &ServerPacket::ParalizeOK);
                self.flush_buffer(tu);
            }
        }

        if sp.remover_paralisis == 1 && sp.auto_lanzar == 1 && self.users[tu as usize].flags.paralizado == 0 {
            self.write_console_msg(1, ui, "No hay nada de qué soltarse: te podés mover.", font::INFO);
        }
        if sp.remover_paralisis == 1 && self.users[tu as usize].flags.paralizado == 1 {
            if self.bloquea_ayuda_criminal(ui, tu, MSG_ARMADA, true)? {
                *b = false;
                return Ok(());
            }
            let t = &mut self.users[tu as usize];
            t.flags.inmovilizado = 0;
            t.flags.paralizado = 0;
            if sp.nivel_maximo > 0 {
                self.empezar_pausa(tu); // D-523: Soltarse, como la poción.
            }
            self.battle_ayuda(ui, tu, 0);
            self.write(tu, &ServerPacket::ParalizeOK);
            self.info_hechizo(ui)?;
            *b = true;
        }

        if sp.remover_estupidez == 1 && self.users[tu as usize].flags.estupidez == 1 {
            if self.bloquea_ayuda_criminal(ui, tu, MSG_ARMADA, false)? {
                *b = false;
                return Ok(());
            }
            self.users[tu as usize].flags.estupidez = 0;
            self.write(tu, &ServerPacket::DumbNoMore);
            self.flush_buffer(tu);
            self.info_hechizo(ui)?;
            *b = true;
        }

        if sp.revivir == 1 {
            if self.users[tu as usize].flags.muerto == 1 {
                if !self.battle_puede_resucitar(ui, tu) {
                    *b = false;
                    return Ok(());
                }
                // En el battle sólo puede ser un compañero: el seguro, que viene puesto, no cuenta.
                if self.users[tu as usize].flags.seguro_resu && !self.en_battle() {
                    self.write_console_msg(
                        1,
                        ui,
                        "¡El espíritu no tiene intenciones de regresar al mundo de los vivos!",
                        font::INFO,
                    );
                    *b = false;
                    return Ok(());
                }
                let tmap = self.users[tu as usize].pos.map;
                if self.map_info(tmap)?.resu_sin_efecto > 0 {
                    self.write_console_msg(
                        1,
                        ui,
                        "¡Revivir no está permitido aqui! Retirate de la Zona si deseas utilizar el Hechizo.",
                        font::INFO,
                    );
                    *b = false;
                    return Ok(());
                }
                {
                    let st = &self.users[ui as usize].stats;
                    if st.max_sta != st.min_sta {
                        self.write_console_msg(
                            1,
                            ui,
                            "No puedes resucitar si no tienes tu barra de energía llena.",
                            font::INFO,
                        );
                        *b = false;
                        return Ok(());
                    }
                }
                let (clase, arma, anillo) = {
                    let u = &self.users[ui as usize];
                    (
                        u.clase,
                        u.invent.weapon_eqp_obj_index,
                        u.invent.anillo_eqp_obj_index,
                    )
                };
                if clase == class::MAGO as i32 {
                    if arma > 0 && self.obj(arma)?.staff_power < sp.need_staff {
                        self.write_console_msg(
                            1,
                            ui,
                            "Necesitas un mejor báculo para este hechizo",
                            font::INFO,
                        );
                        *b = false;
                        return Ok(());
                    }
                } else if !self.opts.instrumentos_v09
                    && ((clase == class::BARDO as i32 && anillo != LAUDMAGICO)
                        || (clase == class::DRUIDA as i32 && anillo != FLAUTAMAGICA))
                {
                    // D-142: con `instrumentos_v09` resucitan sin instrumento, como V0.9.
                    self.write_console_msg(
                        1,
                        ui,
                        "Necesitas un instrumento mágico para devolver la vida",
                        font::INFO,
                    );
                    *b = false;
                    return Ok(());
                }
                // `daño += DañoMagico` del arma: se calcula pero no se usa (modHechizos.bas:888).
                if arma > 0 {
                    self.obj(arma)?;
                }
                if self.bloquea_ayuda_criminal(ui, tu, MSG_ARMADA, true)? {
                    *b = false;
                    return Ok(());
                }
                {
                    let t = &mut self.users[tu as usize];
                    t.stats.min_agu = 0;
                    t.flags.sed = 1;
                    t.stats.min_ham = 0;
                    t.flags.hambre = 1;
                }
                self.write_update_hunger_and_thirst(tu)?;
                self.info_hechizo(ui)?;
                {
                    let t = &mut self.users[tu as usize];
                    t.stats.min_man = 0;
                    t.stats.min_sta = 0;
                }
                if self.opts.hechizos_v09 && sp.resucita == 1 {
                    // D-145: "Resurrección" (54) revive completo, como V0.9
                    // (modHechizos.bas:1031-1041): vida, maná, energía, hambre y sed llenos.
                    let t = &mut self.users[tu as usize];
                    t.stats.min_man = t.stats.max_man;
                    t.stats.min_sta = t.stats.max_sta;
                    t.stats.min_agu = t.stats.max_agu;
                    t.stats.min_ham = t.stats.max_ham;
                    t.flags.sed = 0;
                    t.flags.hambre = 0;
                    t.flags.resucitar_completo = true;
                    self.write_update_hunger_and_thirst(tu)?;
                }
                if self.trigger_zona_pelea(ui, tu) != trigger6::PERMITE
                    && self.users[ui as usize].flags.privilegios & player_type::USER != 0
                {
                    let elv_t = self.nivel_formulas(tu);
                    let st = &mut self.users[ui as usize].stats;
                    st.min_hp = vida_tras_resucitar(st.min_hp, elv_t)?;
                }
                if self.users[ui as usize].stats.min_hp <= 0 {
                    self.user_die(ui);
                    self.write_console_msg(
                        1,
                        ui,
                        "El esfuerzo de resucitar fue demasiado grande",
                        font::INFO,
                    );
                    *b = false;
                } else {
                    self.write_console_msg(
                        1,
                        ui,
                        "El esfuerzo de resucitar te ha debilitado",
                        font::INFO,
                    );
                    *b = true;
                }
                self.revivir_usuario(tu);
            } else {
                *b = false;
            }
        }

        if sp.ceguera == 1 {
            if self.no_atacarse(ui, tu) {
                return Ok(());
            }
            if !self.puede_atacar(ui, tu)? {
                return Ok(());
            }
            self.usuario_atacado_por_usuario(ui, tu)?;
            let d = duracion_ceguera(self.data.server_ini.intervalos.intervalo_paralizado)?;
            let t = &mut self.users[tu as usize];
            t.flags.ceguera = 1;
            t.counters.ceguera = d;
            self.write(tu, &ServerPacket::Blind);
            self.flush_buffer(tu);
            self.info_hechizo(ui)?;
            *b = true;
        }

        if sp.estupidez == 1 {
            if self.no_atacarse(ui, tu) {
                return Ok(());
            }
            if !self.puede_atacar(ui, tu)? {
                return Ok(());
            }
            self.usuario_atacado_por_usuario(ui, tu)?;
            let ip = self.data.server_ini.intervalos.intervalo_paralizado;
            let t = &mut self.users[tu as usize];
            if t.flags.estupidez == 0 {
                t.flags.estupidez = 1;
                // El original usa el contador de ceguera (R-037).
                t.counters.ceguera = ip;
            }
            self.write(tu, &ServerPacket::Dumb);
            self.flush_buffer(tu);
            self.info_hechizo(ui)?;
            *b = true;
        }

        if self.opts.hechizos_v09 && sp.desencantar == 1 {
            if self.bloquea_ayuda_criminal(ui, tu, MSG_ARMADA, false)? {
                *b = false;
                return Ok(());
            }
            if self.desencantar(tu) {
                self.info_hechizo(ui)?;
                self.flush_buffer(tu);
                *b = true;
            } else {
                self.write_console_msg(1, ui, "No hay ningún encantamiento que quitar.", font::INFO);
            }
        }
        Ok(())
    }

    /// `HechizoEstadoNPC` (modHechizos.bas:976).
    pub fn hechizo_estado_npc(&mut self, ni: i16, h: i16, b: &mut bool, ui: i16) -> VbResult<()> {
        self.npc(ni as i32)?;
        let sp = self.hechizo_de(h)?;

        if sp.invisibilidad == 1 {
            self.info_hechizo(ui)?;
            self.npcs[ni as usize].flags.invisible = 1;
            *b = true;
        }
        if sp.envenena != 0 {
            if !self.puede_atacar_npc(ui, ni)? {
                *b = false;
                return Ok(());
            }
            self.npc_atacado(ni, ui)?;
            self.info_hechizo(ui)?;
            let n = &mut self.npcs[ni as usize];
            n.flags.envenenado = n.flags.envenenado.max(intensidad_veneno(sp.envenena));
            n.contadores.veneno_restante = crate::ai_npc::VENENO_NPC_TICS;
            *b = true;
        }
        if sp.cura_veneno == 1 {
            self.info_hechizo(ui)?;
            self.npcs[ni as usize].flags.envenenado = 0;
            *b = true;
        }
        if sp.maldicion == 1 {
            if !self.puede_atacar_npc(ui, ni)? {
                *b = false;
                return Ok(());
            }
            self.npc_atacado(ni, ui)?;
            self.info_hechizo(ui)?;
            self.npcs[ni as usize].flags.maldicion = 1;
            *b = true;
        }
        if sp.remover_maldicion == 1 {
            self.info_hechizo(ui)?;
            self.npcs[ni as usize].flags.maldicion = 0;
            *b = true;
        }
        if sp.bendicion == 1 {
            self.info_hechizo(ui)?;
            self.npcs[ni as usize].flags.bendicion = 1;
            *b = true;
        }
        if sp.paraliza == 1 {
            if !self.npc_inmune_a_paralisis(ni) {
                if !self.puede_atacar_npc(ui, ni)? {
                    *b = false;
                    return Ok(());
                }
                // D-578: el mismo hechizo renueva el tiempo; el otro no se suma.
                if self.npc_ya_quieta(ni) && self.npcs[ni as usize].flags.inmovilizado != 0 {
                    self.write_console_msg(1, ui, "Ya está inmovilizada: esperá a que se le pase.", font::INFO);
                    *b = false;
                    return Ok(());
                }
                self.npc_atacado(ni, ui)?;
                self.info_hechizo(ui)?;
                let ip = self.tics_de_hechizo_npc(&sp);
                let n = &mut self.npcs[ni as usize];
                n.flags.paralizado = 1;
                n.flags.inmovilizado = 0;
                n.contadores.paralisis = ip;
                *b = true;
            } else {
                self.write_console_msg(1, ui, "El NPC es inmune a este hechizo.", font::INFO);
                *b = false;
                return Ok(());
            }
        }
        if sp.remover_paralisis == 1 {
            let (par, inm, amo, tipo) = {
                let n = &self.npcs[ni as usize];
                (
                    n.flags.paralizado,
                    n.flags.inmovilizado,
                    n.maestro_user,
                    n.npc_type,
                )
            };
            if par == 1 || inm == 1 {
                if amo == ui {
                    self.info_hechizo(ui)?;
                    let n = &mut self.npcs[ni as usize];
                    n.flags.paralizado = 0;
                    n.flags.inmovilizado = 0; // D-291: el VB6 dejaba la inmovilización.
                    n.contadores.paralisis = 0;
                    *b = true;
                } else if tipo == npc_type::GUARDIA_REAL as i32
                    || tipo == npc_type::GUARDIAS_CAOS as i32
                {
                    let ok = if tipo == npc_type::GUARDIA_REAL as i32 {
                        self.es_armada(ui)
                    } else {
                        self.es_caos(ui)
                    };
                    if ok {
                        self.info_hechizo(ui)?;
                        let n = &mut self.npcs[ni as usize];
                        n.flags.paralizado = 0;
                        n.flags.inmovilizado = 0;
                        n.contadores.paralisis = 0;
                        *b = true;
                    } else {
                        self.write_console_msg(
                            1,
                            ui,
                            "Solo puedes Remover la Parálisis de los Guardias si perteneces a su facción.",
                            font::INFO,
                        );
                        *b = false;
                    }
                    return Ok(());
                }
            } else {
                self.write_console_msg(1, ui, "Este NPC no esta Paralizado", font::INFO);
                *b = false;
                return Ok(());
            }
        }
        if sp.inmoviliza == 1 {
            if !self.npc_inmune_a_paralisis(ni) {
                if !self.puede_atacar_npc(ui, ni)? {
                    *b = false;
                    return Ok(());
                }
                if self.npc_ya_quieta(ni) && self.npcs[ni as usize].flags.paralizado != 0 {
                    self.write_console_msg(1, ui, "Ya está paralizada: inmovilizar no se suma.", font::INFO);
                    *b = false;
                    return Ok(());
                }
                self.npc_atacado(ni, ui)?;
                let ip = self.tics_de_hechizo_npc(&sp);
                {
                    let n = &mut self.npcs[ni as usize];
                    n.flags.inmovilizado = 1;
                    n.flags.paralizado = 0;
                    n.contadores.paralisis = ip;
                }
                self.info_hechizo(ui)?;
                *b = true;
            } else {
                self.write_console_msg(1, ui, "El NPC es inmune al hechizo.", font::INFO);
            }
        }
        Ok(())
    }

    /// `HechizoPropNPC` más los estados que trae el mismo hechizo (D-291).
    pub fn hechizo_prop_npc(&mut self, h: i16, ni: i16, ui: i16, b: &mut bool) -> VbResult<()> {
        self.hechizo_prop_npc_base(h, ni, ui, b)?;
        if *b {
            let sp = self.hechizo_de(h)?;
            self.estados_de_hechizo_de_dano_npc(&sp, ni);
        }
        Ok(())
    }

    /// `HechizoPropNPC` (modHechizos.bas:1116).
    fn hechizo_prop_npc_base(&mut self, h: i16, ni: i16, ui: i16, b: &mut bool) -> VbResult<()> {
        self.npc(ni as i32)?;
        let sp = self.hechizo_de(h)?;
        let elv = self.nivel_formulas(ui);

        if sp.sube_h_p == 1 {
            let d = self.rng.random_number(sp.min_h_p as i32, sp.max_h_p as i32);
            let d = dano_mas_nivel(d, 3, elv)?;
            self.info_hechizo(ui)?;
            {
                let n = &mut self.npcs[ni as usize];
                n.stats.min_hp = n.stats.min_hp.checked_add(d).ok_or(VbError::Overflow)?;
                if n.stats.min_hp > n.stats.max_hp {
                    n.stats.min_hp = n.stats.max_hp;
                }
            }
            self.write_console_msg(
                1,
                ui,
                &format!("Has curado {d} puntos de salud a la criatura."),
                font::FIGHT,
            );
            *b = true;
        } else if sp.sube_h_p == 2 {
            if !self.puede_atacar_npc(ui, ni)? {
                *b = false;
                return Ok(());
            }
            self.npc_atacado(ni, ui)?;
            let d = self.rng.random_number(sp.min_h_p as i32, sp.max_h_p as i32);
            let mut d = dano_mas_nivel(d, 3, elv)?;
            let arma = self.users[ui as usize].invent.weapon_eqp_obj_index;
            let bonus = if arma > 0 {
                Some(self.obj(arma)?.staff_damage_bonus)
            } else {
                None
            };
            d = dano_arma_vs_npc(d, bonus)?;
            // D-509: anillo que suma a los hechizos.
            d += self.suma_del_anillo(ui, ao_data::objs::efecto_magico::PODER_MAGICO);
            if self.tiene_laud_magico(ui) || self.tiene_flauta_magica(ui) {
                d = dano_laud(d)?;
            }
            // D-440: báculo cazador (`MataFamilia=`) contra su familia de criaturas.
            if let Some(mult) = self.multiplicador_contra_familia(arma, ni) {
                d = crate::combate::dano_contra_familia(d, mult);
            }
            // D-511: ajuste de la clase contra criaturas.
            d = crate::caza::dano_por_factor(d, self.factor_contra_criatura(ui, ni));
            self.info_hechizo(ui)?;
            *b = true;
            let (snd2, npos, def_m) = {
                let n = &self.npcs[ni as usize];
                (n.flags.snd2, n.pos, n.stats.def_m)
            };
            if snd2 > 0 {
                self.play_wave(SendTarget::ToNPCArea, ni, snd2 as i32, npos.x, npos.y);
            }
            d = d.checked_sub(def_m as i32).ok_or(VbError::Overflow)?;
            if d < 0 {
                d = 0;
            }
            self.colgante_al_danar(ui, ni, d.min(self.npcs[ni as usize].stats.min_hp)); // D-551
            {
                let n = &mut self.npcs[ni as usize];
                n.stats.min_hp = n.stats.min_hp.checked_sub(d).ok_or(VbError::Overflow)?;
            }
            self.write_console_msg(
                2,
                ui,
                &format!("¡Le has causado {d} puntos de daño a la criatura!"),
                font::FIGHT,
            );
            self.calcular_dar_exp(ui, ni, d)?;
            if self.npcs[ni as usize].stats.min_hp < 1 {
                self.npcs[ni as usize].stats.min_hp = 0;
                self.muere_npc(ni, ui);
            }
        }
        Ok(())
    }

    /// `InfoHechizo` (modHechizos.bas:1187).
    pub fn info_hechizo(&mut self, ui: i16) -> VbResult<()> {
        let h = self.hechizo_seleccionado(ui)?;
        let sp = self.hechizo_de(h)?;
        self.decir_palabras_magicas(&sp.palabras_magicas, ui);
        let (tu, tn) = {
            let f = &self.users[ui as usize].flags;
            (f.target_user, f.target_npc)
        };
        if tu > 0 {
            self.user(tu as i32)?;
            self.fx_y_particula_pc_orden_info(tu, &sp, SendTarget::ToPCArea, true)?;
        } else if tn > 0 {
            self.npc(tn as i32)?;
            self.fx_y_particula_pc_orden_info(tn, &sp, SendTarget::ToNPCArea, false)?;
        }
        if tu > 0 {
            if ui != tu {
                let (show, tname) = (
                    self.users[ui as usize].show_name,
                    self.users[tu as usize].name.clone(),
                );
                let msg = if show {
                    format!("{} {}", sp.hechizero_msg, tname)
                } else {
                    format!("{} alguien.", sp.hechizero_msg)
                };
                self.write_console_msg(2, ui, &msg, font::FIGHT);
                let uname = self.users[ui as usize].name.clone();
                self.write_console_msg(2, tu, &format!("{uname} {}", sp.target_msg), font::FIGHT);
            } else {
                self.write_console_msg(2, ui, &sp.propio_msg, font::FIGHT);
            }
        } else if tn > 0 {
            self.write_console_msg(
                2,
                ui,
                &format!("{} la criatura.", sp.hechizero_msg),
                font::FIGHT,
            );
        }
        Ok(())
    }

    /// FX → sonido → partícula, en el orden de `InfoHechizo`.
    fn fx_y_particula_pc_orden_info(
        &mut self,
        idx: i16,
        sp: &Hechizo,
        route: SendTarget,
        es_user: bool,
    ) -> VbResult<()> {
        let (ci, pos) = if es_user {
            let u = &self.users[idx as usize];
            (u.ch.char_index, u.pos)
        } else {
            let n = &self.npcs[idx as usize];
            (n.ch.char_index, n.pos)
        };
        if sp.fx_grh != 0 {
            self.send_data(
                route,
                idx,
                &ServerPacket::CreateFX {
                    char_index: ci,
                    fx: sp.fx_grh,
                    fx_loops: sp.loops as i16,
                },
            );
        }
        self.play_wave(route, idx, sp.wav as i32, pos.x, pos.y);
        if sp.particle != 0 {
            self.send_data(
                route,
                idx,
                &ServerPacket::CharParticleCreate {
                    particle: sp.particle,
                    char_index: ci,
                },
            );
        }
        Ok(())
    }

    fn msg_restaurado(&mut self, ui: i16, tc: i16, d: i32, que: &str, verbo: &str) {
        if ui != tc {
            let tname = self.users[tc as usize].name.clone();
            let uname = self.users[ui as usize].name.clone();
            let (v1, v2) = if verbo == "restaurado" {
                ("Le has restaurado", "te ha restaurado")
            } else {
                ("Le has quitado", "te ha quitado")
            };
            self.write_console_msg(
                1,
                ui,
                &format!("{v1} {d} puntos de {que} a {tname}"),
                font::FIGHT,
            );
            self.write_console_msg(
                1,
                tc,
                &format!("{uname} {v2} {d} puntos de {que}."),
                font::FIGHT,
            );
        } else {
            let v = if verbo == "restaurado" {
                "Te has restaurado"
            } else {
                "Te has quitado"
            };
            self.write_console_msg(1, ui, &format!("{v} {d} puntos de {que}."), font::FIGHT);
        }
    }

    /// `HechizoPropUsuario` más los estados que trae el mismo hechizo (D-291).
    pub fn hechizo_prop_usuario(&mut self, ui: i16, b: &mut bool) -> VbResult<()> {
        let tc = self.users[ui as usize].flags.target_user;
        self.hechizo_prop_usuario_base(ui, b)?;
        if *b && tc > 0 && tc != ui {
            let sp = self.hechizo_de(self.hechizo_seleccionado(ui)?)?;
            self.estados_de_hechizo_de_dano_usuario(&sp, tc)?;
        }
        Ok(())
    }

    /// D-291: un hechizo de daño (`Tipo=1`) con `Envenena` o `Ceguera` (Tormenta ácida, Rayo
    /// solar) también envenena o ciega. El VB6 sólo miraba esos campos en los hechizos de estado,
    /// así que el dato no hacía nada. El ataque ya se registró al aplicar el daño.
    fn estados_de_hechizo_de_dano_usuario(
        &mut self,
        sp: &ao_data::spells::Hechizo,
        tu: i16,
    ) -> VbResult<()> {
        if self.users[tu as usize].flags.muerto != 0 {
            return Ok(());
        }
        if sp.envenena != 0 {
            let f = &mut self.users[tu as usize].flags;
            f.envenenado = f.envenenado.max(intensidad_veneno(sp.envenena));
            self.write_console_msg(1, tu, "¡Te han envenenado!", font::FIGHT);
        }
        if sp.ceguera == 1 {
            let d = duracion_ceguera(self.data.server_ini.intervalos.intervalo_paralizado)?;
            let t = &mut self.users[tu as usize];
            t.flags.ceguera = 1;
            t.counters.ceguera = d;
            self.write(tu, &ServerPacket::Blind);
            self.flush_buffer(tu);
        }
        Ok(())
    }

    /// D-291: lo mismo sobre una criatura (sólo el veneno; las criaturas no se ciegan).
    fn estados_de_hechizo_de_dano_npc(&mut self, sp: &ao_data::spells::Hechizo, ni: i16) {
        let n = &mut self.npcs[ni as usize];
        if sp.envenena != 0 && n.flags.npc_active {
            n.flags.envenenado = n.flags.envenenado.max(intensidad_veneno(sp.envenena));
            n.contadores.veneno_restante = crate::ai_npc::VENENO_NPC_TICS;
        }
    }

    /// `HechizoPropUsuario` (modHechizos.bas:1223).
    ///
    /// R-038: los bloques de maná y stamina usan el `daño` que haya quedado de
    /// bloques anteriores (0 si no hubo), como en el original.
    fn hechizo_prop_usuario_base(&mut self, ui: i16, b: &mut bool) -> VbResult<()> {
        let h = self.hechizo_seleccionado(ui)?;
        let tc = self.users[ui as usize].flags.target_user;
        self.user(tc as i32)?;
        let sp = self.hechizo_de(h)?;
        let mut dano: i32 = 0;

        if self.users[tc as usize].flags.muerto != 0 {
            self.write_console_msg(
                1,
                ui,
                "No podés lanzar ese hechizo a un muerto.",
                font::INFO,
            );
            return Ok(());
        }

        // Hambre
        if sp.sube_ham == 1 {
            self.info_hechizo(ui)?;
            dano = self.rng.random_number(sp.min_ham as i32, sp.max_ham as i32);
            {
                let st = &mut self.users[tc as usize].stats;
                st.min_ham = long_to_int(st.min_ham as i32 + dano)?;
                if st.min_ham > st.max_ham {
                    st.min_ham = st.max_ham;
                }
            }
            self.msg_restaurado(ui, tc, dano, "hambre", "restaurado");
            self.write_update_hunger_and_thirst(tc)?;
            *b = true;
        } else if sp.sube_ham == 2 {
            if !self.puede_atacar(ui, tc)? {
                return Ok(());
            }
            if ui != tc {
                self.usuario_atacado_por_usuario(ui, tc)?;
            } else {
                return Ok(());
            }
            self.info_hechizo(ui)?;
            dano = self.rng.random_number(sp.min_ham as i32, sp.max_ham as i32);
            {
                let st = &mut self.users[tc as usize].stats;
                st.min_ham = long_to_int(st.min_ham as i32 - dano)?;
            }
            self.msg_restaurado(ui, tc, dano, "hambre", "quitado");
            *b = true;
            {
                let t = &mut self.users[tc as usize];
                if t.stats.min_ham < 1 {
                    t.stats.min_ham = 0;
                    t.flags.hambre = 1;
                }
            }
            self.write_update_hunger_and_thirst(tc)?;
        }

        // Sed
        if sp.sube_sed == 1 {
            self.info_hechizo(ui)?;
            dano = self.rng.random_number(sp.min_sed as i32, sp.max_sed as i32);
            {
                let st = &mut self.users[tc as usize].stats;
                st.min_agu = long_to_int(st.min_agu as i32 + dano)?;
                if st.min_agu > st.max_agu {
                    st.min_agu = st.max_agu;
                }
            }
            self.write_update_hunger_and_thirst(tc)?;
            self.msg_restaurado(ui, tc, dano, "sed", "restaurado");
            *b = true;
        } else if sp.sube_sed == 2 {
            if !self.puede_atacar(ui, tc)? {
                return Ok(());
            }
            if ui != tc {
                self.usuario_atacado_por_usuario(ui, tc)?;
            }
            self.info_hechizo(ui)?;
            dano = self.rng.random_number(sp.min_sed as i32, sp.max_sed as i32);
            {
                let st = &mut self.users[tc as usize].stats;
                st.min_agu = long_to_int(st.min_agu as i32 - dano)?;
            }
            self.msg_restaurado(ui, tc, dano, "sed", "quitado");
            {
                let t = &mut self.users[tc as usize];
                if t.stats.min_agu < 1 {
                    t.stats.min_agu = 0;
                    t.flags.sed = 1;
                }
            }
            self.write_update_hunger_and_thirst(tc)?;
            *b = true;
        }

        // Agilidad / Fuerza
        for (sube, mn, mx, at) in [
            (
                sp.sube_agilidad,
                sp.min_agilidad,
                sp.max_agilidad,
                attr::AGILIDAD,
            ),
            (sp.sube_fuerza, sp.min_fuerza, sp.max_fuerza, attr::FUERZA),
        ] {
            let idx = (at - 1) as usize;
            if sube == 1 {
                if self.bloquea_ayuda_criminal(ui, tc, MSG_ARMADA, false)? {
                    *b = false;
                    return Ok(());
                }
                self.info_hechizo(ui)?;
                dano = self.rng.random_number(mn as i32, mx as i32);
                let tope = self.tope_atributo(tc, idx, self.users[tc as usize].stats.user_atributos[idx]);
                let t = &mut self.users[tc as usize];
                t.flags.duracion_efecto = 1200;
                // Asignación a Byte: overflow (error 6) fuera de 0..255.
                t.stats.user_atributos[idx] =
                    long_to_byte(t.stats.user_atributos[idx] as i32 + dano)?;
                if t.stats.user_atributos[idx] > MAXATRIBUTOS {
                    t.stats.user_atributos[idx] = MAXATRIBUTOS;
                }
                // D-453: el mismo tope que las pociones (D-084): el doble del atributo
                // original. Sin backup no se topea.
                let orig = t.stats.user_atributos_backup[idx] as i32;
                if self.opts.tope_hechizos_atributo && orig > 0 && t.stats.user_atributos[idx] as i32 > tope {
                    t.stats.user_atributos[idx] = tope.min(255) as u8;
                }
                let v = t.stats.user_atributos[idx];
                if at == attr::AGILIDAD {
                    self.write(tc, &ServerPacket::Agilidad { user_atributos: v });
                    self.users[tc as usize].flags.tomo_pocion = true;
                } else {
                    self.write(tc, &ServerPacket::Fuerza { user_atributos: v });
                    self.users[tc as usize].flags.tomo_pocion = true;
                }
                *b = true;
            } else if sube == 2 {
                if !self.puede_atacar(ui, tc)? {
                    return Ok(());
                }
                if ui != tc {
                    self.usuario_atacado_por_usuario(ui, tc)?;
                }
                self.info_hechizo(ui)?;
                self.users[tc as usize].flags.tomo_pocion = true;
                dano = self.rng.random_number(mn as i32, mx as i32);
                let t = &mut self.users[tc as usize];
                t.flags.duracion_efecto = 700;
                // R-039: un resultado negativo da error 6 antes de llegar al piso. Con
                // `hechizo_defensa` (D-261) se recorta: "Intimidar al espíritu" (82) quita 25
                // a 35 de Fuerza y si no, nunca llega a aplicarse.
                let resto = t.stats.user_atributos[idx] as i32 - dano;
                let resto = if self.opts.hechizo_defensa { resto.max(0) } else { resto };
                t.stats.user_atributos[idx] = long_to_byte(resto)?;
                if t.stats.user_atributos[idx] < MINATRIBUTOS {
                    t.stats.user_atributos[idx] = MINATRIBUTOS;
                }
                let v = t.stats.user_atributos[idx];
                *b = true;
                if at == attr::AGILIDAD {
                    self.write(tc, &ServerPacket::Agilidad { user_atributos: v });
                } else {
                    self.write(tc, &ServerPacket::Fuerza { user_atributos: v });
                }
            }
        }

        // D-261: defensa temporal (`SubeTipo`/`MinDef`/`MaxDef`).
        if self.opts.hechizo_defensa && sp.sube_tipo != 0 && (sp.min_def != 0 || sp.max_def != 0)
        {
            let (a, z) = (sp.min_def.min(sp.max_def), sp.min_def.max(sp.max_def));
            let v = long_to_int(self.rng.random_number(a as i32, z as i32))?;
            if v > 0 {
                if !*b && self.bloquea_ayuda_criminal(ui, tc, MSG_ARMADA, false)? {
                    return Ok(());
                }
            } else if !*b {
                if !self.puede_atacar(ui, tc)? {
                    return Ok(());
                }
                if ui != tc {
                    self.usuario_atacado_por_usuario(ui, tc)?;
                }
            }
            if !*b {
                self.info_hechizo(ui)?;
            }
            let t = &mut self.users[tc as usize].flags;
            t.def_hechizo = v;
            t.def_hechizo_cont = if v > 0 { 1200 } else { 700 };
            let txt = if v > 0 {
                format!("Tu defensa aumentó en {v}.")
            } else {
                format!("Tu defensa bajó en {}.", -v)
            };
            self.write_console_msg(1, tc, &txt, font::INFO);
            *b = true;
        }

        // D-453: resistencia mágica temporal (`ResistenciaMagica`), para el aliado o uno mismo.
        if self.opts.resistencia_magica && sp.resistencia_magica > 0 {
            if !*b {
                if self.bloquea_ayuda_criminal(ui, tc, MSG_ARMADA, false)? {
                    return Ok(());
                }
                self.info_hechizo(ui)?;
            }
            let v = sp.resistencia_magica;
            let t = &mut self.users[tc as usize].flags;
            t.rm_hechizo = v;
            t.rm_hechizo_cont = 1200;
            self.write_console_msg(1, tc, &format!("Tu resistencia mágica aumentó en {v}."), font::INFO);
            *b = true;
        }

        // Salud
        if sp.sube_h_p == 1 {
            if self.users[tc as usize].flags.muerto == 1 {
                self.write_console_msg(1, ui, "¡Está muerto!", font::INFO);
                *b = false;
                return Ok(());
            }
            if self.bloquea_ayuda_criminal(ui, tc, MSG_ARMADA, false)? {
                *b = false;
                return Ok(());
            }
            let elv = self.nivel_formulas(ui);
            dano = self.rng.random_number(sp.min_h_p as i32, sp.max_h_p as i32);
            dano = dano_mas_nivel(dano, 3, elv)?;
            dano = self.battle_cura_por_clase(ui, dano);
            self.info_hechizo(ui)?;
            let antes = self.users[tc as usize].stats.min_hp;
            let hp = {
                let st = &mut self.users[tc as usize].stats;
                st.min_hp = long_to_int(st.min_hp as i32 + dano)?;
                if st.min_hp > st.max_hp {
                    st.min_hp = st.max_hp;
                }
                st.min_hp
            };
            self.write(tc, &ServerPacket::UpdateHP { min_hp: hp });
            if hp > antes {
                self.battle_ayuda(ui, tc, (hp - antes) as i32);
            }
            self.msg_restaurado(ui, tc, dano, "vida", "restaurado");
            *b = true;
            if self.opts.hechizos_v09 && sp.sanacion == 1 {
                self.sanar_estados(tc);
            }
        } else if sp.sube_h_p == 2 {
            if self.no_atacarse(ui, tc) {
                return Ok(());
            }
            let elv = self.nivel_formulas(ui);
            dano = self.rng.random_number(sp.min_h_p as i32, sp.max_h_p as i32);
            dano = dano_mas_nivel(dano, 2, elv)?;
            let (clase, arma) = {
                let u = &self.users[ui as usize];
                (u.clase, u.invent.weapon_eqp_obj_index)
            };
            // D-251: báculos "DM +N" contra usuarios (V0.9), salvo que ya cuente como bonus del
            // báculo del mago (`StaffAffected`, que usa el mismo `CuantoAumento`).
            if !(sp.staff_affected && clase == class::MAGO as i32) {
                dano += self.dano_magico_arma(ui);
            }
            // D-509: anillo que suma a los hechizos.
            dano += self.suma_del_anillo(ui, ao_data::objs::efecto_magico::PODER_MAGICO);
            if sp.staff_affected && clase == class::MAGO as i32 {
                let bonus = if arma > 0 {
                    Some(self.obj(arma)?.staff_damage_bonus)
                } else {
                    None
                };
                dano = dano_baculo_mago(dano, bonus)?;
            }
            if self.tiene_laud_magico(ui) || self.tiene_flauta_magica(ui) {
                dano = dano_laud(dano)?;
            }
            let (t_casco, t_anillo, t_arma) = {
                let inv = &self.users[tc as usize].invent;
                (
                    inv.casco_eqp_obj_index,
                    inv.anillo_eqp_obj_index,
                    inv.weapon_eqp_obj_index,
                )
            };
            for def in [t_casco, t_anillo] {
                if def > 0 {
                    let (mn, mx) = {
                        let o = self.obj(def)?;
                        (o.defensa_magica_min, o.defensa_magica_max)
                    };
                    let r = self.rng.random_number(mn as i32, mx as i32);
                    dano = dano.checked_sub(r).ok_or(VbError::Overflow)?;
                }
            }
            if t_arma > 0 {
                // El arma de la víctima *suma* su DañoMagico (sic).
                let dm = self.obj(t_arma)?.dano_magico;
                dano = dano.checked_add(dm as i32).ok_or(VbError::Overflow)?;
            }
            dano = self.reducir_dano_magico(tc, dano)?;
            // D-450: ventaja del de más nivel (por encima del 50) entre usuarios.
            dano = self.dano_pvp_con_ventaja(ui, tc, dano);
            if dano < 0 {
                dano = 0;
            }
            if !self.puede_atacar(ui, tc)? {
                return Ok(());
            }
            if ui != tc {
                self.usuario_atacado_por_usuario(ui, tc)?;
            }
            self.subir_resistencia(tc)?;
            self.info_hechizo(ui)?;
            let hp = {
                let st = &mut self.users[tc as usize].stats;
                st.min_hp = long_to_int(st.min_hp as i32 - dano)?;
                st.min_hp
            };
            self.battle_dano(ui, tc, dano);
            self.write(tc, &ServerPacket::UpdateHP { min_hp: hp });
            let tname = self.users[tc as usize].name.clone();
            let uname = self.users[ui as usize].name.clone();
            self.write_console_msg(
                1,
                ui,
                &format!("Le has quitado {dano} puntos de vida a {tname}"),
                font::FIGHT,
            );
            self.write_console_msg(
                1,
                tc,
                &format!("{uname} te ha quitado {dano} puntos de vida."),
                font::FIGHT,
            );
            if self.users[tc as usize].stats.min_hp < 1 {
                // Statistics.StoreFrag no portado (D-026).
                self.contar_muerte(tc, ui)?;
                self.users[tc as usize].stats.min_hp = 0;
                self.act_stats(tc, ui);
                self.user_die(tc);
            }
            *b = true;
        }

        // Mana
        if sp.sube_mana == 1 {
            self.info_hechizo(ui)?;
            let v = {
                let st = &mut self.users[tc as usize].stats;
                st.min_man = long_to_int(st.min_man as i32 + dano)?;
                if st.min_man > st.max_man {
                    st.min_man = st.max_man;
                }
                st.min_man
            };
            self.write(tc, &ServerPacket::UpdateMana { min_man: v });
            self.msg_restaurado(ui, tc, dano, "mana", "restaurado");
            *b = true;
        } else if sp.sube_mana == 2 {
            if !self.puede_atacar(ui, tc)? {
                return Ok(());
            }
            if ui != tc {
                self.usuario_atacado_por_usuario(ui, tc)?;
            }
            self.info_hechizo(ui)?;
            self.msg_restaurado(ui, tc, dano, "mana", "quitado");
            let v = {
                let st = &mut self.users[tc as usize].stats;
                st.min_man = long_to_int(st.min_man as i32 - dano)?;
                if st.min_man < 1 {
                    st.min_man = 0;
                }
                st.min_man
            };
            self.write(tc, &ServerPacket::UpdateMana { min_man: v });
            *b = true;
        }

        // Stamina
        if sp.sube_sta == 1 {
            self.info_hechizo(ui)?;
            let v = {
                let st = &mut self.users[tc as usize].stats;
                st.min_sta = long_to_int(st.min_sta as i32 + dano)?;
                if st.min_sta > st.max_sta {
                    st.min_sta = st.max_sta;
                }
                st.min_sta
            };
            self.write(tc, &ServerPacket::UpdateSta { min_sta: v });
            self.msg_restaurado(ui, tc, dano, "vitalidad", "restaurado");
            *b = true;
        } else if sp.sube_sta == 2 {
            if !self.puede_atacar(ui, tc)? {
                return Ok(());
            }
            if ui != tc {
                self.usuario_atacado_por_usuario(ui, tc)?;
            }
            self.info_hechizo(ui)?;
            self.msg_restaurado(ui, tc, dano, "vitalidad", "quitado");
            let v = {
                let st = &mut self.users[tc as usize].stats;
                st.min_sta = long_to_int(st.min_sta as i32 - dano)?;
                if st.min_sta < 1 {
                    st.min_sta = 0;
                }
                st.min_sta
            };
            self.write(tc, &ServerPacket::UpdateSta { min_sta: v });
            *b = true;
        }

        self.flush_buffer(tc);
        Ok(())
    }

    /// `DesplazarHechizo` (modHechizos.bas:1707).
    pub fn desplazar_hechizo(&mut self, ui: i16, dire: i32, cual: i32) {
        if dire != 1 && dire != -1 {
            return;
        }
        let max = ao_data::consts::MAXUSERHECHIZOS as i32;
        if !(1..=max).contains(&cual) {
            return;
        }
        let limite = if dire == 1 { 1 } else { max };
        if cual == limite {
            self.write_console_msg(
                1,
                ui,
                "No puedes mover el hechizo en esa direccion.",
                font::INFO,
            );
            return;
        }
        let otro = if dire == 1 { cual - 1 } else { cual + 1 };
        let u = &mut self.users[ui as usize];
        u.stats
            .user_hechizos
            .swap((cual - 1) as usize, (otro - 1) as usize);
        if u.flags.hechizo > 0 {
            if dire == 1 {
                u.flags.hechizo -= 1;
            } else {
                u.flags.hechizo += 1;
            }
        }
    }
}

/// D-291: fuerza del veneno de un hechizo (`Envenena=1..5`). Multiplica el daño de cada tic.
pub fn intensidad_veneno(envenena: u8) -> u8 {
    envenena.clamp(1, 5)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dano_nivel() {
        // modHechizos.bas:1131 — daño 50, ELV 20: Porcentaje(50, 60) = CLng(30) → 80
        assert_eq!(dano_mas_nivel(50, 3, 20).unwrap(), 80);
        // modHechizos.bas:1505 — PvP: 2 * ELV. daño 33, ELV 13: 33*26/100 = 8.58 → 9 → 42
        assert_eq!(dano_mas_nivel(33, 2, 13).unwrap(), 42);
        // Redondeo bancario: 25*2*1 = 50/100 = 0.5 → 0
        assert_eq!(dano_mas_nivel(25, 2, 1).unwrap(), 25);
    }

    #[test]
    fn arma_contra_npc() {
        // modHechizos.bas:1149 — StaffDamageBonus > 0 suma entero.
        assert_eq!(dano_arma_vs_npc(100, Some(15)).unwrap(), 115);
        // modHechizos.bas:1152 — arma sin bonus: 85 - 8.5 = 76.5 → CLng 76 (bancario)
        assert_eq!(dano_arma_vs_npc(85, Some(0)).unwrap(), 76);
        // modHechizos.bas:1155 — sin arma: 75 - 15 = 60
        assert_eq!(dano_arma_vs_npc(75, None).unwrap(), 60);
        // 77 - 15.4 = 61.6 → 62
        assert_eq!(dano_arma_vs_npc(77, None).unwrap(), 62);
    }

    #[test]
    fn baculo_mago() {
        // modHechizos.bas:1512 — (100 * (30 + 70)) / 100 = 100
        assert_eq!(dano_baculo_mago(100, Some(30)).unwrap(), 100);
        // (45 * 75) / 100 = 33.75 → 34
        assert_eq!(dano_baculo_mago(45, Some(5)).unwrap(), 34);
        // modHechizos.bas:1514 — sin arma: 45 * 0.7 = 31.499999999999996 en Double → 31
        assert_eq!(dano_baculo_mago(45, None).unwrap(), 31);
        // 25 * 0.7 = 17.5 → 18
        assert_eq!(dano_baculo_mago(25, None).unwrap(), 18);
    }

    #[test]
    fn laud() {
        // modHechizos.bas:1520 — 50 * 1.04 = 52
        assert_eq!(dano_laud(50).unwrap(), 52);
        // 100 * 1.04 = 104.00000000000001 → 104
        assert_eq!(dano_laud(100).unwrap(), 104);
    }

    #[test]
    fn resucitar() {
        // modHechizos.bas:930 — 300 HP, resucitado nivel 40: 300 * 0.4 = 120
        assert_eq!(vida_tras_resucitar(300, 40).unwrap(), 120);
        // nivel 67+: factor negativo → vida negativa → UserDie
        assert!(vida_tras_resucitar(100, 70).unwrap() < 0);
        // 15 * (1 - 0.15) = 12.75 → 13
        assert_eq!(vida_tras_resucitar(15, 10).unwrap(), 13);
    }

    #[test]
    fn mana() {
        // modHechizos.bas:416 — druida con flauta: 100 - 25*0.7 = 82.5 → 82 (bancario)
        assert_eq!(mana_tras_lanzar(100, 25, Some(0.7)).unwrap(), 82);
        // modHechizos.bas:455 — mimetismo: 100 - 35*0.5 = 82.5 → 82
        assert_eq!(mana_tras_lanzar(100, 35, Some(0.5)).unwrap(), 82);
        assert_eq!(mana_tras_lanzar(10, 25, None).unwrap(), 0);
        // modHechizos.bas:283 — 17 < 25 * 0.7 (17.5) ⇒ sin maná
        assert!(!mana_suficiente(17, 25, 0.7));
        assert!(mana_suficiente(18, 25, 0.7));
    }

    #[test]
    fn ceguera() {
        // modHechizos.bas:955 — IntervaloParalizado / 3: 100/3 = 33.3 → 33; 50/3 = 16.67 → 17
        assert_eq!(duracion_ceguera(100).unwrap(), 33);
        assert_eq!(duracion_ceguera(50).unwrap(), 17);
    }
}

//! Efectos por usuario que corre `GameTimer_Timer` (frmMain.frm:532) cada
//! 40 ms, más `Intemperie`/`EfectoLluvia` (General.bas:924-955).

use crate::inv::porcentaje;
use crate::send::{font, SendTarget};
use crate::world::World;
use ao_data::consts::{player_type, NUMATRIBUTOS};
use ao_protocol::ServerPacket;
use vb6compat::num::long_to_int;
use vb6compat::{VbError, VbResult};

/// `Nieve` (Declares.bas:219).
pub const NIEVE: &str = "NIEVE";

impl World {
    fn es_user_comun(&self, ui: i16) -> bool {
        self.users[ui as usize].flags.privilegios & player_type::USER != 0
    }

    pub fn write_update_hp(&mut self, ui: i16) {
        let v = self.users[ui as usize].stats.min_hp;
        self.write(ui, &ServerPacket::UpdateHP { min_hp: v });
    }

    fn write_update_sta_efecto(&mut self, ui: i16) {
        let v = self.users[ui as usize].stats.min_sta;
        self.write(ui, &ServerPacket::UpdateSta { min_sta: v });
    }

    /// `HayLava` (General.bas:116).
    pub fn hay_lava(&self, map: i16, x: i16, y: i16) -> bool {
        if map > 0 && map < self.num_maps() + 1 && x > 0 && x < 101 && y > 0 && y < 101 {
            match self.tile(map, x, y) {
                Ok(t) => (5837..=5852).contains(&t.graphic[0]),
                Err(_) => false,
            }
        } else {
            false
        }
    }

    /// `Intemperie` (General.bas:924).
    pub fn intemperie(&self, ui: i16) -> VbResult<bool> {
        let p = self.users[ui as usize].pos;
        if self.map_info(p.map)?.zona != "DUNGEON" {
            let t = self.tile(p.map, p.x, p.y)?.trigger;
            Ok(t != 1 && t != 2 && t != 4)
        } else {
            Ok(false)
        }
    }

    /// `EfectoLluvia` (General.bas:936). Errores ⇒ `LogError`.
    pub fn efecto_lluvia(&mut self, ui: i16) {
        let r = (|| -> VbResult<()> {
            if self.users[ui as usize].flags.user_logged && self.intemperie(ui)? {
                let modifi = porcentaje(self.users[ui as usize].stats.max_sta as i32, 3)?;
                self.quitar_sta(ui, long_to_int(modifi)?)?;
                self.flush_buffer(ui);
            }
            Ok(())
        })();
        if r.is_err() {
            tracing::error!("Error en EfectoLluvia");
        }
    }

    /// `EfectoFrio` (General.bas:968).
    pub fn efecto_frio(&mut self, ui: i16) -> VbResult<()> {
        let intervalo = self.data.server_ini.intervalos.intervalo_frio;
        if self.users[ui as usize].counters.frio < intervalo {
            self.users[ui as usize].counters.frio += 1;
            return Ok(());
        }
        let map = self.users[ui as usize].pos.map;
        if self.map_info(map)?.terreno == NIEVE {
            self.write_console_msg(
                1,
                ui,
                "¡¡Estas muriendo de frio, abrigate o moriras!!.",
                font::INFO,
            );
            let modifi = long_to_int(porcentaje(self.users[ui as usize].stats.max_hp as i32, 5)?)?;
            let st = &mut self.users[ui as usize].stats;
            st.min_hp = st.min_hp.checked_sub(modifi).ok_or(VbError::Overflow)?;
            if st.min_hp < 1 {
                self.write_console_msg(1, ui, "¡¡Has muerto de frio!!.", font::INFO);
                self.users[ui as usize].stats.min_hp = 0;
                self.user_die(ui);
            }
            self.write_update_hp(ui);
        } else {
            let modifi = long_to_int(porcentaje(self.users[ui as usize].stats.max_sta as i32, 5)?)?;
            self.quitar_sta(ui, modifi)?;
            self.write_update_sta_efecto(ui);
        }
        self.users[ui as usize].counters.frio = 0;
        Ok(())
    }

    /// `EfectoLava` (General.bas:997). Usa `IntervaloFrio`.
    pub fn efecto_lava(&mut self, ui: i16) -> VbResult<()> {
        let intervalo = self.data.server_ini.intervalos.intervalo_frio;
        if self.users[ui as usize].counters.lava < intervalo {
            self.users[ui as usize].counters.lava += 1;
            return Ok(());
        }
        let p = self.users[ui as usize].pos;
        if self.hay_lava(p.map, p.x, p.y) {
            self.write_console_msg(
                1,
                ui,
                "¡¡Quitate de la lava, te estás quemando!!.",
                font::INFO,
            );
            let d = porcentaje(self.users[ui as usize].stats.max_hp as i32, 5)?;
            let st = &mut self.users[ui as usize].stats;
            st.min_hp = long_to_int(st.min_hp as i32 - d)?;
            if st.min_hp < 1 {
                self.write_console_msg(1, ui, "¡¡Has muerto quemado!!.", font::INFO);
                self.users[ui as usize].stats.min_hp = 0;
                self.user_die(ui);
            }
            self.write_update_hp(ui);
        }
        self.users[ui as usize].counters.lava = 0;
        Ok(())
    }

    /// `EfectoInvisibilidad` (General.bas:1024).
    pub fn efecto_invisibilidad(&mut self, ui: i16) {
        // D-426: la arcana de los magos dura el doble (`invisibilidad_arcana`).
        let intervalo = self.duracion_invisibilidad(ui);
        // D-509: con el Anillo de Invisibilidad no se termina por tiempo.
        if self.invisibilidad_sostenida(ui) {
            return;
        }
        let u = &mut self.users[ui as usize];
        if u.counters.invisibilidad < intervalo {
            u.counters.invisibilidad += 1;
        } else {
            u.counters.invisibilidad = 0;
            u.flags.invisible = 0;
            u.flags.invisible_arcana = false;
            if u.flags.oculto == 0 {
                let ci = u.ch.char_index;
                self.write_console_msg(1, ui, "Has vuelto a ser visible.", font::INFO);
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

    /// `EfectoCegueEstu` (General.bas:1051).
    pub fn efecto_cegue_estu(&mut self, ui: i16) {
        let u = &mut self.users[ui as usize];
        if u.counters.ceguera > 0 {
            u.counters.ceguera -= 1;
        } else {
            if u.flags.ceguera == 1 {
                u.flags.ceguera = 0;
                self.write(ui, &ServerPacket::BlindNoMore);
            }
            let u = &mut self.users[ui as usize];
            if u.flags.estupidez == 1 {
                u.flags.estupidez = 0;
                self.write(ui, &ServerPacket::DumbNoMore);
            }
        }
    }

    /// `EfectoParalisisUser` (General.bas:1071).
    pub fn efecto_paralisis_user(&mut self, ui: i16) {
        self.paralisis_sin_mana(ui); // D-523
        let u = &mut self.users[ui as usize];
        if u.counters.paralisis > 0 {
            u.counters.paralisis -= 1;
        } else {
            u.flags.paralizado = 0;
            u.flags.inmovilizado = 0;
            self.empezar_pausa(ui, crate::pelea_bajos::PAUSA_MS); // D-523
            self.write(ui, &ServerPacket::ParalizeOK);
        }
    }

    /// `RecStamina` (General.bas:1084). El chequeo de triggers usa `And` y nunca
    /// es verdadero (R-064).
    pub fn rec_stamina(&mut self, ui: i16, enviar: &mut bool, intervalo: i16) -> VbResult<()> {
        if self.energia_en_el_trabajo(ui) {
            return Ok(()); // D-540
        }
        let u = &self.users[ui as usize];
        if u.stats.min_sta < u.stats.max_sta && u.flags.entrenando != 1 {
            if u.counters.sta_counter < intervalo {
                self.users[ui as usize].counters.sta_counter += 1;
            } else {
                *enviar = true;
                self.users[ui as usize].counters.sta_counter = 0;
                if self.users[ui as usize].flags.desnudo != 0 {
                    return Ok(());
                }
                let tope = porcentaje(self.users[ui as usize].stats.max_sta as i32, 5)?;
                let massta = long_to_int(self.rng.random_number(1, tope))?;
                let st = &mut self.users[ui as usize].stats;
                st.min_sta = st.min_sta.checked_add(massta).ok_or(VbError::Overflow)?;
                if st.min_sta > st.max_sta {
                    st.min_sta = st.max_sta;
                }
            }
        }
        Ok(())
    }

    /// `EfectoVeneno` (General.bas:1110).
    pub fn efecto_veneno(&mut self, ui: i16) -> VbResult<()> {
        let intervalo = self.data.server_ini.intervalos.intervalo_veneno;
        if self.users[ui as usize].counters.veneno < intervalo {
            self.users[ui as usize].counters.veneno += 1;
        } else {
            self.write_console_msg(
                1,
                ui,
                "Estás envenenado, si no te curas morirás.",
                font::VENENO,
            );
            self.users[ui as usize].counters.veneno = 0;
            // D-291: el veneno de los hechizos fuertes (`Envenena=2..5`) pega más.
            let fuerza = self.users[ui as usize].flags.envenenado.max(1) as i16;
            let n = self.rng.random_number(1, 5) as i16 * fuerza;
            let st = &mut self.users[ui as usize].stats;
            st.min_hp = st.min_hp.checked_sub(n).ok_or(VbError::Overflow)?;
            if st.min_hp < 1 {
                self.user_die(ui);
            }
            self.write_update_hp(ui);
        }
        Ok(())
    }

    /// `DuracionPociones` (General.bas:1126).
    pub fn duracion_pociones(&mut self, ui: i16) {
        let u = &mut self.users[ui as usize];
        // D-261: defensa de los hechizos `SubeTipo`.
        if u.flags.def_hechizo_cont > 0 {
            u.flags.def_hechizo_cont -= 1;
            if u.flags.def_hechizo_cont == 0 {
                u.flags.def_hechizo = 0;
            }
        }
        // D-453: resistencia mágica de los hechizos `ResistenciaMagica`.
        if u.flags.rm_hechizo_cont > 0 {
            u.flags.rm_hechizo_cont -= 1;
            if u.flags.rm_hechizo_cont == 0 {
                u.flags.rm_hechizo = 0;
            }
        }
        if u.flags.duracion_efecto > 0 {
            u.flags.duracion_efecto -= 1;
            if u.flags.duracion_efecto == 0 {
                u.flags.tomo_pocion = false;
                u.flags.tipo_pocion = 0;
                for i in 0..NUMATRIBUTOS as usize {
                    u.stats.user_atributos[i] = u.stats.user_atributos_backup[i];
                }
                let f = u.stats.user_atributos[0];
                let a = u.stats.user_atributos[1];
                self.write(ui, &ServerPacket::Fuerza { user_atributos: f });
                self.write(ui, &ServerPacket::Agilidad { user_atributos: a });
            }
        }
    }

    /// `HambreYSed` (General.bas:1146). `Not Privilegios And User`: sale si
    /// no tiene el bit de usuario común.
    pub fn hambre_y_sed(&mut self, ui: i16, enviar_ays: &mut bool) {
        if !self.es_user_comun(ui) || self.en_battle() {
            return;
        }
        let iv = self.data.server_ini.intervalos.clone();
        let u = &mut self.users[ui as usize];
        if u.stats.min_agu > 0 {
            if u.counters.agua_counter < iv.intervalo_sed {
                u.counters.agua_counter += 1;
            } else {
                u.counters.agua_counter = 0;
                u.stats.min_agu -= 10;
                if u.stats.min_agu <= 0 {
                    u.stats.min_agu = 0;
                    u.flags.sed = 1;
                }
                *enviar_ays = true;
            }
        }
        if u.stats.min_ham > 0 {
            if u.counters.com_counter < iv.intervalo_hambre {
                u.counters.com_counter += 1;
            } else {
                u.counters.com_counter = 0;
                u.stats.min_ham -= 10;
                if u.stats.min_ham <= 0 {
                    u.stats.min_ham = 0;
                    u.flags.hambre = 1;
                }
                *enviar_ays = true;
            }
        }
    }

    /// `Sanar` (General.bas:1184). Cura según `MaxSta`, no `MaxHP` (R-064).
    pub fn sanar(&mut self, ui: i16, enviar: &mut bool, mut intervalo: i16) -> VbResult<()> {
        // D-505: Anillo de Regeneración (Imperium Clásico `Sanar`, General.bas:1422): 40 % antes.
        if self.anillo_con(ui, ao_data::objs::efecto_magico::ACELERA_VIDA) {
            intervalo -= porcentaje(intervalo as i32, 40)? as i16;
        }
        let u = &self.users[ui as usize];
        if u.stats.min_hp < u.stats.max_hp {
            if u.counters.hp_counter < intervalo {
                self.users[ui as usize].counters.hp_counter += 1;
            } else {
                let tope = porcentaje(u.stats.max_sta as i32, 5)?;
                let mashit = long_to_int(self.rng.random_number(2, tope))?;
                let st = &mut self.users[ui as usize];
                st.counters.hp_counter = 0;
                st.stats.min_hp = st
                    .stats
                    .min_hp
                    .checked_add(mashit)
                    .ok_or(VbError::Overflow)?;
                if st.stats.min_hp > st.stats.max_hp {
                    st.stats.min_hp = st.stats.max_hp;
                }
                self.write_console_msg(1, ui, "Has sanado.", font::INFO);
                *enviar = true;
            }
        }
        Ok(())
    }

    /// Bloque `Sanar` + `RecStamina` (+ fin de descanso) de `GameTimer_Timer`.
    fn regenerar(&mut self, ui: i16) -> VbResult<()> {
        let iv = self.data.server_ini.intervalos.clone();
        let descansar = self.users[ui as usize].flags.descansar;
        let (hp_iv, sta_iv) = if descansar {
            (iv.sana_intervalo_descansar, iv.stamina_intervalo_descansar)
        } else {
            (
                iv.sana_intervalo_sin_descansar,
                iv.stamina_intervalo_sin_descansar,
            )
        };
        let mut enviar = false;
        self.sanar(ui, &mut enviar, hp_iv)?;
        if enviar {
            self.write_update_hp(ui);
            enviar = false;
        }
        self.rec_stamina(ui, &mut enviar, sta_iv)?;
        if enviar {
            self.write_update_sta_efecto(ui);
        }
        if descansar {
            let st = &self.users[ui as usize].stats;
            if st.max_hp == st.min_hp && st.max_sta == st.min_sta {
                self.write(ui, &ServerPacket::RestOK);
                self.write_console_msg(1, ui, "Has terminado de descansar.", font::INFO);
                self.users[ui as usize].flags.descansar = false;
            }
        }
        Ok(())
    }

    /// Cuerpo de `GameTimer_Timer` para un usuario logueado (frmMain.frm:546-650).
    pub fn game_timer_user(&mut self, ui: i16) -> VbResult<()> {
        let p = self.users[ui as usize].pos;
        self.do_tile_events(ui, p.map, p.x, p.y);
        let f = &self.users[ui as usize].flags;
        if f.paralizado == 1 {
            self.efecto_paralisis_user(ui);
        }
        let f = &self.users[ui as usize].flags;
        if f.ceguera == 1 || f.estupidez != 0 {
            self.efecto_cegue_estu(ui);
        }
        if self.users[ui as usize].flags.muerto == 0 {
            let comun = self.es_user_comun(ui);
            if comun {
                self.efecto_lava(ui)?;
            }
            if self.users[ui as usize].flags.desnudo != 0 && comun {
                self.efecto_frio(ui)?;
            }
            if self.users[ui as usize].flags.meditando {
                self.do_meditar(ui)?;
            }
            if self.users[ui as usize].flags.envenenado != 0 && comun {
                self.efecto_veneno(ui)?;
            }
            if self.opts.hechizos_v09 && self.users[ui as usize].flags.metamorfosis == 1 {
                self.efecto_metamorfosis(ui);
            }
            if self.users[ui as usize].flags.admin_invisible != 1 {
                if self.users[ui as usize].flags.invisible == 1 {
                    self.efecto_invisibilidad(ui);
                }
                if self.users[ui as usize].flags.oculto == 1 {
                    self.do_permanecer_oculto(ui);
                }
            }
            self.duracion_pociones(ui);
            self.vencer_habilidad(ui);
            let mut enviar_ays = false;
            self.hambre_y_sed(ui, &mut enviar_ays);
            let f = &self.users[ui as usize].flags;
            if f.hambre == 0 && f.sed == 0 && (!self.lloviendo || !self.intemperie(ui)?) {
                self.regenerar(ui)?;
            }
            if enviar_ays {
                self.write_update_hunger_and_thirst(ui)?;
            }
            if self.users[ui as usize].nro_mascotas > 0 {
                self.tiempo_invocacion(ui)?;
            }
        } else if self.users[ui as usize].flags.resucitando {
            self.do_resucitar(ui)?;
        }
        Ok(())
    }
}

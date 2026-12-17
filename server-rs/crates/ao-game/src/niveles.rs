//! Experiencia, niveles y skills: `CheckUserLevel`, `SubirSkill` y `PuedeApuñalar`
//! (Modulo_UsUaRiOs.bas).

use crate::consts::*;
use crate::send::{font, to_u8, SendTarget};
use crate::world::World;
use ao_data::consts::{attr, class, level_skill, skill, SKILLS_NAMES};
use ao_protocol::ServerPacket;
use vb6compat::num::{cint, clng};
use vb6compat::{VbError, VbResult};

/// Aumento de vida por nivel (parte de `CheckUserLevel`, Modulo_UsUaRiOs.bas:399-446).
/// `aux` es el `RandomNumber(0, 100)` ya tirado. `correccion_013` (D-082, `[compat]
/// distribucion_vida_013`) aplica el arreglo de AO 0.13 (Amraphen, 08/04/2011): el promedio
/// entero usa `DistribucionEnteraVida(1)` y el mago no tiene caso aparte.
pub fn aumento_hp(
    promedio: f64,
    aux: i32,
    es_mago: bool,
    semientera: &[i16; 4],
    entera: &[i16; 5],
    correccion_013: bool,
) -> VbResult<i16> {
    if promedio - promedio.floor() == 0.5 {
        let d1 = semientera[0] as i32;
        let d2 = d1 + semientera[1] as i32;
        let d3 = d2 + semientera[2] as i32;
        if aux <= d1 {
            cint(promedio + 1.5)
        } else if aux <= d2 {
            cint(promedio + 0.5)
        } else if aux <= d3 {
            cint(promedio - 0.5)
        } else {
            cint(promedio - 1.5)
        }
    } else if es_mago && !correccion_013 {
        if aux <= 33 {
            cint(promedio + 1.0)
        } else if aux <= 66 {
            cint(promedio)
        } else {
            cint(promedio - 1.0)
        }
    } else {
        // ⚠ DistVida(1) usa DistribucionSemienteraVida(1) (se replica salvo con D-082).
        let d1 = if correccion_013 {
            entera[0]
        } else {
            semientera[0]
        } as i32;
        let d2 = d1 + entera[1] as i32;
        let d3 = d2 + entera[2] as i32;
        let d4 = d3 + entera[3] as i32;
        if aux <= d1 {
            cint(promedio + 2.0)
        } else if aux <= d2 {
            cint(promedio + 1.0)
        } else if aux <= d3 {
            cint(promedio)
        } else if aux <= d4 {
            cint(promedio - 1.0)
        } else {
            cint(promedio - 2.0)
        }
    }
}

/// `Promedio = ModVida(clase) - (21 - Constitución) * 0.5` (Modulo_UsUaRiOs.bas:412). Con
/// `[compat] constitucion_minima_vida` > 0 (D-076) se usa `max(Constitución, mínimo)`.
pub fn promedio_vida(mod_vida: f64, con: i16, con_minima: i16) -> f64 {
    let con = if con_minima > 0 {
        con.max(con_minima)
    } else {
        con
    };
    mod_vida - (21.0 - con as f64) * 0.5
}

/// Nuevo `ELU` tras subir a `elv` (Modulo_UsUaRiOs.bas:385-398). Devuelve `(elu, reset_exp)`.
pub fn nuevo_elu(elv: u8, elu: i32) -> VbResult<(i32, bool)> {
    let e = elu as f64;
    Ok(if elv < 15 {
        (clng(e * 1.4)?, false)
    } else if elv < 21 {
        (clng(e * 1.35)?, false)
    } else if elv < 33 {
        (clng(e * 1.3)?, false)
    } else if elv < 41 {
        (clng(e * 1.225)?, false)
    } else if elv == 50 {
        (0, true)
    } else {
        (clng(e * 1.25)?, false)
    })
}

/// `(AumentoHIT, AumentoMANA, AumentoSTA)` por clase (Modulo_UsUaRiOs.bas:448-523).
pub fn aumentos_clase(clase: i32, elv: u8, inteligencia: u8) -> VbResult<(i16, i16, i16)> {
    let int = inteligencia as f64;
    let c = clase;
    let r = |x: i32| x == c;
    Ok(
        if r(class::GUERRERO as i32) || r(class::CAZADOR as i32) || r(class::GLADIADOR as i32) {
            (if elv > 35 { 2 } else { 3 }, 0, AUMENTO_ST_DEF)
        } else if r(class::MERCENARIO as i32) {
            (3, 0, AUMENTO_ST_DEF)
        } else if r(class::PALADIN as i32) {
            (
                if elv > 35 { 1 } else { 3 },
                inteligencia as i16,
                AUMENTO_ST_DEF,
            )
        } else if r(class::LADRON as i32) {
            (1, 0, AUMENTO_ST_LADRON)
        } else if r(class::MAGO as i32) {
            (1, cint(2.7 * int)?, AUMENTO_ST_MAGO)
        } else if r(class::LENADOR as i32) {
            (2, 0, AUMENTO_ST_LENADOR)
        } else if r(class::MINERO as i32) {
            (2, 0, AUMENTO_ST_MINERO)
        } else if r(class::PESCADOR as i32) {
            (1, 0, AUMENTO_ST_PESCADOR)
        } else if r(class::CLERIGO as i32) || r(class::BARDO as i32) {
            (2, cint(2.0 * int)?, AUMENTO_ST_DEF)
        } else if r(class::DRUIDA as i32) {
            (2, cint(2.2 * int)?, AUMENTO_ST_DEF)
        } else if r(class::ASESINO as i32) {
            (
                if elv > 35 { 1 } else { 3 },
                cint(0.95 * int)?,
                AUMENTO_ST_DEF,
            )
        } else if r(class::NIGROMANTE as i32) {
            (2, cint(2.4 * int)?, AUMENTO_ST_DEF)
        } else {
            (2, 0, AUMENTO_ST_DEF)
        },
    )
}

fn add_i16(a: i16, b: i16) -> VbResult<i16> {
    a.checked_add(b).ok_or(VbError::Overflow)
}

impl World {
    /// `CheckUserLevel` (Modulo_UsUaRiOs.bas:326). `On Error GoTo Errhandler` ⇒ log.
    pub fn check_user_level(&mut self, ui: i16) {
        if let Err(e) = self.check_user_level_inner(ui) {
            tracing::error!(
                "Error en la subrutina CheckUserLevel - Error : {} - Description : {e}",
                e.number()
            );
        }
    }

    fn check_user_level_inner(&mut self, ui: i16) -> VbResult<()> {
        let mut pts: i16 = 0;
        let was_newbie = self.es_newbie(ui);
        if self.users[ui as usize].stats.elv >= STAT_MAXELV {
            let st = &mut self.users[ui as usize].stats;
            st.exp = 0.0;
            st.elu = 0;
            return Ok(());
        }
        while self.users[ui as usize].stats.exp >= self.users[ui as usize].stats.elu as f64 {
            if self.users[ui as usize].stats.elv >= STAT_MAXELV {
                let st = &mut self.users[ui as usize].stats;
                st.exp = 0.0;
                st.elu = 0;
                return Ok(());
            }
            // Statistics.UserLevelUp: sólo escribe logs\statistics.log (no portado, D-026).
            let pos = self.users[ui as usize].pos;
            self.play_wave_pc_area(ui, snd::NIVEL, pos.x, pos.y);
            self.write_console_msg(1, ui, "¡Has subido de nivel!", font::INFO);
            if self.users[ui as usize].stats.elv == 1 {
                pts = 10;
            } else {
                pts = add_i16(pts, 5)?;
            }
            {
                let st = &mut self.users[ui as usize].stats;
                st.elv = st.elv.checked_add(1).ok_or(VbError::Overflow)?;
                st.exp -= st.elu as f64;
                let (elu, reset) = nuevo_elu(st.elv, st.elu)?;
                st.elu = elu;
                if reset {
                    st.exp = 0.0;
                }
            }
            if self.users[ui as usize].stats.elv > 50 {
                self.write_console_msg(
                    1,
                    ui,
                    "Servidor>Ya no Seguiras Obteniendo Bonificaciones ya eres Nivel 50.",
                    font::INFO,
                );
                self.write_update_user_stats(ui)?;
                return Ok(());
            }
            let (clase, con, int, elv) = {
                let u = &self.users[ui as usize];
                (
                    u.clase,
                    u.stats.user_atributos[(attr::CONSTITUCION - 1) as usize],
                    u.stats.user_atributos[(attr::INTELIGENCIA - 1) as usize],
                    u.stats.elv,
                )
            };
            let mod_vida = *self
                .data
                .balance
                .mod_vida
                .get((clase - 1) as usize)
                .ok_or(VbError::SubscriptOutOfRange)?;
            let promedio = promedio_vida(mod_vida, con as i16, self.opts.constitucion_minima_vida);
            let aux = self.rng.random_number(0, 100);
            let mut aumento_hp = aumento_hp(
                promedio,
                aux,
                clase == class::MAGO as i32,
                &self.data.balance.distribucion_semientera_vida,
                &self.data.balance.distribucion_entera_vida,
                self.opts.distribucion_vida_013,
            )?;
            // D-067: con Constitución baja el VB6 da aumentos negativos (un mago con
            // Constitución 6 pierde vida en promedio). Con la opción activa, piso mínimo.
            if self.opts.vida_minima_por_nivel > 0 && aumento_hp < self.opts.vida_minima_por_nivel {
                aumento_hp = self.opts.vida_minima_por_nivel;
            }
            let (aumento_hit, aumento_mana, aumento_sta) = aumentos_clase(clase, elv, int)?;
            {
                let st = &mut self.users[ui as usize].stats;
                st.max_hp = add_i16(st.max_hp, aumento_hp)?;
                if st.max_hp > STAT_MAXHP {
                    st.max_hp = STAT_MAXHP;
                }
                st.max_sta = add_i16(st.max_sta, aumento_sta)?;
                if st.max_sta > STAT_MAXSTA {
                    st.max_sta = STAT_MAXSTA;
                }
                st.max_man = add_i16(st.max_man, aumento_mana)?;
                if st.max_man > STAT_MAXMAN {
                    st.max_man = STAT_MAXMAN;
                }
                let tope = if st.elv < 36 {
                    STAT_MAXHIT_UNDER36
                } else {
                    STAT_MAXHIT_OVER36
                };
                st.max_hit = add_i16(st.max_hit, aumento_hit)?;
                if st.max_hit > tope {
                    st.max_hit = tope;
                }
                st.min_hit = add_i16(st.min_hit, aumento_hit)?;
                if st.min_hit > tope {
                    st.min_hit = tope;
                }
            }
            if aumento_hp > 0 {
                self.write_console_msg(
                    1,
                    ui,
                    &format!("Has ganado {aumento_hp} puntos de vida."),
                    font::INFO,
                );
            }
            if aumento_sta > 0 {
                self.write_console_msg(
                    1,
                    ui,
                    &format!("Has ganado {aumento_sta} puntos de vitalidad."),
                    font::INFO,
                );
            }
            if aumento_mana > 0 {
                self.write_console_msg(
                    1,
                    ui,
                    &format!("Has ganado {aumento_mana} puntos de magia."),
                    font::INFO,
                );
            }
            if aumento_hit > 0 {
                self.write_console_msg(
                    1,
                    ui,
                    &format!("Tu golpe máximo aumentó en {aumento_hit} puntos."),
                    font::INFO,
                );
                self.write_console_msg(
                    1,
                    ui,
                    &format!("Tu golpe minimo aumentó en {aumento_hit} puntos."),
                    font::INFO,
                );
            }
            let t = {
                let u = &self.users[ui as usize];
                format!(
                    "{} paso a nivel {} gano HP: {aumento_hp}",
                    u.name, u.stats.elv
                )
            };
            self.log_desarrollo(&t);
            {
                let u = &mut self.users[ui as usize];
                u.stats.min_hp = u.stats.max_hp;
            }
            self.actualizar_suma_niveles_elevados(ui)?;
            if self.users[ui as usize].stats.elv == 25 {
                let gi = self.users[ui as usize].guild_index;
                if gi > 0 {
                    let al = self.guild_alignment(gi);
                    if al == "Legión oscura" || al == "Armada Real" {
                        let name = self.users[ui as usize].name.clone();
                        self.m_echar_miembro_de_clan(-1, &name)?;
                        self.send_data(
                            SendTarget::ToGuildMembers,
                            gi,
                            &ServerPacket::ConsoleMsg {
                                console: 1,
                                chat: format!("{name} deja el clan."),
                                font_index: font::GUILD,
                            },
                        );
                        self.write_console_msg(
                            1,
                            ui,
                            "¡Ya tienes la madurez suficiente como para decidir bajo que estandarte pelearás! Por esta razón, hasta tanto no te enlistes en la Facción bajo la cual tu clan está alineado, estarás excluído del mismo.",
                            font::GUILD,
                        );
                    }
                }
            }
        }
        if !self.es_newbie(ui) && was_newbie {
            self.quitar_newbie_obj(ui)?;
            let map = self.users[ui as usize].pos.map;
            if vb6compat::strings::ucase(&self.map_info(map)?.restringir) == "NEWBIE" {
                // Inalcanzable salvo que la ciudad de destino sea también NEWBIE:
                // `QuitarNewbieObj` ya sacó al usuario del mapa. D-098: misma ciudad.
                let d = if self.opts.newbie_a_su_ciudad {
                    self.ciudad_hogar(ui)
                } else {
                    ao_data::maps::WorldPos {
                        map: 1,
                        x: 50,
                        y: 50,
                    }
                };
                self.warp_user_char(ui, d.map, d.x, d.y, true)?;
                self.write_console_msg(1, ui, "Debes abandonar el Dungeon Newbie.", font::INFO);
            }
        }
        if pts > 0 {
            self.flush_buffer(ui);
            let st = &mut self.users[ui as usize].stats;
            st.skill_pts = add_i16(st.skill_pts, pts)?;
            self.write_console_msg(
                1,
                ui,
                &format!("Has ganado un total de {pts} skillpoints."),
                font::INFO,
            );
        }
        self.write_update_user_stats(ui)?;
        Ok(())
    }

    /// `WriteUpdateExp` (Protocol.bas): `Exp` (Double) → Long.
    pub fn write_update_exp(&mut self, ui: i16) -> VbResult<()> {
        let exp = clng(self.users[ui as usize].stats.exp)?;
        self.write(ui, &ServerPacket::UpdateExp { exp });
        Ok(())
    }

    /// `SubirSkill` (Modulo_UsUaRiOs.bas:1050). Sin `On Error`.
    pub fn subir_skill(&mut self, ui: i16, sk: u8) -> VbResult<()> {
        let (hambre, sed, valor, elv) = {
            let u = &self.users[ui as usize];
            let v = *u
                .stats
                .user_skills
                .get((sk as usize).wrapping_sub(1))
                .ok_or(VbError::SubscriptOutOfRange)?;
            (u.flags.hambre, u.flags.sed, v, u.stats.elv)
        };
        if hambre != 0 || sed != 0 {
            return Ok(());
        }
        if valor == MAXSKILLPOINTS {
            return Ok(());
        }
        let lvl = elv.min(STAT_MAXELV);
        if valor as i16 >= level_skill(lvl) {
            return Ok(());
        }
        let mut prob = prob_subir_skill(lvl);
        // D-428: Comercio sube 5 veces más seguido (1 en 5–10 en vez de 1 en 25–50 por compra o
        // venta); el tope por nivel (`level_skill`) sigue igual.
        if sk == skill::COMERCIAR && self.opts.comercio_sube_rapido {
            prob = (prob / 5).max(7);
        }
        if self.rng.random_number(1, prob) == 7 {
            let nuevo = {
                let s = &mut self.users[ui as usize].stats.user_skills[(sk - 1) as usize];
                *s = s.checked_add(1).ok_or(VbError::Overflow)?;
                *s
            };
            self.write_console_msg(
                1,
                ui,
                &format!(
                    "¡Has mejorado tu skill {} en un punto!. Ahora tienes {nuevo} pts.",
                    SKILLS_NAMES[(sk - 1) as usize]
                ),
                font::INFO,
            );
            {
                let st = &mut self.users[ui as usize].stats;
                st.exp += 50.0;
                if st.exp > MAXEXP {
                    st.exp = MAXEXP;
                }
            }
            self.write_console_msg(1, ui, "¡Has ganado 50 puntos de experiencia!", font::FIGHT);
            self.write_update_exp(ui)?;
            self.check_user_level(ui);
        }
        Ok(())
    }

    /// `PuedeApuñalar` (Modulo_UsUaRiOs.bas:1040).
    pub fn puede_apunalar(&self, ui: i16) -> VbResult<bool> {
        let u = &self.users[ui as usize];
        let w = u.invent.weapon_eqp_obj_index;
        if w > 0 && self.obj(w)?.apunala == 1 {
            return Ok(
                u.stats.user_skills[(skill::APUNALAR - 1) as usize] >= MIN_APUNALAR
                    || u.clase == class::ASESINO as i32,
            );
        }
        Ok(false)
    }

    /// `SendData(ToPCArea, ui, PrepareMessageChatOverHead(...))` de uso frecuente.
    pub fn chat_over_head_area(&mut self, ui: i16, msg: &str, char_index: i16, color: i32) {
        self.send_data(
            SendTarget::ToPCArea,
            ui,
            &ServerPacket::ChatOverHead {
                chat: msg.to_string(),
                char_index,
                red: to_u8(color & 0xFF),
                green: to_u8((color >> 8) & 0xFF),
                blue: to_u8((color >> 16) & 0xFF),
            },
        );
    }
}

/// Probabilidad `1/Prob` de `SubirSkill` según nivel (Modulo_UsUaRiOs.bas:1066-1076).
pub fn prob_subir_skill(lvl: u8) -> i32 {
    if lvl <= 3 {
        25
    } else if lvl < 6 {
        35
    } else if lvl < 10 {
        40
    } else if lvl < 20 {
        45
    } else {
        50
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Modulo_UsUaRiOs.bas:385-398: ELU crece ×1.4 hasta nivel 14, ×1.35 hasta 20, ...
    #[test]
    fn elu_por_nivel() {
        // Nivel 1 → 2 con ELU inicial 300: 300 * 1.4 = 420.
        assert_eq!(nuevo_elu(2, 300).unwrap(), (420, false));
        // 15: ×1.35. 1000 * 1.35 = 1350.
        assert_eq!(nuevo_elu(15, 1000).unwrap(), (1350, false));
        // 21..32: ×1.3; 33..40: ×1.225 (CLng banker's: 1000*1.225 = 1225 exacto).
        assert_eq!(nuevo_elu(21, 1001).unwrap(), (1301, false)); // 1301.3
        assert_eq!(nuevo_elu(33, 2).unwrap(), (2, false)); // 2.45 → 2
        assert_eq!(nuevo_elu(50, 12345).unwrap(), (0, true));
        assert_eq!(nuevo_elu(41, 10).unwrap(), (12, false)); // 12.5 → 12 (banker's)
        assert_eq!(nuevo_elu(14, 5).unwrap(), (7, false)); // 7.0
    }

    /// Modulo_UsUaRiOs.bas:403-446 con distribuciones de Balance.dat (S=25×4, E=20×5).
    #[test]
    fn aumento_hp_distribuciones() {
        let s = [25i16; 4];
        let e = [20i16; 5];
        // Promedio semientero 9.5: aux ≤25 → 11, ≤50 → 10, ≤75 → 9, resto 8.
        assert_eq!(aumento_hp(9.5, 25, false, &s, &e, false).unwrap(), 11);
        assert_eq!(aumento_hp(9.5, 26, false, &s, &e, false).unwrap(), 10);
        assert_eq!(aumento_hp(9.5, 75, false, &s, &e, false).unwrap(), 9);
        assert_eq!(aumento_hp(9.5, 100, false, &s, &e, false).unwrap(), 8);
        // Entero 10, no mago: DistVida(1) = S(1) = 25 (bug replicado), luego +20 c/u.
        assert_eq!(aumento_hp(10.0, 25, false, &s, &e, false).unwrap(), 12);
        assert_eq!(aumento_hp(10.0, 45, false, &s, &e, false).unwrap(), 11);
        assert_eq!(aumento_hp(10.0, 65, false, &s, &e, false).unwrap(), 10);
        assert_eq!(aumento_hp(10.0, 85, false, &s, &e, false).unwrap(), 9);
        assert_eq!(aumento_hp(10.0, 86, false, &s, &e, false).unwrap(), 8);
        // Mago entero: tercios.
        assert_eq!(aumento_hp(7.0, 33, true, &s, &e, false).unwrap(), 8);
        assert_eq!(aumento_hp(7.0, 66, true, &s, &e, false).unwrap(), 7);
        assert_eq!(aumento_hp(7.0, 67, true, &s, &e, false).unwrap(), 6);
    }

    /// D-082: corrección de AO 0.13 (ao-server Modulo_UsUaRiOs.bas:663) con las distribuciones
    /// de `datos-editados/Dat/Balance.dat`: E = 10/20/40/20/10, S = 10/40/40/10. El VB6 de CoverAO
    /// (Modulo_UsUaRiOs.bas:436-445) usa `DistribucionSemienteraVida(1)` y tercios para el mago.
    #[test]
    fn aumento_hp_correccion_013() {
        let s = [10i16, 40, 40, 10];
        let e = [10i16, 20, 40, 20, 10];
        // Entero 10: aux ≤10 → 12, ≤30 → 11, ≤70 → 10, ≤90 → 9, resto 8.
        assert_eq!(aumento_hp(10.0, 10, false, &s, &e, true).unwrap(), 12);
        assert_eq!(aumento_hp(10.0, 11, false, &s, &e, true).unwrap(), 11);
        assert_eq!(aumento_hp(10.0, 30, false, &s, &e, true).unwrap(), 11);
        assert_eq!(aumento_hp(10.0, 70, false, &s, &e, true).unwrap(), 10);
        assert_eq!(aumento_hp(10.0, 90, false, &s, &e, true).unwrap(), 9);
        assert_eq!(aumento_hp(10.0, 91, false, &s, &e, true).unwrap(), 8);
        // Sin la corrección el primer tramo es S(1) = 10 igual, pero con S = 25 cambia:
        // aux 20 da +2 en el VB6 (DistVida(1) = 25) y +1 con la corrección (E(1) = 20).
        let s25 = [25i16; 4];
        let e20 = [20i16; 5];
        assert_eq!(aumento_hp(10.0, 21, false, &s25, &e20, false).unwrap(), 12);
        assert_eq!(aumento_hp(10.0, 21, false, &s25, &e20, true).unwrap(), 11);
        // El mago usa la misma tabla: promedio entero 4 (ModVida 7, Constitución 15).
        assert_eq!(aumento_hp(4.0, 50, true, &s, &e, true).unwrap(), 4);
        assert_eq!(aumento_hp(4.0, 95, true, &s, &e, true).unwrap(), 2);
        assert_eq!(aumento_hp(4.0, 95, true, &s, &e, false).unwrap(), 3);
        // Semientero 4.5 (mago Con ≤ 16 con D-076): 6 / 5 / 4 / 3 con 10/40/40/10.
        assert_eq!(aumento_hp(4.5, 10, true, &s, &e, true).unwrap(), 6);
        assert_eq!(aumento_hp(4.5, 50, true, &s, &e, true).unwrap(), 5);
        assert_eq!(aumento_hp(4.5, 90, true, &s, &e, true).unwrap(), 4);
        assert_eq!(aumento_hp(4.5, 91, true, &s, &e, true).unwrap(), 3);
    }

    /// Modulo_UsUaRiOs.bas:448-523: AumentoMANA con CInt (banker's).
    #[test]
    fn aumentos_por_clase() {
        // Mago, Int 18: 2.7*18 = 48.6 → 49.
        assert_eq!(
            aumentos_clase(class::MAGO as i32, 10, 18).unwrap(),
            (1, 49, AUMENTO_ST_MAGO)
        );
        // Asesino Int 18: 0.95*18 = 17.1 → 17; ELV>35 → HIT 1.
        assert_eq!(
            aumentos_clase(class::ASESINO as i32, 36, 18).unwrap(),
            (1, 17, AUMENTO_ST_DEF)
        );
        // Druida Int 15: 2.2*15 = 33.0.
        assert_eq!(aumentos_clase(class::DRUIDA as i32, 1, 15).unwrap().1, 33);
        // Guerrero ELV ≤ 35: HIT 3.
        assert_eq!(
            aumentos_clase(class::GUERRERO as i32, 35, 18).unwrap(),
            (3, 0, AUMENTO_ST_DEF)
        );
    }

    /// Modulo_UsUaRiOs.bas:1066-1076.
    #[test]
    fn prob_skill() {
        assert_eq!(prob_subir_skill(3), 25);
        assert_eq!(prob_subir_skill(4), 35);
        assert_eq!(prob_subir_skill(6), 40);
        assert_eq!(prob_subir_skill(19), 45);
        assert_eq!(prob_subir_skill(50), 50);
    }
}

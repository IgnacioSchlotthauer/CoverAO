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

/// D-450 (`[compat] nivel_maximo_60`): nivel máximo con la opción (sin ella, `STAT_MAXELV` = 50).
pub const NIVEL_MAXIMO_60: u8 = 60;
/// D-450: nivel desde el que subir no da nada (vida, maná, energía, golpe ni skillpoints) y tope
/// del nivel que cuentan las fórmulas (evasión, ataque, daño de hechizos, ...).
pub const NIVEL_TOPE_STATS: u8 = 50;
/// D-450: tope de experiencia con la opción. El `MAXEXP` del VB6 (199.999.999) no alcanza para
/// pasar del 51 (el ELU del 51 al 52 es 247.681.705); la experiencia viaja como `Long`.
pub const MAXEXP_60: f64 = 2_000_000_000.0;

/// D-450: ventaja en PvP del de más nivel, en %: `pct` por cada nivel de diferencia contando sólo
/// los niveles por encima de 50 del más alto (55 contra 50 → 5 niveles; 60 contra 45 → 10;
/// 52 contra 51 → 1), con tope `tope`. 0 si el más alto no pasa de 50.
pub fn ventaja_nivel_pct(nivel_alto: u8, nivel_bajo: u8, pct: i16, tope: i16) -> i32 {
    if nivel_alto <= nivel_bajo || nivel_alto <= NIVEL_TOPE_STATS {
        return 0;
    }
    let niveles = (nivel_alto - nivel_bajo.max(NIVEL_TOPE_STATS)) as i32;
    (niveles * pct.max(0) as i32).min(tope.max(0) as i32)
}

/// D-450: aplica la ventaja de nivel a un golpe o hechizo entre usuarios (después de la fórmula
/// de siempre): `+v %` si pega el de más nivel, `-v %` si lo recibe. Redondea al entero más
/// cercano y no baja de 1 un daño que era positivo.
pub fn dano_con_ventaja_nivel(dano: i32, nivel_atacante: u8, nivel_victima: u8, pct: i16, tope: i16) -> i32 {
    if dano <= 0 {
        return dano;
    }
    let mas = ventaja_nivel_pct(nivel_atacante, nivel_victima, pct, tope);
    let menos = ventaja_nivel_pct(nivel_victima, nivel_atacante, pct, tope);
    let v = mas - menos;
    if v == 0 {
        return dano;
    }
    let r = (dano as f64 * (100 + v) as f64 / 100.0).round() as i32;
    r.max(1)
}

/// Nuevo `ELU` tras subir a `elv` (Modulo_UsUaRiOs.bas:385-398). Devuelve `(elu, reset_exp)`.
/// `nivel_max` es 50 en el VB6; con `nivel_maximo_60` (D-450) la curva sigue con el mismo
/// × 1,25 de los niveles 41–49 hasta el 60.
pub fn nuevo_elu(elv: u8, elu: i32, nivel_max: u8) -> VbResult<(i32, bool)> {
    let e = elu as f64;
    Ok(if elv < 15 {
        (clng(e * 1.4)?, false)
    } else if elv < 21 {
        (clng(e * 1.35)?, false)
    } else if elv < 33 {
        (clng(e * 1.3)?, false)
    } else if elv < 41 {
        (clng(e * 1.225)?, false)
    } else if elv == nivel_max {
        (0, true)
    } else {
        (clng(e * 1.25)?, false)
    })
}

/// D-450: `ELU` de quien está en el nivel `elv` (la cadena de `nuevo_elu` desde los 300 del
/// nivel 1). En el nivel máximo es 0.
pub fn elu_de_nivel(elv: u8, nivel_max: u8) -> i32 {
    let mut elu = 300;
    for n in 2..=elv {
        match nuevo_elu(n, elu, nivel_max) {
            Ok((e, _)) => elu = e,
            Err(_) => return 0,
        }
    }
    elu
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
    /// Nivel máximo: 50 (`STAT_MAXELV`, VB6) o 60 con `[compat] nivel_maximo_60` (D-450).
    pub fn nivel_maximo(&self) -> u8 {
        if self.opts.nivel_maximo_60 {
            NIVEL_MAXIMO_60
        } else {
            STAT_MAXELV
        }
    }

    /// D-504: por cuánto se multiplica el `GiveEXP` de las criaturas (200 en el VB6,
    /// `[INIT] MultiplicadorExperiencia` de Server.ini).
    pub fn multiplicador_exp(&self) -> f64 {
        match self.data.server_ini.multiplicador_exp {
            m if m > 0.0 => m,
            _ => ao_data::server_ini::EXPERIENCIA_VB6,
        }
    }

    /// D-506: por cuánto se multiplica el `GiveGLD` de las criaturas (40 en el VB6,
    /// `[INIT] MultiplicadorOro` de Server.ini).
    pub fn multiplicador_oro(&self) -> f64 {
        match self.data.server_ini.multiplicador_oro {
            m if m > 0.0 => m,
            _ => ao_data::server_ini::ORO_VB6,
        }
    }

    /// D-532: el nivel de la criatura para `DesnivelLibre` y `Grupo2`…`Grupo5` de `Niveles.dat`.
    /// `None` = no cuentan: con los jefes (hace falta un grupo y tardan en volver).
    pub fn nivel_que_cuenta(&self, n: &crate::npc::Npc) -> Option<f64> {
        (n.flags.reaparece_min <= 0)
            .then(|| ao_data::drop_global::nivel_criatura(n.stats.max_hp, n.stats.max_hit as i32))
    }

    /// D-532: qué parte de la experiencia de una criatura de nivel `criatura` le toca a alguien
    /// de nivel `elv`; 1 sin `Niveles.dat`.
    pub fn factor_desnivel(&self, criatura: f64, elv: u8) -> f64 {
        self.data.niveles.as_ref().map_or(1.0, |n| n.factor_desnivel(criatura, elv))
    }

    /// Lo que cobra `ui`, sin grupo, por `exp` de una criatura.
    pub fn exp_por_desnivel(&self, ui: i16, criatura: Option<f64>, exp: i32) -> VbResult<i32> {
        match criatura.map(|c| self.factor_desnivel(c, self.users[ui as usize].stats.elv)) {
            Some(f) if f < 1.0 => clng(exp as f64 * f),
            _ => Ok(exp),
        }
    }

    /// Experiencia que pide el nivel `elv`: la de `Dat/Niveles.dat` (D-506) o, sin el archivo, la
    /// del VB6. 0 en el nivel máximo.
    pub fn elu_nivel(&self, elv: u8) -> i32 {
        let nivel_max = self.nivel_maximo();
        if elv >= nivel_max {
            return 0;
        }
        self.data
            .niveles
            .as_ref()
            .and_then(|n| n.elu(elv.max(1)))
            .unwrap_or_else(|| elu_de_nivel(elv, nivel_max))
    }

    /// Tope de experiencia acumulada: `MAXEXP` del VB6 o `MAXEXP_60` con la opción (D-450).
    pub fn max_exp(&self) -> f64 {
        if self.opts.nivel_maximo_60 {
            MAXEXP_60
        } else {
            MAXEXP
        }
    }

    /// D-450: nivel que usan las fórmulas que crecen con el nivel (poder de ataque y evasión,
    /// daño y curación de hechizos, nudillos, vida mínima, poción de maná, resucitar): del 51 al
    /// 60 cuentan como 50. Sin la opción nadie pasa de 50 y es el nivel de siempre.
    pub fn nivel_formulas(&self, ui: i16) -> u8 {
        let elv = self.users[ui as usize].stats.elv;
        if self.opts.nivel_maximo_60 {
            elv.min(NIVEL_TOPE_STATS)
        } else {
            elv
        }
    }

    /// D-450: daño de un golpe (cuerpo a cuerpo, a distancia) o hechizo de `atacante` a
    /// `victima` (los dos usuarios) con la ventaja de nivel. Sin la opción, igual.
    pub fn dano_pvp_con_ventaja(&self, atacante: i16, victima: i16, dano: i32) -> i32 {
        let dano = self.battle_dano_por_clase(atacante, victima, dano);
        if !self.opts.nivel_maximo_60 || atacante == victima {
            return dano;
        }
        dano_con_ventaja_nivel(
            dano,
            self.users[atacante as usize].stats.elv,
            self.users[victima as usize].stats.elv,
            self.opts.ventaja_nivel_pct,
            self.opts.ventaja_nivel_tope,
        )
    }

    /// D-450: un personaje que llegó al 50 sin la opción tiene `ELU` 0 (el VB6 lo pone así en el
    /// tope); con `nivel_maximo_60` se le pone el del nivel para que no suba de golpe al 60.
    ///
    /// D-506: con `Dat/Niveles.dat`, el que guarda el `ELU` de otra curva pasa al de ésta y
    /// conserva el porcentaje que llevaba del nivel.
    pub fn reparar_elu(&mut self, ui: i16) {
        if self.data.niveles.is_some() {
            let elv = self.users[ui as usize].stats.elv;
            if elv < 1 || elv >= self.nivel_maximo() {
                return;
            }
            let nuevo = self.elu_nivel(elv);
            let st = &mut self.users[ui as usize].stats;
            if st.elu != nuevo {
                let llevaba = if st.elu > 0 { (st.exp / st.elu as f64).clamp(0.0, 1.0) } else { 0.0 };
                st.exp = (llevaba * nuevo as f64).floor();
                st.elu = nuevo;
            }
            return;
        }
        if !self.opts.nivel_maximo_60 {
            return;
        }
        let nivel_max = self.nivel_maximo();
        let st = &mut self.users[ui as usize].stats;
        if st.elv >= 1 && st.elv < nivel_max && st.elu <= 0 {
            st.elu = elu_de_nivel(st.elv, nivel_max);
        }
    }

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
        let nivel_max = self.nivel_maximo();
        self.reparar_elu(ui);
        if self.users[ui as usize].stats.elv >= nivel_max {
            let st = &mut self.users[ui as usize].stats;
            st.exp = 0.0;
            st.elu = 0;
            return Ok(());
        }
        while self.users[ui as usize].stats.exp >= self.users[ui as usize].stats.elu as f64 {
            if self.users[ui as usize].stats.elv >= nivel_max {
                let st = &mut self.users[ui as usize].stats;
                st.exp = 0.0;
                st.elu = 0;
                // R-034: el VB6 sale sin dar los skillpoints ni mandar los stats. D-450: con la
                // opción se sigue (skillpoints del tramo hasta el 50 y `UpdateUserStats`).
                if self.opts.nivel_maximo_60 {
                    break;
                }
                return Ok(());
            }
            // Statistics.UserLevelUp: sólo escribe logs\statistics.log (no portado, D-026).
            let pos = self.users[ui as usize].pos;
            self.play_wave_pc_area(ui, snd::NIVEL, pos.x, pos.y);
            self.write_console_msg(1, ui, "¡Has subido de nivel!", font::INFO);
            // D-450: del 50 en adelante (con `nivel_maximo_60`) no se gana nada al subir, ni
            // skillpoints: sólo la ventaja contra los de menor nivel en PvP.
            let sin_bonificaciones = self.opts.nivel_maximo_60
                && self.users[ui as usize].stats.elv >= NIVEL_TOPE_STATS;
            if self.users[ui as usize].stats.elv == 1 {
                pts = 10;
            } else if !sin_bonificaciones {
                pts = add_i16(pts, 5)?;
            }
            {
                let st = &mut self.users[ui as usize].stats;
                st.elv = st.elv.checked_add(1).ok_or(VbError::Overflow)?;
                st.exp -= st.elu as f64;
                let (elu, reset) = nuevo_elu(st.elv, st.elu, nivel_max)?;
                st.elu = elu;
                if reset {
                    st.exp = 0.0;
                }
            }
            if self.data.niveles.is_some() {
                let elu = self.elu_nivel(self.users[ui as usize].stats.elv);
                self.users[ui as usize].stats.elu = elu;
            }
            if sin_bonificaciones {
                let elv = self.users[ui as usize].stats.elv;
                self.write_console_msg(
                    1,
                    ui,
                    &format!(
                        "Llegaste al nivel {elv}. Desde el 50 subir no da vida, maná, energía, golpe ni skillpoints: das y recibís un poco menos de daño contra los de menor nivel."
                    ),
                    font::INFO,
                );
                let t = {
                    let u = &self.users[ui as usize];
                    format!("{} paso a nivel {} (sin bonificaciones)", u.name, u.stats.elv)
                };
                self.log_desarrollo(&t);
                self.actualizar_suma_niveles_elevados(ui)?;
                continue;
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
            self.clan_avisar_nivel_de_ejercito(ui)?;
            if self.users[ui as usize].stats.elv == 25 {
                let gi = self.users[ui as usize].guild_index;
                // D-612: con los clanes de los ejércitos, el que está adentro ya es de ese ejército.
                if gi > 0 && !self.opts.clanes_de_faccion {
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
        // D-505: lo que suma el anillo no cuenta para el tope (si no, con el anillo puesto la
        // skill no subía).
        let valor = if self.opts.efectos_anillos { valor.saturating_sub(self.bonus_skill_anillo(ui, sk)) } else { valor };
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
        prob = self.prob_al_ritmo_del_nivel(sk, valor, lvl, prob); // D-552
        // D-505: Pendiente del Experto: `CuantoAumento` % más de probabilidad (Imperium Clásico
        // `SubirSkill`, Modulo_UsUaRiOs.bas:1461: más experiencia de skill por intento).
        if self.anillo_con(ui, ao_data::objs::efecto_magico::EXPERTO) {
            let mas = self.obj(self.users[ui as usize].invent.anillo_eqp_obj_index)?.cuanto_aumento as i32;
            prob = (prob * 100 / (100 + mas.max(0))).max(7);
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
                let tope_exp = self.max_exp();
                let st = &mut self.users[ui as usize].stats;
                st.exp += 50.0;
                if st.exp > tope_exp {
                    st.exp = tope_exp;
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
        assert_eq!(nuevo_elu(2, 300, 50).unwrap(), (420, false));
        // 15: ×1.35. 1000 * 1.35 = 1350.
        assert_eq!(nuevo_elu(15, 1000, 50).unwrap(), (1350, false));
        // 21..32: ×1.3; 33..40: ×1.225 (CLng banker's: 1000*1.225 = 1225 exacto).
        assert_eq!(nuevo_elu(21, 1001, 50).unwrap(), (1301, false)); // 1301.3
        assert_eq!(nuevo_elu(33, 2, 50).unwrap(), (2, false)); // 2.45 → 2
        assert_eq!(nuevo_elu(50, 12345, 50).unwrap(), (0, true));
        assert_eq!(nuevo_elu(41, 10, 50).unwrap(), (12, false)); // 12.5 → 12 (banker's)
        assert_eq!(nuevo_elu(14, 5, 50).unwrap(), (7, false)); // 7.0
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

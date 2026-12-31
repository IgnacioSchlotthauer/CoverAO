//! SistemaCombate.bas: golpes cuerpo a cuerpo y a distancia entre usuarios y NPCs.

use crate::consts::*;
use crate::npc::tipo_ai;
use crate::party::Origen;
use crate::pelea_bajos::Paralizador;
use crate::send::{font, to_u8, SendTarget};
use crate::protocol::VB_YELLOW;
use crate::usuarios::{chat_over_head, VB_RED};
use crate::world::World;
use ao_data::consts::{
    attr, class, npc_type, obj_type as ot, player_type, skill, trigger, MAXMASCOTAS,
    X_MAX_MAP_SIZE, X_MIN_MAP_SIZE, Y_MAX_MAP_SIZE, Y_MIN_MAP_SIZE,
};
use ao_data::objs::Potenciador;
use ao_protocol::ServerPacket;
use vb6compat::num::{cint, clng, fix, long_to_int};
use vb6compat::{VbError, VbResult};

/// `MAXDISTANCIAARCO` (SistemaCombate.bas:39).
pub const MAXDISTANCIAARCO: i32 = 18;

/// `MinimoInt` (SistemaCombate.bas:42): los parámetros son `ByVal Integer` (CInt implícito).
pub fn minimo_int(a: f64, b: f64) -> VbResult<i16> {
    let (a, b) = (cint(a)?, cint(b)?);
    Ok(if a > b { b } else { a })
}

/// `MaximoInt` (SistemaCombate.bas:50).
pub fn maximo_int(a: f64, b: f64) -> VbResult<i16> {
    let (a, b) = (cint(a)?, cint(b)?);
    Ok(if a > b { a } else { b })
}

/// `MaximoInt(10, MinimoInt(90, 50 + (ataque - evasion) * 0.4))`: chance de impacto.
pub fn prob_exito(ataque: i32, evasion: i32) -> VbResult<i32> {
    let dif = ataque.checked_sub(evasion).ok_or(VbError::Overflow)?;
    let inner = minimo_int(90.0, 50.0 + dif as f64 * 0.4)?;
    Ok(maximo_int(10.0, inner as f64)? as i32)
}

/// `MaximoInt(10, MinimoInt(90, 100 * def / (def + tac)))`: chance de rechazo con escudo.
/// `0 / 0` en VB6 es el error 6 (Overflow).
pub fn prob_rechazo(def: i32, tac: i32) -> VbResult<i32> {
    let den = def + tac;
    if den == 0 {
        return Err(if def == 0 {
            VbError::Overflow
        } else {
            VbError::DivisionByZero
        });
    }
    let v = (100 * def) as f64 / den as f64;
    let inner = minimo_int(90.0, v)?;
    Ok(maximo_int(10.0, inner as f64)? as i32)
}

/// Bonus de nivel `2.5 * MaximoInt(ELV - 12, 0)`.
fn bonus_nivel(elv: u8) -> VbResult<f64> {
    Ok(2.5 * maximo_int(elv as f64 - 12.0, 0.0)? as f64)
}

/// `PoderEvasion` (SistemaCombate.bas:62).
pub fn poder_evasion(tacticas: u8, agilidad: u8, elv: u8, evasion: f64) -> VbResult<i32> {
    let tac = tacticas as f64;
    let l_temp = clng((tac + tac / 33.0 * agilidad as f64) * evasion)?;
    clng(l_temp as f64 + bonus_nivel(elv)?)
}

/// `PoderEvasionEscudo` (SistemaCombate.bas:58).
pub fn poder_evasion_escudo(defensa_escudos: u8, evasion: f64) -> VbResult<i32> {
    clng(defensa_escudos as f64 * evasion / 2.0)
}

/// `PoderAtaqueArma`/`PoderAtaqueProyectil`/`PoderAtaqueWrestling` (SistemaCombate.bas:73-130):
/// misma forma con el skill y el modificador de clase correspondientes.
pub fn poder_ataque(sk: u8, agilidad: u8, elv: u8, modif: f64) -> VbResult<i32> {
    let s = sk as f64;
    let a = agilidad as f64;
    let temp = if sk < 31 {
        clng(s * modif)?
    } else if sk < 61 {
        clng((s + a) * modif)?
    } else if sk < 91 {
        clng((s + 2.0 * a) * modif)?
    } else {
        clng((s + 3.0 * a) * modif)?
    };
    clng(temp as f64 + bonus_nivel(elv)?)
}

/// D-440: el daño de un golpe de arma cazadora contra su familia: `d × mult / 100`
/// (redondeando para abajo, como `\` del VB6 con enteros positivos).
pub fn dano_contra_familia(d: i32, mult: i32) -> i32 {
    (d as i64 * mult as i64 / 100).clamp(i32::MIN as i64, i32::MAX as i64) as i32
}

/// Fórmula final de `CalcularDaño` (SistemaCombate.bas:296). `ModifClase` es `Single`.
pub fn formula_dano(
    dano_arma: i32,
    dano_max_arma: i32,
    fuerza: u8,
    dano_usuario: i32,
    modif_clase: f32,
) -> VbResult<i32> {
    let extra = maximo_int(0.0, fuerza as f64 - 15.0)? as f64;
    let base = 3.0 * dano_arma as f64 + (dano_max_arma as f64 / 5.0) * extra + dano_usuario as f64;
    clng(base * modif_clase as f64)
}

/// Fórmula de corte de meditación de `NpcDaño` (SistemaCombate.bas:420): `r` = RandomNumber(0,5).
pub fn umbral_meditacion(min_hp: i16, inteligencia: u8, meditar: u8, r: i32) -> f64 {
    fix(
        min_hp as f64 / 100.0 * inteligencia as f64 * meditar as f64 / 100.0 * 12.0
            / (r + 7) as f64,
    )
}

/// `CalcularDarExp`: `CLng(ElDaño * (GiveEXP / MaxHP))`.
pub fn exp_por_dano(dano: i32, give_exp: i32, max_hp: i32) -> VbResult<i32> {
    clng(dano as f64 * (give_exp as f64 / max_hp as f64))
}

/// D-594: lo que hace un golpe entre jugadores según dónde pega, en porcentaje: más en la cabeza y menos en las piernas.
/// Las seis partes salen igual de seguido y el promedio es 100, así que no cambia lo que pega cada clase.
pub fn porciento_por_parte(lugar: i32) -> i32 {
    match lugar {
        partes_cuerpo::CABEZA => 130,
        partes_cuerpo::TORSO => 106,
        partes_cuerpo::BRAZO_DERECHO | partes_cuerpo::BRAZO_IZQUIERDO => 94,
        _ => 88,
    }
}

/// `Suerte` de `DoApuñalar` (Trabajo.bas:1182-1195).
pub fn suerte_apunalar(clase: i32, sk: u8) -> VbResult<i16> {
    let s = sk as f64;
    let v = if clase == class::ASESINO as i32 {
        ((0.00003 * s - 0.002) * s + 0.098) * s + 4.25
    } else if clase == class::CLERIGO as i32 || clase == class::PALADIN as i32 {
        ((0.000003 * s + 0.0006) * s + 0.0107) * s + 4.93
    } else if clase == class::BARDO as i32 {
        ((0.000002 * s + 0.0002) * s + 0.032) * s + 4.81
    } else {
        0.0361 * s + 4.39
    };
    cint(v.floor())
}

/// `Suerte` de `Desarmar` (Trabajo.bas:1496-1529).
pub fn suerte_desarmar(artes: u8) -> i32 {
    match artes {
        0..=10 => 35,
        11..=20 => 30,
        21..=30 => 28,
        31..=40 => 24,
        41..=50 => 22,
        51..=60 => 20,
        61..=70 => 18,
        71..=80 => 15,
        81..=90 => 10,
        91..=99 => 7,
        100 => 5,
        _ => 0,
    }
}

impl World {
    fn mod_clase(&self, ui: i16) -> VbResult<ao_data::balance::ModClase> {
        let c = self.users[ui as usize].clase;
        if !(1..=ao_data::consts::NUMCLASES as i32).contains(&c) {
            return Err(VbError::SubscriptOutOfRange);
        }
        Ok(*self.data.balance.mod_clase(c as u8))
    }

    pub(crate) fn skill_of(&self, ui: i16, sk: u8) -> u8 {
        self.skill_efectiva(ui, sk)
    }

    fn agilidad(&self, ui: i16) -> u8 {
        self.users[ui as usize].stats.user_atributos[(attr::AGILIDAD - 1) as usize]
    }

    /// `PoderEvasion(UserIndex)`.
    pub fn user_poder_evasion(&self, ui: i16) -> VbResult<i32> {
        let m = self.mod_clase(ui)?;
        poder_evasion(
            self.skill_of(ui, skill::TACTICAS),
            self.agilidad(ui),
            self.nivel_formulas(ui),
            m.evasion,
        )
    }

    /// `PoderEvasionEscudo(UserIndex)`.
    pub fn user_poder_evasion_escudo(&self, ui: i16) -> VbResult<i32> {
        let m = self.mod_clase(ui)?;
        poder_evasion_escudo(self.skill_of(ui, skill::DEFENSA_ESCUDOS), m.evasion)
    }

    /// Poder de ataque según el arma equipada y el skill que se entrena.
    fn poder_ataque_actual(&self, ui: i16) -> VbResult<(i32, u8)> {
        let m = self.mod_clase(ui)?;
        let arma = self.users[ui as usize].invent.weapon_eqp_obj_index;
        let elv = self.nivel_formulas(ui);
        let agi = self.agilidad(ui);
        Ok(if arma > 0 {
            if self.arrojadiza(arma) {
                // D-165: `PoderAtaqueArpon` de V0.9 con la skill Armas Arrojadizas.
                (
                    poder_ataque(
                        self.skill_of(ui, skill::ARROJADIZAS),
                        agi,
                        elv,
                        m.ataque_proyectiles,
                    )?,
                    skill::ARROJADIZAS,
                )
            } else if self.obj(arma)?.proyectil == 1 {
                (
                    poder_ataque(
                        self.skill_of(ui, skill::PROYECTILES),
                        agi,
                        elv,
                        m.ataque_proyectiles,
                    )?,
                    skill::PROYECTILES,
                )
            } else {
                (
                    poder_ataque(self.skill_of(ui, skill::ARMAS), agi, elv, m.ataque_armas)?,
                    skill::ARMAS,
                )
            }
        } else {
            (
                poder_ataque(self.skill_of(ui, skill::ARTES), agi, elv, m.ataque_armas)?,
                skill::ARTES,
            )
        })
    }

    /// `WriteChatOverHead(ui, texto, charindex, vbRed)`.
    pub(crate) fn write_dano_over_head(&mut self, ui: i16, dano: i32, char_index: i16) {
        let s = if dano > 145 {
            format!("¡{dano}!")
        } else {
            dano.to_string()
        };
        self.write(ui, &chat_over_head(&s, char_index, VB_RED));
    }

    /// D-574: una puñalada, en amarillo y con el total del golpe. El número del
    /// golpe común se tapa: sobre cada cabeza entra uno solo.
    fn write_golpe_especial(&mut self, ui: i16, total: i32, char_index: i16) {
        self.write(ui, &chat_over_head(&format!("¡{total}!"), char_index, VB_YELLOW));
    }

    /// `UserImpactoNpc` (SistemaCombate.bas:132).
    pub fn user_impacto_npc(&mut self, ui: i16, ni: i16) -> VbResult<bool> {
        let (poder, sk) = self.poder_ataque_actual(ui)?;
        let mut prob = prob_exito(poder, self.npc(ni as i32)?.poder_evasion)?;
        if self.users[ui as usize].flags.privilegios > player_type::USER {
            prob = 95;
        }
        let ok = (self.rng.random_number(1, 100) <= prob) | self.golpe_seguro(ui);
        if ok {
            self.subir_skill(ui, sk)?;
        }
        Ok(ok)
    }

    /// `NpcImpacto` (SistemaCombate.bas:163).
    pub fn npc_impacto(&mut self, ni: i16, ui: i16) -> VbResult<bool> {
        let mut user_evasion = self.user_poder_evasion(ui)?;
        let npc_poder = self.npc(ni as i32)?.poder_ataque;
        let escudo = self.user_poder_evasion_escudo(ui)?;
        let tac = self.skill_of(ui, skill::TACTICAS) as i32;
        let def = self.skill_of(ui, skill::DEFENSA_ESCUDOS) as i32;
        let tiene_escudo = self.users[ui as usize].invent.escudo_eqp_obj_index > 0;
        if tiene_escudo {
            user_evasion += escudo;
        }
        let prob = self.con_esquiva(ui, prob_exito(npc_poder, user_evasion)?);
        let impacto = self.rng.random_number(1, 100) <= prob;
        if tiene_escudo && !impacto && def + tac > 0 {
            let pr = prob_rechazo(def, tac)?;
            if self.rng.random_number(1, 100) <= pr {
                let p = self.users[ui as usize].pos;
                self.play_wave_pc_area(ui, snd::ESCUDO, p.x, p.y);
                self.write(ui, &ServerPacket::BlockedWithShieldUser);
                self.subir_skill(ui, skill::DEFENSA_ESCUDOS)?;
            }
        }
        Ok(impacto)
    }

    /// `CalcularDaño` (SistemaCombate.bas:212). `ni = 0` ⇒ ataca a un usuario.
    pub fn calcular_dano(&mut self, ui: i16, ni: i16) -> VbResult<i32> {
        let m = self.mod_clase(ui)?;
        let (weapon, municion, nudi, min_hit, max_hit, fuerza) = {
            let u = &self.users[ui as usize];
            (
                u.invent.weapon_eqp_obj_index,
                u.invent.municion_eqp_obj_index,
                u.invent.nudi_eqp_index,
                u.stats.min_hit,
                u.stats.max_hit,
                u.stats.user_atributos[(attr::FUERZA - 1) as usize],
            )
        };
        let modif: f32;
        let mut dano_arma: i32 = 0;
        let mut dano_max: i32 = 0;
        if weapon > 0 {
            let arma = self.obj(weapon)?.clone();
            if arma.proyectil == 1 {
                modif = m.dano_proyectiles as f32;
                dano_arma = self
                    .rng
                    .random_number(arma.min_hit as i32, arma.max_hit as i32);
                dano_max = arma.max_hit as i32;
                if arma.municion == 1 {
                    let p = self.obj(municion)?.clone();
                    dano_arma += self.rng.random_number(p.min_hit as i32, p.max_hit as i32);
                }
            } else {
                modif = m.dano_armas as f32;
                // D-440: con `armas_contra_familias` la Espada Mata Dragones es un arma cazadora
                // más (`MataFamilia=Dragon` en obj.dat): pega su golpe a todos y multiplica
                // contra los dragones (abajo), en vez de 1 a todo lo que no es `NpcType=6`.
                if weapon == ESPADA_MATA_DRAGONES_INDEX && !self.opts.armas_contra_familias {
                    if ni > 0 && self.npc(ni as i32)?.npc_type == npc_type::DRAGON as i32 {
                        dano_arma = self
                            .rng
                            .random_number(arma.min_hit as i32, arma.max_hit as i32);
                        dano_max = arma.max_hit as i32;
                    } else {
                        dano_arma = 1;
                        dano_max = 1;
                    }
                } else {
                    dano_arma = self
                        .rng
                        .random_number(arma.min_hit as i32, arma.max_hit as i32);
                    dano_max = arma.max_hit as i32;
                }
            }
        } else {
            modif = m.dano_wrestling as f32;
            if nudi > 0 {
                let arma = self.obj(nudi)?.clone();
                dano_arma = self
                    .rng
                    .random_number(arma.min_hit as i32, arma.max_hit as i32);
                dano_max = arma.max_hit as i32;
            }
            dano_arma += self.rng.random_number(1, 3);
            dano_max += 3;
        }
        let dano_usuario = self.rng.random_number(min_hit as i32, max_hit as i32);
        // matoDragon siempre es False en este código.
        let mut d = formula_dano(dano_arma, dano_max, fuerza, dano_usuario, modif)?;
        // D-440: arma cazadora contra su familia de criaturas.
        if weapon > 0 {
            if let Some(mult) = self.multiplicador_contra_familia(weapon, ni) {
                d = dano_contra_familia(d, mult);
            }
        }
        // D-511 y D-512: ajuste de la clase y manuales de caza, sólo contra criaturas.
        d = crate::caza::dano_por_factor(d, self.factor_contra_criatura(ui, ni));
        // D-251: anillo `AumentaGolpe` contra NPC (V0.9 `CalcularDaño`).
        // D-509: y el que suma contra todos.
        Ok(d + self.golpe_magico_vs_npc(ui, ni) + self.suma_del_anillo(ui, ao_data::objs::efecto_magico::GOLPE))
    }

    /// D-440 (`[compat] armas_contra_familias`): si el objeto `oi` (arma o báculo equipado) es
    /// cazador (`MataFamilia=`) y el NPC `ni` es de esa familia (`Familia=` en NPCs.dat), el
    /// multiplicador en % (`MultiplicadorFamilia=`, 100 si falta). `None` con la opción apagada,
    /// contra usuarios (`ni <= 0`) o contra otra familia.
    pub fn multiplicador_contra_familia(&self, oi: i16, ni: i16) -> Option<i32> {
        if !self.opts.armas_contra_familias || oi <= 0 || ni <= 0 {
            return None;
        }
        let o = self.obj(oi).ok()?;
        if o.mata_familia == 0 {
            return None;
        }
        let n = self.npcs.get(ni as usize)?;
        if n.familia != o.mata_familia {
            return None;
        }
        Some(if o.multiplicador_familia > 0 { o.multiplicador_familia as i32 } else { 100 })
    }

    /// Daño extra por barco y montura del atacante (`UserDañoNpc`, `UsuarioAtacaPuesto`).
    fn dano_extra_montura_barco(&mut self, ui: i16, mut dano: i32) -> VbResult<i32> {
        let (nav, barco, mont, montura) = {
            let u = &self.users[ui as usize];
            (
                u.flags.navegando,
                u.invent.barco_obj_index,
                u.flags.montando,
                u.invent.montura_obj_index,
            )
        };
        if nav == 1 && barco > 0 {
            let o = self.obj(barco)?;
            let (a, b) = (o.min_hit as i32, o.max_hit as i32);
            dano += self.rng.random_number(a, b);
        }
        if mont == 1 {
            let o = self.obj(montura)?;
            let (a, b) = (o.min_hit as i32, o.max_hit as i32);
            dano += self.rng.random_number(a, b);
        }
        Ok(dano)
    }

    /// `UserDañoNpc` (SistemaCombate.bas:304).
    pub fn user_dano_npc(&mut self, ui: i16, ni: i16) -> VbResult<()> {
        let mut dano = self.calcular_dano(ui, ni)?;
        dano = self.dano_extra_montura_barco(ui, dano)?;
        dano += self.fuego_del_anillo(ui); // D-505
        dano -= self.def_perforada(ui, self.npc(ni as i32)?.stats.def as i32); // D-644
        if dano < 0 {
            dano = 0;
        }
        dano = self.habilidad_golpe_npc(ui, dano); // D-627
        self.write(ui, &ServerPacket::UserHitNPC { damage: dano });
        let ci = self.users[ui as usize].ch.char_index;
        self.write_dano_over_head(ui, dano, ci);
        let real = self.criatura_pierde_vida(ui, ni, dano)?;
        self.colgante_al_danar(ui, ni, real); // D-551
        self.robar_vida(ui, real);
        self.robar_vida_con_el_arma(ui, ni, real);
        let donde = self.npcs[ni as usize].pos;
        if self.npcs[ni as usize].stats.min_hp > 0 && self.puede_apunalar(ui)? {
            self.do_apunalar(ui, ni, 0, long_to_int(dano)?)?;
            self.subir_skill(ui, skill::APUNALAR)?;
        }
        self.criatura_sin_vida(ui, ni)?;
        self.golpe_en_area(ui, ni, donde, dano) // D-635
    }

    /// La experiencia y la vida que saca un golpe. Devuelve cuánta vida le quedaba de la que sacó.
    pub(crate) fn criatura_pierde_vida(&mut self, ui: i16, ni: i16, dano: i32) -> VbResult<i32> {
        self.calcular_dar_exp(ui, ni, dano)?;
        let n = &mut self.npcs[ni as usize];
        let real = dano.min(n.stats.min_hp);
        n.stats.min_hp = n.stats.min_hp.checked_sub(dano).ok_or(VbError::Overflow)?;
        Ok(real)
    }

    /// Si `ui` la dejó sin vida, muere.
    pub(crate) fn criatura_sin_vida(&mut self, ui: i16, ni: i16) -> VbResult<()> {
        if self.npcs[ni as usize].stats.min_hp <= 0 {
            let n = &self.npcs[ni as usize];
            if n.npc_type == npc_type::DRAGON as i32 && n.stats.max_hp > 100000 {
                let t = format!("{} mató un dragón", self.users[ui as usize].name);
                self.log_desarrollo(&t);
            }
            for j in 0..MAXMASCOTAS as usize {
                let m = self.users[ui as usize].mascotas_index[j];
                if m > 0 && self.npc(m as i32)?.target_npc == ni as i32 {
                    let mn = &mut self.npcs[m as usize];
                    mn.target_npc = 0;
                    mn.movement = tipo_ai::SIGUE_AMO;
                }
            }
            self.muere_npc(ni, ui);
        }
        Ok(())
    }

    /// `NpcDaño` (SistemaCombate.bas:362).
    pub fn npc_dano(&mut self, ni: i16, ui: i16) -> VbResult<()> {
        let (min, max) = {
            let n = self.npc(ni as i32)?;
            (n.stats.min_hit as i32, n.stats.max_hit as i32)
        };
        let mut dano: i16 = long_to_int(self.rng.random_number(min, max))?;
        let mut defbarco: i16 = 0;
        let mut defmontura: i16 = 0;
        let mut absorbido: i16 = 0;
        let (nav, barco, mont, montura, casco, armour, escudo) = {
            let u = &self.users[ui as usize];
            (
                u.flags.navegando,
                u.invent.barco_obj_index,
                u.flags.montando,
                u.invent.montura_obj_index,
                u.invent.casco_eqp_obj_index,
                u.invent.armour_eqp_obj_index,
                u.invent.escudo_eqp_obj_index,
            )
        };
        if nav == 1 && barco > 0 {
            let o = self.obj(barco)?;
            let (a, b) = (o.min_def as i32, o.max_def as i32);
            defbarco = long_to_int(self.rng.random_number(a, b))?;
        }
        if mont == 1 {
            let o = self.obj(montura)?;
            let (a, b) = (o.min_def as i32, o.max_def as i32);
            defmontura = long_to_int(self.rng.random_number(a, b))?;
        }
        let lugar = self
            .rng
            .random_number(partes_cuerpo::CABEZA, partes_cuerpo::TORSO);
        if lugar == partes_cuerpo::CABEZA {
            if casco > 0 {
                let o = self.obj(casco)?;
                let (a, b) = (o.min_def as i32, o.max_def as i32);
                absorbido = long_to_int(self.rng.random_number(a, b))?;
            }
        } else if armour > 0 {
            let o = self.obj(armour)?.clone();
            if escudo != 0 {
                let o2 = self.obj(escudo)?;
                let a = o.min_def as i32 + o2.min_def as i32;
                let b = o.max_def as i32 + o2.max_def as i32;
                absorbido = long_to_int(self.rng.random_number(a, b))?;
            } else {
                absorbido =
                    long_to_int(self.rng.random_number(o.min_def as i32, o.max_def as i32))?;
            }
        }
        absorbido = absorbido.checked_add(defbarco).ok_or(VbError::Overflow)?;
        absorbido = absorbido.checked_add(defmontura).ok_or(VbError::Overflow)?;
        dano = dano.checked_sub(absorbido).ok_or(VbError::Overflow)?;
        if dano < 1 {
            dano = 1;
        }
        if self.opts.hechizo_defensa {
            let d = self.users[ui as usize].flags.def_hechizo;
            dano = dano.saturating_sub(d).max(1);
        }
        // D-509: anillo de defensa.
        let d = self.suma_del_anillo(ui, ao_data::objs::efecto_magico::DEFENSA);
        if d > 0 {
            dano = dano.saturating_sub(d as i16).max(1);
        }
        dano = long_to_int(self.dano_recibido(ui, dano as i32))?;
        self.write(
            ui,
            &ServerPacket::NPCHitUser {
                target: to_u8(lugar),
                damage: dano,
            },
        );
        let nci = self.npcs[ni as usize].ch.char_index;
        self.write_dano_over_head(ui, dano as i32, nci);
        if self.users[ui as usize].flags.privilegios & player_type::USER != 0 {
            let st = &mut self.users[ui as usize].stats;
            st.min_hp = st.min_hp.checked_sub(dano).ok_or(VbError::Overflow)?;
        }
        self.battle_dano_de_criatura(ni, ui, dano as i32);
        if self.users[ui as usize].flags.meditando {
            let (min_hp, int, med) = {
                let u = &self.users[ui as usize];
                (
                    u.stats.min_hp,
                    u.stats.user_atributos[(attr::INTELIGENCIA - 1) as usize],
                    u.stats.user_skills[(skill::MEDITAR - 1) as usize],
                )
            };
            let r = self.rng.random_number(0, 5);
            if (dano as f64) > umbral_meditacion(min_hp, int, med, r) {
                self.users[ui as usize].flags.meditando = false;
                self.write(ui, &ServerPacket::MeditateToggle);
                self.write_console_msg(1, ui, "Dejas de meditar.", font::INFO);
                let p = ServerPacket::DestCharParticle {
                    char_index: self.users[ui as usize].ch.char_index,
                    particle: self.particle_to_level(ui),
                };
                self.send_data(SendTarget::ToPCArea, ui, &p);
            }
        }
        if self.users[ui as usize].stats.min_hp <= 0 {
            self.write(ui, &ServerPacket::NPCKillUser);
            let maestro = self.npcs[ni as usize].maestro_user;
            if maestro > 0 {
                self.all_follow_amo(maestro);
            } else if self.npcs[ni as usize].stats.alineacion == 0 {
                let n = &mut self.npcs[ni as usize];
                n.movement = n.flags.old_movement;
                n.hostile = n.flags.old_hostil;
                n.flags.attacked_by = 0;
            }
            self.user_die(ui);
        }
        Ok(())
    }

    /// `CheckPets` (SistemaCombate.bas:455).
    pub fn check_pets(&mut self, ni: i16, ui: i16, check_elementales: bool) -> VbResult<()> {
        for j in 0..MAXMASCOTAS as usize {
            let m = self.users[ui as usize].mascotas_index[j];
            if m > 0 && m != ni {
                let num = self.npc(m as i32)?.numero;
                if check_elementales || (num != ELEMENTALFUEGO && num != ELEMENTALTIERRA) {
                    let mn = &mut self.npcs[m as usize];
                    if mn.target_npc == 0 {
                        mn.target_npc = ni as i32;
                    }
                    mn.movement = tipo_ai::NPC_ATACA_NPC;
                }
            }
        }
        Ok(())
    }

    /// `AllFollowAmo` (SistemaCombate.bas:470).
    pub fn all_follow_amo(&mut self, ui: i16) {
        for j in 0..MAXMASCOTAS as usize {
            let m = self.users[ui as usize].mascotas_index[j];
            if m > 0 {
                self.follow_amo(m);
            }
        }
    }

    /// `NpcAtacaUser` (SistemaCombate.bas:480).
    pub fn npc_ataca_user(&mut self, ni: i16, ui: i16) -> VbResult<bool> {
        {
            let f = &self.users[ui as usize].flags;
            if f.admin_invisible == 1 {
                return Ok(false);
            }
            if (!f.privilegios & player_type::USER) != 0 && !f.admin_perseguible {
                return Ok(false);
            }
        }
        if self.npc(ni as i32)?.can_attack != 1 || !self.battle_criatura_puede(ni, ui) {
            return Ok(false);
        }
        self.check_pets(ni, ui, false)?;
        self.marcar_combate(ui);
        {
            let n = &mut self.npcs[ni as usize];
            if n.target == 0 {
                n.target = ui as i32;
            }
        }
        {
            let f = &mut self.users[ui as usize].flags;
            if f.atacado_por_npc == 0 && f.atacado_por_user == 0 {
                f.atacado_por_npc = ni;
            }
        }
        self.npcs[ni as usize].can_attack = 0;
        let (snd1, npos) = {
            let n = &self.npcs[ni as usize];
            (n.flags.snd1, n.pos)
        };
        let golpe = crate::sonidos::GOLPES.contains(&(snd1 as i32));
        if snd1 > 0 && !golpe {
            self.play_wave(SendTarget::ToNPCArea, ni, snd1 as i32, npos.x, npos.y);
        }
        if self.npc_impacto(ni, ui)? {
            if golpe {
                self.play_wave(SendTarget::ToNPCArea, ni, snd1 as i32, npos.x, npos.y);
            } else {
                let p = self.users[ui as usize].pos;
                self.play_wave_pc_area(ui, snd::IMPACTO, p.x, p.y);
            }
            let f = &self.users[ui as usize].flags;
            if !f.meditando && f.navegando == 0 && f.montando == 0 {
                let ci = self.users[ui as usize].ch.char_index;
                self.send_data(
                    SendTarget::ToPCArea,
                    ui,
                    &ServerPacket::CreateFX {
                        char_index: ci,
                        fx: FXSANGRE,
                        fx_loops: 0,
                    },
                );
            }
            self.npc_dano(ni, ui)?;
            let hp = self.users[ui as usize].stats.min_hp;
            self.write(ui, &ServerPacket::UpdateHP { min_hp: hp });
            // D-646: el VB6 sólo miraba `Veneno = 1`, y con el golpe que mata quedaba envenenado el muerto.
            let veneno = self.npcs[ni as usize].veneno;
            if veneno > 0 && self.users[ui as usize].flags.muerto == 0 {
                self.npc_envenenar_user(ui, veneno);
            }
        } else {
            self.write(ui, &ServerPacket::NPCSwing);
            let nci = self.npcs[ni as usize].ch.char_index;
            self.write(ui, &chat_over_head("*Falla*", nci, VB_RED));
        }
        self.subir_skill(ui, skill::TACTICAS)?;
        self.check_user_level(ui);
        Ok(true)
    }

    /// `NpcImpactoNpc` (SistemaCombate.bas:536).
    pub fn npc_impacto_npc(&mut self, atacante: i16, victima: i16) -> VbResult<bool> {
        let att = self.npc(atacante as i32)?.poder_ataque;
        let eva = self.npc(victima as i32)?.poder_evasion;
        let prob = prob_exito(att, eva)?;
        Ok(self.rng.random_number(1, 100) <= prob)
    }

    /// `NpcDañoNpc` (SistemaCombate.bas:549). `LenB(.flags.AttackedBy)` de un Integer es
    /// siempre 2, así que `Hostile` se restaura siempre.
    pub fn npc_dano_npc(&mut self, atacante: i16, victima: i16) -> VbResult<()> {
        let (min, max) = {
            let n = self.npc(atacante as i32)?;
            (n.stats.min_hit as i32, n.stats.max_hit as i32)
        };
        let dano = long_to_int(self.rng.random_number(min, max))?;
        // D-350: el familiar gana experiencia con sus golpes.
        self.familiar_dano_hecho(atacante, dano as i32);
        {
            let v = &mut self.npcs[victima as usize];
            v.stats.min_hp = v
                .stats
                .min_hp
                .checked_sub(dano as i32)
                .ok_or(VbError::Overflow)?;
        }
        if self.npcs[victima as usize].stats.min_hp < 1 {
            let maestro = {
                let a = &mut self.npcs[atacante as usize];
                a.movement = a.flags.old_movement;
                a.hostile = a.flags.old_hostil;
                a.maestro_user
            };
            if maestro > 0 {
                self.follow_amo(atacante);
            }
            self.muere_npc(victima, maestro);
        }
        Ok(())
    }

    pub(crate) fn npc_wave(&mut self, ni: i16, wave: i32) {
        let p = self.npcs[ni as usize].pos;
        self.play_wave(SendTarget::ToNPCArea, ni, wave, p.x, p.y);
    }

    /// `NpcAtacaNpc` (SistemaCombate.bas:574).
    pub fn npc_ataca_npc(
        &mut self,
        atacante: i16,
        victima: i16,
        cambiar_movimiento: bool,
    ) -> VbResult<()> {
        if self.npc(victima as i32)?.numero == pretoriano::PRKING && self.pretorianos_vivos > 0 {
            let maestro = self.npcs[atacante as usize].maestro_user;
            if maestro <= 0 {
                return Err(VbError::SubscriptOutOfRange);
            }
            self.write_console_msg(
                1,
                maestro,
                "Debes matar al resto del ejército antes de atacar al rey!",
                font::FIGHT,
            );
            self.npcs[atacante as usize].target_npc = 0;
            return Ok(());
        }
        if self.mascota_contra_protegido(atacante, victima) {
            return Ok(());
        }
        if self.npcs[atacante as usize].can_attack != 1 {
            return Ok(());
        }
        self.npcs[atacante as usize].can_attack = 0;
        if cambiar_movimiento {
            let v = &mut self.npcs[victima as usize];
            v.target_npc = atacante as i32;
            v.movement = tipo_ai::NPC_ATACA_NPC;
            if self.npcs[atacante as usize].maestro_user > 0 {
                self.anotar_agresor(victima, -atacante);
            }
        }
        let (snd1, maestro) = {
            let a = &self.npcs[atacante as usize];
            (a.flags.snd1, a.maestro_user)
        };
        let golpe = crate::sonidos::GOLPES.contains(&(snd1 as i32));
        if snd1 > 0 && !golpe {
            self.npc_wave(atacante, snd1 as i32);
        }
        if self.npc_impacto_npc(atacante, victima)? {
            let snd2 = self.npcs[victima as usize].flags.snd2;
            if snd2 > 0 {
                self.npc_wave(victima, snd2 as i32);
            } else {
                self.npc_wave(victima, snd::IMPACTO2 as i32);
            }
            if golpe {
                self.npc_wave(atacante, snd1 as i32);
            } else if maestro > 0 {
                self.npc_wave(atacante, snd::IMPACTO as i32);
            } else {
                self.npc_wave(victima, snd::IMPACTO as i32);
            }
            self.npc_dano_npc(atacante, victima)?;
        } else if maestro > 0 {
            self.npc_wave(atacante, snd::SWING as i32);
        } else {
            self.npc_wave(victima, snd::SWING as i32);
        }
        Ok(())
    }

    /// `UsuarioAtacaPuesto` (SistemaCombate.bas:629).
    pub fn usuario_ataca_puesto(&mut self, ui: i16) -> VbResult<()> {
        let (poder, sk) = self.poder_ataque_actual(ui)?;
        let poder = long_to_int(poder)?;
        let inner = minimo_int(90.0, 50.0 + poder as f64 * 0.4)?;
        let prob = maximo_int(10.0, inner as f64)?;
        if self.rng.random_number(1, 100) <= prob as i32 {
            let mut dano = self.calcular_dano(ui, 0)?;
            dano = self.dano_extra_montura_barco(ui, dano)?;
            if dano < 0 {
                dano = 0;
            }
            self.write(ui, &ServerPacket::UserHitNPC { damage: dano });
            let ci = self.users[ui as usize].ch.char_index;
            self.write_dano_over_head(ui, dano, ci);
            if self.users[ui as usize].flags.entrenando == 0 {
                self.write_console_msg(1, ui, "Comienzas a trabajar...", font::INFO);
                self.users[ui as usize].flags.entrenando = 1;
            }
            // D-506: con curva propia, sólo un porcentaje (pegarle al muñeco no tiene riesgo).
            let pct = self.data.niveles.as_ref().map_or(100, |n| n.muneco_pct);
            let expa = clng(dano as f64 * 1.58396226415094 * self.multiplicador_exp() * pct as f64 / 100.0)?;
            if expa > 0 {
                if self.users[ui as usize].party_index > 0 {
                    let p = self.users[ui as usize].pos;
                    self.obtener_exito(ui, expa, p.map, p.x, p.y, Origen::Otro)?;
                } else {
                    let tope_exp = self.max_exp();
                    let st = &mut self.users[ui as usize].stats;
                    st.exp += expa as f64;
                    if st.exp > tope_exp {
                        st.exp = tope_exp;
                    }
                    self.write_console_msg(
                        2,
                        ui,
                        &format!("Has ganado {expa} puntos de experiencia."),
                        font::FIGHT,
                    );
                }
                self.check_user_level(ui);
            }
            self.subir_skill(ui, sk)?;
            let p = self.users[ui as usize].pos;
            self.play_wave_pc_area(ui, snd::IMPACTO2, p.x, p.y);
        }
        Ok(())
    }

    /// `UsuarioAtacaNpc` (SistemaCombate.bas:701).
    pub fn usuario_ataca_npc(&mut self, ui: i16, ni: i16) -> VbResult<()> {
        if !self.puede_atacar_npc(ui, ni)? {
            return Ok(());
        }
        self.invisibilidad_al_atacar(ui);
        self.npc_atacado(ni, ui)?;
        self.amenaza_por_golpe(ni, ui); // D-524
        if self.user_impacto_npc(ui, ni)? {
            let (snd2, np) = {
                let n = &self.npcs[ni as usize];
                (n.flags.snd2, n.pos)
            };
            if snd2 > 0 {
                self.npc_wave(ni, snd2 as i32);
            } else {
                self.play_wave_pc_area(ui, snd::IMPACTO2, np.x, np.y);
            }
            let nacio = self.npcs[ni as usize].nacio;
            self.user_dano_npc(ui, ni)?;
            let res = self.rng.random_number(0, 100);
            // D-535: con el golpe que mata, el VB6 dejaba inmóvil a la que naciera después en ese lugar
            // de la lista, aunque fuera un jefe.
            let n = &self.npcs[ni as usize];
            if self.opts.jefes_para_grupos && (!n.flags.npc_active || n.nacio != nacio) {
                return Ok(());
            }
            // D-524: a los jefes no los deja inmóviles (el VB6 ni miraba `AfectaParalisis`).
            if (res as f64) < self.skill_of(ui, skill::ARTES) as f64 / 4.0 && !self.es_jefe(ni) && !self.npc_ya_quieta(ni) {
                let iv = self.tics_de_hechizo_npc(&Default::default());
                let n = &mut self.npcs[ni as usize];
                n.flags.paralizado = 1;
                n.flags.inmovilizado = 0;
                n.contadores.paralisis = iv;
                self.avisar_estado_npc(ni);
                self.write_console_msg(
                    1,
                    ui,
                    "Tu golpe ha dejado inmóvil a la criatura",
                    font::INFO,
                );
            } else {
                self.nudillos_paralizan_npc(ui, ni);
            }
            self.anillo_envenena_npc(ui, ni);
            self.flechazo_a_criatura(ui, ni, nacio); // D-649
        } else {
            let p = self.users[ui as usize].pos;
            self.play_wave_pc_area(ui, snd::SWING, p.x, p.y);
            self.write(ui, &ServerPacket::UserSwing);
            let ci = self.users[ui as usize].ch.char_index;
            self.write(ui, &chat_over_head("*Falla*", ci, VB_RED));
        }
        Ok(())
    }

    /// `UsuarioAtaca` (SistemaCombate.bas:731).
    pub fn usuario_ataca(&mut self, ui: i16) -> VbResult<()> {
        if !self.intervalo_permite_usar_arcos(ui, false) {
            return Ok(());
        }
        if self.opts.combo_estricto {
            if !self.intervalo_permite_golpe_combo(ui) {
                return Ok(());
            }
        } else if !self.intervalo_permite_magia_golpe(ui, true)
            && !self.intervalo_permite_atacar(ui, true)
        {
            return Ok(());
        }
        if self.users[ui as usize].stats.min_sta >= 10 {
            let c = self.rng.random_number(1, 10);
            self.quitar_sta(ui, c as i16)?;
        } else {
            let msg = if self.users[ui as usize].genero == ao_data::consts::gender::HOMBRE as i32 {
                "Estas muy cansado para luchar."
            } else {
                "Estas muy cansada para luchar."
            };
            self.write_console_msg(1, ui, msg, font::INFO);
            return Ok(());
        }
        let upos = self.users[ui as usize].pos;
        let mut ap = upos;
        crate::gamelogic::head_to_pos(self.users[ui as usize].ch.heading, &mut ap);
        if ap.x < X_MIN_MAP_SIZE
            || ap.x > X_MAX_MAP_SIZE
            || ap.y <= Y_MIN_MAP_SIZE
            || ap.y > Y_MAX_MAP_SIZE
        {
            self.play_wave_pc_area(ui, snd::SWING, upos.x, upos.y);
            return Ok(());
        }
        if self.arma_larga(ui)? {
            self.un_paso_mas(ui, &mut ap)?;
        }
        let index = self.tile(ap.map, ap.x, ap.y)?.user_index;
        if index > 0 {
            self.usuario_ataca_usuario(ui, index)?;
            self.write_update_user_stats(ui)?;
            self.write_update_user_stats(index)?;
            return Ok(());
        }
        let index = self.tile(ap.map, ap.x, ap.y)?.npc_index;
        if index > 0 {
            let (attackable, maestro, nmap) = {
                let n = self.npc(index as i32)?;
                (n.attackable, n.maestro_user, n.pos.map)
            };
            if attackable != 0 {
                if maestro > 0 && !self.map_info(nmap)?.pk {
                    self.write_console_msg(
                        1,
                        ui,
                        "No podés atacar mascotas en zonas seguras",
                        font::FIGHT,
                    );
                    return Ok(());
                }
                self.usuario_ataca_npc(ui, index)?;
            } else {
                self.write_console_msg(1, ui, "No podés atacar a este NPC", font::FIGHT);
            }
            self.write_update_user_stats(ui)?;
            return Ok(());
        }
        let index = self.tile(ap.map, ap.x, ap.y)?.obj_info.obj_index;
        if index > 0 && self.obj(index)?.obj_type == ot::OT_PUESTOS {
            self.usuario_ataca_puesto(ui)?;
        }
        self.play_wave_pc_area(ui, snd::SWING, upos.x, upos.y);
        self.write_update_user_stats(ui)?;
        let c = &mut self.users[ui as usize].counters;
        if c.trabajando != 0 {
            c.trabajando -= 1;
        }
        if c.ocultando != 0 {
            c.ocultando -= 1;
        }
        Ok(())
    }

    /// `UsuarioImpacto` (SistemaCombate.bas:822). Sin guarda de división por cero: con escudo y
    /// Defensa con escudos + Tácticas en 0 el VB6 corta con error 6. Con `errores_combate`
    /// (D-340) no se tira el rechazo, como en `NpcImpacto` (SistemaCombate.bas:193).
    pub fn usuario_impacto(&mut self, atacante: i16, victima: i16) -> VbResult<bool> {
        let tac = self.skill_of(victima, skill::TACTICAS) as i32;
        let def = self.skill_of(victima, skill::DEFENSA_ESCUDOS) as i32;
        let mut evasion = self.user_poder_evasion(victima)?;
        let tiene_escudo = self.users[victima as usize].invent.escudo_eqp_obj_index > 0;
        if tiene_escudo {
            evasion += self.user_poder_evasion_escudo(victima)?;
        }
        let (poder, _) = self.poder_ataque_actual(atacante)?;
        let prob = self.con_esquiva(victima, prob_exito(poder, evasion)?);
        let impacto = (self.rng.random_number(1, 100) <= prob) | self.golpe_seguro(atacante);
        let sin_skills = def + tac == 0 && self.opts.errores_combate;
        if tiene_escudo && !impacto && !sin_skills {
            let pr = prob_rechazo(def, tac)?;
            if self.rng.random_number(1, 100) <= pr {
                let p = self.users[victima as usize].pos;
                self.play_wave_pc_area(victima, snd::ESCUDO, p.x, p.y);
                self.write(atacante, &ServerPacket::BlockedWithShieldOther);
                self.write(victima, &ServerPacket::BlockedWithShieldUser);
                self.subir_skill(victima, skill::DEFENSA_ESCUDOS)?;
            }
        }
        self.flush_buffer(victima);
        Ok(impacto)
    }

    /// `UsuarioAtacaUsuario` (SistemaCombate.bas:881).
    pub fn usuario_ataca_usuario(&mut self, atacante: i16, victima: i16) -> VbResult<()> {
        if !self.puede_atacar(atacante, victima)? {
            return Ok(());
        }
        let (pa, pv) = (
            self.users[atacante as usize].pos,
            self.users[victima as usize].pos,
        );
        if crate::inv::distancia(pa, pv) > MAXDISTANCIAARCO {
            self.write_console_msg(1, atacante, "Estás muy lejos para disparar.", font::FIGHT);
            return Ok(());
        }
        self.invisibilidad_al_atacar(atacante);
        self.usuario_atacado_por_usuario(atacante, victima)?;
        if self.usuario_impacto(atacante, victima)? {
            self.play_wave_pc_area(atacante, snd::IMPACTO, pa.x, pa.y);
            let f = &self.users[victima as usize].flags;
            if f.navegando == 0 && f.montando == 0 {
                let ci = self.users[victima as usize].ch.char_index;
                self.send_data(
                    SendTarget::ToPCArea,
                    victima,
                    &ServerPacket::CreateFX {
                        char_index: ci,
                        fx: FXSANGRE,
                        fx_loops: 0,
                    },
                );
            }
            self.do_hurtar(atacante, victima)?;
            self.do_hand_inmo(atacante, victima)?;
            self.nudillos_paralizan_usuario(atacante, victima)?;
            self.desarmar(atacante, victima)?;
            self.user_dano_user(atacante, victima)?;
        } else {
            self.play_wave_pc_area(atacante, snd::SWING, pa.x, pa.y);
            self.write(atacante, &ServerPacket::UserSwing);
            let aci = self.users[atacante as usize].ch.char_index;
            self.write(
                victima,
                &ServerPacket::UserAttackedSwing { char_index: aci },
            );
            self.write(victima, &chat_over_head("*Falla*", aci, VB_RED));
            self.write(atacante, &chat_over_head("*Falla*", aci, VB_RED));
        }
        Ok(())
    }

    /// D-595: ¿`ui` llega a dos casillas con el arma que lleva?
    pub fn arma_larga(&self, ui: i16) -> VbResult<bool> {
        let u = &self.users[ui as usize];
        let arma = u.invent.weapon_eqp_obj_index;
        Ok(self.opts.armas_largas
            && [class::GUERRERO as i32, class::MERCENARIO as i32].contains(&u.clase)
            && arma > 0
            && self.obj(arma)?.alcance > 1)
    }

    /// D-595: si en `ap`, la casilla de adelante, no hay nadie ni nada que tape, y en la que sigue hay a quién pegarle, el
    /// golpe va a esa.
    fn un_paso_mas(&self, ui: i16, ap: &mut ao_data::maps::WorldPos) -> VbResult<()> {
        let vivo = |i: i16| i > 0 && self.users[i as usize].flags.muerto == 0;
        let t = self.tile(ap.map, ap.x, ap.y)?;
        if t.blocked != 0 || t.npc_index > 0 || vivo(t.user_index) {
            return Ok(());
        }
        let mut p = *ap;
        crate::gamelogic::head_to_pos(self.users[ui as usize].ch.heading, &mut p);
        if p.x < X_MIN_MAP_SIZE || p.x > X_MAX_MAP_SIZE || p.y <= Y_MIN_MAP_SIZE || p.y > Y_MAX_MAP_SIZE {
            return Ok(());
        }
        let t = self.tile(p.map, p.x, p.y)?;
        if vivo(t.user_index) || (t.npc_index > 0 && self.npc(t.npc_index as i32)?.attackable != 0) {
            *ap = p;
        }
        Ok(())
    }

    /// `UserDañoUser` (SistemaCombate.bas:918).
    pub fn user_dano_user(&mut self, atacante: i16, victima: i16) -> VbResult<()> {
        let mut dano = self.calcular_dano(atacante, 0)?;
        self.user_envenena(atacante, victima)?;
        self.anillo_envenena_usuario(atacante, victima);
        dano += self.fuego_del_anillo(atacante);
        let mut defbarco: i16 = 0;
        let mut defmontura: i16 = 0;
        let mut absorbido: i32 = 0;
        let mut resist: u8 = 0;
        let (a_nav, a_barco, a_mont, a_montura, a_weapon) = {
            let u = &self.users[atacante as usize];
            (
                u.flags.navegando,
                u.invent.barco_obj_index,
                u.flags.montando,
                u.invent.montura_obj_index,
                u.invent.weapon_eqp_obj_index,
            )
        };
        let (v_nav, v_barco, v_mont, v_montura, v_casco, v_armour, v_escudo) = {
            let u = &self.users[victima as usize];
            (
                u.flags.navegando,
                u.invent.barco_obj_index,
                u.flags.montando,
                u.invent.montura_obj_index,
                u.invent.casco_eqp_obj_index,
                u.invent.armour_eqp_obj_index,
                u.invent.escudo_eqp_obj_index,
            )
        };
        if a_nav == 1 && a_barco > 0 {
            let o = self.obj(a_barco)?;
            let (a, b) = (o.min_hit as i32, o.max_hit as i32);
            dano += self.rng.random_number(a, b);
        }
        if v_nav == 1 && v_barco > 0 {
            let o = self.obj(v_barco)?;
            let (a, b) = (o.min_def as i32, o.max_def as i32);
            defbarco = long_to_int(self.rng.random_number(a, b))?;
        }
        if a_mont == 1 {
            let o = self.obj(a_montura)?;
            let (a, b) = (o.min_hit as i32, o.max_hit as i32);
            dano += self.rng.random_number(a, b);
        }
        if v_mont == 1 {
            let o = self.obj(v_montura)?;
            let (a, b) = (o.min_def as i32, o.max_def as i32);
            defmontura = long_to_int(self.rng.random_number(a, b))?;
        }
        if a_weapon > 0 {
            resist = vb6compat::num::long_to_byte(self.obj(a_weapon)?.refuerzo as i32)?;
        }
        let lugar = self
            .rng
            .random_number(partes_cuerpo::CABEZA, partes_cuerpo::TORSO);
        if self.opts.dano_por_parte {
            dano = dano * porciento_por_parte(lugar) / 100;
        }
        let perfora = self.potenciador(atacante, ao_data::objs::Potenciador::Perfora); // D-644
        let mut aplicar = |absorbido: &mut i32, base: i32| {
            *absorbido = base * (100 - perfora) / 100 + defbarco as i32 - resist as i32;
            *absorbido = *absorbido + defmontura as i32 - resist as i32;
            dano -= *absorbido;
            if dano < 0 {
                dano = 1;
            }
        };
        if lugar == partes_cuerpo::CABEZA {
            if v_casco > 0 {
                let o = self.obj(v_casco)?;
                let (a, b) = (o.min_def as i32, o.max_def as i32);
                let r = self.rng.random_number(a, b);
                aplicar(&mut absorbido, r);
            }
        } else if v_armour > 0 {
            let o = self.obj(v_armour)?.clone();
            let r = if v_escudo != 0 {
                let o2 = self.obj(v_escudo)?;
                let a = o.min_def as i32 + o2.min_def as i32;
                let b = o.max_def as i32 + o2.max_def as i32;
                self.rng.random_number(a, b)
            } else {
                self.rng.random_number(o.min_def as i32, o.max_def as i32)
            };
            aplicar(&mut absorbido, r);
        }
        // D-261 sólo con una defensa activa: sin ella el daño queda como en el VB6 (puede ser 0,
        // p. ej. `ModClase` 0 del Mercenario; D-310).
        let d = self.users[victima as usize].flags.def_hechizo as i32;
        if self.opts.hechizo_defensa && d != 0 {
            dano = (dano - d).max(1);
        }
        // D-509: anillo de defensa.
        let d = self.suma_del_anillo(victima, ao_data::objs::efecto_magico::DEFENSA);
        if d > 0 {
            dano = (dano - d).max(1);
        }
        // D-450: ventaja del de más nivel (por encima del 50) entre usuarios.
        dano = self.dano_pvp_con_ventaja(atacante, victima, dano);
        let (dano, de_punalada) = self.habilidad_golpe(atacante, victima, dano); // D-627
        let dano_i = long_to_int(dano)?;
        let aci = self.users[atacante as usize].ch.char_index;
        let vci = self.users[victima as usize].ch.char_index;
        self.write(
            atacante,
            &ServerPacket::UserHittedUser {
                attacked_char: vci,
                target: to_u8(lugar),
                damage: dano_i,
            },
        );
        self.write(
            victima,
            &ServerPacket::UserHittedByUser {
                attacker_char: aci,
                target: to_u8(lugar),
                damage: dano_i,
            },
        );
        self.write_dano_over_head(atacante, dano, aci);
        self.write_dano_over_head(victima, dano, aci);
        let real = dano.min(self.users[victima as usize].stats.min_hp as i32);
        {
            let st = &mut self.users[victima as usize].stats;
            st.min_hp = long_to_int(st.min_hp as i32 - dano)?;
        }
        self.battle_dano(atacante, victima, dano);
        self.robar_vida(atacante, real);
        self.robar_vida_con_el_arma(atacante, 0, real);
        self.subir_skill(victima, skill::TACTICAS)?;
        let f = &self.users[atacante as usize].flags;
        if f.hambre == 0 && f.sed == 0 {
            let w = self.users[atacante as usize].invent.weapon_eqp_obj_index;
            if w > 0 {
                if self.arrojadiza(w) {
                    self.subir_skill(atacante, skill::ARROJADIZAS)?;
                } else if self.obj(w)?.proyectil != 0 {
                    self.subir_skill(atacante, skill::PROYECTILES)?;
                } else {
                    self.subir_skill(atacante, skill::ARMAS)?;
                }
            } else {
                self.subir_skill(atacante, skill::ARTES)?;
            }
            if self.puede_apunalar(atacante)? {
                self.apunalar_tras_golpe([atacante, 0, victima], long_to_int(de_punalada)?, dano)?;
                self.subir_skill(atacante, skill::APUNALAR)?;
            }
        }
        if !self.usuario_sin_vida(atacante, victima)? {
            self.flechazo_a_usuario(atacante, victima)?; // D-649
        }
        self.check_user_level(atacante);
        self.flush_buffer(victima);
        Ok(())
    }

    /// `atacante` le sacó vida a `victima`: si la dejó sin nada, muere, y si no, se le avisa cuánta le queda. Devuelve si murió.
    pub(crate) fn usuario_sin_vida(&mut self, atacante: i16, victima: i16) -> VbResult<bool> {
        let murio = self.users[victima as usize].stats.min_hp <= 0;
        if murio {
            // Statistics.StoreFrag: sólo estadísticas en disco (no portado, D-026).
            self.contar_muerte(victima, atacante)?;
            for j in 0..MAXMASCOTAS as usize {
                let m = self.users[atacante as usize].mascotas_index[j];
                if m > 0 && self.npc(m as i32)?.target == victima as i32 {
                    self.npcs[m as usize].target = 0;
                    self.follow_amo(m);
                }
            }
            self.act_stats(victima, atacante);
            self.user_die(victima);
        } else {
            let hp = self.users[victima as usize].stats.min_hp;
            self.write(victima, &ServerPacket::UpdateHP { min_hp: hp });
        }
        Ok(murio)
    }

    /// `UsuarioAtacadoPorUsuario` (SistemaCombate.bas:1059).
    pub fn usuario_atacado_por_usuario(&mut self, att: i16, vic: i16) -> VbResult<()> {
        self.marcar_combate(att);
        self.marcar_combate(vic);
        if self.trigger_zona_pelea(att, vic) == trigger6::PERMITE {
            return Ok(());
        }
        self.anotar_pelea(att, vic); // D-523
        // D-094: con alineación el ataque ya pasó por `PuedeAtacar` (no es al propio bando):
        // pegarle a un enemigo no expulsa de la Armada (V0.9 no tiene `VolverCriminal`).
        if !self.opts.alineacion && !self.criminal(att) && !self.criminal(vic) {
            self.volver_criminal(att)?;
        }
        if self.users[vic as usize].flags.meditando {
            {
                let u = &mut self.users[vic as usize];
                u.flags.meditando = false;
            }
            self.write(vic, &ServerPacket::MeditateToggle);
            self.write_console_msg(1, vic, "Dejas de meditar.", font::INFO);
            let ci = {
                let u = &mut self.users[vic as usize];
                u.ch.fx = 0;
                u.ch.loops = 0;
                u.ch.char_index
            };
            self.send_data(
                SendTarget::ToPCArea,
                vic,
                &ServerPacket::CreateFX {
                    char_index: ci,
                    fx: 0,
                    fx_loops: 0,
                },
            );
        }
        let era_criminal = self.criminal(att);
        if self.criminal(att) {
            if self.users[att as usize].faccion.armada_real == 1 {
                self.expulsar_faccion_real(att, true)?;
                self.castigar_expulsion(att);
            }
            // `If Not EraCriminal` nunca es cierto aquí.
        } else if era_criminal {
            self.refresh_char_status(att)?;
        }
        self.all_mascotas_atacan_user(att, vic);
        self.all_mascotas_atacan_user(vic, att);
        self.cancel_exit(vic);
        self.flush_buffer(vic);
        Ok(())
    }

    /// `AllMascotasAtacanUser` (SistemaCombate.bas:1096).
    pub fn all_mascotas_atacan_user(&mut self, victim: i16, maestro: i16) {
        // D-350: el familiar también defiende.
        self.familiar_defiende(maestro, victim);
        for i in 0..MAXMASCOTAS as usize {
            let m = self.users[maestro as usize].mascotas_index[i];
            if m > 0 {
                let n = &mut self.npcs[m as usize];
                n.flags.attacked_by = victim;
                n.movement = tipo_ai::NPC_DEFENSA;
                n.hostile = 1;
            }
        }
    }

    /// `PuedeAtacar` (SistemaCombate.bas:1109).
    pub fn puede_atacar(&mut self, att: i16, vic: i16) -> VbResult<bool> {
        if self.users[att as usize].flags.muerto == 1 {
            self.write_console_msg(1, att, "No podés atacar porque estas muerto", font::INFO);
            return Ok(false);
        }
        if self.users[vic as usize].flags.muerto == 1 {
            self.write_console_msg(1, att, "No podés atacar a un espiritu", font::INFO);
            return Ok(false);
        }
        if !self.battle_puede_atacar(att, vic) {
            return Ok(false);
        }
        match self.trigger_zona_pelea(att, vic) {
            trigger6::PERMITE => return Ok(true),
            trigger6::PROHIBE => return Ok(false),
            _ => {
                let f = &self.users[vic as usize].flags;
                if f.privilegios & player_type::USER == 0 {
                    if f.admin_invisible == 0 {
                        self.write_console_msg(
                            1,
                            att,
                            "El ser es demasiado poderoso",
                            font::WARNING,
                        );
                    }
                    return Ok(false);
                }
            }
        }
        // D-206: no se ataca a la pareja (V0.9 `PuedeAtacar`, SistemaCombate.bas:1545);
        // en las arenas y los duelos sí pueden pelear.
        if self.opts.casamiento && self.son_pareja(att, vic) {
            self.write_console_msg(1, att, "No podés atacar a tu pareja.", font::WARNING);
            return Ok(false);
        }
        const RETIRAR: &str = crate::alineacion::MSG_MISMO_BANDO;
        // D-094 #6: no se ataca al propio bando (ciudadano/Armada entre sí, republicano/Milicia
        // entre sí). Va después del chequeo de arena: en zona de pelea (y en los duelos) sí.
        if self.opts.alineacion && self.mismo_bando(att, vic) {
            self.write_console_msg(1, att, RETIRAR, font::WARNING);
            return Ok(false);
        }
        let es_ciuda_v = self.users[vic as usize].faccion.ciudadano != 0;
        if (es_ciuda_v && self.es_armada(att)) || (self.es_armada(att) && self.es_armada(vic)) {
            self.write_console_msg(1, att, RETIRAR, font::WARNING);
            return Ok(false);
        }
        if self.users[vic as usize].faccion.republicano != 0
            && self.users[att as usize].faccion.milicia == 1
        {
            self.write_console_msg(1, att, RETIRAR, font::WARNING);
            return Ok(false);
        }
        let vpos = self.users[vic as usize].pos;
        if !self.map_info(vpos.map)?.pk {
            const HUYE: &str = "Huye de la ciudad! estas siendo atacado y no podrás defenderte.";
            // REFERENCIA-IMPERIUM #52: los mapas fijos (Banderbill 58-60 para la Armada,
            // 151/156 para el Caos) ya no son esas ciudades (D-075); con alineación no cuentan.
            let viejo = !self.opts.alineacion;
            if viejo && self.es_armada(att) && (vpos.map == 58 || vpos.map == 59 || vpos.map == 60)
            {
                self.write_console_msg(1, vic, HUYE, font::WARNING);
                return Ok(true);
            }
            if viejo && self.es_caos(att) && (vpos.map == 151 || vpos.map == 156) {
                self.write_console_msg(1, vic, HUYE, font::WARNING);
                return Ok(true);
            }
            self.write_console_msg(
                1,
                att,
                "Esta es una zona segura, aqui no podes atacar otros usuarios.",
                font::WARNING,
            );
            return Ok(false);
        }
        // D-075: en una ciudad de su facción (o neutral) la víctima está en zona segura.
        if self.protegido_en_ciudad(vic) {
            self.write_console_msg(
                1,
                att,
                "Esta es una zona segura, aqui no podes atacar otros usuarios.",
                font::WARNING,
            );
            return Ok(false);
        }
        let apos = self.users[att as usize].pos;
        if self.tile(vpos.map, vpos.x, vpos.y)?.trigger == trigger::ZONASEGURA as i32
            || self.tile(apos.map, apos.x, apos.y)?.trigger == trigger::ZONASEGURA as i32
        {
            self.write_console_msg(1, att, "No podes pelear aqui.", font::WARNING);
            return Ok(false);
        }
        // D-523: a los de menos de 25 no los ataca cualquiera.
        Ok(!self.protegido_por_nivel(att, vic))
    }

    /// `PuedeAtacarNPC` (SistemaCombate.bas:1209).
    pub fn puede_atacar_npc(&mut self, att: i16, ni: i16) -> VbResult<bool> {
        if self.users[att as usize].flags.muerto == 1 {
            self.write_console_msg(1, att, "No podés atacar porque estas muerto", font::INFO);
            return Ok(false);
        }
        if self.users[att as usize].flags.privilegios & player_type::CONSEJERO != 0 {
            return Ok(false);
        }
        if !self.users[att as usize].flags.modo_combate {
            self.write_console_msg(
                1,
                att,
                "Debes estar en modo de combate poder atacar al NPC.",
                font::INFO,
            );
            return Ok(false);
        }
        let (attackable, npos, hostile, ntype, maestro) = {
            let n = self.npc(ni as i32)?;
            (n.attackable, n.pos, n.hostile, n.npc_type, n.maestro_user)
        };
        if attackable == 0 {
            self.write_console_msg(1, att, "No puedes atacar esta criatura.", font::INFO);
            return Ok(false);
        }
        // D-535: primero hay que matar a las que llamó.
        if self.avisar_jefe_protegido(ni, att) {
            return Ok(false);
        }
        if crate::inv::distancia(self.users[att as usize].pos, npos) >= MAXDISTANCIAARCO {
            self.write_console_msg(1, att, "Estás muy lejos para disparar.", font::FIGHT);
            return Ok(false);
        }
        if let Some(puede) = self.battle_puede_atacar_criatura(att, ni) {
            return Ok(puede);
        }
        if maestro > 0 && maestro != att {
            // D-645: con la mascota de otro valen las reglas de pelear con el dueño.
            match self.trigger_zona_pelea(att, maestro) {
                trigger6::PERMITE => return Ok(true),
                trigger6::PROHIBE => return Ok(false),
                _ => {}
            }
            if self.opts.alineacion {
                if self.mismo_bando(att, maestro) {
                    self.write_console_msg(1, att, "No podés atacar la mascota de alguien de tu bando.", font::INFO);
                    return Ok(false);
                }
                let apos = self.users[att as usize].pos;
                let segura = |p: ao_data::maps::WorldPos| self.tile(p.map, p.x, p.y).is_ok_and(|t| t.trigger == trigger::ZONASEGURA as i32);
                if !self.map_info(npos.map)?.pk || self.protegido_en_ciudad(maestro) || segura(npos) || segura(apos) {
                    self.write_console_msg(1, att, "No podés atacar mascotas en zonas seguras", font::FIGHT);
                    return Ok(false);
                }
                if self.protegido_por_nivel(att, maestro) {
                    return Ok(false);
                }
            }
        }
        // D-281: el guardia de una ciudad de facción enemiga se ataca sin seguro ni volverse
        // criminal: es guerra entre facciones (los guardias ya lo atacan a él).
        if self.opts.guardias_matables && maestro == 0 {
            if let Some(f) = self.faccion_guardia(ni) {
                if self.bando(att).is_some_and(|b| b != f) {
                    return Ok(true);
                }
            }
        }
        if hostile == 0 {
            if ntype == npc_type::GUARDIAS_CAOS as i32 {
                if self.es_caos(att) {
                    self.write_console_msg(
                        1,
                        att,
                        "No puedes atacar Guardias del Caos siendo Legionario",
                        font::INFO,
                    );
                    return Ok(false);
                }
            } else if ntype == npc_type::GUARDIA_REAL as i32 {
                if self.es_armada(att) {
                    self.write_console_msg(
                        1,
                        att,
                        "No puedes atacar Guardias Reales siendo Armada Real",
                        font::INFO,
                    );
                    return Ok(false);
                }
                if self.users[att as usize].flags.seguro {
                    self.write_console_msg(
                        1,
                        att,
                        "Debes quitar el seguro para poder Atacar Guardias Reales utilizando /seg",
                        font::INFO,
                    );
                    return Ok(false);
                }
                self.write_console_msg(
                    1,
                    att,
                    "Atacaste un Guardia Real! Eres un Criminal.",
                    font::INFO,
                );
                self.volver_criminal(att)?;
                return Ok(true);
            } else if maestro == 0 && !self.criminal(att) {
                if self.users[att as usize].flags.seguro {
                    self.write_console_msg(
                        1,
                        att,
                        "Para atacar a este NPC debés quitar el seguro",
                        font::INFO,
                    );
                    return Ok(false);
                }
                self.write_console_msg(
                    1,
                    att,
                    "Atacaste un NPC No-Hostil. Continua haciendolo y serás Criminal.",
                    font::INFO,
                );
                return Ok(true);
            }
        }
        if maestro > 0 {
            const SEG: &str =
                "Para atacar mascotas de Ciudadanos debes quitar el seguro utilizando /seg";
            if !self.criminal(maestro) {
                if self.es_armada(att) && !self.opts.alineacion {
                    self.write_console_msg(
                        1,
                        att,
                        "Los Armadas no pueden atacar mascotas de Ciudadanos.",
                        font::INFO,
                    );
                    return Ok(false);
                }
                if !self.criminal(att) {
                    if self.users[att as usize].flags.seguro {
                        self.write_console_msg(1, att, SEG, font::INFO);
                        return Ok(false);
                    }
                    if self.opts.alineacion {
                        return Ok(true); // Es de otro bando: no es ningún crimen.
                    }
                    self.write_console_msg(
                        1,
                        att,
                        "Has atacado la Mascota de un Ciudadano. Eres un Criminal.",
                        font::INFO,
                    );
                    self.volver_criminal(att)?;
                    return Ok(true);
                } else if self.users[att as usize].flags.seguro {
                    self.write_console_msg(1, att, SEG, font::INFO);
                    return Ok(false);
                }
            } else if self.es_caos(maestro) && self.es_caos(att) {
                self.write_console_msg(
                    1,
                    att,
                    "Los miembros de la Legión Oscura no pueden atacar mascotas de otros legionarios. ",
                    font::INFO,
                );
                return Ok(false);
            }
        }
        if self.es_pretoriano(ni) == 4 && self.pretorianos_vivos > 0 {
            self.write_console_msg(
                1,
                att,
                "Debes matar al resto del ejército antes de atacar al rey!",
                font::FIGHT,
            );
            return Ok(false);
        }
        Ok(true)
    }

    /// `CalcularDarExp` (SistemaCombate.bas:1342).
    pub fn calcular_dar_exp(&mut self, ui: i16, ni: i16, mut el_dano: i32) -> VbResult<()> {
        if el_dano <= 0 {
            el_dano = 0;
        }
        self.sumar_amenaza(ni, ui, el_dano); // D-524
        let (max_hp, min_hp, give_exp, pos) = {
            let n = self.npc(ni as i32)?;
            (n.stats.max_hp, n.stats.min_hp, n.give_exp, n.pos)
        };
        if max_hp <= 0 {
            return Ok(());
        }
        if el_dano > min_hp {
            el_dano = min_hp;
        }
        let mut expa = exp_por_dano(el_dano, give_exp, max_hp)?;
        if expa <= 0 {
            return Ok(());
        }
        {
            let n = &mut self.npcs[ni as usize];
            if expa > n.flags.exp_count {
                expa = n.flags.exp_count;
                n.flags.exp_count = 0;
            } else {
                n.flags.exp_count -= expa;
            }
        }
        if expa > 0 {
            let criatura = self.nivel_que_cuenta(&self.npcs[ni as usize]);
            if self.users[ui as usize].party_index > 0 {
                self.obtener_exito(ui, expa, pos.map, pos.x, pos.y, Origen::Criatura(criatura))?;
            } else {
                let expa = self.exp_por_desnivel(ui, criatura, expa)?;
                let (expa, manual) = self.con_manual(ui, expa);
                let tope_exp = self.max_exp();
                let st = &mut self.users[ui as usize].stats;
                st.exp += expa as f64;
                if st.exp > tope_exp {
                    st.exp = tope_exp;
                }
                self.write_console_msg(
                    2,
                    ui,
                    &format!("Has ganado {expa} puntos de experiencia{manual}."),
                    font::FIGHT,
                );
            }
            self.check_user_level(ui);
        }
        Ok(())
    }

    /// `TriggerZonaPelea` (SistemaCombate.bas:1383). Errores ⇒ `TRIGGER6_AUSENTE`.
    pub fn trigger_zona_pelea(&self, origen: i16, destino: i16) -> u8 {
        let po = self.users[origen as usize].pos;
        let pd = self.users[destino as usize].pos;
        let (Ok(to), Ok(td)) = (self.tile(po.map, po.x, po.y), self.tile(pd.map, pd.x, pd.y))
        else {
            tracing::error!("Error en TriggerZonaPelea - Subscript out of range");
            return trigger6::AUSENTE;
        };
        let (to, td) = (to.trigger, td.trigger);
        if to == trigger::ZONAPELEA as i32 || td == trigger::ZONAPELEA as i32 {
            if to == td {
                trigger6::PERMITE
            } else {
                trigger6::PROHIBE
            }
        } else {
            trigger6::AUSENTE
        }
    }

    /// `UserEnvenena` (SistemaCombate.bas:1408).
    pub fn user_envenena(&mut self, att: i16, vic: i16) -> VbResult<()> {
        let mut oi = self.users[att as usize].invent.weapon_eqp_obj_index;
        if oi > 0 {
            if self.obj(oi)?.proyectil == 1 {
                oi = self.users[att as usize].invent.municion_eqp_obj_index;
            }
            if self.flecha_con_efecto(oi) {
                return Ok(()); // D-649: `flechazo_a_usuario`
            }
            if oi > 0 && self.obj(oi)?.envenena == 1 && self.rng.random_number(1, 100) < 60 {
                self.users[vic as usize].flags.envenenado = 1;
                let an = self.users[att as usize].name.clone();
                let vn = self.users[vic as usize].name.clone();
                self.write_console_msg(1, vic, &format!("{an} te ha envenenado!!"), font::FIGHT);
                self.write_console_msg(1, att, &format!("Has envenenado a {vn}!!"), font::FIGHT);
            }
        }
        self.flush_buffer(vic);
        Ok(())
    }

    /// `QuitarSta` (Trabajo.bas:1223).
    pub fn quitar_sta(&mut self, ui: i16, cantidad: i16) -> VbResult<()> {
        let st = &mut self.users[ui as usize].stats;
        st.min_sta = st.min_sta.checked_sub(cantidad).ok_or(VbError::Overflow)?;
        if st.min_sta < 0 {
            st.min_sta = 0;
        }
        let v = st.min_sta;
        self.write(ui, &ServerPacket::UpdateSta { min_sta: v });
        Ok(())
    }

    /// `DoApuñalar` (Trabajo.bas:1169).
    pub fn do_apunalar(&mut self, ui: i16, vnpc: i16, vuser: i16, dano: i16) -> VbResult<()> {
        self.apunalar_tras_golpe([ui, vnpc, vuser], dano, dano as i32)
    }

    /// `dano`: sobre cuánto se calcula la puñalada. `golpe`: lo que ya le sacó, para mostrar el total (D-627).
    fn apunalar_tras_golpe(&mut self, [ui, vnpc, vuser]: [i16; 3], dano: i16, golpe: i32) -> VbResult<()> {
        let sk = self.skill_of(ui, skill::APUNALAR);
        let clase = self.users[ui as usize].clase;
        let suerte = suerte_apunalar(clase, sk)?;
        if self.rng.random_number(0, 100) < suerte as i32 {
            if vuser != 0 {
                // D-575: con `apunalada_suave`, entre un 70 y un 90 % del golpe para todas las
                // clases (pedido del dueño). El VB6: 140 % el Asesino y 150 % las demás.
                let f = if self.opts.apunalada_suave {
                    self.rng.random_number(70, 90) as f64 / 100.0
                } else if clase == class::ASESINO as i32 {
                    1.4
                } else {
                    1.5
                };
                let d = cint(vb6compat::num::round(dano as f64 * f, 0))?;
                let real = d.min(self.users[vuser as usize].stats.min_hp);
                {
                    let st = &mut self.users[vuser as usize].stats;
                    st.min_hp = st.min_hp.checked_sub(d).ok_or(VbError::Overflow)?;
                }
                self.battle_dano(ui, vuser, d as i32);
                self.robar_vida(ui, real as i32);
                self.robar_vida_con_el_arma(ui, 0, real as i32);
                let ci = self.users[ui as usize].ch.char_index;
                for quien in [ui, vuser] {
                    self.write_golpe_especial(quien, golpe + d as i32, ci);
                }
                let vn = self.users[vuser as usize].name.clone();
                let un = self.users[ui as usize].name.clone();
                self.write_console_msg(
                    1,
                    ui,
                    &format!("Has apuñalado a {vn} por {d}"),
                    font::FIGHT,
                );
                self.write_console_msg(
                    1,
                    vuser,
                    &format!("Te ha apuñalado {un} por {d}"),
                    font::FIGHT,
                );
                self.flush_buffer(vuser);
            } else {
                let d2 = dano.checked_mul(2).ok_or(VbError::Overflow)?;
                let real = (d2 as i32).min(self.npc(vnpc as i32)?.stats.min_hp);
                self.colgante_al_danar(ui, vnpc, real); // D-551
                self.robar_vida(ui, real);
                self.robar_vida_con_el_arma(ui, vnpc, real);
                {
                    let n = self.npc_mut_checked(vnpc as i32)?;
                    n.stats.min_hp -= d2 as i32;
                }
                let ci = self.users[ui as usize].ch.char_index;
                self.write_golpe_especial(ui, golpe + d2 as i32, ci);
                self.write_console_msg(
                    1,
                    ui,
                    &format!("Has apuñalado la criatura por {d2}"),
                    font::FIGHT,
                );
                self.subir_skill(ui, skill::APUNALAR)?;
                self.calcular_dar_exp(ui, vnpc, d2 as i32)?;
            }
        } else {
            self.write_console_msg(1, ui, "¡No has logrado apuñalar a tu enemigo!", font::FIGHT);
        }
        Ok(())
    }

    /// `DoHurtar` (Trabajo.bas:1433).
    pub fn do_hurtar(&mut self, ui: i16, vic: i16) -> VbResult<()> {
        if self.users[ui as usize].clase != class::GLADIADOR as i32 || self.en_battle() {
            return Ok(());
        }
        if !self.tiene_guantes(ui)? {
            return Ok(());
        }
        let res = self.rng.random_number(1, 100);
        if res < 20 {
            if self.tiene_objetos_robables(vic) {
                self.robar_objeto(ui, vic)?;
                let n = self.users[ui as usize].name.clone();
                self.write_console_msg(1, vic, &format!("¡{n} es un Bandido!"), font::INFO);
            } else {
                let n = self.users[vic as usize].name.clone();
                self.write_console_msg(1, ui, &format!("{n} no tiene objetos."), font::INFO);
            }
        }
        Ok(())
    }

    /// Guantes de hurto: anillo equipado con `DefensaMagicaMin/Max = 0`.
    fn tiene_guantes(&self, ui: i16) -> VbResult<bool> {
        let a = self.users[ui as usize].invent.anillo_eqp_obj_index;
        if a == 0 {
            return Ok(false);
        }
        let o = self.obj(a)?;
        // D-342: el laúd o la flauta en el lugar del anillo no son guantes.
        if o.obj_type == ao_data::consts::obj_type::OT_INSTRUMENTOS {
            return Ok(false);
        }
        // D-509: era la habilidad del ladrón ("special Skill of the Thief"), pero el VB6 toma
        // por guantes cualquier anillo sin defensa mágica y se la da a todas las clases.
        if self.opts.efectos_anillos
            && o.efecto_magico != 0
            && self.users[ui as usize].clase as u8 != ao_data::consts::class::LADRON
        {
            return Ok(false);
        }
        Ok(o.defensa_magica_min == 0 && o.defensa_magica_max == 0)
    }

    /// `DoHandInmo` (Trabajo.bas:1463). `If res < TieneObjetos(...)` compara 0 con
    /// 0/-1 y nunca sale.
    pub fn do_hand_inmo(&mut self, ui: i16, vic: i16) -> VbResult<()> {
        if self.users[vic as usize].flags.paralizado == 1 || self.en_pausa_de_paralisis(vic) {
            return Ok(());
        }
        if !self.tiene_guantes(ui)? {
            return Ok(());
        }
        if self.rng.random_number(1, 100) <= 25 {
            let _ = self.tiene_objetos(869, 1, ui);
            let iv = self.data.server_ini.intervalos.intervalo_paralizado;
            let tics = self.tics_de_paralisis(Paralizador::Usuario(ui), vic, cint(iv as f64 / 2.0)?);
            {
                let u = &mut self.users[vic as usize];
                u.flags.paralizado = 1;
                u.counters.paralisis = tics;
            }
            self.write(vic, &ServerPacket::ParalizeOK);
            self.write_console_msg(1, ui, "Tu golpe ha Paralizo a tu oponente", font::FIGHT);
            self.write_console_msg(1, vic, "¡El golpe ha Paralizado!", font::INFO);
        }
        Ok(())
    }

    /// D-411: ¿pega con nudillos? (`otNudillos` equipados en `NudiEqpObjIndex` y sin arma,
    /// como en `CalcularDaño`).
    pub fn pega_con_nudillos(&self, ui: i16) -> bool {
        let inv = &self.users[ui as usize].invent;
        inv.weapon_eqp_obj_index == 0
            && inv.nudi_eqp_index > 0
            && self
                .obj(inv.nudi_eqp_index)
                .map(|o| o.obj_type == ao_data::consts::obj_type::OT_NUDILLOS)
                .unwrap_or(false)
    }

    /// D-411 (regla del dueño: con nudillos todos pueden paralizar, el Bardo más que el
    /// resto). Probabilidad de V0.9 (`GolpeParalizaUsuario`, V09/SistemaCombate.bas:2254):
    /// `Artes Marciales × 0,2 + nivel × 0,66` sobre `RandomNumber(1, 500)`, el Bardo sobre
    /// 300 (V0.9 también el Gladiador, que acá no: la regla nombra sólo al Bardo). Con 100 de
    /// skill: nivel 40 9,3 % / 15,5 %, nivel 50 10,6 % / 17,7 %.
    ///
    /// `Some`: con qué fue y los milisegundos que dura.
    fn golpe_nudillos_paraliza(&mut self, ui: i16) -> Option<(String, i32)> {
        let nudillos = self.pega_con_nudillos(ui);
        // D-663: un arma con el potenciador `Paraliza`. Dura menos, y no se suma a la Orbe Acuática.
        let arma = self.potenciador(ui, Potenciador::Paraliza);
        if arma > 0 {
            let inv = &self.users[ui as usize].invent;
            let oi = if nudillos { inv.nudi_eqp_index } else { inv.weapon_eqp_obj_index };
            let nombre = self.obj(oi).map_or(String::new(), |o| o.name.clone());
            return (self.rng.random_number(1, 100) <= arma).then_some((nombre, Potenciador::PARALIZA_MS));
        }
        let ms = self.data.server_ini.intervalos.intervalo_paralizado.max(0) as i32 / 2 * 40;
        // D-505: Orbe Acuática: 5 de cada 100 golpes, con cualquier arma.
        if self.anillo_con(ui, ao_data::objs::efecto_magico::PARALIZA) && self.rng.random_number(1, 100) <= 5 {
            return Some((if nudillos { "nudillos" } else { "la orbe" }.into(), ms));
        }
        if !self.opts.nudillos_paralizan || !nudillos {
            return None;
        }
        let u = &self.users[ui as usize];
        let prob = self.skill_of(ui, skill::ARTES) as f64 * 0.2 + self.nivel_formulas(ui) as f64 * 0.66;
        let tope = if u.clase == class::BARDO as i32 { 300 } else { 500 };
        ((self.rng.random_number(1, tope) as f64) <= prob).then(|| ("nudillos".into(), ms))
    }

    /// ¿A `vic` no lo paraliza un golpe? (ya lo está, recién se soltó, o lleva el anillo antiparálisis)
    pub(crate) fn no_se_deja_paralizar(&self, vic: i16) -> bool {
        let v = &self.users[vic as usize];
        v.flags.paralizado == 1
            || v.flags.muerto == 1
            || self.get_tick_count() < v.flags.golpe_paraliza_hasta
            || self.en_pausa_de_paralisis(vic)
            || v.invent.anillo_eqp_obj_index == SUPERANILLO
    }

    /// D-411: golpe con nudillos a un jugador. La parálisis dura como la de los guantes
    /// (`IntervaloParalizado / 2` tics de 40 ms, 10 s) y no se repite hasta 2 s después de
    /// terminada. El anillo antiparálisis (`SUPERANILLO`) la rechaza como al hechizo.
    pub fn nudillos_paralizan_usuario(&mut self, ui: i16, vic: i16) -> VbResult<()> {
        let ahora = self.get_tick_count();
        if self.no_se_deja_paralizar(vic) {
            return Ok(());
        }
        let Some((con, ms)) = self.golpe_nudillos_paraliza(ui) else { return Ok(()) };
        let tics = self.tics_de_paralisis(Paralizador::Usuario(ui), vic, (ms / 40) as i16);
        {
            let u = &mut self.users[vic as usize];
            u.flags.paralizado = 1;
            u.counters.paralisis = tics;
            u.flags.golpe_paraliza_hasta = ahora.wrapping_add(tics.max(0) as u32 * 40 + 2000);
        }
        self.write(vic, &ServerPacket::ParalizeOK);
        self.write_console_msg(1, ui, &format!("¡Tu golpe con {con} ha paralizado a tu oponente!"), font::FIGHT);
        self.write_console_msg(1, vic, &format!("¡El golpe con {con} te ha paralizado!"), font::INFO);
        Ok(())
    }

    /// D-411: golpe con nudillos a un NPC (`GolpeParalizaNPC`, V09/SistemaCombate.bas:2204).
    /// Los mismos 10 s, en tics de IA (`IntervaloNpcAI`), salvo los inmunes (`AfectaParalisis`).
    pub fn nudillos_paralizan_npc(&mut self, ui: i16, ni: i16) {
        let ahora = self.get_tick_count();
        {
            let n = &self.npcs[ni as usize];
            if !n.flags.npc_active
                || n.flags.paralizado == 1
                || n.flags.inmovilizado == 1
                || self.npc_inmune_a_paralisis(ni)
                || ahora < n.flags.golpe_paraliza_hasta
            {
                return;
            }
        }
        let Some((con, ms)) = self.golpe_nudillos_paraliza(ui) else { return };
        let ai = self.data.server_ini.intervalos.timer_ai.max(1);
        let n = &mut self.npcs[ni as usize];
        n.flags.paralizado = 1;
        n.flags.inmovilizado = 0;
        n.contadores.paralisis = (ms / ai).clamp(1, i16::MAX as i32) as i16;
        n.flags.golpe_paraliza_hasta = ahora.wrapping_add(ms as u32 + 2000);
        self.avisar_estado_npc(ni);
        self.write_console_msg(1, ui, &format!("Tu golpe con {con} ha paralizado a la criatura."), font::INFO);
    }

    /// `Desarmar` (Trabajo.bas:1492).
    pub fn desarmar(&mut self, ui: i16, vic: i16) -> VbResult<()> {
        // D-487: en el battle todos tienen 100 en Combate sin armas, y saldría en 2 de cada 5.
        if self.en_battle() {
            return Ok(());
        }
        let suerte = suerte_desarmar(self.skill_of(ui, skill::ARTES));
        let res = self.rng.random_number(1, suerte);
        if res <= 2 {
            let ws = self.users[vic as usize].invent.weapon_eqp_slot;
            self.desequipar(vic, ws)?;
            self.write_console_msg(1, ui, "Has logrado desarmar a tu oponente!", font::FIGHT);
            if self.users[vic as usize].stats.elv < 20 {
                self.write_console_msg(1, vic, "Tu oponente te ha desarmado!", font::FIGHT);
            }
            self.flush_buffer(vic);
        }
        Ok(())
    }

    /// `ObjEsRobable` (Trabajo.bas:1077).
    pub fn obj_es_robable(&self, vic: i16, slot: i16) -> VbResult<bool> {
        let o = *self.users[vic as usize].invent.slot(slot as i32)?;
        let d = self.obj(o.obj_index)?;
        Ok(d.obj_type != ot::OT_LLAVES
            && o.equipped == 0
            && d.real == 0
            && d.caos == 0
            && d.obj_type != ot::OT_MONTURAS
            && d.obj_type != ot::OT_BARCOS
            && !d.queda_al_morir)
    }

    /// `RobarObjeto` (Trabajo.bas:1100).
    pub fn robar_objeto(&mut self, ladron: i16, vic: i16) -> VbResult<()> {
        let mut flag = false;
        let mut i: i16;
        if self.rng.random_number(1, 12) < 6 {
            i = 1;
            while !flag && i <= self.users[vic as usize].invent.max_slots as i16 {
                if self.users[vic as usize].invent.slot(i as i32)?.obj_index > 0
                    && self.obj_es_robable(vic, i)?
                    && self.rng.random_number(1, 10) < 4
                {
                    flag = true;
                }
                if !flag {
                    i += 1;
                }
            }
        } else {
            i = 20;
            while !flag && i > 0 {
                if self.users[vic as usize].invent.slot(i as i32)?.obj_index > 0
                    && self.obj_es_robable(vic, i)?
                    && self.rng.random_number(1, 10) < 4
                {
                    flag = true;
                }
                if !flag {
                    i -= 1;
                }
            }
        }
        if flag {
            let mut num = vb6compat::num::long_to_byte(self.rng.random_number(1, 5))? as i16;
            let o = *self.users[vic as usize].invent.slot(i as i32)?;
            if num > o.amount {
                num = vb6compat::num::long_to_byte(o.amount as i32)? as i16;
            }
            let mi_obj = crate::inv::Obj {
                amount: num,
                obj_index: o.obj_index,
            };
            let quedo = {
                let s = self.users[vic as usize].invent.slot_mut(i as i32)?;
                s.amount -= num;
                s.amount
            };
            if quedo <= 0 {
                self.quitar_user_inv_item(vic, i as u8, 1)?;
            }
            self.update_user_inv(false, vic, i as u8)?;
            if !self.meter_item_en_inventario(ladron, mi_obj) {
                let p = self.users[ladron as usize].pos;
                self.tirar_item_al_piso(p, mi_obj, true);
            }
            let on = self.obj(mi_obj.obj_index)?.name.clone();
            let verbo = if self.users[ladron as usize].clase == class::LADRON as i32 {
                "robado"
            } else {
                "hurtado"
            };
            self.write_console_msg(
                1,
                ladron,
                &format!("Has {verbo} {} {on}", mi_obj.amount),
                font::INFO,
            );
        } else {
            self.write_console_msg(1, ladron, "No has logrado robar ningún objeto.", font::INFO);
        }
        self.cancel_exit(vic);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// SistemaCombate.bas:62-71. Tácticas 50, Agi 18, ELV 20, Evasion 1.0 (Guerrero):
    /// lTemp = CLng((50 + 50/33*18) * 1) = CLng(77.27) = 77; + 2.5*8 = 97.
    #[test]
    fn poder_evasion_guerrero() {
        assert_eq!(poder_evasion(50, 18, 20, 1.0).unwrap(), 97);
        // ELV < 12 ⇒ MaximoInt(-x, 0) = 0. 33 tác: 33 + 18 = 51 * 0.85 = 43.35 → 43.
        assert_eq!(poder_evasion(33, 18, 5, 0.85).unwrap(), 43);
        // Banker's: 2.5 * 1 = 2.5 sumado a 10 → 12.5 → 12.
        assert_eq!(poder_evasion(10, 0, 13, 1.0).unwrap(), 12);
    }

    /// SistemaCombate.bas:73-90: tramos <31, <61, <91 y resto.
    #[test]
    fn poder_ataque_tramos() {
        assert_eq!(poder_ataque(30, 18, 1, 1.0).unwrap(), 30);
        assert_eq!(poder_ataque(60, 18, 1, 1.0).unwrap(), 78);
        assert_eq!(poder_ataque(90, 18, 1, 1.0).unwrap(), 126);
        assert_eq!(poder_ataque(100, 18, 1, 1.0).unwrap(), 154);
        // (100 + 54) * 0.7 = 107.8 → 108; ELV 50: + 2.5*38 = 95 → 203.
        assert_eq!(poder_ataque(100, 18, 50, 0.7).unwrap(), 203);
    }

    /// SistemaCombate.bas:152: MaximoInt(10, MinimoInt(90, 50 + dif*0.4)), CInt banker's.
    #[test]
    fn prob_exito_limites() {
        assert_eq!(prob_exito(100, 100).unwrap(), 50);
        assert_eq!(prob_exito(1000, 0).unwrap(), 90);
        assert_eq!(prob_exito(0, 1000).unwrap(), 10);
        // 50 + 5*0.4 = 52; 50 + 1*0.4 = 50.4 → 50; 50 + 5/4... 50 + 3*0.4 = 51.2 → 51.
        assert_eq!(prob_exito(105, 100).unwrap(), 52);
        assert_eq!(prob_exito(101, 100).unwrap(), 50);
        assert_eq!(prob_exito(103, 100).unwrap(), 51);
        // 50 - 1.25*... dif = -5: 48. dif=-1 → 49.6 → 50.
        assert_eq!(prob_exito(99, 100).unwrap(), 50);
        // Overflow de CInt si el parámetro no entra en Integer.
        assert!(prob_exito(200_000, 0).is_err());
    }

    /// SistemaCombate.bas:193 y 857: rechazo con escudo; 0/0 ⇒ Overflow (UsuarioImpacto).
    #[test]
    fn rechazo_escudo() {
        assert_eq!(prob_rechazo(50, 50).unwrap(), 50);
        assert_eq!(prob_rechazo(100, 0).unwrap(), 90);
        assert_eq!(prob_rechazo(1, 100).unwrap(), 10);
        // 100*30/70 = 42.857 → 43.
        assert_eq!(prob_rechazo(30, 40).unwrap(), 43);
        assert_eq!(prob_rechazo(0, 0), Err(VbError::Overflow));
    }

    /// SistemaCombate.bas:296: (3*DañoArma + (Max/5)*max(0,Fue-15) + DañoUsuario) * ModifClase.
    #[test]
    fn calcular_dano_formula() {
        // Arma 10, max 12, Fuerza 18, usuario 5, modif 1.0: 30 + 2.4*3 + 5 = 42.2 → 42.
        assert_eq!(formula_dano(10, 12, 18, 5, 1.0).unwrap(), 42);
        // Fuerza < 15 no suma.
        assert_eq!(formula_dano(10, 12, 10, 5, 1.0).unwrap(), 35);
        // ModifClase Single: 0.9f32 = 0.89999997…; 30 * 0.9f32 = 26.9999… → 27.
        assert_eq!(formula_dano(10, 0, 10, 0, 0.9).unwrap(), 27);
        // 5 * 0.5 = 2.5 → 2 (banker's).
        assert_eq!(formula_dano(1, 0, 10, 2, 0.5).unwrap(), 2);
    }

    /// SistemaCombate.bas:420: corte de meditación.
    #[test]
    fn umbral_meditar() {
        // 100/100 * 18 * 50 / 100 * 12 / 7 = 15.43 → Fix 15.
        assert_eq!(umbral_meditacion(100, 18, 50, 0), 15.0);
        // MinHP negativo ⇒ Fix hacia cero.
        assert_eq!(umbral_meditacion(-50, 18, 50, 5), -4.0); // -4.5 → Fix -4
    }

    /// SistemaCombate.bas:1359: CLng(ElDaño * (GiveEXP / MaxHP)).
    #[test]
    fn exp_por_golpe() {
        assert_eq!(exp_por_dano(10, 100, 40).unwrap(), 25);
        // 3 * (5/2) = 7.5 → 8 (banker's al par).
        assert_eq!(exp_por_dano(3, 5, 2).unwrap(), 8);
        assert_eq!(exp_por_dano(1, 5, 2).unwrap(), 2); // 2.5 → 2
    }

    /// Trabajo.bas:1182-1195: suerte de apuñalar (Int ⇒ floor).
    #[test]
    fn suerte_apunalar_por_clase() {
        // Asesino 100: ((0.003-0.002)*100+0.098)*100+4.25 = (0.1+0.098)*100+4.25 = 24.05 → 24.
        assert_eq!(suerte_apunalar(class::ASESINO as i32, 100).unwrap(), 24);
        // Otros 100: 3.61 + 4.39 = 8.0 exacto en Double → 8.
        assert_eq!(suerte_apunalar(class::GUERRERO as i32, 100).unwrap(), 8);
        assert_eq!(suerte_apunalar(class::GUERRERO as i32, 0).unwrap(), 4);
        // Clérigo 0: 4.93 → 4.
        assert_eq!(suerte_apunalar(class::CLERIGO as i32, 0).unwrap(), 4);
    }

    /// Trabajo.bas:1496-1529.
    #[test]
    fn suerte_de_desarmar() {
        assert_eq!(suerte_desarmar(0), 35);
        assert_eq!(suerte_desarmar(11), 30);
        assert_eq!(suerte_desarmar(95), 7);
        assert_eq!(suerte_desarmar(100), 5);
    }
}

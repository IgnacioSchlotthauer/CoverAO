//! Trabajo.bas: navegación, monturas, fogatas y modificadores por clase. El resto del
//! módulo (minería, tala, pesca, herrería...) se porta en la fase 5.9.

use crate::inv::{distancia, Obj};
use crate::send::font;
use crate::tcp::{I_CABEZA_MUERTO, I_CUERPO_MUERTO, NINGUN_ARMA, NINGUN_CASCO, NINGUN_ESCUDO};
use crate::world::World;
use ao_data::consts::{class, obj_type::OT_MONTURAS, skill};
use ao_data::maps::WorldPos;
use ao_data::objs::ObjData;
use ao_protocol::server::CarpItem;
use ao_protocol::ServerPacket;
use vb6compat::VbResult;

/// `FOGATA_APAG` (Declares.bas:292).
pub const FOGATA_APAG: i16 = 136;

/// `ModNavegacion` (Trabajo.bas:529).
pub fn mod_navegacion(clase: i32) -> f32 {
    if clase == class::MERCENARIO as i32 {
        1.0
    } else if clase == class::PESCADOR as i32 {
        1.2
    } else {
        2.3
    }
}

/// `ModFundicion` (Trabajo.bas:543).
pub fn mod_fundicion(clase: i32) -> f32 {
    if clase == class::MINERO as i32 {
        1.0
    } else if clase == class::HERRERO as i32 {
        1.2
    } else {
        3.0
    }
}

/// `ModCarpinteria` (Trabajo.bas:556).
pub fn mod_carpinteria(clase: i32) -> i16 {
    if clase == class::CARPINTERO as i32 {
        1
    } else {
        3
    }
}

/// `ModHerreriA` (Trabajo.bas:567).
pub fn mod_herreria(clase: i32) -> f32 {
    if clase == class::HERRERO as i32 {
        1.0
    } else if clase == class::MINERO as i32 {
        1.2
    } else {
        4.0
    }
}

/// `ModDomar` (Trabajo.bas:579).
pub fn mod_domar(clase: i32) -> i16 {
    if clase == class::DRUIDA as i32 || clase == class::CAZADOR as i32 {
        6
    } else if clase == class::CLERIGO as i32 {
        7
    } else {
        10
    }
}

/// D-100: uno de cada cuántos pasos montado o navegando intenta subir el skill.
pub const PASOS_POR_INTENTO_SKILL: i32 = 20;

impl World {
    /// D-100 (`skills_montar_navegar`): al caminar montado puede subir Equitación y al navegar,
    /// Navegación, con el `SubirSkill` de siempre (un intento cada
    /// [`PASOS_POR_INTENTO_SKILL`] pasos en promedio). En el VB6 ninguno de los dos sube por
    /// uso y las monturas piden de 25 a 70 de Equitación.
    pub fn skill_por_andar(&mut self, ui: i16) -> VbResult<()> {
        let f = &self.users[ui as usize].flags;
        let sk = if f.navegando == 1 {
            skill::NAVEGACION
        } else if f.montando == 1 {
            skill::EQUITACION
        } else {
            return Ok(());
        };
        if self.rng.random_number(1, PASOS_POR_INTENTO_SKILL) == 1 {
            self.subir_skill(ui, sk)?;
        }
        Ok(())
    }

    /// `DoNavega` (Trabajo.bas:117). Lo que pide el barco: [`World::navegacion_que_pide`].
    pub fn do_navega(&mut self, ui: i16, barco: &ObjData, slot: i16) -> VbResult<()> {
        let pide = self.navegacion_que_pide(self.users[ui as usize].clase, barco);
        let nav = self.users[ui as usize].stats.user_skills[(skill::NAVEGACION - 1) as usize];
        if (nav as i32) < pide {
            self.write_console_msg(
                1,
                ui,
                "No tenes suficientes conocimientos para usar este barco.",
                font::INFO,
            );
            self.write_console_msg(
                1,
                ui,
                &format!(
                    "Para usar este barco necesitas {pide} puntos en navegacion."
                ),
                font::INFO,
            );
            return Ok(());
        }
        let (armour, escudo, weapon, casco) = {
            let u = &mut self.users[ui as usize];
            u.invent.barco_obj_index = u.invent.slot(slot as i32)?.obj_index;
            u.invent.barco_slot = vb6compat::num::long_to_byte(slot as i32)?;
            (
                u.invent.armour_eqp_obj_index,
                u.invent.escudo_eqp_obj_index,
                u.invent.weapon_eqp_obj_index.max(u.invent.nudi_eqp_index),
                u.invent.casco_eqp_obj_index,
            )
        };
        if self.users[ui as usize].flags.navegando == 0 && self.opts.montar_navegar_v09 {
            // V0.9 `DoNavega`: subir al barco baja de la montura y te vuelve visible (D-252).
            if self.users[ui as usize].flags.montando == 1 {
                let u = &mut self.users[ui as usize];
                u.flags.montando = 0;
                u.invent.montura_obj_index = 0;
                u.invent.montura_slot = 0;
                self.write(ui, &ServerPacket::EquitateToggle);
            }
            self.hacer_visible(ui);
        }
        if self.users[ui as usize].flags.navegando == 0 {
            let propia = self.cuerpo_de_la_barca(self.users[ui as usize].invent.barco_obj_index);
            let u = &mut self.users[ui as usize];
            u.ch.head = 0;
            u.ch.body = if u.flags.muerto == 0 { propia.unwrap_or(84) } else { 87 };
            if propia.is_some() {
                // El `.exe` viejo sólo sabe que el 84 no lleva nada encima. Al bajar vuelven.
                (u.ch.weapon_anim, u.ch.shield_anim, u.ch.casco_anim) = (NINGUN_ARMA, NINGUN_ESCUDO, NINGUN_CASCO);
            }
            u.flags.navegando = 1;
        } else {
            self.users[ui as usize].flags.navegando = 0;
            if self.users[ui as usize].flags.muerto == 0 {
                let orig_head = self.users[ui as usize].orig_char.head;
                self.users[ui as usize].ch.head = orig_head;
                if armour > 0 {
                    self.users[ui as usize].ch.body = self.obj(armour)?.ropaje;
                } else {
                    self.dar_cuerpo_desnudo(ui);
                }
                if escudo > 0 {
                    self.users[ui as usize].ch.shield_anim = self.obj(escudo)?.shield_anim;
                }
                if weapon > 0 {
                    self.users[ui as usize].ch.weapon_anim = self.obj(weapon)?.weapon_anim;
                }
                if casco > 0 {
                    self.users[ui as usize].ch.casco_anim = self.obj(casco)?.casco_anim;
                }
            } else {
                let u = &mut self.users[ui as usize];
                u.ch.body = I_CUERPO_MUERTO;
                u.ch.head = I_CABEZA_MUERTO;
            }
        }
        self.refresh_user_char(ui);
        self.write(ui, &ServerPacket::NavigateToggle);
        if self.users[ui as usize].flags.navegando == 0 {
            self.mascotas_a_tierra(ui)?;
        }
        Ok(())
    }

    /// D-252: saca la invisibilidad y el ocultamiento, como V0.9 al montar o subir al barco.
    pub(crate) fn hacer_visible(&mut self, ui: i16) {
        let u = &mut self.users[ui as usize];
        if u.flags.invisible == 0 && u.flags.oculto == 0 {
            return;
        }
        u.flags.invisible = 0;
        u.flags.oculto = 0;
        u.counters.tiempo_oculto = 0;
        u.counters.invisibilidad = 0;
        let ci = u.ch.char_index;
        self.write_console_msg(1, ui, "Has vuelto a ser visible.", font::INFO);
        self.send_data(
            crate::send::SendTarget::ToPCArea,
            ui,
            &ServerPacket::SetInvisible {
                char_index: ci,
                invisible: false,
            },
        );
    }

    /// D-658: los huargos pasaron a ser sólo de los orcos. A quien ya tenía uno y es de otra raza se le cambia, en la misma
    /// casilla, por la montura del mismo precio que sí puede usar (`OtraRaza` en obj.dat). Devuelve el objeto que queda.
    pub(crate) fn montura_de_su_raza(&mut self, ui: i16, slot: u8) -> VbResult<i16> {
        let oi = self.users[ui as usize].invent.slot(slot as i32)?.obj_index;
        if oi < 1 || self.check_raza_usa_ropa(ui, oi) {
            return Ok(oi);
        }
        let d = self.obj(oi)?.clone();
        let Some(otra) = d.otra_raza.iter().copied().find(|&o| self.check_raza_usa_ropa(ui, o)) else {
            return Ok(oi);
        };
        let u = &mut self.users[ui as usize];
        u.invent.slot_mut(slot as i32)?.obj_index = otra;
        if u.invent.montura_slot == slot && u.invent.montura_obj_index == oi {
            u.invent.montura_obj_index = otra;
        }
        self.write_change_inventory_slot(ui, slot);
        let nueva = self.obj(otra)?.name.clone();
        self.info(ui, &format!("{}: ahora sólo le responde a los orcos. Te la cambiamos por {nueva}, que vale lo mismo.", d.name));
        Ok(otra)
    }

    /// D-658: lo mismo para quien entra montado en una que ya no es de su raza.
    pub fn montura_de_su_raza_al_entrar(&mut self, ui: i16) -> VbResult<()> {
        let u = &self.users[ui as usize];
        let (slot, antes) = (u.invent.montura_slot, u.invent.montura_obj_index);
        if u.flags.montando == 1 && (antes < 1 || self.obj(antes)?.obj_type != OT_MONTURAS) {
            // Quedó guardado montado en algo que ya no tiene: los golpes daban error y no le hacían nada.
            let i = &mut self.users[ui as usize].invent;
            (i.montura_slot, i.montura_obj_index) = (0, 0);
            return self.desmontar(ui);
        }
        if u.flags.montando != 1 || slot == 0 || u.invent.slot(slot as i32)?.obj_index != antes {
            return Ok(());
        }
        let oi = self.montura_de_su_raza(ui, slot)?;
        if oi != antes && self.users[ui as usize].flags.muerto == 0 {
            self.users[ui as usize].ch.body = self.obj(oi)?.ropaje;
            self.refresh_user_char(ui);
        }
        Ok(())
    }

    /// `DoEquita` (Trabajo.bas:173).
    pub fn do_equita(&mut self, ui: i16, obj: i16, slot: i16) -> VbResult<()> {
        if !self.clase_puede_usar_item(ui, obj) || !self.check_raza_usa_ropa(ui, obj) {
            return Ok(());
        }
        let d = self.obj(obj)?.clone();
        let v09 = self.opts.montar_navegar_v09;
        // El VB6 no lee `MinSkill` de las monturas (vale 0); V0.9 sí (D-252).
        let min_skill = if v09 { d.min_skill } else { 0 };
        let equit = self.users[ui as usize].stats.user_skills[(skill::EQUITACION - 1) as usize];
        if (equit as i16) < min_skill {
            self.write_console_msg(
                1,
                ui,
                &format!(
                    "Para usar esta montura necesitas {} puntos en equitación.",
                    min_skill
                ),
                font::INFO,
            );
            return Ok(());
        }
        let pos = self.users[ui as usize].pos;
        if self.users[ui as usize].flags.montando == 0 {
            let trigger_no = self.tile(pos.map, pos.x, pos.y)?.trigger >= 20;
            if v09 {
                // V0.9 `DoEquita`: ni en `Trigger >= 20` ni en un dungeon, con aviso.
                let dungeon = self.map_info(pos.map)?.zona.trim().eq_ignore_ascii_case("DUNGEON");
                if trigger_no || dungeon {
                    self.write_console_msg(1, ui, "No puedes montar aquí.", font::INFO);
                    return Ok(());
                }
            } else if trigger_no {
                return Ok(());
            }
            if v09 {
                self.hacer_visible(ui);
            }
        }
        {
            let u = &mut self.users[ui as usize];
            u.invent.montura_obj_index = u.invent.slot(slot as i32)?.obj_index;
            u.invent.montura_slot = vb6compat::num::long_to_byte(slot as i32)?;
        }
        if self.users[ui as usize].flags.montando == 0 {
            let u = &mut self.users[ui as usize];
            u.ch.head = 0;
            if u.flags.muerto == 0 {
                u.ch.body = d.ropaje;
            } else {
                u.ch.body = I_CUERPO_MUERTO;
                u.ch.head = I_CABEZA_MUERTO;
            }
            u.ch.head = u.orig_char.head;
            u.flags.montando = 1;
            if v09 {
                // D-264: V0.9 `DoEquita` esconde el arma al montar.
                u.ch.weapon_anim = NINGUN_ARMA;
            }
            self.refresh_user_char(ui);
            self.write(ui, &ServerPacket::EquitateToggle);
            return Ok(());
        }
        self.desmontar(ui)
    }

    /// Bajar de la montura (rama de `DoEquita` con `Montando = 1`), sin chequeos de clase ni
    /// skill: también la usa la bajada automática (D-286).
    pub fn desmontar(&mut self, ui: i16) -> VbResult<()> {
        let v09 = self.opts.montar_navegar_v09;
        let armour = self.users[ui as usize].invent.armour_eqp_obj_index;
        self.users[ui as usize].flags.montando = 0;
        if v09 {
            // V0.9: al bajar ya no hay montura puesta.
            let u = &mut self.users[ui as usize];
            u.invent.montura_obj_index = 0;
            u.invent.montura_slot = 0;
        }
        if self.users[ui as usize].flags.muerto == 0 {
            let oh = self.users[ui as usize].orig_char.head;
            self.users[ui as usize].ch.head = oh;
            if armour > 0 {
                self.users[ui as usize].ch.body = self.obj(armour)?.ropaje;
            } else {
                self.dar_cuerpo_desnudo(ui);
            }
            if v09 {
                // D-264: V0.9 vuelve a mostrar escudo, arma y casco al bajar.
                let (e, w, c) = {
                    let i = &self.users[ui as usize].invent;
                    (i.escudo_eqp_obj_index, i.weapon_eqp_obj_index.max(i.nudi_eqp_index), i.casco_eqp_obj_index)
                };
                if e > 0 {
                    self.users[ui as usize].ch.shield_anim = self.obj(e)?.shield_anim;
                }
                if w > 0 {
                    self.users[ui as usize].ch.weapon_anim = self.obj(w)?.weapon_anim;
                }
                if c > 0 {
                    self.users[ui as usize].ch.casco_anim = self.obj(c)?.casco_anim;
                }
            }
        } else {
            let u = &mut self.users[ui as usize];
            u.ch.body = I_CUERPO_MUERTO;
            u.ch.head = I_CABEZA_MUERTO;
            u.ch.shield_anim = NINGUN_ESCUDO;
            u.ch.weapon_anim = NINGUN_ARMA;
            u.ch.casco_anim = NINGUN_CASCO;
        }
        self.refresh_user_char(ui);
        self.write(ui, &ServerPacket::EquitateToggle);
        Ok(())
    }

    /// `TratarDeHacerFogata` (Trabajo.bas:741).
    pub fn tratar_de_hacer_fogata(&mut self, map: i16, x: i16, y: i16, ui: i16) -> VbResult<()> {
        if !self.legal_pos(map, x, y, false, true)? {
            return Ok(());
        }
        let pos_madera = WorldPos { map, x, y };
        let info = self.tile(map, x, y)?.obj_info;
        if info.obj_index != 58 {
            self.write_console_msg(
                1,
                ui,
                "Necesitas hacer clic sobre la leña para hacer ramitas",
                font::INFO,
            );
            return Ok(());
        }
        if distancia(pos_madera, self.users[ui as usize].pos) > 2 {
            self.write_console_msg(
                1,
                ui,
                "Estás demasiado lejos para prender la fogata.",
                font::INFO,
            );
            return Ok(());
        }
        if self.users[ui as usize].flags.muerto == 1 {
            self.write_console_msg(1, ui, "No puedes hacer fogatas estando muerto.", font::INFO);
            return Ok(());
        }
        if info.amount < 3 {
            self.write_console_msg(
                1,
                ui,
                "Necesitas por lo menos tres troncos para hacer una fogata.",
                font::INFO,
            );
            return Ok(());
        }
        let sup = self.users[ui as usize].stats.user_skills[(skill::SUPERVIVENCIA - 1) as usize];
        let suerte: i32 = if sup < 6 {
            3
        } else if sup <= 34 {
            2
        } else {
            1
        };
        let exito = self.rng.random_number(1, suerte);
        if exito == 1 {
            let obj = Obj {
                obj_index: FOGATA_APAG,
                amount: info.amount / 3,
            };
            self.write_console_msg(
                1,
                ui,
                &format!("Has hecho {} fogatas.", obj.amount),
                font::INFO,
            );
            self.make_obj(obj, map, x, y)?;
            self.users[ui as usize].flags.target_obj = FOGATA_APAG;
        } else if self.users[ui as usize].flags.ultimo_mensaje != 10 {
            self.write_console_msg(1, ui, "No has podido hacer la fogata.", font::INFO);
            self.users[ui as usize].flags.ultimo_mensaje = 10;
        }
        self.subir_skill(ui, skill::SUPERVIVENCIA)?;
        Ok(())
    }

    /// La carpintería más difícil que hace su clase con lo que sabe.
    pub(crate) fn tope_carpinteria(&self, ui: i16) -> i16 {
        self.skill_de(ui, skill::CARPINTERIA) as i16 / mod_carpinteria(self.users[ui as usize].clase)
    }

    /// `WriteCarpenterObjects` (Protocol.bas:14820).
    /// Devuelve cuántos objetos se listaron.
    pub fn write_carpenter_objects(&mut self, ui: i16) -> usize {
        let tope = self.tope_carpinteria(ui);
        let mut items = Vec::new();
        let validas = self.opts.recetas_validas;
        for &oi in self.data.obj_carpintero.iter() {
            let Ok(d) = self.obj(oi) else {
                tracing::error!("WriteCarpenterObjects: objeto {oi} inválido");
                if validas {
                    continue;
                }
                return 0;
            };
            // D-111: lo que `HandleCraftCarpenter` nunca deja construir (`SkCarpinteria = 0`).
            if validas && (d.sk_carpinteria == 0 || d.name.is_empty() || items.iter().any(|x: &CarpItem| x.index == oi)) {
                continue;
            }
            if d.sk_carpinteria <= tope {
                items.push(CarpItem {
                    name: d.name.clone(),
                    madera: d.madera,
                    index: oi,
                });
            }
        }
        let n = items.len();
        self.write(ui, &ServerPacket::CarpenterObjects { items });
        n
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vb6compat::num::clng;

    /// Trabajo.bas:119: `ModNave As Long` redondea ModNavegacion con CLng (2.3 → 2, 1.2 → 1).
    #[test]
    fn mod_nave_redondeado() {
        assert_eq!(
            clng(mod_navegacion(class::PESCADOR as i32) as f64).unwrap(),
            1
        );
        assert_eq!(clng(mod_navegacion(class::MAGO as i32) as f64).unwrap(), 2);
        assert_eq!(
            clng(mod_navegacion(class::MERCENARIO as i32) as f64).unwrap(),
            1
        );
    }

    /// Trabajo.bas:556-590.
    #[test]
    fn modificadores() {
        assert_eq!(mod_carpinteria(class::CARPINTERO as i32), 1);
        assert_eq!(mod_carpinteria(class::MAGO as i32), 3);
        assert_eq!(mod_domar(class::CLERIGO as i32), 7);
        assert_eq!(mod_domar(class::CAZADOR as i32), 6);
        assert_eq!(mod_herreria(class::MINERO as i32), 1.2);
        assert_eq!(mod_fundicion(class::GUERRERO as i32), 3.0);
    }
}

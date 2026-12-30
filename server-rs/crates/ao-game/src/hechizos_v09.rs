//! D-145 (`[compat] hechizos_v09`): efectos de `Hechizos.dat` de CoverAO que el VB6 de este
//! repo no lee. Fuentes: CoverAO V0.9 (`modHechizos.bas`: área en `HechizoTerrenoEstado`
//! 437-470, `Sanacion` 1081, resurrección completa del 54 en 1037) e InmortalAO
//! (`modHechizos.bas`: `Desencantar` 1438, `Metamorfosis` 1661; `General.bas`
//! `DoMetamorfosis`/`EfectoMetamorfosis` 1350-1390).
//!
//! Diferencias con V0.9: el área mide `AreaEfecto` de diámetro (radio `AreaEfecto / 2`, mínimo
//! 1; V0.9 usa siempre 3×3 aunque el dato diga otra cosa) y se centra en la baldosa, el usuario
//! o el NPC elegido según el `Target` del hechizo; las curaciones de área no curan a criaturas
//! ajenas (sólo a las mascotas del lanzador) y los daños de área no pegan a las propias.

use crate::consts::trigger6;
use crate::hechizos::{target_type, tipo_hechizo};
use crate::send::font;
use crate::tcp::{NINGUN_ARMA, NINGUN_CASCO, NINGUN_ESCUDO};
use crate::world::World;
use ao_data::consts::skill;
use ao_data::spells::Hechizo;
use ao_protocol::ServerPacket;
use vb6compat::VbResult;

impl World {
    /// `true` si el hechizo es de área y hay que tirarlo con [`World::lanzar_hechizo_area`].
    pub fn es_hechizo_de_area(&self, sp: &Hechizo) -> bool {
        self.opts.hechizos_v09
            && sp.hechizo_de_area != 0
            && sp.area_efecto > 0
            && (sp.tipo == tipo_hechizo::PROPIEDADES || sp.tipo == tipo_hechizo::ESTADO)
    }

    /// Hechizos de área (D-145): aplica el hechizo `uh` a cada usuario y NPC dentro del
    /// cuadrado de radio `AreaEfecto / 2` alrededor del objetivo. Cobra maná una sola vez si
    /// afectó a alguien.
    pub fn lanzar_hechizo_area(&mut self, ui: i16, uh: i16) -> VbResult<()> {
        let sp = self.data.spells.get(uh as i32)?.clone();
        if self.hechizo_de_area_espera(ui, uh) {
            return Ok(());
        }
        if !self.users[ui as usize].flags.modo_combate {
            self.write_console_msg(
                1,
                ui,
                "Debes estar en modo de combate para lanzar este hechizo.",
                font::INFO,
            );
            return Ok(());
        }
        let (tu, tn, upos, tmap, tx, ty) = {
            let u = &self.users[ui as usize];
            (
                u.flags.target_user,
                u.flags.target_npc,
                u.pos,
                u.flags.target_map,
                u.flags.target_x,
                u.flags.target_y,
            )
        };
        let centro = if sp.target == target_type::TERRENO {
            Some((tmap, tx, ty))
        } else if tu > 0 && sp.target != target_type::NPC {
            let p = self.user(tu as i32)?.pos;
            Some((p.map, p.x, p.y))
        } else if tn > 0 && sp.target != target_type::USUARIOS {
            let p = self.npc(tn as i32)?.pos;
            Some((p.map, p.x, p.y))
        } else {
            None
        };
        let Some((m, cx, cy)) = centro else {
            self.write_console_msg(1, ui, "Target invalido.", font::INFO);
            return Ok(());
        };
        if m != upos.map || (cy - upos.y).abs() > crate::consts::RANGO_VISION_Y {
            self.write_console_msg(
                1,
                ui,
                "Estas demasiado lejos para lanzar este hechizo.",
                font::WARNING,
            );
            return Ok(());
        }
        let ayuda = sp.sube_h_p == 1
            || sp.sanacion == 1
            || sp.remover_paralisis == 1
            || sp.cura_veneno == 1
            || sp.remover_estupidez == 1;
        let r = (sp.area_efecto / 2).max(1);

        // Objetivos (antes de aplicar nada: un NPC muerto deja la baldosa).
        let mut usuarios = Vec::new();
        let mut npcs = Vec::new();
        for y in (cy - r)..=(cy + r) {
            for x in (cx - r)..=(cx + r) {
                if !self.in_map_bounds(m, x, y) {
                    continue;
                }
                let t = self.tile(m, x, y)?;
                let (u2, n2) = (t.user_index, t.npc_index);
                if u2 > 0 && self.users[u2 as usize].flags.muerto == 0 {
                    let ok = if ayuda {
                        // Silencioso: el chequeo de "ayudar a un criminal" de los hechizos
                        // comunes avisaría una vez por cada uno.
                        !(self.trigger_zona_pelea(ui, u2) != trigger6::PERMITE
                            && ((self.criminal(u2) && !self.criminal(ui))
                                || self.ayuda_bloqueada_por_bando(ui, u2)))
                    } else {
                        u2 != ui
                    };
                    if ok {
                        usuarios.push(u2);
                    }
                }
                if n2 > 0 {
                    let n = &self.npcs[n2 as usize];
                    let ok = if ayuda {
                        n.maestro_user == ui
                    } else {
                        // Las mascotas de los de su bando no: si no, las mataba sin querer o avisaba por cada una.
                        n.attackable != 0
                            && n.maestro_user != ui
                            && !(n.maestro_user > 0
                                && self.opts.alineacion
                                && self.mismo_bando(ui, n.maestro_user)
                                && self.trigger_zona_pelea(ui, n.maestro_user) != trigger6::PERMITE)
                    };
                    if ok {
                        npcs.push(n2);
                    }
                }
            }
        }

        self.decir_palabras_magicas(&sp.palabras_magicas, ui);
        self.palabras_dichas = true;
        let mut alguno = false;
        let mut tocados = Vec::new();
        for &u2 in &usuarios {
            if self.users[u2 as usize].flags.muerto != 0 {
                continue;
            }
            {
                let f = &mut self.users[ui as usize].flags;
                f.target_user = u2;
                f.target_npc = 0;
            }
            let mut b = false;
            let r = if sp.tipo == tipo_hechizo::PROPIEDADES {
                self.hechizo_prop_usuario(ui, &mut b)
            } else {
                self.hechizo_estado_usuario(ui, &mut b)
            };
            if let Err(e) = r {
                self.palabras_dichas = false;
                return Err(e);
            }
            if b {
                alguno = true;
                tocados.push(u2);
                if ayuda {
                    self.anotar_ayuda(ui, u2); // D-523
                }
            }
            if self.users[ui as usize].flags.muerto != 0 {
                break;
            }
        }
        for &n2 in &npcs {
            if !self.npcs[n2 as usize].flags.npc_active {
                continue;
            }
            {
                let f = &mut self.users[ui as usize].flags;
                f.target_user = 0;
                f.target_npc = n2;
            }
            let mut b = false;
            let r = if sp.tipo == tipo_hechizo::PROPIEDADES {
                self.hechizo_prop_npc(uh, n2, ui, &mut b)
            } else {
                self.hechizo_estado_npc(n2, uh, &mut b, ui)
            };
            if let Err(e) = r {
                self.palabras_dichas = false;
                return Err(e);
            }
            alguno |= b;
        }
        self.palabras_dichas = false;
        {
            let f = &mut self.users[ui as usize].flags;
            f.target_user = 0;
            f.target_npc = 0;
        }
        // D-429: la criatura atacada es la elegida, no la última que tocó el área (el familiar
        // va contra esa).
        if self.opts.familiar_sigue_objetivo
            && tn > 0
            && npcs.contains(&tn)
            && self.npcs[tn as usize].flags.npc_active
            && self.npcs[tn as usize].flags.attacked_by == ui
        {
            self.users[ui as usize].flags.npc_atacado = tn;
        }
        if alguno {
            if !ayuda {
                self.empezar_espera_de_area(ui, &sp); // D-637
            }
            self.subir_skill(ui, skill::MAGIA)?;
            let mana = self.mana_que_gasta(ui, &sp);
            let st = &mut self.users[ui as usize].stats;
            st.min_man = crate::hechizos::mana_tras_lanzar(st.min_man, mana, None)?;
            st.min_sta = (st.min_sta - sp.sta_requerido).max(0);
            self.write_update_user_stats(ui)?;
            for u2 in tocados {
                if u2 != ui && self.users[u2 as usize].flags.user_logged {
                    self.write_update_user_stats(u2)?;
                }
            }
        } else if usuarios.is_empty() && npcs.is_empty() {
            self.write_console_msg(1, ui, "El hechizo no alcanzó a nadie.", font::INFO);
        }
        Ok(())
    }

    /// `Sanacion` (D-145): además de curar, quita veneno, parálisis, ceguera y estupidez
    /// (V0.9 quita veneno; su hechizo 32 también trae `RemoverParalisis`/`RemoverEstupidez`).
    pub fn sanar_estados(&mut self, tu: i16) {
        let (par, ceg, est) = {
            let f = &mut self.users[tu as usize].flags;
            f.envenenado = 0;
            // El cliente alterna su parálisis con cada `ParalizeOK`: sólo se manda si estaba
            // paralizado (una inmovilización vieja que quedó con `Paralizado = 0` no cuenta).
            let par = f.paralizado == 1;
            f.paralizado = 0;
            f.inmovilizado = 0;
            let ceg = std::mem::take(&mut f.ceguera) != 0;
            let est = std::mem::take(&mut f.estupidez) != 0;
            (par, ceg, est)
        };
        if par {
            self.users[tu as usize].counters.paralisis = 0;
            self.write(tu, &ServerPacket::ParalizeOK);
        }
        if ceg {
            self.write(tu, &ServerPacket::BlindNoMore);
        }
        if est {
            self.write(tu, &ServerPacket::DumbNoMore);
        }
        if ceg || est {
            self.users[tu as usize].counters.ceguera = 0;
        }
    }

    /// `Desencantar` (D-145, InmortalAO modHechizos.bas:1438): quita veneno, ceguera,
    /// estupidez y la metamorfosis del objetivo. Devuelve si hizo algo.
    pub fn desencantar(&mut self, tu: i16) -> bool {
        let (ven, ceg, est, meta) = {
            let f = &self.users[tu as usize].flags;
            (f.envenenado, f.ceguera, f.estupidez, f.metamorfosis)
        };
        if ven == 0 && ceg == 0 && est == 0 && meta == 0 {
            return false;
        }
        {
            let f = &mut self.users[tu as usize].flags;
            f.envenenado = 0;
            f.ceguera = 0;
            f.estupidez = 0;
        }
        if ceg != 0 {
            self.write(tu, &ServerPacket::BlindNoMore);
        }
        if est != 0 {
            self.write(tu, &ServerPacket::DumbNoMore);
        }
        if ceg != 0 || est != 0 {
            self.users[tu as usize].counters.ceguera = 0;
        }
        if meta != 0 {
            self.quitar_metamorfosis(tu);
        }
        true
    }

    /// `Metamorfosis` (D-145, InmortalAO): el lanzador toma el cuerpo `Body`/`Head` del
    /// hechizo, sin arma, escudo ni casco visibles, por `IntervaloInvisible * 2` pasos del timer
    /// de usuarios. Se lanza siempre sobre uno mismo (`AutoLanzar=1` en los datos). Mientras
    /// dura no se puede cambiar el equipo, montar ni navegar.
    pub fn lanzar_metamorfosis(&mut self, ui: i16, uh: i16) -> VbResult<()> {
        let sp = self.data.spells.get(uh as i32)?.clone();
        let f = &self.users[ui as usize].flags;
        let aviso = if f.montando == 1 {
            Some("¡Estás montando!")
        } else if f.navegando == 1 {
            Some("¡Estás navegando!")
        } else if f.metamorfosis == 1 {
            Some("Ya estás transformado.")
        } else if sp.body <= 0 {
            Some("El hechizo no tiene efecto.")
        } else {
            None
        };
        if let Some(a) = aviso {
            self.write_console_msg(1, ui, a, font::INFO);
            return Ok(());
        }
        let antes = self.users[ui as usize].ch;
        {
            let u = &mut self.users[ui as usize];
            u.flags.metamorfosis = 1;
            u.flags.meta_char = Some(antes);
            u.counters.metamorfosis = 0;
            u.flags.target_user = ui;
            u.flags.target_npc = 0;
        }
        self.change_user_char(
            ui,
            sp.body,
            sp.head,
            antes.heading as u8,
            NINGUN_ARMA,
            NINGUN_ESCUDO,
            NINGUN_CASCO,
        );
        self.info_hechizo(ui)?;
        self.users[ui as usize].flags.target_user = 0;
        self.subir_skill(ui, skill::MAGIA)?;
        let mana = self.mana_que_gasta(ui, &sp);
        let st = &mut self.users[ui as usize].stats;
        st.min_man = crate::hechizos::mana_tras_lanzar(st.min_man, mana, None)?;
        st.min_sta = (st.min_sta - sp.sta_requerido).max(0);
        self.write_update_user_stats(ui)
    }

    /// Vuelve al aspecto de antes de la metamorfosis (`EfectoMetamorfosis` al terminar).
    pub fn quitar_metamorfosis(&mut self, ui: i16) {
        let (antes, heading) = {
            let u = &mut self.users[ui as usize];
            u.flags.metamorfosis = 0;
            u.counters.metamorfosis = 0;
            (u.flags.meta_char.take(), u.ch.heading)
        };
        let Some(c) = antes else {
            return;
        };
        self.change_user_char(
            ui,
            c.body,
            c.head,
            heading as u8,
            c.weapon_anim,
            c.shield_anim,
            c.casco_anim,
        );
        self.write_console_msg(1, ui, "Has vuelto a tu forma original.", font::INFO);
    }

    /// `EfectoMetamorfosis` (InmortalAO General.bas:1369), en el timer de usuarios.
    pub fn efecto_metamorfosis(&mut self, ui: i16) {
        let tope = self.data.server_ini.intervalos.intervalo_invisible as i32 * 2;
        let u = &mut self.users[ui as usize];
        if u.counters.metamorfosis < tope {
            u.counters.metamorfosis += 1;
        } else {
            self.quitar_metamorfosis(ui);
        }
    }

    /// Mientras dura la metamorfosis no se cambia el equipo (cambiaría el cuerpo).
    pub fn bloquea_por_metamorfosis(&mut self, ui: i16) -> bool {
        if self.opts.hechizos_v09 && self.users[ui as usize].flags.metamorfosis == 1 {
            self.write_console_msg(
                1,
                ui,
                "No puedes hacer eso mientras estás transformado.",
                font::INFO,
            );
            return true;
        }
        false
    }
}

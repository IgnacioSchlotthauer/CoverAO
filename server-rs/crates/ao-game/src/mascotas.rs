//! Mascotas: `WarpMascotas` (Modulo_UsUaRiOs.bas:1405), `TiempoInvocacion`
//! (General.bas:955), `Expresar` (GameLogic.bas:625) y los handlers
//! PetStand/PetFollow/Train/TrainList de `Protocol.bas`.
//!
//! La doma (`DoDomar`), la invocación (`HechizoInvocacion`), el respawn al
//! conectar y el borrado al cerrar ya están en `oficios.rs`, `hechizos.rs` y
//! `tcp.rs`.

use crate::inv::distancia;
use crate::npc::tipo_ai;
use crate::send::{font, SendTarget};
use crate::usuarios::{chat_over_head, VB_WHITE};
use crate::world::World;
use ao_data::consts::{npc_type, MAXMASCOTAS, MAXMASCOTASENTRENADOR};
use ao_protocol::ServerPacket;
use vb6compat::VbResult;

impl World {
    /// `WarpMascotas` (Modulo_UsUaRiOs.bas:1405).
    ///
    /// Como en el original, `iMinHP`, `PetRespawn` y `PetTiempoDeVida` se
    /// declaran a nivel de procedimiento y arrastran su valor entre mascotas
    /// (R-063). D-647: si no hay tierra cerca (navegando), la mascota espera y vuelve al bajar del barco o en el próximo mapa; el VB6 daba
    /// error 9 y se perdía.
    pub fn warp_mascotas(&mut self, ui: i16) -> VbResult<()> {
        let mut nro_pets = self.users[ui as usize].nro_mascotas;
        let can_warp = self.map_info(self.users[ui as usize].pos.map)?.pk;
        let mut invocados_matados: i16 = 0;
        let mut pet_respawn = false;
        let mut pet_tiempo_de_vida: i32 = 0;
        let mut i_min_hp: i32 = 0;
        let mut sin_lugar = false;
        for i in 0..MAXMASCOTAS as usize {
            let index = self.users[ui as usize].mascotas_index[i];
            let pet_type;
            if index > 0 {
                if self.npc(index as i32)?.contadores.tiempo_existencia > 0 {
                    self.quitar_npc(index);
                    self.users[ui as usize].mascotas_index[i] = 0;
                    invocados_matados += 1;
                    nro_pets -= 1;
                    pet_type = 0;
                } else {
                    pet_type = self.users[ui as usize].mascotas_type[i];
                    i_min_hp = self.npc(index as i32)?.stats.min_hp;
                    self.quitar_npc(index);
                    self.users[ui as usize].mascotas_type[i] = pet_type;
                }
            } else if self.users[ui as usize].mascotas_type[i] > 0 {
                pet_respawn = true;
                pet_type = self.users[ui as usize].mascotas_type[i];
                pet_tiempo_de_vida = 0;
            } else {
                pet_type = 0;
            }

            if pet_type > 0 && can_warp {
                let pos = self.users[ui as usize].pos;
                let index = self.spawn_npc(pet_type, pos, false, pet_respawn)?;
                self.users[ui as usize].mascotas_index[i] = index;
                if index == 0 {
                    sin_lugar = true;
                    continue;
                }
                {
                    let n = self.npc_mut_checked(index as i32)?;
                    if i_min_hp != 0 {
                        n.stats.min_hp = i_min_hp;
                    }
                }
                let n = self.npc_mut_checked(index as i32)?;
                n.maestro_user = ui;
                n.movement = tipo_ai::SIGUE_AMO;
                n.target = 0;
                n.target_npc = 0;
                n.contadores.tiempo_existencia = pet_tiempo_de_vida;
                self.follow_amo(index);
            }
        }
        if invocados_matados > 0 {
            self.write_console_msg(
                1,
                ui,
                "Pierdes el control de tus mascotas invocadas.",
                font::INFO,
            );
        }
        if sin_lugar {
            self.info(ui, "Tus mascotas no pueden transitar este mapa. Te esperan en tierra firme.");
        }
        if !can_warp {
            self.write_console_msg(
                1,
                ui,
                "No se permiten mascotas en zona segura. Éstas te esperarán afuera.",
                font::INFO,
            );
        }
        self.users[ui as usize].nro_mascotas = nro_pets;
        Ok(())
    }

    /// D-647: al bajar del barco vuelven las que esperaban en tierra firme.
    pub fn mascotas_a_tierra(&mut self, ui: i16) -> VbResult<()> {
        let u = &self.users[ui as usize];
        let pos = u.pos;
        if u.flags.muerto != 0 || !self.map_info(pos.map)?.pk {
            return Ok(());
        }
        for i in 0..MAXMASCOTAS as usize {
            let u = &self.users[ui as usize];
            let tipo = u.mascotas_type[i];
            if tipo <= 0 || u.mascotas_index[i] != 0 {
                continue;
            }
            let ni = self.spawn_npc(tipo, pos, true, true)?;
            if ni > 0 {
                self.users[ui as usize].mascotas_index[i] = ni;
                self.npc_mut_checked(ni as i32)?.maestro_user = ui;
                self.follow_amo(ni);
            }
        }
        Ok(())
    }

    /// `TiempoInvocacion` (General.bas:955): descuenta la vida de las
    /// invocaciones y las mata al llegar a 0.
    pub fn tiempo_invocacion(&mut self, ui: i16) -> VbResult<()> {
        // D-430: con tiempos las invocaciones duran 60 s por reloj (`invocaciones_juego`).
        if self.opts.invocaciones_con_tiempos {
            return Ok(());
        }
        for i in 0..MAXMASCOTAS as usize {
            let mi = self.users[ui as usize].mascotas_index[i];
            if mi > 0 {
                let n = self.npc_mut_checked(mi as i32)?;
                if n.contadores.tiempo_existencia > 0 {
                    n.contadores.tiempo_existencia -= 1;
                    if n.contadores.tiempo_existencia == 0 {
                        self.muere_npc(mi, 0);
                    }
                }
            }
        }
        Ok(())
    }

    /// `Expresar` (GameLogic.bas:625).
    pub fn expresar(&mut self, ni: i16, ui: i16) -> VbResult<()> {
        let nro = self.npc(ni as i32)?.nro_expresiones;
        if nro > 0 {
            let r = self.rng.random_number(1, nro as i32);
            let n = self.npc(ni as i32)?;
            let texto = n
                .expresiones
                .get((r - 1) as usize)
                .cloned()
                .ok_or(vb6compat::VbError::SubscriptOutOfRange)?;
            let ci = n.ch.char_index;
            self.send_data(
                SendTarget::ToPCArea,
                ui,
                &chat_over_head(&texto, ci, VB_WHITE),
            );
        }
        Ok(())
    }

    /// Validación común de PetStand/PetFollow/TrainList. Devuelve el NPC.
    fn validar_npc_cercano(&mut self, ui: i16, sin_target: &str) -> VbResult<Option<i16>> {
        if self.users[ui as usize].flags.muerto == 1 {
            self.write_console_msg(1, ui, "¡¡Estás muerto!!", font::INFO);
            return Ok(None);
        }
        let tn = self.users[ui as usize].flags.target_npc;
        if tn == 0 {
            self.write_console_msg(1, ui, sin_target, font::INFO);
            return Ok(None);
        }
        if distancia(self.npc(tn as i32)?.pos, self.users[ui as usize].pos) > 10 {
            self.write_console_msg(1, ui, "Estás demasiado lejos.", font::INFO);
            return Ok(None);
        }
        Ok(Some(tn))
    }

    /// `HandlePetStand` (Protocol.bas:4710).
    pub fn handle_pet_stand(&mut self, ui: i16) -> VbResult<()> {
        let Some(tn) = self.validar_npc_cercano(
            ui,
            "Primero tenés que seleccionar un personaje: hacé clic izquierdo sobre él.",
        )?
        else {
            return Ok(());
        };
        if self.npc(tn as i32)?.maestro_user != ui {
            return Ok(());
        }
        self.npc_mut_checked(tn as i32)?.movement = tipo_ai::ESTATICO;
        self.expresar(tn, ui)
    }

    /// `HandlePetFollow` (Protocol.bas:4753).
    pub fn handle_pet_follow(&mut self, ui: i16) -> VbResult<()> {
        let Some(tn) = self.validar_npc_cercano(
            ui,
            "Primero tenés que seleccionar un personaje: hacé clic izquierdo sobre él.",
        )?
        else {
            return Ok(());
        };
        if self.npc(tn as i32)?.maestro_user != ui {
            return Ok(());
        }
        self.follow_amo(tn);
        self.expresar(tn, ui)
    }

    /// `HandleTrainList` (Protocol.bas:4796).
    pub fn handle_train_list(&mut self, ui: i16) -> VbResult<()> {
        let Some(tn) = self.validar_npc_cercano(
            ui,
            "Primero tenés que seleccionar un personaje: hacé clic izquierdo sobre él.",
        )?
        else {
            return Ok(());
        };
        if self.npc(tn as i32)?.npc_type != npc_type::ENTRENADOR as i32 {
            return Ok(());
        }
        self.write_trainer_creature_list(ui, tn)
    }

    /// `WriteTrainerCreatureList` (Protocol.bas:15306): nombres separados por
    /// `vbNullChar`.
    pub fn write_trainer_creature_list(&mut self, ui: i16, ni: i16) -> VbResult<()> {
        let n = self.npc(ni as i32)?;
        let nombres: Vec<&str> = (1..=n.nro_criaturas.max(0) as usize)
            .map(|i| {
                n.criaturas
                    .get(i - 1)
                    .map(|c| c.npc_name.as_str())
                    .unwrap_or("")
            })
            .collect();
        let s = nombres.join("\0");
        self.write(ui, &ServerPacket::TrainerCreatureList { str: s });
        Ok(())
    }

    /// `HandleTrain` (Protocol.bas:3038).
    pub fn handle_train(&mut self, ui: i16, pet_index: u8) -> VbResult<()> {
        let tn = self.users[ui as usize].flags.target_npc;
        if tn == 0 {
            return Ok(());
        }
        let n = self.npc(tn as i32)?;
        if n.npc_type != npc_type::ENTRENADOR as i32 {
            return Ok(());
        }
        if n.mascotas < MAXMASCOTASENTRENADOR as i16 {
            if pet_index > 0 && (pet_index as i16) < n.nro_criaturas + 1 {
                let num = n
                    .criaturas
                    .get(pet_index as usize - 1)
                    .map(|c| c.npc_index)
                    .ok_or(vb6compat::VbError::SubscriptOutOfRange)?;
                let pos = n.pos;
                let spawned = self.spawn_npc(num, pos, true, false)?;
                if spawned > 0 {
                    self.npc_mut_checked(spawned as i32)?.maestro_npc = tn;
                    self.npc_mut_checked(tn as i32)?.mascotas += 1;
                }
            }
        } else {
            let ci = n.ch.char_index;
            self.send_data(
                SendTarget::ToPCArea,
                ui,
                &chat_over_head(
                    "No puedo traer más criaturas, mata las existentes!",
                    ci,
                    VB_WHITE,
                ),
            );
        }
        Ok(())
    }
}

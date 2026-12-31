//! Muerte y resurrección de usuarios y NPCs, reputación y expulsiones de facción
//! (Modulo_UsUaRiOs.bas, MODULO_NPCs.bas, ModFacciones.bas, praetorians.bas).

use crate::consts::*;
use crate::inv::Obj;
use crate::npc::{tipo_ai, Npc};
use crate::party::Origen;
use crate::send::{font, SendTarget};
use crate::tcp::{I_CABEZA_MUERTO, I_CUERPO_MUERTO, NINGUN_ARMA, NINGUN_CASCO, NINGUN_ESCUDO};
use crate::world::World;
use ao_data::consts::{attr, gender, npc_type, player_type, MAXMASCOTAS};
use ao_protocol::ServerPacket;
use vb6compat::{VbError, VbResult};

impl World {
    /// `esPretoriano` (praetorians.bas:66).
    pub fn es_pretoriano(&self, ni: i16) -> i16 {
        let Ok(n) = self.npc(ni as i32) else {
            tracing::error!("Error en NPCAI.EsPretoriano?");
            return 0;
        };
        match n.numero {
            pretoriano::PRCLER => 1,
            pretoriano::PRMAGO => 2,
            pretoriano::PRCAZA => 3,
            pretoriano::PRKING => 4,
            pretoriano::PRGUER => 5,
            _ => 0,
        }
    }

    /// `CrearClanPretoriano` (praetorians.bas:96): se porta con la IA pretoriana (fase 5.3).
    pub fn crear_clan_pretoriano(&mut self, x: i16) {
        tracing::warn!("CrearClanPretoriano({x}): IA pretoriana no portada todavía");
    }

    /// `MuereNpc` (MODULO_NPCs.bas:65). `On Error GoTo Errhandler` ⇒ log.
    pub fn muere_npc(&mut self, ni: i16, ui: i16) {
        if let Err(e) = self.muere_npc_inner(ni, ui) {
            tracing::error!("Error en MuereNpc - Error: {} - Desc: {e}", e.number());
        }
    }

    fn muere_npc_inner(&mut self, ni: i16, ui: i16) -> VbResult<()> {
        let mut mi_npc: Npc = self.npc(ni as i32)?.clone();
        let mapa_pret = self.data.server_ini.mapa_pretoriano;
        let ep = self.es_pretoriano(ni);
        if ep == 4 {
            if mi_npc.pos.map == mapa_pret {
                for i in 8..=90 {
                    for j in 8..=90 {
                        let npci = self.tile(mi_npc.pos.map, i, j)?.npc_index;
                        if npci > 0 && self.es_pretoriano(npci) > 0 {
                            self.npcs[npci as usize].invent.armour_eqp_slot =
                                if mi_npc.pos.x > 50 { 1 } else { 5 };
                        }
                    }
                }
                self.crear_clan_pretoriano(mi_npc.pos.x);
            }
        } else if ep > 0 && mi_npc.pos.map == mapa_pret {
            self.npcs[ni as usize].invent.armour_eqp_slot = 0;
            self.pretorianos_vivos -= 1;
        }
        // D-282: orco de la horda de una invasión.
        self.invasion_npc_muerto(ni, ui);
        // D-430: si mataron una invocación o un familiar, su dueño espera para invocar.
        self.invocacion_muerta(ni);
        // D-350: un familiar queda incapacitado.
        self.familiar_npc_muerto(ni);
        // D-281: facción del guardia antes de sacarlo del mapa.
        let faccion_guardia = if mi_npc.maestro_user == 0 {
            self.faccion_guardia(ni)
        } else {
            None
        };
        self.quitar_npc(ni);
        if ui > 0 {
            if mi_npc.flags.snd3 > 0 {
                self.play_wave(SendTarget::ToPCArea, ui, mi_npc.flags.snd3 as i32, mi_npc.pos.x, mi_npc.pos.y);
            }
            {
                let f = &mut self.users[ui as usize].flags;
                f.target_npc = 0;
                f.target_npc_tipo = npc_type::COMUN as _;
            }
            if self.users[ui as usize].nro_mascotas > 0 {
                for t in 0..MAXMASCOTAS as usize {
                    let m = self.users[ui as usize].mascotas_index[t];
                    if m > 0 && self.npc(m as i32)?.target_npc == ni as i32 {
                        self.follow_amo(m);
                    }
                }
            }
            if mi_npc.flags.exp_count > 0 {
                let criatura = self.nivel_que_cuenta(&mi_npc);
                if self.users[ui as usize].party_index > 0 {
                    let p = mi_npc.pos;
                    self.obtener_exito(ui, mi_npc.flags.exp_count, p.map, p.x, p.y, Origen::Criatura(criatura))?;
                } else {
                    let tope_exp = self.max_exp();
                    let expa = self.exp_por_desnivel(ui, criatura, mi_npc.flags.exp_count)?;
                    let (expa, manual) = self.con_manual(ui, expa);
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
                mi_npc.flags.exp_count = 0;
            }
            self.write_console_msg(2, ui, "¡Has matado a la criatura!", font::FIGHT);
            {
                let st = &mut self.users[ui as usize].stats;
                if st.npcs_muertos < 32000 {
                    st.npcs_muertos += 1;
                }
            }
            // D-192: cuenta para las misiones aceptadas.
            self.quest_al_matar(ui, mi_npc.numero);
            self.tutorial_hizo(ui, crate::tutorial::Hizo::Mato(mi_npc.numero));
            // EraCriminal = esRene(...) y nada lo cambia en el medio: sin RefreshCharStatus.
            self.check_user_level(ui);
        }
        if mi_npc.maestro_user == 0 {
            self.npc_tirar_oro(&mi_npc, ui)?;
            self.npc_tirar_items(&mi_npc, ui);
            self.npc_drop_global(&mi_npc, ui);
            self.npc_cofre(&mi_npc, ui)?;
            self.cofre_fragmentos_de_jefe(&mi_npc, ui);
            let luego = self.jefe_reaparece_luego(&mi_npc) || mi_npc.flags.respawn == 0
                && self.guardia_muerto_reaparece_luego(
                    faccion_guardia,
                    mi_npc.numero,
                    mi_npc.pos.map,
                    mi_npc.orig,
                    ui,
                );
            if !luego {
                self.respawn_npc(&mi_npc)?;
            }
        }
        Ok(())
    }

    /// `NPCTirarOro` (MODULO_NPCs.bas:691).
    fn npc_tirar_oro(&mut self, mi_npc: &Npc, ui: i16) -> VbResult<()> {
        // D-524: el de un jefe se reparte.
        if self.repartir_oro_de_jefe(mi_npc, ui)? {
            return Ok(());
        }
        if self.oro_al_bolsillo(mi_npc, ui)? {
            return Ok(());
        }
        let base = mi_npc.give_gld;
        // 100.001 en el VB6; con menos oro por criatura (D-506) baja en la misma proporción.
        let directo = ao_data::server_ini::oro_directo(self.multiplicador_oro());
        let g = self.colgante_oro(ui, base); // D-551
        if base > 0 && (base as f64) < directo {
            let mut aux = g;
            while aux > MAX_INVENTORY_OBJS as i32 {
                let o = Obj {
                    amount: MAX_INVENTORY_OBJS,
                    obj_index: I_ORO,
                };
                self.tirar_item_al_piso(mi_npc.pos, o, true);
                aux -= MAX_INVENTORY_OBJS as i32;
            }
            if aux > 0 {
                let o = Obj {
                    amount: aux as i16,
                    obj_index: I_ORO,
                };
                self.tirar_item_al_piso(mi_npc.pos, o, true);
            }
        } else if base as f64 > directo {
            if ui <= 0 && self.opts.oro_npc_sin_usuario_al_piso {
                // D-085: sin usuario (NPC muerto por otro NPC, un hechizo de área, etc.) el VB6
                // suma el oro a `UserList(0)` (MODULO_NPCs.bas:709-710) ⇒ error 9 y no tira
                // los objetos ni hace respawn. Se tira al piso en pilas de 10.000, como el
                // caso de menos de 100.001.
                let mut aux = g;
                while aux > 0 {
                    let cant = aux.min(MAX_INVENTORY_OBJS as i32);
                    let o = Obj {
                        amount: cant as i16,
                        obj_index: I_ORO,
                    };
                    self.tirar_item_al_piso(mi_npc.pos, o, true);
                    aux -= cant;
                }
                return Ok(());
            }
            if ui <= 0 {
                return Err(VbError::SubscriptOutOfRange);
            }
            let st = &mut self.users[ui as usize].stats;
            st.gld = st.gld.checked_add(g).ok_or(VbError::Overflow)?;
            if self.opts.aviso_oro {
                self.aviso_dorado(2, ui, &format!("¡Ganaste {} monedas de oro!", crate::mercado_web::miles(g as i64)));
            }
        }
        Ok(())
    }

    /// D-622: el oro no cae al piso: va al bolsillo del que la mató, o en partes iguales a los de su grupo que cobran la
    /// experiencia. La que no mató un jugador no deja nada. `false`: rige el VB6.
    fn oro_al_bolsillo(&mut self, mi_npc: &Npc, ui: i16) -> VbResult<bool> {
        if !self.opts.oro_al_bolsillo {
            return Ok(false);
        }
        if ui <= 0 || mi_npc.give_gld <= 0 {
            return Ok(true);
        }
        let cobran = self.los_que_cobran(mi_npc, ui);
        self.repartir_oro(&cobran, mi_npc.give_gld, "")?;
        Ok(true)
    }

    /// Partes iguales de `oro` para cada uno, con el aviso en el chat. `de`: de quién era ("" si no hace falta decirlo).
    pub(crate) fn repartir_oro(&mut self, cobran: &[i16], oro: i32, de: &str) -> VbResult<()> {
        let parte = (oro / cobran.len().max(1) as i32).max(1);
        let entre = if cobran.len() > 1 { format!(", tu parte entre {}", cobran.len()) } else { String::new() };
        for &u in cobran {
            let parte = self.colgante_oro(u, parte); // D-551
            let st = &mut self.users[u as usize].stats;
            st.gld = st.gld.saturating_add(parte);
            let texto = format!("¡Ganaste {} monedas de oro{de}{entre}!", crate::mercado_web::miles(parte as i64));
            self.aviso_dorado(2, u, &texto);
            self.write_update_user_stats(u)?;
        }
        Ok(())
    }

    /// `ReSpawnNpc` (MODULO_NPCs.bas:685).
    pub(crate) fn respawn_npc(&mut self, mi_npc: &Npc) -> VbResult<()> {
        if mi_npc.flags.respawn == 0 {
            self.crear_npc(mi_npc.numero, mi_npc.pos.map, mi_npc.orig)?;
        }
        Ok(())
    }

    /// `NpcEnvenenarUser` (MODULO_NPCs.bas:601).
    pub fn npc_envenenar_user(&mut self, ui: i16, veneno: u8) {
        if self.rng.random_number(1, 100) < 30 {
            let f = &mut self.users[ui as usize].flags;
            f.envenenado = f.envenenado.max(crate::hechizos::intensidad_veneno(veneno));
            self.write_console_msg(1, ui, "¡¡La criatura te ha envenenado!!", font::FIGHT);
        }
    }

    /// `ActStats` (Modulo_UsUaRiOs.bas:38).
    pub fn act_stats(&mut self, victim: i16, attacker: i16) {
        if self.en_battle() {
            return self.battle_mato(victim, attacker); // D-487
        }
        // D-523: además de la del VB6, unos minutos de caza por un rival de verdad.
        let da_exp = self.users[victim as usize].stats.elv as i32 * 2 + self.exp_por_matar_rival(victim, attacker);
        {
            let tope_exp = self.max_exp();
            let st = &mut self.users[attacker as usize].stats;
            st.exp += da_exp as f64;
            if st.exp > tope_exp {
                st.exp = tope_exp;
            }
        }
        let vn = self.users[victim as usize].name.clone();
        let an = self.users[attacker as usize].name.clone();
        self.write_console_msg(2, attacker, &format!("Has matado a {vn}!"), font::FIGHT);
        self.write_console_msg(
            2,
            attacker,
            &format!("Has ganado {da_exp} puntos de experiencia."),
            font::FIGHT,
        );
        self.write_console_msg(2, victim, &format!("¡{an} te ha matado!"), font::FIGHT);
        // El bloque de TriggerZonaPelea compara criminal() consigo mismo: no hace nada.
        self.flush_buffer(victim);
        tracing::info!(target: "asesinatos", "{an} asesino a {vn}");
        // D-267: recompensa del Cazarecompensas.
        self.cobrar_recompensa(victim, attacker);
    }

    /// `ContarMuerte` (Modulo_UsUaRiOs.bas:1291). Los contadores son `Integer` y la sub no
    /// tiene `On Error`: pasar de 32767 da error 6, que sube al llamador y corta la muerte
    /// (AUDITORIA-1 A1-01).
    pub fn contar_muerte(&mut self, muerto: i16, atacante: i16) -> VbResult<()> {
        let alineacion = self.opts.alineacion;
        if alineacion {
            // D-094 #2, como V0.9 (V09/Modulo_UsUaRiOs.bas:1480-1492): no cuenta matar a
            // alguien más de 10 niveles menor ni a un desnudo.
            let (ea, em) = (
                self.users[atacante as usize].stats.elv as i32,
                self.users[muerto as usize].stats.elv as i32,
            );
            if ea > em + crate::alineacion::DIFERENCIA_NIVEL_MUERTE {
                self.write_console_msg(
                    1,
                    atacante,
                    "Tu víctima era demasiado débil: su muerte no cuenta para tu facción.",
                    font::INFO,
                );
                return Ok(());
            }
        }
        if self.es_newbie(muerto) {
            return Ok(());
        }
        if alineacion && self.users[muerto as usize].flags.desnudo == 1 {
            return Ok(());
        }
        if self.trigger_zona_pelea(muerto, atacante) == trigger6::PERMITE {
            return Ok(());
        }
        let m = self.users[muerto as usize].faccion;
        let f = &mut self.users[atacante as usize].faccion;
        if alineacion {
            // El VB6 nunca suma estos tres (Modulo_UsUaRiOs.bas:1291-1300).
            let mas = |v: &mut i16| -> VbResult<()> {
                *v = v.checked_add(1).ok_or(VbError::Overflow)?;
                Ok(())
            };
            if m.renegado != 0 {
                mas(&mut f.renegados_matados)?;
            }
            if m.ciudadano != 0 {
                mas(&mut f.ciudadanos_matados)?;
            }
            if m.republicano != 0 {
                mas(&mut f.republicanos_matados)?;
            }
        }
        if m.armada_real == 1 {
            f.armada_matados = f.armada_matados.checked_add(1).ok_or(VbError::Overflow)?;
        }
        if m.milicia == 1 {
            f.milicianos_matados = f
                .milicianos_matados
                .checked_add(1)
                .ok_or(VbError::Overflow)?;
        }
        if m.fuerzas_caos == 1 {
            f.caos_matados = f.caos_matados.checked_add(1).ok_or(VbError::Overflow)?;
        }
        self.sumar_merito(muerto, atacante);
        Ok(())
    }

    /// ¿El usuario muere sin tirar el inventario? D-103 (`sin_drop_en_ciudad_propia`): en una
    /// ciudad que lo protege (D-075), como el `MapInfo.Pk = False` de V0.9
    /// (V09/Modulo_UsUaRiOs.bas:1339). D-095 (`arenas_duelo`): en la sala de duelos (el VB6
    /// saca al derrotado de la sala antes de mirar la baldosa y tira todo en la ciudad).
    fn muere_sin_tirar(&self, ui: i16) -> bool {
        let f = &self.users[ui as usize].flags;
        self.en_battle()
            || (self.opts.arenas_duelo && (f.en_duelo == 1 || f.en_death == 1))
            || (self.opts.sin_drop_en_ciudad_propia && self.protegido_en_ciudad(ui))
    }

    /// `UserDie` (Modulo_UsUaRiOs.bas:1101). `On Error GoTo ErrorHandler` ⇒ log.
    pub fn user_die(&mut self, ui: i16) {
        let en_reto = self.rival_en_reto(ui).is_some();
        if let Err(e) = self.user_die_inner(ui) {
            tracing::error!(
                "Error en SUB USERDIE. Error: {} Descripción: {e}",
                e.number()
            );
        }
        if en_reto && self.sociales.reto.is_none() {
            self.guardar_ahora(ui); // D-645: perdió la apuesta y el que ganó ya se guardó.
        }
    }

    fn user_die_inner(&mut self, ui: i16) -> VbResult<()> {
        self.cortar_habilidad(ui); // D-627: las esperas siguen.
        self.fuego_al_morir(ui); // D-649
        let f = &mut self.users[ui as usize].flags;
        (f.resucitando, f.resucitar_completo) = (false, false);
        // La defensa que dieron los hechizos (D-261, D-453) no sigue al revivir.
        (f.def_hechizo, f.def_hechizo_cont, f.rm_hechizo, f.rm_hechizo_cont) = (0, 0, 0, 0);
        self.battle_al_morir(ui)?; // D-486
        // D-145: al morir se pierde la metamorfosis (vuelve el aspecto guardado y después el
        // cuerpo de muerto como siempre).
        if self.users[ui as usize].flags.metamorfosis == 1 {
            self.quitar_metamorfosis(ui);
        }
        // D-103: se mira dónde murió, antes de que el duelo lo saque de la sala.
        let sin_drop = self.muere_sin_tirar(ui);
        if self.opts.arenas_duelo && self.users[ui as usize].flags.en_death == 1 {
            // D-095: en el VB6 el que muere en el deathmatch revive ahí mismo y `EnDeath`
            // no vuelve nunca a 0 (Modulo_UsUaRiOs.bas:1119-1123, con el `Warp` y el
            // `EnDeath = 0` comentados). Ahora queda eliminado: vuelve a donde estaba,
            // vivo y sin perder nada.
            let ap = self.users[ui as usize].aux_pos;
            self.users[ui as usize].flags.en_death = 0;
            self.warp_user_char(ui, ap.map, ap.x, ap.y, true)?;
            let n = self.users[ui as usize].name.clone();
            let sala = self.opts.mapa_death;
            self.send_data(
                SendTarget::ToMap,
                sala,
                &crate::send::console_msg(
                    1,
                    &format!("DeathMatch> {n} fue derrotado."),
                    font::INFO,
                ),
            );
            {
                let st = &mut self.users[ui as usize].stats;
                st.min_hp = st.max_hp;
            }
            self.write_console_msg(
                1,
                ui,
                "Has sido derrotado en el deathmatch y transportado a la ciudad.",
                font::INFO,
            );
            return self.write_update_user_stats(ui);
        }
        if self.users[ui as usize].flags.en_duelo == 1 {
            // D-178: si era un reto, el rival gana y vuelve.
            self.reto_al_morir(ui);
            // D-195: si era una pelea del torneo, el rival pasa de ronda.
            self.torneo_al_morir(ui);
            let ap = self.users[ui as usize].aux_pos;
            self.warp_user_char(ui, ap.map, ap.x, ap.y, true)?;
            let n = self.users[ui as usize].name.clone();
            self.send_data(
                SendTarget::ToAll,
                0,
                &crate::send::console_msg(1, &format!("Duelos> {n} fue derrotado."), font::INFO),
            );
            self.users[ui as usize].flags.en_duelo = 0;
        }
        if self.users[ui as usize].flags.en_death == 1 {
            self.revivir_usuario(ui);
            return Ok(());
        }
        let snd = if self.users[ui as usize].genero == gender::MUJER as i32 {
            sound_index::MUERTE_MUJER
        } else {
            sound_index::MUERTE_HOMBRE
        };
        self.reproducir_sonido(SendTarget::ToPCArea, ui, snd);
        let ci = self.users[ui as usize].ch.char_index;
        self.send_data(
            SendTarget::ToPCArea,
            ui,
            &ServerPacket::RemoveCharDialog { char_index: ci },
        );
        {
            let u = &mut self.users[ui as usize];
            u.stats.min_hp = 0;
            u.stats.min_sta = 0;
            u.flags.atacado_por_user = 0;
            u.flags.envenenado = 0;
            u.flags.muerto = 1;
            u.flags.seguro_resu = true;
        }
        if !self.en_battle() {
            self.write(ui, &ServerPacket::ResuscitationSafeOn);
        }
        let an = self.users[ui as usize].flags.atacado_por_npc;
        if an > 0 {
            self.npc_mut_checked(an as i32)?;
            self.restore_old_movement(an);
        }
        let an = self.users[ui as usize].flags.npc_atacado;
        if an > 0 {
            let name = self.users[ui as usize].name.clone();
            let n = self.npc_mut_checked(an as i32)?;
            if n.flags.attacked_first_by == name {
                n.flags.attacked_first_by.clear();
            }
        }
        {
            let f = &mut self.users[ui as usize].flags;
            f.atacado_por_npc = 0;
            f.npc_atacado = 0;
        }
        if self.users[ui as usize].flags.paralizado == 1 {
            self.users[ui as usize].flags.paralizado = 0;
            self.write(ui, &ServerPacket::ParalizeOK);
        }
        if self.opts.combate_sincronizado {
            // D-330: el VB6 dejaba `Inmovilizado = 1`: paralizado de nuevo con Paralizar, el
            // resucitado podía girar como si estuviera inmovilizado.
            self.users[ui as usize].flags.inmovilizado = 0;
        }
        if self.users[ui as usize].flags.estupidez == 1 {
            self.users[ui as usize].flags.estupidez = 0;
            self.write(ui, &ServerPacket::DumbNoMore);
        }
        if self.users[ui as usize].flags.descansar {
            self.users[ui as usize].flags.descansar = false;
            self.write(ui, &ServerPacket::RestOK);
        }
        if self.users[ui as usize].flags.meditando {
            self.users[ui as usize].flags.meditando = false;
            self.write(ui, &ServerPacket::MeditateToggle);
        }
        if self.users[ui as usize].flags.invisible == 1 || self.users[ui as usize].flags.oculto == 1
        {
            let u = &mut self.users[ui as usize];
            u.flags.oculto = 0;
            u.flags.invisible = 0;
            u.counters.tiempo_oculto = 0;
            u.counters.invisibilidad = 0;
            let ci = u.ch.char_index;
            self.send_data(
                SendTarget::ToPCArea,
                ui,
                &ServerPacket::SetInvisible {
                    char_index: ci,
                    invisible: false,
                },
            );
        }
        if self.trigger_zona_pelea(ui, ui) != trigger6::PERMITE && !sin_drop {
            if !self.es_newbie(ui) || self.criminal(ui) {
                self.tirar_todo(ui);
            } else {
                self.tirar_todos_los_items_no_newbies(ui)?;
            }
        }
        let inv = self.users[ui as usize].invent.clone();
        if inv.armour_eqp_obj_index > 0 {
            let s = self.users[ui as usize].invent.armour_eqp_slot;
            self.desequipar(ui, s)?;
        }
        if self.users[ui as usize].invent.weapon_eqp_obj_index > 0 {
            let s = self.users[ui as usize].invent.weapon_eqp_slot;
            self.desequipar(ui, s)?;
        }
        if self.users[ui as usize].invent.casco_eqp_obj_index > 0 {
            let s = self.users[ui as usize].invent.casco_eqp_slot;
            self.desequipar(ui, s)?;
        }
        if self.users[ui as usize].invent.anillo_eqp_slot > 0 {
            let s = self.users[ui as usize].invent.anillo_eqp_slot;
            self.desequipar(ui, s)?;
        }
        if self.users[ui as usize].invent.municion_eqp_obj_index > 0 {
            let s = self.users[ui as usize].invent.municion_eqp_slot;
            self.desequipar(ui, s)?;
        }
        if self.users[ui as usize].invent.escudo_eqp_obj_index > 0 {
            let s = self.users[ui as usize].invent.escudo_eqp_slot;
            self.desequipar(ui, s)?;
        }
        let mut atributos = None;
        {
            let u = &mut self.users[ui as usize];
            if u.ch.loops == INFINITE_LOOPS {
                u.ch.fx = 0;
                u.ch.loops = 0;
            }
            if u.flags.tomo_pocion {
                for i in 0..5 {
                    u.stats.user_atributos[i] = u.stats.user_atributos_backup[i];
                }
                (u.flags.tomo_pocion, u.flags.tipo_pocion, u.flags.duracion_efecto) = (false, 0, 0);
                atributos = Some((u.stats.user_atributos[0], u.stats.user_atributos[1]));
            }
            if u.flags.navegando == 0 {
                u.ch.body = I_CUERPO_MUERTO;
                u.ch.head = I_CABEZA_MUERTO;
                u.ch.shield_anim = NINGUN_ESCUDO;
                u.ch.weapon_anim = NINGUN_ARMA;
                u.ch.casco_anim = NINGUN_CASCO;
            } else {
                u.ch.body = barco::FRAGATA_FANTASMAL;
            }
        }
        // D-647: el cliente seguía mostrando la fuerza y la agilidad de la poción.
        if let Some((fuerza, agilidad)) = atributos {
            self.write(ui, &ServerPacket::Fuerza { user_atributos: fuerza });
            self.write(ui, &ServerPacket::Agilidad { user_atributos: agilidad });
        }
        if self.users[ui as usize].flags.montando == 1 {
            self.users[ui as usize].flags.montando = 0;
            self.write(ui, &ServerPacket::EquitateToggle);
        }
        for i in 0..MAXMASCOTAS as usize {
            let m = self.users[ui as usize].mascotas_index[i];
            if m > 0 {
                self.muere_npc(m, 0);
            } else {
                self.users[ui as usize].mascotas_type[i] = 0;
            }
        }
        self.users[ui as usize].nro_mascotas = 0;
        let c = self.users[ui as usize].ch;
        self.change_user_char(
            ui,
            c.body,
            c.head,
            crate::send::to_u8(c.heading),
            NINGUN_ARMA,
            NINGUN_ESCUDO,
            NINGUN_CASCO,
        );
        self.write_update_user_stats(ui)?;
        if self.users[ui as usize].party_index > 0 && !self.en_battle() {
            let u = &self.users[ui as usize];
            let p = u.pos;
            let elv = u.stats.elv as i16;
            // `.Stats.ELV * -10 * mdParty.CantMiembros(UserIndex)` (Integer).
            let e = elv
                .checked_mul(-10)
                .and_then(|v| v.checked_mul(self.cant_miembros(ui).unwrap_or(0)))
                .ok_or(vb6compat::VbError::Overflow)?;
            self.obtener_exito(ui, e as i32, p.map, p.x, p.y, Origen::Otro)?;
        }
        Ok(())
    }

    /// `RevivirUsuario` (Modulo_UsUaRiOs.bas:86).
    pub fn revivir_usuario(&mut self, ui: i16) {
        // D-078: otro clic mientras ya se resucita no reinicia la espera.
        if self.opts.corregir_resucitar && self.users[ui as usize].flags.resucitando {
            return;
        }
        let t = self.get_tick_count();
        let ci = {
            let u = &mut self.users[ui as usize];
            u.flags.resucitando = true;
            // `IntervaloRevive = GetTickCount` (Long): los ticks > 2^31 desbordan (error 6);
            // con la base de 1 h nunca ocurre (D-023).
            u.counters.intervalo_revive = t as i32;
            u.ch.char_index
        };
        self.send_data(
            SendTarget::ToPCArea,
            ui,
            &ServerPacket::CharParticleCreate {
                particle: 22,
                char_index: ci,
            },
        );
    }

    /// `DoResucitar` (Modulo_UsUaRiOs.bas:71).
    pub fn do_resucitar(&mut self, ui: i16) -> VbResult<()> {
        if !self.users[ui as usize].flags.resucitando {
            return Ok(());
        }
        let t = self.tactual();
        // D-510: en el battle a los 5 s ya se reaparece solo; resucitar tiene que ser antes.
        let espera = if self.en_battle() { 1000 } else { 5000 };
        if t.wrapping_sub(self.users[ui as usize].counters.intervalo_revive) < espera {
            return Ok(());
        }
        self.dar_vida(ui)
    }

    /// Cuerpo de barco según facción y status (`DarVida`, `RefreshCharStatus`).
    fn cuerpo_barco(&self, ui: i16, ropaje: i16, es_criminal: bool) -> Option<i16> {
        let f = &self.users[ui as usize].faccion;
        if f.armada_real == 1 {
            Some(barco::FRAGATA_REAL)
        } else if f.fuerzas_caos == 1 {
            Some(barco::FRAGATA_CAOS)
        } else if es_criminal {
            match ropaje {
                barco::BARCA => Some(barco::BARCA_PK),
                barco::GALERA => Some(barco::GALERA_PK),
                barco::GALEON => Some(barco::GALEON_PK),
                _ => None,
            }
        } else {
            match ropaje {
                barco::BARCA => Some(barco::BARCA_CIUDA),
                barco::GALERA => Some(barco::GALERA_CIUDA),
                barco::GALEON => Some(barco::GALEON_CIUDA),
                _ => None,
            }
        }
    }

    /// `DarVida` (Modulo_UsUaRiOs.bas:92).
    pub fn dar_vida(&mut self, ui: i16) -> VbResult<()> {
        {
            let u = &mut self.users[ui as usize];
            u.flags.muerto = 0;
            u.stats.min_hp = u.stats.user_atributos[(attr::CONSTITUCION - 1) as usize] as i16;
            u.flags.resucitando = false;
            if std::mem::take(&mut u.flags.resucitar_completo) {
                u.stats.min_hp = u.stats.max_hp;
            }
            u.flags.esta_empo = 0;
            u.empo_cont = 0;
            (u.flags.envenenado, u.counters.veneno, u.counters.veneno_fuerte) = (0, 0, 0); // D-646
            if u.stats.min_hp > u.stats.max_hp {
                u.stats.min_hp = u.stats.max_hp;
            }
        }
        if self.users[ui as usize].flags.navegando == 1 {
            let bi = self.users[ui as usize].invent.barco_obj_index;
            let ropaje = self.obj(bi)?.ropaje;
            let crim = self.criminal(ui);
            let body = self.cuerpo_de_la_barca(bi).or_else(|| self.cuerpo_barco(ui, ropaje, crim));
            let u = &mut self.users[ui as usize];
            u.ch.head = 0;
            if let Some(b) = body {
                u.ch.body = b;
            }
            u.ch.shield_anim = NINGUN_ESCUDO;
            u.ch.weapon_anim = NINGUN_ARMA;
            u.ch.casco_anim = NINGUN_CASCO;
        } else {
            self.dar_cuerpo_desnudo(ui);
            let u = &mut self.users[ui as usize];
            u.ch.head = u.orig_char.head;
        }
        self.vestir_ranuras(ui)?;
        self.aspecto_del_equipo(ui)?;
        self.refresh_user_char(ui);
        self.write_update_user_stats(ui)
    }

    /// `RefreshCharStatus` (Modulo_UsUaRiOs.bas:201). Sin `On Error`.
    pub fn refresh_char_status(&mut self, ui: i16) -> VbResult<()> {
        let mut klan = String::new();
        // D-516: en el battle, el título.
        let etiqueta = self.etiqueta(ui);
        if self.users[ui as usize].guild_index > 0 || !etiqueta.is_empty() {
            klan = format!(" <{etiqueta}>");
        }
        let es_criminal = self.criminal(ui);
        let (show, name, ci) = {
            let u = &self.users[ui as usize];
            (u.show_name, u.name.clone(), u.ch.char_index)
        };
        let tag = if show {
            format!("{name}{klan}")
        } else {
            String::new()
        };
        self.send_data(
            SendTarget::ToPCArea,
            ui,
            &ServerPacket::UpdateTagAndStatus {
                char_index: ci,
                is_criminal: es_criminal,
                tag,
            },
        );
        if self.users[ui as usize].flags.navegando != 0 {
            let bs = self.users[ui as usize].invent.barco_slot;
            let oi = self.users[ui as usize].invent.slot(bs as i32)?.obj_index;
            let ropaje = self.obj(oi)?.ropaje;
            if let Some(b) = self.cuerpo_de_la_barca(oi).or_else(|| self.cuerpo_barco(ui, ropaje, es_criminal)) {
                self.users[ui as usize].ch.body = b;
            }
            self.refresh_user_char(ui);
        }
        Ok(())
    }

    /// `VolverCriminal` (Modulo_UsUaRiOs.bas:1612).
    pub fn volver_criminal(&mut self, ui: i16) -> VbResult<()> {
        let p = self.users[ui as usize].pos;
        if self.tile(p.map, p.x, p.y)?.trigger == ao_data::consts::trigger::ZONAPELEA as i32 {
            return Ok(());
        }
        let u = &self.users[ui as usize];
        if u.flags.privilegios & (player_type::USER | player_type::CONSEJERO) != 0
            && u.faccion.armada_real == 1
        {
            self.expulsar_faccion_real(ui, true)?;
            self.castigar_expulsion(ui);
        }
        self.refresh_char_status(ui)
    }

    /// `VolverCiudadano` (Modulo_UsUaRiOs.bas:1629).
    pub fn volver_ciudadano(&mut self, ui: i16) -> VbResult<()> {
        self.refresh_char_status(ui)
    }

    /// `EsMascotaCiudadano` (Modulo_UsUaRiOs.bas:952).
    fn es_mascota_ciudadano(&mut self, ni: i16, ui: i16) -> bool {
        let m = self.npcs[ni as usize].maestro_user;
        if m > 0 {
            let r = !self.criminal(m);
            if r {
                let n = self.users[ui as usize].name.clone();
                self.write_console_msg(
                    1,
                    m,
                    &format!("¡¡{n} esta atacando tu mascota!!"),
                    font::INFO,
                );
            }
            return r;
        }
        false
    }

    /// `NPCAtacado` (Modulo_UsUaRiOs.bas:962).
    pub fn npc_atacado(&mut self, ni: i16, ui: i16) -> VbResult<()> {
        self.marcar_combate(ui);
        self.npc_mut_checked(ni as i32)?.flags.attacked_by = ui;
        self.anotar_agresor(ni, ui); // D-621
        self.avisar_manada(ni, ui); // D-537
        let last = self.users[ui as usize].flags.npc_atacado;
        self.users[ui as usize].flags.npc_atacado = ni;
        let name = self.users[ui as usize].name.clone();
        let first = self.npcs[ni as usize].flags.attacked_first_by.clone();
        if first.is_empty() {
            if last != 0 {
                let l = self.npc_mut_checked(last as i32)?;
                if l.flags.attacked_first_by == name {
                    l.flags.attacked_first_by.clear();
                }
            }
            self.npcs[ni as usize].flags.attacked_first_by = name;
        } else if first != name && last != 0 {
            let l = self.npc_mut_checked(last as i32)?;
            if l.flags.attacked_first_by == name {
                l.flags.attacked_first_by.clear();
            }
        }
        let maestro = self.npcs[ni as usize].maestro_user;
        if maestro > 0 && maestro != ui {
            self.all_mascotas_atacan_user(ui, maestro);
        }
        if self.es_mascota_ciudadano(ni, ui) {
            self.volver_criminal(ui)?;
            let n = &mut self.npcs[ni as usize];
            n.movement = tipo_ai::NPC_DEFENSA;
            n.hostile = 1;
        } else {
            let era_criminal = self.criminal(ui);
            let (alin, ntype) = {
                let n = &self.npcs[ni as usize];
                (n.stats.alineacion, n.npc_type)
            };
            // D-094: con alineación sólo cuenta el guardia (el VB6 expulsa de la Armada por
            // pegarle a cualquier criatura sin `Alineacion` en NPCs.dat).
            let suelta = maestro <= 0 && !self.opts.alineacion;
            if alin == 0 && (ntype == npc_type::GUARDIA_REAL as i32 || suelta) {
                self.volver_criminal(ui)?;
            }
            if maestro != ui {
                let n = &mut self.npcs[ni as usize];
                n.movement = tipo_ai::NPC_DEFENSA;
                n.hostile = 1;
            }
            if era_criminal && !self.criminal(ui) {
                self.volver_ciudadano(ui)?;
            }
        }
        Ok(())
    }

    fn expulsar_comun(
        &mut self,
        ui: i16,
        msg: &str,
        es_item_faccion: fn(&ao_data::objs::ObjData) -> bool,
    ) -> VbResult<()> {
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
        self.write_console_msg(1, ui, msg, font::FIGHT);
        let armour = self.users[ui as usize].invent.armour_eqp_obj_index;
        if armour != 0 && es_item_faccion(self.obj(armour)?) {
            let s = self.users[ui as usize].invent.armour_eqp_slot;
            self.desequipar(ui, s)?;
        }
        let escudo = self.users[ui as usize].invent.escudo_eqp_obj_index;
        if escudo != 0 && es_item_faccion(self.obj(escudo)?) {
            // D-647: por su lugar. El VB6 pasaba el número del objeto (R-028): con los escudos de rango, que pasan de 255, daba
            // error 6 a mitad de la expulsión.
            let s = self.users[ui as usize].invent.escudo_eqp_slot;
            self.desequipar(ui, s)?;
        }
        self.quitar_items_faccionarios(ui)?;
        self.avisar_insignia(ui);
        if self.users[ui as usize].flags.navegando != 0 {
            self.refresh_char_status(ui)?;
        }
        Ok(())
    }

    /// `ExpulsarFaccionReal` (ModFacciones.bas:388).
    pub fn expulsar_faccion_real(&mut self, ui: i16, expulsado: bool) -> VbResult<()> {
        self.terminar_carrera(ui);
        {
            let f = &mut self.users[ui as usize].faccion;
            f.armada_real = 0;
            f.ciudadano = 1;
            f.rango = 0;
        }
        let msg = if expulsado {
            "¡Has sido expulsado de las tropas reales!."
        } else {
            "Te has retirado de las tropas reales."
        };
        self.expulsar_comun(ui, msg, |o| o.real == 1)
    }

    /// `ExpulsarFaccionCaos` (ModFacciones.bas:416).
    pub fn expulsar_faccion_caos(&mut self, ui: i16, expulsar: bool) -> VbResult<()> {
        self.terminar_carrera(ui);
        {
            let f = &mut self.users[ui as usize].faccion;
            f.fuerzas_caos = 0;
            f.renegado = 1;
            f.rango = 0;
        }
        let msg = if expulsar {
            "¡Has sido expulsado de las fuerza del caos!."
        } else {
            "¡Te has retirado de las fuerza del caos!."
        };
        self.expulsar_comun(ui, msg, |o| o.caos == 1)
    }

    /// `ExpulsarFaccionMilicia` (ModFacciones.bas:443).
    pub fn expulsar_faccion_milicia(&mut self, ui: i16, expulsar: bool) -> VbResult<()> {
        self.terminar_carrera(ui);
        {
            let f = &mut self.users[ui as usize].faccion;
            f.milicia = 0;
            f.republicano = 1;
            f.rango = 0;
        }
        let msg = if expulsar {
            "¡Has sido expulsado de las tropas republicanas."
        } else {
            "¡Te has retirado de las tropas republicanas.!."
        };
        self.expulsar_comun(ui, msg, |o| o.milicia == 1)
    }

    /// `QuitarItemsFaccionarios` (ModFacciones.bas:596).
    pub fn quitar_items_faccionarios(&mut self, ui: i16) -> VbResult<()> {
        for i in self.users[ui as usize].invent.slots_activos() {
            let o = self.users[ui as usize].invent.object[(i - 1) as usize];
            if o.obj_index != 0 {
                let d = self.obj(o.obj_index)?;
                if d.caos == 1 || d.real == 1 || d.milicia == 1 {
                    self.quitar_user_inv_item(ui, i, o.amount)?;
                    self.update_user_inv(false, ui, i)?;
                }
            }
        }
        Ok(())
    }
}

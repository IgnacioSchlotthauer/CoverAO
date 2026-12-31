//! La base del battle (D-485): siempre se entra ahí, vivo y entero.

use crate::inv::{distancia, Obj};
use crate::send::font;
use crate::user::Inventario;
use crate::world::World;
use ao_data::battle::TipoNpcBattle;
use ao_data::maps::WorldPos;
use vb6compat::VbResult;

/// Lo que el jugador lleva puesto, y también lo que tiene en las ranuras de equipo aunque se lo
/// hayan sacado (desarmado).
pub(super) fn equipo_elegido(inv: &Inventario) -> Vec<i16> {
    (1..=inv.object.len() as u8)
        .map(|s| (s, inv.object[s as usize - 1]))
        .filter(|(s, o)| o.obj_index > 0 && (o.equipped == 1 || Inventario::es_ranura(*s)))
        .map(|(_, o)| o.obj_index)
        .collect()
}

impl World {
    /// Dónde se aparece en la base.
    pub(crate) fn battle_pos_base(&self) -> Option<WorldPos> {
        let d = &self.battle.as_ref()?.datos;
        Some(WorldPos { map: d.base_mapa, x: d.base_x, y: d.base_y })
    }

    /// Con el charfile recién cargado y antes de aparecer: en la base, vivo, sin estados
    /// heredados de la última pelea y con los números y los hechizos de su clase. El nombre va
    /// aparte porque el usuario todavía no lo tiene puesto.
    pub(crate) fn battle_al_cargar(&mut self, ui: i16, nombre: &str) -> VbResult<()> {
        let Some(base) = self.battle_pos_base() else { return Ok(()) };
        self.battle_leer_personaje(nombre);
        let muerto = self.users[ui as usize].flags.muerto == 1;
        {
            let u = &mut self.users[ui as usize];
            // Preso por un GM: sigue donde estaba hasta cumplir la pena.
            if u.counters.pena <= 0 {
                u.pos = base;
            }
            let f = &mut u.flags;
            (f.muerto, f.escondido, f.envenenado, f.paralizado, f.inmovilizado) = (0, 0, 0, 0, 0);
            (f.hambre, f.sed, f.navegando, f.montando) = (0, 0, 0, 0);
        }
        if muerto {
            self.dar_cuerpo_desnudo(ui);
            let u = &mut self.users[ui as usize];
            u.ch.head = u.orig_char.head;
        }
        // Lo que quedó sin poner en las ranuras de equipo: salió de fantasma y se reinició el
        // servidor, o lo desarmaron justo antes de salir.
        let elegido = equipo_elegido(&self.users[ui as usize].invent);
        if let Some(b) = &mut self.battle {
            let j = b.jugador(nombre);
            if j.por_equipar.is_empty() {
                j.por_equipar = elegido;
            }
        }
        let cambio = self.battle_revisar_atributos(ui)?;
        if let Some(b) = &mut self.battle {
            b.jugador(nombre).atributos_nuevos = cambio;
        }
        self.battle_poner_numeros(ui)?;
        self.battle_poner_hechizos(ui);
        Ok(())
    }

    /// Ya adentro: se le pone lo que tenía puesto (o el kit), se le reponen las pociones y se le
    /// cuenta dónde está.
    pub(crate) fn battle_al_entrar(&mut self, ui: i16) -> VbResult<()> {
        if !self.en_battle() {
            return Ok(());
        }
        if let Some(j) = self.battle_jugador(ui) {
            j.otros = -1;
        }
        self.battle_equipar_guardado(ui);
        self.battle_reponer(ui);
        self.battle_actualizar_ficha(ui);
        self.write_console_msg(
            1,
            ui,
            "Estás en la base del Battle. Hablá con el Guía de Batalla (doble clic) para entrar al Coliseo o, si recién empezás, con el Guía de Novatos. Para arenas y equipos, con el Maestro de Arenas.",
            font::GUILD,
        );
        if self.battle_jugador(ui).is_some_and(|j| j.congelado) {
            self.write_console_msg(1, ui, super::gm::MSG_CONGELADO, font::GUILD);
        }
        if self.battle_jugador(ui).is_some_and(|j| std::mem::take(&mut j.atributos_nuevos)) {
            let m = "Ahora los atributos se reparten como quieras. Te pusimos los recomendados para tu clase: cambialos gratis en la base, desde Menú, Estadísticas, Cambiar atributos.";
            self.write_console_msg(1, ui, m, font::GUILD);
        }
        self.battle_cobrar_lo_que_le_deben(ui);
        self.battle_mandar_barra(ui);
        self.battle_mandar_evento(ui);
        self.battle_mandar_torneo(ui, false);
        self.battle_clan_al_entrar(ui);
        self.write_update_user_stats(ui)
    }

    /// Doble clic en un NPC de la base. `true` si ya se atendió; el intendente, el banquero y
    /// el sacerdote siguen con lo de siempre.
    pub(crate) fn battle_accion_npc(&mut self, ui: i16, ni: i16) -> VbResult<bool> {
        let n = self.npc(ni as i32)?;
        let (numero, npos) = (n.numero, n.pos);
        let Some(tipo) = self.battle.as_ref().and_then(|b| b.datos.tipo_npc(numero)) else {
            return Ok(false);
        };
        if tipo == TipoNpcBattle::Intendente {
            return Ok(false);
        }
        let u = &self.users[ui as usize];
        if u.flags.muerto == 1 {
            self.write_console_msg(1, ui, "¡¡Estas muerto!!", font::INFO);
        } else if distancia(npos, u.pos) > 3 {
            self.write_console_msg(1, ui, "Estás demasiado lejos.", font::INFO);
        } else if tipo == TipoNpcBattle::Guia {
            self.battle_entrar_arena(ui, false)?;
        } else if tipo == TipoNpcBattle::GuiaNovatos {
            self.battle_entrar_arena(ui, true)?;
        } else if tipo == TipoNpcBattle::MaestroArenas {
            self.battle_comando_cola(ui, "");
        } else if tipo == TipoNpcBattle::Heraldo {
            self.battle_comando_titulos(ui, "");
        } else if tipo == TipoNpcBattle::Cronista {
            self.battle_ranking(ui, "");
        } else if self.battle_reponer(ui) {
            self.write_console_msg(1, ui, "El boticario te completó las pociones, sin cargo.", font::GUILD);
        } else {
            self.write_console_msg(1, ui, "Ya tenés todas las pociones que podés llevar.", font::INFO);
        }
        Ok(true)
    }

    /// Se pone lo que quedó anotado en `por_equipar`, con las mismas reglas que un doble clic.
    pub(crate) fn battle_equipar_guardado(&mut self, ui: i16) {
        let nombre = self.users[ui as usize].name.clone();
        let Some(b) = &mut self.battle else { return };
        for o in std::mem::take(&mut b.jugador(&nombre).por_equipar) {
            self.battle_equipar(ui, o);
        }
    }

    fn battle_equipar(&mut self, ui: i16, obj: i16) {
        let inv = &self.users[ui as usize].invent;
        let en = |s: &u8| inv.object[*s as usize - 1];
        let slots = inv.slots_activos();
        if slots.iter().any(|s| en(s).obj_index == obj && en(s).equipped == 1) {
            return;
        }
        if let Some(s) = slots.into_iter().find(|s| en(s).obj_index == obj) {
            self.equipar_con_ranuras(ui, s);
        }
    }

    /// Completa gratis pociones y flechas hasta el tope de `[POCIONES]`: azules sólo a quien
    /// tiene maná y flechas a quien lleva un arma que las usa. Devuelve si faltaba algo.
    pub(crate) fn battle_reponer(&mut self, ui: i16) -> bool {
        let Some(b) = &self.battle else { return false };
        let datos = b.datos.clone();
        let con_mana = self.users[ui as usize].stats.max_man > 0;
        let slots = self.users[ui as usize].invent.slots_activos();
        let mut lista: Vec<(i16, i16)> =
            datos.pociones.iter().copied().filter(|p| con_mana || p.0 != crate::battle::POCION_AZUL).collect();
        let usa_flechas = slots.iter().any(|s| {
            let o = self.users[ui as usize].invent.object[*s as usize - 1].obj_index;
            o > 0 && self.obj(o).is_ok_and(|d| d.proyectil != 0 && d.municion != 0)
        });
        if let Some(f) = datos.flecha.filter(|_| usa_flechas) {
            lista.push(f);
        }
        let mut repuso = false;
        for (obj, tope) in lista {
            let tiene: i32 = slots
                .iter()
                .map(|s| self.users[ui as usize].invent.object[*s as usize - 1])
                .filter(|o| o.obj_index == obj)
                .map(|o| o.amount as i32)
                .sum();
            let falta = tope as i32 - tiene;
            if falta > 0 && self.meter_item_en_inventario(ui, Obj { obj_index: obj, amount: falta as i16 }) {
                repuso = true;
            }
        }
        if usa_flechas {
            if let Some((f, _)) = datos.flecha {
                self.battle_equipar(ui, f);
            }
        }
        repuso
    }
}

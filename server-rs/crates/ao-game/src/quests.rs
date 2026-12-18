//! Misiones (REFERENCIA-IMPERIUM #34, D-190..D-193). Ni el VB6 de CoverAO ni V0.9 tienen
//! misiones; la idea es la de IAO Clon (`modQuestIAO.bas`: `AceptarQuest`, `InfoQuest`,
//! `FinalizarQuest`, con los presentadores `NpcType = 13`) con varios objetivos por misión.
//!
//! - Las misiones están en `Dat/Quests.dat` ([`ao_data::quests`]).
//! - Doble clic sobre un presentador (`NpcType = 13`, los gobernadores 150-153 y 170) manda al
//!   cliente nuevo la lista de lo que ofrece ese NPC en ese mapa y de lo que se le entrega
//!   (`PaqueteExtra::Quests`); el cliente contesta con `QUEST ACEPTAR n`, `QUEST ENTREGAR n` o
//!   `QUEST ABANDONAR n` (`PaqueteExtraCliente::Comando`). `/QUEST` (o el botón *Quests* del
//!   menú) muestra el diario.
//! - Matar una criatura cuenta para las misiones aceptadas que la piden; hablar (doble clic)
//!   con el NPC de un objetivo `Hablar` lo cumple; los objetos de `Traer` se cuentan en el
//!   inventario al cobrar y se los queda el NPC.
//! - El avance se guarda en el charfile, sección `[QUESTS]` (`Activas`, `ActivaN`, `Hechas`).

use crate::inv::distancia;
use crate::send::font;
use crate::sociales::NO_HABILITADO;
use crate::world::World;
use crate::consts::MAX_INVENTORY_OBJS;
use ao_data::quests::{faccion_quest, Quest};
use ao_protocol::extra::{estado_quest, InfoQuest, ObjetivoQuest};
use ao_protocol::{PaqueteExtra, ServerPacket};
use vb6compat::ini::ProfileFile;
use vb6compat::VbResult;

/// Misiones aceptadas a la vez.
pub const MAX_QUESTS_ACTIVAS: usize = 5;
/// Distancia al NPC para aceptar o cobrar.
pub const DISTANCIA_NPC_QUEST: i32 = 4;
/// `NpcType` de los presentadores de misiones (tabla de Imperium, Declares.bas:322-335).
pub const NPC_PRESENTADOR_QUEST: i32 = 13;
/// `NpcType` de los objetivos de misión (Beholder Divino, Ent Mágico, Bruja Maligna).
pub const NPC_OBJETIVO_QUEST: i32 = 14;

/// Una misión aceptada con su avance.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QuestActiva {
    pub numero: i16,
    /// Criaturas matadas, en el orden de `Quest::matar`.
    pub muertes: Vec<i16>,
    pub hablo: bool,
}

/// Misiones de un personaje (se guardan en `[QUESTS]` del charfile).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EstadoQuests {
    pub activas: Vec<QuestActiva>,
    /// Misiones cobradas (las no repetibles no se vuelven a ofrecer).
    pub hechas: Vec<i16>,
    /// Se leyeron del charfile al entrar: sólo entonces se escriben al guardar (así un
    /// guardado de un slot sin cargar no borra las misiones del archivo).
    pub cargadas: bool,
}

impl EstadoQuests {
    /// `ActivaN=numero;m1,m2;hablo` y `Hechas=1,2,5`.
    pub fn leer(f: &ProfileFile) -> EstadoQuests {
        let mut e = EstadoQuests::default();
        let n: usize = f.get("QUESTS", "Activas").trim().parse().unwrap_or(0);
        for i in 1..=n.min(MAX_QUESTS_ACTIVAS) {
            let v = f.get("QUESTS", &format!("Activa{i}"));
            let mut partes = v.split(';');
            let Some(numero) = partes.next().and_then(|x| x.trim().parse::<i16>().ok()).filter(|&x| x > 0) else {
                continue;
            };
            let muertes = partes
                .next()
                .unwrap_or("")
                .split(',')
                .filter(|x| !x.trim().is_empty())
                .map(|x| x.trim().parse::<i16>().unwrap_or(0).max(0))
                .collect();
            let hablo = partes.next().map(|x| x.trim() == "1").unwrap_or(false);
            if !e.activas.iter().any(|a| a.numero == numero) {
                e.activas.push(QuestActiva { numero, muertes, hablo });
            }
        }
        e.hechas = f
            .get("QUESTS", "Hechas")
            .split(',')
            .filter_map(|x| x.trim().parse::<i16>().ok())
            .filter(|&x| x > 0)
            .collect();
        e.hechas.sort_unstable();
        e.hechas.dedup();
        e
    }

    /// Escribe la sección `[QUESTS]` (borra las `ActivaN` que sobran).
    pub fn escribir(&self, f: &mut ProfileFile) {
        let viejas: usize = f.get("QUESTS", "Activas").trim().parse().unwrap_or(0);
        f.set("QUESTS", "Activas", Some(&self.activas.len().to_string()));
        for (i, a) in self.activas.iter().enumerate() {
            let m: Vec<String> = a.muertes.iter().map(|x| x.to_string()).collect();
            let v = format!("{};{};{}", a.numero, m.join(","), if a.hablo { 1 } else { 0 });
            f.set("QUESTS", &format!("Activa{}", i + 1), Some(&v));
        }
        for i in self.activas.len() + 1..=viejas.max(MAX_QUESTS_ACTIVAS) {
            f.set("QUESTS", &format!("Activa{i}"), None);
        }
        let h: Vec<String> = self.hechas.iter().map(|x| x.to_string()).collect();
        f.set("QUESTS", "Hechas", Some(&h.join(",")));
    }

    pub fn activa(&self, numero: i16) -> Option<&QuestActiva> {
        self.activas.iter().find(|a| a.numero == numero)
    }
}

/// Texto de la facción que pide una misión.
fn nombre_faccion(f: u8) -> &'static str {
    match f {
        faccion_quest::IMPERIO => "ciudadanos del Imperio",
        faccion_quest::REPUBLICA => "ciudadanos de la República",
        faccion_quest::CAOS => "renegados y Legión Oscura",
        _ => "",
    }
}

impl World {
    fn cliente_con_quests(&self, ui: i16) -> bool {
        let u = &self.users[ui as usize];
        u.cliente_nuevo
            && u.cliente_nuevo_version >= PaqueteExtra::Quests { npc: String::new(), abrir: false, quests: vec![] }.version_minima()
    }

    /// Nombre de un NPC por número (`NPCs.dat`).
    pub fn nombre_npc_numero(&self, numero: i16) -> String {
        self.data
            .npcs_dat
            .as_ref()
            .map(|r| r.get_value(&format!("NPC{numero}"), "Name").trim().to_string())
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| format!("NPC {numero}"))
    }

    fn nombre_obj_quest(&self, oi: i16) -> String {
        self.obj(oi).map(|o| o.name.clone()).unwrap_or_else(|_| format!("objeto {oi}"))
    }

    fn cant_en_inventario(&self, ui: i16, oi: i16) -> i32 {
        let inv = &self.users[ui as usize].invent;
        inv.slots_activos().into_iter().map(|s| inv.object[s as usize - 1]).filter(|o| o.obj_index == oi).map(|o| o.amount as i32).sum()
    }

    /// ¿Es de la facción que pide la misión?
    fn cumple_faccion(&self, ui: i16, f: u8) -> bool {
        let x = &self.users[ui as usize].faccion;
        match f {
            faccion_quest::IMPERIO => x.ciudadano != 0 || x.armada_real == 1,
            faccion_quest::REPUBLICA => x.republicano != 0 || x.milicia == 1,
            faccion_quest::CAOS => x.renegado != 0 || x.fuerzas_caos == 1,
            _ => true,
        }
    }

    /// Por qué no puede aceptar la misión (o `None`).
    fn rechazo_quest(&self, ui: i16, q: &Quest) -> Option<String> {
        let u = &self.users[ui as usize];
        if u.quests.activa(q.numero).is_some() {
            return Some("Ya la aceptaste.".into());
        }
        if !q.repetible && u.quests.hechas.contains(&q.numero) {
            return Some("Ya la hiciste.".into());
        }
        if u.stats.elv < q.nivel_min {
            return Some(format!("Necesitás nivel {}.", q.nivel_min));
        }
        if q.nivel_max > 0 && u.stats.elv > q.nivel_max {
            return Some(format!("Es para personajes de nivel {} o menos.", q.nivel_max));
        }
        if !self.cumple_faccion(ui, q.faccion) {
            return Some(format!("Sólo para {}.", nombre_faccion(q.faccion)));
        }
        if q.requiere > 0 && !u.quests.hechas.contains(&q.requiere) {
            let n = self.data.quests.get(q.requiere).map(|r| r.nombre.clone()).unwrap_or_else(|| format!("la misión {}", q.requiere));
            return Some(format!("Primero tenés que terminar «{n}»."));
        }
        None
    }

    /// Requisitos en texto ("Nivel 3 a 20 · ciudadanos del Imperio").
    fn texto_requisitos(&self, q: &Quest) -> String {
        let mut r = Vec::new();
        match (q.nivel_min, q.nivel_max) {
            (0 | 1, 0) => {}
            (a, 0) => r.push(format!("Nivel {a} o más")),
            (0 | 1, b) => r.push(format!("Hasta nivel {b}")),
            (a, b) => r.push(format!("Nivel {a} a {b}")),
        }
        if q.faccion != faccion_quest::CUALQUIERA {
            r.push(format!("Sólo {}", nombre_faccion(q.faccion)));
        }
        if q.requiere > 0 {
            if let Some(p) = self.data.quests.get(q.requiere) {
                r.push(format!("Antes: «{}»", p.nombre));
            }
        }
        if q.repetible {
            r.push("Se puede repetir".into());
        }
        if r.is_empty() {
            "Ninguno".into()
        } else {
            r.join(" · ")
        }
    }

    /// Recompensa en texto.
    pub fn texto_premio(&self, q: &Quest) -> String {
        let mut r = Vec::new();
        if q.oro > 0 {
            r.push(format!("{} monedas de oro", q.oro));
        }
        if q.exp > 0 {
            r.push(format!("{} de experiencia", q.exp));
        }
        for &(o, c) in &q.premio_objs {
            r.push(format!("{} x{c}", self.nombre_obj_quest(o)));
        }
        if r.is_empty() {
            "Nada".into()
        } else {
            r.join(", ")
        }
    }

    /// Objetivos con el avance del jugador (`activa` = `None` si no la aceptó).
    fn objetivos(&self, ui: i16, q: &Quest, activa: Option<&QuestActiva>) -> Vec<ObjetivoQuest> {
        let mut v = Vec::new();
        for (i, &(n, c)) in q.matar.iter().enumerate() {
            let hecho = activa.and_then(|a| a.muertes.get(i).copied()).unwrap_or(0).min(c);
            v.push(ObjetivoQuest { texto: format!("Matar: {}", self.nombre_npc_numero(n)), hecho, total: c });
        }
        for &(o, c) in &q.traer {
            let hecho = if activa.is_some() { self.cant_en_inventario(ui, o).min(c as i32) as i16 } else { 0 };
            v.push(ObjetivoQuest { texto: format!("Traer: {}", self.nombre_obj_quest(o)), hecho, total: c });
        }
        if q.hablar > 0 {
            let hecho = activa.map(|a| a.hablo as i16).unwrap_or(0);
            v.push(ObjetivoQuest { texto: format!("Hablar con {}", self.nombre_npc_numero(q.hablar)), hecho, total: 1 });
        }
        v
    }

    /// ¿Cumplió todos los objetivos?
    fn quest_cumplida(&self, ui: i16, q: &Quest) -> bool {
        let Some(a) = self.users[ui as usize].quests.activa(q.numero) else { return false };
        self.objetivos(ui, q, Some(a)).iter().all(|o| o.hecho >= o.total)
    }

    fn info_quest(&self, ui: i16, q: &Quest, npc_numero: Option<i16>) -> InfoQuest {
        let u = &self.users[ui as usize];
        let activa = u.quests.activa(q.numero);
        let (estado, req) = if activa.is_some() {
            let e = if self.quest_cumplida(ui, q) { estado_quest::LISTA } else { estado_quest::EN_CURSO };
            (e, self.texto_requisitos(q))
        } else if !q.repetible && u.quests.hechas.contains(&q.numero) {
            (estado_quest::HECHA, self.texto_requisitos(q))
        } else {
            match self.rechazo_quest(ui, q) {
                Some(m) => (estado_quest::BLOQUEADA, m),
                None => (estado_quest::DISPONIBLE, self.texto_requisitos(q)),
            }
        };
        InfoQuest {
            numero: q.numero,
            nombre: q.nombre.clone(),
            desc: q.desc.clone(),
            estado,
            objetivos: {
                let mut o = self.objetivos(ui, q, activa);
                if estado == estado_quest::HECHA {
                    // Ya cobrada: se muestran cumplidos (no lo que tiene ahora encima).
                    for x in &mut o {
                        x.hecho = x.total;
                    }
                }
                o
            },
            premio: self.texto_premio(q),
            requisitos: req,
            entregar_a: self.nombre_npc_numero(q.npc_entrega()),
            se_entrega_aca: npc_numero == Some(q.npc_entrega()),
        }
    }

    /// Manda las misiones: las del NPC `ni` (si > 0) o el diario.
    pub fn enviar_quests(&mut self, ui: i16, ni: i16, abrir: bool) {
        if !self.cliente_con_quests(ui) {
            return;
        }
        let (titulo, lista) = if ni > 0 {
            let n = &self.npcs[ni as usize];
            let (num, mapa) = (n.numero, n.pos.map);
            let titulo = n.name.clone();
            let lista: Vec<InfoQuest> = self
                .data
                .quests
                .todas()
                .filter(|q| {
                    q.la_da(num, mapa)
                        || (q.npc_entrega() == num && self.users[ui as usize].quests.activa(q.numero).is_some())
                })
                .map(|q| self.info_quest(ui, q, Some(num)))
                .collect();
            (titulo, lista)
        } else {
            let activas: Vec<i16> = self.users[ui as usize].quests.activas.iter().map(|a| a.numero).collect();
            let lista = activas.iter().filter_map(|&n| self.data.quests.get(n)).map(|q| self.info_quest(ui, q, None)).collect();
            (String::new(), lista)
        };
        self.write_raw(ui, &PaqueteExtra::Quests { npc: titulo, abrir, quests: lista }.bytes());
    }

    /// Doble clic sobre un presentador de misiones (`NpcType = 13`).
    pub fn accion_presentador_quest(&mut self, ui: i16, ni: i16) -> VbResult<()> {
        let n = self.npc(ni as i32)?;
        let (npos, num, ci, nombre) = (n.pos, n.numero, n.ch.char_index, n.name.clone());
        if distancia(npos, self.users[ui as usize].pos) > DISTANCIA_NPC_QUEST {
            self.info(ui, "Estás demasiado lejos.");
            return Ok(());
        }
        if self.users[ui as usize].flags.muerto == 1 {
            self.info(ui, "¡¡Estás muerto!!");
            return Ok(());
        }
        let ofrece = self.data.quests.todas().any(|q| q.la_da(num, npos.map) || q.npc_entrega() == num);
        if !self.cliente_con_quests(ui) {
            if ofrece {
                self.write(
                    ui,
                    &crate::usuarios::chat_over_head(
                        &format!("{nombre}: Tengo trabajo para vos, pero las misiones se ven con el cliente nuevo de {}.", self.data.server_ini.nombre_juego),
                        ci,
                        crate::usuarios::VB_WHITE,
                    ),
                );
            }
            return Ok(());
        }
        if !ofrece {
            self.write(
                ui,
                &crate::usuarios::chat_over_head("No tengo ningún trabajo para vos por ahora.", ci, crate::usuarios::VB_WHITE),
            );
            return Ok(());
        }
        self.enviar_quests(ui, ni, true);
        Ok(())
    }

    /// El NPC seleccionado, si está a la distancia de las misiones; si no, avisa.
    fn npc_quest_cerca(&mut self, ui: i16) -> Option<(i16, i16, i16)> {
        let ni = self.users[ui as usize].flags.target_npc;
        if ni <= 0 || !self.npcs.get(ni as usize).is_some_and(|n| n.flags.npc_active) {
            self.info(ui, "Primero hacé doble clic sobre el NPC.");
            return None;
        }
        let n = &self.npcs[ni as usize];
        let (num, mapa, pos) = (n.numero, n.pos.map, n.pos);
        if distancia(pos, self.users[ui as usize].pos) > DISTANCIA_NPC_QUEST {
            self.info(ui, "Estás demasiado lejos.");
            return None;
        }
        Some((ni, num, mapa))
    }

    /// `/QUEST [ACEPTAR|ENTREGAR|ABANDONAR n]`.
    pub fn comando_quest(&mut self, ui: i16, args: &str) -> VbResult<()> {
        if !self.opts.quests {
            self.info(ui, NO_HABILITADO);
            return Ok(());
        }
        let mut it = args.split_whitespace();
        let accion = it.next().unwrap_or("").to_uppercase();
        let numero: i16 = it.next().and_then(|x| x.parse().ok()).unwrap_or(0);
        match accion.as_str() {
            "" | "DIARIO" | "LISTA" => {
                if self.cliente_con_quests(ui) {
                    self.enviar_quests(ui, 0, true);
                } else {
                    self.resumen_quests(ui);
                }
            }
            "ACEPTAR" => self.aceptar_quest(ui, numero),
            "ENTREGAR" => self.entregar_quest(ui, numero)?,
            "ABANDONAR" => self.abandonar_quest(ui, numero),
            _ => self.info(ui, "Utilizá /QUEST (diario de misiones). Las misiones se aceptan con doble clic en el gobernador."),
        }
        Ok(())
    }

    /// El diario por consola.
    fn resumen_quests(&mut self, ui: i16) {
        let activas = self.users[ui as usize].quests.activas.clone();
        if activas.is_empty() {
            self.info(ui, "No tenés misiones aceptadas. Los gobernadores de las ciudades ofrecen trabajo (doble clic).");
            return;
        }
        for a in activas {
            let Some(q) = self.data.quests.get(a.numero).cloned() else { continue };
            let obj: Vec<String> =
                self.objetivos(ui, &q, Some(&a)).iter().map(|o| format!("{} {}/{}", o.texto, o.hecho, o.total)).collect();
            self.info(ui, &format!("Misión «{}»: {}.", q.nombre, obj.join(", ")));
        }
    }

    fn aceptar_quest(&mut self, ui: i16, numero: i16) {
        let Some((ni, num, mapa)) = self.npc_quest_cerca(ui) else { return };
        let Some(q) = self.data.quests.get(numero).cloned() else {
            self.info(ui, "Esa misión no existe.");
            return;
        };
        if !q.la_da(num, mapa) {
            self.info(ui, "Este NPC no ofrece esa misión.");
            return;
        }
        if self.users[ui as usize].flags.muerto == 1 {
            self.info(ui, "¡¡Estás muerto!!");
            return;
        }
        if let Some(m) = self.rechazo_quest(ui, &q) {
            self.info(ui, &format!("No podés aceptar «{}»: {m}", q.nombre));
            return;
        }
        if self.users[ui as usize].quests.activas.len() >= MAX_QUESTS_ACTIVAS {
            self.info(ui, &format!("Ya tenés {MAX_QUESTS_ACTIVAS} misiones aceptadas. Terminá o abandoná alguna."));
            return;
        }
        self.users[ui as usize].quests.activas.push(QuestActiva { numero, muertes: vec![0; q.matar.len()], hablo: false });
        self.write_console_msg(1, ui, &format!("Aceptaste la misión «{}». /QUEST muestra tu diario.", q.nombre), font::GUILD);
        if !q.desc.is_empty() {
            let ci = self.npcs[ni as usize].ch.char_index;
            self.write(ui, &crate::usuarios::chat_over_head("¡Buena suerte!", ci, crate::usuarios::VB_WHITE));
        }
        let nombre = self.users[ui as usize].name.clone();
        self.append_log("Quests.log", &[format!("{} {nombre} aceptó {numero} ({})", self.fecha_hora(), q.nombre)]);
        self.enviar_quests(ui, ni, true);
    }

    fn abandonar_quest(&mut self, ui: i16, numero: i16) {
        let antes = self.users[ui as usize].quests.activas.len();
        self.users[ui as usize].quests.activas.retain(|a| a.numero != numero);
        if self.users[ui as usize].quests.activas.len() == antes {
            self.info(ui, "No tenés esa misión.");
            return;
        }
        let nombre = self.data.quests.get(numero).map(|q| q.nombre.clone()).unwrap_or_default();
        self.info(ui, &format!("Abandonaste la misión «{nombre}»."));
        // La ventana abierta (del NPC o el diario) se actualiza.
        let ni = self.users[ui as usize].flags.target_npc;
        let es_npc_quest = ni > 0
            && self.npcs.get(ni as usize).is_some_and(|n| {
                n.flags.npc_active && n.npc_type == NPC_PRESENTADOR_QUEST && distancia(n.pos, self.users[ui as usize].pos) <= DISTANCIA_NPC_QUEST
            });
        self.enviar_quests(ui, if es_npc_quest { ni } else { 0 }, true);
    }

    fn entregar_quest(&mut self, ui: i16, numero: i16) -> VbResult<()> {
        let Some((ni, num, _)) = self.npc_quest_cerca(ui) else { return Ok(()) };
        let Some(q) = self.data.quests.get(numero).cloned() else {
            self.info(ui, "Esa misión no existe.");
            return Ok(());
        };
        if self.users[ui as usize].quests.activa(numero).is_none() {
            self.info(ui, "No tenés esa misión.");
            return Ok(());
        }
        if q.npc_entrega() != num {
            self.info(ui, &format!("Esta misión se cobra con {}.", self.nombre_npc_numero(q.npc_entrega())));
            return Ok(());
        }
        if self.users[ui as usize].flags.muerto == 1 {
            self.info(ui, "¡¡Estás muerto!!");
            return Ok(());
        }
        if !self.quest_cumplida(ui, &q) {
            self.info(ui, &format!("Todavía no cumpliste «{}».", q.nombre));
            return Ok(());
        }
        // ¿Entran los objetos del premio? (se mira antes de sacar nada)
        if !self.entra_premio(ui, &q.premio_objs) {
            self.info(ui, "No tenés lugar en el inventario para la recompensa.");
            return Ok(());
        }
        for &(o, c) in &q.traer {
            self.quitar_objetos(o, c, ui)?;
        }
        let u = &mut self.users[ui as usize];
        u.quests.activas.retain(|a| a.numero != numero);
        if !u.quests.hechas.contains(&numero) {
            u.quests.hechas.push(numero);
            u.quests.hechas.sort_unstable();
        }
        self.pagar_quest(ui, &q)?;
        let ci = self.npcs[ni as usize].ch.char_index;
        let fin = if q.texto_fin.is_empty() { "¡Gracias! Acá tenés tu recompensa." } else { q.texto_fin.as_str() };
        self.write(ui, &crate::usuarios::chat_over_head(fin, ci, crate::usuarios::VB_WHITE));
        self.write_console_msg(
            1,
            ui,
            &format!("¡Completaste la misión «{}»! Recompensa: {}.", q.nombre, self.texto_premio(&q)),
            font::GUILD,
        );
        let nombre = self.users[ui as usize].name.clone();
        self.append_log("Quests.log", &[format!("{} {nombre} cobró {numero} ({})", self.fecha_hora(), q.nombre)]);
        self.enviar_quests(ui, ni, true);
        Ok(())
    }

    /// ¿Hay lugar para estos objetos en el inventario?
    fn entra_premio(&self, ui: i16, objs: &[(i16, i16)]) -> bool {
        let inv = &self.users[ui as usize].invent;
        let inv = &inv.object[..inv.max_slots as usize];
        let libres = inv.iter().filter(|o| o.obj_index == 0).count();
        let necesita = objs
            .iter()
            .filter(|&&(o, c)| !inv.iter().any(|s| s.obj_index == o && s.amount as i32 + c as i32 <= MAX_INVENTORY_OBJS as i32))
            .count();
        necesita <= libres
    }

    fn pagar_quest(&mut self, ui: i16, q: &Quest) -> VbResult<()> {
        if q.oro > 0 {
            let u = &mut self.users[ui as usize];
            let total = u.stats.gld as i64 + q.oro as i64;
            if total > crate::consts::MAXORO as i64 {
                u.stats.banco = u.stats.banco.saturating_add(q.oro);
                self.info(ui, "El oro de la recompensa no te entraba encima: fue a tu banco.");
            } else {
                u.stats.gld = total as i32;
            }
            let gld = self.users[ui as usize].stats.gld;
            self.write(ui, &ServerPacket::UpdateGold { gld });
        }
        for &(o, c) in &q.premio_objs {
            if self.obj(o).is_ok() {
                self.meter_item_en_inventario(ui, crate::inv::Obj { obj_index: o, amount: c });
            }
        }
        if q.exp > 0 {
            let tope_exp = self.max_exp();
            let st = &mut self.users[ui as usize].stats;
            st.exp = (st.exp + q.exp as f64).min(tope_exp);
            self.write_update_exp(ui)?;
            self.check_user_level(ui);
        }
        Ok(())
    }

    /// `MuereNpc`: cuenta la criatura para las misiones aceptadas.
    pub fn quest_al_matar(&mut self, ui: i16, npc_numero: i16) {
        if !self.opts.quests || ui <= 0 {
            return;
        }
        let activas = self.users[ui as usize].quests.activas.clone();
        for (k, a) in activas.iter().enumerate() {
            let Some(q) = self.data.quests.get(a.numero).cloned() else { continue };
            let mut cambio = None;
            for (i, &(n, c)) in q.matar.iter().enumerate() {
                if n != npc_numero {
                    continue;
                }
                let act = &mut self.users[ui as usize].quests.activas[k];
                if act.muertes.len() < q.matar.len() {
                    act.muertes.resize(q.matar.len(), 0);
                }
                if act.muertes[i] < c {
                    act.muertes[i] += 1;
                    cambio = Some((act.muertes[i], c));
                }
            }
            if let Some((h, c)) = cambio {
                let criatura = self.nombre_npc_numero(npc_numero);
                self.write_console_msg(1, ui, &format!("Misión «{}»: {criatura} {h}/{c}.", q.nombre), font::GUILD);
                self.avisar_si_cumplida(ui, &q);
            }
        }
    }

    fn avisar_si_cumplida(&mut self, ui: i16, q: &Quest) {
        if self.quest_cumplida(ui, q) {
            let a = self.nombre_npc_numero(q.npc_entrega());
            self.write_console_msg(
                1,
                ui,
                &format!("¡Cumpliste los objetivos de «{}»! Volvé con {a} para cobrar la recompensa.", q.nombre),
                font::GUILD,
            );
        }
        // Si tiene la ventana abierta, se actualiza sin abrirla.
        self.enviar_quests(ui, 0, false);
    }

    /// Doble clic sobre cualquier NPC: cumple los objetivos `Hablar` de ese NPC. Devuelve
    /// `true` si cumplió alguno.
    pub fn quest_hablar(&mut self, ui: i16, ni: i16) -> bool {
        if !self.opts.quests {
            return false;
        }
        let Some(n) = self.npcs.get(ni as usize) else { return false };
        let (num, pos) = (n.numero, n.pos);
        if distancia(pos, self.users[ui as usize].pos) > DISTANCIA_NPC_QUEST {
            return false;
        }
        let mut hubo = false;
        let activas = self.users[ui as usize].quests.activas.clone();
        for (k, a) in activas.iter().enumerate() {
            let Some(q) = self.data.quests.get(a.numero).cloned() else { continue };
            if q.hablar == num && !a.hablo {
                self.users[ui as usize].quests.activas[k].hablo = true;
                hubo = true;
                self.write_console_msg(
                    1,
                    ui,
                    &format!("Misión «{}»: hablaste con {}.", q.nombre, self.nombre_npc_numero(num)),
                    font::GUILD,
                );
                self.avisar_si_cumplida(ui, &q);
            }
        }
        hubo
    }

    /// Al entrar: lee `[QUESTS]` del charfile.
    pub fn quests_al_entrar(&mut self, ui: i16) {
        self.users[ui as usize].quests = if self.opts.quests {
            let path = self.paths.charfile(&self.users[ui as usize].name);
            EstadoQuests { cargadas: true, ..EstadoQuests::leer(&ProfileFile::load(&path)) }
        } else {
            EstadoQuests::default()
        };
        let n = self.users[ui as usize].quests.activas.len();
        if self.opts.quests && n > 0 {
            self.info(ui, &format!("Tenés {n} misión(es) aceptada(s). /QUEST muestra tu diario."));
        }
    }

    /// Después de `SaveUser`: escribe `[QUESTS]` en el charfile.
    pub fn guardar_quests(&self, ui: i16, path: &std::path::Path) {
        if !self.opts.quests || !self.users[ui as usize].quests.cargadas {
            return;
        }
        let mut f = ProfileFile::load(path);
        self.users[ui as usize].quests.escribir(&mut f);
        if let Err(e) = f.save(path) {
            tracing::error!("No se pudieron guardar las misiones de {}: {e}", self.users[ui as usize].name);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn charfile_ida_y_vuelta() {
        let e = EstadoQuests {
            activas: vec![
                QuestActiva { numero: 2, muertes: vec![4, 0], hablo: false },
                QuestActiva { numero: 5, muertes: vec![], hablo: true },
            ],
            hechas: vec![1, 3],
            cargadas: false,
        };
        let mut f = ProfileFile::parse("[INIT]\nClase=1\n[QUESTS]\nActivas=4\nActiva3=9;1;0\nActiva4=8;;0\n");
        e.escribir(&mut f);
        assert_eq!(EstadoQuests::leer(&f), e);
        assert_eq!(f.get("QUESTS", "Activa3"), "");
        assert_eq!(f.get("INIT", "Clase"), "1");
        assert_eq!(EstadoQuests::leer(&ProfileFile::parse("")), EstadoQuests::default());
    }
}

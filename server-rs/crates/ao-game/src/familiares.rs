//! Familiares por clase (D-350..D-355, `[compat] familiares`), como en CoverAO Expansiones.
//!
//! Fuentes: `Documentos/Notas de version.txt` de Expansiones ("[ FAMILIARES ]": casteo de 3 s,
//! panel con barras, EXP propia, hasta 550 de vida al nivel 50, la tormenta del elemental de
//! fuego cada 6 s pegado al objetivo, click derecho sobre un NPC lo manda a atacar, canal
//! MASCOTA, la veterinaria lo cura y lo revive, se retira solo al salir), su wiki
//! (`wiki_domarmascotas.jpg`: magos, cazadores y druidas tienen mascota "desde el nacimiento";
//! el mago elige entre elementales de fuego, tierra y agua, Ely y Fuego fatuo; cazador y druida
//! entre lobo, oso pardo, ent y tigre), sus textos (`locale_smg_es.ind`, `locale_spl_es.ind`:
//! hechizo "Llamado al familiar" que "llama o retira tu familiar", color `FONTTYPE_FAMILIAR`
//! 132,219,130 en negrita) y nuestros datos: el hechizo 59 "Llamado al familiar" (`Tipo=6`) y
//! las plantillas de familiar de `NPCs.dat` (`[NPC126]`..`[NPC133]`, `[NPC145]`, marcadas
//! `'FAMILIAR`). Ni el VB6 ni V0.9 los implementan (V0.9 sólo declara `uFamiliar = 6`).
//!
//! - El familiar no es una mascota del VB6: no ocupa `MascotasIndex` (no se guarda en
//!   `[MASCOTAS]` ni lo mueve `WarpMascotas`), pero su NPC tiene `MaestroUser` = el dueño, así
//!   que la IA de mascotas (seguir al amo, `AiNpcAtacaNpc`, `SeguirAgresor`) lo maneja.
//! - Se guarda en una sección nueva `[FAMILIAR]` del charfile; el resto queda como en el VB6.
//! - El cliente viejo lo llama con el hechizo (no tiene el panel).

use crate::inv::distancia;
use crate::npc::tipo_ai;
use crate::send::{font, SendTarget};
use crate::sociales::NO_HABILITADO;
use crate::usuarios::{chat_over_head, VB_WHITE};
use crate::world::World;
use ao_data::consts::{class, trigger};
use ao_data::maps::WorldPos;
use ao_protocol::extra::{estado_familiar, InfoFamiliar};
use ao_protocol::{PaqueteExtra, ServerPacket};
use vb6compat::ini::ProfileFile;
use vb6compat::VbResult;

/// `Tipo` de `Hechizos.dat` de "Llamado al familiar" (59) y "Señal a tu mascota" (61); V0.9 lo
/// declara como `uFamiliar = 6` (Declares.bas:303).
pub const TIPO_HECHIZO_FAMILIAR: i32 = 6;
/// Hechizo "Llamado al familiar" si no se encuentra por nombre.
pub const HECHIZO_FAMILIAR: i16 = 59;
/// Nivel máximo del familiar.
pub const NIVEL_MAX: u8 = 50;
/// Vida al nivel máximo (Expansiones: "hasta 550 de HP al nivel 50").
pub const VIDA_NIVEL_MAX: i32 = 550;
/// Casteo de la invocación.
pub const TIEMPO_INVOCACION_MS: i32 = 3000;
/// Tormenta del elemental de fuego.
pub const INTERVALO_TORMENTA_MS: i32 = 6000;
/// Tras recibir daño no se lo puede retirar durante este tiempo ("No puedes desinvocar a tu
/// familiar en este momento.").
pub const RETIRO_TRAS_GOLPE_MS: i32 = 5000;
/// Plantilla del elemental de fuego familiar (`[NPC128] 'FAMILIAR`).
pub const NPC_ELEMENTAL_FUEGO: i16 = 128;
/// Distancia más allá de la cual el familiar se trae junto al dueño (se teletransportó).
pub const DISTANCIA_PERDIDO: i32 = 14;
/// Distancia máxima a la que sale a pelear contra lo que ataca o atacó el dueño.
pub const DISTANCIA_PELEA: i32 = 10;
/// Largo máximo del nombre.
pub const MAX_NOMBRE: usize = 20;
/// Color del canal MASCOTA (`FONTTYPE_FAMILIAR` de Expansiones, en negrita).
pub const COLOR_MASCOTA: &str = "~132~219~130~1~0";

/// Familiares que puede tener una clase; el primero es el que recibe al empezar.
pub fn tipos_de_clase(clase: u8) -> &'static [i16] {
    match clase {
        // Elemental de fuego, de tierra, de agua, Ely y Fuego fatuo.
        class::MAGO => &[128, 129, 127, 132, 126],
        // Oso pardo, lobo, ent y tigre.
        class::DRUIDA => &[131, 133, 145, 130],
        // Lobo, tigre, oso pardo y ent.
        class::CAZADOR => &[133, 130, 131, 145],
        _ => &[],
    }
}

/// Experiencia para pasar del nivel `nivel` al siguiente (0 en el máximo).
pub fn exp_siguiente(nivel: u8) -> i32 {
    if nivel >= NIVEL_MAX {
        0
    } else {
        let n = nivel.max(1) as i32;
        20 * n * n
    }
}

/// Valores de la plantilla de `NPCs.dat` (nivel 1).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BaseFamiliar {
    pub nombre: String,
    pub cuerpo: i16,
    pub cabeza: i16,
    pub max_hp: i32,
    pub min_hit: i16,
    pub max_hit: i16,
    pub ataque: i32,
    pub evasion: i32,
}

/// Lo que mejora con el nivel.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StatsFamiliar {
    pub max_hp: i32,
    pub min_hit: i16,
    pub max_hit: i16,
    pub ataque: i32,
    pub evasion: i32,
    pub def: i16,
}

/// Stats a un nivel: la vida sube pareja de la de la plantilla a 550 en el 50; el golpe sube
/// 1 y 1,5 por nivel, el poder de ataque 3, la evasión 2 y la defensa 1 cada 5 niveles.
pub fn stats_nivel(b: &BaseFamiliar, nivel: u8) -> StatsFamiliar {
    let n = nivel.clamp(1, NIVEL_MAX) as i32 - 1;
    let base_hp = b.max_hp.clamp(1, VIDA_NIVEL_MAX);
    StatsFamiliar {
        max_hp: base_hp + (VIDA_NIVEL_MAX - base_hp) * n / (NIVEL_MAX as i32 - 1),
        min_hit: (b.min_hit as i32 + n) as i16,
        max_hit: (b.max_hit.max(b.min_hit) as i32 + n * 3 / 2) as i16,
        ataque: b.ataque + n * 3,
        evasion: b.evasion + n * 2,
        def: (n / 5) as i16,
    }
}

/// Habilidades especiales para el panel.
pub fn habilidad(tipo: i16) -> &'static str {
    if tipo == NPC_ELEMENTAL_FUEGO {
        "Tormenta de fuego: cada 6 segundos, pegado a su objetivo, quema a las criaturas de alrededor."
    } else {
        "Ninguna. Ataca lo que te ataca y lo que atacás; click derecho sobre una criatura lo manda a atacarla."
    }
}

/// Nombre aceptable para un familiar: letras y espacios.
pub fn nombre_valido(n: &str) -> bool {
    let n = n.trim();
    !n.is_empty() && n.chars().count() <= MAX_NOMBRE && n.chars().all(|c| c.is_ascii_alphabetic() || c == ' ')
}

/// Una invocación en curso.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Invocacion {
    pub inicio: i32,
    pub pos: WorldPos,
    /// Vida del dueño al empezar (si baja, lo golpearon y se corta).
    pub hp: i16,
}

/// El familiar de un personaje.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Familiar {
    /// Número de la plantilla de `NPCs.dat` (0: la clase no tiene familiar).
    pub tipo: i16,
    pub nombre: String,
    /// El jugador ya le puso nombre (sólo se cambia una vez).
    pub nombre_elegido: bool,
    pub nivel: u8,
    pub exp: i32,
    /// Vida guardada (la del NPC mientras está invocado).
    pub min_hp: i32,
    pub muerto: bool,
    /// Índice del NPC en el mundo (0: retirado).
    pub npc: i16,
    pub invocando: Option<Invocacion>,
    /// Se retiró solo (zona segura, barco): vuelve cuando el dueño sale.
    pub volver: bool,
    pub ultimo_golpe: Option<i32>,
    pub ultima_tormenta: Option<i32>,
    /// Se leyó del charfile al entrar: sólo entonces se escribe al guardar.
    pub cargado: bool,
    /// Lo último que se le mandó al panel (para no repetirlo).
    pub enviado: Option<InfoFamiliar>,
}

impl Familiar {
    /// Lee `[FAMILIAR]` (`Tipo`, `Nombre`, `NombreElegido`, `Nivel`, `Exp`, `MinHP`, `Muerto`).
    pub fn leer(f: &ProfileFile) -> Familiar {
        let num = |k: &str| f.get("FAMILIAR", k).trim().parse::<i64>().unwrap_or(0);
        Familiar {
            tipo: num("Tipo").clamp(0, i16::MAX as i64) as i16,
            nombre: f.get("FAMILIAR", "Nombre").trim().to_string(),
            nombre_elegido: num("NombreElegido") == 1,
            nivel: num("Nivel").clamp(0, NIVEL_MAX as i64) as u8,
            exp: num("Exp").clamp(0, i32::MAX as i64) as i32,
            min_hp: num("MinHP").clamp(0, i32::MAX as i64) as i32,
            muerto: num("Muerto") == 1,
            ..Default::default()
        }
    }

    /// Escribe `[FAMILIAR]`.
    pub fn escribir(&self, f: &mut ProfileFile) {
        let b = |v: bool| if v { "1" } else { "0" };
        f.set("FAMILIAR", "Tipo", Some(&self.tipo.to_string()));
        f.set("FAMILIAR", "Nombre", Some(&self.nombre));
        f.set("FAMILIAR", "NombreElegido", Some(b(self.nombre_elegido)));
        f.set("FAMILIAR", "Nivel", Some(&self.nivel.to_string()));
        f.set("FAMILIAR", "Exp", Some(&self.exp.to_string()));
        f.set("FAMILIAR", "MinHP", Some(&self.min_hp.to_string()));
        f.set("FAMILIAR", "Muerto", Some(b(self.muerto)));
    }
}

impl World {
    /// Valores de nivel 1 de la plantilla `tipo` de `NPCs.dat`.
    pub fn base_familiar(&self, tipo: i16) -> BaseFamiliar {
        let Some(ini) = self.data.npcs_dat.as_ref() else { return BaseFamiliar::default() };
        let sec = format!("NPC{tipo}");
        let v = |k: &str| vb6compat::strings::val(&ini.get_value(&sec, k)) as i64;
        BaseFamiliar {
            nombre: ini.get_value(&sec, "Name").trim().to_string(),
            cuerpo: v("Body") as i16,
            cabeza: v("Head") as i16,
            max_hp: v("MaxHP") as i32,
            min_hit: v("MinHIT") as i16,
            max_hit: v("MaxHIT") as i16,
            ataque: v("PoderAtaque") as i32,
            evasion: v("PoderEvasion") as i32,
        }
    }

    /// Stats del familiar de `ui` a su nivel.
    pub fn stats_familiar(&self, ui: i16) -> StatsFamiliar {
        let f = &self.users[ui as usize].familiar;
        stats_nivel(&self.base_familiar(f.tipo), f.nivel)
    }

    /// Mensaje por el canal MASCOTA (con el color de Expansiones; el cliente viejo también
    /// entiende `texto~r~g~b~negrita~itálica`).
    pub fn msg_familiar(&mut self, ui: i16, texto: &str) {
        self.write_console_msg(1, ui, &format!("MASCOTA> {texto}{COLOR_MASCOTA}"), font::INFO);
    }

    /// Número del hechizo "Llamado al familiar".
    pub fn hechizo_familiar(&self) -> i16 {
        self.data
            .spells
            .spells
            .iter()
            .position(|h| h.tipo == TIPO_HECHIZO_FAMILIAR && h.nombre.to_lowercase().contains("familiar"))
            .map(|i| i as i16 + 1)
            .unwrap_or(HECHIZO_FAMILIAR)
    }

    fn zona_segura(&self, p: WorldPos) -> bool {
        match (self.map_info(p.map), self.tile(p.map, p.x, p.y)) {
            (Ok(m), Ok(t)) => !m.pk || t.trigger == trigger::ZONASEGURA as i32,
            _ => true,
        }
    }

    /// El NPC del familiar sigue siendo suyo (no murió ni lo sacaron por otro lado).
    fn npc_familiar_valido(&self, ui: i16) -> bool {
        let f = &self.users[ui as usize].familiar;
        f.npc > 0
            && self.npcs.get(f.npc as usize).is_some_and(|n| n.flags.npc_active && n.maestro_user == ui && n.numero == f.tipo)
    }

    /// Dueño del NPC `ni` si es un familiar.
    pub fn duenio_familiar(&self, ni: i16) -> Option<i16> {
        let n = self.npcs.get(ni as usize)?;
        let ui = n.maestro_user;
        (ui > 0 && self.users.get(ui as usize).is_some_and(|u| u.familiar.npc == ni && u.familiar.tipo == n.numero)).then_some(ui)
    }

    // ------------------------------------------------------------------ entrar, guardar, salir

    /// Al entrar: lee `[FAMILIAR]`; a un mago, druida o cazador le da su familiar y el hechizo
    /// "Llamado al familiar" si no lo tiene.
    pub fn familiar_al_entrar(&mut self, ui: i16) {
        self.users[ui as usize].familiar = Familiar::default();
        if !self.opts.familiares {
            return;
        }
        let path = self.paths.charfile(&self.users[ui as usize].name);
        let mut f = Familiar { cargado: true, ..Familiar::leer(&ProfileFile::load(&path)) };
        let tipos = tipos_de_clase(self.users[ui as usize].clase as u8);
        if tipos.is_empty() {
            f.tipo = 0;
            self.users[ui as usize].familiar = f;
            return;
        }
        if !tipos.contains(&f.tipo) {
            // Nuevo (o de otra clase): el primero de la clase, en nivel 1 y sano.
            let cargado = f.cargado;
            f = Familiar { tipo: tipos[0], cargado, ..Default::default() };
        }
        let base = self.base_familiar(f.tipo);
        if f.nivel == 0 {
            f.nivel = 1;
            f.exp = 0;
            f.min_hp = stats_nivel(&base, 1).max_hp;
        }
        if !nombre_valido(&f.nombre) {
            f.nombre = base.nombre.clone();
            f.nombre_elegido = false;
        }
        let max = stats_nivel(&base, f.nivel).max_hp;
        f.min_hp = f.min_hp.clamp(0, max);
        if f.min_hp == 0 {
            f.muerto = true;
        }
        if f.muerto {
            f.min_hp = 0;
        }
        self.users[ui as usize].familiar = f;
        self.dar_hechizo_familiar(ui);
        self.enviar_panel_familiar(ui, false);
    }

    /// Pone "Llamado al familiar" en el primer lugar libre del libro de hechizos.
    fn dar_hechizo_familiar(&mut self, ui: i16) {
        let h = self.hechizo_familiar();
        if h <= 0 || h > self.data.spells.num() || self.users[ui as usize].stats.user_hechizos.contains(&h) {
            return;
        }
        let libre = self.users[ui as usize].stats.user_hechizos.iter().position(|&x| x == 0);
        match libre {
            Some(i) => {
                self.users[ui as usize].stats.user_hechizos[i] = h;
                if let Err(e) = self.update_user_hechizos(false, ui, i as u8 + 1) {
                    tracing::error!("dar_hechizo_familiar: {e}");
                }
                self.msg_familiar(ui, "Aprendiste \"Llamado al familiar\": lanzalo para llamar o retirar a tu familiar.");
            }
            None => self.msg_familiar(ui, "¡No tienes espacio para el hechizo de invocación!"),
        }
    }

    /// Después de `SaveUser`: escribe `[FAMILIAR]`.
    pub fn guardar_familiar(&mut self, ui: i16, path: &std::path::Path) {
        if !self.opts.familiares || !self.users[ui as usize].familiar.cargado {
            return;
        }
        self.sincronizar_familiar(ui);
        let mut f = ProfileFile::load(path);
        self.users[ui as usize].familiar.escribir(&mut f);
        if let Err(e) = f.save(path) {
            tracing::error!("No se pudo guardar el familiar de {}: {e}", self.users[ui as usize].name);
        }
    }

    /// Al salir (antes de guardar): se retira solo.
    pub fn familiar_al_salir(&mut self, ui: i16) {
        if !self.opts.familiares {
            return;
        }
        self.users[ui as usize].familiar.invocando = None;
        self.users[ui as usize].familiar.volver = false;
        self.retirar_familiar(ui);
    }

    /// Copia la vida del NPC al familiar y suelta el índice si el NPC ya no es suyo.
    fn sincronizar_familiar(&mut self, ui: i16) {
        let ni = self.users[ui as usize].familiar.npc;
        if ni <= 0 {
            return;
        }
        if !self.npc_familiar_valido(ui) {
            self.users[ui as usize].familiar.npc = 0;
            return;
        }
        let hp = self.npcs[ni as usize].stats.min_hp.max(0);
        let ahora = self.tactual();
        let f = &mut self.users[ui as usize].familiar;
        if hp < f.min_hp {
            f.ultimo_golpe = Some(ahora);
        }
        f.min_hp = hp;
    }

    /// Lo saca del mundo guardando su vida.
    pub fn retirar_familiar(&mut self, ui: i16) {
        self.sincronizar_familiar(ui);
        let ni = self.users[ui as usize].familiar.npc;
        if ni > 0 {
            self.users[ui as usize].familiar.npc = 0;
            self.quitar_npc(ni);
        }
    }

    // ------------------------------------------------------------------ invocar

    /// El hechizo "Llamado al familiar": llama o retira.
    pub fn familiar_hechizo(&mut self, ui: i16, uh: i16) -> VbResult<()> {
        if self.users[ui as usize].familiar.tipo == 0 {
            self.msg_familiar(ui, "Sólo los magos, druidas y cazadores tienen familiar.");
            return Ok(());
        }
        if let Ok(sp) = self.data.spells.get(uh as i32) {
            let palabras = sp.palabras_magicas.clone();
            self.decir_palabras_magicas(&palabras, ui);
        }
        if self.npc_familiar_valido(ui) {
            self.familiar_retirar_pedido(ui);
        } else {
            self.familiar_empezar_invocacion(ui);
        }
        Ok(())
    }

    /// Retirar a pedido del jugador.
    pub fn familiar_retirar_pedido(&mut self, ui: i16) {
        self.sincronizar_familiar(ui);
        if self.users[ui as usize].familiar.npc <= 0 {
            self.msg_familiar(ui, "Tu familiar no está a tu lado.");
            self.enviar_panel_familiar(ui, false);
            return;
        }
        let ahora = self.tactual();
        if let Some(t) = self.users[ui as usize].familiar.ultimo_golpe {
            if ahora.wrapping_sub(t) < RETIRO_TRAS_GOLPE_MS {
                self.msg_familiar(ui, "No puedes desinvocar a tu familiar en este momento.");
                return;
            }
        }
        self.retirar_familiar(ui);
        self.users[ui as usize].familiar.volver = false;
        let n = self.users[ui as usize].familiar.nombre.clone();
        self.msg_familiar(ui, &format!("{n} se retira a descansar."));
        self.enviar_panel_familiar(ui, false);
    }

    /// Empieza el casteo de 3 segundos.
    pub fn familiar_empezar_invocacion(&mut self, ui: i16) {
        let (tipo, muerto, invocando, nav, vivo, pos, hp) = {
            let u = &self.users[ui as usize];
            let f = &u.familiar;
            (f.tipo, f.muerto, f.invocando.is_some(), u.flags.navegando == 1, u.flags.muerto == 0, u.pos, u.stats.min_hp)
        };
        if tipo == 0 {
            self.msg_familiar(ui, "Sólo los magos, druidas y cazadores tienen familiar.");
            return;
        }
        if !vivo {
            self.msg_familiar(ui, "Estás muerto.");
            return;
        }
        if muerto {
            self.msg_familiar(ui, "Tu familiar está muerto. Llévalo lo antes posible a la Veterinaria para que sea resucitado.");
            return;
        }
        if invocando {
            return;
        }
        if self.npc_familiar_valido(ui) {
            self.msg_familiar(ui, "Tu familiar ya está a tu lado.");
            return;
        }
        if nav {
            self.msg_familiar(ui, "No puedes llamar a tu familiar navegando.");
            return;
        }
        if self.zona_segura(pos) {
            self.msg_familiar(ui, "En zona segura no puedes invocar a tu familiar.");
            return;
        }
        let inicio = self.tactual();
        self.users[ui as usize].familiar.invocando = Some(Invocacion { inicio, pos, hp });
        self.users[ui as usize].familiar.volver = false;
        let ci = self.users[ui as usize].ch.char_index;
        let (fx, wav) = self
            .data
            .spells
            .get(self.hechizo_familiar() as i32)
            .map(|h| (h.fx_grh, h.wav))
            .unwrap_or((0, 0));
        if fx > 0 {
            self.send_data(SendTarget::ToPCArea, ui, &ServerPacket::CreateFX { char_index: ci, fx, fx_loops: 0 });
        }
        if wav > 0 {
            self.play_wave_pc_area(ui, crate::send::to_u8(wav as i32), pos.x, pos.y);
        }
        self.msg_familiar(ui, "Llamando a tu familiar... (3 segundos; moverte o recibir daño lo interrumpe)");
        self.enviar_panel_familiar(ui, false);
    }

    /// Cada tic del juego: termina o corta las invocaciones en curso.
    pub fn familiares_juego(&mut self) {
        if !self.opts.familiares {
            return;
        }
        let ahora = self.tactual();
        for ui in 1..=self.last_user {
            let Some(inv) = self.users[ui as usize].familiar.invocando else { continue };
            let u = &self.users[ui as usize];
            if !u.flags.user_logged {
                self.users[ui as usize].familiar.invocando = None;
                continue;
            }
            let cortada = if u.flags.muerto != 0 {
                Some("Tu invocación se interrumpió.")
            } else if u.pos != inv.pos {
                Some("Te moviste: la invocación de tu familiar se interrumpió.")
            } else if u.stats.min_hp < inv.hp {
                Some("Te golpearon: la invocación de tu familiar se interrumpió.")
            } else {
                None
            };
            if let Some(m) = cortada {
                self.users[ui as usize].familiar.invocando = None;
                self.msg_familiar(ui, m);
                self.enviar_panel_familiar(ui, false);
                continue;
            }
            // Si se curó mientras tanto, el umbral sube.
            let hp = u.stats.min_hp;
            if let Some(i) = self.users[ui as usize].familiar.invocando.as_mut() {
                i.hp = i.hp.max(hp);
            }
            if ahora.wrapping_sub(inv.inicio) >= TIEMPO_INVOCACION_MS {
                self.users[ui as usize].familiar.invocando = None;
                if self.aparecer_familiar(ui, true) {
                    let n = self.users[ui as usize].familiar.nombre.clone();
                    self.msg_familiar(ui, &format!("¡{n} acude a tu llamado!"));
                } else {
                    self.msg_familiar(ui, "No hay lugar para tu familiar acá.");
                }
                self.enviar_panel_familiar(ui, false);
            }
        }
    }

    /// Pone al familiar junto al dueño con las stats de su nivel.
    fn aparecer_familiar(&mut self, ui: i16, fx: bool) -> bool {
        let (tipo, pos) = (self.users[ui as usize].familiar.tipo, self.users[ui as usize].pos);
        let ni = match self.spawn_npc(tipo, pos, fx, false) {
            Ok(ni) if ni > 0 => ni,
            Ok(_) => return false,
            Err(e) => {
                tracing::error!("aparecer_familiar: {e}");
                return false;
            }
        };
        let st = self.stats_familiar(ui);
        let f = &mut self.users[ui as usize].familiar;
        f.npc = ni;
        f.min_hp = f.min_hp.clamp(1, st.max_hp);
        let (nombre, hp) = (f.nombre.clone(), f.min_hp);
        let n = &mut self.npcs[ni as usize];
        n.name = nombre;
        n.maestro_user = ui;
        n.stats.max_hp = st.max_hp;
        n.stats.min_hp = hp;
        n.stats.min_hit = st.min_hit;
        n.stats.max_hit = st.max_hit;
        n.stats.def = st.def;
        n.stats.alineacion = 0;
        n.poder_ataque = st.ataque;
        n.poder_evasion = st.evasion;
        n.give_exp = 0;
        n.give_gld = 0;
        n.attackable = 1;
        n.contadores.tiempo_existencia = 0;
        n.flags.old_movement = tipo_ai::SIGUE_AMO;
        n.flags.old_hostil = 0;
        self.follow_amo(ni);
        true
    }

    // ------------------------------------------------------------------ cada segundo

    /// Cada segundo: sigue al dueño entre mapas, se retira en zona segura o navegando (y vuelve
    /// después), sale a pelear contra lo que ataca o atacó el dueño, tira la tormenta del
    /// elemental de fuego y actualiza el panel.
    pub fn familiares_segundo(&mut self) {
        if !self.opts.familiares {
            return;
        }
        for ui in 1..=self.last_user {
            let u = &self.users[ui as usize];
            if !u.flags.user_logged || u.familiar.tipo == 0 {
                continue;
            }
            self.familiar_segundo(ui);
            self.enviar_panel_familiar(ui, false);
        }
    }

    fn familiar_segundo(&mut self, ui: i16) {
        self.sincronizar_familiar(ui);
        let (pos, muerto, nav) = {
            let u = &self.users[ui as usize];
            (u.pos, u.flags.muerto != 0, u.flags.navegando == 1)
        };
        let ni = self.users[ui as usize].familiar.npc;
        if ni <= 0 {
            let f = &self.users[ui as usize].familiar;
            if f.volver && !f.muerto && !muerto && !nav && !self.zona_segura(pos) {
                self.users[ui as usize].familiar.volver = false;
                if self.aparecer_familiar(ui, true) {
                    let n = self.users[ui as usize].familiar.nombre.clone();
                    self.msg_familiar(ui, &format!("{n} vuelve a tu lado."));
                }
            }
            return;
        }
        if muerto {
            self.retirar_familiar(ui);
            return;
        }
        if nav || self.zona_segura(pos) {
            self.retirar_familiar(ui);
            self.users[ui as usize].familiar.volver = true;
            let m = if nav { "Tu familiar te esperará en tierra firme." } else { "Tu familiar te esperará fuera de la zona segura." };
            self.msg_familiar(ui, m);
            return;
        }
        let npos = self.npcs[ni as usize].pos;
        if distancia(npos, pos) > DISTANCIA_PERDIDO {
            // Se teletransportó o cambió de mapa: lo trae.
            self.retirar_familiar(ui);
            self.aparecer_familiar(ui, true);
            return;
        }
        self.familiar_buscar_pelea(ui, ni);
        self.familiar_tormenta(ui, ni);
    }

    /// NPC al que puede atacar un familiar.
    fn objetivo_valido(&self, fam: i16, t: i16) -> bool {
        t > 0
            && t != fam
            && self
                .npcs
                .get(t as usize)
                .is_some_and(|n| n.flags.npc_active && n.maestro_user == 0 && n.attackable != 0 && n.pos.map > 0)
    }

    fn familiar_ocupado(&self, ni: i16) -> bool {
        let n = &self.npcs[ni as usize];
        (n.movement == tipo_ai::NPC_ATACA_NPC && self.objetivo_valido(ni, n.target_npc as i16))
            || (n.movement == tipo_ai::NPC_DEFENSA && n.flags.attacked_by > 0)
    }

    /// Lo manda contra `t`.
    fn familiar_atacar(&mut self, ni: i16, t: i16) {
        let n = &mut self.npcs[ni as usize];
        n.target = 0;
        n.target_npc = t as i32;
        n.flags.follow = false;
        n.movement = tipo_ai::NPC_ATACA_NPC;
    }

    /// Si está libre: primero lo que ataca al dueño, después lo que el dueño atacó.
    fn familiar_buscar_pelea(&mut self, ui: i16, ni: i16) {
        if self.familiar_ocupado(ni) {
            return;
        }
        let (atacante, atacado) = {
            let f = &self.users[ui as usize].flags;
            (f.atacado_por_npc, f.npc_atacado)
        };
        let npos = self.npcs[ni as usize].pos;
        let cerca = |w: &World, t: i16| distancia(w.npcs[t as usize].pos, npos) <= DISTANCIA_PELEA;
        if self.objetivo_valido(ni, atacante) && self.npcs[atacante as usize].target == ui as i32 && cerca(self, atacante) {
            self.familiar_atacar(ni, atacante);
        } else if self.objetivo_valido(ni, atacado) && self.npcs[atacado as usize].flags.attacked_by == ui && cerca(self, atacado) {
            self.familiar_atacar(ni, atacado);
        }
    }

    /// Tormenta de fuego del elemental: cada 6 s, pegado a su objetivo, daña a todas las
    /// criaturas atacables de las 9 baldosas alrededor del objetivo.
    fn familiar_tormenta(&mut self, ui: i16, ni: i16) {
        if self.npcs[ni as usize].numero != NPC_ELEMENTAL_FUEGO || !self.familiar_ocupado(ni) {
            return;
        }
        let t = self.npcs[ni as usize].target_npc as i16;
        if self.npcs[ni as usize].movement != tipo_ai::NPC_ATACA_NPC || !self.objetivo_valido(ni, t) {
            return;
        }
        let (npos, tpos) = (self.npcs[ni as usize].pos, self.npcs[t as usize].pos);
        if distancia(npos, tpos) > 1 {
            return;
        }
        let ahora = self.tactual();
        if let Some(u) = self.users[ui as usize].familiar.ultima_tormenta {
            if ahora.wrapping_sub(u) < INTERVALO_TORMENTA_MS {
                return;
            }
        }
        self.users[ui as usize].familiar.ultima_tormenta = Some(ahora);
        let (fx, wav) = self
            .data
            .spells
            .spells
            .iter()
            .find(|h| h.nombre.to_lowercase().contains("tormenta de fuego"))
            .map(|h| (h.fx_grh, h.wav))
            .unwrap_or((0, 0));
        let mut victimas = Vec::new();
        for y in tpos.y - 1..=tpos.y + 1 {
            for x in tpos.x - 1..=tpos.x + 1 {
                if !self.in_map_bounds(tpos.map, x, y) {
                    continue;
                }
                let v = self.tile(tpos.map, x, y).map(|b| b.npc_index).unwrap_or(0);
                if self.objetivo_valido(ni, v) {
                    victimas.push(v);
                }
            }
        }
        let (min, max) = (self.npcs[ni as usize].stats.min_hit as i32, self.npcs[ni as usize].stats.max_hit as i32);
        for v in victimas {
            let dano = self.rng.random_number(min, max.max(min));
            if fx > 0 {
                let ci = self.npcs[v as usize].ch.char_index;
                self.send_data(SendTarget::ToNPCArea, v, &ServerPacket::CreateFX { char_index: ci, fx, fx_loops: 0 });
            }
            if wav > 0 {
                let p = self.npcs[v as usize].pos;
                self.send_data(
                    SendTarget::ToNPCArea,
                    v,
                    &ServerPacket::PlayWave { wave: crate::send::to_u8(wav as i32), x: crate::send::to_u8(p.x as i32), y: crate::send::to_u8(p.y as i32) },
                );
            }
            {
                let n = &mut self.npcs[v as usize];
                n.stats.min_hp -= dano;
                if n.target_npc == 0 {
                    n.target_npc = ni as i32;
                    n.movement = tipo_ai::NPC_ATACA_NPC;
                }
            }
            self.familiar_sumar_exp(ui, dano);
            if self.npcs[v as usize].stats.min_hp < 1 {
                self.muere_npc(v, ui);
            }
        }
    }

    // ------------------------------------------------------------------ ganchos de combate

    /// Gancho de `NpcDañoNpc`: el familiar `atacante` hizo `dano` a un NPC.
    pub fn familiar_dano_hecho(&mut self, atacante: i16, dano: i32) {
        if !self.opts.familiares || dano <= 0 {
            return;
        }
        if let Some(ui) = self.duenio_familiar(atacante) {
            self.familiar_sumar_exp(ui, dano);
        }
    }

    /// Suma experiencia y sube de nivel.
    pub fn familiar_sumar_exp(&mut self, ui: i16, cant: i32) {
        let mut subio = false;
        {
            let f = &mut self.users[ui as usize].familiar;
            if f.tipo == 0 || f.nivel >= NIVEL_MAX {
                return;
            }
            f.exp = f.exp.saturating_add(cant.max(0));
            while f.nivel < NIVEL_MAX && f.exp >= exp_siguiente(f.nivel) {
                f.exp -= exp_siguiente(f.nivel);
                f.nivel += 1;
                subio = true;
            }
            if f.nivel >= NIVEL_MAX {
                f.exp = 0;
            }
        }
        if !subio {
            return;
        }
        let st = self.stats_familiar(ui);
        let (nivel, nombre, ni) = {
            let f = &mut self.users[ui as usize].familiar;
            f.min_hp = st.max_hp;
            (f.nivel, f.nombre.clone(), f.npc)
        };
        if ni > 0 && self.npc_familiar_valido(ui) {
            let n = &mut self.npcs[ni as usize];
            n.stats.max_hp = st.max_hp;
            n.stats.min_hp = st.max_hp;
            n.stats.min_hit = st.min_hit;
            n.stats.max_hit = st.max_hit;
            n.stats.def = st.def;
            n.poder_ataque = st.ataque;
            n.poder_evasion = st.evasion;
            let ci = n.ch.char_index;
            self.send_data(SendTarget::ToNPCArea, ni, &chat_over_head("¡Nivel!", ci, VB_WHITE));
        }
        self.msg_familiar(ui, &format!("¡{nombre} subió al nivel {nivel}! Ahora tiene {} de vida.", st.max_hp));
    }

    /// Gancho de `MuereNpc`: si era un familiar, queda incapacitado.
    pub fn familiar_npc_muerto(&mut self, ni: i16) {
        if !self.opts.familiares {
            return;
        }
        let Some(ui) = self.duenio_familiar(ni) else { return };
        let f = &mut self.users[ui as usize].familiar;
        f.npc = 0;
        f.min_hp = 0;
        f.muerto = true;
        f.volver = false;
        let n = f.nombre.clone();
        self.msg_familiar(ui, &format!("{n} fue incapacitado. Llévalo lo antes posible a la Veterinaria para que lo cure."));
        self.enviar_panel_familiar(ui, false);
    }

    /// Gancho de `AllMascotasAtacanUser`: el familiar de `maestro` defiende contra `victima`
    /// (la IA de `SeguirAgresor` decide si puede, según el bando y el seguro).
    pub fn familiar_defiende(&mut self, maestro: i16, victima: i16) {
        if !self.opts.familiares || maestro <= 0 || !self.npc_familiar_valido(maestro) {
            return;
        }
        let ni = self.users[maestro as usize].familiar.npc;
        let n = &mut self.npcs[ni as usize];
        n.flags.attacked_by = victima;
        n.movement = tipo_ai::NPC_DEFENSA;
        n.hostile = 1;
    }

    /// Click derecho (doble clic) sobre un NPC: si es una criatura atacable y el familiar está,
    /// lo manda a atacarla. `true` si lo mandó.
    pub fn familiar_mandar_atacar(&mut self, ui: i16, t: i16) -> bool {
        if !self.opts.familiares || !self.npc_familiar_valido(ui) {
            return false;
        }
        let ni = self.users[ui as usize].familiar.npc;
        let ok = self.objetivo_valido(ni, t) && self.npcs[t as usize].hostile != 0 && self.npcs[t as usize].comercia == 0;
        if !ok {
            return false;
        }
        if distancia(self.npcs[t as usize].pos, self.npcs[ni as usize].pos) > DISTANCIA_PELEA + 5 {
            self.msg_familiar(ui, "Tu familiar está demasiado lejos de esa criatura.");
            return true;
        }
        self.familiar_atacar(ni, t);
        let (n, c) = (self.users[ui as usize].familiar.nombre.clone(), self.npcs[t as usize].name.clone());
        self.msg_familiar(ui, &format!("{n} ataca a {c}."));
        true
    }

    // ------------------------------------------------------------------ curar y revivir

    /// Doble clic en la Veterinaria: revive o cura al familiar. `true` si el personaje tiene
    /// familiar (la veterinaria ya habló).
    pub fn familiar_veterinaria(&mut self, ui: i16, npc_char: i16) -> bool {
        if !self.opts.familiares || self.users[ui as usize].familiar.tipo == 0 {
            return false;
        }
        self.sincronizar_familiar(ui);
        let max = self.stats_familiar(ui).max_hp;
        let f = &mut self.users[ui as usize].familiar;
        let (dice, aviso) = if f.muerto {
            f.muerto = false;
            f.min_hp = max;
            ("Listo, tu familiar está de pie otra vez.", Some("¡Tu familiar ha sido resucitado!"))
        } else if f.min_hp < max {
            f.min_hp = max;
            ("Listo, tu familiar está como nuevo.", Some("¡Tu familiar ha sido curado!"))
        } else {
            ("Tu familiar está sano.", None)
        };
        let ni = f.npc;
        if ni > 0 && self.npc_familiar_valido(ui) {
            self.npcs[ni as usize].stats.min_hp = max;
        }
        self.write(ui, &chat_over_head(dice, npc_char, VB_WHITE));
        if let Some(a) = aviso {
            self.msg_familiar(ui, a);
        }
        self.enviar_panel_familiar(ui, false);
        true
    }

    /// Hechizo con `ResucitaFamiliar=1` (79 "Resucitar familiar o mascota") sobre un usuario
    /// (o uno mismo): revive a su familiar con la mitad de la vida.
    pub fn familiar_hechizo_resucitar(&mut self, ui: i16, uh: i16) -> VbResult<()> {
        let tu = match self.users[ui as usize].flags.target_user {
            0 => ui,
            t => t,
        };
        if !self.users.get(tu as usize).is_some_and(|u| u.flags.user_logged) {
            self.write_console_msg(1, ui, "Este hechizo actúa solo sobre usuarios.", font::INFO);
            return Ok(());
        }
        if distancia(self.users[tu as usize].pos, self.users[ui as usize].pos) > 10 {
            self.write_console_msg(1, ui, "Estas demasiado lejos para lanzar este hechizo.", font::WARNING);
            return Ok(());
        }
        let tu_nombre = self.users[tu as usize].name.clone();
        if self.users[tu as usize].familiar.tipo == 0 {
            self.write_console_msg(1, ui, &format!("¡{tu_nombre} no tiene familiar!"), font::INFO);
            return Ok(());
        }
        if !self.users[tu as usize].familiar.muerto {
            self.write_console_msg(1, ui, "Ese familiar no necesita ser resucitado.", font::INFO);
            return Ok(());
        }
        let sp = self.data.spells.get(uh as i32)?.clone();
        let max = self.stats_familiar(tu).max_hp;
        {
            let f = &mut self.users[tu as usize].familiar;
            f.muerto = false;
            f.min_hp = (max / 2).max(1);
        }
        self.decir_palabras_magicas(&sp.palabras_magicas, ui);
        let ci = self.users[tu as usize].ch.char_index;
        if sp.fx_grh > 0 {
            self.send_data(SendTarget::ToPCArea, tu, &ServerPacket::CreateFX { char_index: ci, fx: sp.fx_grh, fx_loops: sp.loops as i16 });
        }
        let p = self.users[tu as usize].pos;
        if sp.wav > 0 {
            self.play_wave_pc_area(tu, crate::send::to_u8(sp.wav as i32), p.x, p.y);
        }
        {
            let st = &mut self.users[ui as usize].stats;
            st.min_man = (st.min_man - sp.mana_requerido).max(0);
            st.min_sta = (st.min_sta - sp.sta_requerido).max(0);
        }
        self.subir_skill(ui, ao_data::consts::skill::MAGIA)?;
        self.write_update_user_stats(ui)?;
        if tu == ui {
            self.msg_familiar(ui, "Has resucitado tu familiar.");
        } else {
            let yo = self.users[ui as usize].name.clone();
            self.write_console_msg(1, ui, &format!("Has resucitado al familiar de {tu_nombre}."), font::INFO);
            self.msg_familiar(tu, &format!("{yo} ha resucitado tu familiar."));
        }
        self.msg_familiar(tu, "¡Tu familiar ha sido resucitado!");
        self.enviar_panel_familiar(tu, false);
        Ok(())
    }

    // ------------------------------------------------------------------ comando y panel

    /// `/FAMILIAR [INVOCAR|RETIRAR|NOMBRE n|TIPO n]` del cliente nuevo. Sin argumentos abre el
    /// panel (o escribe el estado si el cliente no lo tiene).
    pub fn familiar_comando(&mut self, ui: i16, args: &str) {
        if !self.opts.familiares {
            self.info(ui, NO_HABILITADO);
            return;
        }
        let (sub, resto) = match args.trim().split_once(' ') {
            Some((s, r)) => (s.to_uppercase(), r.trim()),
            None => (args.trim().to_uppercase(), ""),
        };
        if self.users[ui as usize].flags.muerto != 0 && !sub.is_empty() {
            self.msg_familiar(ui, "Estás muerto.");
            return;
        }
        match sub.as_str() {
            "" => {
                if self.cliente_con_panel_familiar(ui) {
                    self.enviar_panel_familiar(ui, true);
                } else {
                    let t = self.texto_estado_familiar(ui);
                    self.msg_familiar(ui, &t);
                }
            }
            "INVOCAR" | "LLAMAR" => self.familiar_empezar_invocacion(ui),
            "RETIRAR" => self.familiar_retirar_pedido(ui),
            "NOMBRE" => self.familiar_nombre(ui, resto),
            "TIPO" => self.familiar_tipo(ui, resto),
            _ => self.msg_familiar(ui, "Uso: /FAMILIAR [INVOCAR | RETIRAR | NOMBRE nombre | TIPO criatura]"),
        }
    }

    fn familiar_nombre(&mut self, ui: i16, nombre: &str) {
        let f = &self.users[ui as usize].familiar;
        if f.tipo == 0 {
            self.msg_familiar(ui, "No tienes familiar.");
            return;
        }
        if f.nombre_elegido {
            self.msg_familiar(ui, "Tu familiar ya tiene nombre: no se puede cambiar.");
            return;
        }
        let limpio: String = nombre.split_whitespace().collect::<Vec<_>>().join(" ");
        let tuyo = self.users[ui as usize].name.to_lowercase();
        if !nombre_valido(&limpio) || limpio.to_lowercase() == tuyo {
            self.msg_familiar(ui, "Nombre del familiar inválido: sólo letras y espacios, hasta 20, y distinto del tuyo.");
            return;
        }
        let ni = f.npc;
        {
            let f = &mut self.users[ui as usize].familiar;
            f.nombre = limpio.clone();
            f.nombre_elegido = true;
        }
        if ni > 0 && self.npc_familiar_valido(ui) {
            self.npcs[ni as usize].name = limpio.clone();
        }
        self.msg_familiar(ui, &format!("Tu familiar ahora se llama {limpio}."));
        self.enviar_panel_familiar(ui, false);
    }

    /// Cambiar de criatura: sólo con el familiar en nivel 1 y sin experiencia.
    fn familiar_tipo(&mut self, ui: i16, que: &str) {
        let tipos = tipos_de_clase(self.users[ui as usize].clase as u8);
        if tipos.is_empty() {
            self.msg_familiar(ui, "No tienes familiar.");
            return;
        }
        let nombres: Vec<String> = tipos.iter().map(|&t| self.base_familiar(t).nombre).collect();
        let q = que.trim().to_lowercase();
        let elegido = q
            .parse::<usize>()
            .ok()
            .and_then(|i| i.checked_sub(1))
            .filter(|&i| i < tipos.len())
            .or_else(|| (!q.is_empty()).then(|| nombres.iter().position(|n| n.to_lowercase().starts_with(&q))).flatten());
        let Some(i) = elegido else {
            let lista: Vec<String> = nombres.iter().enumerate().map(|(i, n)| format!("{} {n}", i + 1)).collect();
            self.msg_familiar(ui, &format!("Criaturas para tu clase: {}. Uso: /FAMILIAR TIPO número", lista.join(", ")));
            return;
        };
        let f = &self.users[ui as usize].familiar;
        if f.nivel > 1 || f.exp > 0 || f.muerto {
            self.msg_familiar(ui, "Sólo puedes cambiar de criatura con tu familiar en nivel 1, sin experiencia y sano.");
            return;
        }
        if f.tipo == tipos[i] {
            return;
        }
        let estaba = self.npc_familiar_valido(ui);
        self.retirar_familiar(ui);
        let base = self.base_familiar(tipos[i]);
        {
            let f = &mut self.users[ui as usize].familiar;
            f.tipo = tipos[i];
            f.min_hp = stats_nivel(&base, 1).max_hp;
            if !f.nombre_elegido {
                f.nombre = base.nombre.clone();
            }
        }
        if estaba {
            self.aparecer_familiar(ui, true);
        }
        self.msg_familiar(ui, &format!("Tu familiar ahora es un {}.", base.nombre.to_lowercase()));
        self.enviar_panel_familiar(ui, false);
    }

    fn cliente_con_panel_familiar(&self, ui: i16) -> bool {
        let u = &self.users[ui as usize];
        u.cliente_nuevo && u.cliente_nuevo_version >= PaqueteExtra::Familiar { abrir: false, info: InfoFamiliar::default() }.version_minima()
    }

    /// Lo que muestra el panel.
    pub fn info_familiar(&self, ui: i16) -> InfoFamiliar {
        let f = &self.users[ui as usize].familiar;
        if f.tipo == 0 {
            return InfoFamiliar::default();
        }
        let base = self.base_familiar(f.tipo);
        let st = stats_nivel(&base, f.nivel);
        let estado = if f.muerto {
            estado_familiar::MUERTO
        } else if f.invocando.is_some() {
            estado_familiar::INVOCANDO
        } else if self.npc_familiar_valido(ui) {
            estado_familiar::INVOCADO
        } else {
            estado_familiar::RETIRADO
        };
        let hp = if self.npc_familiar_valido(ui) { self.npcs[f.npc as usize].stats.min_hp.max(0) } else { f.min_hp };
        InfoFamiliar {
            estado,
            nombre: f.nombre.clone(),
            tipo: base.nombre,
            cuerpo: base.cuerpo,
            cabeza: base.cabeza,
            nivel: f.nivel,
            exp: f.exp,
            exp_siguiente: exp_siguiente(f.nivel),
            min_hp: hp,
            max_hp: st.max_hp,
            min_hit: st.min_hit,
            max_hit: st.max_hit,
            habilidad: habilidad(f.tipo).to_string(),
        }
    }

    /// Estado en una línea (para `/FAMILIAR` sin el panel).
    pub fn texto_estado_familiar(&self, ui: i16) -> String {
        let i = self.info_familiar(ui);
        if i.estado == estado_familiar::SIN_FAMILIAR {
            return "Sólo los magos, druidas y cazadores tienen familiar.".into();
        }
        let estado = match i.estado {
            estado_familiar::INVOCADO => "a tu lado",
            estado_familiar::INVOCANDO => "acudiendo",
            estado_familiar::MUERTO => "incapacitado (llévalo a la Veterinaria)",
            _ => "descansando",
        };
        format!(
            "{} ({}), nivel {}, vida {}/{}, golpe {}-{}, experiencia {}/{}: {estado}.",
            i.nombre, i.tipo, i.nivel, i.min_hp, i.max_hp, i.min_hit, i.max_hit, i.exp, i.exp_siguiente
        )
    }

    /// Manda el panel si el cliente lo entiende y algo cambió (o si hay que abrirlo).
    pub fn enviar_panel_familiar(&mut self, ui: i16, abrir: bool) {
        if !self.opts.familiares || !self.cliente_con_panel_familiar(ui) {
            return;
        }
        let info = self.info_familiar(ui);
        if !abrir && self.users[ui as usize].familiar.enviado.as_ref() == Some(&info) {
            return;
        }
        self.users[ui as usize].familiar.enviado = Some(info.clone());
        self.write_raw(ui, &PaqueteExtra::Familiar { abrir, info }.bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn charfile_ida_y_vuelta() {
        let f = Familiar {
            tipo: 128,
            nombre: "Chispa".into(),
            nombre_elegido: true,
            nivel: 12,
            exp: 345,
            min_hp: 99,
            muerto: false,
            ..Default::default()
        };
        let mut p = ProfileFile::parse("[INIT]\nClase=2\n[MASCOTAS]\nNroMascotas=0\n");
        f.escribir(&mut p);
        assert_eq!(Familiar::leer(&p), f);
        // Las secciones del VB6 quedan como estaban.
        assert_eq!(p.get("INIT", "Clase"), "2");
        assert_eq!(p.get("MASCOTAS", "NroMascotas"), "0");
        assert_eq!(Familiar::leer(&ProfileFile::parse("")), Familiar::default());
    }

    #[test]
    fn vida_hasta_550_en_el_50() {
        let b = BaseFamiliar { max_hp: 10, min_hit: 5, max_hit: 15, ataque: 20, evasion: 20, ..Default::default() };
        assert_eq!(stats_nivel(&b, 1).max_hp, 10);
        assert_eq!(stats_nivel(&b, 50).max_hp, 550);
        let mut prev = 0;
        for n in 1..=50 {
            let s = stats_nivel(&b, n);
            assert!(s.max_hp > prev && s.max_hit >= s.min_hit);
            prev = s.max_hp;
        }
        assert_eq!(exp_siguiente(1), 20);
        assert_eq!(exp_siguiente(NIVEL_MAX), 0);
        assert!(nombre_valido("Chispa") && !nombre_valido("") && !nombre_valido("x1") && !nombre_valido(&"a".repeat(21)));
        assert_eq!(tipos_de_clase(class::MAGO)[0], NPC_ELEMENTAL_FUEGO);
        assert!(tipos_de_clase(class::GUERRERO).is_empty());
    }
}

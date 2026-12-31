//! D-627 (P-292): las habilidades de las clases guerreras. Son hechizos con `EsperaMs`: se usan sobre uno mismo, no
//! gastan maná (cuestan vida o energía) y hacen algo por unos segundos, casi siempre a cambio de algo.
//!
//! Una por vez: entre dos cualesquiera pasan [`ESPERA_COMUN_MS`], más que lo que dura la más larga. La única que no
//! espera es la que suelta de la parálisis, que corta a la que estaba.
//!
//! Los porcentajes no se copian: salen siempre del hechizo activo. Nada de esto toca fuerza, agilidad ni los intervalos
//! de ataque, así que las pociones y el ataque continuo siguen igual.

use crate::send::{font, Datos, SendTarget};
use crate::world::World;
use ao_data::consts::player_type;
use ao_data::spells::{Habilidad, Hechizo};
use ao_protocol::extra::VERSION_HABILIDAD;
use ao_protocol::{PaqueteExtra, ServerPacket};
use vb6compat::VbResult;

/// Entre una habilidad y otra.
pub const ESPERA_COMUN_MS: u32 = 10_000;
/// Una habilidad no lleva un golpe a un jugador más allá de esta parte de su vida máxima: si no, con el golpe subido
/// varias clases matarían de uno solo.
pub const TOPE_GOLPE_PCT: i32 = 85;
/// Contra las criaturas la suba de daño vale una de estas partes, para que no se suba de nivel más rápido.
pub const PARTE_CRIATURAS: i32 = 3;
/// La puntería que siempre queda, como en `ProbExito`.
const PUNTERIA_MINIMA: i32 = 10;
/// Con el macro apretado el aviso de cuánto falta sale una vez por segundo.
const AVISO_MS: u32 = 1000;

/// Lo que tiene en marcha un personaje. Las esperas siguen al salir y volver a entrar ([`World::esperas_habilidad`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EstadoHabilidades {
    /// El hechizo activo. 0: ninguno.
    pub activa: i16,
    pub hasta: u32,
    /// Ataques que le quedan sin fallar.
    pub aciertos: u8,
    pub esperas: Esperas,
    pub(crate) avisado: Option<u32>,
}

/// Cuándo se puede usar cualquiera, y cada una.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Esperas {
    pub comun: Option<u32>,
    pub propias: Vec<(i16, u32)>,
    /// D-637: desde cuándo puede tirar otro hechizo que daña en área.
    pub area: Option<u32>,
}

/// Lo que falta para `hasta`, en ms.
pub(crate) fn falta(hasta: u32, ahora: u32) -> u32 {
    (hasta.wrapping_sub(ahora) as i32).max(0) as u32
}

impl Esperas {
    fn de(&self, hechizo: i16, ahora: u32) -> u32 {
        self.propias.iter().find(|e| e.0 == hechizo).map_or(0, |e| falta(e.1, ahora))
    }

    fn comun(&self, ahora: u32) -> u32 {
        self.comun.map_or(0, |t| falta(t, ahora))
    }

    fn sin_vencidas(mut self, ahora: u32) -> Self {
        self.propias.retain(|e| falta(e.1, ahora) > 0);
        self.comun = self.comun.filter(|&t| falta(t, ahora) > 0);
        self.area = self.area.filter(|&t| falta(t, ahora) > 0);
        self
    }

    fn vacias(&self) -> bool {
        self.comun.is_none() && self.area.is_none() && self.propias.is_empty()
    }
}

fn parte(de: i32, pct: i32) -> i32 {
    (de as i64 * pct as i64 / 100) as i32
}

impl World {
    /// El hechizo del casillero elegido, si es una habilidad.
    pub(crate) fn habilidad_elegida(&self, ui: i16) -> Option<i16> {
        let u = &self.users[ui as usize];
        let uh = u.stats.hechizo(u.flags.hechizo as i32).ok()?;
        self.es_habilidad(uh).then_some(uh)
    }

    pub(crate) fn es_habilidad(&self, hechizo: i16) -> bool {
        self.opts.habilidades && hechizo > 0 && self.data.spells.get(hechizo as i32).is_ok_and(Hechizo::es_habilidad)
    }

    /// Lo que hace la que tiene activa.
    fn habilidad(&self, ui: i16) -> Option<Habilidad> {
        let e = &self.users[ui as usize].habilidades;
        if e.activa == 0 || falta(e.hasta, self.get_tick_count()) == 0 {
            return None;
        }
        Some(self.data.spells.get(e.activa as i32).ok()?.habilidad)
    }

    /// Por qué no puede usarla ahora.
    fn habilidad_no(&self, ui: i16, uh: i16, sp: &Hechizo) -> Option<String> {
        let ahora = self.get_tick_count();
        let u = &self.users[ui as usize];
        let (f, st, a) = (&u.flags, &u.stats, &sp.habilidad);
        let suelta = sp.remover_paralisis == 1;
        let atado = f.paralizado == 1;
        let segundos = |ms: u32| ms.div_ceil(1000);
        let (propia, comun) = (u.habilidades.esperas.de(uh, ahora), u.habilidades.esperas.comun(ahora));
        let no = if f.muerto == 1 {
            "¡¡Estás muerto!!"
        } else if f.meditando {
            "Estás meditando."
        } else if f.descansar {
            "Estás descansando."
        } else if !f.modo_combate {
            "Tenés que estar en modo combate para usar una habilidad."
        } else if self.battle_partida_parada(ui) {
            "Esperá a que empiece la pelea."
        } else if propia > 0 {
            return Some(format!("Podés volver a usar {} en {} s.", sp.nombre, segundos(propia)));
        } else if comun > 0 && !suelta {
            return Some(format!("Tomate un respiro: {} s para usar otra habilidad.", segundos(comun)));
        } else if suelta && !atado {
            "No hay nada de qué soltarse: te podés mover."
        } else if a.cura_pct > 0 && st.min_hp >= st.max_hp && !(sp.cura_veneno == 1 && f.envenenado != 0) {
            "Ya tenés toda la vida."
        } else if st.min_hp as i32 <= parte(st.max_hp as i32, a.vida_pct) {
            "No te queda vida para eso."
        } else if (st.min_sta as i32) < parte(st.max_sta as i32, a.energia_pct) {
            "Estás muy cansado para eso."
        } else {
            return None;
        };
        Some(no.into())
    }

    /// Usa la habilidad `uh` de su libro. Si algo no se cumple avisa y no cobra nada.
    pub(crate) fn usar_habilidad(&mut self, ui: i16, uh: i16) -> VbResult<()> {
        let sp = self.data.spells.get(uh as i32)?.clone();
        let ahora = self.get_tick_count();
        if let Some(m) = self.habilidad_no(ui, uh, &sp) {
            let e = &mut self.users[ui as usize].habilidades;
            if e.avisado.map_or(true, |t| ahora.wrapping_sub(t) >= AVISO_MS) {
                e.avisado = Some(ahora);
                self.write_console_msg(1, ui, &m, font::INFO);
            }
            return Ok(());
        }
        let a = sp.habilidad;
        {
            let u = &mut self.users[ui as usize];
            u.stats.min_hp -= parte(u.stats.max_hp as i32, a.vida_pct) as i16;
            u.stats.min_sta -= parte(u.stats.max_sta as i32, a.energia_pct) as i16;
            (u.flags.target_user, u.flags.target_npc) = (ui, 0);
        }
        if self.users[ui as usize].flags.admin_invisible != 1 {
            self.hacer_visible(ui);
            self.users[ui as usize].flags.invisible_arcana = false;
        }
        self.info_hechizo(ui)?;
        if sp.remover_paralisis == 1 {
            self.soltarse(ui, a.pausa_ms);
        }
        if sp.cura_veneno == 1 {
            self.users[ui as usize].flags.envenenado = 0;
        }
        if a.cura_pct > 0 {
            let mas = parte(self.users[ui as usize].stats.max_hp as i32, a.cura_pct);
            self.vida_de_habilidad(ui, mas);
        }
        {
            let u = &mut self.users[ui as usize];
            let e = &mut u.habilidades;
            if a.efecto_ms > 0 {
                (e.activa, e.hasta, e.aciertos) = (uh, ahora.wrapping_add(a.efecto_ms as u32), a.aciertos);
            }
            e.esperas = std::mem::take(&mut e.esperas).sin_vencidas(ahora);
            e.esperas.propias.retain(|x| x.0 != uh);
            e.esperas.propias.push((uh, ahora.wrapping_add(a.espera_ms as u32)));
            e.esperas.comun = Some(ahora.wrapping_add(ESPERA_COMUN_MS));
            (u.flags.target_user, u.flags.hechizo) = (0, 0);
        }
        self.enviar_habilidad(ui, uh);
        self.write_update_user_stats(ui)
    }

    fn soltarse(&mut self, ui: i16, pausa_ms: i32) {
        let u = &mut self.users[ui as usize];
        (u.flags.paralizado, u.flags.inmovilizado, u.counters.paralisis) = (0, 0, 0);
        self.empezar_pausa(ui, pausa_ms as u32);
        self.write(ui, &ServerPacket::ParalizeOK);
    }

    pub(crate) fn vida_de_habilidad(&mut self, ui: i16, mas: i32) {
        let mas = self.battle_cura_por_clase(ui, mas);
        let st = &mut self.users[ui as usize].stats;
        let antes = st.min_hp;
        if antes < 1 || antes >= st.max_hp {
            return;
        }
        st.min_hp = (antes as i32 + mas).min(st.max_hp as i32) as i16;
        let curo = (st.min_hp - antes) as i32;
        self.battle_ayuda(ui, ui, curo);
        self.write_update_hp(ui);
    }

    // ------------------------------------------------------------------ en el golpe

    /// ¿Su próximo ataque no puede fallar?
    pub(crate) fn golpe_seguro(&self, ui: i16) -> bool {
        self.users[ui as usize].habilidades.aciertos > 0 && self.habilidad(ui).is_some()
    }

    /// La puntería contra `vic`, si la está esquivando.
    pub(crate) fn con_esquiva(&self, vic: i16, prob: i32) -> i32 {
        match self.habilidad(vic).map_or(0, |a| a.esquiva_pct) {
            0 => prob,
            e => (prob - e).max(PUNTERIA_MINIMA.min(prob)),
        }
    }

    /// Lo que cambia su golpe, en %. Si es de los que no fallan, gasta uno.
    fn cambio_del_golpe(&mut self, ui: i16) -> i32 {
        let Some(a) = self.habilidad(ui) else { return 0 };
        if a.aciertos > 0 {
            let e = &mut self.users[ui as usize].habilidades;
            if e.aciertos == 0 {
                return 0; // Ya los usó: el golpe es el de siempre, pero lo que paga a cambio sigue.
            }
            e.aciertos -= 1;
            let activa = e.activa;
            self.enviar_habilidad(ui, activa);
        }
        a.golpe_pct
    }

    /// El golpe de `att` a `vic`, y sobre cuánto se calcula la puñalada (sin la suba: no se multiplican).
    pub(crate) fn habilidad_golpe(&mut self, att: i16, vic: i16, dano: i32) -> (i32, i32) {
        let normal = self.dano_recibido(vic, dano);
        match self.cambio_del_golpe(att) {
            0 => (normal, normal),
            p if p < 0 => {
                let menos = (normal + parte(normal, p)).max(1.min(normal));
                (menos, menos)
            }
            p => {
                let tope = parte(self.users[vic as usize].stats.max_hp as i32, TOPE_GOLPE_PCT);
                ((normal + parte(normal, p)).min(tope.max(normal)), normal)
            }
        }
    }

    /// El golpe de `ui` a una criatura.
    pub(crate) fn habilidad_golpe_npc(&mut self, ui: i16, dano: i32) -> i32 {
        let p = self.cambio_del_golpe(ui);
        let p = if p > 0 { p / PARTE_CRIATURAS } else { p };
        (dano + parte(dano, p)).max(1.min(dano))
    }

    /// Lo que le entra a `vic` de un golpe o un hechizo.
    pub(crate) fn dano_recibido(&self, vic: i16, dano: i32) -> i32 {
        match self.habilidad(vic).map_or(0, |a| a.defensa_pct) {
            0 => dano,
            _ if dano <= 0 => dano,
            d => (dano - parte(dano, d)).max(1),
        }
    }

    /// `ui` le sacó `dano` de vida a alguien con el arma.
    pub(crate) fn robar_vida(&mut self, ui: i16, dano: i32) {
        let p = self.habilidad(ui).map_or(0, |a| a.robo_vida_pct);
        if p > 0 && dano > 0 {
            self.vida_de_habilidad(ui, parte(dano, p));
        }
    }

    // ------------------------------------------------------------------ cuándo termina

    /// En cada paso del personaje: si se le terminó, le avisa.
    pub(crate) fn vencer_habilidad(&mut self, ui: i16) {
        let e = &self.users[ui as usize].habilidades;
        if e.activa != 0 && falta(e.hasta, self.get_tick_count()) == 0 {
            let nombre = self.data.spells.get(e.activa as i32).map_or(String::new(), |h| h.nombre.clone());
            self.cortar_habilidad(ui);
            self.write_console_msg(2, ui, &format!("{nombre}: se te pasó el efecto."), font::INFO);
        }
    }

    /// Le saca lo que tenga activo. Las esperas siguen.
    pub(crate) fn cortar_habilidad(&mut self, ui: i16) {
        let e = &mut self.users[ui as usize].habilidades;
        e.aciertos = 0;
        let era = std::mem::take(&mut e.activa);
        if era != 0 {
            self.enviar_habilidad(ui, era);
        }
    }

    /// Como si no hubiera usado ninguna: al empezar un duelo, un torneo o una ronda.
    pub(crate) fn limpiar_habilidades(&mut self, ui: i16) {
        let e = std::mem::take(&mut self.users[ui as usize].habilidades);
        if e.activa != 0 || !e.esperas.vacias() {
            self.enviar_habilidad(ui, 0);
        }
        if e.esperas.area.is_some() {
            self.enviar_espera_de_area(ui);
        }
    }

    /// Al salir del juego.
    pub(crate) fn guardar_esperas_habilidad(&mut self, ui: i16) {
        let ahora = self.get_tick_count();
        self.esperas_habilidad = std::mem::take(&mut self.esperas_habilidad)
            .into_iter()
            .map(|(n, e)| (n, e.sin_vencidas(ahora)))
            .filter(|(_, e)| !e.vacias())
            .collect();
        let u = &mut self.users[ui as usize];
        let e = std::mem::take(&mut u.habilidades).esperas.sin_vencidas(ahora);
        if !e.vacias() {
            self.esperas_habilidad.insert(u.name.to_uppercase(), e);
        }
    }

    /// Al entrar.
    pub(crate) fn devolver_esperas_habilidad(&mut self, ui: i16) {
        let Some(e) = self.esperas_habilidad.remove(&self.users[ui as usize].name.to_uppercase()) else { return };
        let e = e.sin_vencidas(self.get_tick_count());
        let cuales: Vec<i16> = e.propias.iter().map(|x| x.0).collect();
        self.users[ui as usize].habilidades.esperas = e;
        for h in cuales {
            self.enviar_habilidad(ui, h);
        }
        if self.users[ui as usize].habilidades.esperas.area.is_some() {
            self.enviar_espera_de_area(ui);
        }
    }

    /// Cómo está `hechizo` (0: todas en cero). Las esperas, sólo para el dueño.
    fn paquete_habilidad(&self, ui: i16, hechizo: i16, suya: bool) -> Vec<u8> {
        let ahora = self.get_tick_count();
        let u = &self.users[ui as usize];
        let e = &u.habilidades;
        let queda = if hechizo != 0 && e.activa == hechizo { falta(e.hasta, ahora) } else { 0 };
        let defensa = self.data.spells.get(hechizo as i32).map_or(0, |h| h.habilidad.defensa_pct) as i8;
        PaqueteExtra::Habilidad {
            char_index: u.ch.char_index,
            hechizo,
            queda_ms: queda as i32,
            aciertos: if queda > 0 { e.aciertos } else { 0 },
            defensa: if queda > 0 { defensa } else { 0 },
            espera_ms: if suya { e.esperas.de(hechizo, ahora) as i32 } else { 0 },
            comun_ms: if suya { e.esperas.comun(ahora) as i32 } else { 0 },
        }
        .bytes()
    }

    fn entiende_habilidades(&self, ui: i16) -> bool {
        let u = &self.users[ui as usize];
        u.cliente_nuevo && u.cliente_nuevo_version >= VERSION_HABILIDAD
    }

    fn gm_escondido(&self, ui: i16) -> bool {
        let f = &self.users[ui as usize].flags;
        f.privilegios > player_type::USER && f.admin_invisible == 1
    }

    /// Le avisa al dueño y a los que lo ven: el rival tiene que saber que bajó la guardia.
    fn enviar_habilidad(&mut self, ui: i16, hechizo: i16) {
        if self.entiende_habilidades(ui) {
            let mio = self.paquete_habilidad(ui, hechizo, true);
            self.write_raw(ui, &mio);
        }
        if !self.gm_escondido(ui) {
            let ajeno = self.paquete_habilidad(ui, hechizo, false);
            self.send_datos(SendTarget::ToPCAreaButIndex, ui, Datos::PorVersion { version: VERSION_HABILIDAD, nuevo: &ajeno, viejo: &[] });
        }
    }

    /// Al aparecer `ui` en la pantalla de `para`.
    pub(crate) fn write_habilidad(&mut self, para: i16, ui: i16) {
        if para != ui && self.habilidad(ui).is_some() && !self.gm_escondido(ui) && self.entiende_habilidades(para) {
            let b = self.paquete_habilidad(ui, self.users[ui as usize].habilidades.activa, false);
            self.write_raw(para, &b);
        }
    }
}

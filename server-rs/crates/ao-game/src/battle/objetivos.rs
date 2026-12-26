//! Lo que se disputa en los eventos (PLAN-BATTLEMAP 3.2, D-517): las dos banderas y la zona de la
//! colina. `partidas.rs` lleva la partida; acá se decide quién agarra, pierde o entrega una bandera
//! y de quién es la zona.
//!
//! Una bandera se agarra, se entrega y se devuelve **pasando al lado** (a una baldosa): si hubiera
//! que pisarla, alcanzaría con pararse encima para que nadie la toque.

use super::partidas::{Fase, Partida, COLOR};
use super::stats::Dato;
use super::Battle;
use crate::inv::Obj;
use crate::send::font;
use crate::world::World;
use ao_data::battle::BattleDat;
use ao_data::maps::WorldPos;
use ao_protocol::battle::{bandera, zona, EstadoBandera, Modo};
use ao_protocol::PaqueteExtra;
use std::sync::Arc;
use vb6compat::VbResult;

/// Hasta a cuántas baldosas del que cae puede quedar la bandera.
const LEJOS: i16 = 4;
/// Cada cuánto se le repite al que llegó con la bandera que falta la suya.
const REPETIR_MS: u32 = 10_000;

/// Dónde está la bandera de un equipo.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Bandera {
    #[default]
    EnSuBase,
    /// La lleva uno del otro equipo (nombre en mayúsculas).
    Llevada(String),
    /// En el piso, desde cuándo.
    Caida { x: i16, y: i16, desde: u32 },
}

/// De quién es la colina.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Zona {
    #[default]
    Libre,
    De(usize),
    Disputada,
}

/// Con cuántos de cada equipo adentro es de quién.
fn de_quien(adentro: [i32; 2]) -> Zona {
    match adentro {
        [0, 0] => Zona::Libre,
        [_, 0] => Zona::De(0),
        [0, _] => Zona::De(1),
        _ => Zona::Disputada,
    }
}

fn al_lado(a: (i16, i16), b: (i16, i16)) -> bool {
    (a.0 - b.0).abs() <= 1 && (a.1 - b.1).abs() <= 1
}

impl Battle {
    /// La bandera que lleva encima ese personaje: 0 ninguna, 1 la azul, 2 la roja.
    pub fn bandera_de(&self, clave: &str) -> u8 {
        let lleva = |b: &Bandera| matches!(b, Bandera::Llevada(n) if n == clave);
        let e = self.partidas.iter().find_map(|p| p.banderas.iter().position(lleva));
        e.map_or(0, |e| e as u8 + 1)
    }
}

impl World {
    /// La partida `id` si es de `modo` y se está peleando.
    fn battle_en_juego(&self, id: u32, modo: Modo) -> Option<(Partida, Arc<BattleDat>)> {
        let b = self.battle.as_ref()?;
        let p = b.partida(id).filter(|p| p.modo == modo && p.fase == Fase::Pelea)?;
        Some((p.clone(), b.datos.clone()))
    }

    pub(crate) fn battle_lleva_bandera(&self, ui: i16) -> u8 {
        let Some(b) = self.battle.as_ref().filter(|b| !b.partidas.is_empty()) else { return 0 };
        b.bandera_de(&self.users[ui as usize].name.to_uppercase())
    }

    /// Antes de hacer invisible u ocultar a `tu`: si lleva la bandera no se puede, y se le avisa a
    /// `ui`, que es el que lo intenta.
    pub(crate) fn battle_a_la_vista(&mut self, ui: i16, tu: i16) -> bool {
        let lleva = self.battle_lleva_bandera(tu) > 0;
        if lleva {
            self.write_console_msg(1, ui, "El que lleva la bandera no puede hacerse invisible ni ocultarse.", font::INFO);
        }
        lleva
    }

    /// `ui` dio un paso: puede haber quedado al lado de una bandera.
    pub(crate) fn battle_al_moverse(&mut self, ui: i16) -> VbResult<()> {
        let hay = self.battle.as_ref().is_some_and(|b| b.partidas.iter().any(|p| p.modo == Modo::Bandera));
        match self.battle_partida_de(ui).filter(|_| hay) {
            Some(id) => self.battle_tocar_banderas(id, ui),
            None => Ok(()),
        }
    }

    pub(super) fn battle_tocar_banderas(&mut self, id: u32, ui: i16) -> VbResult<()> {
        let Some((p, datos)) = self.battle_en_juego(id, Modo::Bandera) else { return Ok(()) };
        let mapa = datos.lugares(p.modo)[p.sala].mapa;
        let bases = datos.estandartes.bases[p.sala];
        let u = &self.users[ui as usize];
        let (pos, clave) = ((u.pos.x, u.pos.y), u.name.to_uppercase());
        if u.flags.muerto == 1 || u.pos.map != mapa {
            return Ok(());
        }
        let Some(m) = p.miembro(&clave).filter(|m| !m.se_fue) else { return Ok(()) };
        let (yo, otro) = (m.equipo, 1 - m.equipo);
        // La del rival, de su base o del piso.
        let de_donde = match p.banderas[otro] {
            Bandera::EnSuBase => Some(bases[otro]),
            Bandera::Caida { x, y, .. } => Some((x, y)),
            Bandera::Llevada(_) => None,
        };
        if de_donde.is_some_and(|d| al_lado(pos, d)) {
            self.battle_agarrar(id, ui, otro)?;
        }
        // La propia, si está tirada.
        if matches!(p.banderas[yo], Bandera::Caida { x, y, .. } if al_lado(pos, (x, y))) {
            self.battle_a_su_base(id, yo)?;
            self.battle_anotar_bandera(id, ui, Dato::Devueltas, datos.estandartes.devolver, "recuperó la bandera de su equipo");
            self.battle_avisar_partida(id, &format!("{} recuperó la bandera del equipo {}.", m.nombre, COLOR[yo]));
        }
        // Entregarla.
        let Some((p, _)) = self.battle_en_juego(id, Modo::Bandera) else { return Ok(()) };
        if p.banderas[otro] != Bandera::Llevada(clave) || !al_lado(pos, bases[yo]) {
            return Ok(());
        }
        if p.banderas[yo] != Bandera::EnSuBase {
            let ahora = self.get_tick_count();
            if p.falta_la_propia.map_or(true, |t| ahora.wrapping_sub(t) >= REPETIR_MS) {
                self.battle_con_partida(id, |p| p.falta_la_propia = Some(ahora));
                self.write_console_msg(1, ui, "Para anotar, la bandera de tu equipo tiene que estar en su lugar.", font::GUILD);
            }
            return Ok(());
        }
        self.battle_con_partida(id, |p| p.puntos[yo] += 1);
        self.battle_a_su_base(id, otro)?;
        self.battle_avisar_adorno(ui);
        self.battle_anotar_bandera(id, ui, Dato::Capturas, datos.estandartes.capturar, "capturó una bandera");
        let Some((p, _)) = self.battle_en_juego(id, Modo::Bandera) else { return Ok(()) };
        let texto = format!(
            "¡{} llevó la bandera del equipo {} a su base! Van azul {} y rojo {}.",
            p.miembro(&self.users[ui as usize].name.to_uppercase()).map_or("", |m| m.nombre.as_str()),
            COLOR[otro],
            p.puntos[0],
            p.puntos[1]
        );
        self.battle_avisar_partida(id, &texto);
        Ok(())
    }

    /// Cuenta la jugada y la paga, con el tope del día (si no, dos amigos podrían pasarse la tarde
    /// tirando y recuperando la misma bandera).
    fn battle_anotar_bandera(&mut self, id: u32, ui: i16, d: Dato, monedas: i32, motivo: &str) {
        let clave = self.users[ui as usize].name.to_uppercase();
        self.battle_con_partida(id, |p| {
            if let Some(m) = p.miembro_mut(&clave) {
                *(if d == Dato::Capturas { &mut m.capturas } else { &mut m.devueltas }) += 1;
            }
        });
        self.battle_contar(ui, d, 1);
        if self.battle_jugador(ui).map_or(true, |j| j.congelado) {
            return;
        }
        let cobro = self.battle_dar_monedas(ui, monedas, motivo);
        if cobro > 0 {
            self.write_console_msg(1, ui, &format!("Ganaste {cobro} monedas."), font::GUILD);
            self.battle_mandar_barra(ui);
        }
    }

    /// `ui` se lleva la bandera del equipo `e`.
    fn battle_agarrar(&mut self, id: u32, ui: i16, e: usize) -> VbResult<()> {
        let Some((p, datos)) = self.battle_en_juego(id, Modo::Bandera) else { return Ok(()) };
        let mapa = datos.lugares(p.modo)[p.sala].mapa;
        match p.banderas[e] {
            Bandera::EnSuBase => self.battle_estandarte(&p, &datos, e, datos.estandartes.vacio)?,
            Bandera::Caida { x, y, .. } => self.erase_obj(1, mapa, x, y)?,
            Bandera::Llevada(_) => return Ok(()),
        }
        let nombre = self.users[ui as usize].name.clone();
        let clave = nombre.to_uppercase();
        self.battle_con_partida(id, |p| p.banderas[e] = Bandera::Llevada(clave));
        self.battle_cortar_proteccion(ui);
        self.hacer_visible(ui);
        self.battle_avisar_adorno(ui);
        self.battle_avisar_partida(id, &format!("{nombre} agarró la bandera del equipo {}.", COLOR[e]));
        self.write_console_msg(1, ui, "¡Tenés la bandera! Llevala al lado de la de tu equipo.", font::GUILD);
        self.battle_mandar_objetivo(id);
        Ok(())
    }

    /// El que llevaba una bandera cayó o se fue: queda en el piso, lo más cerca que se pueda.
    pub(super) fn battle_soltar_bandera(&mut self, id: u32, clave: &str, nombre: &str) -> VbResult<()> {
        let Some(b) = &self.battle else { return Ok(()) };
        let datos = b.datos.clone();
        let Some(p) = b.partida(id).cloned() else { return Ok(()) };
        let Some(e) = p.banderas.iter().position(|b| *b == Bandera::Llevada(clave.to_string())) else { return Ok(()) };
        let ui = self.usuario_conectado(clave);
        let mapa = datos.lugares(p.modo)[p.sala].mapa;
        let piso = if ui > 0 { self.battle_piso_libre(mapa, self.users[ui as usize].pos) } else { None };
        match piso {
            Some((x, y)) => {
                self.make_obj(Obj { obj_index: datos.estandartes.objs[e], amount: 1 }, mapa, x, y)?;
                let desde = self.get_tick_count();
                self.battle_con_partida(id, |p| p.banderas[e] = Bandera::Caida { x, y, desde });
                let t = format!("A {nombre} se le cayó la bandera del equipo {}: vuelve sola en {} segundos.", COLOR[e], datos.estandartes.vuelve_seg);
                self.battle_avisar_partida(id, &t);
                self.battle_mandar_objetivo(id);
            }
            None => self.battle_a_su_base(id, e)?,
        }
        if ui > 0 {
            self.battle_avisar_adorno(ui);
        }
        Ok(())
    }

    /// La baldosa más cercana sin nada en el piso y a la que se puede llegar.
    fn battle_piso_libre(&self, mapa: i16, pos: WorldPos) -> Option<(i16, i16)> {
        if pos.map != mapa {
            return None;
        }
        let sirve = |x: i16, y: i16| {
            self.in_map_bounds(mapa, x, y)
                && !self.hay_agua(mapa, x, y)
                && self.tile(mapa, x, y).is_ok_and(|t| t.blocked == 0 && t.obj_info.obj_index == 0)
        };
        (0..=LEJOS).find_map(|r| {
            let anillo = (-r..=r).flat_map(|dy| (-r..=r).map(move |dx| (dx, dy)));
            anillo.filter(|(dx, dy)| dx.abs().max(dy.abs()) == r).map(|(dx, dy)| (pos.x + dx, pos.y + dy)).find(|(x, y)| sirve(*x, *y))
        })
    }

    /// Pone `obj` en la base de la bandera `e`.
    fn battle_estandarte(&mut self, p: &Partida, datos: &BattleDat, e: usize, obj: i16) -> VbResult<()> {
        let mapa = datos.lugares(p.modo)[p.sala].mapa;
        let (x, y) = datos.estandartes.bases[p.sala][e];
        if self.tile(mapa, x, y)?.obj_info.obj_index == obj {
            return Ok(()); // `make_obj` sumaría otro encima
        }
        self.make_obj(Obj { obj_index: obj, amount: 1 }, mapa, x, y)
    }

    /// La bandera `e` vuelve a su lugar, esté donde esté.
    fn battle_a_su_base(&mut self, id: u32, e: usize) -> VbResult<()> {
        let Some(b) = &self.battle else { return Ok(()) };
        let datos = b.datos.clone();
        let Some(p) = b.partida(id).cloned() else { return Ok(()) };
        if let Bandera::Caida { x, y, .. } = p.banderas[e] {
            self.erase_obj(1, datos.lugares(p.modo)[p.sala].mapa, x, y)?;
        }
        self.battle_estandarte(&p, &datos, e, datos.estandartes.objs[e])?;
        self.battle_con_partida(id, |p| p.banderas[e] = Bandera::EnSuBase);
        self.battle_mandar_objetivo(id);
        Ok(())
    }

    /// Terminó la partida: las banderas quedan listas para la próxima.
    pub(super) fn battle_guardar_banderas(&mut self, id: u32) -> VbResult<()> {
        let modo = self.battle.as_ref().and_then(|b| b.partida(id)).map(|p| p.modo);
        if modo == Some(Modo::Bandera) {
            self.battle_a_su_base(id, 0)?;
            self.battle_a_su_base(id, 1)?;
        }
        Ok(())
    }

    /// Cada segundo de la pelea.
    pub(super) fn battle_objetivos_segundo(&mut self, id: u32) -> VbResult<()> {
        if let Some((p, datos)) = self.battle_en_juego(id, Modo::Bandera) {
            let ahora = self.get_tick_count();
            let espera = datos.estandartes.vuelve_seg.max(0) as u32 * 1000;
            for (e, b) in p.banderas.iter().enumerate() {
                let sola = match b {
                    Bandera::EnSuBase => false,
                    Bandera::Caida { desde, .. } => ahora.wrapping_sub(*desde) >= espera,
                    // No debería pasar: al que se va se le cae.
                    Bandera::Llevada(n) => p.miembro(n).map_or(true, |m| m.se_fue),
                };
                if sola {
                    self.battle_a_su_base(id, e)?;
                    self.battle_avisar_partida(id, &format!("La bandera del equipo {} volvió a su base.", COLOR[e]));
                }
            }
            // El que ya estaba parado al lado cuando cayó o volvió.
            for m in p.presentes() {
                let ui = self.usuario_conectado(&m.clave);
                if ui > 0 {
                    self.battle_tocar_banderas(id, ui)?;
                }
            }
        }
        if let Some((p, datos)) = self.battle_en_juego(id, Modo::Colina) {
            self.battle_colina_segundo(&p, &datos);
        }
        Ok(())
    }

    fn battle_colina_segundo(&mut self, p: &Partida, datos: &BattleDat) {
        let [a, b] = datos.zona.zonas[p.sala];
        // Los invisibles y los ocultos no cuentan, ni para tenerla ni para disputarla.
        let adentro: Vec<(&str, usize)> = p
            .presentes()
            .filter(|m| {
                let ui = self.usuario_conectado(&m.clave);
                let u = &self.users[ui.max(0) as usize];
                let (x, y) = (u.pos.x, u.pos.y);
                ui > 0
                    && u.flags.muerto == 0
                    && u.flags.invisible == 0
                    && u.flags.oculto == 0
                    && (a.0..=b.0).contains(&x)
                    && (a.1..=b.1).contains(&y)
            })
            .map(|m| (m.clave.as_str(), m.equipo))
            .collect();
        let zona = de_quien([0, 1].map(|e| adentro.iter().filter(|x| x.1 == e).count() as i32));
        let cambio = zona != p.zona;
        let paso = datos.zona.punto_seg;
        if let Some(q) = self.battle.as_mut().and_then(|b| b.partida_mut(p.id)) {
            q.zona = zona;
            if let Zona::De(e) = zona {
                q.zona_seg[e] += 1;
                if q.zona_seg[e] % paso == 0 {
                    q.puntos[e] += 1;
                    q.cambio = true;
                }
                for (n, _) in &adentro {
                    if let Some(m) = q.miembro_mut(n) {
                        m.seg_zona += 1;
                    }
                }
            }
        }
        if cambio {
            if let Zona::De(e) = zona {
                self.battle_avisar_partida(p.id, &format!("El equipo {} tiene la colina.", COLOR[e]));
            }
            self.battle_mandar_objetivo(p.id);
        }
    }

    /// Cómo está lo que se disputa, a los que juegan.
    pub(super) fn battle_mandar_objetivo(&mut self, id: u32) {
        let Some(b) = &self.battle else { return };
        let datos = b.datos.clone();
        let Some(p) = b.partida(id).filter(|p| p.modo.es_evento()).cloned() else { return };
        let c = |n: i16| n.clamp(0, 255) as u8;
        let paquete = if p.modo == Modo::Colina {
            let [a, b] = datos.zona.zonas[p.sala];
            let dueno = match p.zona {
                Zona::Libre => zona::LIBRE,
                Zona::Disputada => zona::DISPUTADA,
                Zona::De(e) => e as u8,
            };
            PaqueteExtra::BattleObjetivo { zona: [c(a.0), c(a.1), c(b.0), c(b.1)], dueno, banderas: Vec::new() }
        } else {
            let banderas = p.banderas.iter().zip(datos.estandartes.bases[p.sala]).map(|(b, base)| match b {
                Bandera::EnSuBase => EstadoBandera { estado: bandera::EN_SU_BASE, x: c(base.0), y: c(base.1), quien: String::new() },
                Bandera::Caida { x, y, .. } => EstadoBandera { estado: bandera::CAIDA, x: c(*x), y: c(*y), quien: String::new() },
                Bandera::Llevada(n) => {
                    let quien = p.miembro(n).map_or(String::new(), |m| m.nombre.clone());
                    EstadoBandera { estado: bandera::LLEVADA, x: 0, y: 0, quien }
                }
            });
            PaqueteExtra::BattleObjetivo { zona: [0; 4], dueno: zona::LIBRE, banderas: banderas.collect() }
        };
        for m in p.presentes() {
            let ui = self.usuario_conectado(&m.clave);
            if ui > 0 {
                self.battle_extra(ui, &paquete);
            }
        }
    }

    /// Ya no disputa nada: que el cliente lo borre.
    pub(super) fn battle_borrar_objetivo(&mut self, ui: i16) {
        let p = PaqueteExtra::BattleObjetivo { zona: [0; 4], dueno: zona::LIBRE, banderas: Vec::new() };
        self.battle_extra(ui, &p);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_zona_es_del_que_esta_solo() {
        let z = [[0, 0], [1, 0], [0, 3], [5, 1], [2, 2]].map(de_quien);
        assert_eq!(z, [Zona::Libre, Zona::De(0), Zona::De(1), Zona::Disputada, Zona::Disputada]);
    }

    #[test]
    fn a_una_baldosa_en_cualquier_direccion() {
        for (p, si) in [((10, 10), true), ((11, 9), true), ((9, 11), true), ((12, 10), false), ((10, 8), false)] {
            assert_eq!(al_lado((10, 10), p), si, "{p:?}");
        }
    }
}

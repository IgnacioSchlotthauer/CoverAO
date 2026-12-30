//! Las partidas (PLAN-BATTLEMAP 3.2, D-510): arenas de 1 y de 2 al mejor de tres rondas, con Elo, y
//! batallas por equipos a cierta cantidad de muertes. `battle_segundo` las hace avanzar.

use super::cola::duracion;
use super::bandos::{el_bando, por_partida};
use super::emparejar::{cambio_elo, k_del_lado};
use super::objetivos::{Bandera, Zona};
use super::ranking::nombre_clase;
use super::stats::Dato;
use super::{Battle, Jugador};
use crate::send::font;
use crate::world::World;
use ao_data::battle::{BattleDat, Lugar};
use ao_data::maps::WorldPos;
use ao_protocol::battle::{centesimas, estado_jugador, fase, miles, FilaMarcador, Modo, Periodo, EMPATE, SIN_GANADOR};
use ao_protocol::{PaqueteExtra, ServerPacket};
use std::sync::Arc;
use vb6compat::VbResult;

/// Alguien que empezó la partida, siga o no.
#[derive(Debug, Clone, Default)]
pub struct Miembro {
    pub nombre: String,
    /// El nombre en mayúsculas.
    pub clave: String,
    /// 0 azul, 1 rojo.
    pub equipo: usize,
    pub clase: i32,
    pub pe: f64,
    /// Elo y partidas de la temporada al empezar.
    pub elo: i32,
    pub jugadas: i64,
    /// Cuál de los puntos de aparición de su lado es el suyo.
    pub lugar: usize,
    pub muertes: i32,
    pub recibidas: i32,
    pub asistencias: i32,
    /// Segundos que estuvo.
    pub presente: i32,
    pub se_fue: bool,
    /// Eventos (D-517): banderas llevadas y recuperadas, y segundos adentro de la colina propia.
    pub capturas: i32,
    pub devueltas: i32,
    pub seg_zona: i32,
    /// Daño y curación que llevaba hechos al empezar, para saber cuánto fue de esta partida (D-518).
    pub antes: [i64; 2],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fase {
    /// Cuenta regresiva: nadie se mueve ni ataca.
    Cuenta,
    Pelea,
    /// Se ve el resultado antes de volver a la base.
    Fin,
}

#[derive(Debug, Clone)]
pub struct Partida {
    pub id: u32,
    pub modo: Modo,
    pub sala: usize,
    pub fase: Fase,
    /// Cuándo empezó la fase, y la pelea de la primera ronda.
    pub desde: u32,
    pub inicio: Option<u32>,
    pub ronda: i32,
    /// Rondas, muertes, banderas o puntos de la colina de cada equipo.
    pub puntos: [i32; 2],
    /// Arenas: el lado que ganó la ronda, en cuanto cae el último del otro.
    pub ronda_para: Option<usize>,
    pub ganador: Option<u8>,
    /// Los cruzó la falta de rivales parecidos: mueve la mitad de Elo.
    pub media: bool,
    /// `false`: no mueve Elo ni paga (ya jugaron lo que se puede en el día).
    pub cuenta: bool,
    pub hubo_sangre: bool,
    pub miembros: Vec<Miembro>,
    /// "semifinal": es de un torneo (D-519). Vacío si no.
    pub torneo: &'static str,
    /// Es la batalla de la guerra de bandos (D-521): el azul es el Alba y el rojo, el Ocaso.
    pub bandos: bool,
    /// Es un desafío de clanes (D-522): el número y el nombre del azul y del rojo.
    pub clanes: Option<[(u32, String); 2]>,
    /// A cuánto se juega: rondas, muertes, banderas o puntos.
    pub meta: i32,
    /// Hay algo nuevo para mostrar en el marcador.
    pub cambio: bool,
    /// Dónde está la bandera de cada equipo (D-517), y cuándo se avisó que falta la propia.
    pub banderas: [Bandera; 2],
    pub falta_la_propia: Option<u32>,
    /// De quién es la colina, y cuántos segundos la tuvo cada uno.
    pub zona: Zona,
    pub zona_seg: [i32; 2],
}

impl Partida {
    pub fn miembro(&self, clave: &str) -> Option<&Miembro> {
        self.miembros.iter().find(|m| m.clave == clave)
    }

    pub(super) fn miembro_mut(&mut self, clave: &str) -> Option<&mut Miembro> {
        self.miembros.iter_mut().find(|m| m.clave == clave)
    }

    pub(super) fn presentes(&self) -> impl Iterator<Item = &Miembro> {
        self.miembros.iter().filter(|m| !m.se_fue)
    }

    /// "Ana y Beto".
    fn lado(&self, e: usize) -> String {
        let v: Vec<&str> = self.miembros.iter().filter(|m| m.equipo == e).map(|m| m.nombre.as_str()).collect();
        match v.split_last() {
            Some((u, resto)) if !resto.is_empty() => format!("{} y {u}", resto.join(", ")),
            _ => v.concat(),
        }
    }
}

/// Cómo se juega una partida (los campos de [`Partida`] con el mismo nombre). Sin `meta`, la del modo.
#[derive(Debug, Clone, Default)]
pub struct Trato {
    pub media: bool,
    pub cuenta: bool,
    pub torneo: &'static str,
    pub bandos: bool,
    pub clanes: Option<[(u32, String); 2]>,
    pub meta: Option<i32>,
}

/// Por qué alguien deja una partida.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Salida {
    Abandono,
    Desconexion,
    Ausente,
    Gm,
}

/// Una fila por jugador y partida: de ahí sale el reporte de balance (`ao-server/src/balance.rs`).
const CABECERA_PARTIDAS: &str =
    "fecha;partida;modo;cuenta;personaje;clase;pe;equipo;resultado;muertes;recibidas;asistencias;dano;curado;segundos";

fn dano_y_cura(n: &super::stats::Numeros) -> [i64; 2] {
    [n[Dato::DanoHecho], n[Dato::Curado]]
}

pub(super) const COLOR: [&str; 2] = ["azul", "rojo"];

/// Quién ganó la ronda que se quedó sin tiempo: el lado con más proporción de vida. `vida`: de cada
/// lado, la que queda y la máxima.
fn por_vida(vida: [(i64, i64); 2]) -> Option<usize> {
    // a/b contra c/d sin decimales.
    let [(a, b), (c, d)] = vida;
    match (a * d.max(1)).cmp(&(c * b.max(1))) {
        std::cmp::Ordering::Greater => Some(0),
        std::cmp::Ordering::Less => Some(1),
        std::cmp::Ordering::Equal => None,
    }
}

/// El que lleva más puntos.
fn va_ganando(p: [i32; 2]) -> u8 {
    match p[0].cmp(&p[1]) {
        std::cmp::Ordering::Greater => 0,
        std::cmp::Ordering::Less => 1,
        std::cmp::Ordering::Equal => EMPATE,
    }
}

impl Battle {
    pub fn partida(&self, id: u32) -> Option<&Partida> {
        self.partidas.iter().find(|p| p.id == id)
    }

    pub(super) fn partida_mut(&mut self, id: u32) -> Option<&mut Partida> {
        self.partidas.iter_mut().find(|p| p.id == id)
    }

    /// En qué partida y de qué lado está jugando (D-531: la voz es sólo para el equipo).
    pub(crate) fn equipo_de(&self, clave: &str) -> Option<(u32, usize)> {
        let p = self.partida_de(clave)?;
        Some((p.id, p.miembro(clave)?.equipo))
    }

    fn partida_de(&self, clave: &str) -> Option<&Partida> {
        self.partidas.iter().find(|p| p.miembro(clave).is_some_and(|m| !m.se_fue))
    }
}

impl Jugador {
    /// Partidas de hoy contra `rival` en ese modo.
    pub(super) fn veces_contra(&self, rival: &str, m: Modo, hoy: i32) -> i32 {
        self.rivales.iter().find(|r| r.0 == rival && r.1 == m && r.2 == hoy).map_or(0, |r| r.3)
    }

    fn sumar_rival(&mut self, rival: &str, m: Modo, hoy: i32) {
        self.rivales.retain(|r| r.2 == hoy);
        match self.rivales.iter_mut().find(|r| r.0 == rival && r.1 == m) {
            Some(r) => r.3 += 1,
            None => self.rivales.push((rival.to_string(), m, hoy, 1)),
        }
    }
}

impl World {
    /// D-645: ¿`nombre` está en una partida que sigue, aunque la haya abandonado? Hasta que termine, el resultado se le anota a ese nombre.
    pub fn battle_en_partida_sin_terminar(&self, nombre: &str) -> bool {
        let k = nombre.to_uppercase();
        self.battle.as_ref().is_some_and(|b| b.partidas.iter().any(|p| p.fase != Fase::Fin && p.miembro(&k).is_some()))
    }

    /// La partida que está jugando.
    pub(crate) fn battle_partida_de(&self, ui: i16) -> Option<u32> {
        let clave = self.users[ui as usize].name.to_uppercase();
        self.battle.as_ref()?.partida_de(&clave).map(|p| p.id)
    }

    fn battle_partida(&self, id: u32) -> Option<(Partida, Arc<BattleDat>)> {
        let b = self.battle.as_ref()?;
        Some((b.partida(id)?.clone(), b.datos.clone()))
    }

    pub(super) fn battle_con_partida(&mut self, id: u32, f: impl FnOnce(&mut Partida)) {
        if let Some(p) = self.battle.as_mut().and_then(|b| b.partida_mut(id)) {
            f(p);
            p.cambio = true;
        }
    }

    /// Un aviso en la consola de los que siguen en la partida.
    pub(super) fn battle_avisar_partida(&mut self, id: u32, texto: &str) {
        let Some((p, _)) = self.battle_partida(id) else { return };
        for m in p.presentes() {
            let ui = self.usuario_conectado(&m.clave);
            if ui > 0 {
                self.write_console_msg(1, ui, texto, font::GUILD);
            }
        }
    }

    // -------------------------------------------------------------- empezar

    /// Arranca una partida: los saca de la cola y los lleva a su sala.
    pub(super) fn battle_empezar(&mut self, modo: Modo, sala: usize, lados: [Vec<String>; 2], media: bool, cuenta: bool) -> VbResult<()> {
        self.battle_empezar_partida(modo, sala, lados, Trato { media, cuenta, ..Default::default() }).map(|_| ())
    }

    /// Lo mismo, y dice cuál es. 0: no se pudo.
    pub(super) fn battle_empezar_partida(&mut self, modo: Modo, sala: usize, lados: [Vec<String>; 2], t: Trato) -> VbResult<u32> {
        let hoy = self.battle_fechas();
        let mut miembros = Vec::new();
        for (equipo, nombres) in lados.iter().enumerate() {
            for (lugar, clave) in nombres.iter().enumerate() {
                let ui = self.usuario_conectado(clave);
                let (elo, pe) = (self.battle_elo(clave, modo), self.battle_poder(ui));
                let j = self.battle.as_ref().and_then(|b| b.jugadores.get(clave));
                let temporada = j.and_then(|j| j.registro.de(Periodo::Temporada, hoy));
                let jugadas = temporada.map_or(0, |t| t[Dato::jugadas(modo)]);
                let antes = j.map_or([0; 2], |j| dano_y_cura(&j.registro.total));
                let u = &self.users[ui as usize];
                let (nombre, clase) = (u.name.clone(), u.clase);
                miembros.push(Miembro { nombre, clave: clave.clone(), equipo, clase, pe, elo, jugadas, lugar, antes, ..Default::default() });
            }
        }
        let ahora = self.get_tick_count();
        let Some(b) = &mut self.battle else { return Ok(0) };
        b.colas.anotados.retain(|e| !lados.iter().flatten().any(|n| e.quienes.contains(n)));
        b.ultima_partida += 1;
        let id = b.ultima_partida;
        let datos = b.datos.clone();
        let del_modo = || if modo.de_equipos() { datos.tabla(modo).meta } else { datos.salas.rondas_para_ganar };
        b.partidas.push(Partida {
            id,
            modo,
            sala,
            fase: Fase::Cuenta,
            desde: ahora,
            inicio: None,
            ronda: 1,
            puntos: [0; 2],
            ronda_para: None,
            ganador: None,
            media: t.media,
            cuenta: t.cuenta,
            hubo_sangre: false,
            miembros,
            torneo: t.torneo,
            bandos: t.bandos,
            clanes: t.clanes,
            meta: t.meta.unwrap_or_else(del_modo),
            cambio: true,
            banderas: Default::default(),
            falta_la_propia: None,
            zona: Zona::Libre,
            zona_seg: [0; 2],
        });
        let Some((p, _)) = self.battle_partida(id) else { return Ok(0) };
        for m in &p.miembros {
            let ui = self.usuario_conectado(&m.clave);
            // Lo que tuviera abierto en la base.
            if self.users[ui as usize].flags.comerciando {
                self.fin_comerciar_usu(ui);
                self.write(ui, &ServerPacket::CommerceEnd);
                self.write(ui, &ServerPacket::BankEnd);
            }
            let texto = self.battle_presentar(&p, m, &datos);
            self.write_console_msg(1, ui, &texto, font::GUILD);
        }
        self.battle_preparar_ronda(id)?;
        self.battle_mandar_objetivo(id);
        Ok(id)
    }

    /// Lo que se le cuenta al que empieza a jugar.
    fn battle_presentar(&self, p: &Partida, m: &Miembro, d: &BattleDat) -> String {
        let lugar = &d.lugares(p.modo)[p.sala].nombre;
        let mut t = format!("¡Partida! {}, en {lugar}. ", p.modo.nombre());
        if p.modo.de_equipos() {
            let tabla = d.tabla(p.modo);
            t += &if let Some(c) = &p.clanes {
                format!("Desafío de clanes: {}, el equipo {}, contra {}. ", c[m.equipo].1, COLOR[m.equipo], c[1 - m.equipo].1)
            } else if p.bandos {
                format!("Peleás por {}, el equipo {}. ", el_bando(m.equipo), COLOR[m.equipo])
            } else {
                format!("Sos del equipo {}. ", COLOR[m.equipo])
            };
            t += &match p.modo {
                Modo::Bandera => format!(
                    "Agarrá la bandera del equipo {} y llevala al lado de la tuya: gana el que junta {}",
                    COLOR[1 - m.equipo],
                    p.meta
                ),
                Modo::Colina => format!(
                    "Ocupá la zona marcada sin enemigos adentro: es un punto cada {} segundos, y gana el que llega a {}",
                    d.zona.punto_seg,
                    p.meta
                ),
                _ => format!("Gana el que llega a {} muertes", p.meta),
            };
            let dura = duracion(tabla.duracion_seg.max(1) as u32);
            t += &format!(", o el que tiene más a los {dura}. Al morir reaparecés en tu base.");
            if p.clanes.is_some() && !p.cuenta {
                t += " Los dos clanes ya jugaron hoy los desafíos que cuentan: éste no mueve Elo ni paga.";
            }
            return t;
        }
        let con: Vec<&str> = p.miembros.iter().filter(|x| x.equipo == m.equipo && x.clave != m.clave).map(|x| x.nombre.as_str()).collect();
        if !con.is_empty() {
            t += &format!("Vas con {}. ", con.join(" y "));
        }
        let rivales = p.miembros.iter().filter(|x| x.equipo != m.equipo);
        let rivales: Vec<String> = rivales.map(|x| format!("{} ({}, Elo {})", x.nombre, nombre_clase(x.clase as u8), miles(x.elo))).collect();
        t += &format!("Contra {}. Gana el primero en {} rondas.", rivales.join(" y "), d.salas.rondas_para_ganar);
        if !p.torneo.is_empty() {
            let que = if p.torneo == "final" { "es el campeón" } else { "sigue" };
            t += &format!(" Torneo, {}: el que gana {que}.", p.torneo);
        } else if !p.cuenta {
            t += " Hoy ya jugaron entre ustedes las que cuentan: ésta no mueve Elo ni paga.";
        } else if p.media {
            t += " Hay diferencia de Elo: ésta mueve la mitad.";
        }
        t
    }

    /// Todos a su lugar, enteros y quietos hasta que termine la cuenta.
    fn battle_preparar_ronda(&mut self, id: u32) -> VbResult<()> {
        let Some((p, datos)) = self.battle_partida(id) else { return Ok(()) };
        for m in p.presentes() {
            let ui = self.usuario_conectado(&m.clave);
            if ui <= 0 {
                continue;
            }
            self.battle_aparecer(ui, punto(&datos.lugares(p.modo)[p.sala], m))?;
            // Parálisis hasta el "¡A pelear!": el cliente ya sabe qué hacer con ella.
            let u = &mut self.users[ui as usize];
            u.flags.paralizado = 1;
            u.flags.pelea = Default::default(); // D-523: no la corta quién lo paralizó antes
            u.counters.paralisis = i16::MAX;
            self.write(ui, &ServerPacket::ParalizeOK);
        }
        let ahora = self.get_tick_count();
        self.battle_con_partida(id, |p| (p.fase, p.desde, p.ronda_para) = (Fase::Cuenta, ahora, None));
        Ok(())
    }

    /// Se terminó la cuenta: a pelear.
    fn battle_largar(&mut self, id: u32) {
        let ahora = self.get_tick_count();
        let Some((p, _)) = self.battle_partida(id) else { return };
        for m in p.presentes() {
            let ui = self.usuario_conectado(&m.clave);
            if ui <= 0 {
                continue;
            }
            self.sanar_estados(ui);
            if let Some(j) = self.battle_jugador(ui) {
                (j.aparecio, j.se_movio, j.actuo) = (Some(ahora), Some(ahora), Some(ahora));
            }
        }
        self.battle_con_partida(id, |p| {
            (p.fase, p.desde) = (Fase::Pelea, ahora);
            p.inicio.get_or_insert(ahora);
        });
        let que = if p.modo.de_equipos() { "¡A pelear!".to_string() } else { format!("Ronda {}: ¡a pelear!", p.ronda) };
        self.battle_avisar_partida(id, &que);
    }

    // -------------------------------------------------------------- en juego

    /// ¿Está en una partida que todavía no empezó, o que ya terminó? (D-627)
    pub(crate) fn battle_partida_parada(&self, ui: i16) -> bool {
        let p = self.battle.as_ref().and_then(|b| b.partida_de(&self.users[ui as usize].name.to_uppercase()));
        p.is_some_and(|p| p.fase != Fase::Pelea || p.ronda_para.is_some())
    }

    /// ¿`att` le puede hacer daño a `vic`? El `Err` es lo que se le dice.
    pub(super) fn battle_partida_deja(&self, att: i16, vic: i16) -> Result<(), &'static str> {
        let Some(b) = &self.battle else { return Ok(()) };
        let clave = |i: i16| self.users[i as usize].name.to_uppercase();
        let (a, v) = (clave(att), clave(vic));
        let (pa, pv) = (b.partida_de(&a), b.partida_de(&v));
        let p = match (pa, pv) {
            (None, None) => return Ok(()),
            (Some(p), Some(q)) if p.id == q.id => p,
            _ => return Err("No está en tu partida."),
        };
        let equipo = |n: &str| p.miembro(n).map(|m| m.equipo);
        match p.fase {
            Fase::Cuenta => Err("Todavía no empezó: esperá la cuenta."),
            Fase::Fin => Err("La partida ya terminó."),
            Fase::Pelea if equipo(&a) == equipo(&v) => Err("Es de tu equipo."),
            Fase::Pelea if p.ronda_para.is_some() => Err("La ronda ya terminó."),
            Fase::Pelea => Ok(()),
        }
    }

    /// ¿Está en una partida que no deja atacar (la cuenta o el final)?
    pub(super) fn battle_partida_quieta(&self, ui: i16) -> bool {
        let id = self.battle_partida_de(ui);
        id.and_then(|id| self.battle.as_ref()?.partida(id)).is_some_and(|p| p.fase != Fase::Pelea)
    }

    /// Cayó `vic`. `ase`: el que se lleva la muerte (0 = nadie); `ayudantes`: nombres en mayúsculas.
    pub(super) fn battle_partida_caida(&mut self, id: u32, vic: i16, ase: i16, ayudantes: &[String]) {
        let clave = |w: &World, i: i16| if i > 0 { w.users[i as usize].name.to_uppercase() } else { String::new() };
        let (v, a) = (clave(self, vic), clave(self, ase));
        let vivo = |w: &World, n: &str| {
            let ui = w.usuario_conectado(n);
            ui > 0 && ui != vic && w.users[ui as usize].flags.muerto == 0
        };
        let Some((p, _)) = self.battle_partida(id) else { return };
        let Some(perdio) = p.miembro(&v).map(|m| m.equipo).filter(|_| p.fase == Fase::Pelea) else { return };
        let queda_alguno = p.presentes().any(|m| m.equipo == perdio && vivo(self, &m.clave));
        self.battle_con_partida(id, |p| {
            match p.modo {
                // También si se mató solo: no hay forma de no darle el punto al otro equipo.
                Modo::Equipos => p.puntos[1 - perdio] += 1,
                Modo::Uno | Modo::Dos if !queda_alguno => {
                    p.ronda_para.get_or_insert(1 - perdio);
                }
                _ => {}
            }
            if let Some(m) = p.miembro_mut(&v) {
                m.recibidas += 1;
            }
            if let Some(m) = p.miembro_mut(&a) {
                m.muertes += 1;
            }
            for n in ayudantes {
                if let Some(m) = p.miembro_mut(n) {
                    m.asistencias += 1;
                }
            }
        });
        let nombre = self.users[vic as usize].name.clone();
        if let Err(e) = self.battle_soltar_bandera(id, &v, &nombre) {
            tracing::error!("battle_soltar_bandera: {e}");
        }
    }

    /// Ya se pagó la primera sangre de la partida.
    pub(super) fn battle_partida_sangre(&mut self, id: u32) {
        self.battle_con_partida(id, |p| p.hubo_sangre = true);
    }

    /// Cada segundo, todas las partidas.
    pub(super) fn battle_partidas_segundo(&mut self) {
        let ids: Vec<u32> = self.battle.iter().flat_map(|b| b.partidas.iter().map(|p| p.id)).collect();
        for id in ids {
            if let Err(e) = self.battle_partida_segundo(id) {
                tracing::error!("Partida {id} del battle: {e}");
            }
            self.battle_mandar_marcador(id);
        }
    }

    fn battle_partida_segundo(&mut self, id: u32) -> VbResult<()> {
        let Some((p, datos)) = self.battle_partida(id) else { return Ok(()) };
        let mapa = datos.lugares(p.modo)[p.sala].mapa;
        let ahora = self.get_tick_count();
        // Preso o llevado por un GM a otro mapa: ya no juega.
        for m in p.presentes() {
            let ui = self.usuario_conectado(&m.clave);
            if ui <= 0 || self.users[ui as usize].pos.map != mapa {
                self.battle_se_fue(id, &m.clave, Salida::Gm);
            }
        }
        let Some((p, _)) = self.battle_partida(id) else { return Ok(()) };
        let paso = (ahora.wrapping_sub(p.desde) / 1000) as i32;
        if p.fase == Fase::Fin {
            return if paso >= datos.colas.fin_seg { self.battle_cerrar_partida(id) } else { Ok(()) };
        }
        let quedan = [0, 1].map(|e| p.presentes().any(|m| m.equipo == e));
        match quedan {
            [true, true] => {}
            [true, false] => return self.battle_terminar(id, 0),
            [false, true] => return self.battle_terminar(id, 1),
            [false, false] => return self.battle_terminar(id, EMPATE),
        }
        if p.fase == Fase::Cuenta {
            if paso >= datos.colas.cuenta_seg {
                self.battle_largar(id);
            }
            return Ok(());
        }
        if let Some(q) = self.battle.as_mut().and_then(|b| b.partida_mut(id)) {
            q.miembros.iter_mut().filter(|m| !m.se_fue).for_each(|m| m.presente += 1);
        }
        if p.modo.de_equipos() {
            self.battle_equipos_segundo(&p, &datos)?;
            self.battle_objetivos_segundo(id)?;
            let Some((p, _)) = self.battle_partida(id) else { return Ok(()) };
            let t = datos.tabla(p.modo);
            if p.puntos.iter().any(|n| *n >= p.meta) || paso >= t.duracion_seg {
                return self.battle_terminar(id, va_ganando(p.puntos));
            }
        } else if p.ronda_para.is_some() {
            return self.battle_fin_de_ronda(id, p.ronda_para);
        } else if let Some(e) = self.battle_lado_sin_nadie(&p) {
            // Se fue el que quedaba en pie, o al último lo mató algo que no es de la partida.
            return self.battle_fin_de_ronda(id, Some(1 - e));
        } else if paso >= datos.salas.ronda_seg {
            let mut vida = [(0i64, 0i64); 2];
            for m in p.presentes() {
                let s = &self.users[self.usuario_conectado(&m.clave) as usize].stats;
                vida[m.equipo].0 += s.min_hp.max(0) as i64;
                vida[m.equipo].1 += s.max_hp as i64;
            }
            self.battle_avisar_partida(id, "Se terminó el tiempo: gana la ronda el lado con más vida.");
            return self.battle_fin_de_ronda(id, por_vida(vida));
        }
        Ok(())
    }

    /// El lado al que no le queda nadie vivo, si el otro sí tiene.
    fn battle_lado_sin_nadie(&self, p: &Partida) -> Option<usize> {
        let vivo = |m: &Miembro| self.users[self.usuario_conectado(&m.clave) as usize].flags.muerto == 0;
        let quedan = [0, 1].map(|e| p.presentes().any(|m| m.equipo == e && vivo(m)));
        match quedan {
            [false, true] => Some(0),
            [true, false] => Some(1),
            _ => None,
        }
    }

    /// Los de los modos de equipos: el muerto reaparece en su base y el ausente queda afuera.
    fn battle_equipos_segundo(&mut self, p: &Partida, datos: &BattleDat) -> VbResult<()> {
        let ahora = self.get_tick_count();
        let quieto = datos.abuso.ausente_seg.max(0) as u32 * 1000;
        for m in p.presentes() {
            let ui = self.usuario_conectado(&m.clave);
            if ui <= 0 {
                continue;
            }
            let f = &self.users[ui as usize].flags;
            let (muerto, resucitando) = (f.muerto == 1, f.resucitando);
            let Some(j) = self.battle_jugador(ui) else { continue };
            if muerto {
                let cumplio = j.fantasma.map_or(true, |t| ahora.wrapping_sub(t) >= datos.tabla(p.modo).fantasma_seg.max(0) as u32 * 1000);
                if cumplio && !resucitando {
                    self.battle_aparecer(ui, punto(&datos.lugares(p.modo)[p.sala], m))?;
                    if let Some(j) = self.battle_jugador(ui) {
                        (j.aparecio, j.protegido) = (Some(ahora), true);
                    }
                }
            } else if j.fantasma.take().is_some() {
                // Lo resucitó un compañero en el lugar: se pone otra vez sus cosas. En el battle no
                // hay hambre ni sed, y el hechizo lo deja sin nada.
                let u = &mut self.users[ui as usize];
                (u.flags.hambre, u.flags.sed) = (0, 0);
                (u.stats.min_ham, u.stats.min_agu) = (u.stats.max_ham, u.stats.max_agu);
                self.write_update_hunger_and_thirst(ui)?;
                self.battle_equipar_guardado(ui);
            } else if quieto > 0 && j.actuo.is_some_and(|t| ahora.wrapping_sub(t) >= quieto) {
                self.battle_dejar_partida(ui, Salida::Ausente)?;
            }
        }
        Ok(())
    }

    // -------------------------------------------------------------- irse

    /// `/ABANDONAR`, desconectarse, quedarse quieto o que lo saque un GM. `false`: no jugaba.
    pub(crate) fn battle_dejar_partida(&mut self, ui: i16, por: Salida) -> VbResult<bool> {
        let Some(id) = self.battle_partida_de(ui) else { return Ok(false) };
        let clave = self.users[ui as usize].name.to_uppercase();
        self.battle_se_fue(id, &clave, por);
        if por != Salida::Desconexion {
            self.battle_volver_a_base(ui)?;
        }
        Ok(true)
    }

    fn battle_se_fue(&mut self, id: u32, clave: &str, por: Salida) {
        let Some((p, datos)) = self.battle_partida(id) else { return };
        let Some(m) = p.miembro(clave).cloned() else { return };
        self.battle_con_partida(id, |p| {
            if let Some(m) = p.miembro_mut(clave) {
                m.se_fue = true;
            }
        });
        if let Err(e) = self.battle_soltar_bandera(id, clave, &m.nombre) {
            tracing::error!("battle_soltar_bandera: {e}");
        }
        let ui = self.usuario_conectado(clave);
        if ui > 0 && por != Salida::Desconexion {
            self.battle_borrar_marcador(ui);
            if p.fase == Fase::Cuenta {
                self.sanar_estados(ui); // la parálisis de la cuenta
            }
        }
        if p.fase == Fase::Fin {
            return;
        }
        // En las arenas alcanza con perderla; en los equipos deja a los demás con uno menos.
        let min = datos.colas.pena_min.max(0) as u32;
        let pena = p.modo.de_equipos() && por != Salida::Gm && min > 0;
        if pena {
            let hasta = self.get_tick_count().wrapping_add(min * 60_000);
            if let Some(b) = &mut self.battle {
                b.jugador(clave).pena_cola = Some(hasta);
            }
        }
        let que = match por {
            Salida::Ausente => "se quedó ausente y salió de",
            Salida::Desconexion => "se desconectó y dejó",
            Salida::Abandono => "abandonó",
            Salida::Gm => "ya no está en",
        };
        self.battle_avisar_partida(id, &format!("{} {que} la partida.", m.nombre));
        if ui > 0 {
            let mut t = match por {
                Salida::Ausente => "Estuviste un rato sin hacer nada y saliste de la partida: cuenta como perdida.",
                _ => "Saliste de la partida: cuenta como perdida.",
            }
            .to_string();
            if pena {
                t += &format!(" No podés anotarte en una cola por {}.", duracion(min * 60));
            }
            self.write_console_msg(1, ui, &t, font::GUILD);
        }
    }

    // -------------------------------------------------------------- terminar

    fn battle_fin_de_ronda(&mut self, id: u32, gano: Option<usize>) -> VbResult<()> {
        self.battle_con_partida(id, |p| {
            if let Some(e) = gano {
                p.puntos[e] += 1;
            }
        });
        let Some((p, datos)) = self.battle_partida(id) else { return Ok(()) };
        let t = &datos.salas;
        if p.puntos.iter().any(|n| *n >= p.meta) || p.ronda >= t.max_rondas {
            return self.battle_terminar(id, va_ganando(p.puntos));
        }
        for m in p.presentes() {
            let ui = self.usuario_conectado(&m.clave);
            let que = match gano {
                None => "empatada",
                Some(e) if e == m.equipo => "ganada",
                Some(_) => "perdida",
            };
            let (yo, otro) = (p.puntos[m.equipo], p.puntos[1 - m.equipo]);
            if ui > 0 {
                self.write_console_msg(1, ui, &format!("Ronda {} {que}. Van {yo} a {otro}.", p.ronda), font::GUILD);
            }
        }
        self.battle_con_partida(id, |p| p.ronda += 1);
        self.battle_preparar_ronda(id)
    }

    /// Hay resultado: Elo, estadísticas, monedas, avisos y registro. `ganador`: 0, 1 o [`EMPATE`].
    fn battle_terminar(&mut self, id: u32, ganador: u8) -> VbResult<()> {
        let ahora = self.get_tick_count();
        self.battle_con_partida(id, |p| (p.fase, p.desde, p.ganador) = (Fase::Fin, ahora, Some(ganador)));
        let Some((p, datos)) = self.battle_partida(id) else { return Ok(()) };
        let hoy = self.battle_fechas();
        let con_elo = p.modo.con_elo();
        // De la primera pelea hasta ahora, con las cuentas de cada ronda.
        let dura = p.inicio.map_or(0, |t| ahora.wrapping_sub(t) / 1000) as i32;
        let promedio = |e: usize| {
            let v: Vec<f64> = p.miembros.iter().filter(|m| m.equipo == e).map(|m| m.elo as f64).collect();
            v.iter().sum::<f64>() / v.len().max(1) as f64
        };
        let elo = [promedio(0), promedio(1)];
        let k = [0, 1].map(|e| {
            let v: Vec<i64> = p.miembros.iter().filter(|m| m.equipo == e).map(|m| m.jugadas).collect();
            k_del_lado(&datos.salas, &v, p.media)
        });
        let mut ficha = Vec::new();
        let mut planilla = Vec::new();
        let cuando = self.fecha_hora();
        for m in &p.miembros {
            let gano = !m.se_fue && ganador == m.equipo as u8;
            let empato = !m.se_fue && ganador == EMPATE;
            let (d, r) = if gano {
                (Some(Dato::ganadas(p.modo)), 1.0)
            } else if empato {
                (None, 0.5)
            } else {
                (Some(Dato::perdidas(p.modo)), 0.0)
            };
            let cambio = if con_elo { cambio_elo(k[m.equipo], elo[m.equipo], elo[1 - m.equipo], r) } else { 0 };
            let Some(b) = &mut self.battle else { return Ok(()) };
            let j = b.jugador(&m.clave);
            let primera = gano && j.registro.de(Periodo::Dia, hoy).map_or(0, |n| n[Dato::ganadas(p.modo)]) == 0;
            let nuevo = (m.elo + cambio).max(1);
            if p.cuenta && !j.congelado {
                j.registro.sumar(hoy, Dato::jugadas(p.modo), 1);
                if let Some(d) = d {
                    j.registro.sumar(hoy, d, 1);
                }
                if con_elo {
                    j.registro.poner_elo(hoy, p.modo, nuevo);
                }
            }
            if con_elo && p.torneo.is_empty() {
                for x in p.miembros.iter().filter(|x| x.equipo != m.equipo) {
                    j.sumar_rival(&x.clave, p.modo, hoy.dia);
                }
            }
            let [dano, cura] = dano_y_cura(&j.registro.total);
            planilla.push(format!(
                "{cuando};{id};{};{};{};{};{:.2};{};{};{};{};{};{};{};{}",
                p.modo.clave(),
                p.cuenta as u8,
                m.nombre,
                nombre_clase(m.clase as u8),
                m.pe,
                m.equipo,
                if gano { "G" } else if empato { "E" } else { "P" },
                m.muertes,
                m.recibidas,
                m.asistencias,
                dano - m.antes[0],
                cura - m.antes[1],
                m.presente
            ));
            let flecha = if con_elo && p.cuenta { format!(", Elo {} a {nuevo}", m.elo) } else { String::new() };
            let fue = if m.se_fue { ", se fue" } else { "" };
            ficha.push(format!("{} ({}, PE {}{flecha}{fue})", m.nombre, nombre_clase(m.clase as u8), centesimas((m.pe * 100.0) as i32)));
            let ui = self.usuario_conectado(&m.clave);
            if m.se_fue || ui <= 0 {
                // Ya no está: que no se pierda lo que perdió.
                if ui <= 0 {
                    self.battle_guardar_de(&m.nombre);
                }
                continue;
            }
            // El premio, si la partida fue en serio.
            let t = datos.tabla(p.modo);
            let (premio, minimo) = if con_elo {
                (if gano { datos.salas.ganar } else { datos.salas.perder }, datos.salas.minimo_seg)
            } else {
                (if gano { t.ganar } else if empato { t.empatar } else { t.perder }, t.minimo_seg)
            };
            let estuvo = con_elo || m.presente as i64 * 100 >= dura as i64 * t.presencia_pct as i64;
            let paga = p.cuenta && dura >= minimo && estuvo;
            let que = if gano { "ganó" } else if empato { "empató" } else { "perdió" };
            let mut partes = Vec::new();
            if paga {
                let extra = if primera { datos.colas.primera_victoria } else { 0 };
                let nota = if extra > 0 { ", primera victoria del día" } else { "" };
                let cobro = self.battle_premio(ui, premio + extra, &format!("{que} la {}{nota}", p.modo.nombre()));
                if cobro > 0 {
                    partes.push(format!("{cobro} monedas{nota}"));
                }
                if m.seg_zona > 0 {
                    self.battle_contar(ui, Dato::SegColina, m.seg_zona as i64);
                    let por_zona = m.seg_zona / datos.zona.moneda_seg;
                    let cobro = self.battle_premio(ui, por_zona, "por tener la colina");
                    let que = duracion(m.seg_zona as u32);
                    partes.push(format!("{cobro} monedas más por {que} con la colina"));
                }
                // Para la guerra de bandos, si le ganó a alguien del otro (D-521), y para su clan (D-522).
                if gano {
                    let rivales: Vec<&str> = p.miembros.iter().filter(|x| x.equipo != m.equipo).map(|x| x.clave.as_str()).collect();
                    let puntos = |especial: bool| if especial { datos.bandos.evento } else { por_partida(&datos.bandos, p.modo) };
                    partes.extend(self.battle_sumar_al_bando(&m.clave, &rivales, puntos(p.bandos)));
                    partes.extend(self.battle_sumar_al_clan(&m.clave, &rivales, puntos(p.bandos || p.clanes.is_some())));
                }
            } else if p.cuenta && estuvo {
                partes.push("sin monedas, duró muy poco".to_string());
            }
            if con_elo && p.cuenta {
                partes.push(format!("Elo {} ({cambio:+})", miles(nuevo)));
            }
            let que = if gano { "¡Ganaste" } else if empato { "Empataste" } else { "Perdiste" };
            let fin = if gano { "!" } else { "." };
            let (yo, otro) = (p.puntos[m.equipo], p.puntos[1 - m.equipo]);
            let mut t = format!("{que} la partida {yo} a {otro}{fin}");
            if !partes.is_empty() {
                t += &format!(" {}.", partes.join(". "));
            }
            self.write_console_msg(1, ui, &t, font::GUILD);
            self.battle_mandar_barra(ui);
        }
        let [a, b] = p.puntos;
        let lugar = datos.lugares(p.modo)[p.sala].nombre.clone();
        let resultado = match (ganador, p.modo) {
            (EMPATE, _) => "empate".to_string(),
            (g, m) if m.de_equipos() => format!("ganó el {}", COLOR[g as usize]),
            (g, _) => format!("ganó {}", p.lado(g as usize)),
        };
        let desafio = p.clanes.is_some().then(|| self.battle_desafio_resultado(&p, ganador));
        // Al resto se le cuenta sólo lo que se jugó de verdad.
        if p.cuenta && p.inicio.is_some() {
            let (g, x) = (ganador as usize, 1usize.saturating_sub(ganador as usize));
            // Que dure un minimo, como para cobrar: si no, alcanza con que el otro bando no se presente.
            let suma = if p.bandos && ganador != EMPATE && dura >= datos.tabla(p.modo).minimo_seg { self.battle_batalla_de_bandos(g) } else { 0 };
            let aviso = match (ganador, p.modo) {
                _ if desafio.is_some() => desafio.unwrap_or_default(),
                (EMPATE, _) if p.bandos => format!("batalla de bandos: empate, {a} a {b}."),
                _ if p.bandos => {
                    let suma = if suma > 0 { format!(" Suma {suma} puntos para la semana.") } else { String::new() };
                    format!("batalla de bandos: ganó {}, {} a {}.{suma}", el_bando(g), p.puntos[g], p.puntos[x])
                }
                (EMPATE, Modo::Equipos) => format!("empataron los dos equipos en {lugar}, {a} a {b}."),
                (EMPATE, m) if m.de_equipos() => format!("{}: empataron los dos equipos, {a} a {b}.", m.nombre()),
                (EMPATE, _) => format!("{} y {} empataron en la {}.", p.lado(0), p.lado(1), p.modo.nombre()),
                (_, Modo::Equipos) => format!("el equipo {} ganó la batalla en {lugar}, {} a {}.", COLOR[g], p.puntos[g], p.puntos[x]),
                (_, m) if m.de_equipos() => {
                    format!("{}: ganó el equipo {}, {} a {}.", m.nombre(), COLOR[g], p.puntos[g], p.puntos[x])
                }
                _ => {
                    let que = if p.modo == Modo::Uno { "le ganó" } else { "les ganaron" };
                    format!("{} {que} a {} en la {}, {} a {}.", p.lado(g), p.lado(x), p.modo.nombre(), p.puntos[g], p.puntos[x])
                }
            };
            self.battle_anunciar(&aviso);
        }
        let n = ficha.iter().zip(&p.miembros);
        let lado = |e: usize| n.clone().filter(|(_, m)| m.equipo == e).map(|(f, _)| f.as_str()).collect::<Vec<_>>().join(" + ");
        let nota = if !p.torneo.is_empty() { ", torneo" } else if p.bandos { ", bandos" } else if p.clanes.is_some() { ", clanes" } else if !p.cuenta { ", no cuenta" } else if p.media { ", mitad de Elo" } else { "" };
        let l = format!("{} {} en {lugar}: {} contra {}: {a} a {b}, {resultado}, {dura} s{nota}", self.fecha_hora(), p.modo.clave(), lado(0), lado(1));
        self.append_log("Battle-Partidas.log", &[l]);
        if p.inicio.is_some() {
            if !self.paths.save("logs/Battle-Partidas.csv").is_file() {
                planilla.insert(0, CABECERA_PARTIDAS.to_string());
            }
            self.append_log("Battle-Partidas.csv", &planilla);
        }
        if !p.torneo.is_empty() {
            self.battle_torneo_resultado(&p, ganador)?;
        }
        Ok(())
    }

    /// Todos a la base.
    pub(super) fn battle_cerrar_partida(&mut self, id: u32) -> VbResult<()> {
        self.battle_guardar_banderas(id)?;
        let Some(b) = &mut self.battle else { return Ok(()) };
        let Some(i) = b.partidas.iter().position(|p| p.id == id) else { return Ok(()) };
        let p = b.partidas.remove(i);
        for m in p.presentes() {
            let ui = self.usuario_conectado(&m.clave);
            if ui > 0 {
                self.battle_borrar_marcador(ui);
                self.battle_volver_a_base(ui)?;
            }
        }
        Ok(())
    }

    // -------------------------------------------------------------- marcador

    /// Si cambió algo, el marcador a los que siguen.
    fn battle_mandar_marcador(&mut self, id: u32) {
        let Some((p, datos)) = self.battle_partida(id) else { return };
        if !p.cambio {
            return;
        }
        let ahora = self.get_tick_count();
        let (fase, dura) = match p.fase {
            Fase::Cuenta => (fase::CUENTA, datos.colas.cuenta_seg),
            Fase::Fin => (fase::FIN, datos.colas.fin_seg),
            Fase::Pelea if p.modo.de_equipos() => (fase::PELEA, datos.tabla(p.modo).duracion_seg),
            Fase::Pelea => (fase::PELEA, datos.salas.ronda_seg),
        };
        let quedan = (dura - (ahora.wrapping_sub(p.desde) / 1000) as i32).clamp(0, i16::MAX as i32) as i16;
        let i = |n: i32| n.clamp(0, i16::MAX as i32) as i16;
        let filas: Vec<FilaMarcador> = p
            .miembros
            .iter()
            .map(|m| {
                let ui = self.usuario_conectado(&m.clave);
                let muerto = ui > 0 && self.users[ui as usize].flags.muerto == 1;
                FilaMarcador {
                    equipo: m.equipo as u8,
                    nombre: m.nombre.clone(),
                    clase: m.clase as u8,
                    estado: if m.se_fue {
                        estado_jugador::SE_FUE
                    } else if muerto {
                        estado_jugador::MUERTO
                    } else {
                        estado_jugador::VIVO
                    },
                    muertes: i(m.muertes),
                    recibidas: i(m.recibidas),
                    asistencias: i(m.asistencias),
                }
            })
            .collect();
        for m in p.presentes() {
            let paquete = PaqueteExtra::BattleMarcador {
                modo: p.modo as u8,
                fase,
                segundos: quedan,
                puntos: p.puntos.map(i),
                meta: i(p.meta),
                ronda: p.ronda.clamp(0, 255) as u8,
                propio: m.equipo as u8,
                ganador: p.ganador.unwrap_or(SIN_GANADOR),
                filas: filas.clone(),
            };
            let ui = self.usuario_conectado(&m.clave);
            if ui > 0 {
                self.battle_extra(ui, &paquete);
            }
        }
        if let Some(p) = self.battle.as_mut().and_then(|b| b.partida_mut(id)) {
            p.cambio = false;
        }
    }

    fn battle_borrar_marcador(&mut self, ui: i16) {
        let vacio = PaqueteExtra::BattleMarcador {
            modo: 0,
            fase: fase::FIN,
            segundos: 0,
            puntos: [0; 2],
            meta: 0,
            ronda: 0,
            propio: 0,
            ganador: SIN_GANADOR,
            filas: Vec::new(),
        };
        self.battle_extra(ui, &vacio);
        self.battle_borrar_objetivo(ui);
    }
}

/// Dónde aparece en su sala.
fn punto(l: &Lugar, m: &Miembro) -> WorldPos {
    let v = &l.puntos[m.equipo];
    let (x, y) = v[m.lugar % v.len()];
    WorldPos { map: l.mapa, x, y }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_que_tiene_mas_vida_en_proporcion() {
        assert_eq!(por_vida([(100, 400), (90, 300)]), Some(1), "25 % contra 30 %");
        assert_eq!(por_vida([(400, 400), (299, 300)]), Some(0));
        assert_eq!(por_vida([(200, 400), (150, 300)]), None);
        // De a dos se suman: uno entero y uno caído contra dos a medias.
        assert_eq!(por_vida([(300, 600), (301, 600)]), Some(1));
        assert_eq!((va_ganando([1, 0]), va_ganando([1, 2]), va_ganando([1, 1])), (0, 1, EMPATE));
    }

    #[test]
    fn rivales_del_dia() {
        let mut j = Jugador::default();
        j.sumar_rival("ANA", Modo::Uno, 5);
        j.sumar_rival("ANA", Modo::Uno, 5);
        j.sumar_rival("ANA", Modo::Dos, 5);
        assert_eq!((j.veces_contra("ANA", Modo::Uno, 5), j.veces_contra("ANA", Modo::Dos, 5)), (2, 1));
        assert_eq!((j.veces_contra("ANA", Modo::Uno, 6), j.veces_contra("BETO", Modo::Uno, 5)), (0, 0));
        j.sumar_rival("BETO", Modo::Uno, 6);
        assert_eq!(j.rivales.len(), 1, "lo de ayer se olvida");
    }
}

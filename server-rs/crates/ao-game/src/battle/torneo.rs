//! Torneos de 1 contra 1 con inscripción en monedas (PLAN-BATTLEMAP 5.2, D-519): eliminación
//! directa, con las peleas de cada ronda a la vez en las salas de las arenas (`partidas.rs`). El
//! campeón se lleva lo que pagaron todos, menos la parte de la casa. Los del Mundo (`torneos.rs`),
//! con oro y en la sala de duelos, están apagados acá.

use super::cobros::Cobro;
use super::cola::duracion;
use super::eventos::{horario, proximo};
use super::partidas::{Partida, Trato};
use super::stats::Dato;
use super::Battle;
use crate::send::font;
use crate::world::World;
use ao_data::battle::MAX_CUPOS_TORNEO;
use ao_protocol::battle::{estado_torneo, miles, nombre_ronda, torneo_propio, CruceTorneo, Modo, EMPATE, NINGUNO, SIN_RESULTADO};
use ao_protocol::extra::VERSION_BATTLE_TORNEO;
use ao_protocol::PaqueteExtra;
use vb6compat::VbResult;

/// Alguien que pagó la inscripción.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Anotado {
    pub nombre: String,
    /// El nombre en mayúsculas.
    pub clave: String,
    pub eliminado: bool,
}

/// Una pelea.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cruce {
    pub ronda: u8,
    /// Quiénes, por su lugar en [`Torneo::anotados`]. `None`: no hay rival.
    pub lados: [Option<usize>; 2],
    /// La partida, mientras se juega.
    pub partida: Option<u32>,
    pub puntos: [i32; 2],
    /// `Some(None)`: terminó y no pasó ninguno.
    pub gano: Option<Option<usize>>,
    /// Ya se le avisó al que no está listo.
    avisado: bool,
}

impl Cruce {
    fn nuevo(ronda: u8, lados: [Option<usize>; 2]) -> Self {
        // Sin rival, pasa solo.
        let gano = match lados {
            [Some(_), Some(_)] => None,
            [a, b] => Some(a.or(b)),
        };
        Self { ronda, lados, partida: None, puntos: [0; 2], gano, avisado: false }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fase {
    Inscripcion,
    EnJuego,
    /// Quién ganó.
    Terminado(Option<usize>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Torneo {
    pub fase: Fase,
    /// Cuándo empieza, en segundos (`date_serial`).
    pub empieza: i64,
    /// Minutos antes en los que falta avisar, del mayor al menor.
    avisos: Vec<i32>,
    pub inscripcion: i32,
    pub minimo: usize,
    pub cupos: usize,
    pub anotados: Vec<Anotado>,
    /// Lo que pagaron entre todos.
    pub pozo: i32,
    pub ronda: u8,
    /// Los de todas las rondas, en orden.
    pub cruces: Vec<Cruce>,
    /// Cuándo se armó la ronda en curso.
    desde: u32,
}

/// "5 anotados".
fn anotados(n: usize) -> String {
    if n == 1 {
        "un anotado".into()
    } else {
        format!("{n} anotados")
    }
}

/// Las peleas de la primera ronda para `orden` (ya sorteado): se completa hasta la potencia de dos
/// que sigue con lugares vacíos, así en las otras rondas nadie pasa solo.
fn primera_ronda(orden: &[usize]) -> Vec<Cruce> {
    let peleas = orden.len().next_power_of_two() / 2;
    (0..peleas).map(|i| Cruce::nuevo(1, [orden.get(i).copied(), orden.get(peleas + i).copied()])).collect()
}

/// La ronda que sigue: los que ganaron, de a dos, en el orden de la llave.
fn siguiente(cruces: &[Cruce], ronda: u8) -> Vec<Cruce> {
    let pasan: Vec<Option<usize>> = cruces.iter().filter(|c| c.ronda == ronda).map(|c| c.gano.flatten()).collect();
    pasan.chunks(2).map(|p| Cruce::nuevo(ronda + 1, [p[0], p.get(1).copied().flatten()])).collect()
}

impl Torneo {
    /// Lo que se lleva el campeón.
    fn premio(&self, casa_pct: i32) -> i32 {
        self.pozo - (self.pozo as i64 * casa_pct as i64 / 100) as i32
    }

    fn cual(&self, clave: &str) -> Option<usize> {
        self.anotados.iter().position(|a| a.clave == clave)
    }

    /// Los de la ronda en curso.
    fn de_la_ronda(&self) -> impl Iterator<Item = &Cruce> {
        self.cruces.iter().filter(|c| c.ronda == self.ronda)
    }

    fn nombre_de_ronda(&self) -> &'static str {
        nombre_ronda(self.de_la_ronda().count())
    }

    fn nombre(&self, i: usize) -> &str {
        &self.anotados[i].nombre
    }
}

impl Battle {
    fn torneo_abierto(&mut self) -> Option<&mut Torneo> {
        self.torneo.as_mut().filter(|t| t.fase == Fase::Inscripcion)
    }

    fn torneo_en_juego(&self) -> Option<&Torneo> {
        self.torneo.as_ref().filter(|t| t.fase == Fase::EnJuego)
    }
}

impl World {
    /// ¿Todavía tiene peleas del torneo por jugar?
    pub(super) fn battle_en_torneo(&self, ui: i16) -> bool {
        let clave = self.users[ui as usize].name.to_uppercase();
        let t = self.battle.as_ref().and_then(|b| b.torneo_en_juego());
        t.is_some_and(|t| t.anotados.iter().any(|a| a.clave == clave && !a.eliminado))
    }

    /// ¿Pagó la inscripción de uno que no terminó?
    pub(super) fn battle_anotado_en_torneo(&self, ui: i16) -> bool {
        let clave = self.users[ui as usize].name.to_uppercase();
        let t = self.battle.as_ref().and_then(|b| b.torneo.as_ref());
        t.is_some_and(|t| !matches!(t.fase, Fase::Terminado(_)) && t.cual(&clave).is_some())
    }

    /// `/TORNEO [ANOTARME | SALIR | VER]`. Sin nada abre la ventana, y con `VER` la actualiza.
    pub(crate) fn battle_comando_torneo(&mut self, ui: i16, args: &str) {
        let que = args.trim().to_uppercase();
        if self.users[ui as usize].cliente_nuevo_version < VERSION_BATTLE_TORNEO {
            let m = "Para jugar torneos cerrá el juego y volvé a abrirlo: se actualiza solo.";
            self.write_console_msg(1, ui, m, font::INFO);
            return;
        }
        let r = match que.as_str() {
            "" => return self.battle_mandar_torneo(ui, true),
            "VER" => return self.battle_mandar_torneo(ui, false),
            "ANOTARME" => self.battle_anotar_en_torneo(ui),
            "SALIR" if self.battle_salir_de_torneo(ui) => Ok(()),
            "SALIR" if self.battle_en_torneo(ui) => {
                Err("El torneo ya empezó. Si no querés jugar tu pelea, usá /ABANDONAR cuando empiece.".to_string())
            }
            "SALIR" => Err("No estás anotado en ningún torneo.".into()),
            _ => Err("Va así: /TORNEO ANOTARME o /TORNEO SALIR.".into()),
        };
        if let Err(m) = r {
            self.write_console_msg(1, ui, &m, font::INFO);
        }
        self.battle_mandar_torneo(ui, false);
    }

    fn battle_anotar_en_torneo(&mut self, ui: i16) -> Result<(), String> {
        let (gm, hoy, ahora) = (self.es_gm(ui), self.battle_dia(), self.battle_hora());
        let u = &self.users[ui as usize];
        let (nombre, tengo, preso) = (u.name.clone(), u.stats.gld, u.counters.pena > 0);
        let clave = nombre.to_uppercase();
        let Some(b) = &mut self.battle else { return Ok(()) };
        let datos = b.datos.clone();
        let (vetado, congelado) = b.jugadores.get(&clave).map_or((false, false), |j| (j.vetado >= hoy, j.congelado));
        let en_juego = b.torneo_en_juego().is_some();
        let Some(t) = b.torneo_abierto() else {
            return Err(if en_juego {
                "El torneo ya empezó.".into()
            } else if datos.torneo.horas.is_empty() {
                "No hay ningún torneo abierto: los lanza un GM.".into()
            } else {
                let h = horario(&datos.torneo.horas);
                format!("No hay ningún torneo abierto. Se juega todos los días {h} y la inscripción se abre {} minutos antes.", datos.torneo.anotarse_min)
            });
        };
        if t.cual(&clave).is_some() {
            return Err("Ya estás anotado en el torneo.".into());
        }
        if gm {
            return Err("Los GMs no juegan torneos.".into());
        }
        if vetado || congelado {
            return Err("Un GM no te deja jugar arenas.".into());
        }
        if preso {
            return Err("Preso no te podés anotar.".into());
        }
        if t.anotados.len() >= t.cupos {
            return Err(format!("El torneo está completo: ya hay {} anotados.", t.cupos));
        }
        let sale = t.inscripcion;
        if tengo < sale {
            return Err(format!("La inscripción sale {} monedas y tenés {}.", miles(sale), miles(tengo)));
        }
        let otros: Vec<String> = t.anotados.iter().map(|a| a.clave.clone()).collect();
        if otros.iter().any(|n| self.battle_mismo_origen(ui, self.usuario_conectado(n))) {
            return Err("Ya hay alguien anotado con tu misma cuenta o conexión.".into());
        }
        let Some(b) = &mut self.battle else { return Ok(()) };
        b.jugador(&clave).inscripcion = sale;
        let Some(t) = b.torneo_abierto() else { return Ok(()) };
        t.anotados.push(Anotado { nombre: nombre.clone(), clave, eliminado: false });
        t.pozo += sale;
        let (n, falta, premio) = (t.anotados.len(), (t.empieza - ahora).max(0) as u32, t.premio(datos.torneo.casa_pct));
        let faltan = match t.minimo.saturating_sub(n) {
            0 => String::new(),
            1 => " Falta uno para que se juegue.".to_string(),
            f => format!(" Faltan {f} para que se juegue."),
        };
        if sale > 0 {
            self.battle_mover_monedas(ui, -sale, "se anotó en el torneo");
            self.battle_mandar_barra(ui);
        }
        self.battle_guardar_personaje(ui);
        let m = format!(
            "Estás en el torneo, con {}: el campeón se lleva {} monedas.{faltan} Empieza en {}: quedate cerca, vas directo a cada pelea.",
            anotados(n),
            miles(premio),
            duracion(falta)
        );
        self.write_console_msg(1, ui, &m, font::GUILD);
        Ok(())
    }

    /// Se borra (o se desconecta) antes de que empiece: se le devuelve la inscripción. `false`: no
    /// estaba, o ya empezó.
    pub(super) fn battle_salir_de_torneo(&mut self, ui: i16) -> bool {
        let clave = self.users[ui as usize].name.to_uppercase();
        let Some(t) = self.battle.as_mut().and_then(|b| b.torneo_abierto()) else { return false };
        let Some(i) = t.cual(&clave) else { return false };
        t.anotados.remove(i);
        t.pozo -= t.inscripcion;
        self.battle_devolver_inscripcion(&clave, "saliste del torneo");
        true
    }

    fn battle_devolver_inscripcion(&mut self, clave: &str, motivo: &str) {
        let Some(b) = &mut self.battle else { return };
        let monedas = std::mem::take(&mut b.jugador(clave).inscripcion);
        self.battle_pagarle(clave, Cobro { monedas, premio: false, motivo: format!("{motivo} y te devuelve la inscripción") });
    }

    /// Cada segundo: anuncia el del horario, lo empieza y lleva adelante las peleas.
    pub(super) fn battle_torneo_segundo(&mut self) -> VbResult<()> {
        let ahora = self.battle_hora();
        let Some(b) = &mut self.battle else { return Ok(()) };
        let datos = b.datos.clone();
        let abierto = matches!(&b.torneo, Some(t) if !matches!(t.fase, Fase::Terminado(_)));
        if !abierto {
            let d = &datos.torneo;
            let toca = proximo(&d.horas, d.anotarse_min, ahora).map(|x| x.2).filter(|e| *e != b.ultimo_torneo);
            if let Some(empieza) = toca {
                b.ultimo_torneo = empieza;
                self.battle_abrir_torneo(empieza, d.inscripcion, d.minimo as usize, d.cupos as usize);
            }
            return Ok(());
        }
        let Some(t) = &mut b.torneo else { return Ok(()) };
        if t.fase == Fase::EnJuego {
            return self.battle_torneo_peleas();
        }
        let falta = t.empieza - ahora;
        if falta <= 0 {
            return self.battle_empezar_torneo();
        }
        let ya = t.avisos.iter().filter(|m| falta <= **m as i64 * 60).count();
        if ya > 0 {
            t.avisos.drain(..ya);
            let van = match t.anotados.len() {
                0 => "todavía no se anotó nadie".to_string(),
                n => format!("{} y {} monedas para el campeón", anotados(n), miles(t.premio(datos.torneo.casa_pct))),
            };
            let m = format!("el torneo empieza en {}: {van}. /TORNEO", duracion(falta as u32));
            self.battle_anunciar(&m);
            self.battle_mandar_torneo_a_todos();
        }
        Ok(())
    }

    fn battle_abrir_torneo(&mut self, empieza: i64, inscripcion: i32, minimo: usize, cupos: usize) {
        let falta = (empieza - self.battle_hora()).max(0);
        let Some(b) = &mut self.battle else { return };
        let mut avisos = b.datos.torneo.avisos.clone();
        avisos.retain(|m| (*m as i64) * 60 < falta);
        avisos.sort_unstable_by_key(|m| -m);
        b.torneo = Some(Torneo {
            fase: Fase::Inscripcion,
            empieza,
            avisos,
            inscripcion,
            minimo,
            cupos,
            anotados: Vec::new(),
            pozo: 0,
            ronda: 0,
            cruces: Vec::new(),
            desde: 0,
        });
        let sale = if inscripcion > 0 { format!("La inscripción sale {} monedas y el campeón se lleva el pozo", miles(inscripcion)) } else { "La inscripción es gratis".into() };
        let m = format!("¡Torneo de 1 contra 1 en {}! {sale}. Entran {cupos}. Anotate en Partidas o con /TORNEO.", duracion(falta as u32));
        self.battle_anunciar(&m);
        self.battle_mandar_torneo_a_todos();
    }

    /// Lo suspende y devuelve las monedas.
    fn battle_suspender_torneo(&mut self, porque: &str) {
        let Some(t) = self.battle.as_mut().and_then(|b| b.torneo.take()) else { return };
        for a in &t.anotados {
            // Los que ya perdieron tenían en 0 lo pagado: también se les devuelve.
            if let Some(b) = &mut self.battle {
                b.jugador(&a.clave).inscripcion = t.inscripcion;
            }
            self.battle_devolver_inscripcion(&a.clave, "se suspendió el torneo");
        }
        self.battle_anunciar(&format!("se suspendió el torneo: {porque}."));
        self.battle_mandar_torneo_a_todos();
    }

    fn battle_empezar_torneo(&mut self) -> VbResult<()> {
        let hoy = self.battle_fechas();
        let ahora = self.get_tick_count();
        let Some(t) = self.battle.as_ref().and_then(|b| b.torneo.as_ref()) else { return Ok(()) };
        let n = t.anotados.len();
        if n < t.minimo {
            self.battle_suspender_torneo("no se juntaron los que hacen falta");
            return Ok(());
        }
        let mut orden: Vec<usize> = (0..n).collect();
        for i in (1..n).rev() {
            orden.swap(i, self.rng.random_number(1, i as i32 + 1) as usize - 1);
        }
        let Some(b) = &mut self.battle else { return Ok(()) };
        let casa = b.datos.torneo.casa_pct;
        let Some(t) = &mut b.torneo else { return Ok(()) };
        (t.fase, t.ronda, t.desde, t.cruces) = (Fase::EnJuego, 1, ahora, primera_ronda(&orden));
        let premio = t.premio(casa);
        let claves: Vec<String> = t.anotados.iter().map(|a| a.clave.clone()).collect();
        for c in &claves {
            b.jugador(c).registro.sumar(hoy, Dato::JugadosTorneo, 1);
        }
        // Las colas pueden esperar: si no, su primera pelea los encuentra en otra partida.
        for c in &claves {
            let ui = self.usuario_conectado(c);
            if ui > 0 {
                self.battle_salir_de_cola(ui, "juega el torneo");
            }
        }
        self.battle_anunciar(&format!("empezó el torneo, con {n} jugadores y {} monedas para el campeón.", miles(premio)));
        self.battle_avisar_ronda();
        Ok(())
    }

    /// Le cuenta a cada uno contra quién le toca.
    fn battle_avisar_ronda(&mut self) {
        let Some(b) = &self.battle else { return };
        let Some(t) = b.torneo.clone() else { return };
        let (ronda, espera) = (t.nombre_de_ronda(), b.datos.torneo.entre_rondas_seg.max(0) as u32);
        let mut lista = Vec::new();
        for c in t.de_la_ronda() {
            if let [Some(x), Some(y)] = c.lados {
                lista.push(format!("{} contra {}", t.nombre(x), t.nombre(y)));
            }
            for (yo, otro) in [(c.lados[0], c.lados[1]), (c.lados[1], c.lados[0])] {
                let Some(yo) = yo else { continue };
                let ui = self.usuario_conectado(&t.anotados[yo].clave);
                if ui <= 0 {
                    continue;
                }
                let m = match otro {
                    Some(o) => format!("Torneo, {ronda}: te toca contra {}. La pelea empieza en {}.", t.nombre(o), duracion(espera)),
                    None => format!("Torneo, {ronda}: no tenés rival y pasás a la que sigue."),
                };
                self.write_console_msg(1, ui, &m, font::GUILD);
            }
        }
        if !lista.is_empty() {
            self.battle_anunciar(&format!("torneo, {ronda}: {}.", lista.join("; ")));
        }
        self.battle_mandar_torneo_a_todos();
    }

    /// Por qué todavía no puede ir a su pelea (`None`: puede).
    fn battle_no_esta_listo(&self, clave: &str) -> Option<&'static str> {
        let ui = self.usuario_conectado(clave);
        if ui <= 0 || !self.users[ui as usize].flags.user_logged {
            return Some("no está conectado");
        }
        let u = &self.users[ui as usize];
        let d = self.battle.as_ref().map(|b| b.datos.clone())?;
        if self.battle_partida_de(ui).is_some() {
            Some("está en una partida")
        } else if u.counters.pena > 0 || u.counters.saliendo || (u.pos.map != d.base_mapa && d.arena(u.pos.map).is_none()) {
            Some("no está en la base")
        } else if u.flags.muerto == 1 {
            Some("está muerto")
        } else if self.espera_combate_runa(ui) > 0 {
            Some("está peleando")
        } else {
            None
        }
    }

    /// Las peleas de la ronda: empieza las que tienen a los dos listos, resuelve las de los que no
    /// aparecen y, cuando terminaron todas, arma la que sigue.
    fn battle_torneo_peleas(&mut self) -> VbResult<()> {
        let ahora = self.get_tick_count();
        let Some(b) = &self.battle else { return Ok(()) };
        let datos = b.datos.clone();
        let Some(t) = b.torneo.clone() else { return Ok(()) };
        let paso = (ahora.wrapping_sub(t.desde) / 1000) as i32;
        let (espera, tope) = (datos.torneo.entre_rondas_seg, datos.torneo.entre_rondas_seg + datos.torneo.espera_seg);
        if paso >= espera {
            for (i, c) in t.cruces.iter().enumerate().filter(|(_, c)| c.gano.is_none()) {
                let [Some(x), Some(y)] = c.lados else { continue };
                if let Some(id) = c.partida {
                    // Una partida que se cerró sin avisar (no debería pasar) no traba el torneo.
                    if self.battle.as_ref().is_some_and(|b| b.partida(id).is_none()) {
                        self.battle_cruce_listo(i, Some(x), [0; 2]);
                    }
                    continue;
                }
                let claves = [x, y].map(|k| t.anotados[k].clave.clone());
                let falta = [0, 1].map(|k: usize| self.battle_no_esta_listo(&claves[k]));
                if falta == [None, None] {
                    let Some(sala) = self.battle_sala_libre(Modo::Uno) else { continue };
                    let trato = Trato { torneo: t.nombre_de_ronda(), ..Default::default() };
                    let id = self.battle_empezar_partida(Modo::Uno, sala, claves.map(|c| vec![c]), trato)?;
                    if let Some(t) = self.battle.as_mut().and_then(|b| b.torneo.as_mut()) {
                        t.cruces[i].partida = Some(id);
                    }
                    self.battle_mandar_torneo_a_todos();
                } else if paso >= tope {
                    let pasa = [x, y].into_iter().zip(&falta).find(|(_, f)| f.is_none()).map(|(k, _)| k);
                    let n = |k: usize| t.nombre(k).to_string();
                    let m = match pasa {
                        Some(k) => format!("torneo: {} pasa porque {} no se presentó.", n(k), n(if k == x { y } else { x })),
                        None => format!("torneo: ni {} ni {} se presentaron.", n(x), n(y)),
                    };
                    self.battle_anunciar(&m);
                    self.battle_cruce_listo(i, pasa, [0; 2]);
                } else if !c.avisado {
                    if let Some(t) = self.battle.as_mut().and_then(|b| b.torneo.as_mut()) {
                        t.cruces[i].avisado = true;
                    }
                    let quedan = duracion((tope - paso).max(1) as u32);
                    for k in 0..2 {
                        let ui = self.usuario_conectado(&claves[k]);
                        if ui <= 0 {
                            continue;
                        }
                        let rival = t.nombre([x, y][1 - k]);
                        let m = match (falta[k], falta[1 - k]) {
                            (Some(_), _) => format!("¡Te toca pelear en el torneo contra {rival}! Tenés {quedan} para estar en la base o en el Coliseo, vivo y sin pelear."),
                            (None, porque) => format!("{rival} {}: se lo espera {quedan}.", porque.unwrap_or("no está listo")),
                        };
                        self.write_console_msg(1, ui, &m, font::GUILD);
                    }
                }
            }
        }
        // ¿Terminó la ronda?
        let Some(t) = self.battle.as_mut().and_then(|b| b.torneo.as_mut()) else { return Ok(()) };
        if t.de_la_ronda().any(|c| c.gano.is_none()) {
            return Ok(());
        }
        let nuevos = siguiente(&t.cruces, t.ronda);
        if t.de_la_ronda().count() <= 1 {
            let campeon = t.de_la_ronda().next().and_then(|c| c.gano.flatten());
            self.battle_fin_de_torneo(campeon);
            return Ok(());
        }
        t.cruces.extend(nuevos);
        (t.ronda, t.desde) = (t.ronda + 1, ahora);
        self.battle_avisar_ronda();
        Ok(())
    }

    /// Terminó una partida del torneo.
    pub(super) fn battle_torneo_resultado(&mut self, p: &Partida, ganador: u8) -> VbResult<()> {
        let Some(t) = self.battle.as_ref().and_then(|b| b.torneo_en_juego()).cloned() else { return Ok(()) };
        let Some(i) = t.cruces.iter().position(|c| c.partida == Some(p.id) && c.gano.is_none()) else { return Ok(()) };
        // El lado 0 de la partida es el primero del cruce.
        let [Some(x), Some(y)] = t.cruces[i].lados else { return Ok(()) };
        let lados = [x, y];
        let sigue = [0, 1].map(|e| p.presentes().any(|m| m.equipo == e));
        let gana = match (ganador, sigue) {
            (EMPATE, [true, true]) => {
                let e = self.rng.random_number(0, 1) as usize;
                self.battle_anunciar(&format!("torneo: empataron, y por sorteo pasa {}.", t.nombre(lados[e])));
                Some(e)
            }
            (EMPATE, _) => None,
            (e, _) => Some(e as usize),
        };
        if let (Some(e), true) = (gana, ganador != EMPATE) {
            let (a, b) = (p.puntos[e], p.puntos[1 - e]);
            let m = format!("torneo, {}: {} le ganó a {}, {a} a {b}.", p.torneo, t.nombre(lados[e]), t.nombre(lados[1 - e]));
            self.battle_anunciar(&m);
        }
        self.battle_cruce_listo(i, gana.map(|e| lados[e]), p.puntos);
        Ok(())
    }

    /// Anota quién pasó; el otro queda afuera.
    fn battle_cruce_listo(&mut self, i: usize, pasa: Option<usize>, puntos: [i32; 2]) {
        let Some(b) = &mut self.battle else { return };
        let Some(t) = &mut b.torneo else { return };
        let c = &mut t.cruces[i];
        (c.gano, c.puntos) = (Some(pasa), puntos);
        let caen: Vec<usize> = c.lados.into_iter().flatten().filter(|k| Some(*k) != pasa).collect();
        let mut claves = Vec::new();
        for k in caen {
            t.anotados[k].eliminado = true;
            claves.push(t.anotados[k].clave.clone());
        }
        for c in claves {
            self.battle_ya_no_se_devuelve(&c);
        }
        self.battle_mandar_torneo_a_todos();
    }

    /// Perdió o ganó: si se corta el proceso ya no hay inscripción para devolverle.
    fn battle_ya_no_se_devuelve(&mut self, clave: &str) {
        let Some(b) = &mut self.battle else { return };
        b.jugador(clave).inscripcion = 0;
        self.battle_guardar_de(clave);
    }

    fn battle_fin_de_torneo(&mut self, campeon: Option<usize>) {
        let hoy = self.battle_fechas();
        let Some(b) = &mut self.battle else { return };
        let (casa, por_torneo) = (b.datos.torneo.casa_pct, b.datos.bandos.torneo);
        let Some(t) = &mut b.torneo else { return };
        t.fase = Fase::Terminado(campeon);
        let (t, premio) = (t.clone(), t.premio(casa));
        let m = match campeon {
            Some(k) => {
                let clave = t.anotados[k].clave.clone();
                b.jugador(&clave).registro.sumar(hoy, Dato::GanadosTorneo, 1);
                // Antes que el premio, que guarda el personaje.
                b.jugador(&clave).inscripcion = 0;
                self.battle_pagarle(&clave, Cobro { monedas: premio, premio: true, motivo: "ganaste el torneo".into() });
                let rivales: Vec<&str> = t.anotados.iter().map(|a| a.clave.as_str()).collect();
                self.battle_sumar_al_bando(&clave, &rivales, por_torneo);
                self.battle_sumar_al_clan(&clave, &rivales, por_torneo);
                self.battle_guardar_de(&clave);
                let gana = if premio > 0 { format!(" y se lleva {} monedas", miles(premio)) } else { String::new() };
                format!("¡{} ganó el torneo{gana}!", t.nombre(k))
            }
            None => "terminó el torneo y no quedó nadie en pie: el pozo se pierde.".to_string(),
        };
        self.battle_anunciar(&m);
        let quien = campeon.map_or("nadie", |k| t.nombre(k));
        let l = format!("{} {} jugadores, pozo {}, ganó {quien}, premio {premio}", self.fecha_hora(), t.anotados.len(), t.pozo);
        self.append_log("Battle-Torneos.log", &[l]);
        self.battle_mandar_torneo_a_todos();
    }

    fn battle_mandar_torneo_a_todos(&mut self) {
        for ui in 1..=self.last_user {
            if self.users[ui as usize].flags.user_logged {
                self.battle_mandar_torneo(ui, false);
            }
        }
    }

    /// Cómo va el torneo, para la ventana. `abrir`: la pidió.
    pub(super) fn battle_mandar_torneo(&mut self, ui: i16, abrir: bool) {
        let ahora = self.battle_hora();
        let clave = self.users[ui as usize].name.to_uppercase();
        let Some(b) = &self.battle else { return };
        let d = &b.datos.torneo;
        let byte = |n: usize| n.min(u8::MAX as usize) as u8;
        let horario = if d.horas.is_empty() { String::new() } else { horario(&d.horas) };
        let mut p = PaqueteExtra::BattleTorneo {
            abrir,
            estado: estado_torneo::NADA,
            propio: torneo_propio::AFUERA,
            segundos: 0,
            inscripcion: d.inscripcion,
            pozo: 0,
            minimo: byte(d.minimo as usize),
            cupos: byte(d.cupos as usize),
            horario,
            anotados: Vec::new(),
            cruces: Vec::new(),
        };
        if let (Some(t), PaqueteExtra::BattleTorneo { estado, propio, segundos, inscripcion, pozo, minimo, cupos, anotados, cruces, .. }) = (&b.torneo, &mut p) {
            *estado = match t.fase {
                Fase::Inscripcion => estado_torneo::INSCRIPCION,
                Fase::EnJuego => estado_torneo::EN_JUEGO,
                Fase::Terminado(_) => estado_torneo::TERMINADO,
            };
            let yo = t.cual(&clave);
            *propio = match yo {
                Some(k) if t.fase == Fase::Terminado(Some(k)) => torneo_propio::CAMPEON,
                Some(k) if t.anotados[k].eliminado => torneo_propio::ELIMINADO,
                Some(_) => torneo_propio::ADENTRO,
                None => torneo_propio::AFUERA,
            };
            if t.fase == Fase::Inscripcion {
                *segundos = (t.empieza - ahora).clamp(0, i16::MAX as i64) as i16;
            }
            (*inscripcion, *pozo, *minimo, *cupos) = (t.inscripcion, t.premio(d.casa_pct), byte(t.minimo), byte(t.cupos));
            *anotados = t.anotados.iter().map(|a| a.nombre.clone()).collect();
            let nombre = |k: Option<usize>| k.map_or(String::new(), |k| t.nombre(k).to_string());
            *cruces = t
                .cruces
                .iter()
                .map(|c| CruceTorneo {
                    ronda: c.ronda,
                    nombres: c.lados.map(nombre),
                    puntos: c.puntos.map(|n| n.clamp(0, 255) as u8),
                    jugando: c.partida.is_some() && c.gano.is_none(),
                    gano: match c.gano {
                        None => SIN_RESULTADO,
                        Some(None) => NINGUNO,
                        Some(g) => u8::from(c.lados[0] != g),
                    },
                })
                .collect();
        }
        self.battle_extra(ui, &p);
    }

    /// `/BATTLE TORNEO [inscripción [cupos [minutos]] | CANCELAR]`.
    pub(super) fn battle_gm_torneo(&mut self, args: &[&str], gm: &str) -> VbResult<String> {
        let ahora = self.battle_hora();
        let Some(b) = &self.battle else { return Ok(String::new()) };
        let d = b.datos.torneo.clone();
        let va = b.torneo.as_ref().filter(|t| !matches!(t.fase, Fase::Terminado(_)));
        if args.first().is_some_and(|a| a.eq_ignore_ascii_case("CANCELAR")) {
            let Some(t) = va else { return Ok("No hay ningún torneo.".into()) };
            let peleas: Vec<u32> = t.cruces.iter().filter(|c| c.gano.is_none()).filter_map(|c| c.partida).collect();
            self.battle_suspender_torneo("lo canceló un GM");
            for id in peleas {
                self.battle_cerrar_partida(id)?;
            }
            self.battle_log_gm(gm, "suspendió el torneo");
            return Ok("Suspendiste el torneo y se devolvieron las inscripciones.".into());
        }
        if let Some(t) = va {
            return Ok(match t.fase {
                Fase::Inscripcion => format!("Ya hay un torneo anunciado: empieza en {}, con {}.", duracion((t.empieza - ahora).max(0) as u32), anotados(t.anotados.len())),
                _ => format!("Hay un torneo en juego: {}.", t.nombre_de_ronda()),
            });
        }
        let Some(n) = args.iter().map(|a| a.parse::<i32>().ok()).collect::<Option<Vec<i32>>>().filter(|n| n.len() <= 3) else {
            return Ok("Va así: /BATTLE TORNEO inscripción cupos minutos, o /BATTLE TORNEO CANCELAR.".into());
        };
        let de = |i: usize, si_no: i32| n.get(i).copied().unwrap_or(si_no);
        let (sale, cupos, minutos) = (de(0, d.inscripcion), de(1, d.cupos), de(2, d.gm_min));
        if !(0..=100_000).contains(&sale) {
            return Ok("La inscripción va de 0 a 100.000 monedas.".into());
        }
        if !(2..=MAX_CUPOS_TORNEO).contains(&cupos) {
            return Ok(format!("Pueden entrar de 2 a {MAX_CUPOS_TORNEO}."));
        }
        if !(1..=60).contains(&minutos) {
            return Ok("Puede empezar de 1 a 60 minutos después.".into());
        }
        self.battle_abrir_torneo(ahora + minutos as i64 * 60, sale, d.minimo.min(cupos) as usize, cupos as usize);
        self.battle_log_gm(gm, &format!("abrió un torneo: {sale} monedas, {cupos} cupos, en {minutos} minutos"));
        Ok(format!("Abriste un torneo: {} monedas, {cupos} cupos, empieza en {}.", miles(sale), duracion(minutos as u32 * 60)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Con cualquier cantidad: los que pasan solos son sólo de la primera ronda, nadie falta y queda uno.
    #[test]
    fn la_llave() {
        for n in 2..=32usize {
            let orden: Vec<usize> = (0..n).collect();
            let mut cruces = primera_ronda(&orden);
            let mut estan: Vec<usize> = cruces.iter().flat_map(|c| c.lados).flatten().collect();
            estan.sort_unstable();
            assert_eq!(estan, orden, "{n}");
            assert!(cruces.iter().all(|c| c.lados[0].is_some()), "{n}: ningún cruce vacío");
            let (mut ronda, mut peleas) = (1, 0);
            loop {
                for c in cruces.iter_mut().filter(|c| c.ronda == ronda && c.gano.is_none()) {
                    c.gano = Some(c.lados[1]);
                    peleas += 1;
                }
                if cruces.iter().filter(|c| c.ronda == ronda).count() == 1 {
                    break;
                }
                let otra = siguiente(&cruces, ronda);
                assert!(otra.iter().all(|c| c.lados.iter().all(Option::is_some)), "{n}: pasa solo en la {}", ronda + 1);
                cruces.extend(otra);
                ronda += 1;
            }
            assert_eq!(peleas, n - 1, "cada pelea saca a uno");
        }
    }

    #[test]
    fn si_no_aparece_ninguno() {
        let mut c = primera_ronda(&[0, 1, 2, 3]);
        (c[0].gano, c[1].gano) = (Some(None), Some(Some(3)));
        let f = siguiente(&c, 1);
        assert_eq!((f.len(), f[0].gano), (1, Some(Some(3))), "el que queda gana la final sin rival");
        c[1].gano = Some(None);
        assert_eq!(siguiente(&c, 1)[0].gano, Some(None));
    }
}

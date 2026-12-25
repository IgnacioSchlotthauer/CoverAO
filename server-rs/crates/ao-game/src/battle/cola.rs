//! Las colas de las arenas y de las batallas por equipos (PLAN-BATTLEMAP 3.2 y 6.3, D-510): quién
//! está anotado, quién puede jugar ya y cuándo arranca cada partida. Con quién le toca a cada uno
//! lo decide `emparejar.rs`.

use super::bandos::armar_bandos;
use super::emparejar::{armar_equipos, cruzar, Candidato, Grupo};
use super::partidas::{Salida, Trato};
use super::stats::Dato;
use super::Battle;
use crate::send::font;
use crate::world::World;
use ao_protocol::battle::{estado_cola, InfoCola, Modo};
use ao_protocol::extra::{VERSION_BATTLE_EVENTOS, VERSION_BATTLE_PARTIDAS};
use ao_protocol::PaqueteExtra;
use vb6compat::VbResult;

/// Segundos que se espera, a la hora del evento, a los anotados que todavía están peleando.
const TERMINAR_PELEA_SEG: i64 = 30;

/// Los que se anotaron juntos en una cola.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnCola {
    pub modo: Modo,
    /// Nombres en mayúsculas.
    pub quienes: Vec<String>,
    pub desde: u32,
}

#[derive(Debug, Clone, Default)]
pub struct Colas {
    /// Del primero que se anotó al último.
    pub anotados: Vec<EnCola>,
    /// Desde cuándo alcanzan los anotados para una batalla por equipos.
    pub alcanzan: Option<u32>,
}

impl Colas {
    fn jugadores(&self, m: Modo) -> usize {
        self.anotados.iter().filter(|e| e.modo == m).map(|e| e.quienes.len()).sum()
    }
}

impl Battle {
    /// Jugadores que hacen falta para que empiece.
    fn minimo(&self, m: Modo) -> usize {
        match m {
            Modo::Uno => 2,
            Modo::Dos => 4,
            _ => self.tabla_de(m).minimo as usize,
        }
    }

    /// Los que pueden anotarse juntos: van del mismo lado.
    fn maximo_grupo(&self, m: Modo) -> usize {
        self.minimo(m) / 2
    }

    /// ¿La cola de equipos es, por ahora, la de la batalla de bandos?
    pub(super) fn cola_de_bandos(&self) -> bool {
        self.evento.as_ref().is_some_and(|e| e.bandos)
    }

    fn nombre_de_cola(&self, m: Modo) -> &'static str {
        if m == Modo::Equipos && self.cola_de_bandos() { "Batalla de bandos" } else { m.nombre() }
    }

    /// ¿El evento anunciado se juega en un mapa de `m`, que es otro modo?
    fn mapa_reservado(&self, m: Modo) -> bool {
        let suyo = |mapa: i16| self.datos.lugares(m).iter().any(|l| l.mapa == mapa);
        let evento = self.evento.as_ref().filter(|e| e.modo != m);
        evento.is_some_and(|e| self.datos.lugares(e.modo).iter().any(|l| suyo(l.mapa)))
    }
}

/// "3 minutos", "40 segundos".
pub(super) fn duracion(seg: u32) -> String {
    match (seg, seg.div_ceil(60)) {
        (1, _) => "1 segundo".into(),
        (s, _) if s < 60 => format!("{s} segundos"),
        (60, _) => "1 minuto".into(),
        (_, m) => format!("{m} minutos"),
    }
}

impl World {
    /// `/COLA [1V1|2V2|EQUIPOS|BANDERA|COLINA|SALIR]`. Sin nada abre la ventana, y con `VER` la actualiza.
    pub(crate) fn battle_comando_cola(&mut self, ui: i16, args: &str) {
        let u = &self.users[ui as usize];
        if !u.cliente_nuevo || u.cliente_nuevo_version < VERSION_BATTLE_PARTIDAS {
            let m = "Para jugar arenas y batallas por equipos cerrá el juego y volvé a abrirlo: se actualiza solo.";
            self.write_console_msg(1, ui, m, font::INFO);
            return;
        }
        let que = args.trim().to_uppercase();
        // La batalla de bandos es la cola de equipos mientras está anunciada.
        let de_bandos = que == "BANDOS";
        if de_bandos && !self.battle.as_ref().is_some_and(|b| b.cola_de_bandos()) {
            let m = "Todavía no se abrió la inscripción de la batalla de bandos. Con /BANDO ves cuándo es.";
            self.write_console_msg(1, ui, m, font::INFO);
            return;
        }
        let modo = Modo::TODOS.into_iter().find(|m| m.clave() == que).or(de_bandos.then_some(Modo::Equipos));
        match (que.as_str(), modo) {
            ("", _) => return self.battle_mandar_cola(ui, true),
            ("VER", _) => return self.battle_mandar_cola(ui, false),
            ("SALIR", _) => {
                if !self.battle_salir_de_cola(ui, "salió de la cola") {
                    self.write_console_msg(1, ui, "No estás en ninguna cola.", font::INFO);
                }
            }
            (_, Some(m)) => {
                if let Err(porque) = self.battle_anotar(ui, m) {
                    self.write_console_msg(1, ui, &porque, font::INFO);
                }
            }
            _ => {
                let m = "Va así: /COLA 1V1, /COLA 2V2, /COLA EQUIPOS o /COLA SALIR. En los eventos, /COLA BANDERA o /COLA COLINA.";
                self.write_console_msg(1, ui, m, font::INFO);
            }
        }
        self.battle_mandar_cola(ui, false);
    }

    /// Por qué `ui` no puede anotarse en `m` (`None`: puede). Va detrás de su nombre o de "No podés".
    fn battle_rechazo_cola(&mut self, ui: i16, m: Modo) -> Option<String> {
        let clave = self.users[ui as usize].name.to_uppercase();
        if self.battle.as_ref()?.anotado_en_desafio(&clave) {
            return Some("primero hay que salir del desafío del clan, en /CLAN".into());
        }
        self.battle_rechazo(ui, m, false)
    }

    /// Lo mismo, sin mirar si pelea por su clan. `de_clanes`: es para un desafío (`desafios.rs`), que
    /// mueve Elo como las arenas y no depende de los eventos.
    pub(super) fn battle_rechazo(&mut self, ui: i16, m: Modo, de_clanes: bool) -> Option<String> {
        let b = self.battle.as_ref()?;
        let datos = b.datos.clone();
        let cerrado = (m.es_evento() && b.evento_de(m).is_none()).then(|| b.horario());
        let hace_falta = if m.es_evento() { VERSION_BATTLE_EVENTOS } else { VERSION_BATTLE_PARTIDAS };
        let (ahora, hoy) = (self.get_tick_count(), self.battle_dia());
        let clave = self.users[ui as usize].name.to_uppercase();
        let ranked = m.con_elo() || de_clanes;
        let sin_bando = !de_clanes && m == Modo::Equipos && b.cola_de_bandos() && b.bando_de(&clave).is_none();
        let en_partida = self.battle_partida_de(ui).is_some();
        let gm = self.es_gm(ui);
        let u = &self.users[ui as usize];
        let version = u.cliente_nuevo && u.cliente_nuevo_version >= hace_falta;
        let (preso, saliendo, mapa) = (u.counters.pena > 0, u.counters.saliendo, u.pos.map);
        let en_torneo = self.battle_en_torneo(ui);
        let j = self.battle_jugador(ui)?;
        let falta = j.pena_cola.map_or(0, |t| t.wrapping_sub(ahora) as i32).max(0) as u32;
        let r = if en_partida {
            "ya hay una partida en juego".to_string()
        } else if gm {
            "los GMs no juegan partidas".to_string()
        } else if en_torneo {
            "primero hay que terminar el torneo".to_string()
        } else if !version {
            "falta actualizar el juego: hay que cerrarlo y volver a abrirlo".to_string()
        } else if let Some(horario) = cerrado {
            format!("es un evento, se juega {horario} y la inscripción se abre {} minutos antes", datos.eventos.anotarse_min)
        } else if sin_bando {
            "es la batalla de bandos y primero hay que elegir uno con /BANDO".to_string()
        } else if falta > 0 {
            format!("por abandonar una partida hay que esperar {}", duracion(falta.div_ceil(1000)))
        } else if ranked && j.vetado >= hoy {
            let dias = j.vetado - hoy + 1;
            format!("un GM no deja jugar arenas por {dias} {}", if dias == 1 { "día" } else { "días" })
        } else if ranked && j.congelado {
            "un GM congeló el personaje".to_string()
        } else if preso || saliendo || (mapa != datos.base_mapa && datos.arena(mapa).is_none()) {
            "hay que estar en la base o en el Coliseo".to_string()
        } else {
            return None;
        };
        Some(r)
    }

    /// Anota a `ui`, y a su grupo si entra entero en un lado.
    fn battle_anotar(&mut self, ui: i16, m: Modo) -> Result<(), String> {
        let Some(b) = &self.battle else { return Ok(()) };
        let (tope, hacen_falta, reservado) = (b.maximo_grupo(m), b.minimo(m), b.mapa_reservado(m));
        let evento = b.evento_de(m).map(|e| (e.empieza - self.battle_hora()).max(0) as u32);
        let mut quienes = vec![ui];
        let grupo: Vec<String> = self.miembros_party_de(ui).into_iter().map(|x| x.nombre).collect();
        let mut nota = String::new();
        if m != Modo::Uno && !grupo.is_empty() {
            if grupo.len() < tope {
                quienes.extend(grupo.iter().map(|n| self.usuario_conectado(n)).filter(|i| *i > 0));
            } else {
                nota = format!(" Vas sin tu grupo: juntos entran hasta {tope}.");
            }
        }
        for &i in &quienes {
            if let Some(porque) = self.battle_rechazo_cola(i, m) {
                let n = &self.users[i as usize].name;
                return Err(if i == ui { format!("No podés anotarte: {porque}.") } else { format!("{n} no puede anotarse: {porque}.") });
            }
        }
        let claves: Vec<String> = quienes.iter().map(|i| self.users[*i as usize].name.to_uppercase()).collect();
        let de_bandos = m == Modo::Equipos && self.battle.as_ref().is_some_and(|b| b.cola_de_bandos());
        if let Some(b) = self.battle.as_ref().filter(|_| de_bandos) {
            if claves.iter().any(|n| b.bando_de(n) != b.bando_de(&claves[0])) {
                return Err("No podés anotarte: en tu grupo hay gente de los dos bandos.".into());
            }
        }
        if self.battle.as_ref().is_some_and(|b| b.colas.anotados.iter().any(|e| e.modo == m && e.quienes == claves)) {
            return Err("Ya estás en esa cola.".into());
        }
        for &i in &quienes {
            self.battle_salir_de_cola(i, "se anotó en otra cola");
        }
        let desde = self.get_tick_count();
        let Some(b) = &mut self.battle else { return Ok(()) };
        b.colas.anotados.push(EnCola { modo: m, quienes: claves, desde });
        let falta = hacen_falta.saturating_sub(b.colas.jugadores(m));
        let cual = b.nombre_de_cola(m);
        let lados = b.por_bando(b.colas.anotados.iter().filter(|e| e.modo == m).flat_map(|e| &e.quienes)).map(|l| l.len());
        let cuantos = match falta {
            _ if de_bandos && lados.iter().any(|l| *l < hacen_falta / 2) => {
                format!(" Todavía {}.", super::bandos::faltan(hacen_falta / 2, lados))
            }
            _ if de_bandos => String::new(),
            0 => String::new(),
            1 => " Falta un jugador.".to_string(),
            n => format!(" Faltan {n} jugadores."),
        };
        if let Some(seg) = evento.filter(|s| *s > 0) {
            nota += &format!(" Empieza en {}.", duracion(seg));
        } else if reservado {
            nota += " Empieza cuando termine el evento.";
        }
        let yo = self.users[ui as usize].name.clone();
        for &i in &quienes {
            if let Some(j) = self.battle_jugador(i) {
                j.actuo = Some(desde);
            }
            let quien = if i == ui { "Estás".to_string() } else { format!("{yo} te anotó: estás") };
            let t = format!("{quien} en la cola de {cual}.{cuantos}{nota} Mientras tanto podés pelear en el Coliseo.");
            self.write_console_msg(1, i, &t, font::GUILD);
            if i != ui {
                self.battle_mandar_cola(i, false);
            }
        }
        Ok(())
    }

    /// Lo saca de la cola, con los que se habían anotado con él. `false`: no estaba.
    pub(super) fn battle_salir_de_cola(&mut self, ui: i16, que: &str) -> bool {
        let nombre = self.users[ui as usize].name.clone();
        self.battle_sacar_de_cola(&nombre, que)
    }

    fn battle_sacar_de_cola(&mut self, nombre: &str, que: &str) -> bool {
        let clave = nombre.to_uppercase();
        let Some(b) = &mut self.battle else { return false };
        let Some(i) = b.colas.anotados.iter().position(|e| e.quienes.contains(&clave)) else { return false };
        let e = b.colas.anotados.remove(i);
        let cual = b.nombre_de_cola(e.modo);
        for n in &e.quienes {
            let i = self.usuario_conectado(n);
            if i > 0 {
                let t = if *n == clave {
                    format!("Saliste de la cola de {cual}.")
                } else {
                    format!("{nombre} {que}: tu grupo ya no espera la {cual}.")
                };
                self.write_console_msg(1, i, &t, font::INFO);
                self.battle_mandar_cola(i, false);
            }
        }
        true
    }

    /// Se desconecta: pierde la partida que esté jugando y sale de la cola.
    pub(crate) fn battle_al_salir(&mut self, ui: i16) {
        if !self.en_battle() || !self.users[ui as usize].flags.user_logged {
            return;
        }
        if let Err(e) = self.battle_dejar_partida(ui, Salida::Desconexion) {
            tracing::error!("battle_al_salir: {e}");
        }
        self.battle_salir_de_cola(ui, "se desconectó");
        self.battle_salir_de_torneo(ui);
    }

    /// La ventana de colas.
    pub(super) fn battle_mandar_cola(&mut self, ui: i16, abrir: bool) {
        let (ahora, hoy) = (self.get_tick_count(), self.battle_fechas());
        let clave = self.users[ui as usize].name.to_uppercase();
        let jugando = self.battle_partida_de(ui);
        let Some(b) = &self.battle else { return };
        let j = b.jugadores.get(&clave);
        let seg = |ms: u32| (ms / 1000).min(i16::MAX as u32) as i16;
        let espera = b.colas.anotados.iter().find(|e| e.quienes.contains(&clave));
        let falta = j.and_then(|j| j.pena_cola).map_or(0, |t| t.wrapping_sub(ahora) as i32).max(0) as u32;
        let (estado, modo, segundos) = if let Some(p) = jugando.and_then(|id| b.partida(id)) {
            (estado_cola::JUGANDO, p.modo as u8, 0)
        } else if let Some(e) = espera {
            (estado_cola::ESPERANDO, e.modo as u8, seg(ahora.wrapping_sub(e.desde)))
        } else if falta > 0 {
            (estado_cola::PENADO, 0, seg(falta).max(1))
        } else {
            (estado_cola::LIBRE, 0, 0)
        };
        let modos = Modo::TODOS
            .map(|m| {
                let n = |d: Dato| {
                    let t = j.and_then(|j| j.registro.de(ao_protocol::battle::Periodo::Temporada, hoy));
                    t.map_or(0, |t| t[d]).min(i16::MAX as i64) as i16
                };
                InfoCola {
                    en_cola: b.colas.jugadores(m).min(255) as u8,
                    partidas: b.partidas.iter().filter(|p| p.modo == m).count().min(255) as u8,
                    minimo: b.minimo(m).min(255) as u8,
                    elo: if m.con_elo() { self.battle_elo(&clave, m) as i16 } else { 0 },
                    ganadas: n(Dato::ganadas(m)),
                    perdidas: n(Dato::perdidas(m)),
                }
            })
            .to_vec();
        self.battle_extra(ui, &PaqueteExtra::BattleCola { abrir, estado, modo, segundos, modos });
    }

    /// Elo de la temporada; el que todavía no jugó tiene el inicial.
    pub(super) fn battle_elo(&self, nombre: &str, m: Modo) -> i32 {
        let Some(b) = &self.battle else { return 0 };
        let e = b.jugadores.get(&nombre.to_uppercase()).map_or(0, |j| j.registro.elo(self.battle_fechas(), m));
        if e > 0 {
            e
        } else {
            b.datos.salas.elo_inicial
        }
    }

    /// Partidas de hoy entre los de un grupo y los del otro: las de los que menos se cruzaron.
    /// `None` si alguno es de la misma cuenta o conexión que uno del otro.
    fn battle_veces(&self, m: Modo, a: &[String], b: &[String]) -> Option<i32> {
        let hoy = self.battle_dia();
        let mut menos = i32::MAX;
        for x in a {
            for y in b {
                if self.battle_mismo_origen(self.usuario_conectado(x), self.usuario_conectado(y)) {
                    return None;
                }
                let j = self.battle.as_ref()?.jugadores.get(x);
                menos = menos.min(j.map_or(0, |j| j.veces_contra(y, m, hoy)));
            }
        }
        Some(menos)
    }

    /// Cada segundo: saca a los que ya no pueden jugar y arranca las partidas que se arman.
    pub(super) fn battle_colas_segundo(&mut self) -> VbResult<()> {
        let Some(b) = &self.battle else { return Ok(()) };
        if b.colas.anotados.is_empty() && b.evento.is_none() {
            return Ok(());
        }
        let datos = b.datos.clone();
        let ahora = self.get_tick_count();
        let quieto = datos.colas.ausente_min.max(0) as u32 * 60_000;
        for (m, n) in b.colas.anotados.iter().flat_map(|e| e.quienes.iter().map(|n| (e.modo, n.clone()))).collect::<Vec<_>>() {
            let ui = self.usuario_conectado(&n);
            if ui <= 0 {
                self.battle_sacar_de_cola(&n, "se desconectó");
                continue;
            }
            let nombre = self.users[ui as usize].name.clone();
            // El evento tiene su hora: al que lo espera quieto no se lo saca.
            let dormido = quieto > 0
                && !m.es_evento()
                && !(m == Modo::Equipos && self.battle.as_ref().is_some_and(|b| b.cola_de_bandos()))
                && self.battle_jugador(ui).and_then(|j| j.actuo).is_some_and(|t| ahora.wrapping_sub(t) >= quieto);
            if dormido {
                self.write_console_msg(1, ui, "Estuviste un rato sin hacer nada.", font::INFO);
                self.battle_sacar_de_cola(&nombre, "está ausente");
            } else if let Some(porque) = self.battle_rechazo_cola(ui, m) {
                self.write_console_msg(1, ui, &format!("No podés seguir en la cola: {porque}."), font::INFO);
                self.battle_sacar_de_cola(&nombre, "ya no puede jugar");
            }
        }
        for m in [Modo::Uno, Modo::Dos] {
            while let Some(sala) = self.battle_sala_libre(m) {
                let (listos, grupos) = self.battle_listos(m);
                let c = cruzar(&datos.salas, m as usize + 1, &grupos, &|a, b| self.battle_veces(m, &listos[a], &listos[b]));
                let Some(c) = c else { break };
                let lados = c.lados.map(|l| l.iter().flat_map(|i| listos[*i].clone()).collect());
                self.battle_empezar(m, sala, lados, c.media, c.cuenta)?;
            }
        }
        for m in Modo::DE_EQUIPOS {
            self.battle_cola_de_equipos(m)?;
        }
        Ok(())
    }

    /// Arranca una batalla por equipos si están los que hacen falta. Con el mínimo alcanza, pero se
    /// espera un poco por si llegan más; la del evento anunciado, hasta su hora.
    fn battle_cola_de_equipos(&mut self, m: Modo) -> VbResult<()> {
        let ahora = self.get_tick_count();
        let hora = self.battle_hora();
        let Some(b) = &self.battle else { return Ok(()) };
        let evento = b.evento_de(m).map(|e| e.empieza);
        if (evento.is_none() && (m.es_evento() || b.mapa_reservado(m))) || evento.is_some_and(|t| hora < t) {
            return Ok(());
        }
        let t = b.tabla_de(m);
        let anotados = b.colas.jugadores(m);
        let (listos, grupos) = self.battle_listos(m);
        // En la batalla de bandos cada grupo ya tiene su lado, y cuentan los que tienen con quién.
        let bandos = b.evento_de(m).is_some_and(|e| e.bandos).then(|| b.por_bando(listos.iter().flatten()));
        let presentes: usize = listos.iter().map(Vec::len).sum();
        let hay = bandos.as_ref().map_or(presentes, |l| 2 * l[0].len().min(l[1].len()));
        let alcanzan = hay >= t.minimo as usize;
        if let Some(empieza) = evento {
            // Al que llegó a la hora peleando en el Coliseo se lo espera un poco.
            if alcanzan && presentes < anotados && hora - empieza < TERMINAR_PELEA_SEG {
                return Ok(());
            }
            if !alcanzan {
                let faltan = match &bandos {
                    Some(l) => super::bandos::faltan(t.minimo as usize / 2, l.each_ref().map(Vec::len)),
                    None => match t.minimo as usize - hay {
                        1 => "falta un jugador".to_string(),
                        n => format!("faltan {n} jugadores"),
                    },
                };
                if !self.battle_evento_incompleto(&faltan) {
                    return Ok(());
                }
            }
        } else if let Some(b) = &mut self.battle {
            if !alcanzan {
                b.colas.alcanzan = None;
                return Ok(());
            }
            let desde = *b.colas.alcanzan.get_or_insert(ahora);
            if hay < t.maximo as usize && ahora.wrapping_sub(desde) < t.espera_seg.max(0) as u32 * 1000 {
                return Ok(());
            }
        }
        if !alcanzan {
            return Ok(());
        }
        let de_bandos = bandos.is_some();
        let lados = match bandos {
            Some(l) => Some(armar_bandos(l, t.maximo as usize)),
            None => armar_equipos(&t, &grupos).map(|e| e.map(|l| l.iter().flat_map(|i| listos[*i].clone()).collect())),
        };
        if let (Some(sala), Some(lados)) = (self.battle_sala_libre(m), lados) {
            self.battle_empezar_partida(m, sala, lados, Trato { cuenta: true, bandos: de_bandos, ..Default::default() })?;
            if evento.is_some() {
                self.battle_quitar_evento("El evento empezó y quedaste afuera: entran los primeros que se anotan, en equipos iguales.");
            }
            if let Some(b) = &mut self.battle {
                b.colas.alcanzan = None;
            }
        }
        Ok(())
    }

    /// Los anotados en `m` que pueden jugar ya: todos los del grupo vivos y sin pelear.
    fn battle_listos(&self, m: Modo) -> (Vec<Vec<String>>, Vec<Grupo>) {
        let ahora = self.get_tick_count();
        let anotados = self.battle.iter().flat_map(|b| &b.colas.anotados);
        anotados
            .filter(|e| e.modo == m)
            .filter(|e| {
                e.quienes.iter().all(|n| {
                    let ui = self.usuario_conectado(n);
                    ui > 0 && self.users[ui as usize].flags.muerto == 0 && self.espera_combate_runa(ui) == 0
                })
            })
            .map(|e| {
                let candidato = |n: &String| {
                    let ui = self.usuario_conectado(n);
                    Candidato { elo: self.battle_elo(n, m), pe: self.battle_poder(ui), clase: self.users[ui as usize].clase }
                };
                let espera = (ahora.wrapping_sub(e.desde) / 1000).min(i32::MAX as u32) as i32;
                (e.quienes.clone(), Grupo { jugadores: e.quienes.iter().map(candidato).collect(), espera })
            })
            .unzip()
    }

    /// Una sala sin partida, al azar.
    pub(super) fn battle_sala_libre(&mut self, m: Modo) -> Option<usize> {
        let b = self.battle.as_ref()?;
        // Los modos de equipos pueden compartir mapa.
        let mapa = |m: Modo, sala: usize| b.datos.lugares(m)[sala].mapa;
        let ocupada = |i: &usize| {
            b.partidas.iter().any(|p| if p.modo == m { p.sala == *i } else { mapa(p.modo, p.sala) == mapa(m, *i) })
        };
        let libres: Vec<usize> = (0..b.datos.lugares(m).len()).filter(|i| !ocupada(i)).collect();
        if libres.is_empty() {
            return None;
        }
        Some(libres[self.rng.random_number(1, libres.len() as i32) as usize - 1])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duraciones() {
        let v: Vec<String> = [1, 40, 60, 61, 900].iter().map(|s| duracion(*s)).collect();
        assert_eq!(v, ["1 segundo", "40 segundos", "1 minuto", "2 minutos", "15 minutos"]);
    }
}

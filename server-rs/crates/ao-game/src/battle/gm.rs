//! Moderación del battle (PLAN-BATTLEMAP 7, D-496): `/BATTLE` de los GMs, el congelado y las
//! denuncias de los jugadores.
//!
//! Con `PANEL` adelante (`BATTLE PANEL INFO nick`) la respuesta va al panel de `/MOD` del cliente
//! (`PaqueteExtra::BattleGm`); sin eso, a la consola.

use super::partidas::Salida;
use super::ranking::{nombre_clase, nombre_raza};
use super::stats::{Dato, Numeros};
use super::Jugador;
use crate::consts::MAXORO;
use crate::send::{console_msg, font, SendTarget};
use crate::world::World;
use ao_data::consts::player_type as pt;
use ao_protocol::battle::{centesimas, miles, tema_gm, Periodo};
use ao_protocol::PaqueteExtra;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use vb6compat::ini::ProfileFile;
use vb6compat::VbResult;

/// Lo último de cada registro que se mira (bytes).
const COLA: u64 = 512 * 1024;
/// Muertes entre dos y denuncias que se muestran.
const MUERTES: usize = 20;
const DENUNCIAS: usize = 50;
/// Letras que entran en una denuncia.
const LARGO_MOTIVO: usize = 200;
/// Lo más que se puede dar o sacar de una vez.
const TOPE_MONEDAS: i32 = 1_000_000;

/// Lo que se le dice al congelado, en el momento y cada vez que entra.
pub(super) const MSG_CONGELADO: &str =
    "Un GM congeló tu personaje: podés jugar, pero no ganás monedas ni aparecés en el ranking.";

const AYUDA: [&str; 13] = [
    "/BATTLE INFO nick: monedas, estadísticas, conexión y sospechas.",
    "/BATTLE ENTRE nick otro: las últimas 20 muertes entre los dos.",
    "/BATTLE DENUNCIAS: las últimas denuncias.",
    "/BATTLE SACAR nick: lo manda a la base.",
    "/BATTLE CONGELAR nick (o DESCONGELAR): juega, pero no gana monedas ni está en el ranking.",
    "/BATTLE BANRANKED nick días: no puede jugar arenas de 1 ni de 2 (0 días: puede de nuevo).",
    "/BATTLE MONEDAS nick ±n motivo: le da o le saca monedas.",
    "/BATTLE RESETSTATS nick temporada: le borra las estadísticas de esa temporada, y sus títulos.",
    "/BATTLE EVENTO BANDERA, COLINA o EQUIPOS: lo lanza. Después puede ir con cuántos jugadores y en cuántos minutos. Con CANCELAR, lo suspende.",
    "/BATTLE TORNEO: abre la inscripción de un torneo. Después puede ir cuánto sale, cuántos entran y en cuántos minutos empieza. Con CANCELAR, lo suspende y devuelve las monedas.",
    "/BATTLE CLAN nombre: quiénes son y cómo va. Con NOMBRE, el clan y otro nombre, se lo cambia; con DISOLVER y el clan, lo termina.",
    "/BATTLE TEMPORADA: cuándo termina. Con CERRAR y el número de la temporada, termina ahora.",
    "Si el nombre tiene espacios, van con +: Ana+María. Todo funciona aunque no esté conectado, menos SACAR.",
];

/// Lo último de un registro, línea por línea. Si el de esta semana queda corto, lo completa con el
/// anterior (`.1`, el que logrotate todavía no comprimió).
fn cola(path: &Path, bytes: u64) -> Vec<String> {
    let (mut b, entero) = cola_de(path, bytes);
    if entero {
        let mut viejo = path.as_os_str().to_owned();
        viejo.push(".1");
        let nuevo = std::mem::take(&mut b);
        b = cola_de(Path::new(&viejo), bytes - nuevo.len() as u64).0;
        b.extend(nuevo);
    }
    vb6compat::encoding::decode_text_file(&b).lines().map(str::to_string).collect()
}

/// Los últimos `bytes` de un archivo, sin la primera línea si quedó cortada, y si entró entero.
fn cola_de(path: &Path, bytes: u64) -> (Vec<u8>, bool) {
    let leer = || -> std::io::Result<(Vec<u8>, bool)> {
        let mut f = std::fs::File::open(path)?;
        let largo = f.metadata()?.len();
        f.seek(SeekFrom::Start(largo.saturating_sub(bytes)))?;
        let mut b = Vec::new();
        f.take(bytes).read_to_end(&mut b)?;
        if largo > bytes {
            let corte = b.iter().position(|c| *c == b'\n').map_or(b.len(), |i| i + 1);
            b.drain(..corte);
        }
        Ok((b, largo <= bytes))
    };
    // Si no está (recién rotado), cuenta como vacío y entero.
    leer().unwrap_or((Vec::new(), true))
}

/// ¿La línea nombra a `nick` como palabra entera?
fn nombra(linea: &str, nick: &str) -> bool {
    let (l, n) = (linea.to_uppercase(), nick.to_uppercase());
    let letra = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    !n.is_empty()
        && l.match_indices(&n).any(|(i, _)| {
            !letra(l[..i].chars().next_back()) && !letra(l[i + n.len()..].chars().next())
        })
}

/// Una línea de `Battle-Muertes.csv` para mostrar: fecha, asesino, víctima, monedas y detalle.
fn muerte_entre(linea: &str, a: &str, b: &str) -> Option<Vec<String>> {
    let c: Vec<&str> = linea.split(';').collect();
    let (ase, vic) = (*c.get(1)?, *c.get(5)?);
    let es = |x: &str, y: &str| x.eq_ignore_ascii_case(a) && y.eq_ignore_ascii_case(b);
    (es(ase, vic) || es(vic, ase)).then(|| {
        let de = |i: usize| c.get(i).unwrap_or(&"").to_string();
        vec![de(0), ase.to_string(), vic.to_string(), de(11), format!("{} ({})", de(12), de(10))]
    })
}

/// `/DENUNCIAR nick motivo`: el nombre más largo que exista entre las primeras palabras, y el resto.
fn partir_denuncia(texto: &str, existe: impl Fn(&str) -> Option<String>) -> Option<(String, String)> {
    let p: Vec<&str> = texto.split_whitespace().collect();
    (1..=p.len().min(6)).rev().find_map(|n| {
        let nombre = existe(&p[..n].join(" ").replace('+', " "))?;
        Some((nombre, p[n..].join(" ")))
    })
}

/// Una línea de números de un período.
fn linea_numeros(n: &Numeros) -> String {
    let v = |d: Dato| miles(n[d].min(i32::MAX as i64) as i32);
    format!(
        "mató {}, murió {}, asist. {}, K/D {}, monedas {}",
        v(Dato::Muertes),
        v(Dato::Recibidas),
        v(Dato::Asistencias),
        centesimas((n.kd() * 100.0) as i32),
        v(Dato::Ganadas)
    )
}

/// Lo que se le contesta a un `/BATTLE`.
struct Respuesta {
    tema: u8,
    titulo: String,
    filas: Vec<Vec<String>>,
}

fn aviso(t: impl Into<String>) -> Respuesta {
    Respuesta { tema: tema_gm::AVISO, titulo: t.into(), filas: Vec::new() }
}

impl World {
    /// `/BATTLE [PANEL] SUBCOMANDO ...`. Al que no es GM le contesta como a cualquier cosa que no va.
    pub(crate) fn battle_comando_gm(&mut self, ui: i16, args: &str) -> VbResult<()> {
        if !self.es_gm(ui) {
            self.write_console_msg(1, ui, super::permitido::MSG_NO_DISPONIBLE, font::INFO);
            return Ok(());
        }
        let args = args.trim();
        let (panel, args) = match args.split_once(' ') {
            Some((p, resto)) if p.eq_ignore_ascii_case("PANEL") => (true, resto.trim()),
            _ => (false, args),
        };
        let r = self.battle_gm(ui, args)?;
        if panel {
            let p = PaqueteExtra::BattleGm { tema: r.tema, titulo: r.titulo, filas: r.filas };
            self.battle_extra(ui, &p);
            return Ok(());
        }
        let mut lineas = vec![r.titulo];
        lineas.extend(r.filas.iter().map(|f| match (r.tema, &f[..]) {
            (tema_gm::FICHA, [que, valor]) => format!("{que}: {valor}"),
            (tema_gm::MUERTES, [cuando, ase, vic, monedas, detalle]) if monedas == "0" => {
                format!("{cuando} {ase} mató a {vic}: sin monedas, {detalle}")
            }
            (tema_gm::MUERTES, [cuando, ase, vic, monedas, detalle]) => {
                format!("{cuando} {ase} mató a {vic}: {monedas} monedas, {detalle}")
            }
            (tema_gm::DENUNCIAS, [cuando, quien, contra, motivo]) => format!("{cuando} {quien} contra {contra}: {motivo}"),
            _ => f.join(" "),
        }));
        for l in lineas {
            self.write_console_msg(1, ui, &l, font::INFO);
        }
        Ok(())
    }

    fn battle_gm(&mut self, ui: i16, args: &str) -> VbResult<Respuesta> {
        let mut p = args.split_whitespace();
        let sub = p.next().unwrap_or("").to_uppercase();
        let resto: Vec<&str> = p.collect();
        let ayuda = || Respuesta {
            tema: tema_gm::AVISO,
            titulo: "Comandos del battle:".into(),
            filas: AYUDA.iter().map(|l| vec![l.to_string()]).collect(),
        };
        // Quién puede: mirar, cualquier GM; mover a un jugador, desde Semidiós; tocar monedas o
        // estadísticas, Dios y Administrador.
        let rango = self.users[ui as usize].flags.privilegios;
        let alcanza = |r: i32| rango & pt::ROLE_MASTER == 0 && rango & r != 0;
        let mover = alcanza(pt::ADMIN | pt::DIOS | pt::SEMI_DIOS);
        let tocar = alcanza(pt::ADMIN | pt::DIOS);
        let puede = match sub.as_str() {
            "SACAR" | "CONGELAR" | "DESCONGELAR" | "BANRANKED" | "EVENTO" | "TORNEO" => mover,
            "MONEDAS" | "RESETSTATS" => tocar,
            _ => true,
        };
        if !puede {
            return Ok(aviso("Tu rango no alcanza para ese comando."));
        }
        if sub == "DENUNCIAS" {
            return Ok(self.battle_gm_denuncias());
        }
        if sub == "EVENTO" {
            let gm = self.users[ui as usize].name.clone();
            return Ok(aviso(self.battle_gm_evento(&resto, &gm)));
        }
        if sub == "TORNEO" {
            let gm = self.users[ui as usize].name.clone();
            return Ok(aviso(self.battle_gm_torneo(&resto, &gm)?));
        }
        if sub == "CLAN" {
            let gm = self.users[ui as usize].name.clone();
            return Ok(aviso(self.battle_gm_clan(&resto, tocar, &gm)));
        }
        if sub == "TEMPORADA" {
            return Ok(self.battle_gm_temporada(ui, &resto, tocar));
        }
        if !["INFO", "ENTRE", "SACAR", "CONGELAR", "DESCONGELAR", "BANRANKED", "MONEDAS", "RESETSTATS"].contains(&sub.as_str()) {
            return Ok(ayuda());
        }
        // Sin parámetros después, el nombre puede ir con espacios.
        let entero = matches!(sub.as_str(), "INFO" | "SACAR" | "CONGELAR" | "DESCONGELAR");
        let pedido = if entero { resto.join(" ") } else { resto.first().unwrap_or(&"").to_string() };
        let Some(nombre) = self.battle_nombre(ui, &pedido) else {
            return Ok(aviso(format!("No hay ningún personaje de batalla que se llame {pedido:?}.")));
        };
        let gm = self.users[ui as usize].name.clone();
        let destino = self.usuario_conectado(&nombre);
        Ok(match sub.as_str() {
            "INFO" => self.battle_gm_ficha(&nombre, mover),
            "ENTRE" => {
                let otro = resto.get(1).copied().unwrap_or("");
                match self.battle_nombre(ui, otro) {
                    Some(otro) => self.battle_gm_entre(&nombre, &otro),
                    None => aviso("Faltan los dos nombres: /BATTLE ENTRE nick otro."),
                }
            }
            "SACAR" => {
                if destino <= 0 {
                    return Ok(aviso(format!("El personaje {nombre} no está conectado.")));
                }
                if self.battle_pos_base().is_some_and(|b| b.map == self.users[destino as usize].pos.map) {
                    return Ok(aviso(format!("{nombre} ya está en la base.")));
                }
                if !self.battle_dejar_partida(destino, Salida::Gm)? {
                    self.battle_volver_a_base(destino)?;
                }
                self.write_console_msg(1, destino, "Un GM te mandó a la base.", font::GUILD);
                self.battle_log_gm(&gm, &format!("mandó a la base a {nombre}"));
                aviso(format!("{nombre} está en la base."))
            }
            "CONGELAR" | "DESCONGELAR" => {
                let si = sub == "CONGELAR";
                let Some(b) = &mut self.battle else { return Ok(ayuda()) };
                if std::mem::replace(&mut b.jugador(&nombre).congelado, si) == si {
                    return Ok(aviso(format!("El personaje {nombre} {} congelado.", if si { "ya estaba" } else { "no estaba" })));
                }
                self.battle_guardar_de(&nombre);
                self.battle_log_gm(&gm, &format!("{} a {nombre}", if si { "congeló" } else { "descongeló" }));
                if destino > 0 {
                    let m = if si {
                        MSG_CONGELADO
                    } else {
                        "Un GM descongeló tu personaje: volvés a ganar monedas y a aparecer en el ranking."
                    };
                    self.write_console_msg(1, destino, m, font::GUILD);
                }
                aviso(if si {
                    format!("Se congeló a {nombre}: no gana monedas ni aparece en el ranking.")
                } else {
                    format!("Se descongeló a {nombre}.")
                })
            }
            "BANRANKED" => {
                let Some(dias) = resto.get(1).and_then(|d| d.parse::<i32>().ok()).filter(|d| (0..=3650).contains(d)) else {
                    return Ok(aviso("Va así: /BATTLE BANRANKED nick 7 (los días; 0 para que vuelva a jugar)."));
                };
                let hasta = self.battle_dia() + dias - 1;
                let Some(b) = &mut self.battle else { return Ok(ayuda()) };
                b.jugador(&nombre).vetado = if dias > 0 { hasta } else { 0 };
                self.battle_guardar_de(&nombre);
                let (que, m) = if dias > 0 {
                    let d = if dias == 1 { "1 día".to_string() } else { format!("{dias} días") };
                    (format!("sin arenas por {d}"), format!("Un GM no te deja jugar arenas por {d}."))
                } else {
                    ("puede jugar arenas de nuevo".to_string(), "Un GM te deja jugar arenas de nuevo.".to_string())
                };
                self.battle_log_gm(&gm, &format!("BANRANKED a {nombre}: {que}"));
                if destino > 0 {
                    self.write_console_msg(1, destino, &m, font::GUILD);
                }
                aviso(format!("{nombre}: {que}."))
            }
            "MONEDAS" => {
                let n = resto.get(1).and_then(|x| x.replace('.', "").parse::<i32>().ok()).unwrap_or(0);
                let motivo = resto.get(2..).unwrap_or(&[]).join(" ");
                if n == 0 || n.abs() > TOPE_MONEDAS || motivo.is_empty() {
                    return Ok(aviso(format!(
                        "Va así: /BATTLE MONEDAS nick 500 motivo (con - para sacar, hasta {} por vez). El motivo es obligatorio.",
                        miles(TOPE_MONEDAS)
                    )));
                }
                self.battle_gm_monedas(&gm, &nombre, destino, n, &motivo)
            }
            _ => {
                let actual = self.battle_fechas().temporada;
                let t = match resto.get(1) {
                    None => Some(actual),
                    Some(t) => t.parse::<i32>().ok().filter(|t| (1..=actual).contains(t)),
                };
                let Some(t) = t else {
                    return Ok(aviso(format!("La temporada va de 1 a {actual}.")));
                };
                self.battle_gm_borrar(&gm, &nombre, destino, t)
            }
        })
    }

    /// `/BATTLE TEMPORADA [CERRAR n]`. El número es para no cerrar dos por apretar dos veces.
    fn battle_gm_temporada(&mut self, ui: i16, resto: &[&str], puede: bool) -> Respuesta {
        let Some(n) = self.battle.as_ref().map(|b| b.temporada.numero) else { return aviso("") };
        if !resto.first().is_some_and(|x| x.eq_ignore_ascii_case("CERRAR")) {
            return aviso(self.battle_temporada_texto().join(" "));
        }
        if !puede {
            return aviso("Tu rango no alcanza para ese comando.");
        }
        if resto.get(1).and_then(|x| x.parse().ok()) != Some(n) {
            return aviso(format!("Para terminar ahora la temporada {n}, escribí /BATTLE TEMPORADA CERRAR {n}. No se puede deshacer."));
        }
        let gm = self.users[ui as usize].name.clone();
        match self.battle_cerrar_temporada() {
            Ok(p) => {
                self.battle_log_gm(&gm, &format!("cerró la temporada {n}"));
                aviso(format!("Terminó la temporada {n}, con {} premios. Empezó la {}.", p.len(), n + 1))
            }
            Err(e) => aviso(format!("No se pudo cerrar la temporada: {e}")),
        }
    }

    /// El nombre como está escrito, si es de un personaje de batalla. `YO` es el que pregunta.
    fn battle_nombre(&self, ui: i16, pedido: &str) -> Option<String> {
        let n = pedido.replace('+', " ").trim().to_uppercase();
        let n = if n == "YO" { self.users[ui as usize].name.to_uppercase() } else { n };
        let j = self.battle.as_ref()?.jugadores.get(&n)?;
        (!j.ficha.nombre.is_empty()).then(|| j.ficha.nombre.clone())
    }

    /// Lo que hizo un GM, en `Battle-GM.log` y en el registro del GM, como los demás comandos.
    pub(super) fn battle_log_gm(&self, gm: &str, que: &str) {
        self.append_log("Battle-GM.log", &[format!("{} {gm} {que}", self.fecha_hora())]);
        self.gma_log_gm(gm, &format!("/BATTLE: {que}"));
    }

    /// Guarda lo del battle del personaje en su archivo, esté conectado o no.
    pub(super) fn battle_guardar_de(&mut self, nombre: &str) {
        let (path, ahora) = (self.paths.charfile(nombre), self.battle_ahora());
        let Some(b) = &mut self.battle else { return };
        if !path.is_file() {
            return;
        }
        let mut f = ProfileFile::load(&path);
        b.jugador(nombre).escribir(&mut f, ahora);
        if let Err(e) = f.save(&path) {
            tracing::error!("No se pudo guardar el battle de {nombre}: {e}");
        }
    }

    fn battle_gm_monedas(&mut self, gm: &str, nombre: &str, destino: i16, n: i32, motivo: &str) -> Respuesta {
        let porque = format!("GM {gm}: {motivo}");
        let path = self.paths.charfile(nombre);
        let mut f = ProfileFile::load(&path);
        let habia: i32 = if destino > 0 {
            self.users[destino as usize].stats.gld
        } else {
            f.get("STATS", "GLD").trim().parse().unwrap_or(0)
        };
        // Lo que de verdad cambia: no se le puede sacar más de lo que tiene.
        let saldo = habia.saturating_add(n).clamp(0, MAXORO);
        let n = saldo - habia;
        if n == 0 {
            return aviso(format!("No cambió nada: {nombre} tiene {} monedas.", miles(saldo)));
        }
        if destino > 0 {
            self.battle_mover_monedas(destino, n, &porque);
            self.battle_mandar_barra(destino);
            let que = if n > 0 { "te dio" } else { "te sacó" };
            let m = format!("Un GM {que} {} monedas: {motivo}.", miles(n.abs()));
            self.write_console_msg(1, destino, &m, font::GUILD);
        } else {
            f.set("STATS", "GLD", Some(&saldo.to_string()));
            if let Err(e) = f.save(&path) {
                tracing::error!("No se pudo guardar {}: {e}", path.display());
                return aviso(format!("No se pudo guardar el archivo de {nombre}."));
            }
            let l = format!("{} {nombre} {n:+} (quedan {saldo}) {porque}", self.fecha_hora());
            self.append_log("Battle-Monedas.log", &[l]);
        }
        self.battle_log_gm(gm, &format!("le cambió las monedas a {nombre}: {n:+} ({motivo})"));
        aviso(format!("{nombre} tiene ahora {} monedas.", miles(saldo)))
    }

    fn battle_gm_borrar(&mut self, gm: &str, nombre: &str, destino: i16, t: i32) -> Respuesta {
        let path = self.paths.charfile(nombre);
        let hoy = self.battle_fechas();
        let mut f = ProfileFile::load(&path);
        let Some(b) = &mut self.battle else { return aviso("") };
        let j = b.jugador(nombre);
        j.registro.borrar_temporada(&mut f, hoy, t);
        j.adornos.sin_temporada(t);
        if t == hoy.temporada {
            j.racha = 0;
            j.bando.aporte.vaciar();
        }
        if let Err(e) = f.save(&path) {
            tracing::error!("No se pudo guardar {}: {e}", path.display());
        }
        self.battle_guardar_de(nombre);
        self.battle_corregir_fotos(|f| f.temporada == t && f.sacar(nombre));
        if destino > 0 {
            self.battle_mandar_barra(destino);
            self.battle_avisar_marca(destino);
            self.battle_avisar_adorno(destino);
            self.write_console_msg(1, destino, &format!("Un GM borró tus estadísticas de la temporada {t}."), font::GUILD);
        }
        self.battle_log_gm(gm, &format!("le borró las estadísticas de la temporada {t} a {nombre}"));
        aviso(format!("Se borraron las estadísticas de {nombre} en la temporada {t}."))
    }

    /// Todo lo que hace falta para decidir sobre un personaje. La conexión, desde Semidiós, como
    /// `/LASTIP`.
    fn battle_gm_ficha(&self, nombre: &str, con_ip: bool) -> Respuesta {
        let hoy = self.battle_fechas();
        let ahora = self.get_tick_count();
        let Some((b, j)) = self.battle.as_ref().and_then(|b| Some((b, b.jugadores.get(&nombre.to_uppercase())?))) else {
            return aviso("No hay ningún personaje de batalla con ese nombre.");
        };
        let ui = self.usuario_conectado(nombre);
        let archivo = ProfileFile::load(&self.paths.charfile(nombre));
        let u = &self.users[ui.max(0) as usize];
        let donde = if ui <= 0 {
            "desconectado".to_string()
        } else {
            let lugar = b.datos.arena(u.pos.map).map_or(b.datos.base_nombre.as_str(), |a| &a.nombre);
            format!("conectado, {lugar} ({}-{}-{})", u.pos.map, u.pos.x, u.pos.y)
        };
        let monedas = if ui > 0 { u.stats.gld } else { archivo.get("STATS", "GLD").trim().parse().unwrap_or(0) };
        let nada = Numeros::default();
        let n = |p: Periodo| j.registro.de(p, hoy).unwrap_or(&nada);
        let total = &j.registro.total;
        let v = |d: Dato| miles(total[d].min(i32::MAX as i64) as i32);
        let mut filas = vec![
            ("Personaje", format!("{} {}, {donde}", nombre_clase(j.ficha.clase), nombre_raza(j.ficha.raza))),
            ("Monedas", format!("{} (ganó {} y gastó {} en total)", miles(monedas), v(Dato::Ganadas), v(Dato::Gastadas))),
            ("Equipo", format!("poder {}", centesimas(j.ficha.pe as i32))),
            ("Racha", format!("{} (la más larga, {})", j.racha, v(Dato::RachaMax))),
            ("Hoy", linea_numeros(n(Periodo::Dia))),
            ("Semana", linea_numeros(n(Periodo::Semana))),
            ("Temporada", linea_numeros(n(Periodo::Temporada))),
            ("Total", linea_numeros(total)),
            ("Tiempo", {
                let h = |d: Dato| centesimas((total[d] * 100 / 3600).min(i32::MAX as i64) as i32);
                format!("{} horas conectado, {} peleando", h(Dato::SegConectado), h(Dato::SegPelea))
            }),
        ];
        if j.congelado {
            filas.insert(1, ("Congelado", "sí: no gana monedas ni aparece en el ranking".into()));
        }
        if con_ip {
            let ip = if ui > 0 { u.ip.clone() } else { archivo.get("INIT", "LastIP1") };
            let otros: Vec<&str> = (1..=self.last_user)
                .map(|i| (i, &self.users[i as usize]))
                .filter(|(i, o)| *i != ui && ui > 0 && o.flags.user_logged && o.ip == ip)
                .map(|(_, o)| o.name.as_str())
                .collect();
            let otros = if otros.is_empty() { String::new() } else { format!(", la misma que {}", otros.join(", ")) };
            filas.push(("Conexión", format!("{}{otros}", if ip.is_empty() { "sin datos" } else { ip.as_str() })));
        }
        let mas = a_quienes(j, ahora);
        if !mas.is_empty() {
            filas.push(("Última hora", format!("mató a {mas}")));
        }
        let con: Vec<&str> = j.marcados.iter().filter(|m| m.1 == hoy.dia).map(|m| m.0.as_str()).collect();
        if !con.is_empty() {
            filas.push(("Marcado", format!("hoy no cobra con {}", con.join(", "))));
        }
        let sospechas = cola(&self.paths.save("logs/Battle-Sospechas.log"), COLA);
        filas.extend(sospechas.iter().rev().filter(|l| nombra(l, nombre)).take(8).map(|l| {
            // Las conexiones van entre paréntesis.
            let l = if con_ip { l.as_str() } else { l.split(" (").next().unwrap_or(l) };
            ("Sospecha", l.to_string())
        }));
        let denuncias = cola(&self.paths.save("logs/Battle-Denuncias.log"), COLA);
        let contra = denuncias.iter().rev().filter_map(|l| partir_registro(l)).filter(|d| d[2].eq_ignore_ascii_case(nombre));
        filas.extend(contra.take(5).map(|d| ("Denuncia", format!("{} {}: {}", d[0], d[1], d[3]))));
        Respuesta {
            tema: tema_gm::FICHA,
            titulo: nombre.to_string(),
            filas: filas.into_iter().map(|(k, v)| vec![k.to_string(), v]).collect(),
        }
    }

    fn battle_gm_entre(&self, a: &str, b: &str) -> Respuesta {
        let filas: Vec<Vec<String>> = cola(&self.paths.save("logs/Battle-Muertes.csv"), COLA)
            .iter()
            .rev()
            .filter_map(|l| muerte_entre(l, a, b))
            .take(MUERTES)
            .collect();
        let de_a = filas.iter().filter(|f| f[1].eq_ignore_ascii_case(a)).count();
        let titulo = if filas.is_empty() {
            format!("{a} y {b} no se mataron nunca, que se sepa")
        } else {
            format!("Últimas {} muertes: {a} {de_a}, {b} {}", filas.len(), filas.len() - de_a)
        };
        Respuesta { tema: tema_gm::MUERTES, titulo, filas }
    }

    fn battle_gm_denuncias(&self) -> Respuesta {
        let l = cola(&self.paths.save("logs/Battle-Denuncias.log"), COLA);
        let filas: Vec<Vec<String>> = l.iter().rev().filter_map(|l| partir_registro(l)).take(DENUNCIAS).collect();
        let titulo = if filas.is_empty() { "No hay denuncias" } else { "Denuncias, de la última para atrás" };
        Respuesta { tema: tema_gm::DENUNCIAS, titulo: titulo.into(), filas }
    }

    /// `/DENUNCIAR nick motivo`: como mucho `DenunciasPorHora`; avisa a los GMs y queda anotada.
    pub(super) fn battle_denunciar(&mut self, ui: i16, texto: &str) {
        if self.users[ui as usize].flags.silenciado != 0 {
            return;
        }
        let ahora = self.get_tick_count();
        let quien = self.users[ui as usize].name.clone();
        let Some(b) = &self.battle else { return };
        let maximo = b.datos.abuso.denuncias_por_hora.max(0) as usize;
        let existe = |n: &str| b.jugadores.get(&n.to_uppercase()).map(|j| j.ficha.nombre.clone()).filter(|n| !n.is_empty());
        let partes = partir_denuncia(texto, existe);
        let Some(j) = self.battle_jugador(ui) else { return };
        j.denuncias.retain(|t| ahora.wrapping_sub(*t) < 3_600_000);
        let m = match partes {
            _ if j.denuncias.len() >= maximo => format!("Ya hiciste {maximo} denuncias en la última hora. Esperá un rato."),
            None => "No hay ningún personaje con ese nombre. Va así: /DENUNCIAR nick motivo.".to_string(),
            Some((contra, _)) if contra.eq_ignore_ascii_case(&quien) => "No podés denunciarte.".to_string(),
            Some((_, motivo)) if motivo.is_empty() => "Falta el motivo: /DENUNCIAR nick motivo.".to_string(),
            Some((contra, motivo)) => {
                j.denuncias.push(ahora);
                let motivo: String =
                    motivo.chars().filter(|c| !c.is_control()).map(|c| if c == '|' { '/' } else { c }).take(LARGO_MOTIVO).collect();
                self.append_log("Battle-Denuncias.log", &[format!("{} | {quien} | {contra} | {motivo}", self.fecha_hora())]);
                let a_los_gms = format!("Battle> {quien} denuncia a {contra}: {motivo}");
                self.send_data(SendTarget::ToAdmins, 0, &console_msg(1, &a_los_gms, font::GUILDMSG));
                format!("Tu denuncia contra {contra} quedó anotada. Un GM la va a mirar.")
            }
        };
        self.write_console_msg(1, ui, &m, font::INFO);
    }
}

/// "24/12/2026 21:40:00 | Anita | Betito | motivo" en sus cuatro partes.
fn partir_registro(l: &str) -> Option<Vec<String>> {
    let v: Vec<String> = l.splitn(4, " | ").map(str::to_string).collect();
    (v.len() == 4).then_some(v)
}

/// A quiénes mató en la última hora: "Betito 3, Carla 1".
fn a_quienes(j: &Jugador, ahora: u32) -> String {
    let mut n: Vec<(usize, &str)> = Vec::new();
    for v in j.victimas.iter().filter(|v| !v.asistencia && ahora.wrapping_sub(v.cuando) < 3_600_000) {
        match n.iter_mut().find(|x| x.1 == v.quien) {
            Some(x) => x.0 += 1,
            None => n.push((1, &v.quien)),
        }
    }
    n.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(b.1)));
    n.iter().take(6).map(|(n, q)| format!("{q} {n}")).collect::<Vec<_>>().join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quien_denuncia() {
        let existe = |n: &str| {
            ["Sir Galad", "Sir", "Ñandú"].iter().find(|x| x.to_uppercase() == n.to_uppercase()).map(|x| x.to_string())
        };
        let p = |t: &str| partir_denuncia(t, existe).map(|(a, b)| format!("{a}/{b}"));
        assert_eq!(p("sir galad se deja matar").as_deref(), Some("Sir Galad/se deja matar"));
        assert_eq!(p("Sir+Galad usa macros").as_deref(), Some("Sir Galad/usa macros"));
        assert_eq!(p("sir se deja matar").as_deref(), Some("Sir/se deja matar"));
        assert_eq!(p("ñandú").as_deref(), Some("Ñandú/"));
        assert_eq!(p("nadie hace trampa"), None);
        assert_eq!(p(""), None);
    }

    #[test]
    fn el_nombre_entero() {
        assert!(nombra("24/12/2026 21:00:00 Ana mató a Beto, que no se defendió", "ana"));
        assert!(nombra("... mató a Ñandú Veloz, que ...", "ÑANDÚ VELOZ"));
        assert!(!nombra("Anabel mató a Beto", "ana"));
        assert!(!nombra("Juliana mató a Beto", "ana"));
        assert!(!nombra("lo que sea", ""));
    }

    #[test]
    fn muertes_entre_dos() {
        let l = "24/12/2026 21:00:00;Ana;Mago;Humano;1.00;Beto;Clérigo;Elfo;0.50;118;coliseo;12;muerte 9";
        let v = muerte_entre(l, "BETO", "ana").unwrap();
        assert_eq!(v, ["24/12/2026 21:00:00", "Ana", "Beto", "12", "muerte 9 (coliseo)"]);
        assert_eq!(muerte_entre(l, "ana", "carla"), None);
        assert_eq!(muerte_entre("fecha;asesino;clase;raza;pe;victima;clase", "ana", "beto"), None);
        assert_eq!(muerte_entre("", "ana", "beto"), None);
    }

    #[test]
    fn la_cola_no_trae_una_linea_cortada() {
        let p = std::env::temp_dir().join(format!("coverao-cola-{}", std::process::id()));
        std::fs::write(&p, "primera\r\nsegunda\r\ntercera\r\n").unwrap();
        assert_eq!(cola(&p, 1000), ["primera", "segunda", "tercera"]);
        assert_eq!(cola(&p, 20), ["segunda", "tercera"]);
        // Recién rotado: sigue con el de la semana pasada.
        let viejo = p.with_extension("1");
        std::fs::write(&viejo, "vieja\r\ncero\r\n").unwrap();
        assert_eq!(cola(&p, 1000), ["vieja", "cero", "primera", "segunda", "tercera"]);
        assert_eq!(cola(&p, 20), ["segunda", "tercera"]);
        std::fs::remove_file(&viejo).unwrap();
        std::fs::remove_file(&p).unwrap();
        assert!(cola(&p, 1000).is_empty());
    }
}

//! Quién mató a quién, las asistencias, las monedas y los registros (D-487). Las cuentas están
//! en `monedas.rs`; acá se junta lo que pasó en la pelea y se paga.

use super::abuso::Ahora;
use super::adornos::Adornos;
use super::bandos::{Aporte, Bando};
use super::monedas::{con_tope_diario, por_asistencia, por_muerte, Muerte, CONGELADO};
use super::ranking::{nombre_clase, nombre_raza};
use super::stats::{Dato, Registro, SEC_TOTAL as SECCION};
use super::{Dano, Jugador, Victima};
use crate::consts::MAXORO;
use crate::send::{console_msg, font, SendTarget};
use crate::world::World;
use ao_data::accounts::normalize_name;
use ao_data::battle::{TablaAbuso, TablaMonedas};
use ao_protocol::battle::Modo;
use ao_protocol::PaqueteExtra;
use std::path::Path;
use vb6compat::ini::ProfileFile;

const CABECERA_MUERTES: &str =
    "fecha;asesino;clase;raza;pe;victima;clase;raza;pe;mapa;modo;monedas;detalle";

impl World {
    // -------------------------------------------------------------- `[BALANCE]` (D-518)

    /// Los % de la clase de `ui`: daño, defensa y curación. En el mundo, 100.
    fn battle_balance(&self, ui: i16) -> [i32; 3] {
        let b = self.battle.as_ref().filter(|b| !b.datos.balance.is_empty());
        b.map_or([100; 3], |b| b.datos.balance_de(self.users[ui as usize].clase as u8))
    }

    pub(crate) fn battle_dano_por_clase(&self, att: i16, vic: i16, dano: i32) -> i32 {
        let (hace, defiende) = (self.battle_balance(att)[0], self.battle_balance(vic)[1]);
        if att == vic || hace == defiende || dano <= 0 {
            return dano;
        }
        (dano as i64 * hace as i64 / defiende as i64) as i32
    }

    /// Lo que cura un hechizo de `ui`.
    pub fn battle_cura_por_clase(&self, ui: i16, cura: i32) -> i32 {
        cura * self.battle_balance(ui)[2] / 100
    }

    // -------------------------------------------------------------- lo que pasa en la pelea

    /// `att` le sacó `dano` de vida a `vic` (la vida ya está restada).
    pub(crate) fn battle_dano(&mut self, att: i16, vic: i16, dano: i32) {
        let Some(b) = &self.battle else { return };
        let ventana = b.datos.monedas.asistencia_seg.max(0) as u32 * 1000;
        // Lo que pasó de 0 no es daño de verdad.
        let cuanto = dano + (self.users[vic as usize].stats.min_hp as i32).min(0);
        if att == vic || cuanto <= 0 {
            return;
        }
        let ahora = self.get_tick_count();
        let quien = self.users[att as usize].name.to_uppercase();
        self.battle_contar(att, Dato::DanoHecho, cuanto as i64);
        self.battle_contar(vic, Dato::DanoRecibido, cuanto as i64);
        let k_vic = self.users[vic as usize].name.to_uppercase();
        if let Some(j) = self.battle_jugador(att) {
            j.vida.sumar(&k_vic, cuanto);
        }
        if let Some(j) = self.battle_jugador(vic) {
            j.danos.retain(|d| ahora.wrapping_sub(d.cuando) <= ventana);
            j.hirio.clone_from(&quien);
            j.danos.push(Dano { quien, cuanto, cuando: ahora });
        }
    }

    /// `ui` le curó `vida` puntos a `a`, o (con 0) le sacó la parálisis o el veneno.
    pub(crate) fn battle_ayuda(&mut self, ui: i16, a: i16, vida: i32) {
        let Some(b) = &self.battle else { return };
        let ventana = b.datos.monedas.ayuda_seg.max(0) as u32 * 1000;
        if let (true, Some(j)) = (vida > 0, self.battle_jugador(a)) {
            j.vida.curado = true;
        }
        if ui == a {
            return;
        }
        let ahora = self.get_tick_count();
        let quien = self.users[ui as usize].name.to_uppercase();
        // Curar al que uno mismo lastimó, o al otro personaje propio, no es curación.
        let lo_hirio = self.battle_jugador(a).is_some_and(|j| j.hirio == quien);
        if !lo_hirio && !self.battle_mismo_origen(ui, a) {
            let (d, n) = if vida > 0 { (Dato::Curado, vida as i64) } else { (Dato::Auxilios, 1) };
            self.battle_contar(ui, d, n);
        }
        if let Some(j) = self.battle_jugador(a) {
            j.ayudas.retain(|(n, t)| *n != quien && ahora.wrapping_sub(*t) <= ventana);
            j.ayudas.push((quien, ahora));
        }
    }

    /// `ActStats` del battle: anota quién dio el golpe final. Se cobra en `UserDie`.
    pub(crate) fn battle_mato(&mut self, vic: i16, att: i16) {
        let quien = self.users[att as usize].name.to_uppercase();
        if let Some(j) = self.battle_jugador(vic) {
            j.mato = Some(quien);
        }
    }

    // -------------------------------------------------------------- la muerte

    /// La muerte de `vic`, con su equipo todavía puesto: estadísticas, monedas, avisos y registro.
    /// Sin golpe final (veneno), la muerte es del último que le pegó.
    pub(crate) fn battle_cobrar(&mut self, vic: i16) {
        let Some(b) = &self.battle else { return };
        let datos = b.datos.clone();
        let (t, a) = (&datos.monedas, &datos.abuso);
        let ahora = self.get_tick_count();
        let hoy = self.battle_fechas();
        let dia = hoy.dia;
        let Some(j) = self.battle_jugador(vic) else { return };
        let ventana = t.asistencia_seg.max(0) as u32 * 1000;
        let danos: Vec<Dano> =
            std::mem::take(&mut j.danos).into_iter().filter(|d| ahora.wrapping_sub(d.cuando) <= ventana).collect();
        let ultimo = j.mato.take().or_else(|| danos.last().map(|d| d.quien.clone()));
        let (racha_victima, aparecio) = (j.racha, j.aparecio);
        let ase = ultimo.map_or(0, |n| self.usuario_conectado(&n));
        let precio_vic = self.battle_precio(vic);
        if self.es_gm(vic) || (ase > 0 && self.es_gm(ase)) {
            // El staff no participa: ni paga, ni cobra, ni corta rachas.
            return;
        }
        let n_vic = self.users[vic as usize].name.clone();
        let partida = self.battle_partida_de(vic);
        let modo = partida.and_then(|id| self.battle.as_ref()?.partida(id)).map(|p| p.modo);
        if let (Some(id), Some(m)) = (partida, modo) {
            // El que se envenenó y siguió no le da la muerte a uno de afuera ni a sí mismo.
            let ase = if ase == vic || self.battle_partida_de(ase.max(0)) != partida { 0 } else { ase };
            let quienes = self.battle_ayudantes(ase, vic, &danos, t);
            self.battle_partida_caida(id, vic, ase, &quienes);
            if m.con_elo() {
                return self.battle_caida_en_arena(m, ase, vic);
            }
        }
        if ase <= 0 || ase == vic {
            // El que lo envenenó ya se fue: la muerte es suya igual.
            if let Some(j) = self.battle_jugador(vic) {
                j.registro.sumar(hoy, Dato::Recibidas, 1);
                j.racha = 0;
            }
            self.battle_mandar_barra(vic);
            if precio_vic > 0 {
                self.battle_avisar_marca(vic);
            }
            return;
        }
        let n_ase = self.users[ase as usize].name.clone();
        let (k_vic, k_ase) = (n_vic.to_uppercase(), n_ase.to_uppercase());
        let mismo_origen = self.battle_mismo_origen(ase, vic);
        let (pasiva, floja, nuevo) = (self.battle_pasiva(vic), self.battle_floja(ase, vic), self.battle_es_nuevo(vic));
        let intercambio = !mismo_origen && self.battle_intercambio(ase, vic, floja);
        let (pe_asesino, pe_victima) = (self.battle_poder(ase), self.battle_poder(vic));
        let dentro = |t: u32, seg: i32| ahora.wrapping_sub(t) <= seg.max(0) as u32 * 1000;
        // La primera sangre es una por día en el Coliseo y una por partida en los equipos.
        let sin_sangre = self.battle.as_ref().is_some_and(|b| match partida.and_then(|id| b.partida(id)) {
            Some(p) => !p.hubo_sangre,
            None => b.primera_sangre != dia,
        });
        let ayudantes = self.battle_ayudantes(ase, vic, &danos, t);
        let (c_ase, c_vic) = (self.users[ase as usize].clase, self.users[vic as usize].clase);
        let Some(j) = self.battle_jugador(ase) else { return };
        let m = Muerte {
            pe_asesino,
            pe_victima,
            previas: j.previas(&k_vic, false, ahora, a),
            mismo_origen,
            racha_asesino: j.racha,
            racha_victima,
            venganza: j.ultimo_asesino.as_ref().is_some_and(|(n, c)| *n == k_vic && dentro(*c, t.venganza_min * 60)),
            primera_sangre: sin_sangre,
            recien_aparecido: aparecio.is_some_and(|c| dentro(c, t.recien_aparecido_seg)),
            nuevo,
            pasiva,
            intercambio,
            congelado: j.congelado,
        };
        let pago = por_muerte(t, a, &m);
        if pago.cuenta {
            j.racha = pago.racha;
            let corto = racha_victima >= t.cortar_racha_desde;
            for (d, n) in [
                (Dato::Muertes, 1),
                (Dato::RachaMax, pago.racha as i64),
                (Dato::PrimerasSangres, i64::from(m.primera_sangre && pago.paga)),
                (Dato::RachasCortadas, i64::from(corto && pago.paga)),
                (Dato::Cabezas, i64::from(precio_vic > 0 && pago.paga)),
            ] {
                j.registro.sumar(hoy, d, n);
            }
            j.registro.contra(hoy, c_vic, true);
            j.victimas.push(Victima { quien: k_vic.clone(), cuando: ahora, asistencia: false, floja });
            if m.venganza {
                j.ultimo_asesino = None;
            }
            if let Some(v) = self.battle_jugador(vic) {
                v.registro.sumar(hoy, Dato::Recibidas, 1);
                v.registro.contra(hoy, c_ase, false);
                v.racha = 0;
                v.ultimo_asesino = Some((k_ase.clone(), ahora));
            }
        }
        let cobro = self.battle_dar_monedas(ase, pago.total(), &format!("mató a {n_vic} ({})", pago.detalle()));
        let motivo = pago.motivo();
        let mut porque: Vec<&str> = pago.notas.clone();
        porque.extend((!motivo.is_empty()).then_some(motivo.as_str()));
        let porque = if porque.is_empty() { String::new() } else { format!(" ({})", porque.join(", ")) };
        let texto = if pago.paga {
            let rival = [k_vic.as_str()];
            let mut suma: Vec<String> = self.battle_sumar_al_bando(&k_ase, &rival, datos.bandos.muerte).into_iter().collect();
            suma.extend(self.battle_sumar_al_clan(&k_ase, &rival, datos.bandos.muerte));
            let suma = if suma.is_empty() { String::new() } else { format!(" Y {}.", suma.join(" y ")) };
            format!("Mataste a {n_vic}: {cobro} monedas{porque}.{suma}")
        } else {
            format!("Mataste a {n_vic}: sin monedas{porque}.")
        };
        self.write_console_msg(2, ase, &texto, font::FIGHT);
        self.write_console_msg(2, vic, &format!("¡{n_ase} te mató!"), font::FIGHT);

        for n in ayudantes {
            let ui = self.usuario_conectado(&n);
            if ui <= 0 || !pago.paga || self.es_gm(ui) || self.battle_mismo_origen(ui, vic) {
                continue;
            }
            let Some(j) = self.battle_jugador(ui) else { continue };
            if j.congelado {
                continue;
            }
            let gana = por_asistencia(t, a, j.previas(&k_vic, true, ahora, a));
            j.registro.sumar(hoy, Dato::Asistencias, 1);
            j.victimas.push(Victima { quien: k_vic.clone(), cuando: ahora, asistencia: true, floja: false });
            let cobro = self.battle_dar_monedas(ui, gana, &format!("asistencia: {n_ase} mató a {n_vic}"));
            self.write_console_msg(2, ui, &format!("Asistencia en la muerte de {n_vic}: {cobro} monedas."), font::FIGHT);
            self.battle_mandar_barra(ui);
        }

        if m.primera_sangre && pago.paga {
            if let Some(id) = partida {
                self.battle_partida_sangre(id);
            } else {
                self.battle_guardar_primera_sangre(dia);
                self.battle_anunciar(&format!("{n_ase} se llevó la primera sangre del día."));
            }
        }
        let precio = self.battle_precio(ase);
        if pago.paga && pago.racha == t.cabeza_desde {
            self.battle_anunciar(&format!(
                "{n_ase} lleva {} muertes seguidas y su cabeza tiene precio: el que lo mate cobra {precio} monedas más.",
                pago.racha
            ));
        } else if pago.paga && t.rachas.iter().any(|r| r.0 == pago.racha) {
            self.battle_anunciar(&format!("{n_ase} lleva {} muertes seguidas.", pago.racha));
        }
        if pago.paga && precio_vic > 0 {
            self.battle_anunciar(&format!("{n_ase} cobró la cabeza de {n_vic}, que llevaba {racha_victima} muertes seguidas."));
        } else if pago.paga && racha_victima >= t.cortar_racha_desde {
            self.battle_anunciar(&format!("{n_ase} le cortó una racha de {racha_victima} a {n_vic}."));
        }
        if precio > 0 && pago.paga {
            self.battle_avisar_marca(ase);
        }
        if precio_vic > 0 && pago.cuenta {
            self.battle_avisar_marca(vic);
        }
        let motivo = if motivo == CONGELADO { String::new() } else { motivo };
        let aviso = PaqueteExtra::BattleAviso { asesino: n_ase.clone(), victima: n_vic.clone(), monedas: cobro, motivo };
        for i in 1..=self.last_user {
            if self.users[i as usize].flags.user_logged {
                self.battle_extra(i, &aviso);
            }
        }
        self.battle_mandar_barra(ase);
        self.battle_mandar_barra(vic);

        self.battle_anotar_muerte(ase, vic, cobro, &pago.detalle());
        if mismo_origen {
            let ips = (&self.users[ase as usize].ip, &self.users[vic as usize].ip);
            let que = format!("{n_ase} mató a {n_vic} con la misma cuenta o conexión ({} y {})", ips.0, ips.1);
            self.battle_sospecha(&que, false);
        } else if pasiva {
            self.battle_sospecha(&format!("{n_ase} mató a {n_vic}, que no se defendió"), false);
        }
    }

    /// Los que cobran asistencia por la muerte de `vic`: el que le hizo buena parte del daño y el que
    /// mantuvo en pie al que lo mató.
    fn battle_ayudantes(&mut self, ase: i16, vic: i16, danos: &[Dano], t: &TablaMonedas) -> Vec<String> {
        let ahora = self.get_tick_count();
        let ventana = t.ayuda_seg.max(0) as u32 * 1000;
        let mut ayudas = Vec::new();
        let mut no = vec![self.users[vic as usize].name.to_uppercase()];
        if ase > 0 {
            no.push(self.users[ase as usize].name.to_uppercase());
            if let Some(j) = self.battle_jugador(ase) {
                ayudas.extend(j.ayudas.iter().filter(|(_, c)| ahora.wrapping_sub(*c) <= ventana).map(|x| x.0.clone()));
            }
        }
        let total: i32 = danos.iter().map(|d| d.cuanto).sum();
        let mut v: Vec<String> = Vec::new();
        for n in danos.iter().map(|d| &d.quien).chain(&ayudas) {
            let hizo: i32 = danos.iter().filter(|d| d.quien == *n).map(|d| d.cuanto).sum();
            let vale = ayudas.contains(n) || hizo as i64 * 100 >= total as i64 * t.asistencia_dano_pct as i64;
            if vale && !no.contains(n) && !v.contains(n) {
                v.push(n.clone());
            }
        }
        v
    }

    /// Una muerte en una arena con Elo: no paga ni suma a las tablas de muertes, que son de los
    /// modos abiertos. Sí a los duelos por clase (6.2) y al registro.
    fn battle_caida_en_arena(&mut self, m: Modo, ase: i16, vic: i16) {
        if ase <= 0 {
            return;
        }
        let hoy = self.battle_fechas();
        let (c_ase, c_vic) = (self.users[ase as usize].clase, self.users[vic as usize].clase);
        for (ui, clase, gano) in [(ase, c_vic, true), (vic, c_ase, false)] {
            if let Some(j) = self.battle_jugador(ui).filter(|j| !j.congelado) {
                j.registro.contra(hoy, clase, gano);
            }
        }
        let (n_ase, n_vic) = (self.users[ase as usize].name.clone(), self.users[vic as usize].name.clone());
        self.write_console_msg(2, ase, &format!("Mataste a {n_vic}."), font::FIGHT);
        self.write_console_msg(2, vic, &format!("¡{n_ase} te mató!"), font::FIGHT);
        self.battle_anotar_muerte(ase, vic, 0, m.nombre());
    }

    /// Una línea en `Battle-Muertes.csv`.
    fn battle_anotar_muerte(&mut self, ase: i16, vic: i16, cobro: i32, detalle: &str) {
        let Some(b) = &self.battle else { return };
        let mapa = self.users[vic as usize].pos.map;
        let partida = self.battle_partida_de(vic).and_then(|id| b.partida(id));
        let modo = match (b.datos.arena(mapa), partida.map(|p| p.modo).or(b.datos.modo_del_mapa(mapa))) {
            (Some(a), _) => a.modo.to_string(),
            (_, Some(m)) => m.clave().to_lowercase(),
            _ => "base".to_string(),
        };
        let ficha = |ui: i16| {
            let u = &self.users[ui as usize];
            format!("{};{};{};{:.2}", u.name, nombre_clase(u.clase as u8), nombre_raza(u.raza as u8), self.battle_poder(ui))
        };
        let mut lineas = vec![format!("{};{};{};{mapa};{modo};{cobro};{detalle}", self.fecha_hora(), ficha(ase), ficha(vic))];
        if !self.paths.save("logs/Battle-Muertes.csv").is_file() {
            lineas.insert(0, CABECERA_MUERTES.to_string());
        }
        self.append_log("Battle-Muertes.csv", &lineas);
    }

    /// Misma cuenta o misma IP (`[battle] misma_ip_cuenta`).
    pub(super) fn battle_mismo_origen(&self, a: i16, b: i16) -> bool {
        if !self.battle.as_ref().is_some_and(|b| b.opciones.misma_ip_cuenta) {
            return false;
        }
        let (a, b) = (&self.users[a as usize], &self.users[b as usize]);
        normalize_name(&a.account) == normalize_name(&b.account) || (a.ip == b.ip && self.battle_ip_controlada(&a.ip))
    }

    /// Un aviso en la consola de todos.
    pub(super) fn battle_anunciar(&mut self, texto: &str) {
        self.send_data(SendTarget::ToAll, 0, &console_msg(1, &format!("Battle> {texto}"), font::GUILD));
    }

    // -------------------------------------------------------------- monedas

    /// Suma lo ganado peleando, con el tope diario. Devuelve lo que cobró.
    pub(super) fn battle_dar_monedas(&mut self, ui: i16, n: i32, motivo: &str) -> i32 {
        let Some(b) = &self.battle else { return 0 };
        let datos = b.datos.clone();
        let dia = self.battle_dia();
        let Some(j) = self.battle_jugador(ui) else { return 0 };
        if j.dia != dia {
            (j.dia, j.monedas_dia) = (dia, 0);
        }
        let cobra = con_tope_diario(&datos.abuso, j.monedas_dia, n);
        if cobra <= 0 {
            return 0;
        }
        j.monedas_dia = j.monedas_dia.saturating_add(cobra);
        self.battle_contar(ui, Dato::Ganadas, cobra as i64);
        let tope = if cobra < n { ", pasado el tope del día" } else { "" };
        self.battle_mover_monedas(ui, cobra, &format!("{motivo}{tope}"));
        cobra
    }

    /// Lo que se gana por jugar una partida: no tiene tope diario (4.4). Devuelve lo que cobró.
    pub(super) fn battle_premio(&mut self, ui: i16, n: i32, motivo: &str) -> i32 {
        if n <= 0 || self.battle_jugador(ui).map_or(true, |j| j.congelado) {
            return 0;
        }
        self.battle_contar(ui, Dato::Ganadas, n as i64);
        self.battle_mover_monedas(ui, n, motivo);
        n
    }

    /// Cambia las monedas de `ui` y lo anota en `Battle-Monedas.log`.
    pub(crate) fn battle_mover_monedas(&mut self, ui: i16, n: i32, motivo: &str) {
        let s = &mut self.users[ui as usize].stats;
        s.gld = s.gld.saturating_add(n).clamp(0, MAXORO);
        let (saldo, nombre) = (s.gld, self.users[ui as usize].name.clone());
        self.append_log("Battle-Monedas.log", &[format!("{} {nombre} {n:+} (quedan {saldo}) {motivo}", self.fecha_hora())]);
        if let Err(e) = self.write_update_user_stats(ui) {
            tracing::error!("battle_mover_monedas: {e}");
        }
    }

    /// Barra de batalla: monedas, racha, muertes y muertes recibidas.
    pub(crate) fn battle_mandar_barra(&mut self, ui: i16) {
        let monedas = self.users[ui as usize].stats.gld;
        let Some(j) = self.battle_jugador(ui) else { return };
        let p = PaqueteExtra::BattleBarra {
            monedas,
            racha: j.racha.clamp(0, i16::MAX as i32) as i16,
            muertes: j.total(Dato::Muertes),
            muertes_recibidas: j.total(Dato::Recibidas),
        };
        self.battle_extra(ui, &p);
    }

    // -------------------------------------------------------------- días y guardado

    pub(super) fn battle_leer_primera_sangre(&mut self) {
        let f = ProfileFile::load(&self.paths.save("Battle/Estado.dat"));
        if let Some(b) = &mut self.battle {
            b.primera_sangre = f.get("ESTADO", "PrimeraSangre").trim().parse().unwrap_or(0);
        }
    }

    fn battle_guardar_primera_sangre(&mut self, dia: i32) {
        if let Some(b) = &mut self.battle {
            b.primera_sangre = dia;
        }
        self.battle_guardar_estado("ESTADO", &[("PrimeraSangre", dia)]);
    }

    /// Lee lo del battle del personaje la primera vez que entra desde que arrancó el proceso.
    pub(crate) fn battle_leer_personaje(&mut self, nombre: &str) {
        let path = self.paths.charfile(nombre);
        let ahora = self.battle_ahora();
        let Some(b) = &mut self.battle else { return };
        let j = b.jugador(nombre);
        if !j.cargado {
            j.leer(&ProfileFile::load(&path), ahora);
        }
        (j.se_movio, j.actuo) = (None, None);
    }

    /// Después de `SaveUser`: escribe `[BATTLE]` y las secciones de cada período.
    pub(crate) fn battle_guardar(&mut self, ui: i16, path: &Path) {
        self.battle_actualizar_ficha(ui);
        let ahora = self.battle_ahora();
        let Some(j) = self.battle_jugador(ui) else { return };
        let mut f = ProfileFile::load(path);
        j.escribir(&mut f, ahora);
        if let Err(e) = f.save(path) {
            tracing::error!("No se pudo guardar el battle de {}: {e}", self.users[ui as usize].name);
        }
        self.battle_guardar_clanes_si_cambiaron();
    }
}

impl Jugador {
    /// Veces que ya cobró por `quien` (muertes o asistencias) en los últimos `misma_victima_min`.
    fn previas(&mut self, quien: &str, asistencia: bool, ahora: u32, a: &TablaAbuso) -> usize {
        let hace = |v: &Victima, min: i32| ahora.wrapping_sub(v.cuando) <= min.max(0) as u32 * 60_000;
        self.victimas.retain(|v| hace(v, a.misma_victima_min.max(a.intercambio_min)));
        self.victimas
            .iter()
            .filter(|v| v.quien == quien && v.asistencia == asistencia && hace(v, a.misma_victima_min))
            .count()
    }

    pub(super) fn leer(&mut self, f: &ProfileFile, ahora: Ahora) {
        let n = |k: &str| f.get(SECCION, k).trim().parse::<i32>().unwrap_or(0);
        self.cargado = true;
        self.registro = Registro::leer(f, ahora.hoy);
        self.adornos = Adornos::leer(f, SECCION);
        self.leer_cobros(f, SECCION);
        self.bando = Bando::leer(f, SECCION);
        self.clan_aporte = Aporte::de(&f.get(SECCION, "ClanAporte"));
        self.leer_memoria(f, ahora);
        self.racha = n("Racha");
        self.congelado = n("Congelado") == 1;
        self.vetado = n("VetoArenas");
        self.dia = n("Dia");
        self.monedas_dia = n("MonedasDia");
    }

    pub(super) fn escribir(&self, f: &mut ProfileFile, ahora: Ahora) {
        self.escribir_memoria(f, ahora);
        self.registro.escribir(f);
        self.adornos.escribir(f, SECCION);
        self.escribir_cobros(f, SECCION);
        self.bando.escribir(f, SECCION);
        f.set(SECCION, "ClanAporte", Some(&self.clan_aporte.texto()));
        for (k, v) in [
            ("Racha", self.racha),
            ("Dia", self.dia),
            ("MonedasDia", self.monedas_dia),
            ("PE", self.ficha.pe as i32),
            ("Congelado", i32::from(self.congelado)),
            ("VetoArenas", self.vetado),
        ] {
            f.set(SECCION, k, Some(&v.to_string()));
        }
    }
}

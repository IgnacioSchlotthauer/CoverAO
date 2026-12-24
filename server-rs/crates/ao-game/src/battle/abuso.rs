//! Contra el farmeo (PLAN-BATTLEMAP 4.4, D-495): la víctima que se deja matar, los que se turnan
//! para morir, el personaje descartable y el ausente. Lo que se guarda entre reinicios va en
//! `[BATTLE_MEMORIA]` del personaje.

use super::stats::{Dato, Fechas};
use super::{Jugador, Victima};
use crate::clan::date_serial;
use crate::send::{console_msg, font, SendTarget};
use crate::world::World;
use ao_data::battle::TablaAbuso;
use ao_protocol::ClientPacket;
use vb6compat::ini::ProfileFile;
use vb6compat::VbResult;

const SECCION: &str = "BATTLE_MEMORIA";

/// Lo que hizo un personaje desde que entró a pelear, para saber si se dejó matar.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Vida {
    /// Atacó a alguien, aunque no le haya dado.
    pub peleo: bool,
    /// Tomó pociones estando herido o lo curaron.
    pub curado: bool,
    /// Vida que le sacó a cada uno.
    pub pego: Vec<(String, i32)>,
}

impl Vida {
    pub(super) fn sumar(&mut self, a: &str, cuanto: i32) {
        self.peleo = true;
        match self.pego.iter_mut().find(|p| p.0 == a) {
            Some(p) => p.1 = p.1.saturating_add(cuanto),
            None => self.pego.push((a.to_string(), cuanto)),
        }
    }

    fn dano_a(&self, a: &str) -> i32 {
        self.pego.iter().find(|p| p.0 == a).map_or(0, |p| p.1)
    }
}

/// El reloj del proceso y la hora de verdad en el mismo momento: lo que se recuerda en
/// milisegundos del proceso se guarda en segundos de verdad.
#[derive(Debug, Clone, Copy)]
pub struct Ahora {
    pub tick: u32,
    pub unix: i64,
    pub hoy: Fechas,
}

impl Ahora {
    fn a_unix(self, tick: u32) -> i64 {
        self.unix - (self.tick.wrapping_sub(tick) / 1000) as i64
    }

    /// `None` si pasó hace más de un día.
    fn a_tick(self, unix: i64) -> Option<u32> {
        let hace = (self.unix - unix).max(0);
        (hace < 86_400).then(|| self.tick.wrapping_sub(hace as u32 * 1000))
    }
}

/// ¿Es un intercambio? `muertes`: las de los dos en la última hora en las que el que murió casi no
/// se defendió, `true` si la cobró el primero. Tienen que ser más de las que se permiten y venir
/// de los dos lados.
pub fn es_intercambio(a: &TablaAbuso, muertes: &[bool]) -> bool {
    let n = muertes.len();
    let de_uno = muertes.iter().filter(|m| **m).count();
    n > a.intercambio_muertes.max(0) as usize && de_uno.min(n - de_uno) * 3 >= n
}

/// Lo que cuenta como moverse o atacar.
fn se_mueve(p: &ClientPacket) -> bool {
    use ClientPacket as P;
    matches!(p, P::Walk { .. } | P::Attack | P::CastSpell { .. } | P::WorkLeftClick { .. })
}

/// Lo que manda el cliente sin que el jugador toque nada.
fn es_solo_del_cliente(p: &ClientPacket) -> bool {
    matches!(p, ClientPacket::Ping | ClientPacket::RequestPositionUpdate)
}

impl World {
    pub(crate) fn battle_ahora(&self) -> Ahora {
        Ahora { tick: self.get_tick_count(), unix: date_serial(&(self.clock)()), hoy: self.battle_fechas() }
    }

    /// Cada paquete de un jugador adentro: cuándo se movió y cuándo hizo algo por última vez.
    pub(super) fn battle_anotar_accion(&mut self, ui: i16, p: &ClientPacket) {
        if es_solo_del_cliente(p) {
            return;
        }
        let ahora = self.get_tick_count();
        let s = &self.users[ui as usize].stats;
        let herido = s.min_hp < s.max_hp;
        let pocion = matches!(p, ClientPacket::UseItem { slot } if herido && self.battle_es_consumible(ui, *slot));
        let Some(j) = self.battle_jugador(ui) else { return };
        j.actuo = Some(ahora);
        if se_mueve(p) {
            j.se_movio = Some(ahora);
        }
        j.vida.curado |= pocion;
    }

    /// ¿La víctima se dejó matar? Quieta un minuto, o murió sin pelear ni curarse.
    pub(super) fn battle_pasiva(&mut self, vic: i16) -> bool {
        let ahora = self.get_tick_count();
        let Some(b) = &self.battle else { return false };
        let (seg, sin_pelea) = (b.datos.abuso.pasiva_seg.max(0) as u32, b.datos.abuso.pasiva_sin_pelea);
        let Some(j) = self.battle_jugador(vic) else { return false };
        let quieta = j.se_movio.map_or(true, |t| ahora.wrapping_sub(t) > seg * 1000);
        quieta || (sin_pelea && !j.vida.peleo && !j.vida.curado && j.ayudas.is_empty())
    }

    /// ¿Lo mataron sin que casi se defendiera? Mira cuánto le sacó al que lo mató en esta vida.
    pub(super) fn battle_floja(&mut self, ase: i16, vic: i16) -> bool {
        let pct = self.battle.as_ref().map_or(0, |b| b.datos.abuso.intercambio_dano_pct) as i64;
        let u = &self.users[ase as usize];
        let (k_ase, vida) = (u.name.to_uppercase(), u.stats.max_hp as i64);
        let hizo = self.battle_jugador(vic).map_or(0, |j| j.vida.dano_a(&k_ase)) as i64;
        hizo * 100 < vida * pct
    }

    /// ¿Estos dos se están turnando para morir? La primera vez en el día los marca y avisa a los
    /// GMs. `floja`: la muerte de ahora, que todavía no está anotada.
    pub(super) fn battle_intercambio(&mut self, ase: i16, vic: i16, floja: bool) -> bool {
        let Ahora { tick, hoy, .. } = self.battle_ahora();
        let (n_ase, n_vic) = (self.users[ase as usize].name.clone(), self.users[vic as usize].name.clone());
        let (k_ase, k_vic) = (n_ase.to_uppercase(), n_vic.to_uppercase());
        let Some(b) = &mut self.battle else { return false };
        let datos = b.datos.clone();
        let a = &datos.abuso;
        let ventana = a.intercambio_min.max(0) as u32 * 60_000;
        if b.jugador(&k_ase).marcados.contains(&(k_vic.clone(), hoy.dia)) {
            return true;
        }
        let mut muertes = Vec::new();
        for (quien, a_quien, primero) in [(&k_ase, &k_vic, true), (&k_vic, &k_ase, false)] {
            let j = b.jugador(quien);
            muertes.extend(
                j.victimas
                    .iter()
                    .filter(|v| v.quien == *a_quien && v.floja && tick.wrapping_sub(v.cuando) <= ventana)
                    .map(|_| primero),
            );
        }
        if floja {
            muertes.push(true);
        }
        if !es_intercambio(a, &muertes) {
            return false;
        }
        for (quien, con) in [(&k_ase, &k_vic), (&k_vic, &k_ase)] {
            let j = b.jugador(quien);
            j.marcados.retain(|m| m.1 == hoy.dia);
            j.marcados.push((con.clone(), hoy.dia));
        }
        self.battle_sospecha(
            &format!(
                "{n_ase} y {n_vic} se mataron {} veces por turnos y casi sin defenderse en {} minutos: hoy no cobran entre ellos",
                muertes.len(),
                a.intercambio_min
            ),
            true,
        );
        true
    }

    /// Una línea en `Battle-Sospechas.log` y, con `avisar`, en la consola de los GMs conectados.
    pub(super) fn battle_sospecha(&mut self, que: &str, avisar: bool) {
        self.append_log("Battle-Sospechas.log", &[format!("{} {que}", self.fecha_hora())]);
        if avisar {
            self.send_data(SendTarget::ToAdmins, 0, &console_msg(1, &format!("Battle> Sospecha: {que}."), font::SERVER));
        }
    }

    /// Cada segundo, por jugador vivo en un mapa de pelea: el que hace rato no hace nada vuelve a
    /// la base. Desde la tercera vez en el día queda anotado.
    pub(super) fn battle_ausente(&mut self, ui: i16) -> VbResult<()> {
        let Some(b) = &self.battle else { return Ok(()) };
        let seg = b.datos.abuso.ausente_seg.max(0) as u32;
        let Ahora { tick, hoy, .. } = self.battle_ahora();
        let nombre = self.users[ui as usize].name.clone();
        let Some(j) = self.battle_jugador(ui) else { return Ok(()) };
        let desde = *j.actuo.get_or_insert(tick);
        if seg == 0 || tick.wrapping_sub(desde) < seg * 1000 {
            return Ok(());
        }
        j.actuo = None;
        j.ausente = if j.ausente.0 == hoy.dia { (hoy.dia, j.ausente.1 + 1) } else { (hoy.dia, 1) };
        let veces = j.ausente.1;
        self.battle_volver_a_base(ui)?;
        self.write_console_msg(1, ui, "Estuviste un rato sin hacer nada y volviste a la base.", font::GUILD);
        if veces >= 3 {
            self.battle_sospecha(&format!("{nombre} se quedó ausente en el Coliseo por {veces}.ª vez en el día"), false);
        }
        Ok(())
    }

    /// Personaje con poco tiempo de juego: matarlo paga menos.
    pub(super) fn battle_es_nuevo(&mut self, ui: i16) -> bool {
        let min = self.battle.as_ref().map_or(0, |b| b.datos.abuso.nuevo_min) as i64;
        self.battle_jugador(ui).is_some_and(|j| j.registro.total[Dato::SegConectado] < min * 60)
    }
}

impl Jugador {
    /// Lee `[BATTLE_MEMORIA]`. Lo de hace más de un día no importa.
    pub(super) fn leer_memoria(&mut self, f: &ProfileFile, ahora: Ahora) {
        let n = |s: Option<&str>| s.and_then(|x| x.trim().parse::<i64>().ok()).unwrap_or(0);
        for v in f.get(SECCION, "Victimas").split(',') {
            let mut p = v.split(':');
            let quien = p.next().unwrap_or("").trim().to_string();
            let (cuando, tipo) = (n(p.next()), n(p.next()));
            if let (false, Some(cuando)) = (quien.is_empty(), ahora.a_tick(cuando)) {
                self.victimas.push(Victima { quien, cuando, asistencia: tipo == 1, floja: tipo == 2 });
            }
        }
        let a = f.get(SECCION, "Asesino");
        let mut p = a.split(':');
        let quien = p.next().unwrap_or("").trim().to_string();
        if let (false, Some(cuando)) = (quien.is_empty(), ahora.a_tick(n(p.next()))) {
            self.ultimo_asesino = Some((quien, cuando));
        }
        for m in f.get(SECCION, "Marcados").split(',') {
            let mut p = m.split(':');
            let (con, dia) = (p.next().unwrap_or("").trim(), n(p.next()) as i32);
            if !con.is_empty() && dia == ahora.hoy.dia {
                self.marcados.push((con.to_string(), dia));
            }
        }
    }

    pub(super) fn escribir_memoria(&self, f: &mut ProfileFile, ahora: Ahora) {
        let victimas: Vec<String> = self
            .victimas
            .iter()
            .map(|v| {
                let tipo = if v.asistencia { 1 } else { i32::from(v.floja) * 2 };
                format!("{}:{}:{tipo}", v.quien, ahora.a_unix(v.cuando))
            })
            .collect();
        let asesino = self.ultimo_asesino.as_ref().map_or(String::new(), |(n, c)| format!("{n}:{}", ahora.a_unix(*c)));
        let marcados: Vec<String> =
            self.marcados.iter().filter(|m| m.1 == ahora.hoy.dia).map(|(n, d)| format!("{n}:{d}")).collect();
        for (k, v) in [("Victimas", victimas.join(",")), ("Asesino", asesino), ("Marcados", marcados.join(","))] {
            f.set(SECCION, k, Some(&v));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ahora(tick: u32, unix: i64) -> Ahora {
        Ahora { tick, unix, hoy: Fechas::del_dia(20_808, 1) }
    }

    /// Lo que se guarda en un proceso y se lee en otro, con otro reloj, tiene la misma edad.
    #[test]
    fn la_memoria_sobrevive_al_reinicio() {
        let v = |quien: &str, cuando: u32, asistencia: bool, floja: bool| Victima {
            quien: quien.into(),
            cuando,
            asistencia,
            floja,
        };
        let j = Jugador {
            victimas: vec![v("BETITO", 400_000, false, true), v("SOMBRA FRÍA", 900_000, true, false), v("ZOE", 990_000, false, false)],
            ultimo_asesino: Some(("CARLA".into(), 700_000)),
            marcados: vec![("BETITO".into(), 20_808), ("VIEJO".into(), 20_807)],
            ..Default::default()
        };
        let mut f = ProfileFile::parse("");
        j.escribir_memoria(&mut f, ahora(1_000_000, 50_000_000));
        assert_eq!(f.get(SECCION, "Victimas"), "BETITO:49999400:2,SOMBRA FRÍA:49999900:1,ZOE:49999990:0");
        // Dos minutos después, en un proceso que recién arranca (el reloj da la vuelta).
        let mut k = Jugador::default();
        k.leer_memoria(&f, ahora(5_000, 50_000_120));
        let hace = |t: u32| 5_000u32.wrapping_sub(t) / 1000;
        let edades: Vec<_> = k.victimas.iter().map(|v| (v.quien.as_str(), hace(v.cuando), v.asistencia, v.floja)).collect();
        assert_eq!(edades, [("BETITO", 720, false, true), ("SOMBRA FRÍA", 220, true, false), ("ZOE", 130, false, false)]);
        let (n, t) = k.ultimo_asesino.clone().unwrap();
        assert_eq!((n.as_str(), hace(t)), ("CARLA", 420));
        assert_eq!(k.marcados, [("BETITO".to_string(), 20_808)]);
        // Dos días después no queda nada, y un personaje sin la sección tampoco trae nada.
        for g in [&f, &ProfileFile::parse("[BATTLE]\r\nMuertes=3\r\n")] {
            let mut k = Jugador::default();
            k.leer_memoria(g, Ahora { tick: 5_000, unix: 50_000_000 + 2 * 86_400, hoy: Fechas::del_dia(20_810, 1) });
            assert!(k.victimas.is_empty() && k.ultimo_asesino.is_none() && k.marcados.is_empty());
        }
    }

    #[test]
    fn turnarse_para_morir() {
        let raiz = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../datos-editados");
        let d = ao_data::battle::BattleDat::load(&ao_data::paths::DataPaths::new(&raiz, &raiz)).unwrap();
        let a = &d.abuso;
        let de = |uno: usize, otro: usize| [vec![true; uno], vec![false; otro]].concat();
        assert!(!es_intercambio(a, &de(3, 3)), "seis todavía no");
        assert!(es_intercambio(a, &de(4, 3)));
        assert!(!es_intercambio(a, &de(7, 0)), "que gane siempre el mismo no es turnarse");
        assert!(!es_intercambio(a, &de(8, 2)));
        assert!(es_intercambio(a, &de(6, 3)));
    }
}

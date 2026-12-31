//! Desafíos de clan contra clan (PLAN-BATTLEMAP, fase 5.3, D-522): un oficial desafía, uno del otro
//! clan acepta, se anotan los que van a pelear y juegan una batalla por equipos a menos muertes. Mueven
//! el Elo de los clanes. Los desafíos sin empezar viven sólo en memoria.

use super::clanes::Clan;
use super::cola::duracion;
use super::emparejar::cambio_elo;
use super::partidas::{Fase, Partida, Trato};
use super::Battle;
use crate::send::font;
use crate::world::World;
use ao_protocol::battle::{estado_desafio, miles, rango_clan, DesafioClan, Modo, EMPATE};
use vb6compat::VbResult;

/// Se juegan como las batallas por equipos.
const MODO: Modo = Modo::Equipos;

/// Un desafío que todavía no empezó.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Desafio {
    /// El que desafía y el desafiado.
    pub clanes: [u32; 2],
    pub por_lado: usize,
    pub aceptado: bool,
    /// Desde cuándo se espera que lo acepten, o que se anoten.
    pub desde: u32,
    /// Los que van a pelear por cada uno, en mayúsculas.
    pub anotados: [Vec<String>; 2],
    /// Ya se les dijo que están todos y falta el lugar.
    pub avisado: bool,
}

impl Desafio {
    fn completo(&self) -> bool {
        self.aceptado && self.anotados.iter().all(|l| l.len() >= self.por_lado)
    }
}

impl Battle {
    fn desafio_de(&self, clan: u32) -> Option<(usize, &Desafio)> {
        self.clanes.desafios.iter().enumerate().find(|(_, d)| d.clanes.contains(&clan))
    }

    /// La partida que está jugando un clan.
    fn partida_del_clan(&self, clan: u32) -> Option<(&Partida, usize)> {
        self.partidas.iter().filter(|p| p.fase != Fase::Fin).find_map(|p| {
            let lado = p.clanes.as_ref()?.iter().position(|c| c.0 == clan)?;
            Some((p, lado))
        })
    }

    /// ¿Está anotado para pelear por su clan?
    pub(super) fn anotado_en_desafio(&self, clave: &str) -> bool {
        self.clanes.desafios.iter().any(|d| d.anotados.iter().flatten().any(|n| n == clave))
    }

    /// Cómo va el desafío del clan `clan`, para `nombre`.
    pub(super) fn desafio_para(&self, clan: u32, nombre: &str, ahora: u32) -> DesafioClan {
        let corto = |n: usize| n.min(255) as u8;
        if let Some((p, lado)) = self.partida_del_clan(clan) {
            let n = |e: usize| corto(p.miembros.iter().filter(|m| m.equipo == e).count());
            return DesafioClan {
                estado: estado_desafio::JUGANDO,
                rival: p.clanes.as_ref().map_or(String::new(), |c| c[1 - lado].1.clone()),
                por_lado: n(lado),
                segundos: 0,
                anotados: [n(lado), n(1 - lado)],
                anotado: p.miembro(&nombre.to_uppercase()).is_some_and(|m| !m.se_fue),
            };
        }
        let Some((_, d)) = self.desafio_de(clan) else { return DesafioClan::default() };
        let lado = usize::from(d.clanes[1] == clan);
        let quedan = (self.datos.clanes.espera_min * 60 - (ahora.wrapping_sub(d.desde) / 1000) as i32).max(0);
        DesafioClan {
            estado: match (d.aceptado, lado) {
                (true, _) => estado_desafio::ANOTANDO,
                (false, 0) => estado_desafio::ESPERAMOS,
                _ => estado_desafio::NOS_DESAFIARON,
            },
            rival: self.nombre_de_clan(d.clanes[1 - lado]),
            por_lado: corto(d.por_lado),
            segundos: quedan.min(i16::MAX as i32) as i16,
            anotados: [corto(d.anotados[lado].len()), corto(d.anotados[1 - lado].len())],
            anotado: d.anotados[lado].iter().any(|n| n.eq_ignore_ascii_case(nombre)),
        }
    }

    /// Cuántos desafíos entre esos dos ya contaron hoy.
    fn cruces_de_hoy(&self, a: u32, b: u32, dia: i32) -> i32 {
        let (a, b) = (a.min(b), a.max(b));
        self.clanes.cruces.iter().find(|c| (c.0, c.1, c.2) == (a, b, dia)).map_or(0, |c| c.3)
    }

    fn sumar_cruce(&mut self, a: u32, b: u32, dia: i32) {
        let (a, b) = (a.min(b), a.max(b));
        self.clanes.cruces.retain(|c| c.2 == dia);
        match self.clanes.cruces.iter_mut().find(|c| (c.0, c.1) == (a, b)) {
            Some(c) => c.3 += 1,
            None => self.clanes.cruces.push((a, b, dia, 1)),
        }
    }

    /// ¿El evento anunciado se juega donde los desafíos?
    fn lugar_reservado(&self) -> bool {
        let suyo = |mapa: i16| self.datos.lugares(MODO).iter().any(|l| l.mapa == mapa);
        self.evento.as_ref().is_some_and(|e| self.datos.lugares(e.modo).iter().any(|l| suyo(l.mapa)))
    }
}

/// Lo que cambia un clan con el resultado: el Elo nuevo, y uno más ganado o perdido.
fn anotar_resultado(c: &mut Clan, temporada: i32, cambio: i32, gano: Option<bool>) {
    let (g, p) = c.de_la_temporada(temporada);
    c.desafios = (temporada, g + i32::from(gano == Some(true)), p + i32::from(gano == Some(false)));
    c.elo = (c.elo + cambio).max(1);
}

impl World {
    /// `/CLAN DESAFIAR n clan`.
    pub(super) fn battle_desafiar(&mut self, ui: i16, args: &str) -> Result<String, String> {
        let (mio, _) = self.battle_mi_clan(ui, rango_clan::OFICIAL)?;
        let ahora = self.get_tick_count();
        let quien = self.users[ui as usize].name.clone();
        let Some(b) = &self.battle else { return Err(String::new()) };
        let t = &b.datos.clanes;
        let va_asi = || format!("Va así: /CLAN DESAFIAR {} nombre del clan. El número es de cuántos por lado.", t.lado_minimo);
        let (n, clan) = args.split_once(char::is_whitespace).ok_or_else(va_asi)?;
        let n: usize = n.parse().map_err(|_| va_asi())?;
        if !(t.lado_minimo..=t.lado_maximo).contains(&n) {
            return Err(format!("Los desafíos son de {} a {} por lado.", t.lado_minimo, t.lado_maximo));
        }
        let otro = b.clanes.llamado(clan).ok_or("No hay ningún clan con ese nombre.")?;
        if otro.id == mio {
            return Err("Ése es tu clan.".into());
        }
        let ocupado = |id: u32| b.desafio_de(id).is_some() || b.partida_del_clan(id).is_some();
        if ocupado(mio) {
            return Err("Tu clan ya tiene un desafío.".into());
        }
        if ocupado(otro.id) {
            return Err(format!("{} ya tiene un desafío. Probá en un rato.", otro.nombre));
        }
        let suyos = b.clanes.con(mio).map_or(0, |c| c.miembros.len());
        if suyos < n || otro.miembros.len() < n {
            let quien = if suyos < n { "Tu clan".to_string() } else { otro.nombre.clone() };
            return Err(format!("{quien} no tiene {n} miembros."));
        }
        let (id, rival) = (otro.id, otro.nombre.clone());
        let hay_quien = self.battle_del_clan(id).iter().any(|i| {
            let nombre = &self.users[*i as usize].name;
            b.clanes.con(id).is_some_and(|c| c.rango(nombre) >= rango_clan::OFICIAL)
        });
        if !hay_quien {
            return Err(format!("De {rival} no hay conectado ningún líder ni oficial que lo acepte."));
        }
        let (clan, espera) = (b.nombre_de_clan(mio), t.espera_min);
        let Some(b) = &mut self.battle else { return Err(String::new()) };
        b.clanes.desafios.push(Desafio {
            clanes: [mio, id],
            por_lado: n,
            aceptado: false,
            desde: ahora,
            anotados: Default::default(),
            avisado: false,
        });
        self.battle_al_clan(mio, &format!("{quien} desafió a {rival}, {n} contra {n}. Falta que acepten."));
        let espera = duracion(espera as u32 * 60);
        self.battle_a_los_oficiales(id, &format!("{clan} los desafía, {n} contra {n}. Con /CLAN lo aceptás o no; hay {espera}."));
        self.battle_ventana_al_clan(mio);
        self.battle_ventana_al_clan(id);
        Ok(String::new())
    }

    /// `/CLAN DESAFIO SI` lo acepta; con `NO` se rechaza o se cancela, de cualquiera de los dos lados.
    pub(super) fn battle_responder_desafio(&mut self, ui: i16, que: &str) -> Result<String, String> {
        let (mio, _) = self.battle_mi_clan(ui, rango_clan::OFICIAL)?;
        let ahora = self.get_tick_count();
        let quien = self.users[ui as usize].name.clone();
        let Some(b) = &mut self.battle else { return Err(String::new()) };
        let espera = duracion(b.datos.clanes.espera_min as u32 * 60);
        let (i, d) = b.desafio_de(mio).map(|(i, d)| (i, d.clone())).ok_or("Tu clan no tiene ningún desafío para contestar.")?;
        let clan = b.nombre_de_clan(mio);
        match que.trim().to_uppercase().as_str() {
            "SI" | "SÍ" if d.aceptado => return Err("El desafío ya está aceptado: anotate para pelear.".into()),
            "SI" | "SÍ" if d.clanes[0] == mio => return Err("Tiene que aceptarlo el otro clan.".into()),
            "SI" | "SÍ" => {
                let n = d.por_lado;
                let x = &mut b.clanes.desafios[i];
                (x.aceptado, x.desde) = (true, ahora);
                let nombres = d.clanes.map(|c| b.nombre_de_clan(c));
                for (id, rival) in [(d.clanes[0], &nombres[1]), (d.clanes[1], &nombres[0])] {
                    let m = format!("¡Hay desafío contra {rival}, {n} contra {n}! Anotate para pelear en /CLAN: hay {espera}.");
                    self.battle_al_clan(id, &m);
                    self.battle_ventana_al_clan(id);
                }
            }
            "NO" => {
                let m = if d.aceptado || d.clanes[0] == mio { "canceló el desafío" } else { "no aceptó el desafío" };
                self.battle_quitar_desafio(i, &format!("{quien}, de {clan}, {m}."));
            }
            _ => return Err("Va así: /CLAN DESAFIO SI o /CLAN DESAFIO NO.".into()),
        }
        Ok(String::new())
    }

    /// Ya no hay desafío. `aviso` es lo que leen los dos clanes.
    fn battle_quitar_desafio(&mut self, i: usize, aviso: &str) {
        let Some(b) = &mut self.battle else { return };
        if i >= b.clanes.desafios.len() {
            return;
        }
        let d = b.clanes.desafios.remove(i);
        for id in d.clanes {
            self.battle_al_clan(id, aviso);
            self.battle_ventana_al_clan(id);
        }
    }

    /// `/CLAN PELEAR`.
    pub(super) fn battle_anotar_en_desafio(&mut self, ui: i16) -> Result<String, String> {
        let (mio, _) = self.battle_mi_clan(ui, rango_clan::MIEMBRO)?;
        let nombre = self.users[ui as usize].name.clone();
        let clave = nombre.to_uppercase();
        let Some(b) = &self.battle else { return Err(String::new()) };
        let (i, d) = b.desafio_de(mio).map(|(i, d)| (i, d.clone())).ok_or("Tu clan no tiene ningún desafío.")?;
        let lado = usize::from(d.clanes[1] == mio);
        if !d.aceptado {
            return Err("Todavía no aceptaron el desafío.".into());
        }
        if d.anotados[lado].contains(&clave) {
            return Err("Ya estás anotado.".into());
        }
        if d.anotados[lado].len() >= d.por_lado {
            return Err(format!("Ya están los {} que pelean por tu clan.", d.por_lado));
        }
        if let Some(porque) = self.battle_rechazo(ui, MODO, true) {
            return Err(format!("No podés anotarte: {porque}."));
        }
        if d.anotados[1 - lado].iter().any(|n| self.battle_mismo_origen(ui, self.usuario_conectado(n))) {
            return Err("No podés anotarte: en el otro clan pelea alguien de tu misma cuenta o conexión.".into());
        }
        self.battle_salir_de_cola(ui, "va a pelear por su clan");
        let ahora = self.get_tick_count();
        if let Some(j) = self.battle_jugador(ui) {
            j.actuo = Some(ahora);
        }
        let Some(b) = &mut self.battle else { return Err(String::new()) };
        let l = &mut b.clanes.desafios[i].anotados[lado];
        l.push(clave);
        let falta = d.por_lado - l.len();
        let m = match falta {
            0 => format!("{nombre} pelea por el clan. Ya están todos."),
            1 => format!("{nombre} pelea por el clan. Falta uno."),
            n => format!("{nombre} pelea por el clan. Faltan {n}."),
        };
        self.battle_al_clan(mio, &m);
        d.clanes.into_iter().for_each(|id| self.battle_ventana_al_clan(id));
        Ok(String::new())
    }

    /// `/CLAN NOPELEAR`.
    pub(super) fn battle_borrar_de_desafio(&mut self, ui: i16) -> Result<String, String> {
        let clave = self.users[ui as usize].name.to_uppercase();
        if self.battle.as_ref().is_some_and(|b| b.anotado_en_desafio(&clave)) {
            self.battle_sacar_de_desafio(&clave, "ya no pelea por el clan");
            return Ok(String::new());
        }
        Err("No estás anotado en ningún desafío.".into())
    }

    fn battle_sacar_de_desafio(&mut self, clave: &str, que: &str) {
        let ui = self.usuario_conectado(clave);
        let Some(b) = &mut self.battle else { return };
        let nombre = if ui > 0 { self.users[ui as usize].name.clone() } else { b.jugador(clave).ficha.nombre.clone() };
        let Some(d) = b.clanes.desafios.iter_mut().find(|d| d.anotados.iter().flatten().any(|n| n == clave)) else { return };
        let lado = usize::from(d.anotados[1].iter().any(|n| n == clave));
        d.anotados[lado].retain(|n| n != clave);
        d.avisado = false;
        let clanes = d.clanes;
        self.battle_al_clan(clanes[lado], &format!("{nombre} {que}."));
        clanes.into_iter().for_each(|id| self.battle_ventana_al_clan(id));
    }

    /// Cada segundo: los que se vencen, los anotados que ya no pueden y los que arrancan.
    pub(super) fn battle_desafios_segundo(&mut self) -> VbResult<()> {
        let Some(b) = &self.battle else { return Ok(()) };
        if b.clanes.desafios.is_empty() {
            return Ok(());
        }
        let ahora = self.get_tick_count();
        let anotados: Vec<String> = b.clanes.desafios.iter().flat_map(|d| d.anotados.iter().flatten().cloned()).collect();
        for n in anotados {
            let ui = self.usuario_conectado(&n);
            if ui <= 0 {
                self.battle_sacar_de_desafio(&n, "se desconectó y no pelea por el clan");
            } else if let Some(porque) = self.battle_rechazo(ui, MODO, true) {
                self.write_console_msg(1, ui, &format!("No podés pelear por tu clan: {porque}."), font::INFO);
                self.battle_sacar_de_desafio(&n, "ya no puede pelear por el clan");
            }
        }
        let espera = self.battle.as_ref().map_or(0, |b| b.datos.clanes.espera_min) as u32 * 60_000;
        let mut i = 0;
        while let Some(d) = self.battle.as_ref().and_then(|b| b.clanes.desafios.get(i)).cloned() {
            if d.completo() {
                if self.battle_empezar_desafio(i, &d)? {
                    continue;
                }
            } else if ahora.wrapping_sub(d.desde) >= espera {
                let m = if d.aceptado { "No se anotaron todos los que hacían falta: no hay desafío." } else { "Nadie contestó el desafío a tiempo." };
                self.battle_quitar_desafio(i, m);
                continue;
            }
            i += 1;
        }
        Ok(())
    }

    /// `false`: están todos, pero todavía no se puede.
    fn battle_empezar_desafio(&mut self, i: usize, d: &Desafio) -> VbResult<bool> {
        let dia = self.battle_dia();
        // Los que están peleando en el Coliseo terminan primero.
        let listo = |n: &String| {
            let ui = self.usuario_conectado(n);
            ui > 0 && self.users[ui as usize].flags.muerto == 0 && self.espera_combate_runa(ui) == 0
        };
        let listos = d.anotados.iter().flatten().all(listo);
        let reservado = self.battle.as_ref().is_some_and(|b| b.lugar_reservado());
        let sala = if reservado || !listos { None } else { self.battle_sala_libre(MODO) };
        let Some(b) = &mut self.battle else { return Ok(false) };
        let Some(sala) = sala else {
            // No es culpa de ellos: mientras tanto no se les vence.
            let x = &mut b.clanes.desafios[i];
            x.desde = x.desde.wrapping_add(1000);
            if listos && !std::mem::replace(&mut x.avisado, true) {
                for id in d.clanes {
                    self.battle_al_clan(id, "Ya están todos: el desafío empieza cuando se desocupe el lugar.");
                }
            }
            return Ok(false);
        };
        let t = &b.datos.clanes;
        let trato = Trato {
            cuenta: b.cruces_de_hoy(d.clanes[0], d.clanes[1], dia) < t.veces_por_dia,
            meta: Some(t.muertes_por_jugador * d.por_lado as i32),
            clanes: Some(d.clanes.map(|id| (id, b.nombre_de_clan(id)))),
            ..Default::default()
        };
        b.clanes.desafios.remove(i);
        self.battle_empezar_partida(MODO, sala, d.anotados.clone(), trato)?;
        d.clanes.into_iter().for_each(|id| self.battle_ventana_al_clan(id));
        Ok(true)
    }

    /// Terminó el desafío `p`: el Elo de los dos clanes y el registro. Devuelve lo que se anuncia.
    pub(super) fn battle_desafio_resultado(&mut self, p: &Partida, ganador: u8) -> String {
        let Some(clanes) = &p.clanes else { return String::new() };
        let hoy = self.battle_fechas();
        let cuando = self.fecha_hora();
        let Some(b) = &mut self.battle else { return String::new() };
        let k = b.datos.clanes.k as f64;
        let elo = [0, 1].map(|e| b.clanes.con(clanes[e].0).map(|c| c.elo));
        let mut nuevos = String::new();
        // Si alguno ya no existe no hay contra quién medirse.
        if let ([Some(x), Some(y)], true) = (elo, p.cuenta) {
            b.sumar_cruce(clanes[0].0, clanes[1].0, hoy.dia);
            let r = match ganador {
                EMPATE => [0.5, 0.5],
                0 => [1.0, 0.0],
                _ => [0.0, 1.0],
            };
            let cambio = [cambio_elo(k, x as f64, y as f64, r[0]), cambio_elo(k, y as f64, x as f64, r[1])];
            for e in 0..2 {
                if let Some(c) = b.clanes.con_mut(clanes[e].0) {
                    anotar_resultado(c, hoy.temporada, cambio[e], (ganador != EMPATE).then_some(ganador as usize == e));
                }
            }
            let v = [x + cambio[0], y + cambio[1]].map(|n| miles(n.max(1)));
            nuevos = format!(" Elo de los clanes: {} {}, {} {}.", clanes[0].1, v[0], clanes[1].1, v[1]);
        }
        let [a, z] = p.puntos;
        let t = match ganador {
            EMPATE => format!("desafío de clanes: {} y {} empataron, {a} a {z}.", clanes[0].1, clanes[1].1),
            g => {
                let (g, x) = (g as usize, 1 - g as usize);
                // Si no iba ganando, es porque los otros se fueron.
                let como = if p.puntos[g] > p.puntos[x] {
                    format!("{} a {}", p.puntos[g], p.puntos[x])
                } else {
                    "que abandonó".into()
                };
                format!("desafío de clanes: {} le ganó a {}, {como}.", clanes[g].1, clanes[x].1)
            }
        };
        let nota = if p.cuenta { "" } else { " No cuenta: ya jugaron los del día." };
        self.battle_guardar_clanes();
        self.append_log(super::clanes::REGISTRO, &[format!("{cuando} {t}{nuevos}{nota}")]);
        format!("{t}{nuevos}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_resultado_se_anota_en_la_temporada() {
        let mut c = Clan { elo: 1500, desafios: (1, 4, 2), ..Default::default() };
        anotar_resultado(&mut c, 1, 16, Some(true));
        assert_eq!((c.elo, c.desafios), (1516, (1, 5, 2)));
        anotar_resultado(&mut c, 1, 0, None);
        assert_eq!((c.elo, c.desafios), (1516, (1, 5, 2)), "un empate no suma de ninguno");
        anotar_resultado(&mut c, 2, -16, Some(false));
        assert_eq!((c.elo, c.desafios), (1500, (2, 0, 1)), "otra temporada, de cero");
        anotar_resultado(&mut c, 2, -5000, Some(false));
        assert_eq!(c.elo, 1);
    }

    #[test]
    fn completo_es_de_los_dos_lados() {
        let v = |n: usize| vec!["X".to_string(); n];
        let mut d = Desafio { clanes: [1, 2], por_lado: 2, aceptado: true, desde: 0, anotados: [v(2), v(1)], avisado: false };
        assert!(!d.completo());
        d.anotados[1].push("Y".into());
        assert!(d.completo());
        d.aceptado = false;
        assert!(!d.completo());
    }
}

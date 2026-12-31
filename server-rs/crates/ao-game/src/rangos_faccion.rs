//! D-465 (P-80, P-102): rangos de facción con méritos (`[compat] rangos_faccion_v2`), según
//! `docs-migracion/PROPUESTA-FACCIONES.md` con las respuestas recomendadas, aprobadas por el
//! dueño.
//!
//! - Los tres ejércitos comparten una escalera de 10 rangos ([`RANGOS`]): méritos, nivel y días
//!   enlistado, acumulados. `/RECOMPENSA` frente al noble sube todos los rangos que correspondan
//!   y entrega lo de cada uno; `/INFORMACION` dice qué falta.
//! - Un **mérito** es una muerte de un enemigo del ejército hecha estando enlistado, si la
//!   víctima es de nivel 20 o más, no dio otro mérito en las últimas 6 horas y no juega desde la
//!   misma IP o cuenta (más los filtros de siempre de `contar_muerte`: 10 niveles de diferencia,
//!   newbies, desnudos y arenas).
//! - Irse guarda los méritos: al volver al mismo ejército se recupera la mitad. Una expulsión
//!   además impide enlistarse por 15 días, y la segunda es definitiva.
//!
//! El VB6 (y la opción apagada) compara las muertes de toda la vida con `matadosArmada`,
//! `matadosCaos` y `matadosMilicia` (ver `facciones.rs`).

use crate::armaduras_faccion::Ejercito;
use crate::consts::MAXORO;
use crate::facciones::{titulo_caos, titulo_milicia, titulo_real};
use crate::inv::Obj;
use crate::send::{console_msg, font, Datos, SendTarget};
use crate::world::World;
use ao_data::consts::{class, obj_type as ot};
use ao_protocol::extra::{PaqueteExtra, VERSION_INSIGNIA_FACCION};
use ao_protocol::ServerPacket;
use vb6compat::VbResult;

/// Requisitos acumulados de un rango y el oro que da.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rango {
    pub meritos: i32,
    pub nivel: u8,
    pub dias: i64,
    pub oro: i32,
}

const fn r(meritos: i32, nivel: u8, dias: i64, oro: i32) -> Rango {
    Rango { meritos, nivel, dias, oro }
}

/// Los rangos 1 a 10 (`RANGOS[rango - 1]`), PROPUESTA-FACCIONES §2.1. Los niveles de los dos primeros sólo cuentan
/// para los que entraron antes de que se pidiera nivel 40 (`nivel_enlistarse`, D-651): no se les cambió lo que tenían.
pub const RANGOS: [Rango; 10] = [
    r(0, 25, 0, 0),
    r(10, 28, 3, 25_000),
    r(25, 40, 7, 0),
    r(45, 40, 10, 0),
    r(70, 42, 14, 100_000),
    r(100, 43, 21, 0),
    r(140, 45, 30, 0),
    r(190, 48, 45, 250_000),
    r(250, 50, 60, 0),
    r(330, 55, 90, 500_000),
];
pub const RANGO_MAXIMO: u8 = 10;
/// Rangos que dan la armadura de 1.ª y de 2.ª jerarquía.
pub const RANGO_PRIMERA: u8 = 3;
pub const RANGO_SEGUNDA: u8 = 6;
/// Rangos que dan un objeto con `RangoFaccion=` (arma, casco o gorro, escudo).
pub const RANGOS_CON_OBJETO: [u8; 3] = [4, 7, 8];
/// Rango que da el aura y el que da el nombre con brillo.
pub const RANGO_AURA: u8 = 9;
/// Nivel mínimo de la víctima para que dé un mérito.
pub const NIVEL_VICTIMA: u8 = 20;
/// Cada cuánto vuelve a contar la misma víctima.
pub const ESPERA_VICTIMA_S: i64 = 6 * 3600;
/// Víctimas recientes que se guardan por personaje.
const MAX_VICTIMAS: usize = 60;
const DIA_S: i64 = 86_400;
/// Días sin poder enlistarse después de una expulsión.
pub const DIAS_VETO: i64 = 15;
/// Cada cuánto un rango 10 puede proponer un evento.
pub const DIAS_PROPUESTA: i64 = 30;

fn requisitos(rango: u8) -> Rango {
    RANGOS[(rango.clamp(1, RANGO_MAXIMO) - 1) as usize]
}

/// `"1 mérito"`, `"3 días"`.
fn cuantos(n: i64, uno: &str, varios: &str) -> String {
    format!("{n} {}", if n == 1 { uno } else { varios })
}

/// Une con comas y una "y" final.
fn unir(v: &[String]) -> String {
    match v {
        [] => String::new(),
        [a] => a.clone(),
        [a @ .., z] => format!("{} y {z}", a.join(", ")),
    }
}

/// Días que faltan (hacia arriba) hasta `hasta`.
fn dias_hasta(ahora: i64, hasta: i64) -> i64 {
    ((hasta - ahora).max(0) + DIA_S - 1) / DIA_S
}

impl Ejercito {
    /// Número en `EjercitoPrevio` y en el paquete de insignia (como `Faccion=` de los nobles).
    pub fn numero(self) -> u8 {
        match self {
            Ejercito::Armada => 1,
            Ejercito::Milicia => 2,
            Ejercito::Caos => 3,
        }
    }

    pub fn titulo(self, rango: u8) -> &'static str {
        match self {
            Ejercito::Armada => titulo_real(rango),
            Ejercito::Caos => titulo_caos(rango),
            Ejercito::Milicia => titulo_milicia_v2(rango),
        }
    }
}

/// Títulos de la Milicia con 10 rangos (PROPUESTA-FACCIONES, apéndice A).
pub fn titulo_milicia_v2(rango: u8) -> &'static str {
    match rango {
        1 => "Milicia de Reserva",
        2 => "Miliciano",
        3 => "Miliciano de Élite",
        4 => "Soldado Raso",
        5 => "Soldado de la República",
        6 => "Soldado de Élite",
        7 => "Sargento de la República",
        8 => "Capitán de la República",
        9 => "Comandante de la República",
        10 => "Mariscal de la República",
        _ => "",
    }
}

impl World {
    /// Ejército en el que está enlistado.
    pub fn ejercito_de(&self, ui: i16) -> Option<Ejercito> {
        let f = &self.users[ui as usize].faccion;
        if f.armada_real == 1 {
            Some(Ejercito::Armada)
        } else if f.milicia == 1 {
            Some(Ejercito::Milicia)
        } else if f.fuerzas_caos == 1 {
            Some(Ejercito::Caos)
        } else {
            None
        }
    }

    /// Título de la Milicia según la escalera que se use.
    pub fn titulo_de_milicia(&self, rango: u8) -> &'static str {
        if self.opts.rangos_faccion_v2 {
            titulo_milicia_v2(rango)
        } else {
            titulo_milicia(rango)
        }
    }

    // ------------------------------------------------------------------ méritos

    /// ¿Matar a `muerto` le sirve al ejército `e`? Armada y Milicia: todos menos los de su propio
    /// bando; Caos: todos menos los del Caos.
    fn es_enemigo_del_ejercito(&self, e: Ejercito, muerto: i16) -> bool {
        let m = &self.users[muerto as usize].faccion;
        match e {
            Ejercito::Armada => m.armada_real != 1 && m.ciudadano == 0,
            Ejercito::Milicia => m.milicia != 1 && m.republicano == 0,
            Ejercito::Caos => m.fuerzas_caos != 1,
        }
    }

    /// Suma un mérito a `atacante` por matar a `muerto`, si cuenta. La llama `contar_muerte`
    /// después de sus propios filtros.
    pub(crate) fn sumar_merito(&mut self, muerto: i16, atacante: i16) {
        if !self.opts.rangos_faccion_v2 {
            return;
        }
        let Some(e) = self.ejercito_de(atacante) else { return };
        if !self.es_enemigo_del_ejercito(e, muerto) {
            return;
        }
        // D-665: en un clan del Caos puede haber renegados.
        let clan = self.users[atacante as usize].guild_index;
        if self.opts.clanes_de_faccion && clan > 0 && clan == self.users[muerto as usize].guild_index {
            self.info(atacante, "Es de tu clan: no suma méritos.");
            return;
        }
        if self.users[muerto as usize].stats.elv < NIVEL_VICTIMA {
            self.info(atacante, &format!("Tu víctima es de menos de nivel {NIVEL_VICTIMA}: no suma méritos."));
            return;
        }
        let (a, m) = (&self.users[atacante as usize], &self.users[muerto as usize]);
        let misma_ip = !a.ip.is_empty() && a.ip == m.ip;
        let misma_cuenta = !a.account.is_empty() && a.account.eq_ignore_ascii_case(&m.account);
        if misma_ip || misma_cuenta {
            self.info(atacante, "Matar a alguien que juega desde tu misma conexión o cuenta no suma méritos.");
            return;
        }
        let nombre = m.name.to_uppercase();
        let ahora = self.casa_ahora();
        let c = &mut self.users[atacante as usize].carrera;
        c.victimas.retain(|(_, t)| ahora - t < ESPERA_VICTIMA_S);
        if let Some((_, t)) = c.victimas.iter().find(|(n, _)| *n == nombre) {
            let min = (ESPERA_VICTIMA_S - (ahora - t) + 59) / 60;
            let falta = if min >= 60 {
                cuantos((min + 59) / 60, "hora", "horas")
            } else {
                cuantos(min, "minuto", "minutos")
            };
            self.info(atacante, &format!("Ya ganaste un mérito con esta víctima: vuelve a contar en {falta}."));
            return;
        }
        if c.victimas.len() >= MAX_VICTIMAS {
            c.victimas.remove(0);
        }
        c.victimas.push((nombre, ahora));
        c.meritos = c.meritos.saturating_add(1);
        let meritos = c.meritos;
        let rango = self.users[atacante as usize].faccion.rango;
        let m = if rango >= RANGO_MAXIMO {
            format!("Ganaste un mérito (llevás {meritos}).")
        } else if self.falta_para(atacante, rango + 1).is_empty() {
            format!(
                "Ganaste un mérito (llevás {meritos}). ¡Ya podés ascender a {}! Pedile tu /RECOMPENSA al noble de tu ejército.",
                e.titulo(rango + 1)
            )
        } else {
            let req = requisitos(rango + 1).meritos;
            format!("Ganaste un mérito: {meritos} de {} para {}.", req.max(meritos), e.titulo(rango + 1))
        };
        self.info(atacante, &m);
    }

    /// Lo que le falta a `ui` para el rango `rango` (vacío si ya cumple).
    fn falta_para(&self, ui: i16, rango: u8) -> Vec<String> {
        let q = requisitos(rango);
        let u = &self.users[ui as usize];
        let mut v = Vec::new();
        if u.carrera.meritos < q.meritos {
            v.push(cuantos((q.meritos - u.carrera.meritos) as i64, "mérito", "méritos"));
        }
        if u.stats.elv < q.nivel {
            v.push(format!("llegar a nivel {}", q.nivel));
        }
        let d = dias_hasta(self.casa_ahora(), u.carrera.enlistado + q.dias * DIA_S);
        if d > 0 {
            v.push(format!("{} de servicio", cuantos(d, "día", "días")));
        }
        v
    }

    // ------------------------------------------------------------------ enlistarse e irse

    /// ¿Una expulsión reciente le impide enlistarse? Devuelve los días que faltan.
    pub(crate) fn dias_de_veto(&self, ui: i16) -> i64 {
        if !self.opts.rangos_faccion_v2 {
            return 0;
        }
        dias_hasta(self.casa_ahora(), self.users[ui as usize].carrera.vetado_hasta)
    }

    /// Al enlistarse: empieza a contar el servicio y, si vuelve al mismo ejército, recupera la
    /// mitad de los méritos que tenía.
    pub(crate) fn empezar_carrera(&mut self, ui: i16, e: Ejercito) {
        if !self.opts.rangos_faccion_v2 {
            return;
        }
        let ahora = self.casa_ahora();
        let c = &mut self.users[ui as usize].carrera;
        let vuelve = c.ejercito_previo == e.numero();
        c.meritos = if vuelve { c.meritos_previos / 2 } else { 0 };
        c.meritos_previos = 0;
        c.ejercito_previo = 0;
        c.enlistado = ahora;
        c.rango_max = c.rango_max.max(1);
        let recupera = c.meritos;
        if recupera > 0 {
            self.info(ui, &format!("Recuperás {} de tu servicio anterior.", cuantos(recupera as i64, "mérito", "méritos")));
        }
        self.info(
            ui,
            "Desde ahora, cada enemigo que derrotes suma un mérito. Con /INFORMACION frente al noble ves qué te falta para ascender y con /RECOMPENSA ascendés.",
        );
        self.avisar_insignia(ui);
    }

    /// Al dejar el ejército (retiro o expulsión), antes de borrar las marcas de facción.
    pub(crate) fn terminar_carrera(&mut self, ui: i16) {
        if !self.opts.rangos_faccion_v2 {
            return;
        }
        let Some(e) = self.ejercito_de(ui) else { return };
        let c = &mut self.users[ui as usize].carrera;
        c.meritos_previos = c.meritos;
        c.ejercito_previo = e.numero();
        c.meritos = 0;
        c.enlistado = 0;
        c.entregado = 0; // al irse le sacan el equipo
    }

    /// Lo expulsaron por atacar a su propio bando: 15 días sin poder volver; la segunda vez, para
    /// siempre (`Reenlistadas = 200`, como la expulsión definitiva de los GMs).
    pub(crate) fn castigar_expulsion(&mut self, ui: i16) {
        if !self.opts.rangos_faccion_v2 {
            return;
        }
        let ahora = self.casa_ahora();
        let c = &mut self.users[ui as usize].carrera;
        c.expulsiones = c.expulsiones.saturating_add(1);
        c.vetado_hasta = ahora + DIAS_VETO * DIA_S;
        if c.expulsiones >= 2 {
            let path = self.paths.charfile(&self.users[ui as usize].name);
            crate::clan::wv(&path, "FACCIONES", "Reenlistadas", Some("200"));
            self.info(ui, "Es tu segunda expulsión: ningún ejército te va a volver a aceptar.");
        } else {
            self.info(ui, &format!("No vas a poder enlistarte en ningún ejército por {DIAS_VETO} días."));
        }
    }

    /// Al entrar al juego: un soldado de antes de D-465 conserva el rango con los méritos y los
    /// días mínimos de ese rango; a quien un GM echó estando desconectado se le guarda la
    /// carrera. Devuelve el aviso para mostrar después del mensaje de bienvenida.
    pub(crate) fn carrera_al_entrar(&mut self, ui: i16) -> Option<String> {
        if !self.opts.rangos_faccion_v2 {
            return None;
        }
        let ahora = self.casa_ahora();
        let e = self.ejercito_de(ui);
        let u = &mut self.users[ui as usize];
        let Some(e) = e else {
            if u.carrera.enlistado != 0 {
                u.carrera.meritos = 0;
                u.carrera.enlistado = 0;
                u.carrera.entregado = 0;
            }
            return None;
        };
        self.anotar_equipo_entregado(ui, e);
        let u = &mut self.users[ui as usize];
        if u.carrera.enlistado != 0 {
            return None;
        }
        u.faccion.rango = u.faccion.rango.clamp(1, RANGO_MAXIMO);
        let rango = u.faccion.rango;
        let q = requisitos(rango);
        u.carrera.meritos = u.carrera.meritos.max(q.meritos);
        u.carrera.enlistado = ahora - q.dias * DIA_S;
        u.carrera.rango_max = u.carrera.rango_max.max(rango);
        Some(format!(
            "Los ejércitos tienen rangos nuevos, que se ganan con méritos. Conservás tu rango: {}. Con /INFORMACION frente al noble ves qué te falta para el siguiente.",
            e.titulo(rango)
        ))
    }

    /// D-647: lo que ya tiene de los rangos que alcanzó cuenta como entregado; los soldados de antes no lo tienen anotado. Lo de un
    /// rango que todavía no alcanzó se lo prestaron: cuando llegue le toca el suyo.
    fn anotar_equipo_entregado(&mut self, ui: i16, e: Ejercito) {
        let (r1, r2) = (self.rango_de_jerarquia(e, 1), self.rango_de_jerarquia(e, 2));
        let u = &self.users[ui as usize];
        let rango = u.faccion.rango;
        let mut bits = 0;
        for o in u.invent.object.iter().chain(u.banco_invent.object.iter()).filter(|o| o.obj_index > 0) {
            if self.ejercito_de_obj(o.obj_index) != Some(e) {
                continue;
            }
            let Ok(d) = self.obj(o.obj_index) else { continue };
            bits |= match (d.rango_faccion, d.jerarquia) {
                (4, _) if rango >= 4 => 4,
                (7, _) if rango >= 7 => 8,
                (8, _) if rango >= 8 => 16,
                (0, 1) if rango >= r1 => 1,
                (0, 2) if rango >= r2 => 2,
                _ => 0,
            };
        }
        self.users[ui as usize].carrera.entregado |= bits;
    }

    // ------------------------------------------------------------------ recompensas

    /// `/INFORMACION` frente al noble del propio ejército.
    pub(crate) fn informacion_rango(&mut self, ui: i16, e: Ejercito) -> String {
        let u = &self.users[ui as usize];
        let (rango, meritos) = (u.faccion.rango, u.carrera.meritos);
        let dias = (self.casa_ahora() - u.carrera.enlistado).max(0) / DIA_S;
        let mut s = format!(
            "Sos {} (rango {rango} de {RANGO_MAXIMO}), con {} y {} de servicio.",
            e.titulo(rango),
            cuantos(meritos as i64, "mérito", "méritos"),
            cuantos(dias, "día", "días"),
        );
        if u.carrera.rango_max > rango {
            s.push_str(&format!(" Tu rango más alto fue {}.", e.titulo(u.carrera.rango_max)));
        }
        if rango >= RANGO_MAXIMO {
            s.push_str(" No hay rango más alto que el tuyo.");
            return s;
        }
        let falta = self.falta_para(ui, rango + 1);
        if falta.is_empty() {
            s.push_str(&format!(" ¡Ya podés ascender a {}! Pedime tu /RECOMPENSA.", e.titulo(rango + 1)));
        } else {
            s.push_str(&format!(" Para ascender a {} te falta: {}.", e.titulo(rango + 1), unir(&falta)));
        }
        s
    }

    /// `/RECOMPENSA` frente al noble: sube todos los rangos que cumpla y entrega lo de cada uno
    /// (y lo que haya quedado pendiente). Devuelve lo que contesta el noble.
    pub(crate) fn recompensa_rango(&mut self, ui: i16, e: Ejercito) -> VbResult<String> {
        let antes = self.users[ui as usize].faccion.rango;
        let mut oro = 0i64;
        while self.users[ui as usize].faccion.rango < RANGO_MAXIMO {
            let sig = self.users[ui as usize].faccion.rango + 1;
            if !self.falta_para(ui, sig).is_empty() {
                break;
            }
            let u = &mut self.users[ui as usize];
            u.faccion.rango = sig;
            // El oro de cada rango se cobra una sola vez, aunque se vaya y vuelva.
            if sig > u.carrera.rango_max {
                u.carrera.rango_max = sig;
                oro += requisitos(sig).oro as i64;
            }
        }
        let rango = self.users[ui as usize].faccion.rango;
        if oro > 0 {
            let gld = (self.users[ui as usize].stats.gld as i64 + oro).min(MAXORO as i64) as i32;
            self.users[ui as usize].stats.gld = gld;
            self.write(ui, &ServerPacket::UpdateGold { gld });
            self.info(ui, &format!("Recibiste {oro} monedas de oro."));
        }
        self.entregar_ropa_pendiente(ui, e);
        for q in RANGOS_CON_OBJETO.into_iter().filter(|&q| q <= rango) {
            self.entregar_objeto_de_rango(ui, e, q);
        }
        if rango == antes {
            return Ok(if rango >= RANGO_MAXIMO {
                "Ya tenés el rango más alto de nuestro ejército.".to_string()
            } else {
                let falta = self.falta_para(ui, rango + 1);
                format!("Para ascender a {} te falta: {}.", e.titulo(rango + 1), unir(&falta))
            });
        }
        if antes < RANGO_AURA && rango >= RANGO_AURA {
            self.info(ui, "Desde ahora te rodea el aura de tu ejército.");
        }
        if rango == RANGO_MAXIMO {
            self.info(
                ui,
                "Sos parte del Consejo de tu ejército: hablás con los demás consejeros con /CONSEJO texto y podés proponerle un evento por mes al staff con /PROPONER texto.",
            );
        }
        self.avisar_insignia(ui);
        self.refresh_char_status(ui)?;
        let (nombre, titulo) = (self.users[ui as usize].name.clone(), e.titulo(rango));
        self.al_ejercito(e, 1, &format!("{nombre} ascendió a {titulo}."), Some(ui));
        Ok(format!("¡Felicitaciones! Te asciendo a {titulo}."))
    }

    /// Consola a todos los conectados del ejército `e` de rango `minimo` o más.
    fn al_ejercito(&mut self, e: Ejercito, minimo: u8, texto: &str, menos: Option<i16>) {
        let fuente = match e {
            Ejercito::Armada => font::CONSEJO,
            Ejercito::Milicia => font::CITIZEN,
            Ejercito::Caos => font::CAOS,
        };
        let b = crate::send::encode(&console_msg(crate::sociales::CONSOLA_GLOBAL, texto, fuente));
        for i in 1..=self.last_user {
            let u = &self.users[i as usize];
            if u.flags.user_logged && Some(i) != menos && u.faccion.rango >= minimo && self.ejercito_de(i) == Some(e) {
                self.write_raw(i, &b);
            }
        }
    }

    /// Objeto con `RangoFaccion = rango` del ejército `e` que mejor le sirve a la clase de `ui`,
    /// o 0. Armas: el arco para el Cazador, el báculo para quien puede usarlo, si no la espada y
    /// si no la daga. Cascos y escudos: el de más defensa; el Cazador, un escudo para dos manos.
    pub fn objeto_de_rango(&self, ui: i16, e: Ejercito, rango: u8) -> i16 {
        let cazador = self.users[ui as usize].clase == class::CAZADOR as i32;
        (1..=self.data.objs.objs.len() as i16)
            .filter(|&oi| self.obj(oi).is_ok_and(|o| o.rango_faccion == rango) && self.ejercito_de_obj(oi) == Some(e))
            .filter(|&oi| self.clase_puede_usar_item(ui, oi) && self.sexo_puede_usar_item(ui, oi))
            .max_by_key(|&oi| {
                let Ok(o) = self.obj(oi) else { return (0, 0) };
                if o.obj_type == ot::OT_WEAPON {
                    let tipo = if o.proyectil != 0 {
                        if cazador { 4 } else { 0 }
                    } else if o.efecto_magico != 0 {
                        3
                    } else if o.apunala == 0 {
                        2
                    } else {
                        1
                    };
                    (tipo, o.max_hit as i32)
                } else {
                    (i32::from(cazador && o.dos_manos == 1), o.max_def as i32)
                }
            })
            .unwrap_or(0)
    }

    /// Entrega el objeto del rango si no tiene ninguno de ese rango (en el inventario o la
    /// bóveda). Con el inventario lleno queda para la próxima `/RECOMPENSA`.
    fn entregar_objeto_de_rango(&mut self, ui: i16, e: Ejercito, rango: u8) {
        // D-647: una sola vez; si lo pierde, lo vende el Intendente.
        let bit = match rango {
            4 => 4,
            7 => 8,
            _ => 16,
        };
        let u = &self.users[ui as usize];
        if u.carrera.entregado & bit != 0 {
            return;
        }
        let tiene = u
            .invent
            .object
            .iter()
            .chain(u.banco_invent.object.iter())
            .filter(|o| o.obj_index > 0)
            .any(|o| {
                self.obj(o.obj_index).is_ok_and(|d| d.rango_faccion == rango) && self.ejercito_de_obj(o.obj_index) == Some(e)
            });
        if tiene {
            self.users[ui as usize].carrera.entregado |= bit;
            return;
        }
        let oi = self.objeto_de_rango(ui, e, rango);
        if oi == 0 {
            return;
        }
        let nombre = self.obj(oi).map(|o| o.name.clone()).unwrap_or_default();
        if self.meter_item_en_inventario(ui, Obj { obj_index: oi, amount: 1 }) {
            self.users[ui as usize].carrera.entregado |= bit;
            self.info(ui, &format!("Recibiste: {nombre}."));
        } else {
            self.info(ui, &format!("No tenés lugar para tu recompensa ({nombre}): hacé espacio y volvé a pedir tu /RECOMPENSA."));
        }
    }

    // ------------------------------------------------------------------ rango 9 y 10

    /// `/CONSEJO texto`: canal de los rangos 10 de cada ejército.
    pub fn chat_consejo(&mut self, ui: i16, texto: &str) {
        let e = self.ejercito_de(ui).filter(|_| self.opts.rangos_faccion_v2);
        let Some(e) = e.filter(|_| self.users[ui as usize].faccion.rango >= RANGO_MAXIMO) else {
            self.info(ui, "El Consejo es sólo para el rango más alto de cada ejército.");
            return;
        };
        let Some(t) = self.puede_chatear(ui, texto, crate::sociales::INTERVALO_FMSG_MS, false) else { return };
        let linea = format!("[Consejo] {}: {t}", self.users[ui as usize].name);
        self.al_ejercito(e, RANGO_MAXIMO, &linea, None);
    }

    /// `/PROPONER texto`: un rango 10 le propone un evento al staff, una vez por mes. Queda en
    /// `PropuestasEventos.log` y lo ven los GMs conectados.
    pub fn proponer_evento(&mut self, ui: i16, texto: &str) {
        let puede = self.opts.rangos_faccion_v2
            && self.ejercito_de(ui).is_some()
            && self.users[ui as usize].faccion.rango >= RANGO_MAXIMO;
        if !puede {
            self.info(ui, "Sólo el rango más alto de cada ejército puede proponer eventos.");
            return;
        }
        let t: String = texto.trim().chars().filter(|c| !c.is_control()).take(200).collect();
        if t.is_empty() {
            self.info(ui, "Escribí /PROPONER y tu idea de evento.");
            return;
        }
        let ahora = self.casa_ahora();
        let ultima = self.users[ui as usize].carrera.ultima_propuesta;
        let d = if ultima == 0 { 0 } else { dias_hasta(ahora, ultima + DIAS_PROPUESTA * DIA_S) };
        if d > 0 {
            self.info(ui, &format!("Ya propusiste un evento: podés proponer otro en {}.", cuantos(d, "día", "días")));
            return;
        }
        self.users[ui as usize].carrera.ultima_propuesta = ahora;
        let linea = format!("[Propuesta de evento] {}: {t}", self.users[ui as usize].name);
        self.send_data(SendTarget::ToAdmins, 0, &console_msg(1, &linea, font::GM));
        let fecha = self.fecha_hora();
        self.append_log("PropuestasEventos.log", &[format!("{fecha} {linea}")]);
        self.info(ui, "Tu propuesta le llegó al staff. ¡Gracias!");
    }

    /// `(ejército, nivel)` de la insignia que se dibuja en `ui`: nivel 1 con el aura (rango 9) y 2
    /// también con el brillo del nombre (rango 10); `(0, 0)` sin insignia.
    pub fn insignia_de(&self, ui: i16) -> (u8, u8) {
        let u = &self.users[ui as usize];
        match self.ejercito_de(ui) {
            Some(e) if self.opts.rangos_faccion_v2 && u.show_name && u.faccion.rango >= RANGO_AURA => {
                (e.numero(), if u.faccion.rango >= RANGO_MAXIMO { 2 } else { 1 })
            }
            _ => (0, 0),
        }
    }

    fn paquete_insignia(&self, ui: i16) -> Vec<u8> {
        let (ejercito, nivel) = self.insignia_de(ui);
        PaqueteExtra::InsigniaFaccion { char_index: self.users[ui as usize].ch.char_index, ejercito, nivel }.bytes()
    }

    /// La insignia de `ui` cambió (ascendió, se enlistó o dejó el ejército): al área.
    pub(crate) fn avisar_insignia(&mut self, ui: i16) {
        if !self.opts.rangos_faccion_v2 || self.users[ui as usize].ch.char_index == 0 {
            return;
        }
        let b = self.paquete_insignia(ui);
        self.send_datos(
            SendTarget::ToPCArea,
            ui,
            Datos::PorVersion { version: VERSION_INSIGNIA_FACCION, nuevo: &b, viejo: &[] },
        );
    }

    /// A `para`, que acaba de recibir el `CharacterCreate` de `ui`: su insignia, si tiene.
    pub(crate) fn write_insignia(&mut self, para: i16, ui: i16) {
        let v = &self.users[para as usize];
        if !v.cliente_nuevo || v.cliente_nuevo_version < VERSION_INSIGNIA_FACCION || self.insignia_de(ui).1 == 0 {
            return;
        }
        let b = self.paquete_insignia(ui);
        self.write_raw(para, &b);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escalera_creciente() {
        for w in RANGOS.windows(2) {
            assert!(w[0].meritos < w[1].meritos && w[0].nivel <= w[1].nivel && w[0].dias < w[1].dias);
        }
        // PROPUESTA-FACCIONES §2.1: ~875.000 de oro en todo el recorrido.
        assert_eq!(RANGOS.iter().map(|r| r.oro).sum::<i32>(), 875_000);
        assert_eq!(requisitos(10), r(330, 55, 90, 500_000));
        assert_eq!((requisitos(RANGO_PRIMERA).nivel, requisitos(RANGO_SEGUNDA).nivel), (40, 43));
    }

    #[test]
    fn textos() {
        assert_eq!(cuantos(1, "día", "días"), "1 día");
        assert_eq!(unir(&["a".into(), "b".into(), "c".into()]), "a, b y c");
        assert_eq!(dias_hasta(100, 100), 0);
        assert_eq!(dias_hasta(100, 101), 1);
        assert_eq!(dias_hasta(0, 2 * DIA_S), 2);
        for e in [Ejercito::Armada, Ejercito::Milicia, Ejercito::Caos] {
            assert!((1..=10).all(|r| !e.titulo(r).is_empty()));
        }
    }
}

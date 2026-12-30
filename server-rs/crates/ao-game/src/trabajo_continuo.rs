//! D-540 (`[compat] trabajo_continuo`, pedidos P-167 a P-170 del dueño): dejar el personaje trabajando
//! no es un problema, pero cansa, se nota y es de a uno. Los números salen de `Dat/Trabajo.dat`
//! ([`ao_data::trabajo::ReglasTrabajo`]).
//!
//! - **Energía.** En el VB6 cada intento cuesta de 1 a 5 y la energía vuelve sola (hasta un 5% de la
//!   barra cada 0,4 s), así que nunca se acaba. Con esto no vuelve mientras se trabaja: la barra llena
//!   dura `MinutosOficio`. Al agotarse, el cliente nuevo deja de trabajar (C-289); con el macro del viejo el
//!   personaje descansa `MinutosDescanso` y sigue. Tras 10 s sin trabajar vuelve al ritmo de siempre.
//! - **Hambre y sed.** El que trabaja come y toma de lo que lleva encima.
//! - **Uno por jugador.** De una cuenta o de una conexión no trabajan dos personajes a la vez.
//! - **Se corre la voz.** Cada `Minutos`, por la consola de todos, dónde trabajan los que llevan mucha
//!   materia prima; `/TRABAJADORES` muestra lo mismo en cualquier momento.
//! - **Zonas seguras.** No se pesca, tala ni juntan raíces en ciudades (el VB6 sólo mira
//!   `MapInfo.Pk`, y la red ni eso).

use ao_data::accounts::normalize_name;
use ao_data::consts::{obj_type as ot, trigger};
use vb6compat::error::VbResult;

use crate::oficios::items;
use crate::oficios_v09::items as items_v09;
use crate::send::{console_msg, font, SendTarget};
use crate::world::World;

/// Segundos entre dos intentos con el macro de trabajo del cliente (`INT_MACRO_TRABAJO`).
const SEGUNDOS_POR_INTENTO: f32 = 0.9;
/// Sin intentar trabajar por este tiempo, la energía vuelve al ritmo de siempre.
const CORTA_MS: u32 = 10_000;
/// Hasta cuándo después del último intento cuenta como "está trabajando".
const TRABAJANDO_MS: u32 = 60_000;
/// Desde esta versión el cliente nuevo deja de trabajar al quedarse sin energía (C-289).
const VERSION_CLIC_CONTINUO: u8 = 40;
/// Cuántos lugares entran en el aviso y en `/TRABAJADORES`.
const MAX_AVISO: usize = 6;
const MAX_LISTA: usize = 20;
/// Códigos de `mensaje_trabajo` (del 1 al 10 los usan los oficios).
const MSG_OTRO_TRABAJA: u8 = 31;
const MSG_SIN_ENERGIA: u8 = 32;

/// Un trabajador con mucha materia prima encima.
struct Carga {
    nombre: String,
    mapa: i16,
    total: i32,
    recurso: &'static str,
}

/// Materia prima que costó juntar una unidad de `obj` (un lingote, los minerales que lleva: `por_lingote`) y su nombre.
fn materia_prima(obj: i16, por_lingote: impl Fn(i16) -> i16) -> Option<(i32, &'static str)> {
    let lingote = |crudo| por_lingote(crudo) as i32;
    Some(match obj {
        items::HIERRO_CRUDO => (1, "hierro"),
        items::LINGOTE_HIERRO => (lingote(items::HIERRO_CRUDO), "hierro"),
        items::PLATA_CRUDA => (1, "plata"),
        items::LINGOTE_PLATA => (lingote(items::PLATA_CRUDA), "plata"),
        items::ORO_CRUDO => (1, "oro"),
        items::LINGOTE_ORO => (lingote(items::ORO_CRUDO), "oro"),
        items::LENA => (1, "leña"),
        items_v09::RAIZ => (1, "raíces"),
        o if items::PESCADOS.contains(&o) => (1, "pescado"),
        _ => return None,
    })
}

impl World {
    /// ¿Intentó trabajar hace menos de `ms`?
    fn trabajo_hace_menos(&self, ui: i16, ms: u32) -> bool {
        self.users[ui as usize].counters.trabajo.is_some_and(|t| self.get_tick_count().wrapping_sub(t) < ms)
    }

    /// La energía no vuelve sola: está trabajando (o descansando para seguir). Que le peguen no cambia nada (D-600):
    /// antes el golpe se la devolvía y, con pociones de vida, dejándose pegar se minaba sin fin.
    pub(crate) fn energia_en_el_trabajo(&self, ui: i16) -> bool {
        self.opts.trabajo_continuo && self.trabajo_hace_menos(ui, CORTA_MS)
    }

    /// Mapa sin peleas, zona segura marcada o ciudad: ahí no se pesca, tala ni juntan raíces.
    pub(crate) fn zona_segura_trabajo(&self, ui: i16) -> VbResult<bool> {
        self.no_se_trabaja_en(self.users[ui as usize].pos)
    }

    pub(crate) fn no_se_trabaja_en(&self, p: ao_data::maps::WorldPos) -> VbResult<bool> {
        if !self.map_info(p.map)?.pk {
            return Ok(true);
        }
        Ok(self.opts.trabajo_continuo
            && (self.tile(p.map, p.x, p.y)?.trigger == trigger::ZONASEGURA as i32 || self.en_ciudad_segura(p.map)))
    }

    fn en_ciudad_segura(&self, mapa: i16) -> bool {
        self.ciudad_faccion(mapa).is_some_and(|c| c.segura)
    }

    /// Un intento de trabajo: gasta la energía. `false`: ahora no puede (descansa, o ya trabaja otro
    /// personaje del mismo jugador).
    pub(crate) fn intento_de_trabajo(&mut self, ui: i16, del_oficio: bool, costo_vb6: i16) -> VbResult<bool> {
        if !self.opts.trabajo_continuo {
            self.quitar_sta(ui, costo_vb6)?;
            return Ok(true);
        }
        // C-289: el cliente nuevo para solo. Un clic antes de recuperar energía no cuenta como trabajo: frenaba la recuperación.
        let u = &self.users[ui as usize];
        let para_solo = u.cliente_nuevo && u.cliente_nuevo_version >= VERSION_CLIC_CONTINUO;
        if para_solo && u.stats.min_sta <= 0 {
            self.mensaje_trabajo(ui, MSG_SIN_ENERGIA, "Todavía no recuperaste energía. Vuelve en unos segundos si estás vestido, sin hambre ni sed y, cuando llueve, bajo techo.");
            return Ok(false);
        }
        if !self.trabaja_uno_solo(ui) {
            return Ok(false);
        }
        if self.users[ui as usize].counters.trabajo_descansa {
            return Ok(false);
        }
        let r = &self.data.trabajo;
        let minutos = if del_oficio { r.minutos_oficio } else { r.minutos_otros };
        let descanso = r.minutos_descanso;
        let u = &mut self.users[ui as usize];
        u.counters.trabajo_resto += (u.stats.max_sta as f32 * SEGUNDOS_POR_INTENTO * 1000.0 / (60.0 * minutos)) as i32;
        let gasta = u.counters.trabajo_resto / 1000;
        u.counters.trabajo_resto %= 1000;
        if gasta > 0 {
            self.quitar_sta(ui, gasta.min(i16::MAX as i32) as i16)?;
        }
        let u = &mut self.users[ui as usize];
        if u.stats.min_sta <= 0 {
            // El macro del `.exe` viejo sigue insistiendo, y descansa.
            u.counters.trabajo_descansa = !para_solo;
            u.counters.trabajo_resto = 0;
            let msg = if para_solo {
                "Te quedaste sin energía y dejás de trabajar. En unos segundos la recuperás: hacé otro clic para seguir.".to_string()
            } else {
                format!("Te quedaste sin energía. Si lo dejás así descansás unos {descanso:.0} minutos y seguís trabajando solo.")
            };
            self.write_console_msg(1, ui, &msg, font::INFO);
        }
        Ok(true)
    }

    /// Anota que `ui` está trabajando. `false` si ya trabaja otro personaje de la misma cuenta o
    /// demasiados desde la misma conexión.
    pub(crate) fn trabaja_uno_solo(&mut self, ui: i16) -> bool {
        if !self.opts.trabajo_continuo {
            return true;
        }
        let yo = &self.users[ui as usize];
        let (cuenta, ip) = (normalize_name(&yo.account), yo.ip.clone());
        let mut de_la_cuenta = None;
        let mut de_la_conexion = 0;
        for i in (1..=self.last_user).filter(|i| *i != ui) {
            let u = &self.users[i as usize];
            if !u.flags.user_logged || !self.trabajo_hace_menos(i, TRABAJANDO_MS) {
                continue;
            }
            if normalize_name(&u.account) == cuenta {
                de_la_cuenta = Some(u.name.clone());
            }
            if !ip.is_empty() && u.ip == ip {
                de_la_conexion += 1;
            }
        }
        let tope = self.data.trabajo.por_conexion;
        let motivo = match de_la_cuenta {
            Some(n) => format!("{n} ya está trabajando. Puede trabajar un solo personaje a la vez: esperá un minuto desde que lo dejes."),
            None if tope > 0 && de_la_conexion >= tope => {
                "Ya hay otro personaje trabajando desde tu conexión. Puede trabajar uno solo a la vez.".to_string()
            }
            None => {
                let t = self.get_tick_count();
                self.users[ui as usize].counters.trabajo = Some(t);
                return true;
            }
        };
        self.mensaje_trabajo(ui, MSG_OTRO_TRABAJA, &motivo);
        false
    }

    /// Cada segundo: el descanso, la comida y el aviso de los que llevan mucho encima.
    pub(crate) fn trabajo_segundo(&mut self) {
        if !self.opts.trabajo_continuo {
            return;
        }
        for ui in 1..=self.last_user {
            let u = &self.users[ui as usize];
            if !u.flags.user_logged || u.flags.muerto == 1 || u.counters.trabajo.is_none() {
                continue;
            }
            if self.trabajo_hace_menos(ui, CORTA_MS) {
                if let Err(e) = self.comer_y_tomar(ui) {
                    tracing::warn!("Trabajo de {ui}: {e:?}");
                }
            }
            self.descanso_del_trabajo(ui);
        }
        self.avisar_cargas();
    }

    /// Un segundo del aviso para todos.
    fn avisar_cargas(&mut self) {
        self.sociales.trabajo_aviso += 1;
        if self.sociales.trabajo_aviso < self.data.trabajo.minutos_aviso * 60 {
            return;
        }
        let cargas = self.cargas_grandes();
        if cargas.is_empty() {
            return;
        }
        self.sociales.trabajo_aviso = 0;
        let mut lugares: Vec<String> = cargas.iter().take(MAX_AVISO).map(|c| self.texto_carga(c)).collect();
        if cargas.len() > MAX_AVISO {
            lugares.push(format!("{} más", cargas.len() - MAX_AVISO));
        }
        let linea = format!("Se corre la voz de cargas grandes: {}. Con /TRABAJADORES ves dónde están.", lugares.join("; "));
        self.send_data(SendTarget::ToAll, 0, &console_msg(crate::sociales::CONSOLA_GLOBAL, &linea, font::GLOBAL));
    }

    /// La barra vuelve de a poco mientras el personaje descansa para seguir trabajando.
    fn descanso_del_trabajo(&mut self, ui: i16) {
        if !self.users[ui as usize].counters.trabajo_descansa {
            return;
        }
        if !self.energia_en_el_trabajo(ui) {
            // Dejó de trabajar: la energía vuelve como siempre.
            self.users[ui as usize].counters.trabajo_descansa = false;
            return;
        }
        let segundos = self.data.trabajo.minutos_descanso * 60.0;
        let u = &mut self.users[ui as usize];
        if u.flags.hambre == 1 || u.flags.sed == 1 {
            return;
        }
        u.counters.trabajo_resto += (u.stats.max_sta as f32 * 1000.0 / segundos) as i32;
        let suma = u.counters.trabajo_resto / 1000;
        u.counters.trabajo_resto %= 1000;
        u.stats.min_sta = (u.stats.min_sta as i32 + suma).min(u.stats.max_sta as i32) as i16;
        let lleno = u.stats.min_sta >= u.stats.max_sta;
        if lleno {
            u.counters.trabajo_descansa = false;
            u.counters.trabajo_resto = 0;
        }
        if suma > 0 || lleno {
            self.write_update_sta(ui);
        }
        if lleno {
            self.write_console_msg(1, ui, "Descansaste y seguís trabajando.", font::INFO);
        }
    }

    /// El que trabaja con hambre o sed usa lo que lleva encima; si no tiene, se lo avisa una vez.
    fn comer_y_tomar(&mut self, ui: i16) -> VbResult<()> {
        let f = &self.users[ui as usize].flags;
        let (hambre, sed) = (f.hambre == 1, f.sed == 1);
        if !hambre && !sed {
            self.users[ui as usize].counters.trabajo_sin_comida = false;
            return Ok(());
        }
        let (nivel, newbie) = (self.users[ui as usize].stats.elv, self.es_newbie(ui));
        let casilla = self.users[ui as usize].invent.object.iter().position(|o| {
            o.obj_index > 0
                && o.amount > 0
                && self.obj(o.obj_index).is_ok_and(|d| {
                    // Lo que `use_inv_item` no lo dejaría usar no cuenta.
                    let puede = d.min_elv <= nivel && (d.nivel_maximo == 0 || nivel <= d.nivel_maximo) && (d.newbie == 0 || newbie);
                    let sirve = (sed && d.obj_type == ot::OT_BEBIDAS && d.min_sed > 0)
                        || (hambre && d.obj_type == ot::OT_USE_ONCE && d.min_ham > 0);
                    puede && sirve
                })
        });
        let Some(c) = casilla else {
            if !self.users[ui as usize].counters.trabajo_sin_comida {
                self.users[ui as usize].counters.trabajo_sin_comida = true;
                let falta = if sed { "sed y no llevás nada para tomar" } else { "hambre y no llevás comida" };
                self.write_console_msg(1, ui, &format!("Tenés {falta}: así no recuperás energía para seguir trabajando."), font::WARNING);
            }
            return Ok(());
        };
        // Usar un objeto cambia el mineral elegido para fundir.
        let f = &self.users[ui as usize].flags;
        let elegido = (f.target_obj_inv_index, f.target_obj_inv_slot);
        self.use_inv_item(ui, c as u8 + 1)?;
        let f = &mut self.users[ui as usize].flags;
        (f.target_obj_inv_index, f.target_obj_inv_slot) = elegido;
        Ok(())
    }

    /// Los que están trabajando fuera de las ciudades con `Carga` o más encima, del más cargado al
    /// menos. La bóveda no cuenta.
    fn cargas_grandes(&self) -> Vec<Carga> {
        let minimo = self.data.trabajo.carga;
        let mut v: Vec<Carga> = (1..=self.last_user)
            .filter(|i| {
                let u = &self.users[*i as usize];
                u.flags.user_logged && u.flags.muerto == 0 && self.trabajo_hace_menos(*i, TRABAJANDO_MS)
            })
            .filter_map(|i| {
                let u = &self.users[i as usize];
                let mapa = u.pos.map;
                if self.en_ciudad_segura(mapa) || !self.map_info(mapa).is_ok_and(|m| m.pk) {
                    return None;
                }
                let mut por_recurso: Vec<(&'static str, i32)> = Vec::new();
                for o in u.invent.object.iter().filter(|o| o.amount > 0) {
                    let Some((peso, r)) = materia_prima(o.obj_index, |m| self.minerales_por_lingote(m)) else { continue };
                    let n = peso * o.amount as i32;
                    match por_recurso.iter_mut().find(|x| x.0 == r) {
                        Some(x) => x.1 += n,
                        None => por_recurso.push((r, n)),
                    }
                }
                let total = por_recurso.iter().map(|x| x.1).sum();
                let recurso = por_recurso.iter().max_by_key(|x| x.1)?.0;
                (total >= minimo).then(|| Carga { nombre: u.name.clone(), mapa, total, recurso })
            })
            .collect();
        v.sort_by(|a, b| b.total.cmp(&a.total).then_with(|| a.nombre.cmp(&b.nombre)));
        v
    }

    /// "Minas Thôrdore (mapa 205), más de 6.000, sobre todo hierro"; con el nombre desde
    /// `CargaConNombre`.
    fn texto_carga(&self, c: &Carga) -> String {
        let lugar = self.map_info(c.mapa).map_or_else(|_| String::new(), |m| m.name.trim().to_string());
        let quien = if c.total >= self.data.trabajo.carga_con_nombre { format!("{} en ", c.nombre) } else { String::new() };
        let miles = c.total / 1000;
        let cuanto = if miles > 0 { format!("más de {miles}.000") } else { c.total.to_string() };
        format!("{quien}{lugar} (mapa {}), {cuanto} de materia prima, sobre todo {}", c.mapa, c.recurso)
    }

    /// `/TRABAJADORES`.
    pub(crate) fn listar_trabajadores(&mut self, ui: i16) {
        if !self.opts.trabajo_continuo {
            self.info(ui, crate::sociales::NO_HABILITADO);
            return;
        }
        let cargas = self.cargas_grandes();
        if cargas.is_empty() {
            self.info(ui, "Ahora no hay nadie trabajando con una carga grande encima.");
            return;
        }
        let lineas: Vec<String> = cargas.iter().take(MAX_LISTA).map(|c| self.texto_carga(c)).collect();
        self.info(ui, "Trabajando con una carga grande encima:");
        for l in lineas {
            self.info(ui, &format!("- {l}."));
        }
    }
}

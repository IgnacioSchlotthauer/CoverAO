//! Subastas (REFERENCIA-IMPERIUM #22, D-179): el NPC Subastador (`NpcType = 16`, el 164 de
//! `NPCs.dat`) está en las ciudades y en el VB6 no hace nada.
//!
//! Base: la subasta simple de IAO Clon (`mod_subastas.bas`: una subasta a la vez, anuncio a
//! todos, `/SUBASTAR precio` y `/OFERTAR monto`, cierre por tiempo). Lo que allí está roto
//! (devuelve el oro con el índice del usuario como cantidad, pierde el objeto si el dueño está
//! desconectado) se reemplaza por el correo (D-177): el oro de una oferta superada vuelve por
//! carta al que ofertó, y al cerrar el objeto va por carta al ganador y el oro al vendedor (o el
//! objeto vuelve al vendedor si nadie ofertó). Todo funciona aunque estén desconectados.
//!
//! El objeto sale del inventario (el slot elegido en el cliente nuevo) en vez del piso. La
//! subasta en curso se guarda en `Subastas/actual.txt` y sobrevive a un reinicio.

use crate::consts::MAXORO;
use crate::inv::{distancia, Obj};
use crate::send::{console_msg, font, SendTarget};
use crate::sociales::NO_HABILITADO;
use crate::world::World;
use ao_data::consts::INVENTARIO_SLOTS_TOTAL;
use ao_protocol::ServerPacket;
use vb6compat::VbResult;

/// `NpcType` del Subastador en los datos de CoverAO.
pub const NPC_SUBASTADOR: i32 = 16;
/// Duración de una subasta en segundos.
pub const DURACION_SUBASTA_S: i32 = 180;
/// Si alguien oferta cuando falta menos que esto, la subasta se estira hasta esto.
pub const PRORROGA_S: i32 = 30;
/// Cada oferta tiene que superar a la anterior al menos en este porcentaje (mínimo 1 moneda).
pub const AUMENTO_MINIMO_PCT: i64 = 5;
/// Nivel mínimo para subastar.
pub const NIVEL_MIN_SUBASTAR: u8 = 10;
const ARCHIVO: &str = "Subastas/actual.txt";

/// La subasta en curso.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Subasta {
    pub vendedor: String,
    pub obj: i16,
    pub cant: i16,
    pub precio_inicial: i32,
    pub mejor_oferta: i32,
    pub ofertante: String,
    pub restante_s: i32,
}

impl Subasta {
    /// Oferta mínima para superar a la actual.
    pub fn minima(&self) -> i32 {
        if self.ofertante.is_empty() {
            self.precio_inicial
        } else {
            let m = self.mejor_oferta as i64;
            (m + (m * AUMENTO_MINIMO_PCT / 100).max(1)).min(MAXORO as i64) as i32
        }
    }

    fn a_texto(&self) -> String {
        format!(
            "Vendedor={}\nObj={}\nCant={}\nPrecioInicial={}\nMejorOferta={}\nOfertante={}\nRestante={}\n",
            self.vendedor, self.obj, self.cant, self.precio_inicial, self.mejor_oferta, self.ofertante, self.restante_s
        )
    }

    fn de_texto(s: &str) -> Option<Subasta> {
        let mut r = Subasta::default();
        for l in s.lines() {
            let Some((k, v)) = l.split_once('=') else { continue };
            match k {
                "Vendedor" => r.vendedor = v.into(),
                "Obj" => r.obj = v.parse().ok()?,
                "Cant" => r.cant = v.parse().ok()?,
                "PrecioInicial" => r.precio_inicial = v.parse().ok()?,
                "MejorOferta" => r.mejor_oferta = v.parse().ok()?,
                "Ofertante" => r.ofertante = v.into(),
                "Restante" => r.restante_s = v.parse().ok()?,
                _ => {}
            }
        }
        (!r.vendedor.is_empty() && r.obj > 0 && r.cant > 0).then_some(r)
    }
}

impl World {
    fn guardar_subasta(&mut self) {
        self.sociales.subasta_sin_guardar = 0;
        let p = self.paths.save(ARCHIVO);
        let r = (|| -> std::io::Result<()> {
            if let Some(d) = p.parent() {
                std::fs::create_dir_all(d)?;
            }
            match &self.sociales.subasta {
                Some(s) => {
                    let tmp = p.with_extension("tmp");
                    std::fs::write(&tmp, s.a_texto())?;
                    std::fs::rename(&tmp, &p)
                }
                None if p.exists() => std::fs::remove_file(&p),
                None => Ok(()),
            }
        })();
        if let Err(e) = r {
            tracing::error!("No se pudo guardar la subasta {}: {e}", p.display());
        }
    }

    /// D-550: un personaje cambió de nombre.
    pub(crate) fn subasta_renombrar(&mut self, viejo: &str, nuevo: &str) {
        self.cargar_subasta();
        let Some(s) = &mut self.sociales.subasta else { return };
        let mut hay = false;
        for n in [&mut s.vendedor, &mut s.ofertante].into_iter().filter(|n| n.eq_ignore_ascii_case(viejo)) {
            *n = nuevo.to_string();
            hay = true;
        }
        if hay {
            self.guardar_subasta();
        }
    }

    /// D-566: ¿es el vendedor o el mejor postor de la subasta en curso?
    pub(crate) fn subasta_participa(&mut self, nombre: &str) -> bool {
        self.cargar_subasta();
        self.sociales.subasta.as_ref().is_some_and(|s| s.vendedor.eq_ignore_ascii_case(nombre) || s.ofertante.eq_ignore_ascii_case(nombre))
    }

    fn cargar_subasta(&mut self) {
        if self.sociales.subasta_cargada {
            return;
        }
        self.sociales.subasta_cargada = true;
        if let Ok(s) = std::fs::read_to_string(self.paths.save(ARCHIVO)) {
            self.sociales.subasta = Subasta::de_texto(&s);
        }
    }

    fn nombre_obj(&self, oi: i16) -> String {
        self.obj(oi).map(|o| o.name.clone()).unwrap_or_else(|_| format!("objeto {oi}"))
    }

    fn anunciar(&mut self, m: &str) {
        self.send_data(SendTarget::ToAll, 0, &console_msg(1, m, font::GUILD));
    }

    /// `/SUBASTAR slot cantidad precio` (el cliente nuevo arma el pedido con el objeto elegido en
    /// el inventario a partir de `/SUBASTAR precio [cantidad]`), frente al Subastador.
    pub fn subastar(&mut self, ui: i16, args: &str) -> VbResult<()> {
        if !self.opts.subastas || !self.opts.correo {
            self.info(ui, NO_HABILITADO);
            return Ok(());
        }
        self.cargar_subasta();
        let p: Vec<i64> = args.split_whitespace().filter_map(|x| x.parse().ok()).collect();
        if p.len() != 3 {
            self.info(ui, "Elegí un objeto del inventario y escribí /SUBASTAR PRECIO [CANTIDAD].");
            return Ok(());
        }
        let (slot, cant, precio) = (p[0], p[1], p[2]);
        if self.users[ui as usize].flags.muerto == 1 {
            self.info(ui, "¡¡Estás muerto!!");
            return Ok(());
        }
        let tn = self.users[ui as usize].flags.target_npc;
        let es_subastador = tn > 0
            && self.npc(tn as i32).map(|n| n.npc_type == NPC_SUBASTADOR).unwrap_or(false);
        if !es_subastador {
            self.info(ui, "Tenés que hacer clic en el Subastador.");
            return Ok(());
        }
        if distancia(self.npcs[tn as usize].pos, self.users[ui as usize].pos) > 3 {
            self.info(ui, "Estás demasiado lejos del Subastador.");
            return Ok(());
        }
        if self.users[ui as usize].stats.elv < NIVEL_MIN_SUBASTAR {
            self.info(ui, &format!("Tenés que ser nivel {NIVEL_MIN_SUBASTAR} para subastar."));
            return Ok(());
        }
        if let Some(s) = &self.sociales.subasta {
            let m = format!("Ya hay una subasta en curso (quedan {} segundos). Esperá a que termine.", s.restante_s);
            self.info(ui, &m);
            return Ok(());
        }
        if !(1..=MAXORO as i64).contains(&precio) {
            self.info(ui, "El precio inicial tiene que ser mayor a cero.");
            return Ok(());
        }
        if !(1..=INVENTARIO_SLOTS_TOTAL as i64).contains(&slot) || !self.users[ui as usize].invent.valido(slot as i32) || cant < 1 {
            self.info(ui, "Elegí un objeto del inventario.");
            return Ok(());
        }
        let s = *self.users[ui as usize].invent.slot(slot as i32)?;
        if s.obj_index <= 0 || (s.amount as i64) < cant {
            self.info(ui, "No tenés esa cantidad.");
            return Ok(());
        }
        let newbie = self.obj(s.obj_index)?.newbie == 1;
        if newbie || !self.item_se_cae(s.obj_index)? {
            self.info(ui, "Ese objeto no se puede subastar.");
            return Ok(());
        }
        let cant = cant as i16;
        self.quitar_user_inv_item(ui, slot as u8, cant)?;
        self.update_user_inv(false, ui, slot as u8)?;
        self.guardar_lo_que_dio(ui);
        let vendedor = self.users[ui as usize].name.clone();
        let sub = Subasta {
            vendedor: vendedor.clone(),
            obj: s.obj_index,
            cant,
            precio_inicial: precio as i32,
            mejor_oferta: 0,
            ofertante: String::new(),
            restante_s: DURACION_SUBASTA_S,
        };
        self.sociales.subasta = Some(sub);
        self.guardar_subasta();
        let n = self.nombre_obj(s.obj_index);
        self.anunciar(&format!(
            "Subastas> {vendedor} subasta {cant} {n} con un precio inicial de {precio} monedas de oro. Para ofertar escribí /OFERTAR MONTO ({} minutos).",
            DURACION_SUBASTA_S / 60
        ));
        self.append_log("Subastas.log", &[format!("{} {vendedor} subasta {} x{cant} desde {precio}", self.fecha_hora(), s.obj_index)]);
        Ok(())
    }

    /// `/OFERTAR monto`: desde cualquier lado; el oro se toma de encima.
    pub fn ofertar(&mut self, ui: i16, args: &str) -> VbResult<()> {
        if !self.opts.subastas || !self.opts.correo {
            self.info(ui, NO_HABILITADO);
            return Ok(());
        }
        self.cargar_subasta();
        let Some(s) = self.sociales.subasta.clone() else {
            self.info(ui, "¡No hay subastas en este momento!");
            return Ok(());
        };
        let Ok(monto) = args.trim().parse::<i64>() else {
            self.info(ui, &format!("Utilizá /OFERTAR MONTO (como mínimo {}).", s.minima()));
            return Ok(());
        };
        let yo = self.users[ui as usize].name.clone();
        if yo.eq_ignore_ascii_case(&s.vendedor) {
            self.info(ui, "No podés ofertar en tu propia subasta.");
            return Ok(());
        }
        if self.users[ui as usize].flags.muerto == 1 {
            self.info(ui, "¡¡Estás muerto!!");
            return Ok(());
        }
        if monto < s.minima() as i64 || monto > MAXORO as i64 {
            self.info(ui, &format!("Tu oferta tiene que ser de al menos {} monedas de oro.", s.minima()));
            return Ok(());
        }
        let monto = monto as i32;
        if self.users[ui as usize].stats.gld < monto {
            self.info(ui, "No tenés esa cantidad de oro encima.");
            return Ok(());
        }
        self.users[ui as usize].stats.gld -= monto;
        let gld = self.users[ui as usize].stats.gld;
        self.write(ui, &ServerPacket::UpdateGold { gld });
        self.guardar_lo_que_dio(ui);
        // El oro de la oferta anterior vuelve por correo.
        if !s.ofertante.is_empty() {
            let n = self.nombre_obj(s.obj);
            let texto = format!("Tu oferta por {} {n} fue superada. Te devolvemos tus {} monedas de oro.", s.cant, s.mejor_oferta);
            self.correo_sistema(&s.ofertante, "Subastador", &texto, None, s.mejor_oferta);
        }
        if let Some(sub) = self.sociales.subasta.as_mut() {
            sub.mejor_oferta = monto;
            sub.ofertante = yo.clone();
            if sub.restante_s < PRORROGA_S {
                sub.restante_s = PRORROGA_S;
            }
        }
        self.guardar_subasta();
        let falta = self.sociales.subasta.as_ref().map(|s| s.restante_s).unwrap_or(0);
        self.anunciar(&format!("Subastas> {yo} ofertó {monto} monedas de oro (quedan {falta} segundos)."));
        self.append_log("Subastas.log", &[format!("{} {yo} oferta {monto}", self.fecha_hora())]);
        Ok(())
    }

    /// `/SUBASTA`: qué se está subastando.
    pub fn info_subasta(&mut self, ui: i16) {
        if !self.opts.subastas {
            self.info(ui, NO_HABILITADO);
            return;
        }
        self.cargar_subasta();
        let m = match self.sociales.subasta.clone() {
            None => "No hay subastas en este momento. Para subastar, hablá con un Subastador.".to_string(),
            Some(s) => {
                let n = self.nombre_obj(s.obj);
                let oferta = if s.ofertante.is_empty() {
                    format!("sin ofertas (precio inicial {})", s.precio_inicial)
                } else {
                    format!("mejor oferta {} de {}", s.mejor_oferta, s.ofertante)
                };
                format!(
                    "Subastas> {} subasta {} {n}: {oferta}. Quedan {} segundos; para ofertar escribí /OFERTAR {} o más.",
                    s.vendedor, s.cant, s.restante_s, s.minima()
                )
            }
        };
        self.info(ui, &m);
    }

    fn cerrar_subasta(&mut self) {
        let Some(s) = self.sociales.subasta.take() else { return };
        let n = self.nombre_obj(s.obj);
        let o = Obj { obj_index: s.obj, amount: s.cant };
        if s.ofertante.is_empty() {
            let texto = format!("Nadie ofertó por tu subasta de {} {n}. Te devolvemos el objeto.", s.cant);
            self.correo_sistema(&s.vendedor, "Subastador", &texto, Some(o), 0);
            self.anunciar(&format!("Subastas> La subasta de {} {n} terminó sin ofertas.", s.cant));
            self.append_log("Subastas.log", &[format!("{} cierre sin ofertas: {} x{} vuelve a {}", self.fecha_hora(), s.obj, s.cant, s.vendedor)]);
        } else {
            let texto = format!("¡Ganaste la subasta de {} {n} por {} monedas de oro!", s.cant, s.mejor_oferta);
            self.correo_sistema(&s.ofertante, "Subastador", &texto, Some(o), 0);
            let texto = format!("Vendiste {} {n} en la subasta a {} por {} monedas de oro.", s.cant, s.ofertante, s.mejor_oferta);
            self.correo_sistema(&s.vendedor, "Subastador", &texto, None, s.mejor_oferta);
            self.anunciar(&format!("Subastas> {} ganó la subasta de {} {n} por {} monedas de oro.", s.ofertante, s.cant, s.mejor_oferta));
            self.append_log(
                "Subastas.log",
                &[format!("{} cierre: {} x{} de {} a {} por {}", self.fecha_hora(), s.obj, s.cant, s.vendedor, s.ofertante, s.mejor_oferta)],
            );
        }
        self.guardar_subasta();
    }

    /// Cada segundo: descuenta el tiempo y cierra.
    pub fn subastas_segundo(&mut self) {
        self.cargar_subasta();
        let Some(s) = self.sociales.subasta.as_mut() else { return };
        s.restante_s -= 1;
        let r = s.restante_s;
        if r <= 0 {
            self.cerrar_subasta();
            return;
        }
        if r == 60 || r == 10 {
            let (c, oi) = (s.cant, s.obj);
            let n = self.nombre_obj(oi);
            self.anunciar(&format!("Subastas> Quedan {r} segundos para la subasta de {c} {n}."));
        }
        self.sociales.subasta_sin_guardar += 1;
        if self.sociales.subasta_sin_guardar >= 15 {
            self.guardar_subasta();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subasta_texto_y_minima() {
        let s = Subasta {
            vendedor: "Pepe".into(),
            obj: 15,
            cant: 2,
            precio_inicial: 1000,
            mejor_oferta: 0,
            ofertante: String::new(),
            restante_s: 100,
        };
        assert_eq!(Subasta::de_texto(&s.a_texto()), Some(s.clone()));
        assert_eq!(s.minima(), 1000);
        let s2 = Subasta { mejor_oferta: 1000, ofertante: "Ana".into(), ..s };
        assert_eq!(s2.minima(), 1050);
        let s3 = Subasta { mejor_oferta: 10, ..s2 };
        assert_eq!(s3.minima(), 11);
        assert_eq!(Subasta::de_texto("Vendedor=\n"), None);
    }
}

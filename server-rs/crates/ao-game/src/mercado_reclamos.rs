//! D-569: cuando algo sale mal en el mercado de la web (`docs-migracion/PLAN-WEB.md` §4.5 y §4.6).
//!
//! - **El freno:** después de cambiar la contraseña o el mail no se vende por unos días, y lo que ya estaba en
//!   venta queda en pausa. Si le robaron la cuenta a alguien, le da tiempo de darse cuenta.
//! - **Las capturas:** en un reclamo, cada uno le puede mandar al staff la pantalla de su Mercado Pago. Es de su
//!   cuenta del banco: la ve él y el staff, nunca el otro.
//! - **Los reclamos de ventas terminadas:** el que vendió y le desconocieron el pago, y el que pagó y se la
//!   rechazaron. Si lo vendido era un personaje, el staff lo puede devolver.
//! - **Las marcas y los bloqueos**, que el staff ve y cambia.

use crate::mercado::{que_es, MAX_COMPROBANTE, MAX_MENSAJES, NO_ANDA, YA_NO};
use crate::mercado_web::{en_cuanto, miles};
use crate::premium::DIA_S;
use crate::world::World;
use ao_creditos::mercado::{Estado, Venta};
use ao_creditos::reclamos::{Cierre, Reclamo};
use ao_data::accounts::{normalize_name, valid_name};
use base64::Engine;
use std::path::PathBuf;
use vb6compat::ini::ProfileFile;

/// Hasta cuándo se puede reclamar por una venta terminada.
pub(crate) const RECLAMAR_S: i64 = 30 * DIA_S;
/// Cuánto cuenta una reserva sin pagar y cuánto un reclamo perdido.
pub(crate) const SIN_PAGAR_S: i64 = 7 * DIA_S;
pub(crate) const PERDIDO_S: i64 = 365 * DIA_S;
/// Capturas que puede mandar cada uno en una venta o en un reclamo.
const MAX_CAPTURAS: i64 = 3;
/// Lo que el staff puede pedir en un mismo reclamo.
const MAX_PEDIDOS: i64 = 30;
/// Cada cuánto se le recuerda al staff lo que lleva más de un día esperando.
const RECORDAR_S: i64 = DIA_S;

/// De dónde es una captura.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum De {
    /// De una venta sin terminar.
    Venta(i64),
    /// De un reclamo por una terminada.
    Reclamo(i64),
}

/// Lo que uno de los dos le manda al staff: texto, una captura o las dos cosas.
#[derive(Debug, Clone, Default)]
pub(crate) struct Dicho {
    pub texto: String,
    pub captura: Option<Vec<u8>>,
}

impl Dicho {
    /// `imagen`: un JPEG en base64, o nada.
    pub fn leer(texto: &str, imagen: &str) -> Result<Dicho, String> {
        const MALA: &str = "No se pudo leer la captura. Probá con otra.";
        let captura = if imagen.is_empty() { None } else { Some(base64::engine::general_purpose::STANDARD.decode(imagen).map_err(|_| MALA)?) };
        if captura.as_ref().is_some_and(|b| !es_foto(b)) {
            return Err(MALA.into());
        }
        Ok(Dicho { texto: crate::sociales::limpiar_texto(texto, 300), captura })
    }
}

/// La página las manda siempre en JPEG y ya achicadas.
pub(crate) fn es_foto(b: &[u8]) -> bool {
    b.starts_with(&[0xFF, 0xD8, 0xFF]) && b.len() <= MAX_COMPROBANTE
}

/// Lo que decide el staff en un reclamo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Fallo {
    /// Tenía razón el que reclamó. `devolver`: que el personaje vuelva a quien lo vendía.
    Razon { devolver: bool },
    SinRazon,
    /// Pedirles algo más a los dos.
    Datos,
}

impl World {
    // ------------------------------------------------------------------ el freno

    /// Lo último que cambió de lo que cuida la cuenta, y hace cuánto.
    fn mercado_cambio_de_cuenta(&self, cuenta: &str) -> Option<(&'static str, i64)> {
        let f = ProfileFile::load(&self.paths.account(cuenta));
        let cuando = |k: &str| f.get("SEGURIDAD", k).trim().parse::<i64>().unwrap_or(0);
        let (clave, mail) = (cuando("ClaveDesde"), cuando("MailCambio"));
        let ultimo = clave.max(mail);
        (ultimo > 0).then(|| (if clave >= mail { "la contraseña" } else { "el mail" }, self.premium_ahora() - ultimo))
    }

    /// Por qué esa cuenta no puede vender todavía. Comprar, sí.
    pub(crate) fn mercado_freno(&self, cuenta: &str) -> Option<String> {
        let (que, hace) = self.mercado_cambio_de_cuenta(cuenta)?;
        let falta = self.opts.mercado_freno_dias * DIA_S - hace;
        (falta > 0).then(|| format!("Cambiaste {que} hace poco. Por seguridad, vas a poder vender de nuevo en {}.", en_cuanto(falta)))
    }

    /// Por qué no se puede comprar lo que tiene en venta.
    pub(crate) fn mercado_en_pausa(&mut self, cuenta: &str) -> Option<String> {
        self.mercado_no_puede(cuenta).or_else(|| self.mercado_freno(cuenta))
    }

    /// Lo que el staff tiene que saber de quien vende antes de aprobar.
    pub(crate) fn mercado_ojo(&mut self, cuenta: &str) -> Vec<String> {
        let mut v = Vec::new();
        if let Some((que, hace)) = self.mercado_cambio_de_cuenta(cuenta).filter(|c| c.1 < 30 * DIA_S) {
            v.push(format!("Quien vende cambió {que} hace {}. Fijate que no le hayan robado la cuenta.", en_cuanto(hace.max(1))));
        }
        if self.con_libro(|l| l.mercado_bloqueo(cuenta)).flatten().is_some() {
            v.push("Quien vende está bloqueado en el mercado.".into());
        }
        v
    }

    // ------------------------------------------------------------------ las capturas

    pub(crate) fn mercado_ruta_captura(&self, de: De, n: i64) -> PathBuf {
        self.paths.save(&match de {
            De::Venta(id) => format!("Mercado/{id}-c{n}.jpg"),
            De::Reclamo(id) => format!("Mercado/r{id}-{n}.jpg"),
        })
    }

    /// Anota lo que mandó uno de los dos. Primero la captura, que es lo que puede fallar.
    pub(crate) fn mercado_anotar_dicho(&mut self, de: De, cuenta: &str, d: &Dicho) -> Result<(), String> {
        const NO_GUARDO: &str = "No se pudo guardar la captura. Probá en un rato.";
        let ahora = self.premium_ahora();
        if let Some(b) = &d.captura {
            // El número lo da el libro: se escribe con otro nombre y recién después se le pone el suyo.
            let nueva = self.paths.save("Mercado/nueva.jpg");
            let r = nueva.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|()| std::fs::write(&nueva, b));
            if let Err(e) = r {
                tracing::error!("No se pudo guardar {}: {e}", nueva.display());
                return Err(NO_GUARDO.into());
            }
            let n = self.con_libro(|l| match de {
                De::Venta(id) => l.venta_captura(id, cuenta, MAX_CAPTURAS, ahora),
                De::Reclamo(id) => l.reclamo_captura(id, cuenta, MAX_CAPTURAS, ahora),
            });
            let n = n.ok_or(NO_ANDA)?.ok_or_else(|| format!("No se pueden mandar más capturas: el máximo es {MAX_CAPTURAS}."))?;
            if let Err(e) = std::fs::rename(&nueva, self.mercado_ruta_captura(de, n)) {
                tracing::error!("Mercado, {de:?}: no se pudo guardar la captura {n}: {e}");
                return Err(NO_GUARDO.into());
            }
            self.mercado_log(&format!("{de:?}: {cuenta} manda la captura {n}"));
        }
        if !d.texto.is_empty() {
            let ok = self.con_libro(|l| match de {
                De::Venta(id) => l.venta_decir(id, cuenta, &d.texto, MAX_MENSAJES, ahora),
                De::Reclamo(id) => l.reclamo_decir(id, cuenta, &format!("dice: {}", d.texto), MAX_MENSAJES, ahora),
            });
            if !ok.ok_or(NO_ANDA)? {
                return Err("Ya no se puede escribir acá.".into());
            }
            self.mercado_log(&format!("{de:?}: {cuenta} dice: {}", d.texto));
        }
        Ok(())
    }

    /// Borra los comprobantes y las capturas de una venta que ya se olvidó.
    pub(crate) fn mercado_borrar_fotos(&mut self, id: i64) {
        let reclamos = self.con_libro(|l| l.reclamos_de_venta(id)).unwrap_or_default();
        let hasta_que_falte = |ruta: &dyn Fn(i64) -> PathBuf| (1..).take_while(|&n| std::fs::remove_file(ruta(n)).is_ok()).count();
        hasta_que_falte(&|n| self.mercado_comprobante(id, n));
        hasta_que_falte(&|n| self.mercado_ruta_captura(De::Venta(id), n));
        for r in reclamos {
            hasta_que_falte(&|n| self.mercado_ruta_captura(De::Reclamo(r.id), n));
        }
    }

    // ------------------------------------------------------------------ reclamar por una terminada

    /// Contra quién puede reclamar esa cuenta por esa venta. `None`: no puede.
    pub(crate) fn mercado_contra_quien(&mut self, cuenta: &str, v: &Venta) -> Option<String> {
        let desde = self.premium_ahora() - RECLAMAR_S;
        let contra = if v.cuenta == cuenta {
            (v.estado == Estado::Vendida && v.cambio >= desde).then(|| v.comprador.clone())
        } else {
            let suyos = self.con_libro(|l| l.rechazos_de(cuenta, desde))?;
            suyos.iter().any(|r| r.venta.id == v.id).then(|| v.cuenta.clone())
        }?;
        let ya = self.con_libro(|l| l.reclamos_de_venta(v.id))?.iter().any(|r| r.cuenta == cuenta);
        (!ya).then_some(contra)
    }

    pub(crate) fn mercado_reclamar(&mut self, cuenta: &str, id: i64, d: &Dicho) -> Result<String, String> {
        let v = self.mercado_venta(id)?;
        let contra = self.mercado_contra_quien(cuenta, &v).ok_or(YA_NO)?;
        if d.texto.is_empty() {
            return Err("Contá qué pasó.".into());
        }
        let ahora = self.premium_ahora();
        let r = self.con_libro(|l| l.reclamo_abrir(id, cuenta, &contra, &d.texto, ahora)).ok_or(NO_ANDA)?.ok_or(YA_NO)?;
        self.mercado_log(&format!("reclamo {r}, venta {id}: {cuenta} contra {contra}: {}", d.texto));
        let que = que_es(&v);
        let m = if contra == v.comprador { format!("Quien te vendió {que} dice que le sacaron la plata.") } else { format!("Quien te quiso comprar {que} dice que te pagó.") };
        self.mercado_avisar(&contra, "", &format!("{m} Contale tu parte al staff en la web, en Mis ventas y compras."));
        self.mercado_avisar_al_staff(&format!("Hay un reclamo por la venta {id} ({que}, ${}), que ya había terminado.", miles(v.precio)));
        let captura = Dicho { texto: String::new(), captura: d.captura.clone() };
        // El reclamo ya está: si la captura no entró, la puede mandar después.
        Ok(match self.mercado_anotar_dicho(De::Reclamo(r), cuenta, &captura) {
            Ok(()) => "Listo: lo va a ver el staff. La respuesta te llega por mail.".into(),
            Err(m) => format!("El reclamo quedó hecho, pero sin la captura. {m}"),
        })
    }

    fn mercado_reclamo(&mut self, id: i64) -> Result<Reclamo, String> {
        self.con_libro(|l| l.reclamo(id)).ok_or(NO_ANDA)?.filter(|r| r.cerrado == 0).ok_or_else(|| YA_NO.to_string())
    }

    pub(crate) fn mercado_reclamo_decir(&mut self, cuenta: &str, id: i64, d: &Dicho) -> Result<String, String> {
        let r = self.mercado_reclamo(id)?;
        if r.cuenta != cuenta && r.contra != cuenta {
            return Err(YA_NO.into());
        }
        if d.texto.is_empty() && d.captura.is_none() {
            return Err("Escribí algo o elegí una captura.".into());
        }
        self.mercado_anotar_dicho(De::Reclamo(id), cuenta, d)?;
        Ok("Listo: lo va a leer el staff.".into())
    }

    /// Por qué no se le puede devolver el personaje a quien lo vendió.
    fn mercado_no_se_devuelve(&mut self, r: &Reclamo, v: &Venta) -> Option<String> {
        if !v.es_personaje() || r.cuenta != v.cuenta {
            return Some("Sólo se puede devolver un personaje, y a quien lo vendió.".into());
        }
        if !self.personajes_de_cuenta(&v.comprador).iter().any(|p| p.eq_ignore_ascii_case(&v.personaje)) {
            return Some(format!("{} ya no está en la cuenta de quien lo compró.", v.personaje));
        }
        self.mercado_congelado(&v.personaje).map(|id| format!("{} está congelado por la venta {id}. Terminala antes.", v.personaje))
    }

    /// `falta`: el que no tenía razón queda marcado.
    pub(crate) fn mercado_reclamo_resolver(&mut self, cuenta: &str, id: i64, que: Fallo, falta: bool, nota: &str) -> Result<String, String> {
        if !self.mercado_aprueba(cuenta) {
            return Err(YA_NO.into());
        }
        let r = self.mercado_reclamo(id)?;
        if r.cuenta == cuenta || r.contra == cuenta {
            return Err("No podés resolver un reclamo en el que participás.".into());
        }
        let nota = crate::sociales::limpiar_texto(nota, 200);
        if nota.is_empty() {
            return Err("Escribí el motivo: lo ven los dos.".into());
        }
        let (v, ahora) = (self.mercado_venta(r.venta)?, self.premium_ahora());
        let cosa = que_es(&v);
        let (los_dos, listo) = match que {
            Fallo::Datos => {
                self.mercado_cambio(|l| l.reclamo_decir(id, cuenta, &format!("pide: {nota}"), MAX_PEDIDOS, ahora))?;
                (format!("El staff te pide algo por el reclamo de {cosa}: {nota}"), "Se lo pedimos a los dos.".to_string())
            }
            Fallo::Razon { .. } | Fallo::SinRazon => {
                let (razon, deshacer) = (que != Fallo::SinRazon, que == Fallo::Razon { devolver: true });
                if let Some(m) = deshacer.then(|| self.mercado_no_se_devuelve(&r, &v)).flatten() {
                    return Err(m);
                }
                self.mercado_cambio(|l| l.reclamo_cerrar(&Cierre { id, quien: cuenta, nota: &nota, razon, falta, deshacer }, ahora))?;
                let listo = if !deshacer {
                    "Resuelto.".to_string()
                } else if let Err(m) = self.mercado_entregar(v.id) {
                    format!("Resuelto. {} todavía no volvió: {m}", v.personaje)
                } else {
                    format!("Resuelto: {} volvió a quien lo vendía.", v.personaje)
                };
                (format!("El staff resolvió el reclamo de {cosa}, {} de quien reclamó: {nota}", if razon { "a favor" } else { "en contra" }), listo)
            }
        };
        self.mercado_log(&format!("reclamo {id}, venta {}: {cuenta} (staff) {que:?}{} {nota}", r.venta, if falta { ", con falta" } else { "" }));
        for c in [&r.cuenta, &r.contra] {
            self.mercado_avisar(c, "", &los_dos);
        }
        Ok(listo)
    }

    /// El personaje sale del juego ya, esté donde esté: va a cambiar de cuenta.
    pub(crate) fn mercado_sacar_del_juego(&mut self, personaje: &str) {
        let ui = self.usuario_conectado(personaje);
        if ui > 0 {
            self.write_show_message_box(ui, "El staff deshizo la venta de este personaje: vuelve a quien te lo vendió. Podés ver el motivo en la web, en Mercado.");
            self.flush_buffer(ui);
            self.close_socket(ui, true);
        }
    }

    // ------------------------------------------------------------------ marcas y bloqueos

    /// La cuenta con ese nombre, o la del personaje que se llama así.
    pub(crate) fn mercado_buscar_cuenta(&self, nombre: &str) -> Option<String> {
        let n = normalize_name(nombre);
        if !valid_name(&n) {
            return None;
        }
        if self.paths.account(&n).is_file() { Some(n) } else { self.cuenta_de_personaje(&n) }
    }

    pub(crate) fn mercado_sacar_marca(&mut self, cuenta: &str, marca: i64, motivo: &str) -> Result<String, String> {
        if !self.mercado_aprueba(cuenta) {
            return Err(YA_NO.into());
        }
        let de = self.con_libro(|l| l.marca_cuenta(marca)).ok_or(NO_ANDA)?.ok_or(YA_NO)?;
        if de == cuenta {
            return Err("No podés sacarte una marca a vos.".into());
        }
        let motivo = crate::sociales::limpiar_texto(motivo, 200);
        if motivo.is_empty() {
            return Err("Escribí por qué se la sacás.".into());
        }
        let ahora = self.premium_ahora();
        self.mercado_cambio(|l| l.marca_quitar(marca, cuenta, &motivo, ahora))?;
        self.mercado_log(&format!("marca {marca} de {de}: la saca {cuenta} (staff): {motivo}"));
        self.mercado_avisar(&de, "", &format!("El staff te sacó una marca del mercado: {motivo}"));
        Ok("Le sacaste la marca.".into())
    }

    pub(crate) fn mercado_dejar_afuera(&mut self, cuenta: &str, a: &str, bloquea: bool, motivo: &str) -> Result<String, String> {
        if !self.mercado_aprueba(cuenta) {
            return Err(YA_NO.into());
        }
        let a = self.mercado_buscar_cuenta(a).ok_or("No hay ninguna cuenta ni personaje con ese nombre.")?;
        if a == cuenta {
            return Err("Es tu cuenta.".into());
        }
        let motivo = crate::sociales::limpiar_texto(motivo, 200);
        if motivo.is_empty() {
            return Err("Escribí el motivo: lo va a leer.".into());
        }
        let ahora = self.premium_ahora();
        self.mercado_cambio(|l| l.mercado_bloquear(&a, bloquea, cuenta, &motivo, ahora))?;
        self.mercado_log(&format!("{a}: {cuenta} (staff) {} del mercado: {motivo}", if bloquea { "la deja afuera" } else { "la vuelve a dejar entrar" }));
        let (m, listo) = if bloquea {
            ("El staff dejó tu cuenta afuera del mercado", "Quedó afuera del mercado. Lo que tenía en venta está en pausa.")
        } else {
            ("El staff te volvió a habilitar el mercado", "Puede volver a usar el mercado.")
        };
        self.mercado_avisar(&a, "", &format!("{m}: {motivo}"));
        Ok(listo.into())
    }

    // ------------------------------------------------------------------ que no quede olvidado

    /// Un mail por día al staff si algo lleva más de un día esperando.
    pub(crate) fn mercado_recordar(&mut self, ahora: i64) {
        let p = self.paths.save("Mercado/recordado.txt");
        if self.mercado.recordado == 0 {
            // Que un reinicio no lo mande de nuevo.
            self.mercado.recordado = std::fs::read_to_string(&p).ok().and_then(|t| t.trim().parse().ok()).unwrap_or(1);
        }
        if ahora - self.mercado.recordado < RECORDAR_S {
            return;
        }
        let viejas = |v: Vec<i64>| v.into_iter().filter(|c| ahora - c >= RECORDAR_S).count();
        let ventas = self.con_libro(|l| l.ventas_en(&[Estado::Reclamo, Estado::Confirmada], 1000)).unwrap_or_default();
        let reclamos = self.con_libro(|l| l.reclamos_abiertos(1000)).unwrap_or_default();
        let (v, r) = (viejas(ventas.iter().map(|v| v.cambio).collect()), viejas(reclamos.iter().map(|r| r.creado).collect()));
        if v + r == 0 {
            return;
        }
        self.mercado.recordado = ahora;
        let guardado = p.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|()| std::fs::write(&p, ahora.to_string()));
        if let Err(e) = guardado {
            tracing::warn!("Mercado: {}: {e}", p.display());
        }
        let cuantas = |n: usize, uno: &str, varios: &str| (n > 0).then(|| if n == 1 { format!("1 {uno}") } else { format!("{n} {varios}") });
        let que: Vec<String> = [cuantas(v, "venta pagada", "ventas pagadas"), cuantas(r, "reclamo", "reclamos")].into_iter().flatten().collect();
        self.mercado_avisar_al_staff(&format!("Hace más de un día que te esperan: {}.", que.join(" y ")));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lo_que_se_manda() {
        let b64 = |b: &[u8]| base64::engine::general_purpose::STANDARD.encode(b);
        let d = Dicho::leer(" hola ", &b64(&[0xFF, 0xD8, 0xFF, 1])).unwrap();
        assert_eq!((d.texto.as_str(), d.captura.unwrap().len()), ("hola", 4));
        assert!(Dicho::leer("hola", "").unwrap().captura.is_none());
        let mut grande = vec![0u8; MAX_COMPROBANTE + 1];
        grande[..3].copy_from_slice(&[0xFF, 0xD8, 0xFF]);
        for mala in ["???".to_string(), b64(b"<svg>"), b64(&grande)] {
            assert!(Dicho::leer("hola", &mala).is_err());
        }
    }
}

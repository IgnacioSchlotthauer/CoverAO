//! D-565: lo que pide la solapa Mercado de la página de la cuenta. Las reglas están en `mercado.rs`; acá se
//! arma lo que ve cada uno:
//!
//! - **Cualquiera:** qué hay en venta, a cuánto y qué personaje lo vende.
//! - **El comprador**, desde que reserva: el alias y el titular de la cuenta a la que tiene que pagar.
//! - **El vendedor**, desde que le pagan: quién pagó y el número de operación.
//! - **El staff:** todo, también el comprobante, los reclamos y lo que hizo cada cuenta (`mercado_reclamos.rs`).
//!
//! El nombre de una cuenta sirve para entrar, así que entre jugadores no se muestra nunca: se dice "el
//! comprador" y "el vendedor".

use crate::codigos::Para;
use crate::cuenta_web::{bien, error, PedidoWeb};
use crate::mercado::{Decision, Publicacion, OTRO_ANTES, PRECIO, YA_NO};
use crate::mercado_reclamos::{De, Dicho, Fallo, PERDIDO_S, RECLAMAR_S, SIN_PAGAR_S};
use crate::world::World;
use ao_creditos::mercado::{Estado, Paso, Venta, CAPTURA};
use ao_creditos::reclamos::Reclamo;
use base64::Engine;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

const MAX_EN_VENTA: usize = 500;
const MAX_MIAS: usize = 60;
const MAX_REVISAR: usize = 50;
const MAX_MARCAS: usize = 30;

/// Cómo empieza lo que hace el staff en una venta (`ao_creditos::mercado`).
const DEL_STAFF: [&str; 4] = ["la aprueba", "la rechaza: ", "pide: ", "la deshace"];

/// Las que mueven algo. La primera vez en cada sesión piden un código por mail, aunque la cuenta lo tenga
/// apagado porque la prestan.
const CON_CODIGO: [&str; 10] = [
    "mercado_publicar",
    "mercado_publicar_personaje",
    "mercado_reservar",
    "mercado_pagar",
    "mercado_cobre",
    "mercado_recibir",
    "mercado_resolver",
    "mercado_reclamo_resolver",
    "mercado_marca",
    "mercado_bloquear",
];

pub(crate) fn miles(n: i64) -> String {
    let t = n.abs().to_string();
    let v: Vec<&str> = t.as_bytes().rchunks(3).rev().map(|c| std::str::from_utf8(c).unwrap_or("")).collect();
    format!("{}{}", if n < 0 { "-" } else { "" }, v.join("."))
}

/// "2 días", "3 horas", "10 minutos".
pub(crate) fn en_cuanto(s: i64) -> String {
    let (n, uno) = match s {
        ..=3599 => ((s + 59) / 60, "minuto"),
        3600..=172_799 => ((s + 3599) / 3600, "hora"),
        _ => ((s + 86_399) / 86_400, "día"),
    };
    format!("{n} {uno}{}", if n == 1 { "" } else { "s" })
}

/// Hay un comprobante para mirar: el de este comprador.
fn pagada(v: &Venta) -> bool {
    !v.operacion.is_empty()
}

impl World {
    pub(crate) fn web_mercado(&mut self, k: &str, cuenta: &str, p: &PedidoWeb) -> Value {
        if CON_CODIGO.contains(&p.accion.as_str()) {
            if let Some(r) = self.web_probar_mail(k, cuenta, &p.ip, Para::Mercado) {
                return r;
            }
        }
        let id = p.numero("venta");
        let r = match p.accion.as_str() {
            "mercado" => return self.web_mercado_todo(cuenta),
            "mercado_boveda" => return self.web_mercado_boveda(cuenta, p.texto("personaje")),
            "mercado_comprobante" => return self.web_mercado_comprobante(cuenta, id, p.numero("comprobante")),
            "mercado_captura" => return self.web_mercado_captura(cuenta, id, p.numero("reclamo"), p.numero("captura")),
            "mercado_cuenta" => return self.web_mercado_cuenta(cuenta, p.texto("de")),
            "mercado_mios" => return self.web_mercado_mios(cuenta),
            "mercado_personaje" => return self.web_mercado_personaje(cuenta, id, p.texto("personaje")),
            "mercado_publicar" | "mercado_publicar_personaje" | "mercado_reservar" if !p.si("acepto") => Err("Para usar el mercado tenés que ser mayor de 18 y aceptar las reglas.".into()),
            que @ ("mercado_publicar" | "mercado_publicar_personaje") => {
                let nueva = Publicacion {
                    personaje: p.texto("personaje").into(),
                    lugar: usize::try_from(p.numero("lugar")).unwrap_or(0),
                    objeto: p.numero("objeto"),
                    cantidad: p.numero("cantidad"),
                    precio: p.numero("precio"),
                    alias: p.texto("alias").into(),
                    titular: p.texto("titular").into(),
                    pedido: p.texto("pedido").chars().take(40).collect(),
                };
                if nueva.pedido.is_empty() {
                    Err("Recargá la página y probá de nuevo.".into())
                } else if que == "mercado_publicar" {
                    self.mercado_publicar(cuenta, &nueva)
                } else {
                    self.mercado_publicar_personaje(cuenta, &nueva)
                }
            }
            "mercado_retirar" => self.mercado_retirar(cuenta, id),
            "mercado_reservar" => self.mercado_reservar(cuenta, id, p.texto("personaje")),
            "mercado_cancelar" => self.mercado_cancelar(cuenta, id),
            "mercado_pagar" => match base64::engine::general_purpose::STANDARD.decode(p.texto("imagen")) {
                Ok(b) => self.mercado_pagar(cuenta, id, p.texto("pagador"), p.texto("operacion"), &b),
                Err(_) => Err("No se pudo leer la imagen del comprobante.".into()),
            },
            "mercado_cobre" => self.mercado_cobre(cuenta, id, p.si("si")),
            "mercado_recibir" => self.mercado_recibir(cuenta, id, p.texto("personaje")),
            "mercado_decir" => Dicho::leer(p.texto("texto"), p.texto("imagen")).and_then(|d| self.mercado_decir(cuenta, id, &d)),
            "mercado_reclamar" => Dicho::leer(p.texto("texto"), p.texto("imagen")).and_then(|d| self.mercado_reclamar(cuenta, id, &d)),
            "mercado_reclamo_decir" => Dicho::leer(p.texto("texto"), p.texto("imagen")).and_then(|d| self.mercado_reclamo_decir(cuenta, p.numero("reclamo"), &d)),
            "mercado_reclamo_resolver" => match p.texto("que") {
                "razon" => Ok(Fallo::Razon { devolver: p.si("devolver") }),
                "sin_razon" => Ok(Fallo::SinRazon),
                "datos" => Ok(Fallo::Datos),
                _ => Err("No se entiende.".to_string()),
            }
            .and_then(|f| self.mercado_reclamo_resolver(cuenta, p.numero("reclamo"), f, p.si("falta"), p.texto("nota"))),
            "mercado_marca" => self.mercado_sacar_marca(cuenta, p.numero("marca"), p.texto("motivo")),
            "mercado_bloquear" => self.mercado_dejar_afuera(cuenta, p.texto("de"), p.si("bloquea"), p.texto("motivo")),
            "mercado_resolver" => match p.texto("que") {
                "aprobar" => Ok(Decision::Aprobar),
                "rechazar" => Ok(Decision::Rechazar),
                "datos" => Ok(Decision::Datos),
                _ => Err("No se entiende.".to_string()),
            }
            .and_then(|d| self.mercado_resolver(cuenta, id, d, p.si("falta"), p.texto("nota"))),
            _ => Err("No existe.".into()),
        };
        match r {
            Ok(m) => bien(&m),
            Err(m) => {
                let mut e = error(&m);
                // Lo que se ve en la página quedó viejo.
                e["cambio"] = json!(m == YA_NO || m == OTRO_ANTES);
                e
            }
        }
    }

    fn web_mercado_todo(&mut self, cuenta: &str) -> Value {
        if self.premium.libro.is_none() {
            return error("El mercado está cerrado por ahora.");
        }
        let staff = self.mercado_aprueba(cuenta);
        let en_venta = self.con_libro(|l| l.ventas_en(&[Estado::Venta], MAX_EN_VENTA)).unwrap_or_default();
        let mias = self.con_libro(|l| l.ventas_de(cuenta, MAX_MIAS)).unwrap_or_default();
        let revisar = if staff { self.con_libro(|l| l.ventas_en(&[Estado::Reclamo, Estado::Confirmada], MAX_REVISAR)).unwrap_or_default() } else { Vec::new() };
        let desde = self.premium_ahora() - RECLAMAR_S;
        let mut rechazos = self.con_libro(|l| l.rechazos_de(cuenta, desde)).unwrap_or_default();
        rechazos.retain(|r| self.mercado_contra_quien(cuenta, &r.venta).is_some());
        // Los cerrados se siguen viendo un tiempo, para leer qué contestó el staff.
        let mut reclamos = self.con_libro(|l| l.reclamos_de(cuenta, MAX_MIAS)).unwrap_or_default();
        reclamos.retain(|r| r.cerrado == 0 || r.cerrado >= desde);
        let resolver = if staff { self.con_libro(|l| l.reclamos_abiertos(MAX_REVISAR)).unwrap_or_default() } else { Vec::new() };
        let mut objetos: BTreeSet<i64> = en_venta.iter().chain(&mias).chain(&revisar).chain(rechazos.iter().map(|r| &r.venta)).map(|v| v.objeto).collect();
        let reclamos: Vec<Value> = reclamos.iter().filter_map(|r| self.web_reclamo(r, cuenta, false, &mut objetos)).collect();
        let resolver: Vec<Value> = resolver.iter().filter_map(|r| self.web_reclamo(r, cuenta, true, &mut objetos)).collect();
        objetos.remove(&ao_creditos::mercado::PERSONAJE);
        let mut venden = BTreeMap::new();
        for v in &en_venta {
            if !venden.contains_key(&v.cuenta) {
                let pausa = self.mercado_en_pausa(&v.cuenta).is_some();
                venden.insert(v.cuenta.clone(), (!pausa).then(|| self.mercado_historial(&v.cuenta).vendio));
            }
        }
        let en_venta: Vec<Value> = en_venta.iter().filter_map(|v| venden[&v.cuenta].map(|vendio| self.web_en_venta(v, cuenta, vendio))).collect();
        let rechazos: Vec<Value> = rechazos
            .iter()
            .map(|r| {
                let v = &r.venta;
                json!({"id": v.id, "objeto": v.objeto, "es_personaje": v.es_personaje(), "cantidad": v.cantidad, "nombre": v.nombre, "precio": v.precio, "vende": v.personaje, "fecha": self.premium_fecha(r.cuando), "motivo": r.motivo})
            })
            .collect();
        let mias: Vec<Value> = mias.iter().map(|v| self.web_venta_mia(v, cuenta)).collect();
        let revisar: Vec<Value> = revisar.iter().map(|v| self.web_para_revisar(v, cuenta)).collect();
        let no_puede = self.mercado_no_puede(cuenta).or_else(|| self.web_puede_confirmar(cuenta).err().map(String::from));
        let saldo = self.con_libro(|l| l.saldo(cuenta)).unwrap_or_default().total();
        let sin_lugar = self.mercado_sin_lugar(cuenta, true);
        // Con los que están en venta no se vende ni se recibe nada.
        let libres: Vec<String> = self.personajes_de_cuenta(cuenta).into_iter().filter(|p| self.mercado_congelado(p).is_none()).collect();
        json!({
            "ok": true,
            "prueba": self.opts.mercado_prueba,
            "no_puede": no_puede,
            // Lo que no lo deja vender aunque pueda comprar.
            "freno": self.mercado_freno(cuenta),
            "freno_dias": self.opts.mercado_freno_dias,
            "marcas": self.web_marcas(cuenta, true),
            "reclamos": reclamos,
            "rechazos": rechazos,
            "resolver": resolver,
            "comision": self.opts.mercado_comision,
            "se_venden_personajes": self.opts.mercado_personajes,
            "comision_personaje": self.opts.mercado_comision_personaje,
            "nivel_personaje": self.opts.mercado_nivel_personaje,
            "reventa_dias": self.opts.mercado_reventa_dias,
            "saldo": saldo,
            "tope": self.opts.mercado_por_cuenta,
            "precio": [PRECIO.start(), PRECIO.end()],
            "personajes": libres,
            "sin_lugar": sin_lugar,
            "venta": en_venta,
            "mias": mias,
            "staff": staff,
            "revisar": revisar,
            "objetos": objetos,
        })
    }

    /// Cómo se ve el personaje de una venta sin terminar. Congelado no cambia: alcanza con leerlo una vez.
    fn web_vidriera(&mut self, v: &Venta) -> Value {
        if !v.es_personaje() || !v.estado.abierta() {
            return Value::Null;
        }
        if let Some(f) = self.mercado.vidriera.get(&v.id) {
            return f.clone();
        }
        let f = json!(self.web_en_vidriera(&v.personaje));
        self.mercado.vidriera.insert(v.id, f.clone());
        f
    }

    fn web_en_venta(&mut self, v: &Venta, cuenta: &str, vendio: i64) -> Value {
        json!({
            "personaje": self.web_vidriera(v),
            "id": v.id,
            "objeto": v.objeto,
            "cantidad": v.cantidad,
            "nombre": v.nombre,
            "precio": v.precio,
            "vende": v.personaje,
            "vendio": vendio,
            "desde": self.premium_fecha(v.creada),
            "mia": v.cuenta == cuenta,
        })
    }

    /// Un paso, dicho para `cuenta`. `dos`: el que vende y el que compra. El staff ve también las cuentas.
    fn web_paso(&self, p: &Paso, cuenta: &str, dos: [&str; 2], staff: bool, del_staff: bool) -> Value {
        let quien = match p.quien.as_str() {
            "servidor" => "El servidor",
            q if q == cuenta => "Vos",
            q if q == dos[0] => "El vendedor",
            q if q == dos[1] => "El comprador",
            // El staff ve con qué cuenta entra cada uno.
            q if staff => q,
            _ if del_staff => "El staff",
            // Alguien que la había reservado antes: que lo que dijo no parezca del staff.
            _ => "Otro comprador",
        };
        let fecha = self.premium_fecha(p.cuando);
        match p.que.strip_prefix(CAPTURA).and_then(|n| n.parse::<i64>().ok()) {
            // Es de su cuenta del banco: la ven él y el staff.
            Some(n) => json!({"fecha": fecha, "quien": quien, "que": "manda una captura", "captura": (staff || p.quien == cuenta).then_some(n)}),
            None => json!({"fecha": fecha, "quien": quien, "que": p.que}),
        }
    }

    fn web_pasos(&mut self, v: &Venta, cuenta: &str, staff: bool) -> Vec<Value> {
        let pasos = self.con_libro(|l| l.venta_pasos(v.id)).unwrap_or_default();
        // Lo de compradores anteriores no es de estos dos.
        let desde = pasos.iter().rposition(|p| p.que == "la reserva").filter(|_| !v.comprador.is_empty()).unwrap_or(0);
        let mut comprobantes = 0;
        pasos
            .iter()
            .enumerate()
            .filter(|(i, _)| staff || v.cuenta == cuenta || *i >= desde)
            .map(|(_, p)| {
                let mut x = self.web_paso(p, cuenta, [&v.cuenta, &v.comprador], staff, DEL_STAFF.iter().any(|x| p.que.starts_with(x)));
                // El staff los puede abrir todos, también los de compradores anteriores.
                if staff && p.que.starts_with("sube el comprobante") {
                    comprobantes += 1;
                    x["comprobante"] = json!(comprobantes);
                }
                x
            })
            .collect()
    }

    fn web_venta_mia(&mut self, v: &Venta, cuenta: &str) -> Value {
        let vendo = v.cuenta == cuenta;
        let falta = if v.vence > 0 { (v.vence - self.premium_ahora()).max(0) } else { 0 };
        let mut r = json!({
            "id": v.id,
            "objeto": v.objeto,
            "es_personaje": v.es_personaje(),
            "personaje": self.web_vidriera(v),
            "cantidad": v.cantidad,
            "nombre": v.nombre,
            "precio": v.precio,
            "estado": v.estado.texto(),
            "abierta": v.estado.abierta(),
            "vendo": vendo,
            "fecha": self.premium_fecha(v.cambio),
            "falta": if falta > 0 { json!(en_cuanto(falta)) } else { Value::Null },
            "nota": v.nota,
            // El vendedor sabe quién le compra y el comprador a quién: son los nombres que se ven en el juego.
            "vende": v.personaje,
            "recibe": v.recibe,
            "pasos": self.web_pasos(v, cuenta, false),
            "pausa": if vendo && v.estado == Estado::Venta { json!(self.mercado_en_pausa(cuenta)) } else { Value::Null },
            // Vendida hace poco: por si le desconocen el pago.
            "reclamable": vendo && self.mercado_contra_quien(cuenta, v).is_some(),
        });
        if vendo || v.estado.abierta() {
            (r["alias"], r["titular"]) = (json!(v.alias), json!(v.titular));
        }
        if pagada(v) {
            (r["pagador"], r["operacion"]) = (json!(v.pagador), json!(v.operacion));
        }
        r
    }

    fn web_para_revisar(&mut self, v: &Venta, cuenta: &str) -> Value {
        let (s, c) = (self.mercado_historial(&v.cuenta), self.mercado_historial(&v.comprador));
        let h = |cuenta: &str, personaje: &str, h: ao_creditos::mercado::Historial| {
            json!({"cuenta": cuenta, "personaje": personaje, "vendio": h.vendio, "compro": h.compro, "sin_pagar": h.sin_pagar, "reclamos": h.reclamos})
        };
        json!({
            "id": v.id,
            "objeto": v.objeto,
            "es_personaje": v.es_personaje(),
            "personaje": self.web_vidriera(v),
            "cantidad": v.cantidad,
            "nombre": v.nombre,
            "precio": v.precio,
            "estado": v.estado.texto(),
            "fecha": self.premium_fecha(v.cambio),
            "alias": v.alias,
            "titular": v.titular,
            "pagador": v.pagador,
            "operacion": v.operacion,
            "nota": v.nota,
            "ojo": self.mercado_ojo(&v.cuenta),
            "vendedor": h(&v.cuenta, &v.personaje, s),
            "comprador": h(&v.comprador, &v.recibe, c),
            "participo": v.cuenta == cuenta || v.comprador == cuenta,
            "pasos": self.web_pasos(v, cuenta, true),
        })
    }

    /// Un reclamo por una venta terminada. `staff`: para resolverlo.
    fn web_reclamo(&mut self, r: &Reclamo, cuenta: &str, staff: bool, objetos: &mut BTreeSet<i64>) -> Option<Value> {
        let v = self.con_libro(|l| l.venta(r.venta)).flatten()?;
        let pasos = self.con_libro(|l| l.reclamo_pasos(r.id)).unwrap_or_default();
        objetos.insert(v.objeto);
        // El que no vende es el que compraba, aunque en la venta ya figure otro.
        let del_vendedor = r.cuenta == v.cuenta;
        let compra = if del_vendedor { &r.contra } else { &r.cuenta };
        let participo = r.cuenta == cuenta || r.contra == cuenta;
        let pasos: Vec<Value> = pasos.iter().map(|p| self.web_paso(p, cuenta, [&v.cuenta, compra], staff, true)).collect();
        let mut x = json!({
            "id": r.id,
            "venta": v.id,
            "objeto": v.objeto,
            "es_personaje": v.es_personaje(),
            "cantidad": v.cantidad,
            "nombre": v.nombre,
            "precio": v.precio,
            "fecha": self.premium_fecha(r.creado),
            "del_vendedor": del_vendedor,
            "mio": r.cuenta == cuenta,
            "abierto": r.cerrado == 0,
            "razon": r.razon,
            "nota": r.nota,
            "pasos": pasos,
        });
        if staff {
            let (vende, compra) = (self.web_quien(&v.cuenta), self.web_quien(compra));
            let de_la_venta = self.web_pasos(&v, cuenta, true);
            for (k, y) in [
                ("vendedor", vende),
                ("comprador", compra),
                ("participo", json!(participo)),
                ("se_devuelve", json!(del_vendedor && v.es_personaje())),
                ("alias", json!(v.alias)),
                ("titular", json!(v.titular)),
                ("de_la_venta", json!(de_la_venta)),
            ] {
                x[k] = y;
            }
        }
        Some(x)
    }

    fn web_quien(&mut self, cuenta: &str) -> Value {
        let h = self.mercado_historial(cuenta);
        json!({"cuenta": cuenta, "personaje": "", "vendio": h.vendio, "compro": h.compro, "sin_pagar": h.sin_pagar, "reclamos": h.reclamos})
    }

    /// Las marcas de una cuenta. `suyas`: las que todavía cuentan, para mostrárselas.
    fn web_marcas(&mut self, cuenta: &str, suyas: bool) -> Vec<Value> {
        let ahora = self.premium_ahora();
        let v = self.con_libro(|l| l.marcas_de(cuenta, MAX_MARCAS)).unwrap_or_default();
        v.iter()
            .map(|m| (m, m.cuando + if m.sin_pagar { SIN_PAGAR_S } else { PERDIDO_S } - ahora))
            .filter(|(m, falta)| !suyas || (m.quitada.is_none() && *falta > 0))
            .map(|(m, falta)| {
                json!({
                    "id": m.id,
                    "fecha": self.premium_fecha(m.cuando),
                    "venta": m.venta,
                    "que": if m.sin_pagar { "Reserva sin pagar" } else { "Reclamo perdido" },
                    "cuenta_por": (falta > 0).then(|| en_cuanto(falta)),
                    "quitada": m.quitada,
                })
            })
            .collect()
    }

    /// Todo lo de una cuenta en el mercado, para el staff. Se busca por el nombre de la cuenta o el de un personaje.
    fn web_mercado_cuenta(&mut self, cuenta: &str, de: &str) -> Value {
        if !self.mercado_aprueba(cuenta) {
            return error("No existe.");
        }
        let Some(c) = self.mercado_buscar_cuenta(de) else { return error("No hay ninguna cuenta ni personaje con ese nombre.") };
        let ventas = self.con_libro(|l| l.ventas_de(&c, MAX_MIAS)).unwrap_or_default();
        let ventas: Vec<Value> = ventas
            .iter()
            .map(|v| json!({"id": v.id, "fecha": self.premium_fecha(v.cambio), "que": crate::mercado::que_es(v), "precio": v.precio, "estado": v.estado.texto(), "vende": v.cuenta == c}))
            .collect();
        let bloqueo = self.con_libro(|l| l.mercado_bloqueo(&c)).flatten();
        json!({
            "ok": true,
            "de": self.web_quien(&c),
            "es_mia": c == cuenta,
            // Con otro nombre: `personajes` son los dibujados de una cuenta.
            "nombres": self.personajes_de_cuenta(&c),
            "bloqueo": bloqueo.map(|b| json!({"fecha": self.premium_fecha(b.cuando), "motivo": b.motivo})),
            "ojo": self.mercado_ojo(&c),
            "marcas": self.web_marcas(&c, false),
            "ventas": ventas,
        })
    }

    /// La ven el que la mandó y el staff, si no participa.
    fn web_mercado_captura(&mut self, cuenta: &str, venta: i64, reclamo: i64, n: i64) -> Value {
        const NO: &str = "Esa captura ya no está.";
        let de_que = if reclamo > 0 {
            let r = self.con_libro(|l| l.reclamo(reclamo)).flatten();
            r.map(|r| (De::Reclamo(reclamo), [r.cuenta, r.contra], self.con_libro(|l| l.reclamo_pasos(reclamo))))
        } else {
            let v = self.con_libro(|l| l.venta(venta)).flatten();
            v.map(|v| (De::Venta(venta), [v.cuenta, v.comprador], self.con_libro(|l| l.venta_pasos(venta))))
        };
        let Some((de, dos, pasos)) = de_que else { return error(NO) };
        let que = format!("{CAPTURA}{n}");
        let Some(p) = pasos.unwrap_or_default().into_iter().find(|p| p.que == que) else { return error(NO) };
        if p.quien != cuenta && (dos.iter().any(|x| x == cuenta) || !self.mercado_aprueba(cuenta)) {
            return error(NO);
        }
        Self::web_foto(&self.mercado_ruta_captura(de, n), NO)
    }

    fn web_foto(ruta: &std::path::Path, no: &str) -> Value {
        match std::fs::read(ruta) {
            Ok(b) => json!({"ok": true, "imagen": format!("data:image/jpeg;base64,{}", base64::engine::general_purpose::STANDARD.encode(b))}),
            Err(_) => error(no),
        }
    }

    fn web_mercado_boveda(&mut self, cuenta: &str, personaje: &str) -> Value {
        let Some(p) = self.personajes_de_cuenta(cuenta).into_iter().find(|x| x.eq_ignore_ascii_case(personaje.trim())) else {
            return error("Ese personaje no es de tu cuenta.");
        };
        let b = self.mercado_boveda(cuenta, &p);
        let cosas: Vec<Value> = b
            .iter()
            .enumerate()
            .filter(|(_, c)| c.0 > 0)
            .map(|(i, c)| {
                let nombre = self.obj(c.0).map(|o| o.name.trim().to_string()).unwrap_or_default();
                json!({"lugar": i + 1, "objeto": c.0, "cantidad": c.1, "nombre": nombre, "no": self.mercado_no_vende(c.0)})
            })
            .collect();
        let objetos: BTreeSet<i16> = b.iter().filter(|c| c.0 > 0).map(|c| c.0).collect();
        json!({"ok": true, "personaje": p, "cosas": cosas, "objetos": objetos})
    }

    /// Lo ven el que lo subió y el staff.
    fn web_mercado_comprobante(&mut self, cuenta: &str, id: i64, n: i64) -> Value {
        const NO: &str = "Ese comprobante ya no está.";
        let Some(v) = self.con_libro(|l| l.venta(id)).flatten() else { return error(NO) };
        let staff = v.comprador != cuenta && v.cuenta != cuenta && self.mercado_aprueba(cuenta);
        // Quien compra ve el último que subió; el staff, el que elija.
        let n = if staff && (1..=v.comprobantes).contains(&n) {
            n
        } else if pagada(&v) && (staff || v.comprador == cuenta) {
            v.comprobantes
        } else {
            return error(NO);
        };
        Self::web_foto(&self.mercado_comprobante(id, n), NO)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numeros_y_plazos() {
        assert_eq!((miles(0), miles(999), miles(1000), miles(1234567)), ("0".into(), "999".into(), "1.000".into(), "1.234.567".into()));
        let v: Vec<_> = [1, 60, 61, 3599, 3600, 3601, 7200, 172_799, 172_800, 604_800].map(en_cuanto).into();
        assert_eq!(v, ["1 minuto", "1 minuto", "2 minutos", "60 minutos", "1 hora", "2 horas", "2 horas", "48 horas", "2 días", "7 días"]);
    }
}

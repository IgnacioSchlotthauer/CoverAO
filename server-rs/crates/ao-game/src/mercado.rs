//! D-565: el mercado entre jugadores (`docs-migracion/PLAN-WEB.md` §4). Acá está quién puede hacer qué y el
//! movimiento de los objetos; el de los personajes está en `mercado_personajes.rs`. Los pedidos de la web entran
//! por `mercado_web.rs` y las ventas quedan en el libro de créditos ([`ao_creditos::mercado`]).
//!
//! # Que nada se duplique ni se pierda
//!
//! Un objeto está siempre en un solo lugar: en una bóveda o guardado por el servidor. Como la bóveda está en el
//! personaje y la venta en el libro, son dos archivos, y el servidor se puede apagar entre uno y otro. Por eso
//! cada movimiento se hace así:
//!
//! 1. Se anota en el libro lo que se va a hacer (`publicando`, `aprobada` o `devolviendo`).
//! 2. Se cambia la bóveda y, **en el mismo guardado del personaje**, se deja una marca con el número de la venta
//!    (`[MERCADO] Hechas=`): `T12` si salió para la venta 12, `E12` si llegó.
//! 3. Se anota en el libro que se hizo.
//!
//! Si se corta antes del 2, no hay marca: se deshace, o se entrega. Si se corta después, la marca dice que ya
//! está y sólo falta el 3. [`World::mercado_revisar`] lo resuelve al arrancar y cada minuto.

use crate::consts::MAX_INVENTORY_OBJS;
use crate::mercado_reclamos::{De, Dicho, PERDIDO_S, SIN_PAGAR_S};
use crate::premium::DIA_S;
use crate::send::font;
use crate::world::World;
use ao_creditos::mercado::{Estado, Historial, Pagado, Publicada, Publicar, Venta};
use ao_data::accounts::normalize_name;
use ao_data::consts::{obj_type as ot, MAX_BANCOINVENTORY_SLOTS};
use ao_data::server_ini::{es_gm, GmList};
use std::path::{Path, PathBuf};
use vb6compat::ini::ProfileFile;

pub(crate) const SEC: &str = "MERCADO";
/// Marcas que recuerda un personaje. Alcanza con las de los movimientos sin terminar, que son de a uno.
const MAX_MARCAS: usize = 40;
pub(crate) const HORA_S: i64 = 3600;
/// Para subir el comprobante, para que el vendedor confirme y lo que dura una publicación.
pub(crate) const RESERVA_S: i64 = 2 * HORA_S;
pub(crate) const CONFIRMAR_S: i64 = DIA_S;
pub(crate) const PUBLICADA_S: i64 = 30 * DIA_S;
/// Cuándo se borran los comprobantes, el alias y los nombres de una venta terminada.
const OLVIDAR_S: i64 = 90 * DIA_S;
const REVISAR_CADA_S: u32 = 60;
pub(crate) const PRECIO: std::ops::RangeInclusive<i64> = 100..=5_000_000;
/// Compras sin terminar por cuenta.
const MAX_RESERVAS: i64 = 3;
/// Con tantas reservas sin pagar en una semana, o tantos reclamos perdidos en un año, no se usa.
const MAX_SIN_PAGAR: i64 = 3;
const MAX_RECLAMOS: i64 = 3;
/// Lo más que pesa un comprobante: la página lo manda ya achicado.
pub(crate) const MAX_COMPROBANTE: usize = 700 * 1024;
/// Comprobantes que se pueden subir en una compra, y mensajes que puede dejar cada uno en una venta.
const MAX_COMPROBANTES: usize = 5;
pub(crate) const MAX_MENSAJES: i64 = 10;

pub(crate) const NO_ANDA: &str = "El mercado no está disponible en este momento.";
pub(crate) const YA_NO: &str = "Esa venta cambió. Fijate cómo quedó y probá de nuevo.";
pub(crate) const OTRO_ANTES: &str = "Alguien lo reservó antes que vos.";
const SIN_LUGAR: &str = "No entra en la bóveda";

/// Estado en memoria del mundo.
#[derive(Default)]
pub struct Mercado {
    /// Segundos hasta la próxima revisión.
    revisar_en: u32,
    /// D-569: cuándo se le recordó al staff lo que espera (0: todavía no se leyó).
    pub(crate) recordado: i64,
    /// D-566: cómo se ve cada personaje en venta, por número de venta.
    pub(crate) vidriera: std::collections::HashMap<i64, serde_json::Value>,
    /// Para las pruebas: hace como si el servidor se apagara en ese punto de un movimiento.
    pub corte: Option<Corte>,
}

/// Dónde se puede cortar un movimiento.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Corte {
    /// Anotado en el libro, con la bóveda como estaba.
    Anotado,
    /// La bóveda cambió en memoria y no se llegó a guardar.
    SinGuardar,
    /// La bóveda se guardó y el libro todavía no lo sabe.
    Guardado,
    /// Un personaje vendido, que ya entró en la cuenta nueva y no salió de la vieja.
    EnLasDos,
    /// D-569: el que hay que devolver, ya congelado y todavía en la cuenta del que lo compró.
    Congelado,
}

/// Lo que se le hace a una bóveda.
#[derive(Debug, Clone, Copy)]
enum Mover {
    Sacar { lugar: usize, objeto: i16, cantidad: i16 },
    Poner { objeto: i16, cantidad: i16 },
}

/// Lo que se quiere vender.
#[derive(Debug, Clone, Default)]
pub struct Publicacion {
    pub personaje: String,
    /// La casilla de la bóveda, desde 1, y lo que se vio ahí.
    pub lugar: usize,
    pub objeto: i64,
    pub cantidad: i64,
    pub precio: i64,
    pub alias: String,
    pub titular: String,
    pub pedido: String,
}

/// Lo que decide el staff.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Aprobar,
    Rechazar,
    /// Pedirles algo más a los dos.
    Datos,
}

/// La bóveda como una lista de (objeto, cantidad). Devuelve la casilla que cambió.
fn aplicar(b: &mut [(i16, i16)], m: Mover) -> Result<usize, String> {
    match m {
        Mover::Sacar { lugar, objeto, cantidad } => {
            let i = lugar.wrapping_sub(1);
            let c = b.get_mut(i).filter(|c| c.0 == objeto && cantidad > 0 && c.1 >= cantidad);
            let Some(c) = c else { return Err("Eso ya no está en esa casilla de la bóveda.".into()) };
            c.1 -= cantidad;
            if c.1 == 0 {
                c.0 = 0;
            }
            Ok(i)
        }
        Mover::Poner { objeto, cantidad } => {
            let entra = |c: &(i16, i16)| c.0 == objeto && c.1 as i32 + cantidad as i32 <= MAX_INVENTORY_OBJS as i32;
            let i = b.iter().position(entra).or_else(|| b.iter().position(|c| c.0 <= 0)).ok_or(SIN_LUGAR)?;
            b[i] = (objeto, if b[i].0 == objeto { b[i].1 } else { 0 } + cantidad);
            Ok(i)
        }
    }
}

pub(crate) fn con_marca(hechas: &str, marca: &str) -> String {
    let mut v: Vec<&str> = hechas.split(',').filter(|x| !x.is_empty()).collect();
    v.push(marca);
    v[v.len().saturating_sub(MAX_MARCAS)..].join(",")
}

pub(crate) fn tiene_marca(hechas: &str, marca: &str) -> bool {
    hechas.split(',').any(|x| x == marca)
}

/// Dónde está la casilla `i` (desde 0) en el charfile.
fn clave_boveda(i: usize) -> (&'static str, String) {
    (if i < MAX_BANCOINVENTORY_SLOTS as usize { "BancoInventory" } else { "BovedaExtra" }, format!("Obj{}", i + 1))
}

/// Espera a que lo guardado esté en el disco y no sólo en la memoria de la máquina. Si no se puede, lo guardado
/// vale igual: sólo un corte de luz justo ahí lo perdería.
pub(crate) fn asegurar(p: &Path) {
    let archivo = std::fs::File::open(p).and_then(|f| f.sync_all());
    #[cfg(unix)]
    let archivo = archivo.and_then(|()| p.parent().map_or(Ok(()), |d| std::fs::File::open(d)?.sync_all()));
    if let Err(e) = archivo {
        tracing::error!("Mercado: {} se guardó, pero no se pudo asegurar en el disco: {e}", p.display());
    }
}

/// Un alias de Mercado Pago: de 6 a 20 letras, números, puntos o guiones.
fn alias_valido(a: &str) -> bool {
    (6..=20).contains(&a.len()) && a.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
}

fn nombre_de_persona(n: &str) -> bool {
    let letras = n.chars().filter(|c| c.is_alphabetic()).count();
    (4..=60).contains(&n.chars().count()) && letras >= 4 && n.chars().all(|c| c.is_alphabetic() || matches!(c, ' ' | '.' | '\'' | '-'))
}

/// "2 x Espada Larga", o sin el número si es uno.
pub(crate) fn que_es(v: &Venta) -> String {
    if v.cantidad == 1 { v.nombre.clone() } else { format!("{} x {}", v.cantidad, v.nombre) }
}

impl World {
    pub(crate) fn mercado_abierto(&self) -> bool {
        self.opts.mercado && self.premium.libro.is_some() && !self.en_battle()
    }

    pub(crate) fn mercado_log(&self, m: &str) {
        self.append_log("Mercado.log", &[format!("{} {m}", self.fecha_hora())]);
    }

    pub(crate) fn personajes_de_cuenta(&self, cuenta: &str) -> Vec<String> {
        let f = ProfileFile::load(&self.paths.account(cuenta));
        let n: usize = f.get("PJS", "NumPjs").trim().parse().unwrap_or(0);
        (1..=n.min(20)).map(|i| f.get("PJS", &format!("PJ{i}")).trim().to_string()).filter(|p| !p.is_empty()).collect()
    }

    /// El personaje de esa cuenta con ese nombre, como está escrito en ella.
    pub(crate) fn suyo(&self, cuenta: &str, personaje: &str) -> Result<String, String> {
        let p = personaje.trim();
        let p = self.personajes_de_cuenta(cuenta).into_iter().find(|x| x.eq_ignore_ascii_case(p)).ok_or("Ese personaje no es de tu cuenta.")?;
        if self.mercado_congelado(&p).is_some() { Err(format!("{p} está en venta.")) } else { Ok(p) }
    }

    pub(crate) fn mercado_venta(&mut self, id: i64) -> Result<Venta, String> {
        self.con_libro(|l| l.venta(id)).ok_or(NO_ANDA)?.ok_or_else(|| YA_NO.to_string())
    }

    /// `con_libro` para los cambios de estado: `false` es que la venta ya no estaba como se esperaba.
    pub(crate) fn mercado_cambio(&mut self, f: impl FnOnce(&mut ao_creditos::Libro) -> ao_creditos::Res<bool>) -> Result<(), String> {
        match self.con_libro(f) {
            Some(true) => Ok(()),
            Some(false) => Err(YA_NO.into()),
            None => Err(NO_ANDA.into()),
        }
    }

    // ------------------------------------------------------------------ las bóvedas

    /// Las casillas que ese personaje puede usar.
    pub(crate) fn mercado_boveda(&mut self, cuenta: &str, personaje: &str) -> Vec<(i16, i16)> {
        let ui = self.usuario_conectado(personaje);
        if ui > 0 {
            let b = &self.users[ui as usize].banco_invent;
            return b.object[..b.max_slots as usize].iter().map(|o| (o.obj_index, o.amount)).collect();
        }
        let n = self.casillas_de_boveda(cuenta);
        Self::boveda_guardada(&ProfileFile::load(&self.paths.charfile(personaje)), n)
    }

    pub(crate) fn boveda_guardada(f: &ProfileFile, casillas: usize) -> Vec<(i16, i16)> {
        let de = |i| {
            let (sec, k) = clave_boveda(i);
            let v = f.get(sec, &k);
            let (o, c) = v.trim().split_once('-')?;
            Some((o.trim().parse().ok()?, c.trim().parse().ok()?)).filter(|x: &(i16, i16)| x.0 > 0 && x.1 > 0)
        };
        (0..casillas).map(|i| de(i).unwrap_or_default()).collect()
    }

    /// ¿Ese movimiento ya está hecho en el personaje?
    pub(crate) fn mercado_hecho(&self, personaje: &str, marca: &str) -> bool {
        let ui = self.usuario_conectado(personaje);
        if ui > 0 {
            return tiene_marca(&self.users[ui as usize].mercado, marca);
        }
        tiene_marca(&ProfileFile::load(&self.paths.charfile(personaje)).get(SEC, "Hechas"), marca)
    }

    pub(crate) fn mercado_corta(&self, en: Corte) -> Result<(), String> {
        if self.mercado.corte == Some(en) { Err("corte de prueba".into()) } else { Ok(()) }
    }

    /// Cambia la bóveda y deja la marca, en un solo guardado. Con `Err` la bóveda quedó como estaba.
    fn mercado_mover(&mut self, cuenta: &str, personaje: &str, marca: &str, m: Mover) -> Result<(), String> {
        self.premium_copiar_pronto();
        let path = self.paths.charfile(personaje);
        let no_guardo = |e: &dyn std::fmt::Display| {
            tracing::error!("Mercado: no se pudo guardar {personaje} ({marca}): {e}");
            "No se pudo guardar el personaje. Probá en un rato.".to_string()
        };
        let ui = self.usuario_conectado(personaje);
        if ui <= 0 {
            if !path.is_file() {
                return Err(format!("No está el personaje {personaje}."));
            }
            let mut f = ProfileFile::load(&path);
            let mut b = Self::boveda_guardada(&f, self.casillas_de_boveda(cuenta));
            let i = aplicar(&mut b, m)?;
            self.mercado_corta(Corte::SinGuardar)?;
            let (sec, k) = clave_boveda(i);
            // La casilla vacía va como la escribe `SaveUser`: "0-0" en las 40 de siempre, y nada en las demás.
            let v = (b[i].0 > 0 || sec == "BancoInventory").then(|| format!("{}-{}", b[i].0, b[i].1));
            f.set(sec, &k, v.as_deref());
            f.set("BancoInventory", "CantidadItems", Some(&b.iter().filter(|c| c.0 > 0).count().to_string()));
            f.set(SEC, "Hechas", Some(&con_marca(&f.get(SEC, "Hechas"), marca)));
            f.save(&path).map_err(|e| no_guardo(&e))?;
            asegurar(&path);
            return Ok(());
        }
        let u = &mut self.users[ui as usize];
        let (antes, marcas) = (u.banco_invent.clone(), u.mercado.clone());
        let inv = &mut u.banco_invent;
        let max = inv.max_slots as usize;
        let mut b: Vec<(i16, i16)> = inv.object[..max].iter().map(|o| (o.obj_index, o.amount)).collect();
        let i = aplicar(&mut b, m)?;
        inv.nro_items += (b[i].0 > 0) as i16 - (inv.object[i].obj_index > 0) as i16;
        (inv.object[i].obj_index, inv.object[i].amount) = b[i];
        u.mercado = con_marca(&marcas, marca);
        self.mercado_corta(Corte::SinGuardar)?;
        self.guardar_ahora(ui);
        if !tiene_marca(&ProfileFile::load(&path).get(SEC, "Hechas"), marca) {
            let u = &mut self.users[ui as usize];
            (u.banco_invent, u.mercado) = (antes, marcas);
            return Err(no_guardo(&"no quedó la marca"));
        }
        asegurar(&path);
        // Con la bóveda abierta, que vea el cambio.
        if self.users[ui as usize].flags.comerciando {
            if let Err(e) = self.update_ban_user_inv(false, ui, i as u8 + 1) {
                tracing::debug!("Mercado: {e}");
            }
        }
        Ok(())
    }

    /// Si a este personaje le acaban de pasar el objeto, el que se lo dio puede tenerlo todavía en su archivo: si
    /// el servidor se cayera ahora volvería a tenerlo, y además estaría en venta. Guardándolos a todos antes, no.
    pub(crate) fn mercado_guardar_a_los_demas(&mut self, personaje: &str) {
        for ui in 1..=self.last_user {
            let u = &self.users[ui as usize];
            if u.flags.user_logged && !u.name.eq_ignore_ascii_case(personaje) {
                self.guardar_ahora(ui);
            }
        }
    }

    /// Por qué no se puede vender ese objeto.
    pub(crate) fn mercado_no_vende(&self, objeto: i16) -> Option<&'static str> {
        let Ok(o) = self.obj(objeto) else { return Some("No se puede vender.") };
        if o.newbie == 1 {
            Some("Los objetos de newbie no se venden.")
        } else if o.real == 1 || o.caos == 1 || o.milicia == 1 {
            Some("El equipo de facción no se vende.")
        } else if o.obj_type == ot::OT_GUITA || !self.item_se_cae(objeto).unwrap_or(false) {
            Some("Ese objeto no se puede vender.")
        } else if o.sin_mercado {
            Some("Las armas del Cofre de la Legión se venden por oro en el juego, no por plata.")
        } else {
            None
        }
    }

    // ------------------------------------------------------------------ quién puede

    /// Por qué esa cuenta no puede vender ni comprar.
    pub(crate) fn mercado_no_puede(&mut self, cuenta: &str) -> Option<String> {
        if !self.mercado_abierto() {
            return Some(NO_ANDA.into());
        }
        let ahora = self.premium_ahora();
        let Some(h) = self.con_libro(|l| l.historial_mercado(cuenta, ahora - SIN_PAGAR_S, ahora - PERDIDO_S)) else {
            return Some(NO_ANDA.into());
        };
        if let Some(b) = self.con_libro(|l| l.mercado_bloqueo(cuenta)).flatten() {
            return Some(format!("El staff dejó esta cuenta afuera del mercado: {}", b.motivo));
        }
        if h.reclamos >= MAX_RECLAMOS {
            return Some("Esta cuenta perdió varios reclamos y no puede usar más el mercado. Si te parece un error, hablá con el staff.".into());
        }
        let desde: i64 = ProfileFile::load(&self.paths.account(cuenta)).get("SEGURIDAD", "MailDesde").trim().parse().unwrap_or(0);
        let falta = desde + self.opts.mercado_espera_dias * DIA_S - ahora;
        if falta > 0 {
            return Some(format!("Confirmaste el mail de la cuenta hace poco. Por seguridad, el mercado se habilita en {}.", crate::mercado_web::en_cuanto(falta)));
        }
        None
    }

    fn mercado_no_reserva(&mut self, cuenta: &str) -> Option<String> {
        if let Some(m) = self.mercado_no_puede(cuenta) {
            return Some(m);
        }
        let ahora = self.premium_ahora();
        let (Some(h), Some(n)) = (self.con_libro(|l| l.historial_mercado(cuenta, ahora - SIN_PAGAR_S, 0)), self.con_libro(|l| l.reservas_de(cuenta))) else {
            return Some(NO_ANDA.into());
        };
        if h.sin_pagar >= MAX_SIN_PAGAR {
            return Some(format!("Dejaste {} reservas sin pagar en una semana. Vas a poder reservar de nuevo en unos días.", h.sin_pagar));
        }
        (n >= MAX_RESERVAS).then(|| format!("Ya tenés {n} compras sin terminar. Terminá una para reservar otra."))
    }

    /// Los personajes que aprueban ventas: los de `mercado_nombrados` y nadie más (D-629). Sin ninguno nombrado, los del rango más alto.
    pub(crate) fn mercado_es_del_staff(&self, personaje: &str) -> bool {
        let v = self.mercado_nombrados();
        if v.is_empty() {
            let ini = self.paths.staff_ini();
            return es_gm(&ini, GmList::Admin, personaje) || es_gm(&ini, GmList::Dios, personaje);
        }
        v.iter().any(|n| n.eq_ignore_ascii_case(personaje))
    }

    /// `[Mercado] Aprueba1=` … `Aprueba20=` de `Server.ini`. Se lee el de los datos además de la copia que el
    /// servidor guarda al batir el récord, que si no taparía a los que se agregan después.
    pub(crate) fn mercado_nombrados(&self) -> Vec<String> {
        let mut v: Vec<String> = Vec::new();
        for ini in [self.paths.data("Server.ini"), self.paths.save("Server.ini")] {
            let f = ProfileFile::load(&ini);
            for i in 1..=20 {
                let n = f.get("Mercado", &format!("Aprueba{i}")).trim().to_string();
                if !n.is_empty() && !v.iter().any(|x| x.eq_ignore_ascii_case(&n)) {
                    v.push(n);
                }
            }
        }
        v
    }

    pub(crate) fn mercado_aprueba(&self, cuenta: &str) -> bool {
        self.personajes_de_cuenta(cuenta).iter().any(|p| self.mercado_es_del_staff(p))
    }

    // ------------------------------------------------------------------ avisos

    /// En el juego si está jugando, por carta si no, y por mail.
    pub(crate) fn mercado_avisar(&mut self, cuenta: &str, personaje: &str, texto: &str) {
        let conectados: Vec<i16> = (1..=self.last_user).filter(|&i| self.users[i as usize].flags.user_logged && self.cuenta_de_usuario(i) == cuenta).collect();
        for &ui in &conectados {
            self.write_console_msg(1, ui, &format!("Mercado> {texto}"), font::GUILD);
        }
        if conectados.is_empty() && self.opts.correo {
            // El de la venta puede estar congelado, o ser ya de otro: la carta va a uno con el que se pueda entrar.
            let suyos: Vec<String> = self.personajes_de_cuenta(cuenta).into_iter().filter(|p| self.mercado_congelado(p).is_none()).collect();
            if let Some(p) = suyos.iter().find(|p| p.eq_ignore_ascii_case(personaje)).or(suyos.first()) {
                self.correo_sistema(p, "Mercado", texto, None, 0);
            }
        }
        self.avisar_por_mail(cuenta, "Mercado de LegionAO", &format!("{texto}\n\nEntrá a tu cuenta en la web, solapa Mercado.\n"));
    }

    /// Hay algo para aprobar.
    fn mercado_avisar_staff(&mut self, v: &Venta) {
        self.mercado_avisar_al_staff(&format!("La venta {} ({}, ${}) espera al staff.", v.id, que_es(v), crate::mercado_web::miles(v.precio)));
    }

    pub(crate) fn mercado_avisar_al_staff(&mut self, m: &str) {
        self.send_data(crate::send::SendTarget::ToAdmins, 0, &crate::send::console_msg(1, &format!("[Mercado] {m}"), font::GM));
        let mut cuentas: Vec<String> = self.mercado_nombrados().iter().filter_map(|p| self.cuenta_de_personaje(p)).collect();
        cuentas.sort();
        cuentas.dedup();
        for c in cuentas {
            self.avisar_por_mail(&c, "Mercado de LegionAO: hay una venta para revisar", &format!("{m}\n\nEntrá a tu cuenta en la web, solapa Mercado.\n"));
        }
    }

    // ------------------------------------------------------------------ vender

    /// Lo que tiene que estar bien se venda lo que se venda. Devuelve el alias y el titular.
    pub(crate) fn mercado_se_publica(&mut self, cuenta: &str, p: &Publicacion) -> Result<(String, String), String> {
        if let Some(m) = self.mercado_en_pausa(cuenta) {
            return Err(m);
        }
        if !PRECIO.contains(&p.precio) {
            return Err(format!("El precio va de ${} a ${}.", crate::mercado_web::miles(*PRECIO.start()), crate::mercado_web::miles(*PRECIO.end())));
        }
        let (alias, titular) = (p.alias.trim(), p.titular.trim());
        if !alias_valido(alias) {
            return Err("El alias de Mercado Pago tiene de 6 a 20 letras, números, puntos o guiones.".into());
        }
        if !nombre_de_persona(titular) {
            return Err("Escribí el nombre y apellido del titular de la cuenta de Mercado Pago.".into());
        }
        Ok((alias.to_string(), titular.to_string()))
    }

    /// Aparta la comisión y anota la venta en el libro. `None`: ese pedido ya se había hecho.
    pub(crate) fn mercado_anotar(&mut self, nueva: &Publicar<'_>) -> Result<Option<i64>, String> {
        let ahora = self.premium_ahora();
        match self.con_libro(|l| l.venta_crear(nueva, ahora)).ok_or(NO_ANDA)? {
            Publicada::Hecha(id) => Ok(Some(id)),
            Publicada::Repetida(_) => Ok(None),
            Publicada::SinSaldo => Err(format!("Para publicar hacen falta {} créditos. Si no se vende, vuelven.", nueva.comision)),
            Publicada::Muchas => Err(format!("Ya tenés {} publicaciones. Retirá una para publicar otra.", nueva.tope)),
        }
    }

    /// Lo que se vende ya está guardado: sale a la venta. Devuelve qué es.
    pub(crate) fn mercado_publicada(&mut self, id: i64) -> Result<String, String> {
        let ahora = self.premium_ahora();
        self.con_libro(|l| l.venta_lista(id, ahora + PUBLICADA_S, ahora));
        let v = self.mercado_venta(id)?;
        self.mercado_log(&format!("venta {id}: {} ({}) publica {} (objeto {}) a ${}", v.cuenta, v.personaje, que_es(&v), v.objeto, v.precio));
        let que = if v.es_personaje() { v.nombre.clone() } else { format!("{} de {}", que_es(&v), v.personaje) };
        self.avisar_por_mail(
            &v.cuenta,
            "Publicaste algo en el mercado de LegionAO",
            &format!("{que}, a ${}.\n\nSi no fuiste vos, retiralo desde la web y cambiá la contraseña.\n", crate::mercado_web::miles(v.precio)),
        );
        Ok(que_es(&v))
    }

    pub(crate) fn mercado_publicar(&mut self, cuenta: &str, p: &Publicacion) -> Result<String, String> {
        let (alias, titular) = self.mercado_se_publica(cuenta, p)?;
        let personaje = self.suyo(cuenta, &p.personaje)?;
        let (Ok(objeto), Ok(cantidad)) = (i16::try_from(p.objeto), i16::try_from(p.cantidad)) else { return Err(YA_NO.into()) };
        // Se fija antes de cobrar nada; al sacarlo se vuelve a fijar.
        let mut b = self.mercado_boveda(cuenta, &personaje);
        let sacar = Mover::Sacar { lugar: p.lugar, objeto, cantidad };
        aplicar(&mut b, sacar)?;
        if let Some(m) = self.mercado_no_vende(objeto) {
            return Err(m.into());
        }
        let nombre = self.obj(objeto).map(|o| o.name.trim().to_string()).unwrap_or_default();
        let nueva = Publicar {
            cuenta,
            personaje: &personaje,
            objeto: p.objeto,
            cantidad: p.cantidad,
            nombre: &nombre,
            precio: p.precio,
            alias: &alias,
            titular: &titular,
            comision: self.opts.mercado_comision,
            pedido: &p.pedido,
            tope: self.opts.mercado_por_cuenta,
        };
        let Some(id) = self.mercado_anotar(&nueva)? else { return Ok("Ya estaba publicado.".into()) };
        self.mercado_corta(Corte::Anotado)?;
        self.mercado_guardar_a_los_demas(&personaje);
        if let Err(m) = self.mercado_mover(cuenta, &personaje, &format!("T{id}"), sacar) {
            if self.mercado.corte.is_none() {
                let ahora = self.premium_ahora();
                self.con_libro(|l| l.venta_anular(id, ahora));
            }
            return Err(m);
        }
        self.mercado_corta(Corte::Guardado)?;
        let que = self.mercado_publicada(id)?;
        Ok(format!("Publicaste {que}. Queda guardado hasta que se venda o lo retires."))
    }

    /// El vendedor lo saca de la venta.
    pub(crate) fn mercado_retirar(&mut self, cuenta: &str, id: i64) -> Result<String, String> {
        let v = self.mercado_venta(id)?;
        if v.cuenta != cuenta {
            return Err(YA_NO.into());
        }
        if v.estado != Estado::Venta {
            return Err("Ya está reservado: no se puede retirar.".into());
        }
        let ahora = self.premium_ahora();
        self.mercado_cambio(|l| l.venta_devolver(id, cuenta, "la retira", ahora))?;
        self.mercado_entregar(id)?;
        Ok(if v.es_personaje() { format!("{} ya no está en venta. Podés volver a jugar con él.", v.nombre) } else { format!("{} volvió a la bóveda de {}.", que_es(&v), v.personaje) })
    }

    /// Pone lo que guarda el servidor en la bóveda de quien lo tiene que recibir. Se puede repetir.
    pub(crate) fn mercado_entregar(&mut self, id: i64) -> Result<(), String> {
        let v = self.mercado_venta(id)?;
        if v.es_personaje() {
            return self.mercado_entregar_personaje(&v);
        }
        let cuenta = match v.estado {
            Estado::Aprobada => &v.comprador,
            Estado::Devolviendo => &v.cuenta,
            _ => return Err(YA_NO.into()),
        };
        let marca = format!("E{id}");
        if !self.mercado_hecho(&v.recibe, &marca) {
            // D-646: puede haber cambiado de cuenta mientras tanto (una venta deshecha).
            if !self.personajes_de_cuenta(cuenta).iter().any(|p| p.eq_ignore_ascii_case(&v.recibe)) {
                return Err(format!("{} ya no está en esa cuenta. Elegí otro personaje para recibirlo.", v.recibe));
            }
            self.mercado_corta(Corte::Anotado)?;
            let (Ok(objeto), Ok(cantidad)) = (i16::try_from(v.objeto), i16::try_from(v.cantidad)) else { return Err(NO_ANDA.into()) };
            self.mercado_mover(cuenta, &v.recibe, &marca, Mover::Poner { objeto, cantidad }).map_err(|m| {
                if m == SIN_LUGAR { format!("{SIN_LUGAR} de {}. Hacé lugar y llega solo, o elegí otro personaje.", v.recibe) } else { m }
            })?;
            self.mercado_corta(Corte::Guardado)?;
        }
        let ahora = self.premium_ahora();
        self.mercado_cambio(|l| l.venta_entregada(id, ahora))?;
        self.mercado_log(&format!("venta {id}: {} llegó a la bóveda de {} ({cuenta})", que_es(&v), v.recibe));
        if v.estado == Estado::Aprobada {
            self.mercado_avisar(&v.comprador, &v.recibe, &format!("Llegó tu compra: {} está en la bóveda de {}.", que_es(&v), v.recibe));
            self.mercado_avisar(&v.cuenta, &v.personaje, &format!("Se vendió {} a ${}.", que_es(&v), crate::mercado_web::miles(v.precio)));
        }
        Ok(())
    }

    /// Lo recibe otro personaje de la cuenta (el elegido tenía la bóveda llena).
    pub(crate) fn mercado_recibir(&mut self, cuenta: &str, id: i64, personaje: &str) -> Result<String, String> {
        let v = self.mercado_venta(id)?;
        let suya = match v.estado {
            Estado::Aprobada => v.comprador == cuenta,
            Estado::Devolviendo | Estado::Deshaciendo => v.cuenta == cuenta,
            _ => false,
        };
        if !suya {
            return Err(YA_NO.into());
        }
        if v.es_personaje() {
            self.mercado_entregar(id)?;
            return Ok(format!("{} está en tu cuenta.", v.nombre));
        }
        let p = self.suyo(cuenta, personaje)?;
        // Si ya había llegado al otro, no se cambia: falta anotarlo nada más.
        if !self.mercado_hecho(&v.recibe, &format!("E{id}")) {
            self.mercado_cambio(|l| l.venta_recibe(id, &p))?;
        }
        self.mercado_entregar(id)?;
        let donde = self.mercado_venta(id)?.recibe;
        Ok(format!("{} está en la bóveda de {donde}.", que_es(&v)))
    }

    // ------------------------------------------------------------------ comprar

    pub(crate) fn mercado_reservar(&mut self, cuenta: &str, id: i64, personaje: &str) -> Result<String, String> {
        if let Some(m) = self.mercado_no_reserva(cuenta) {
            return Err(m);
        }
        let v = self.mercado_venta(id)?;
        if v.cuenta == cuenta {
            return Err("Es una venta tuya.".into());
        }
        if self.mercado_en_pausa(&v.cuenta).is_some() {
            return Err("Esa venta está en pausa: por ahora no se puede reservar.".into());
        }
        let p = if !v.es_personaje() {
            self.suyo(cuenta, personaje)?
        } else if let Some(m) = self.mercado_sin_lugar(cuenta, true) {
            return Err(m);
        } else {
            String::new()
        };
        let ahora = self.premium_ahora();
        if !self.con_libro(|l| l.venta_reservar(id, cuenta, &p, ahora + RESERVA_S, ahora)).ok_or(NO_ANDA)? {
            return Err(OTRO_ANTES.into());
        }
        self.mercado_log(&format!("venta {id}: la reserva {cuenta} ({p})"));
        self.mercado_avisar(&v.cuenta, &v.personaje, &format!("Reservaron {}. Te avisamos cuando suban el comprobante.", que_es(&v)));
        Ok("Reservado por 2 horas. Pagá y subí el comprobante antes de que venza.".into())
    }

    /// El comprador se arrepiente antes de pagar.
    pub(crate) fn mercado_cancelar(&mut self, cuenta: &str, id: i64) -> Result<String, String> {
        let v = self.mercado_venta(id)?;
        if v.comprador != cuenta || v.estado != Estado::Reservada {
            return Err(YA_NO.into());
        }
        let ahora = self.premium_ahora();
        self.mercado_cambio(|l| l.venta_soltar(id, cuenta, "cancela la reserva", ahora + PUBLICADA_S, ahora))?;
        Ok("Cancelaste la reserva.".into())
    }

    pub(crate) fn mercado_comprobante(&self, id: i64, n: i64) -> PathBuf {
        self.paths.save(&format!("Mercado/{id}-{n}.jpg"))
    }

    /// El comprador dice que pagó.
    pub(crate) fn mercado_pagar(&mut self, cuenta: &str, id: i64, pagador: &str, operacion: &str, foto: &[u8]) -> Result<String, String> {
        let v = self.mercado_venta(id)?;
        if v.comprador != cuenta || !matches!(v.estado, Estado::Reservada | Estado::Pagada | Estado::Confirmada | Estado::Reclamo) {
            return Err(YA_NO.into());
        }
        let pasos = self.con_libro(|l| l.venta_pasos(id)).ok_or(NO_ANDA)?;
        let subidos = pasos.iter().rev().take_while(|p| p.que != "la reserva").filter(|p| p.que.starts_with("sube el comprobante")).count();
        if subidos >= MAX_COMPROBANTES {
            return Err("Ya subiste varios comprobantes. Si hace falta algo más, escribile al staff.".into());
        }
        let pagador = pagador.trim();
        if !nombre_de_persona(pagador) {
            return Err("Escribí el nombre y apellido del titular de la cuenta con la que pagaste.".into());
        }
        let operacion: String = operacion.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_uppercase();
        if !(6..=30).contains(&operacion.len()) {
            return Err("Copiá el número de operación como figura en el comprobante.".into());
        }
        if !crate::mercado_reclamos::es_foto(foto) {
            return Err("No se pudo leer la imagen del comprobante. Probá con una captura de pantalla.".into());
        }
        let ruta = self.mercado_comprobante(id, v.comprobantes + 1);
        let guardada = ruta.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|()| std::fs::write(&ruta, foto));
        if let Err(e) = guardada {
            tracing::error!("No se pudo guardar {}: {e}", ruta.display());
            return Err("No se pudo guardar el comprobante. Probá en un rato.".into());
        }
        let ahora = self.premium_ahora();
        match self.con_libro(|l| l.venta_pagar(id, pagador, &operacion, ahora + CONFIRMAR_S, ahora)).ok_or(NO_ANDA)? {
            Pagado::Hecho(_) => {}
            Pagado::OperacionUsada => return Err("Ese número de operación ya se usó en otra compra.".into()),
            Pagado::NoSePuede => return Err(YA_NO.into()),
        }
        self.mercado_log(&format!("venta {id}: {cuenta} sube el comprobante de la operación {operacion}, a nombre de {pagador}"));
        if v.estado == Estado::Reservada {
            let m = format!(
                "Dicen que pagaron {}: ${} de {pagador}, operación {operacion}. Fijate en tu cuenta de Mercado Pago y confirmalo en la web. Tenés 24 horas.",
                que_es(&v),
                crate::mercado_web::miles(v.precio)
            );
            self.mercado_avisar(&v.cuenta, &v.personaje, &m);
        } else {
            self.mercado_avisar_staff(&v);
        }
        Ok("Listo. Ahora el vendedor se fija si le llegó y después lo revisa el staff.".into())
    }

    /// El vendedor dice si le llegó la plata.
    pub(crate) fn mercado_cobre(&mut self, cuenta: &str, id: i64, si: bool) -> Result<String, String> {
        let v = self.mercado_venta(id)?;
        if v.cuenta != cuenta {
            return Err(YA_NO.into());
        }
        let ahora = self.premium_ahora();
        if si {
            self.mercado_cambio(|l| l.venta_confirmar(id, cuenta, ahora))?;
        } else {
            self.mercado_cambio(|l| l.venta_reclamo(id, cuenta, "dice que no le llegó", ahora))?;
        }
        self.mercado_log(&format!("venta {id}: {cuenta} dice que {}", if si { "cobró" } else { "no le llegó" }));
        self.mercado_avisar_staff(&v);
        Ok(match (si, v.es_personaje()) {
            (true, _) => "Gracias. El staff la revisa y se entrega.",
            (false, false) => "Lo va a revisar el staff. El objeto sigue guardado.",
            (false, true) => "Lo va a revisar el staff. El personaje sigue congelado.",
        }
        .into())
    }

    /// Lo que uno de los dos le contesta al staff.
    pub(crate) fn mercado_decir(&mut self, cuenta: &str, id: i64, d: &Dicho) -> Result<String, String> {
        let v = self.mercado_venta(id)?;
        if v.cuenta != cuenta && v.comprador != cuenta {
            return Err(YA_NO.into());
        }
        if d.texto.is_empty() && d.captura.is_none() {
            return Err("Escribí algo o elegí una captura.".into());
        }
        self.mercado_anotar_dicho(De::Venta(id), cuenta, d)?;
        Ok("Listo: lo va a leer el staff.".into())
    }

    // ------------------------------------------------------------------ el staff

    /// `falta`: el que perdió el reclamo (el comprador al rechazar, el vendedor al aprobar).
    pub(crate) fn mercado_resolver(&mut self, cuenta: &str, id: i64, que: Decision, falta: bool, nota: &str) -> Result<String, String> {
        if !self.mercado_aprueba(cuenta) {
            return Err(YA_NO.into());
        }
        let v = self.mercado_venta(id)?;
        if v.cuenta == cuenta || v.comprador == cuenta {
            return Err("No podés resolver una venta en la que participás.".into());
        }
        let nota = crate::sociales::limpiar_texto(nota, 200);
        let ahora = self.premium_ahora();
        let r = match que {
            Decision::Aprobar => {
                self.mercado_cambio(|l| l.venta_aprobar(id, cuenta, falta, ahora))?;
                // Si la bóveda está llena queda aprobada y llega sola cuando haya lugar.
                match self.mercado_entregar(id) {
                    Ok(()) => "Aprobada y entregada.".to_string(),
                    Err(m) => {
                        self.mercado_avisar(&v.comprador, &v.recibe, &format!("Aprobaron tu compra de {}. {m}", que_es(&v)));
                        format!("Aprobada. Todavía no se entregó: {m}")
                    }
                }
            }
            _ if nota.is_empty() => return Err("Escribí el motivo: lo ven los dos.".into()),
            Decision::Rechazar => {
                self.mercado_cambio(|l| l.venta_rechazar(id, cuenta, &format!("la rechaza: {nota}"), ahora + PUBLICADA_S, falta, ahora))?;
                self.mercado_avisar(&v.comprador, &v.recibe, &format!("El staff rechazó tu compra de {}: {nota}", que_es(&v)));
                self.mercado_avisar(&v.cuenta, &v.personaje, &format!("El staff rechazó la venta de {}: {nota}. Vuelve a estar en venta.", que_es(&v)));
                "Rechazada. Vuelve a estar en venta.".into()
            }
            Decision::Datos => {
                self.mercado_cambio(|l| l.venta_nota(id, cuenta, &nota, ahora))?;
                self.mercado_avisar(&v.comprador, &v.recibe, &format!("El staff te pide algo por {}: {nota}", que_es(&v)));
                self.mercado_avisar(&v.cuenta, &v.personaje, &format!("El staff te pide algo por {}: {nota}", que_es(&v)));
                "Se lo pedimos a los dos.".into()
            }
        };
        self.mercado_log(&format!("venta {id}: {cuenta} (staff) {que:?}{} {nota}", if falta { ", con falta" } else { "" }));
        Ok(r)
    }

    // ------------------------------------------------------------------ solo

    /// Al arrancar. Con el mercado o la tienda apagados devuelve lo que nadie reservó.
    pub fn mercado_abrir(&mut self) {
        if self.en_battle() {
            return;
        }
        let prestado = self.premium.libro.is_none();
        if prestado {
            let p = self.paths.save("creditos.db");
            // Con la tienda apagada, `premium_abrir` no llegó a mirar la copia que trae un respaldo (D-647).
            match self.premium_desde_copia(&p) {
                Ok(true) => tracing::warn!("Faltaba {}: se empieza desde Dat/creditos-copia.db.", p.display()),
                Ok(false) => {}
                Err(e) => return tracing::error!("Mercado: no se pudo recuperar el libro desde la copia: {e}"),
            }
            if !p.is_file() {
                return;
            }
            match ao_creditos::Libro::abrir(&p) {
                Ok(l) => self.premium.libro = Some(l),
                Err(e) => return tracing::error!("Mercado: no se pudo abrir {}: {e}", p.display()),
            }
        }
        self.mercado_revisar();
        if prestado {
            self.premium.libro = None;
        }
    }

    pub(crate) fn mercado_segundo(&mut self) {
        if self.premium.libro.is_none() {
            return;
        }
        if self.mercado.revisar_en == 0 {
            self.mercado.revisar_en = REVISAR_CADA_S;
            self.mercado_revisar();
        }
        self.mercado.revisar_en -= 1;
    }

    /// Termina o deshace lo que quedó por la mitad, y hace lo que corresponde a cada plazo.
    pub fn mercado_revisar(&mut self) {
        let ahora = self.premium_ahora();
        self.mercado.vidriera.clear();
        for v in self.con_libro(|l| l.ventas_en(&[Estado::Publicando], 1000)).unwrap_or_default() {
            let salio = if v.es_personaje() { self.mercado_congelado(&v.personaje) == Some(v.id) } else { self.mercado_hecho(&v.personaje, &format!("T{}", v.id)) };
            self.mercado_log(&format!("venta {}: había quedado sin terminar, {}", v.id, if salio { "se publica" } else { "se anula" }));
            self.con_libro(|l| if salio { l.venta_lista(v.id, ahora + PUBLICADA_S, ahora) } else { l.venta_anular(v.id, ahora) });
        }
        for v in self.con_libro(|l| l.ventas_vencidas(ahora)).unwrap_or_default() {
            self.mercado_vencio(&v, ahora);
        }
        if !self.opts.mercado || !self.opts.premium {
            for v in self.con_libro(|l| l.ventas_en(&[Estado::Venta], 1000)).unwrap_or_default() {
                self.con_libro(|l| l.venta_devolver(v.id, "servidor", "el mercado está apagado", ahora));
            }
        }
        for v in self.con_libro(|l| l.ventas_en(&[Estado::Aprobada, Estado::Devolviendo, Estado::Deshaciendo], 1000)).unwrap_or_default() {
            if let Err(e) = self.mercado_entregar(v.id) {
                tracing::debug!("Mercado, venta {}: {e}", v.id);
            }
        }
        for id in self.con_libro(|l| l.ventas_olvidar(ahora - OLVIDAR_S)).unwrap_or_default() {
            self.mercado_borrar_fotos(id);
        }
        self.mercado_recordar(ahora);
    }

    fn mercado_vencio(&mut self, v: &Venta, ahora: i64) {
        let (id, que) = (v.id, que_es(v));
        match v.estado {
            Estado::Reservada => {
                self.con_libro(|l| l.venta_soltar(id, "servidor", "venció la reserva", ahora + PUBLICADA_S, ahora));
                self.mercado_avisar(&v.comprador, &v.recibe, &format!("Venció tu reserva de {que}."));
            }
            Estado::Pagada => {
                self.con_libro(|l| l.venta_reclamo(id, "servidor", "el vendedor no contestó", ahora));
                self.mercado_avisar(&v.cuenta, &v.personaje, &format!("No confirmaste si te pagaron {que}: ahora lo decide el staff."));
                self.mercado_avisar_staff(v);
            }
            Estado::Venta => {
                self.con_libro(|l| l.venta_devolver(id, "servidor", "nadie la compró", ahora));
                let vuelve = if v.es_personaje() { "podés volver a jugar con él" } else { "vuelve a tu bóveda" };
                self.mercado_avisar(&v.cuenta, &v.personaje, &format!("Nadie compró {que} en 30 días: {vuelve}."));
            }
            _ => {}
        }
        self.mercado_log(&format!("venta {id}: venció ({})", v.estado.texto()));
    }

    /// No se puede borrar un personaje con ventas abiertas: es a donde vuelve el objeto. Ni uno comprado por el que
    /// hay un reclamo, porque quizás haya que devolverlo.
    pub(crate) fn mercado_tiene_abiertas(&mut self, cuenta: &str, personaje: &str) -> bool {
        self.con_libro(|l| Ok(l.venta_abierta_con(cuenta, personaje)? || l.personaje_en_reclamo(personaje)?)).unwrap_or(false)
    }

    pub(crate) fn mercado_historial(&mut self, cuenta: &str) -> Historial {
        let hace_un_anio = self.premium_ahora() - PERDIDO_S;
        let c = normalize_name(cuenta);
        self.con_libro(|l| l.historial_mercado(&c, hace_un_anio, hace_un_anio)).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sacar_y_poner() {
        let mut b = vec![(5, 10), (0, 0), (7, MAX_INVENTORY_OBJS - 1), (5, 3)];
        for mal in [
            Mover::Sacar { lugar: 1, objeto: 5, cantidad: 11 },
            Mover::Sacar { lugar: 1, objeto: 6, cantidad: 1 },
            Mover::Sacar { lugar: 1, objeto: 5, cantidad: 0 },
            Mover::Sacar { lugar: 1, objeto: 5, cantidad: -1 },
            Mover::Sacar { lugar: 0, objeto: 5, cantidad: 1 },
            Mover::Sacar { lugar: 2, objeto: 0, cantidad: 1 },
            Mover::Sacar { lugar: 5, objeto: 5, cantidad: 1 },
        ] {
            let antes = b.clone();
            assert!(aplicar(&mut b, mal).is_err(), "{mal:?}");
            assert_eq!(b, antes);
        }
        assert_eq!(aplicar(&mut b, Mover::Sacar { lugar: 4, objeto: 5, cantidad: 2 }), Ok(3));
        assert_eq!(aplicar(&mut b, Mover::Sacar { lugar: 1, objeto: 5, cantidad: 10 }), Ok(0));
        assert_eq!(b, [(0, 0), (0, 0), (7, MAX_INVENTORY_OBJS - 1), (5, 1)]);
        // Se junta con lo que hay; si no entra, a la primera vacía.
        assert_eq!(aplicar(&mut b, Mover::Poner { objeto: 5, cantidad: 4 }), Ok(3));
        assert_eq!(aplicar(&mut b, Mover::Poner { objeto: 7, cantidad: 1 }), Ok(2));
        assert_eq!(aplicar(&mut b, Mover::Poner { objeto: 7, cantidad: 1 }), Ok(0));
        assert_eq!(aplicar(&mut b, Mover::Poner { objeto: 8, cantidad: 1 }), Ok(1));
        assert_eq!(aplicar(&mut b, Mover::Poner { objeto: 9, cantidad: 1 }), Err(SIN_LUGAR.into()));
        assert_eq!(b, [(7, 1), (8, 1), (7, MAX_INVENTORY_OBJS), (5, 5)]);
    }

    #[test]
    fn marcas() {
        let mut h = String::new();
        for i in 1..=MAX_MARCAS + 5 {
            h = con_marca(&h, &format!("T{i}"));
        }
        assert_eq!(h.split(',').count(), MAX_MARCAS);
        assert!(tiene_marca(&h, "T45") && tiene_marca(&h, "T6") && !tiene_marca(&h, "T5") && !tiene_marca(&h, "T4") && !tiene_marca(&h, "E45"));
    }

    #[test]
    fn alias_y_nombres() {
        assert!(alias_valido("ana.paz.mp") && alias_valido("ANA-123"));
        assert!(!alias_valido("corto") && !alias_valido("con espacio") && !alias_valido("alias.demasiado.largo") && !alias_valido("ñandu.mp"));
        assert!(nombre_de_persona("Ana Núñez") && nombre_de_persona("Juan D'Angelo-Paz"));
        assert!(!nombre_de_persona("Ana") && !nombre_de_persona("....") && !nombre_de_persona("Ana <b>") && !nombre_de_persona("Ana\nPaz"));
    }
}

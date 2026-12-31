//! D-566: vender un personaje entero en el mercado de la web (`docs-migracion/PLAN-WEB.md` §4.3). Los pasos de
//! una venta son los de `mercado.rs`; acá está lo que cambia cuando no es un objeto.
//!
//! # Que no quede en el medio de dos dueños
//!
//! Mientras está en venta el personaje queda **congelado**: en su archivo dice `[MERCADO] Congelado=` y el número
//! de la venta, y con eso no entra al juego nadie, tampoco el que lo vende. Lo que se vio es lo que se recibe.
//!
//! Al aprobarse cambia de cuenta ([`World::mercado_cambia_de_dueno`]) con el personaje todavía congelado, y
//! recién al final se descongela. Son varios archivos y el servidor se puede apagar entre uno y otro, así que cada
//! paso se puede repetir: si se corta, [`World::mercado_revisar`] empieza de nuevo al arrancar. Primero entra en
//! la cuenta nueva y después sale de la vieja, para que nunca falte en las dos.

use crate::consts::MAX_INVENTORY_OBJS;
use crate::mercado::{asegurar, Corte, Publicacion, SEC};
use crate::premium::{CAMBIOS, DIA_S};
use crate::world::World;
use ao_creditos::mercado::{Estado, Publicar, Venta, PERSONAJE};
use ao_data::accounts::{add_user_in_account, num_pjs};
use ao_data::charfile::CharFile;
use ao_data::consts::{BOVEDA_SLOTS_TOTAL, LISTA_ATRIBUTOS, MAX_BANCOINVENTORY_SLOTS, SKILLS_NAMES, INVENTARIO_SLOTS_TOTAL};
use ao_data::tienda::Tipo;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use vb6compat::ini::ProfileFile;

const CONGELADO: &str = "Congelado";
const NO_ESTA: &str = "Ese personaje ya no está.";

fn congelado(f: &ProfileFile) -> Option<i64> {
    f.get(SEC, CONGELADO).trim().parse().ok().filter(|&id| id > 0)
}

impl World {
    /// La venta por la que está congelado.
    pub(crate) fn mercado_congelado(&self, personaje: &str) -> Option<i64> {
        congelado(&ProfileFile::load(&self.paths.charfile(personaje)))
    }

    /// ¿No puede entrar porque está en venta? Si la venta no existe o ya terminó (se volvió a un respaldo viejo),
    /// lo descongela.
    pub(crate) fn mercado_no_entra(&mut self, personaje: &str) -> bool {
        let Some(id) = self.mercado_congelado(personaje) else { return false };
        // Sin el libro no se sabe: mejor que no entre.
        let Some(v) = self.con_libro(|l| l.venta(id)) else { return true };
        if v.is_some_and(|v| v.es_personaje() && v.estado.abierta() && v.personaje.eq_ignore_ascii_case(personaje)) {
            return true;
        }
        tracing::error!("Mercado: {personaje} estaba congelado por la venta {id}, que no está abierta: se descongela");
        self.mercado_congelar(personaje, None).is_err()
    }

    fn mercado_congelar(&mut self, personaje: &str, id: Option<i64>) -> Result<(), String> {
        self.mercado_editar(personaje, |f| f.set(SEC, CONGELADO, id.map(|i| i.to_string()).as_deref()))
    }

    /// Cambia el archivo de un personaje que no está jugando.
    fn mercado_editar(&mut self, personaje: &str, cambio: impl FnOnce(&mut ProfileFile)) -> Result<(), String> {
        self.premium_copiar_pronto();
        let path = self.paths.charfile(personaje);
        if self.usuario_conectado(personaje) > 0 || !path.is_file() {
            return Err(NO_ESTA.into());
        }
        let mut f = ProfileFile::load(&path);
        cambio(&mut f);
        f.save(&path).map_err(|e| {
            tracing::error!("Mercado: no se pudo guardar {personaje}: {e}");
            "No se pudo guardar el personaje. Probá en un rato.".to_string()
        })?;
        asegurar(&path);
        Ok(())
    }

    // ------------------------------------------------------------------ vender

    /// Por qué no se puede vender ese personaje.
    pub(crate) fn mercado_no_vende_personaje(&mut self, cuenta: &str, personaje: &str) -> Option<String> {
        let path = self.paths.charfile(personaje);
        let Ok(c) = CharFile::load(&path) else { return Some("No se puede leer. Avisale al staff.".into()) };
        let f = ProfileFile::load(&path);
        let minimo = self.opts.mercado_nivel_personaje;
        if congelado(&f).is_some() {
            return Some("Está en venta.".into());
        }
        if self.usuario_conectado(personaje) > 0 {
            return Some("Está jugando. Salí del juego con él y probá de nuevo.".into());
        }
        if self.nombre_del_staff(personaje) || self.mercado_es_del_staff(personaje) {
            return Some("Es del staff.".into());
        }
        if c.elv < minimo {
            return Some(format!("Se puede vender desde el nivel {minimo}."));
        }
        // `CharFile` no lo lee: el juego lo mira en el archivo.
        if !matches!(f.get("FLAGS", "Ban").trim(), "" | "0") {
            return Some("Está baneado.".into());
        }
        if c.pena > 0 {
            return Some("Está preso.".into());
        }
        if c.guild_index > 0 {
            return Some("Está en un clan. Primero tiene que salir.".into());
        }
        if self.con_libro(|l| l.personaje_en_reclamo(personaje)).unwrap_or(false) {
            return Some("Hay un reclamo sin resolver por su venta.".into());
        }
        if self.mercado_tiene_abiertas(cuenta, personaje) {
            return Some("Tiene ventas o compras del mercado sin terminar.".into());
        }
        if self.subasta_participa(personaje) || self.casa_participa(personaje) {
            return Some("Tiene una subasta o una oferta sin terminar en el juego.".into());
        }
        if self.correo_leer(personaje).iter().any(|c| c.tiene_adjuntos()) {
            return Some("Tiene objetos u oro sin retirar en sus cartas.".into());
        }
        // Las pestañas de más son de la cuenta: con otro dueño, lo que hay ahí no se podría sacar.
        let boveda = Self::boveda_guardada(&f, BOVEDA_SLOTS_TOTAL as usize);
        if boveda[MAX_BANCOINVENTORY_SLOTS as usize..].iter().any(|c| c.0 > 0) {
            return Some("Tiene cosas en las pestañas compradas de la bóveda, que son de tu cuenta. Pasalas a la primera o dejáselas a otro personaje.".into());
        }
        // D-663: con el personaje se venderían por plata.
        let lleva = (1..=INVENTARIO_SLOTS_TOTAL).map(|s| c.obj(s).obj_index).chain(boveda.iter().map(|b| b.0));
        if let Some(o) = lleva.filter(|&oi| oi > 0).filter_map(|oi| self.obj(oi).ok()).find(|o| o.sin_mercado) {
            return Some(format!("Tiene {}, que no se vende por plata. Dejásela a otro personaje.", o.name));
        }
        let sin_aplicar = [&CAMBIOS[..], &[Tipo::Manual.texto()]].concat();
        let cambio = self.con_libro(|l| l.pendientes(&sin_aplicar)).unwrap_or_default();
        if cambio.iter().any(|c| c.personaje.eq_ignore_ascii_case(personaje)) {
            return Some("Tiene una compra de la Tienda Legión sin aplicar. Entrá con él al juego para que se termine.".into());
        }
        let vendido = self.con_libro(|l| l.personaje_vendido(personaje)).flatten()?;
        let falta = vendido + self.opts.mercado_reventa_dias * DIA_S - self.premium_ahora();
        (falta > 0).then(|| format!("Cambió de dueño hace poco. Se puede volver a vender en {}.", crate::mercado_web::en_cuanto(falta)))
    }

    pub(crate) fn mercado_publicar_personaje(&mut self, cuenta: &str, p: &Publicacion) -> Result<String, String> {
        if self.con_libro(|l| l.venta_del_pedido(cuenta, &p.pedido)).flatten().is_some() {
            return Ok("Ya estaba publicado.".into());
        }
        let (alias, titular) = self.mercado_se_publica(cuenta, p)?;
        if !self.opts.mercado_personajes {
            return Err("Por ahora no se venden personajes.".into());
        }
        let personaje = self.suyo(cuenta, &p.personaje)?;
        if let Some(m) = self.mercado_no_vende_personaje(cuenta, &personaje) {
            return Err(format!("{personaje} no se puede vender. {m}"));
        }
        let c = CharFile::load(&self.paths.charfile(&personaje)).map_err(|_| NO_ESTA)?;
        let clase = crate::battle::ranking::nombre_clase(c.clase.clamp(0, 255) as u8);
        let nueva = Publicar {
            cuenta,
            personaje: &personaje,
            objeto: PERSONAJE,
            cantidad: 1,
            nombre: &format!("{personaje} ({clase}, nivel {})", c.elv),
            precio: p.precio,
            alias: &alias,
            titular: &titular,
            comision: self.opts.mercado_comision_personaje,
            pedido: &p.pedido,
            tope: self.opts.mercado_por_cuenta,
        };
        let Some(id) = self.mercado_anotar(&nueva)? else { return Ok("Ya estaba publicado.".into()) };
        self.mercado_corta(Corte::Anotado)?;
        // Que no lo acepten en un clan mientras no puede entrar.
        if let Err(e) = self.clan_retirar_solicitud(&personaje) {
            tracing::warn!("Mercado: la solicitud de clan de {personaje}: {e}");
        }
        self.mercado_guardar_a_los_demas(&personaje);
        self.mercado_corta(Corte::SinGuardar)?;
        if let Err(m) = self.mercado_congelar(&personaje, Some(id)) {
            let ahora = self.premium_ahora();
            self.con_libro(|l| l.venta_anular(id, ahora));
            return Err(m);
        }
        self.mercado_corta(Corte::Guardado)?;
        let que = self.mercado_publicada(id)?;
        Ok(format!("Pusiste en venta a {que}. No se puede jugar con él hasta que lo retires."))
    }

    // ------------------------------------------------------------------ comprar

    /// Por qué no le entra otro personaje a la cuenta. `por_llegar`: cuenta también los que está comprando.
    pub(crate) fn mercado_sin_lugar(&mut self, cuenta: &str, por_llegar: bool) -> Option<String> {
        let tope = self.tope_personajes(cuenta);
        let tiene = num_pjs(&self.paths, cuenta);
        let vienen = if por_llegar { self.con_libro(|l| l.personajes_por_llegar(cuenta)).unwrap_or(0) as usize } else { 0 };
        if tope == 0 || tiene + vienen < tope {
            return None;
        }
        let mas = if vienen > 0 { format!(" y {vienen} por llegar") } else { String::new() };
        Some(format!("En la cuenta que lo recibe no entra otro personaje: tiene {tiene}{mas}, y el tope es {tope}. Se hace lugar borrando uno, o con un lugar más de la Tienda Legión."))
    }

    /// Termina lo que falta: que vuelva a su dueño o que pase al nuevo. Se puede repetir.
    pub(crate) fn mercado_entregar_personaje(&mut self, v: &Venta) -> Result<(), String> {
        let (id, pj) = (v.id, v.personaje.as_str());
        let cuenta = match v.estado {
            Estado::Aprobada => &v.comprador,
            Estado::Devolviendo | Estado::Deshaciendo => &v.cuenta,
            _ => return Err(crate::mercado::YA_NO.into()),
        };
        if !self.paths.charfile(pj).is_file() {
            tracing::error!("Mercado, venta {id}: no está el personaje {pj}");
            return Err(NO_ESTA.into());
        }
        // D-569: el que hay que devolver está en uso. Si ya no lo tiene el que lo compró, es que ya volvió.
        let deshacer = v.estado == Estado::Deshaciendo;
        if deshacer && self.mercado_congelado(pj) != Some(id) && self.personajes_de_cuenta(&v.comprador).iter().any(|p| p.eq_ignore_ascii_case(pj)) {
            self.mercado_corta(Corte::Anotado)?;
            self.mercado_sacar_del_juego(pj);
            self.mercado_congelar(pj, Some(id))?;
            self.mercado_corta(Corte::Congelado)?;
        }
        if self.mercado_congelado(pj) == Some(id) {
            self.mercado_corta(Corte::Anotado)?;
            match v.estado {
                Estado::Aprobada => self.mercado_cambia_de_dueno(v, &v.cuenta, &v.comprador)?,
                Estado::Deshaciendo => self.mercado_cambia_de_dueno(v, &v.comprador, &v.cuenta)?,
                _ => {}
            }
            self.mercado_corta(Corte::SinGuardar)?;
            self.mercado_congelar(pj, None)?;
            self.mercado_corta(Corte::Guardado)?;
        }
        if !self.personajes_de_cuenta(cuenta).iter().any(|p| p.eq_ignore_ascii_case(pj)) {
            tracing::error!("Mercado, venta {id}: {pj} no está en la cuenta {cuenta}");
            return Err(NO_ESTA.into());
        }
        let ahora = self.premium_ahora();
        self.mercado_cambio(|l| l.venta_entregada(id, ahora))?;
        self.mercado_log(&format!("venta {id}: {} es de la cuenta {cuenta}", v.nombre));
        if v.estado == Estado::Aprobada {
            self.mercado_avisar(&v.comprador, pj, &format!("Llegó tu compra: {} ya está en tu cuenta. Volvé a entrar para verlo.", v.nombre));
            self.mercado_avisar(&v.cuenta, pj, &format!("Se vendió {} a ${}.", v.nombre, crate::mercado_web::miles(v.precio)));
        } else if deshacer {
            self.mercado_avisar(&v.cuenta, pj, &format!("{pj} volvió a tu cuenta, y los créditos de la venta también."));
            self.mercado_avisar(&v.comprador, "", &format!("{pj} volvió a quien te lo había vendido."));
        }
        Ok(())
    }

    /// Lo pasa de una cuenta a la otra y borra lo que es del dueño anterior.
    fn mercado_cambia_de_dueno(&mut self, v: &Venta, de: &str, a: &str) -> Result<(), String> {
        let pj = v.personaje.as_str();
        let nueva = self.paths.account(a);
        if !nueva.is_file() {
            tracing::error!("Mercado, venta {}: no está la cuenta {a}", v.id);
            return Err("No está la cuenta que lo recibe.".into());
        }
        let ya = self.personajes_de_cuenta(a).iter().any(|p| p.eq_ignore_ascii_case(pj));
        if let Some(m) = (!ya).then(|| self.mercado_sin_lugar(a, false)).flatten() {
            return Err(m);
        }
        // Amigos, casamiento y cartas.
        self.vinculos_olvidar(pj, "cambió de dueño");
        if !self.guardar_amigos(pj, &[]) || !self.correo_olvidar(pj) {
            return Err("No se pudieron borrar sus amigos o sus cartas. Se vuelve a probar solo.".into());
        }
        // El mail y las direcciones del que lo vende, sus aspectos y la cara hecha con su foto.
        let cara = self.cara_del_archivo(pj);
        self.mercado_editar(pj, |f| {
            f.set("CONTACTO", "Email", None);
            for i in 1..=5 {
                f.set("INIT", &format!("LastIP{i}"), None);
            }
            f.set("ASPECTOS", "Puestos", None);
            f.set("ASPECTOS", "Colores", None);
            crate::caras::sin_cara(f);
        })?;
        self.borrar_dibujo(cara);
        if !ya {
            add_user_in_account(&self.paths, pj, a).map_err(|e| {
                tracing::error!("Mercado, venta {}: {pj} no entró en {a}: {e}", v.id);
                "No se pudo guardar la cuenta. Se vuelve a probar solo.".to_string()
            })?;
        }
        asegurar(&nueva);
        self.mercado_corta(Corte::EnLasDos)?;
        self.sacar_de_la_cuenta(de, pj).map_err(|e| {
            tracing::error!("Mercado, venta {}: {pj} no salió de {de}: {e}", v.id);
            "No se pudo guardar la cuenta. Se vuelve a probar solo.".to_string()
        })?;
        asegurar(&self.paths.account(de));
        Ok(())
    }

    // ------------------------------------------------------------------ lo que se ve

    /// Lo que se ve de un personaje en venta: sin la cara propia ni los aspectos, que no van con él.
    pub(crate) fn web_en_vidriera(&mut self, personaje: &str) -> Option<Value> {
        let mut r = self.web_personaje("", personaje)?;
        r["dibujo"]["cara"] = json!("");
        if let Some(o) = r.as_object_mut() {
            for k in ["lugar", "conectado", "clan", "en_venta"] {
                o.remove(k);
            }
        }
        Some(r)
    }

    /// Todo lo que tiene. Con los números de los objetos, para los íconos.
    fn web_ficha(&mut self, personaje: &str) -> Option<(Value, BTreeSet<i16>)> {
        let mut r = self.web_en_vidriera(personaje)?;
        let path = self.paths.charfile(personaje);
        let c = CharFile::load(&path).ok()?;
        let f = ProfileFile::load(&path);
        let mut objetos = BTreeSet::new();
        let mut cosa = |w: &World, objeto: i16, cantidad: i16, puesto: bool| {
            (objeto > 0 && (1..=MAX_INVENTORY_OBJS).contains(&cantidad)).then(|| {
                objetos.insert(objeto);
                let nombre = w.obj(objeto).map(|o| o.name.trim().to_string()).unwrap_or_default();
                json!({"objeto": objeto, "cantidad": cantidad, "nombre": nombre, "puesto": puesto})
            })
        };
        let inventario: Vec<Value> = c.objs.iter().chain(&c.objs_nuevos).filter_map(|o| cosa(self, o.obj_index, o.amount, o.equipped != 0)).collect();
        let boveda: Vec<Value> = c.banco_objs.iter().filter_map(|o| cosa(self, o.obj_index, o.amount, false)).collect();
        let hechizos: Vec<String> = c.hechizos.iter().filter(|&&h| h > 0).filter_map(|&h| self.data.spells.get(h as i32).ok()).map(|h| h.nombre.trim().to_string()).collect();
        let habilidades: Vec<Value> = SKILLS_NAMES.iter().zip(c.skills).filter(|x| x.1 > 0).map(|(n, v)| json!([n, v])).collect();
        let atributos: Vec<Value> = LISTA_ATRIBUTOS.iter().zip(c.atributos).map(|(n, v)| json!([n, v])).collect();
        let m = crate::familiares::Familiar::leer(&f);
        let mascota = (m.tipo > 0).then(|| json!({"nombre": m.nombre, "criatura": self.base_familiar(m.tipo).nombre, "nivel": m.nivel}));
        for (k, v) in [
            ("inventario", json!(inventario)),
            ("boveda", json!(boveda)),
            ("hechizos", json!(hechizos)),
            ("habilidades", json!(habilidades)),
            ("puntos", json!(c.skill_pts)),
            ("atributos", json!(atributos)),
            ("mascota", json!(mascota)),
            ("mato", json!(c.usuarios_matados)),
            ("criaturas", json!(c.npcs_muertos)),
            ("penas", json!(f.get("PENAS", "Cant").trim().parse::<i64>().unwrap_or(0))),
        ] {
            r[k] = v;
        }
        Some((r, objetos))
    }

    /// La ficha de uno propio, para ver cómo se va a mostrar, o la de una venta. En venta la ve cualquiera;
    /// reservada, los dos y el staff.
    pub(crate) fn web_mercado_personaje(&mut self, cuenta: &str, id: i64, propio: &str) -> Value {
        let pj = if id > 0 {
            let v = self.con_libro(|l| l.venta(id)).flatten().filter(|v| v.es_personaje() && self.mercado_congelado(&v.personaje) == Some(v.id));
            v.filter(|v| v.estado == Estado::Venta || v.cuenta == cuenta || v.comprador == cuenta || self.mercado_aprueba(cuenta)).map(|v| v.personaje)
        } else {
            self.personajes_de_cuenta(cuenta).into_iter().find(|p| p.eq_ignore_ascii_case(propio.trim()))
        };
        match pj.and_then(|p| self.web_ficha(&p)) {
            Some((ficha, objetos)) => json!({"ok": true, "ficha": ficha, "objetos": objetos}),
            None => crate::cuenta_web::error(NO_ESTA),
        }
    }

    /// Los de la cuenta, con el motivo por el que no se puede vender cada uno.
    pub(crate) fn web_mercado_mios(&mut self, cuenta: &str) -> Value {
        let mut mios = Vec::new();
        for p in self.personajes_de_cuenta(cuenta) {
            if let Some(mut v) = self.web_en_vidriera(&p) {
                v["no"] = json!(self.mercado_no_vende_personaje(cuenta, &p));
                mios.push(v);
            }
        }
        json!({"ok": true, "mios": mios})
    }
}

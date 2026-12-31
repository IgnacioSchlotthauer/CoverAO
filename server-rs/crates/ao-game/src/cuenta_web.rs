//! D-564: la cuenta en la web. El programa `ao-web`, que da la cara a internet, le hace pedidos al servidor
//! por un socket local (`ao-server/src/web.rs`) y acá se contestan. `ao-web` no abre personajes ni cuentas ni
//! sabe quién es cada uno: la sesión, los intentos y los códigos son de este lado, con las mismas reglas que
//! para entrar al juego.
//!
//! - Se entra con la contraseña y, desde un navegador que la cuenta no conoce, con el código por mail (D-561).
//! - Cambiar la contraseña o el mail pide **siempre** un código, aunque la cuenta tenga el código apagado
//!   porque la prestan. Sin un mail confirmado o sin el servicio de mails, no se puede.
//! - La sesión es un número al azar que sólo tiene el navegador. Acá queda su huella, en memoria: vence a la
//!   media hora sin uso, a las 12 horas, y al reiniciar el servidor.
//!
//! Un pedido es una acción y sus datos; la respuesta siempre trae `ok` y, si no salió, `error`. Con `afuera`
//! hay que volver a entrar. `sesion` y `equipo` son para las cookies.

use crate::codigos::{ahora_s, equipos, mail_valido, marca_valida, olvidar_equipos, tapado, Para, Prueba, Vigente};
use crate::cuentas_cliente::clave_valida;
use crate::tcp::MSG_CUENTA_DE_EJEMPLO;
use crate::world::World;
use ao_data::accounts::{normalize_name, valid_name};
use ao_data::charfile::CharFile;
use ao_data::consts::race;
use ao_data::tienda::Tipo;
use ao_protocol::sellado::{a_hex, azar, huella};
use ao_protocol::tienda::Aspecto;
use serde_json::{json, Value};
use std::collections::HashMap;
use vb6compat::ini::ProfileFile;

/// Sección del `.cnt` (la misma de `claves.rs`).
const SEC: &str = "SEGURIDAD";
const SIN_USO_MS: i32 = 30 * 60 * 1000;
const EN_TOTAL_MS: i32 = 12 * 60 * 60 * 1000;
/// Una a la que le falta el código.
const SIN_CODIGO_MS: i32 = 15 * 60 * 1000;
const MAX_SESIONES: usize = 5_000;
const MAX_POR_CUENTA: usize = 5;
/// Entradas que se guardan para la solapa Actividad.
const MAX_ENTRADAS: usize = 15;
const MAX_MOVIMIENTOS: usize = 20;

const MAL: &str = "La cuenta o la contraseña no son correctas.";
const OCUPADO: &str = "El servidor está ocupado. Probá de nuevo en unos segundos.";
const SIN_MAILS: &str = "Ahora no se pueden mandar mails. Probá en un rato.";

/// Lo que manda `ao-web`.
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PedidoWeb {
    pub ip: String,
    pub accion: String,
    /// Las cookies: la sesión y la marca del navegador.
    #[serde(default)]
    pub sesion: String,
    #[serde(default)]
    pub equipo: String,
    #[serde(default)]
    pub datos: Value,
}

impl PedidoWeb {
    pub(crate) fn texto(&self, k: &str) -> &str {
        self.datos.get(k).and_then(Value::as_str).unwrap_or("")
    }

    pub(crate) fn numero(&self, k: &str) -> i64 {
        self.datos.get(k).and_then(Value::as_i64).unwrap_or(0)
    }

    pub(crate) fn si(&self, k: &str) -> bool {
        self.datos.get(k).and_then(Value::as_bool).unwrap_or(false)
    }
}

struct Sesion {
    cuenta: String,
    /// Falta el código para entrar.
    adentro: bool,
    /// En esta sesión se escribió un código: quien la usa tiene el mail.
    probado: bool,
    desde: i32,
    visto: i32,
    /// Lo que espera un código.
    pedido: Option<(Para, Option<Vigente>)>,
}

/// Lo que sigue cuando el hilo termina con la contraseña.
enum Espera {
    Entrar { ip: String, cuenta: String, dada: String, equipo: String },
    Clave { ip: String, sesion: String },
}

/// Estado en memoria del mundo.
#[derive(Default)]
pub struct CuentaWeb {
    /// Por la huella del número que tiene el navegador.
    sesiones: HashMap<String, Sesion>,
    esperando: HashMap<u64, Espera>,
    salida: Vec<(u64, Value)>,
}

pub(crate) fn error(m: &str) -> Value {
    json!({"ok": false, "error": m})
}

pub(crate) fn bien(m: &str) -> Value {
    json!({"ok": true, "mensaje": m})
}

fn afuera() -> Value {
    json!({"ok": false, "afuera": true, "error": "Pasó mucho tiempo. Volvé a entrar."})
}

/// Un número al azar que nadie puede adivinar.
fn al_azar<const N: usize>() -> Result<String, String> {
    azar::<N>().map(|b| a_hex(&b)).map_err(|e| {
        tracing::error!("Sin números al azar para la web: {e}");
        OCUPADO.to_string()
    })
}

/// "203.0.x.x": alcanza para que el dueño se reconozca, sin mostrarle la dirección a quien le prestó la cuenta.
fn ip_tapada(ip: &str) -> String {
    let (sep, resto) = if ip.contains(':') { (":", ":x") } else { (".", ".x.x") };
    format!("{}{resto}", ip.split(sep).take(2).collect::<Vec<_>>().join(sep))
}

impl World {
    /// Atiende un pedido de la web. La respuesta sale por [`Self::web_respuestas`], a veces más tarde.
    pub fn web_pedido(&mut self, id: u64, p: PedidoWeb) {
        if self.en_battle() {
            return self.web_contestar(id, error(OCUPADO));
        }
        if p.accion == "entrar" {
            return self.web_entrar(id, p);
        }
        let k = huella(p.sesion.as_bytes());
        let ahora = self.tactual();
        let vive = |s: &Sesion| {
            let tope = if s.adentro { EN_TOTAL_MS } else { SIN_CODIGO_MS };
            (0..SIN_USO_MS).contains(&ahora.wrapping_sub(s.visto)) && (0..tope).contains(&ahora.wrapping_sub(s.desde))
        };
        self.web.sesiones.retain(|_, s| vive(s));
        let Some(s) = self.web.sesiones.get_mut(&k).filter(|_| !p.sesion.is_empty()) else {
            return self.web_contestar(id, afuera());
        };
        s.visto = ahora;
        let (cuenta, adentro) = (s.cuenta.clone(), s.adentro);
        if !self.paths.account(&cuenta).is_file() {
            self.web.sesiones.remove(&k);
            return self.web_contestar(id, afuera());
        }
        let r = match p.accion.as_str() {
            "salir" => {
                self.web.sesiones.remove(&k);
                bien("")
            }
            "codigo" => self.web_codigo(&k, &cuenta, adentro, &p),
            "reenviar" => self.web_mandar(&p.ip, &k, &cuenta),
            "resumen" if adentro => self.web_resumen(&k, &cuenta, &p.ip),
            // Recién entró a escribir el código y recargó la página.
            "resumen" => self.web_falta_codigo(&k, &cuenta),
            _ if !adentro => afuera(),
            "cancelar" => {
                self.web_esperar(&k, None);
                bien("")
            }
            "clave" => return self.web_clave(id, k, &cuenta, &p),
            "mail" => self.web_mail(&k, &cuenta, &p),
            "codigomail" => self.web_codigomail(&k, &cuenta, &p),
            "olvidar" => self.web_olvidar(&cuenta, &p),
            "cerrar_todo" => self.web_cerrar_todo(&k, &cuenta, &p.ip),
            a if a.starts_with("mercado") => self.web_mercado(&k, &cuenta, &p),
            _ => error("No existe."),
        };
        self.web_contestar(id, r);
    }

    pub fn web_respuestas(&mut self) -> Vec<(u64, Value)> {
        std::mem::take(&mut self.web.salida)
    }

    /// Cambió la contraseña por otro lado: hay que volver a entrar.
    pub(crate) fn web_cerrar_sesiones(&mut self, cuenta: &str) {
        self.web.sesiones.retain(|_, s| s.cuenta != cuenta);
    }

    fn web_contestar(&mut self, id: u64, r: Value) {
        self.web.salida.push((id, r));
    }

    /// Lo que la sesión espera confirmar con un código.
    fn web_esperar(&mut self, k: &str, pedido: Option<(Para, Option<Vigente>)>) {
        if let Some(s) = self.web.sesiones.get_mut(k) {
            s.pedido = pedido;
        }
    }

    // ------------------------------------------------------------------ entrar

    fn web_entrar(&mut self, id: u64, p: PedidoWeb) {
        let cuenta = normalize_name(p.texto("cuenta"));
        if let Some(m) = self.espera_para_entrar(&p.ip, &cuenta) {
            return self.web_contestar(id, error(&m));
        }
        let path = self.paths.account(&cuenta);
        if !valid_name(&cuenta) || !path.is_file() {
            // Cuenta como intento de esa dirección; de la cuenta no hay dónde anotarlo.
            self.web_fallo_sin_cuenta(&p.ip);
            return self.web_contestar(id, error(MAL));
        }
        let guardada = ProfileFile::load(&path).get(&cuenta, "Password");
        let dada = p.texto("clave").to_string();
        self.web.esperando.insert(id, Espera::Entrar { ip: p.ip, cuenta, dada: dada.clone(), equipo: p.equipo });
        if !self.clave_para_la_web(id, guardada, dada, None) {
            self.web.esperando.remove(&id);
            self.web_contestar(id, error(OCUPADO));
        }
    }

    /// Terminó [`Self::clave_para_la_web`].
    pub(crate) fn web_clave_lista(&mut self, id: u64, ok: bool, nueva: Option<Result<String, String>>) {
        let r = match self.web.esperando.remove(&id) {
            None => return,
            Some(Espera::Entrar { ip, cuenta, dada, equipo }) => self.web_entro(&ip, &cuenta, &dada, &equipo, ok),
            Some(Espera::Clave { ip, sesion }) => {
                let Some(cuenta) = self.web.sesiones.get(&sesion).map(|s| s.cuenta.clone()) else {
                    return self.web_contestar(id, afuera());
                };
                match nueva {
                    _ if !ok => {
                        self.fallo_al_entrar(&ip, &cuenta);
                        error("La contraseña actual no es correcta.")
                    }
                    Some(Ok(h)) => {
                        self.web_esperar(&sesion, Some((Para::Clave(h), None)));
                        self.web_mandar(&ip, &sesion, &cuenta)
                    }
                    _ => error(OCUPADO),
                }
            }
        };
        self.web_contestar(id, r);
    }

    fn web_entro(&mut self, ip: &str, cuenta: &str, dada: &str, equipo: &str, ok: bool) -> Value {
        if !ok {
            self.fallo_al_entrar(ip, cuenta);
            return error(MAL);
        }
        if self.clave_de_ejemplo(cuenta, dada) {
            return error(MSG_CUENTA_DE_EJEMPLO);
        }
        let c = self.mail_de(cuenta);
        let conocido = marca_valida(equipo) && self.equipo_conocido(cuenta, equipo);
        let falta = self.hay_correo() && c.confirmado && c.activo && !conocido;
        let token = match self.web_sesion_nueva(cuenta, !falta, false) {
            Ok(t) => t,
            Err(m) => return error(&m),
        };
        let mut r = if falta {
            self.web_mandar(ip, &huella(token.as_bytes()), cuenta)
        } else {
            self.web_adentro(ip, cuenta)
        };
        r["sesion"] = json!(token);
        r
    }

    fn web_adentro(&mut self, ip: &str, cuenta: &str) -> Value {
        let aviso = self.entrada_correcta(ip, cuenta);
        self.anotar_entrada(cuenta, ip, 'W');
        json!({"ok": true, "adentro": true, "mensaje": aviso.unwrap_or_default()})
    }

    fn web_sesion_nueva(&mut self, cuenta: &str, adentro: bool, probado: bool) -> Result<String, String> {
        let token = al_azar::<32>()?;
        let ahora = self.tactual();
        let v = &mut self.web.sesiones;
        // Con el lugar justo se va la que hace más que no se usa: la de la misma cuenta o, si no, cualquiera.
        let mias: Vec<_> = v.iter().filter(|(_, s)| s.cuenta == cuenta).map(|(k, s)| (ahora.wrapping_sub(s.visto), k.clone())).collect();
        let sobra = if mias.len() >= MAX_POR_CUENTA {
            mias.into_iter().max()
        } else if v.len() >= MAX_SESIONES {
            v.iter().map(|(k, s)| (ahora.wrapping_sub(s.visto), k.clone())).max()
        } else {
            None
        };
        if let Some((_, k)) = sobra {
            v.remove(&k);
        }
        let pedido = (!adentro).then_some((Para::Entrar, None));
        v.insert(huella(token.as_bytes()), Sesion { cuenta: cuenta.into(), adentro, probado, desde: ahora, visto: ahora, pedido });
        Ok(token)
    }

    // ------------------------------------------------------------------ códigos

    /// Manda el código de lo que la sesión está esperando.
    fn web_mandar(&mut self, ip: &str, k: &str, cuenta: &str) -> Value {
        let Some((para, vigente)) = self.web.sesiones.get(k).and_then(|s| s.pedido.clone()) else {
            return error("No hay nada que confirmar.");
        };
        let mail = match &para {
            Para::Confirmar(m) => m.clone(),
            _ => self.mail_de(cuenta).mail,
        };
        let ahora = self.tactual();
        let r = if para == Para::Entrar {
            self.mandar_para_entrar(ip, cuenta, &mail)
        } else if let Some(v) = vigente.as_ref().filter(|v| v.es_reciente(ahora)) {
            v.sirve_todavia()
        } else {
            self.mandar_codigo(ip, cuenta, &para, &mail).map(|v| self.web_esperar(k, Some((para.clone(), Some(v)))))
        };
        let mut v = self.web_falta_codigo(k, cuenta);
        if let Err(m) = r {
            v["error"] = json!(m);
        }
        v
    }

    fn web_falta_codigo(&self, k: &str, cuenta: &str) -> Value {
        let Some((para, _)) = self.web.sesiones.get(k).and_then(|s| s.pedido.as_ref()) else {
            return afuera();
        };
        let a = match para {
            // El nuevo lo escribió recién: se muestra entero para que vea si le erró.
            Para::Confirmar(m) => m.clone(),
            _ => tapado(&self.mail_de(cuenta).mail),
        };
        json!({"ok": true, "codigo": {"para": para.numero(), "correo": a}})
    }

    fn web_codigo(&mut self, k: &str, cuenta: &str, adentro: bool, p: &PedidoWeb) -> Value {
        let ahora = self.tactual();
        let dado = p.texto("codigo");
        if !adentro {
            return match self.probar_para_entrar(&p.ip, cuenta, dado) {
                Prueba::Bien => {
                    // Con otro número: el de antes sólo servía para escribir el código.
                    self.web.sesiones.remove(k);
                    let (token, equipo) = match (self.web_sesion_nueva(cuenta, true, true), al_azar::<16>()) {
                        (Ok(t), Ok(e)) => (t, e),
                        (Err(m), _) | (_, Err(m)) => return error(&m),
                    };
                    let recordar = p.si("recordar");
                    let mut r = self.web_adentro(&p.ip, cuenta);
                    if recordar {
                        self.recordar_equipo(cuenta, &equipo, true);
                        r["equipo"] = json!(equipo);
                    }
                    r["sesion"] = json!(token);
                    r
                }
                mal => error(&self.codigo_mal(&p.ip, cuenta, true, mal)),
            };
        }
        let Some((para, vigente)) = self.web.sesiones.get_mut(k).and_then(|s| s.pedido.as_mut()) else {
            return error("No hay nada que confirmar.");
        };
        let para = para.clone();
        match Self::probar(vigente.as_mut(), dado, ahora) {
            Prueba::Bien => {}
            mal => return error(&self.codigo_mal(&p.ip, cuenta, false, mal)),
        }
        self.web_esperar(k, None);
        if let Some(s) = self.web.sesiones.get_mut(k) {
            s.probado = true;
        }
        if let Para::Cambiar(nuevo) = para {
            // Ya dijo que sí el de siempre: falta que el nuevo exista.
            self.web_esperar(k, Some((Para::Confirmar(nuevo), None)));
            return self.web_mandar(&p.ip, k, cuenta);
        }
        let (de_clave, de_mail) = (matches!(para, Para::Clave(_)), matches!(para, Para::Confirmar(_)));
        let conocido = marca_valida(&p.equipo) && self.equipo_conocido(cuenta, &p.equipo);
        match self.aplicar_codigo(&p.ip, cuenta, para) {
            Ok(m) => {
                if de_clave {
                    // Afuera todos menos éste.
                    self.web.sesiones.retain(|x, s| x == k || s.cuenta != cuenta);
                    if conocido {
                        self.recordar_equipo(cuenta, &p.equipo, true);
                    }
                }
                let mut r = bien(m);
                // Como en el juego: el navegador con que lo confirmó queda recordado.
                if de_mail && !conocido {
                    if let Ok(e) = al_azar::<16>() {
                        self.recordar_equipo(cuenta, &e, true);
                        r["equipo"] = json!(e);
                    }
                }
                r
            }
            Err(m) => error(m),
        }
    }

    // ------------------------------------------------------------------ seguridad

    /// Con contraseña, mail confirmado y el servicio andando. `Err`: qué le falta.
    pub(crate) fn web_puede_confirmar(&self, cuenta: &str) -> Result<(), &'static str> {
        if !self.mail_de(cuenta).confirmado {
            return Err("Primero confirmá tu mail: ahí te llega el código para hacer este cambio.");
        }
        if !self.hay_correo() {
            return Err(SIN_MAILS);
        }
        Ok(())
    }

    /// Si en esta sesión todavía no se escribió un código, lo manda y devuelve lo que hay que contestar.
    pub(crate) fn web_probar_mail(&mut self, k: &str, cuenta: &str, ip: &str, para: Para) -> Option<Value> {
        if self.web.sesiones.get(k).is_some_and(|s| s.probado) {
            return None;
        }
        if let Err(m) = self.web_puede_confirmar(cuenta) {
            return Some(error(m));
        }
        self.web_esperar(k, Some((para, None)));
        Some(self.web_mandar(ip, k, cuenta))
    }

    fn web_clave(&mut self, id: u64, k: String, cuenta: &str, p: &PedidoWeb) {
        let nueva = p.texto("nueva");
        let no = if let Err(m) = self.web_puede_confirmar(cuenta) {
            Some(m.to_string())
        } else if !clave_valida(nueva) || nueva.chars().count() < 5 || normalize_name(nueva) == cuenta {
            Some("La contraseña nueva tiene que tener entre 5 y 30 letras o números, sin espacios en las puntas, y no puede ser igual al nombre de la cuenta.".into())
        } else {
            self.espera_para_entrar(&p.ip, cuenta)
        };
        if let Some(m) = no {
            return self.web_contestar(id, error(&m));
        }
        let guardada = ProfileFile::load(&self.paths.account(cuenta)).get(cuenta, "Password");
        self.web.esperando.insert(id, Espera::Clave { ip: p.ip.clone(), sesion: k });
        if !self.clave_para_la_web(id, guardada, p.texto("actual").into(), Some(nueva.into())) {
            self.web.esperando.remove(&id);
            self.web_contestar(id, error(OCUPADO));
        }
    }

    fn web_mail(&mut self, k: &str, cuenta: &str, p: &PedidoWeb) -> Value {
        let c = self.mail_de(cuenta);
        let dado = p.texto("mail").trim();
        // Sin escribir nada: confirmar el que ya está.
        let nuevo = if dado.is_empty() { c.mail.clone() } else { dado.to_string() };
        if !mail_valido(&nuevo) {
            return error("Ese mail no es válido. Revisá que esté bien escrito.");
        }
        if c.confirmado && c.mail.eq_ignore_ascii_case(&nuevo) {
            return error("Ese ya es el mail de tu cuenta.");
        }
        if !self.hay_correo() {
            return error(SIN_MAILS);
        }
        let para = if c.confirmado { Para::Cambiar(nuevo) } else { Para::Confirmar(nuevo) };
        self.web_esperar(k, Some((para, None)));
        self.web_mandar(&p.ip, k, cuenta)
    }

    fn web_codigomail(&mut self, k: &str, cuenta: &str, p: &PedidoWeb) -> Value {
        if let Err(m) = self.web_puede_confirmar(cuenta) {
            return error(m);
        }
        if !p.si("activo") {
            self.web_esperar(k, Some((Para::Apagar, None)));
            return self.web_mandar(&p.ip, k, cuenta);
        }
        if !self.guardar_seguridad(cuenta, |f| f.set(SEC, "Codigo", Some("1"))) {
            return error("No se pudo guardar. Probá en un rato.");
        }
        self.anotar_codigo(&p.ip, cuenta, "código por mail prendido");
        bien("El código por mail quedó prendido.")
    }

    /// Olvida una computadora (`cual`) o todas.
    fn web_olvidar(&mut self, cuenta: &str, p: &PedidoWeb) -> Value {
        let cual = p.texto("cual").to_string();
        let ok = self.guardar_seguridad(cuenta, |f| {
            if cual.is_empty() {
                return olvidar_equipos(f);
            }
            let v: Vec<String> = equipos(f).into_iter().filter(|(h, _)| !h.starts_with(&cual)).map(|(h, t)| format!("{h}:{t}")).collect();
            f.set(SEC, "Equipos", Some(&v.join(",")));
        });
        if !ok {
            return error("No se pudo guardar. Probá en un rato.");
        }
        bien(if p.texto("cual").is_empty() { "Listo: todas van a tener que escribir el código de nuevo." } else { "Listo: esa computadora va a tener que escribir el código de nuevo." })
    }

    /// "No fui yo": saca a todos, de la web y del juego, y olvida las computadoras.
    fn web_cerrar_todo(&mut self, k: &str, cuenta: &str, ip: &str) -> Value {
        self.web.sesiones.retain(|x, s| x == k || s.cuenta != cuenta);
        self.guardar_seguridad(cuenta, olvidar_equipos);
        for ui in 1..=self.last_user {
            let u = &self.users[ui as usize];
            if !u.conn_id_valida {
                continue;
            }
            if u.flags.user_logged && normalize_name(&u.account) == cuenta {
                // Como si se le cortara internet: en zona insegura el personaje queda unos segundos.
                self.close_socket_sl(ui);
                self.users[ui as usize].conn_id = -1;
                self.cerrar_usuario(ui);
            } else if !u.flags.user_logged && u.cuenta_autenticada.as_deref() == Some(cuenta) {
                self.close_socket(ui, true);
            }
        }
        self.anotar_codigo(ip, cuenta, "cerró todo desde la web");
        bien("Listo: se cerró en todos lados. Ahora cambiá la contraseña.")
    }

    // ------------------------------------------------------------------ actividad

    /// `[SEGURIDAD] Entradas=`: las últimas, de la más nueva a la más vieja (`cuándo|dónde|ip`). `J`: el juego;
    /// `W`: la web.
    pub(crate) fn anotar_entrada(&self, cuenta: &str, ip: &str, donde: char) {
        if self.en_battle() {
            return;
        }
        self.guardar_seguridad(cuenta, |f| {
            let mut v = vec![format!("{}|{donde}|{ip}", ahora_s())];
            v.extend(f.get(SEC, "Entradas").split(',').filter(|x| !x.is_empty()).take(MAX_ENTRADAS - 1).map(String::from));
            f.set(SEC, "Entradas", Some(&v.join(",")));
        });
    }

    fn web_actividad(&self, f: &ProfileFile, ip: &str) -> Vec<Value> {
        f.get(SEC, "Entradas")
            .split(',')
            .filter_map(|x| {
                let mut p = x.splitn(3, '|');
                let (t, donde, de) = (p.next()?.parse::<i64>().ok()?, p.next()?, p.next()?);
                Some(json!({"fecha": self.premium_fecha(t), "web": donde == "W", "ip": ip_tapada(de), "esta": de == ip}))
            })
            .collect()
    }

    // ------------------------------------------------------------------ resumen

    fn web_resumen(&mut self, k: &str, cuenta: &str, ip: &str) -> Value {
        let f = ProfileFile::load(&self.paths.account(cuenta));
        let c = self.mail_de(cuenta);
        let personajes: Vec<Value> = self.personajes_de_cuenta(cuenta).iter().filter_map(|p| self.web_personaje(cuenta, p)).collect();
        let lugares = self.tope_personajes(cuenta);
        let equipos: Vec<Value> =
            equipos(&f).iter().map(|(h, hasta)| json!({"cual": &h[..h.len().min(16)], "hasta": self.premium_fecha(*hasta as i64)})).collect();
        let espera = self.web.sesiones.get(k).and_then(|s| s.pedido.as_ref()).is_some();
        json!({
            "ok": true,
            "adentro": true,
            "cuenta": cuenta,
            "correo": {
                "mail": if mail_valido(&c.mail) { tapado(&c.mail) } else { String::new() },
                "confirmado": c.confirmado,
                "activo": c.activo,
                "disponible": self.hay_correo(),
            },
            "codigo": if espera { self.web_falta_codigo(k, cuenta)["codigo"].clone() } else { Value::Null },
            "creditos": self.web_creditos(cuenta),
            "personajes": personajes,
            "lugares": lugares,
            "actividad": self.web_actividad(&f, ip),
            "equipos": equipos,
            "freno_dias": if self.mercado_abierto() { self.opts.mercado_freno_dias } else { 0 },
            "sesiones": self.web.sesiones.values().filter(|s| s.adentro && s.cuenta == cuenta).count(),
        })
    }

    /// Saldo, compras y movimientos. `null`: la tienda está apagada.
    fn web_creditos(&mut self, cuenta: &str) -> Value {
        let (Some(s), Some(m), Some(c)) = (
            self.con_libro(|l| l.saldo(cuenta)),
            self.con_libro(|l| l.movimientos(cuenta, MAX_MOVIMIENTOS)),
            self.con_libro(|l| l.compras(cuenta)),
        ) else {
            return Value::Null;
        };
        // Quién los dio es cosa del staff.
        let movimientos: Vec<Value> =
            m.iter().map(|x| json!({"fecha": self.premium_fecha(x.cuando), "creditos": x.monto.total(), "detalle": x.detalle})).collect();
        let compras: Vec<Value> = c
            .iter()
            .take(MAX_MOVIMIENTOS)
            .map(|x| json!({"fecha": self.premium_fecha(x.cuando), "nombre": x.nombre, "personaje": x.personaje, "precio": x.precio, "devuelta": x.devuelta}))
            .collect();
        json!({"comprados": s.comprados, "regalo": s.regalo, "movimientos": movimientos, "compras": compras})
    }

    /// Lo que muestra la web de un personaje: como quedó guardado y, si está jugando, por dónde va. `None`: no se
    /// puede leer.
    pub(crate) fn web_personaje(&mut self, cuenta: &str, nombre: &str) -> Option<Value> {
        let path = self.paths.charfile(nombre);
        let mut c = CharFile::load(&path).inspect_err(|e| tracing::debug!("Web: {nombre}: {e}")).ok()?;
        let f = ProfileFile::load(&path);
        let ui = self.usuario_conectado(nombre);
        if ui > 0 {
            let u = &self.users[ui as usize];
            c.pos = u.pos;
            (c.body, c.head, c.arma, c.escudo, c.casco) = (u.ch.body, u.ch.head, u.ch.weapon_anim, u.ch.shield_anim, u.ch.casco_anim);
            (c.elv, c.exp, c.elu) = (u.stats.elv, u.stats.exp, u.stats.elu);
            (c.gld, c.banco, c.max_hp, c.max_man) = (u.stats.gld, u.stats.banco, u.stats.max_hp, u.stats.max_man);
        } else if c.muerto == 0 && c.navegando == 0 && c.montando == 0 {
            // D-610: el dibujo de un objeto pudo cambiar desde que se guardó. Al entrar pasa lo mismo.
            let anim = |slot: u8, n: fn(&ao_data::objs::ObjData) -> i16| self.obj(puesto(&c, slot)?).ok().map(n).filter(|&n| n > 0);
            let (ropa, arma) = (anim(c.armour_eqp_slot, |o| o.ropaje), anim(c.weapon_eqp_slot, |o| o.weapon_anim));
            (c.body, c.arma) = (ropa.unwrap_or(c.body), arma.unwrap_or(c.arma));
        }
        c.body = self.cuerpo_a_pie(&c);
        let a = self.web_aspecto(cuenta, &c, &f);
        let o = |real: i16, visto: i16| if visto != 0 { visto } else { real };
        let equipo: Vec<Value> = [
            ("Arma", c.weapon_eqp_slot),
            ("Armadura", c.armour_eqp_slot),
            ("Casco", c.casco_eqp_slot),
            ("Escudo", c.escudo_eqp_slot),
            ("Anillo", c.anillo_eqp_slot),
        ]
        .iter()
        .filter_map(|&(que, slot)| Some(json!({"que": que, "nombre": self.obj(puesto(&c, slot)?).ok()?.name})))
        .collect();
        let lugar = self.map_info(c.pos.map).map(|m| m.name.trim().to_string()).unwrap_or_default();
        Some(json!({
            "nombre": nombre,
            "nivel": c.elv,
            "clase": crate::battle::ranking::nombre_clase(c.clase.clamp(0, 255) as u8),
            "raza": crate::battle::ranking::nombre_raza(c.raza.clamp(0, 255) as u8),
            "mujer": c.genero == 2,
            "avance": if c.elu > 0 { (c.exp / f64::from(c.elu) * 100.0).clamp(0.0, 100.0) as i32 } else { 0 },
            "faccion": self.user_type_color_acc(nombre).unwrap_or(1),
            "clan": self.guild_name(c.guild_index),
            "vida": c.max_hp,
            "mana": c.max_man,
            "oro": c.gld,
            "banco": c.banco,
            "lugar": lugar,
            "conectado": ui > 0,
            "muerto": c.muerto != 0,
            "en_venta": self.mercado_congelado(nombre).is_some(),
            "equipo": equipo,
            "dibujo": {
                "cuerpo": o(c.body, a.cuerpo),
                "cabeza": c.head,
                "casco": o(c.casco, a.casco),
                "arma": o(c.arma, a.arma),
                "escudo": o(c.escudo, a.escudo),
                "cara": a_hex(&self.cara_guardada(&f)),
            },
        }))
    }

    /// D-642: el cuerpo guardado de `c` o, si quedó montado, su ropa: el dibujo de la montura ya no trae al jinete, y ni la
    /// lista de personajes ni la web saben sentarlo.
    pub(crate) fn cuerpo_a_pie(&self, c: &CharFile) -> i16 {
        if !ao_protocol::cuerpos::es_montura(c.body) {
            return c.body;
        }
        let ropa = puesto(c, c.armour_eqp_slot).and_then(|oi| self.obj(oi).ok()).map_or(0, |o| o.ropaje);
        if ropa > 0 { ropa } else { crate::inv::cuerpo_desnudo(c.genero, c.raza) }
    }

    /// Como [`World::aspecto_de`], para uno que no está jugando.
    fn web_aspecto(&mut self, cuenta: &str, c: &CharFile, f: &ProfileFile) -> Aspecto {
        let puestos: Vec<i16> = f.get("ASPECTOS", "Puestos").split(',').filter_map(|x| x.trim().parse().ok()).collect();
        let mut a = Aspecto::default();
        if puestos.is_empty() {
            return a;
        }
        let (tiene, colores) = (self.aspectos_de_cuenta(cuenta), crate::premium::leer_colores(f));
        let baja = c.raza == race::ENANO as i32 || c.raza == race::GNOMO as i32;
        for p in puestos.iter().filter(|p| tiene.contains(p)).filter_map(|&p| self.data.tienda.producto(p)) {
            let se_ve = |slot: u8, f: &dyn Fn(i16, &ao_data::objs::ObjData) -> bool| puesto(c, slot).is_some_and(|oi| self.obj(oi).is_ok_and(|o| f(oi, o)));
            let color = |n: i16| ao_protocol::tienda::tinte::con(n, colores.get(&p.id).copied().unwrap_or(0));
            let propio = !p.objetos.is_empty(); // El de esa pieza le gana al de todas las de su clase.
            match p.tipo {
                Tipo::Armadura if (a.cuerpo == 0 || propio) && se_ve(c.armour_eqp_slot, &|oi, o| o.ropaje == c.body && p.tapa(oi, o)) => a.cuerpo = color(p.cuerpo[baja as usize]),
                Tipo::Montura if se_ve(c.montura_slot, &|_, o| o.ropaje == c.body) => a.cuerpo = color(p.cuerpo[baja as usize]),
                Tipo::Arma if (a.arma == 0 || propio) && se_ve(c.weapon_eqp_slot, &|oi, o| o.weapon_anim == c.arma && p.tapa(oi, o)) => a.arma = color(p.arma),
                Tipo::Escudo if (a.escudo == 0 || propio) && se_ve(c.escudo_eqp_slot, &|oi, o| o.shield_anim == c.escudo && p.tapa(oi, o)) => a.escudo = color(p.escudo),
                Tipo::Casco if (a.casco == 0 || propio) && se_ve(c.casco_eqp_slot, &|oi, o| o.casco_anim == c.casco && p.tapa(oi, o)) => a.casco = color(p.casco),
                _ => {}
            }
        }
        a
    }
}

/// El objeto de una ranura del charfile (`*EqpSlot`; 0: nada).
fn puesto(c: &CharFile, slot: u8) -> Option<i16> {
    let i = (slot as usize).checked_sub(1)?;
    let o = c.objs.get(i).or_else(|| c.objs_nuevos.get(i - c.objs.len()))?;
    (o.obj_index > 0).then_some(o.obj_index)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_direccion_se_muestra_a_medias() {
        assert_eq!(ip_tapada("203.0.113.7"), "203.0.x.x");
        assert_eq!(ip_tapada("2800:810:4a5:1::"), "2800:810:x");
    }
}

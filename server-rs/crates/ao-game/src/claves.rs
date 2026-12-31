//! Entrar a la cuenta: contraseñas con hash (D-547) y límite de intentos (D-548).
//!
//! Comprobar un hash tarda unos 16 ms a propósito. En el servidor de verdad lo hace un hilo aparte
//! ([`World::claves_en_hilo`]) para no frenar el mundo: la conexión queda esperando y sus paquetes
//! siguientes se atienden cuando llega el resultado. Sin el hilo (pruebas) se comprueba en el lugar.

use crate::tcp::MSG_CUENTA_DE_EJEMPLO;
use crate::world::World;
use ao_data::accounts::valid_name;
use ao_data::claves::{es_hash, generar, generar_respuesta, verificar};
use std::collections::HashMap;
use std::path::Path;
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use std::sync::Mutex;
use vb6compat::ini::ProfileFile;
use vb6compat::{VbError, VbResult};

/// Contraseñas esperando turno en el hilo; con más, se le pide al jugador que vuelva a probar.
const MAX_COLA: usize = 256;
/// Cuándo empieza a convertir las cuentas viejas de las que nadie entró: si una versión nueva sale
/// mal y se vuelve a la anterior enseguida, las cuentas siguen como estaban.
const CONVERTIR_TRAS_SEG: u32 = 600;

/// Una espera más larga no frena más a quien prueba contraseñas y castiga al que se equivocó.
const ESPERA_MAXIMA_MS: i32 = 15 * 60 * 1000;
const ESPERA_INICIAL_MS: i32 = 15 * 1000;
/// Sin fallos nuevos durante este tiempo, se empieza de cero.
const OLVIDO_MS: i32 = 60 * 60 * 1000;
/// Fallos seguidos antes de la primera espera: la misma cuenta desde la misma IP, una IP con
/// cualquier cuenta, y una cuenta desde cualquier IP.
const LIBRES_CUENTA_IP: u32 = 5;
const LIBRES_IP: u32 = 10;
const LIBRES_CUENTA: u32 = 30;
/// Fallos desde otra IP que ameritan avisarle al dueño.
const FALLOS_PARA_AVISAR: u32 = 3;

/// Sección del `.cnt` con lo que no existe en el VB6 (que la ignora).
const SEC: &str = "SEGURIDAD";

enum Trabajo {
    Verificar { conn: i32, ui: i16, cuenta: String, guardada: String, dada: String },
    Convertir { cuenta: String, clave: String, respuesta: String },
    /// De la web (`cuenta_web.rs`): además arma el hash de `nueva`, si hay.
    Web { pedido: u64, guardada: String, dada: String, nueva: Option<String> },
}

enum Resultado {
    Verificada { conn: i32, ui: i16, cuenta: String, dada: String, ok: bool },
    Convertida { cuenta: String, vieja: [String; 2], nueva: Result<[String; 2], String> },
    Web { pedido: u64, ok: bool, nueva: Option<Result<String, String>> },
}

fn hacer(t: Trabajo) -> Resultado {
    match t {
        Trabajo::Verificar { conn, ui, cuenta, guardada, dada } => {
            let ok = verificar(&guardada, &dada);
            Resultado::Verificada { conn, ui, cuenta, dada, ok }
        }
        Trabajo::Convertir { cuenta, clave, respuesta } => {
            let una = |s: &str, f: fn(&str) -> Result<String, String>| if es_hash(s) { Ok(s.to_string()) } else { f(s) };
            let nueva = una(&clave, generar).and_then(|c| Ok([c, una(&respuesta, generar_respuesta)?]));
            Resultado::Convertida { cuenta, vieja: [clave, respuesta], nueva }
        }
        Trabajo::Web { pedido, guardada, dada, nueva } => {
            let ok = verificar(&guardada, &dada);
            Resultado::Web { pedido, ok, nueva: nueva.filter(|_| ok).map(|n| generar(&n)) }
        }
    }
}

struct Hilo {
    tx: SyncSender<Trabajo>,
    rx: Mutex<Receiver<Resultado>>,
}

/// Estado en memoria del mundo.
#[derive(Default)]
pub struct Claves {
    hilo: Option<Hilo>,
    en_cola: usize,
    /// Fallos por clave (ver [`World::espera_para_entrar`]): cuántos y cuándo fue el último.
    fallos: HashMap<String, (u32, i32)>,
    segundos: u32,
    /// Los hashes que se calcularon en el hilo del juego, por cuenta: cuántos y desde cuándo ([`World::hash_muy_seguido`]).
    hashes: HashMap<String, (u32, i32)>,
    /// Cuentas que falta convertir; `None` hasta que se arma la lista.
    por_convertir: Option<Vec<String>>,
}

/// Lo que hay que esperar después de `n` fallos seguidos con `libres` permitidos.
fn espera_ms(n: u32, libres: u32) -> i32 {
    if n < libres {
        return 0;
    }
    ESPERA_INICIAL_MS.saturating_mul(1 << (n - libres).min(10)).min(ESPERA_MAXIMA_MS)
}

/// "40 segundos", "3 minutos".
fn en_palabras(ms: i32) -> String {
    let s = (ms + 999) / 1000;
    match s {
        1 => "1 segundo".into(),
        2..=90 => format!("{s} segundos"),
        _ => format!("{} minutos", (s + 59) / 60),
    }
}

/// Guarda el `.cnt` sin dejarlo a medias si se corta la luz.
pub(crate) fn guardar_cuenta(path: &Path, f: &ProfileFile) -> std::io::Result<()> {
    let tmp = path.with_extension("cnt.tmp");
    f.save(&tmp)?;
    if let Ok(m) = std::fs::metadata(path) {
        let _ = std::fs::set_permissions(&tmp, m.permissions());
    }
    std::fs::rename(&tmp, path)
}

impl World {
    /// Arranca el hilo que comprueba las contraseñas.
    pub fn claves_en_hilo(&mut self) {
        let (tx, trabajos) = sync_channel::<Trabajo>(MAX_COLA + 8);
        let (listo, rx) = sync_channel::<Resultado>(MAX_COLA + 8);
        let r = std::thread::Builder::new().name("claves".into()).spawn(move || {
            while let Ok(t) = trabajos.recv() {
                if listo.send(hacer(t)).is_err() {
                    return;
                }
            }
        });
        match r {
            Ok(_) => self.claves.hilo = Some(Hilo { tx, rx: Mutex::new(rx) }),
            Err(e) => tracing::error!("Sin hilo para las contraseñas, se comprueban en el del juego: {e}"),
        }
    }

    /// Lo que se guarda de una contraseña o respuesta nueva, según `[compat] claves_con_hash`.
    pub(crate) fn clave_para_guardar(&self, clave: &str) -> Result<String, String> {
        if self.opts.claves_con_hash { generar(clave) } else { Ok(clave.to_string()) }
    }

    pub(crate) fn respuesta_para_guardar(&self, respuesta: &str) -> Result<String, String> {
        if self.opts.claves_con_hash { generar_respuesta(respuesta) } else { Ok(respuesta.to_string()) }
    }

    /// Final de `ConectarCuenta`, con la cuenta (ya normalizada) encontrada: comprueba la
    /// contraseña, ahora o en el hilo, y sigue en [`Self::terminar_entrada`].
    pub(crate) fn comprobar_entrada(&mut self, ui: i16, cuenta: String, guardada: String, dada: &str) -> VbResult<()> {
        let ip = self.users[ui as usize].ip.clone();
        if let Some(m) = self.espera_para_entrar(&ip, &cuenta) {
            self.fail_login(ui, &m);
            return Ok(());
        }
        if es_hash(&guardada) && self.claves.hilo.is_some() {
            let conn = self.users[ui as usize].conn_id;
            let t = Trabajo::Verificar { conn, ui, cuenta, guardada, dada: dada.into() };
            if self.claves.en_cola < MAX_COLA && self.encolar(t) {
                self.users[ui as usize].esperando_clave = true;
            } else {
                self.fail_login(ui, "El servidor está ocupado. Probá de nuevo en unos segundos.");
            }
            return Ok(());
        }
        let ok = verificar(&guardada, dada);
        self.terminar_entrada(ui, cuenta, dada, ok)
    }

    /// Comprueba una contraseña para la web y sigue en [`Self::web_clave_lista`]. `false`: no hay lugar.
    pub(crate) fn clave_para_la_web(&mut self, pedido: u64, guardada: String, dada: String, nueva: Option<String>) -> bool {
        let t = Trabajo::Web { pedido, guardada, dada, nueva };
        if self.claves.hilo.is_some() {
            return self.claves.en_cola < MAX_COLA && self.encolar(t);
        }
        let r = hacer(t);
        self.resultado_de_clave(r);
        true
    }

    fn encolar(&mut self, t: Trabajo) -> bool {
        let ok = self.claves.hilo.as_ref().is_some_and(|h| h.tx.try_send(t).is_ok());
        if ok {
            self.claves.en_cola += 1;
        }
        ok
    }

    /// Atiende lo que terminó el hilo (en cada `GameTimer`).
    pub fn claves_juego(&mut self) {
        while self.claves.en_cola > 0 {
            let r = match &self.claves.hilo {
                Some(h) => h.rx.lock().ok().and_then(|rx| rx.try_recv().ok()),
                None => None,
            };
            let Some(r) = r else { return };
            self.claves.en_cola -= 1;
            self.resultado_de_clave(r);
        }
    }

    fn resultado_de_clave(&mut self, r: Resultado) {
        match r {
            Resultado::Verificada { conn, ui, cuenta, dada, ok } => {
                let u = &mut self.users[ui as usize];
                if u.conn_id != conn || !u.esperando_clave {
                    return; // Se desconectó mientras tanto.
                }
                u.esperando_clave = false;
                if let Err(e) = self.terminar_entrada(ui, cuenta, &dada, ok) {
                    tracing::error!("Error al entrar a la cuenta: {e} UserIndex: {ui}");
                    self.close_socket(ui, true);
                    return;
                }
                if self.users[ui as usize].conn_id == conn {
                    self.flush_buffer(ui);
                    // Lo que llegó mientras esperaba.
                    self.handle_incoming_data(ui);
                }
            }
            Resultado::Convertida { cuenta, vieja, nueva } => match nueva {
                Ok(n) => self.guardar_convertida(&cuenta, &vieja, &n),
                Err(e) => tracing::error!("No se pudo convertir la cuenta {cuenta}: {e}"),
            },
            Resultado::Web { pedido, ok, nueva } => self.web_clave_lista(pedido, ok, nueva),
        }
    }

    fn terminar_entrada(&mut self, ui: i16, cuenta: String, dada: &str, ok: bool) -> VbResult<()> {
        if !ok {
            let ip = self.users[ui as usize].ip.clone();
            self.fallo_al_entrar(&ip, &cuenta);
            self.fail_login(ui, "Contraseña incorrecta.");
            return Ok(());
        }
        if self.clave_de_ejemplo(&cuenta, dada) {
            self.fail_login(ui, MSG_CUENTA_DE_EJEMPLO);
            return Ok(());
        }
        if self.pide_codigo(ui, &cuenta) {
            return Ok(()); // D-561: sigue cuando escriba el código que le llega por mail.
        }
        self.completar_entrada(ui, cuenta)
    }

    /// Contraseña bien y, si hacía falta, también el código: entra.
    pub(crate) fn completar_entrada(&mut self, ui: i16, cuenta: String) -> VbResult<()> {
        let ip = self.users[ui as usize].ip.clone();
        // El `.exe` viejo muestra los carteles por encima del panel: a ese sólo le queda el log.
        let aviso = self.entrada_correcta(&ip, &cuenta).filter(|_| self.users[ui as usize].cliente_nuevo);
        self.anotar_entrada(&cuenta, &ip, 'J');
        if self.en_battle() {
            self.battle_preparar_cuenta(&cuenta).map_err(|_| VbError::FileNotFound)?;
        } else {
            self.convertir_cuenta(&cuenta);
        }
        self.mostrar_cuenta(ui, cuenta.clone())?;
        if let Some(m) = aviso {
            self.write_show_message_box(ui, &m);
            self.flush_buffer(ui);
        }
        self.ofrecer_confirmar(ui, &cuenta);
        Ok(())
    }

    // ------------------------------------------------------------------ límite de intentos (D-548)

    /// Si desde `ip` hay que esperar para probar otra vez con `cuenta`, qué decirle. `None`: ya puede.
    ///
    /// Se cuentan tres cosas: la cuenta desde esta IP, esta IP con cualquier cuenta, y la cuenta
    /// desde cualquier IP. La última no frena a la IP desde la que el dueño entró la última vez: si
    /// no, cualquiera podría dejarlo afuera equivocándose a propósito.
    pub(crate) fn espera_para_entrar(&mut self, ip: &str, cuenta: &str) -> Option<String> {
        if !self.opts.limite_intentos_entrada {
            return None;
        }
        let mut ms = self
            .espera_de(&format!("C {cuenta} {ip}"), LIBRES_CUENTA_IP)
            .max(self.espera_de(&format!("I {ip}"), LIBRES_IP));
        let k = format!("T {cuenta}");
        let total = self.espera_de(&k, LIBRES_CUENTA);
        if total > 0 && self.ultima_ip(cuenta) != ip {
            ms = ms.max(total);
        }
        (ms > 0).then(|| format!("Demasiados intentos fallidos. Esperá {} y probá de nuevo.", en_palabras(ms)))
    }

    /// D-645: ¿`cuenta` ya pidió tres comprobaciones en los últimos diez segundos? Si no, anota ésta. Las que se hacen en el hilo del juego
    /// (borrar un personaje, cambiar la contraseña) paran a todos lo que tardan.
    pub(crate) fn hash_muy_seguido(&mut self, cuenta: &str) -> bool {
        let ahora = self.tactual();
        self.claves.hashes.retain(|_, (_, t)| (0..10_000).contains(&ahora.wrapping_sub(*t)));
        let e = self.claves.hashes.entry(cuenta.to_uppercase()).or_insert((0, ahora));
        e.0 += 1;
        e.0 > 3
    }

    /// Probó con una cuenta que no existe: sólo hay a quién frenar.
    pub(crate) fn web_fallo_sin_cuenta(&mut self, ip: &str) {
        let ahora = self.tactual();
        let e = self.claves.fallos.entry(format!("I {ip}")).or_insert((0, ahora));
        *e = (e.0.saturating_add(1), ahora);
    }

    fn espera_de(&mut self, k: &str, libres: u32) -> i32 {
        let ahora = self.tactual();
        let Some(&(n, t)) = self.claves.fallos.get(k) else { return 0 };
        let pasaron = ahora.wrapping_sub(t);
        if !(0..OLVIDO_MS).contains(&pasaron) {
            self.claves.fallos.remove(k);
            return 0;
        }
        (espera_ms(n, libres) - pasaron).max(0)
    }

    pub(crate) fn fallo_al_entrar(&mut self, ip: &str, cuenta: &str) {
        if self.opts.limite_intentos_entrada {
            let ahora = self.tactual();
            if self.claves.fallos.len() > 20_000 {
                self.claves.fallos.retain(|_, (_, t)| (0..OLVIDO_MS).contains(&ahora.wrapping_sub(*t)));
            }
            for k in [format!("C {cuenta} {ip}"), format!("I {ip}"), format!("T {cuenta}")] {
                let e = self.claves.fallos.entry(k).or_insert((0, ahora));
                *e = (e.0.saturating_add(1), ahora);
            }
        }
        self.append_log("EntradasFallidas.log", &[format!("{} cuenta {cuenta} desde {ip}", self.fecha_hora())]);
        // En el battle la cuenta es del mundo y sólo se lee.
        if self.en_battle() || !self.opts.limite_intentos_entrada {
            return;
        }
        let path = self.paths.account(cuenta);
        let mut f = ProfileFile::load(&path);
        if f.get(SEC, "UltimaIP") == ip {
            return; // Se equivocó el dueño.
        }
        let n: u32 = f.get(SEC, "Fallos").trim().parse().unwrap_or(0);
        f.set(SEC, "Fallos", Some(&n.saturating_add(1).to_string()));
        f.set(SEC, "UltimoFallo", Some(&self.fecha_hora()));
        if let Err(e) = guardar_cuenta(&path, &f) {
            tracing::error!("No se pudo guardar la cuenta {}: {e}", path.display());
        }
    }

    fn ultima_ip(&self, cuenta: &str) -> String {
        let p = match &self.battle {
            Some(b) => b.mundo.account(cuenta),
            None => self.paths.account(cuenta),
        };
        ProfileFile::load(&p).get(SEC, "UltimaIP")
    }

    /// Entró bien: se olvidan sus fallos y se arma el aviso si otro anduvo probando.
    pub(crate) fn entrada_correcta(&mut self, ip: &str, cuenta: &str) -> Option<String> {
        if !self.opts.limite_intentos_entrada {
            return None;
        }
        self.claves.fallos.remove(&format!("C {cuenta} {ip}"));
        self.claves.fallos.remove(&format!("T {cuenta}"));
        if self.en_battle() {
            return None;
        }
        let path = self.paths.account(cuenta);
        let mut f = ProfileFile::load(&path);
        let n: u32 = f.get(SEC, "Fallos").trim().parse().unwrap_or(0);
        if n == 0 && f.get(SEC, "UltimaIP") == ip {
            return None;
        }
        let ultimo = f.get(SEC, "UltimoFallo");
        f.set(SEC, "UltimaIP", Some(ip));
        f.set(SEC, "Fallos", Some("0"));
        if let Err(e) = guardar_cuenta(&path, &f) {
            tracing::error!("No se pudo guardar la cuenta {}: {e}", path.display());
        }
        (n >= FALLOS_PARA_AVISAR).then(|| {
            format!(
                "Desde la última vez que entraste hubo {n} intentos fallidos de entrar a tu cuenta desde otra conexión (el último, {ultimo}). Si no fuiste vos, cambiá la contraseña en Opciones, Cuenta."
            )
        })
    }

    // ------------------------------------------------------------------ cuentas viejas

    /// Pasa a hash la contraseña y la respuesta de `cuenta` si todavía están como las dejó el VB6.
    fn convertir_cuenta(&mut self, cuenta: &str) {
        if !self.opts.claves_con_hash {
            return;
        }
        let f = ProfileFile::load(&self.paths.account(cuenta));
        let (clave, respuesta) = (f.get(cuenta, "Password"), f.get(cuenta, "Respuesta"));
        let vieja = |s: &str| !s.is_empty() && !es_hash(s);
        if !vieja(&clave) && !vieja(&respuesta) {
            return;
        }
        let t = Trabajo::Convertir { cuenta: cuenta.into(), clave, respuesta };
        if self.claves.hilo.is_some() {
            self.encolar(t); // Con la cola llena, queda para la próxima.
        } else {
            let r = hacer(t);
            self.resultado_de_clave(r);
        }
    }

    fn guardar_convertida(&mut self, cuenta: &str, vieja: &[String; 2], nueva: &[String; 2]) {
        let path = self.paths.account(cuenta);
        let mut f = ProfileFile::load(&path);
        // La cambió (o la borró) mientras tanto: no se pisa.
        if f.get(cuenta, "Password") != vieja[0] || f.get(cuenta, "Respuesta") != vieja[1] {
            return;
        }
        f.set(cuenta, "Password", Some(&nueva[0]));
        f.set(cuenta, "Respuesta", Some(&nueva[1]));
        if let Err(e) = guardar_cuenta(&path, &f) {
            tracing::error!("No se pudo guardar la cuenta {}: {e}", path.display());
        }
    }

    /// Una vez por segundo: de a una, convierte las cuentas de los que no volvieron a entrar.
    pub fn claves_segundo(&mut self) {
        if !self.opts.claves_con_hash || self.en_battle() {
            return;
        }
        let c = &mut self.claves;
        c.segundos = c.segundos.saturating_add(1);
        if c.segundos < CONVERTIR_TRAS_SEG || c.en_cola > 0 {
            return;
        }
        if self.claves.por_convertir.is_none() {
            let mut v: Vec<String> = std::fs::read_dir(self.paths.save("Cuentas"))
                .map(|d| {
                    d.flatten()
                        .map(|e| e.path())
                        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("cnt")))
                        .filter_map(|p| Some(p.file_stem()?.to_str()?.to_string()))
                        .filter(|n| valid_name(n))
                        .collect()
                })
                .unwrap_or_default();
            v.sort_unstable_by(|a, b| b.cmp(a));
            self.claves.por_convertir = Some(v);
        }
        if let Some(cuenta) = self.claves.por_convertir.as_mut().and_then(Vec::pop) {
            self.convertir_cuenta(&cuenta);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_espera_crece_y_tiene_tope() {
        let v: Vec<i32> = (0..14).map(|n| espera_ms(n, 5) / 1000).collect();
        assert_eq!(v, [0, 0, 0, 0, 0, 15, 30, 60, 120, 240, 480, 900, 900, 900]);
        assert_eq!(espera_ms(u32::MAX, 5), ESPERA_MAXIMA_MS);
        assert_eq!((en_palabras(1), en_palabras(15_000), en_palabras(120_000)), ("1 segundo".into(), "15 segundos".into(), "2 minutos".into()));
    }
}

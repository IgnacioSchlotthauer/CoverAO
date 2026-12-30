//! D-561: código por mail al entrar a la cuenta.
//!
//! Después de la contraseña, quien entra desde una computadora que la cuenta no conoce tiene que escribir el
//! código de seis números que le llega por mail. Viene prendido para todas las cuentas y cada jugador lo puede
//! apagar en Opciones, Cuenta (por ejemplo, para prestarla).
//!
//! - Sólo se le pide a quien **confirmó** su mail: el que está cargado en una cuenta vieja puede estar mal
//!   escrito y la dejaría cerrada para siempre. Hasta que lo confirme, se le ofrece en cada entrada.
//! - Los mails los manda un servicio aparte (`server-rs/correo/servicio.py`), que lee `Correos/*.mail`. Mientras
//!   puede mandarlos toca `Correos/servicio`; sin eso no se pide el código a nadie.
//! - Apagarlo o cambiar el mail pide un código que llega al mail de siempre: con la cuenta prestada no alcanza.
//! - El `.exe` viejo no tiene dónde escribirlo: se entra con la contraseña, un espacio y el código.
//! - En el Battlemap no se pide: la cuenta es del mundo y allá sólo se lee.
//!
//! Comandos del cliente nuevo, en un sobre cifrado: `EQUIPO marca`, `CODIGO ENVIAR`, `CODIGO CANCELAR`,
//! `CODIGO 123456 marca [1]`, `MAILCUENTA [ACTUAL|mail]` y `CODIGOMAIL SI|NO`.

use crate::world::World;
use ao_protocol::extra::{paso_codigo, VERSION_CODIGO_CUENTA};
use ao_protocol::PaqueteExtra;
use std::collections::HashMap;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use vb6compat::ini::ProfileFile;
use vb6compat::VbResult;

/// Sección del `.cnt` (la misma de `claves.rs`).
const SEC: &str = "SEGURIDAD";
/// Sin noticias del servicio por más de esto, no está.
const LATIDO: Duration = Duration::from_secs(90);
const VALE_MS: i32 = 10 * 60 * 1000;
const INTENTOS: u8 = 5;
/// Entre un mail y otro para lo mismo.
const REENVIAR_MS: i32 = 45 * 1000;
const HORA_MS: i32 = 60 * 60 * 1000;
/// Mails por hora: a una cuenta, a una dirección, pedidos desde una IP y en total.
const POR_CUENTA: u32 = 6;
const POR_MAIL: u32 = 6;
const POR_IP: u32 = 12;
const EN_TOTAL: u32 = 200;
/// Avisos (no códigos) por hora: a una cuenta y en total.
const AVISOS_POR_CUENTA: u32 = 12;
const AVISOS_EN_TOTAL: u32 = 60;
/// Computadoras que recuerda una cuenta y por cuánto tiempo.
const MAX_EQUIPOS: usize = 8;
const DIAS_RECORDADO: u64 = 60;
const HORA_S: u64 = 3600;
/// Tiempo para escribir el código sin que se corte la conexión, en ticks de `GameTimer`.
pub(crate) const ESPERA_TICKS: i32 = 15_000;

/// Para qué es el código que se espera en una conexión.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Para {
    Entrar,
    /// Confirmar un mail (el cargado o uno nuevo): le llega a ese.
    Confirmar(String),
    /// Cambiar el mail por este otro: primero le llega al de siempre.
    Cambiar(String),
    Apagar,
    /// Cambiar la contraseña desde la web: lo que se va a guardar.
    Clave(String),
    /// Vender o comprar desde la web (una vez por sesión).
    Mercado,
}

impl Para {
    pub(crate) fn numero(&self) -> u8 {
        match self {
            Para::Entrar => 0,
            Para::Confirmar(_) => 1,
            Para::Cambiar(_) => 2,
            Para::Apagar => 3,
            Para::Clave(_) => 4,
            Para::Mercado => 5,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vigente {
    codigo: String,
    desde: i32,
    quedan: u8,
}

impl Vigente {
    /// Recién mandado: pedirlo de nuevo no manda otro mail.
    /// Con los intentos gastados hay que esperar para pedir otro: decirlo, en vez de "te lo mandamos".
    pub(crate) fn sirve_todavia(&self) -> Result<(), String> {
        if self.quedan > 0 { Ok(()) } else { Err("Gastaste los intentos de ese código. Esperá un minuto y pedí otro.".into()) }
    }

    pub(crate) fn es_reciente(&self, ahora: i32) -> bool {
        ahora.wrapping_sub(self.desde) < REENVIAR_MS
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pedido {
    pub cuenta: String,
    pub para: Para,
    /// El que se mandó. El de entrar está en [`Codigos::entrar`]: vale aunque se corte la conexión.
    vigente: Option<Vigente>,
}

/// Estado en memoria del mundo.
#[derive(Default)]
pub struct Codigos {
    /// Por "cuenta ip".
    entrar: HashMap<String, Vigente>,
    /// Mails de la última hora: desde cuándo se cuentan y cuántos.
    envios: HashMap<String, (i32, u32)>,
    numero: u32,
}

/// Lo que dice el `.cnt`.
pub(crate) struct MailCuenta {
    pub mail: String,
    pub confirmado: bool,
    pub activo: bool,
}

pub(crate) enum Prueba {
    Bien,
    Mal(u8),
    Vencido,
}

/// Una dirección que se puede poner en un mail sin sorpresas.
pub fn mail_valido(m: &str) -> bool {
    let Some((usuario, dominio)) = m.split_once('@') else { return false };
    let letra = |c: char| c.is_ascii_alphanumeric();
    m.len() <= 100
        && !usuario.is_empty()
        && !usuario.starts_with('.')
        && !usuario.ends_with('.')
        && usuario.chars().all(|c| letra(c) || "._%+-".contains(c))
        && dominio.contains('.')
        && dominio.split('.').all(|p| !p.is_empty() && !p.starts_with('-') && !p.ends_with('-') && p.chars().all(|c| letra(c) || c == '-'))
        && dominio.rsplit('.').next().is_some_and(|t| t.len() >= 2 && t.chars().all(|c| c.is_ascii_alphabetic()))
}

/// "j***@g***.com": para que el dueño lo reconozca sin mostrárselo a otro.
pub fn tapado(m: &str) -> String {
    let Some((usuario, dominio)) = m.split_once('@') else { return String::new() };
    let uno = |s: &str| s.chars().next().map(String::from).unwrap_or_default();
    let fin = dominio.split_once('.').map(|(_, f)| f).unwrap_or("");
    format!("{}***@{}***.{fin}", uno(usuario), uno(dominio))
}

/// La marca que inventa cada cliente para que se lo reconozca: 32 dígitos hexadecimales. Así nadie puede
/// mandar la de un `.exe` viejo, que se recuerda por su IP.
pub(crate) fn marca_valida(m: &str) -> bool {
    m.len() == 32 && m.bytes().all(|b| b.is_ascii_hexdigit())
}

/// "miclave 123456" → la contraseña y el código (`.exe` viejo).
fn separar(dada: &str) -> Option<(&str, &str)> {
    let (clave, codigo) = dada.trim_end().rsplit_once(' ')?;
    (!clave.is_empty() && codigo.len() == 6 && codigo.bytes().all(|b| b.is_ascii_digit())).then_some((clave, codigo))
}

pub(crate) fn ahora_s() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Las computadoras de `Equipos=`: huella de la marca y hasta cuándo valen.
pub(crate) fn equipos(f: &ProfileFile) -> Vec<(String, u64)> {
    let ahora = ahora_s();
    f.get(SEC, "Equipos")
        .split(',')
        .filter_map(|x| {
            let (h, hasta) = x.trim().split_once(':')?;
            let hasta = hasta.parse().ok()?;
            (hasta > ahora).then(|| (h.to_string(), hasta))
        })
        .collect()
}

pub fn es_comando(cmd: &str) -> bool {
    matches!(cmd, "EQUIPO" | "CODIGO" | "MAILCUENTA" | "CODIGOMAIL")
}

/// Se olvidan todas las computadoras: al cambiar la contraseña hay que volver a escribir el código.
pub(crate) fn olvidar_equipos(f: &mut ProfileFile) {
    if !f.get(SEC, "Equipos").is_empty() {
        f.set(SEC, "Equipos", Some(""));
    }
}

/// Lo que lleva el `.cnt` cuando cambia la contraseña: hay que volver a escribir el código en todos lados, y desde
/// cuándo es para el freno del mercado (D-569).
pub(crate) fn clave_cambiada(f: &mut ProfileFile) {
    olvidar_equipos(f);
    f.set(SEC, "ClaveDesde", Some(&ahora_s().to_string()));
}

impl World {
    /// ¿Está el servicio que manda los mails?
    pub(crate) fn hay_correo(&self) -> bool {
        self.opts.codigo_por_mail && !self.en_battle() && {
            let p = self.paths.save("Correos/servicio");
            std::fs::metadata(p).and_then(|m| m.modified()).is_ok_and(|t| t > SystemTime::now() || t.elapsed().is_ok_and(|e| e < LATIDO))
        }
    }

    pub(crate) fn mail_de(&self, cuenta: &str) -> MailCuenta {
        let f = ProfileFile::load(&self.paths.account(cuenta));
        let mail = f.get(cuenta, "Mail").trim().to_string();
        MailCuenta {
            confirmado: mail_valido(&mail) && f.get(SEC, "MailOk").eq_ignore_ascii_case(&mail),
            activo: f.get(SEC, "Codigo").trim() != "0",
            mail,
        }
    }

    fn entiende_codigo(&self, ui: i16) -> bool {
        let u = &self.users[ui as usize];
        u.cliente_nuevo && u.cliente_nuevo_version >= VERSION_CODIGO_CUENTA
    }

    pub(crate) fn ip_de(&self, ui: i16) -> String {
        self.users[ui as usize].ip.clone()
    }

    fn clave_entrar(ip: &str, cuenta: &str) -> String {
        format!("{cuenta} {ip}")
    }

    pub(crate) fn anotar_codigo(&self, ip: &str, cuenta: &str, que: &str) {
        self.append_log("Cuentas.log", &[format!("{} cuenta {cuenta}: {que}, desde {ip}", self.fecha_hora())]);
    }

    /// Cambia el `.cnt`. Avisa en el log si no se pudo.
    pub(crate) fn guardar_seguridad(&self, cuenta: &str, cambiar: impl FnOnce(&mut ProfileFile)) -> bool {
        let path = self.paths.account(cuenta);
        let mut f = ProfileFile::load(&path);
        cambiar(&mut f);
        crate::claves::guardar_cuenta(&path, &f).inspect_err(|e| tracing::error!("No se pudo guardar la cuenta {}: {e}", path.display())).is_ok()
    }

    // ------------------------------------------------------------------ mandar mails

    fn cupo(&mut self, k: String, tope: u32) -> bool {
        let ahora = self.tactual();
        let e = self.codigos.envios.entry(k).or_insert((ahora, 0));
        if !(0..HORA_MS).contains(&ahora.wrapping_sub(e.0)) {
            *e = (ahora, 0);
        }
        e.1 += 1;
        e.1 <= tope
    }

    /// Deja un mail para el servicio. `Err`: qué decirle al jugador.
    pub(crate) fn dejar_mail(&mut self, ip: &str, cuenta: &str, mail: &str, asunto: &str, texto: &str) -> Result<(), String> {
        const MUCHOS: &str = "Ya se mandaron varios códigos. Probá de nuevo en una hora.";
        if !mail_valido(mail) {
            return Err("Ese mail no es válido.".into());
        }
        if self.codigos.envios.len() > 20_000 {
            let ahora = self.tactual();
            self.codigos.envios.retain(|_, (t, _)| (0..HORA_MS).contains(&ahora.wrapping_sub(*t)));
        }
        let entra = self.cupo(format!("C {cuenta}"), POR_CUENTA)
            && self.cupo(format!("I {ip}"), POR_IP)
            && self.cupo(format!("M {}", mail.to_lowercase()), POR_MAIL)
            && self.cupo("T".into(), EN_TOTAL);
        if !entra {
            self.anotar_codigo(ip, cuenta, "demasiados códigos pedidos");
            return Err(MUCHOS.into());
        }
        self.escribir_mail(mail, asunto, texto)
    }

    /// Un aviso, si la cuenta tiene un mail confirmado. No gasta el cupo de los códigos.
    pub(crate) fn avisar_por_mail(&mut self, cuenta: &str, asunto: &str, texto: &str) {
        let c = self.mail_de(cuenta);
        if c.confirmado && self.hay_correo() && self.cupo(format!("N {cuenta}"), AVISOS_POR_CUENTA) && self.cupo("NT".into(), AVISOS_EN_TOTAL) {
            let _ = self.escribir_mail(&c.mail, asunto, texto);
        }
    }

    /// Cambió la contraseña: se lo dice al mail confirmado, aunque ya se le hayan mandado muchos avisos.
    pub(crate) fn avisar_clave(&mut self, ip: &str, cuenta: &str, desde: &str) {
        let c = self.mail_de(cuenta);
        if !c.confirmado || !self.hay_correo() || !self.cupo(format!("S {cuenta}"), POR_CUENTA) {
            return;
        }
        let dias = self.opts.mercado_freno_dias;
        let freno = if self.mercado_abierto() && dias > 0 { format!("Por seguridad, no se va a poder vender nada en el mercado por {dias} días.\n\n") } else { String::new() };
        let t = format!("Se cambió la contraseña de tu cuenta {cuenta} de LegionAO {desde} (IP {ip}).\n\n{freno}Si no fuiste vos, escribile al staff.\n");
        let _ = self.escribir_mail(&c.mail, "Cambió la contraseña de tu cuenta de LegionAO", &t);
    }

    fn escribir_mail(&mut self, mail: &str, asunto: &str, texto: &str) -> Result<(), String> {
        self.codigos.numero = self.codigos.numero.wrapping_add(1);
        let p = self.paths.save(&format!("Correos/{}-{}.mail", ahora_s(), self.codigos.numero));
        let r = p.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|()| {
            let tmp = p.with_extension("nuevo");
            std::fs::write(&tmp, format!("{mail}\n{asunto}\n{texto}"))?;
            std::fs::rename(&tmp, &p)
        });
        r.map_err(|e| {
            tracing::error!("No se pudo dejar el mail en {}: {e}", p.display());
            "No se pudo mandar el código. Probá en un rato.".into()
        })
    }

    /// Un código nuevo para `para`, mandado a `mail`.
    pub(crate) fn mandar_codigo(&mut self, ip: &str, cuenta: &str, para: &Para, mail: &str) -> Result<Vigente, String> {
        let azar = ao_protocol::sellado::azar::<8>().map_err(|e| {
            tracing::error!("Sin números al azar para el código: {e}");
            "No se pudo mandar el código. Probá en un rato.".to_string()
        })?;
        let codigo = format!("{:06}", u64::from_le_bytes(azar) % 1_000_000);
        let (que, si_no) = match para {
            Para::Entrar => (
                format!("entrar a tu cuenta {cuenta} desde una computadora nueva (IP {ip})"),
                "Si no fuiste vos, alguien sabe tu contraseña: no le pases el código a nadie y cambiala en Opciones, Cuenta.",
            ),
            Para::Confirmar(_) => (format!("confirmar este mail en la cuenta {cuenta}"), "Si no fuiste vos, no hace falta que hagas nada."),
            Para::Cambiar(_) => (
                format!("cambiar el mail de tu cuenta {cuenta} (IP {ip})"),
                "Si no fuiste vos, no le pases el código a nadie y cambiá tu contraseña en Opciones, Cuenta.",
            ),
            Para::Apagar => (
                format!("apagar el código por mail de tu cuenta {cuenta} (IP {ip})"),
                "Si no fuiste vos, no le pases el código a nadie y cambiá tu contraseña en Opciones, Cuenta.",
            ),
            Para::Clave(_) => (
                format!("cambiar la contraseña de tu cuenta {cuenta} (IP {ip})"),
                "Si no fuiste vos, alguien sabe tu contraseña: no le pases el código a nadie y cambiala en Opciones, Cuenta.",
            ),
            Para::Mercado => (
                format!("usar el mercado con tu cuenta {cuenta} (IP {ip})"),
                "Si no fuiste vos, alguien sabe tu contraseña: no le pases el código a nadie y cambiala en Opciones, Cuenta.",
            ),
        };
        let texto = format!("Tu código es {codigo}\n\nSirve para {que}. Vale 10 minutos.\n\n{si_no}\n\nEl staff nunca te va a pedir este código.\n");
        self.dejar_mail(ip, cuenta, mail, &format!("{codigo} es tu código de LegionAO"), &texto)?;
        Ok(Vigente { codigo, desde: self.tactual(), quedan: INTENTOS })
    }

    /// Manda (o vuelve a mandar) el de entrar. Uno recién mandado sigue sirviendo.
    pub(crate) fn mandar_para_entrar(&mut self, ip: &str, cuenta: &str, mail: &str) -> Result<(), String> {
        let k = Self::clave_entrar(ip, cuenta);
        let ahora = self.tactual();
        self.codigos.entrar.retain(|_, v| (0..VALE_MS).contains(&ahora.wrapping_sub(v.desde)));
        if let Some(v) = self.codigos.entrar.get(&k).filter(|v| v.es_reciente(ahora)) {
            return v.sirve_todavia();
        }
        let v = self.mandar_codigo(ip, cuenta, &Para::Entrar, mail)?;
        self.codigos.entrar.insert(k, v);
        Ok(())
    }

    pub(crate) fn probar(v: Option<&mut Vigente>, dado: &str, ahora: i32) -> Prueba {
        let Some(v) = v.filter(|v| v.quedan > 0 && (0..VALE_MS).contains(&ahora.wrapping_sub(v.desde))) else {
            return Prueba::Vencido;
        };
        if v.codigo == dado.trim() {
            return Prueba::Bien;
        }
        v.quedan -= 1;
        Prueba::Mal(v.quedan)
    }

    // ------------------------------------------------------------------ entrar

    /// Para el `.exe` viejo: si se le pidió un código, `dada` es la contraseña con el código al final.
    pub(crate) fn separar_codigo<'a>(&mut self, ui: i16, cuenta: &str, dada: &'a str) -> &'a str {
        self.users[ui as usize].codigo = None;
        self.users[ui as usize].codigo_dado = None;
        if self.entiende_codigo(ui) || !self.codigos.entrar.contains_key(&Self::clave_entrar(&self.users[ui as usize].ip, cuenta)) {
            return dada;
        }
        let Some((clave, codigo)) = separar(dada) else { return dada };
        self.users[ui as usize].codigo_dado = Some(codigo.into());
        clave
    }

    /// Con la contraseña bien: ¿hay que esperar el código? `true`: la entrada queda en espera (o rechazada).
    pub(crate) fn pide_codigo(&mut self, ui: i16, cuenta: &str) -> bool {
        let dado = self.users[ui as usize].codigo_dado.take();
        if !self.hay_correo() {
            return false;
        }
        let c = self.mail_de(cuenta);
        if !c.confirmado || !c.activo {
            return false;
        }
        if self.entiende_codigo(ui) {
            self.users[ui as usize].codigo = Some(Pedido { cuenta: cuenta.into(), para: Para::Entrar, vigente: None });
            self.write_codigo(ui, paso_codigo::EQUIPO, cuenta, "");
            self.flush_buffer(ui);
            return true;
        }
        let ip = self.ip_de(ui);
        let marca = format!("IP {ip}");
        if self.equipo_conocido(cuenta, &marca) {
            return false;
        }
        if let Some(d) = dado {
            let (k, ahora) = (Self::clave_entrar(&ip, cuenta), self.tactual());
            match Self::probar(self.codigos.entrar.get_mut(&k), &d, ahora) {
                Prueba::Bien => {
                    self.codigos.entrar.remove(&k);
                    self.recordar_equipo(cuenta, &marca, true);
                    return false;
                }
                Prueba::Mal(n) if n > 0 => {
                    self.fallo_al_entrar(&ip, cuenta);
                    self.fail_login(ui, "El código no es ese. Revisá el último mail que te llegó y volvé a probar.");
                    return true;
                }
                _ => {
                    self.codigos.entrar.remove(&k);
                    self.fallo_al_entrar(&ip, cuenta);
                }
            }
        }
        let m = match self.mandar_para_entrar(&ip, cuenta, &c.mail) {
            Ok(()) => format!(
                "Te mandamos un código a {}. Volvé a entrar escribiendo tu contraseña, un espacio y el código. Por ejemplo: miclave 123456",
                tapado(&c.mail)
            ),
            Err(m) => m,
        };
        self.fail_login(ui, &m);
        true
    }

    pub(crate) fn equipo_conocido(&self, cuenta: &str, marca: &str) -> bool {
        let h = ao_protocol::sellado::huella(marca.as_bytes());
        equipos(&ProfileFile::load(&self.paths.account(cuenta))).iter().any(|(x, _)| *x == h)
    }

    /// `recordar`: por [`DIAS_RECORDADO`]; si no, por el día.
    pub(crate) fn recordar_equipo(&self, cuenta: &str, marca: &str, recordar: bool) {
        let segundos = if recordar { DIAS_RECORDADO * 24 } else { 12 } * HORA_S;
        let h = ao_protocol::sellado::huella(marca.as_bytes());
        self.guardar_seguridad(cuenta, |f| {
            let mut v = equipos(f);
            v.retain(|(x, _)| *x != h);
            v.push((h, ahora_s() + segundos));
            let sobra = v.len().saturating_sub(MAX_EQUIPOS);
            let t: Vec<String> = v[sobra..].iter().map(|(h, hasta)| format!("{h}:{hasta}")).collect();
            f.set(SEC, "Equipos", Some(&t.join(",")));
        });
    }

    /// Después de entrar, a quien todavía no confirmó su mail se le ofrece hacerlo.
    pub(crate) fn ofrecer_confirmar(&mut self, ui: i16, cuenta: &str) {
        if !self.entiende_codigo(ui) || !self.hay_correo() {
            return;
        }
        let c = self.mail_de(cuenta);
        if !c.confirmado && c.activo {
            self.write_codigo(ui, paso_codigo::CONFIRMAR, cuenta, "");
            self.flush_buffer(ui);
        }
    }

    fn write_codigo(&mut self, ui: i16, paso: u8, cuenta: &str, aviso: &str) {
        if !self.entiende_codigo(ui) {
            return;
        }
        let c = self.mail_de(cuenta);
        let (para, correo) = match self.users[ui as usize].codigo.as_ref().map(|p| &p.para) {
            // El nuevo lo escribió el jugador recién: se muestra entero para que vea si le erró.
            Some(p @ Para::Confirmar(m)) if !m.eq_ignore_ascii_case(&c.mail) => (p.numero(), m.clone()),
            Some(p) => (p.numero(), tapado(&c.mail)),
            None => (0, tapado(&c.mail)),
        };
        let p = PaqueteExtra::CodigoCuenta {
            paso,
            para,
            correo,
            confirmado: c.confirmado,
            activo: c.activo,
            disponible: self.hay_correo(),
            aviso: aviso.into(),
        };
        self.write_raw(ui, &p.bytes());
    }

    // ------------------------------------------------------------------ comandos

    /// `cmd` es uno de [`es_comando`].
    pub(crate) fn comando_codigo(&mut self, ui: i16, cmd: &str, args: &str) -> VbResult<()> {
        if self.en_battle() {
            return Ok(());
        }
        let args = args.trim();
        let pedido = self.users[ui as usize].codigo.clone();
        // La cuenta que está entrando, o la que ya entró.
        let cuenta = match (&pedido, &self.users[ui as usize].cuenta_autenticada) {
            (Some(p), _) if p.para == Para::Entrar => p.cuenta.clone(),
            (_, Some(c)) => c.clone(),
            _ => return Ok(()),
        };
        let entrando = pedido.as_ref().is_some_and(|p| p.para == Para::Entrar);
        match cmd {
            "EQUIPO" if entrando => {
                if marca_valida(args) && self.equipo_conocido(&cuenta, args) {
                    return self.codigo_bien(ui, &cuenta, Para::Entrar);
                }
                self.codigo_enviar(ui, &cuenta, Para::Entrar);
            }
            "CODIGO" => {
                let Some(p) = pedido else { return Ok(()) };
                match args.to_uppercase().as_str() {
                    "ENVIAR" => self.codigo_enviar(ui, &cuenta, p.para),
                    "CANCELAR" => {
                        self.users[ui as usize].codigo = None;
                        if entrando {
                            self.close_socket(ui, true);
                        }
                    }
                    _ => return self.codigo_escrito(ui, &cuenta, p, args),
                }
            }
            "MAILCUENTA" if !entrando => self.mail_cuenta(ui, &cuenta, args),
            "CODIGOMAIL" if !entrando => self.codigo_mail(ui, &cuenta, args),
            _ => {}
        }
        Ok(())
    }

    /// Manda el código de `para` y le dice al cliente que lo pida.
    fn codigo_enviar(&mut self, ui: i16, cuenta: &str, para: Para) {
        let mail = match &para {
            Para::Confirmar(m) => m.clone(),
            _ => self.mail_de(cuenta).mail,
        };
        let (ahora, ip) = (self.tactual(), self.ip_de(ui));
        let anterior = self.users[ui as usize].codigo.take().filter(|p| p.para == para).and_then(|p| p.vigente);
        let r = if para == Para::Entrar {
            self.mandar_para_entrar(&ip, cuenta, &mail).map(|()| None)
        } else if let Some(v) = anterior.clone().filter(|v| v.es_reciente(ahora)) {
            v.sirve_todavia().map(|()| Some(v))
        } else {
            self.mandar_codigo(&ip, cuenta, &para, &mail).map(Some)
        };
        let (vigente, aviso) = match r {
            Ok(v) => {
                self.users[ui as usize].counters.idle_count = 0; // D-645: el código recién mandado tiene su tiempo.
                (v, String::new())
            }
            Err(m) => (anterior, m),
        };
        self.users[ui as usize].codigo = Some(Pedido { cuenta: cuenta.into(), para, vigente });
        self.write_codigo(ui, paso_codigo::ESCRIBIR, cuenta, &aviso);
    }

    /// `123456 marca [1]`: la marca de la computadora, y si hay que recordarla.
    fn codigo_escrito(&mut self, ui: i16, cuenta: &str, p: Pedido, args: &str) -> VbResult<()> {
        let mut partes = args.split_whitespace();
        let (dado, marca, recordar) = (partes.next().unwrap_or(""), partes.next().unwrap_or(""), partes.next() == Some("1"));
        let ip = self.ip_de(ui);
        let entrando = p.para == Para::Entrar;
        let prueba = if entrando {
            self.probar_para_entrar(&ip, cuenta, dado)
        } else {
            let ahora = self.tactual();
            Self::probar(self.users[ui as usize].codigo.as_mut().and_then(|p| p.vigente.as_mut()), dado, ahora)
        };
        match prueba {
            Prueba::Bien => {
                // Al confirmar el mail también: si no, se lo pediría de nuevo la próxima vez que entre.
                if marca_valida(marca) && matches!(p.para, Para::Entrar | Para::Confirmar(_)) {
                    self.recordar_equipo(cuenta, marca, recordar);
                }
                return self.codigo_bien(ui, cuenta, p.para);
            }
            mal => {
                let m = self.codigo_mal(&ip, cuenta, entrando, mal);
                self.write_codigo(ui, paso_codigo::ESCRIBIR, cuenta, &m);
            }
        }
        Ok(())
    }

    /// El de entrar, que se gasta al usarlo.
    pub(crate) fn probar_para_entrar(&mut self, ip: &str, cuenta: &str, dado: &str) -> Prueba {
        let (k, ahora) = (Self::clave_entrar(ip, cuenta), self.tactual());
        let p = Self::probar(self.codigos.entrar.get_mut(&k), dado, ahora);
        if matches!(p, Prueba::Bien) {
            self.codigos.entrar.remove(&k);
        }
        p
    }

    /// Anota el código equivocado y dice qué contestarle.
    pub(crate) fn codigo_mal(&mut self, ip: &str, cuenta: &str, entrando: bool, p: Prueba) -> String {
        let Prueba::Mal(n) = p else { return "Ese código ya no sirve. Pedí otro.".into() };
        self.anotar_codigo(ip, cuenta, "código equivocado");
        if entrando {
            self.fallo_al_entrar(ip, cuenta);
        }
        match n {
            0 => "El código no es ese y ya no sirve. Pedí otro.".to_string(),
            1 => "El código no es ese. Te queda un intento.".to_string(),
            _ => format!("El código no es ese. Te quedan {n} intentos."),
        }
    }

    fn codigo_bien(&mut self, ui: i16, cuenta: &str, para: Para) -> VbResult<()> {
        self.write_codigo(ui, paso_codigo::CERRAR, cuenta, "");
        self.users[ui as usize].codigo = None;
        match para {
            Para::Entrar => return self.completar_entrada(ui, cuenta.into()),
            Para::Cambiar(nuevo) => self.codigo_enviar(ui, cuenta, Para::Confirmar(nuevo)),
            otro => {
                let ip = self.ip_de(ui);
                match self.aplicar_codigo(&ip, cuenta, otro) {
                    Ok(m) => self.write_codigo(ui, paso_codigo::ESTADO, cuenta, m),
                    Err(m) => self.write_show_message_box(ui, m),
                }
            }
        }
        Ok(())
    }

    /// Hace lo que esperaba el código. Entrar y cambiar el mail siguen por su lado.
    pub(crate) fn aplicar_codigo(&mut self, ip: &str, cuenta: &str, para: Para) -> Result<&'static str, &'static str> {
        const NO_SE_PUDO: &str = "No se pudo guardar. Probá en un rato.";
        match para {
            Para::Entrar | Para::Cambiar(_) => Err(NO_SE_PUDO),
            // Sólo prueba que tiene el mail: lo recuerda la sesión.
            Para::Mercado => Ok(""),
            Para::Confirmar(mail) => {
                let MailCuenta { mail: antes, confirmado, .. } = self.mail_de(cuenta);
                let otro = !antes.eq_ignore_ascii_case(&mail);
                let ok = self.guardar_seguridad(cuenta, |f| {
                    f.set(cuenta, "Mail", Some(&mail));
                    f.set(SEC, "MailOk", Some(&mail));
                    f.set(SEC, "MailDesde", Some(&ahora_s().to_string()));
                    // El de antes era de verdad: frena las ventas (D-569).
                    if otro && confirmado {
                        f.set(SEC, "MailCambio", Some(&ahora_s().to_string()));
                    }
                    f.set(SEC, "Codigo", Some("1"));
                });
                if !ok {
                    return Err(NO_SE_PUDO);
                }
                self.anotar_codigo(ip, cuenta, if otro { "mail cambiado y confirmado" } else { "mail confirmado" });
                if otro && mail_valido(&antes) {
                    let t = format!("El mail de tu cuenta {cuenta} de LegionAO ahora es {} (IP {ip}).\n\nSi no fuiste vos, escribile al staff.\n", tapado(&mail));
                    let _ = self.dejar_mail(ip, cuenta, &antes, "Cambió el mail de tu cuenta de LegionAO", &t);
                }
                Ok("Listo: tu cuenta está protegida con el código por mail.")
            }
            Para::Apagar => {
                if !self.guardar_seguridad(cuenta, |f| f.set(SEC, "Codigo", Some("0"))) {
                    return Err(NO_SE_PUDO);
                }
                self.anotar_codigo(ip, cuenta, "código por mail apagado");
                Ok("El código por mail quedó apagado.")
            }
            Para::Clave(nueva) => {
                let ok = self.guardar_seguridad(cuenta, |f| {
                    f.set(cuenta, "Password", Some(&nueva));
                    clave_cambiada(f);
                });
                if !ok {
                    return Err(NO_SE_PUDO);
                }
                self.anotar_codigo(ip, cuenta, "contraseña cambiada desde la web");
                self.avisar_clave(ip, cuenta, "desde la web");
                Ok("Listo: cambiaste la contraseña. Vale también para el juego.")
            }
        }
    }

    /// Sin nada, cómo está; `ACTUAL`, confirmar el que tiene; si no, el mail nuevo.
    fn mail_cuenta(&mut self, ui: i16, cuenta: &str, args: &str) {
        if args.is_empty() {
            return self.write_codigo(ui, paso_codigo::ESTADO, cuenta, "");
        }
        let c = self.mail_de(cuenta);
        let nuevo = if args.eq_ignore_ascii_case("ACTUAL") { c.mail.clone() } else { args.to_string() };
        // El aviso va en la misma ventana desde la que lo pidió.
        let paso = if c.confirmado { paso_codigo::ESTADO } else { paso_codigo::CONFIRMAR };
        if !self.hay_correo() {
            return self.write_codigo(ui, paso, cuenta, "Todavía no se pueden mandar mails. Probá en un rato.");
        }
        if !mail_valido(&nuevo) {
            return self.write_codigo(ui, paso, cuenta, "Ese mail no es válido. Revisá que esté bien escrito.");
        }
        if c.confirmado && c.mail.eq_ignore_ascii_case(&nuevo) {
            return self.write_codigo(ui, paso, cuenta, "Ese ya es el mail de tu cuenta.");
        }
        self.codigo_enviar(ui, cuenta, if c.confirmado { Para::Cambiar(nuevo) } else { Para::Confirmar(nuevo) });
    }

    fn codigo_mail(&mut self, ui: i16, cuenta: &str, args: &str) {
        let c = self.mail_de(cuenta);
        let prender = args.eq_ignore_ascii_case("SI");
        if prender && !c.confirmado {
            return self.write_codigo(ui, paso_codigo::CONFIRMAR, cuenta, "");
        }
        if !prender && c.confirmado && c.activo {
            if !self.hay_correo() {
                return self.write_codigo(ui, paso_codigo::ESTADO, cuenta, "Todavía no se pueden mandar mails. Probá en un rato.");
            }
            return self.codigo_enviar(ui, cuenta, Para::Apagar);
        }
        self.guardar_seguridad(cuenta, |f| f.set(SEC, "Codigo", Some(if prender { "1" } else { "0" })));
        self.anotar_codigo(&self.ip_de(ui), cuenta, if prender { "código por mail prendido" } else { "no quiere el código por mail" });
        let m = if prender { "El código por mail quedó prendido." } else { "Listo. Si cambiás de idea, está en Opciones, Cuenta." };
        self.write_codigo(ui, paso_codigo::ESTADO, cuenta, m);
    }

    /// `/SINCODIGO cuenta` (staff): para quien perdió el mail. Vuelve a ofrecerle confirmar uno.
    pub(crate) fn staff_sin_codigo(&mut self, ui: i16, args: &str) {
        if !self.premium_staff(ui) {
            return;
        }
        let cuenta = ao_data::accounts::normalize_name(args);
        if !ao_data::accounts::valid_name(&cuenta) || !self.paths.account(&cuenta).is_file() {
            return self.info(ui, "Va así: /SINCODIGO cuenta. Es el nombre de la cuenta, no el del personaje.");
        }
        self.guardar_seguridad(&cuenta, |f| f.set(SEC, "MailOk", Some("")));
        let quien = self.users[ui as usize].name.clone();
        self.log_gm(&quien, &format!("Sacó el código por mail de la cuenta {cuenta}"));
        self.anotar_codigo(&self.ip_de(ui), &cuenta, &format!("{quien} (staff) sacó el código por mail"));
        self.info(ui, &format!("La cuenta {cuenta} ya no pide código. Cuando entre, se le ofrece confirmar otro mail."));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mails() {
        for m in ["a@b.co", "juan.perez+ao@mi-correo.com.ar"] {
            assert!(mail_valido(m), "{m}");
        }
        for m in ["", "a", "a@b", "a@b.c", "@b.com", "a@.com", "a@b..com", "a b@c.com", "a@b.com\nBcc: x@y.com", "a@b.com,c@d.com", "ñ@b.com", ".a@b.com", "a@-b.com"] {
            assert!(!mail_valido(m), "{m}");
        }
        assert_eq!(tapado("juan@gmail.com.ar"), "j***@g***.com.ar");
        assert_eq!(tapado("nada"), "");
    }

    #[test]
    fn contrasena_con_codigo() {
        assert!(marca_valida(&"0f".repeat(16)) && !marca_valida("IP 1.2.3.4"));
        assert_eq!(separar("mi clave 012345"), Some(("mi clave", "012345")));
        for s in ["clave", "clave 12345", "clave 1234567", " 123456", "123456", "clave 12a456"] {
            assert_eq!(separar(s), None, "{s}");
        }
    }
}

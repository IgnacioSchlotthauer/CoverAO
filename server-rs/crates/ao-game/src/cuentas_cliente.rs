//! Borrar un personaje (D-207) y recuperar la contraseña (D-208) desde las pantallas de entrada
//! del cliente nuevo, antes de entrar al juego.
//!
//! El VB6 de este repo no lo hace (su pantalla de cuenta tiene el botón "Borrar" sin código).
//! V0.9 tiene `frmBorrarPersonaje` y `frmRecuperarCuenta`: borra con la contraseña de la cuenta
//! y recupera con un **código** que se elige al crear la cuenta (`UserCodigo`, sin correo). Las
//! cuentas de este servidor no tienen código pero sí una **pregunta y respuesta secretas**
//! (`Pregunta=`/`Respuesta=` del `.cnt`, que el VB6 guarda y nunca usa): se recupera con eso.
//!
//! Llegan como `PaqueteExtraCliente::Comando` (252) de una conexión que saludó como cliente
//! nuevo, **sin personaje en juego** (`protocol.rs` sólo deja pasar estos dos antes de loguear):
//! - `BORRARPJ nombre|contraseña`: con la cuenta abierta en esa conexión (`cuenta_autenticada`).
//!   El charfile (y su correo y su lista de amigos) se **mueve** a `Borrados/` de la carpeta de
//!   guardado con la fecha en el nombre: no se pierde y un administrador lo puede devolver.
//! - `RECUPERAR cuenta`: contesta cuál es la pregunta secreta. `RECUPERAR cuenta|respuesta|nueva`:
//!   si la respuesta coincide (sin distinguir mayúsculas ni espacios de los costados) pone la
//!   contraseña nueva. Cinco intentos fallidos por IP o por cuenta bloquean 15 minutos.

use crate::world::World;
use ao_data::accounts::normalize_name;
use ao_data::claves::{verificar, verificar_respuesta};
use vb6compat::ini::{get_var, ProfileFile};

/// Las preguntas secretas, en el orden de la pantalla de crear cuenta (índice desde 0, como
/// `CuentQuestions.ListIndex` del cliente viejo y `PREGUNTAS` del nuevo).
pub const PREGUNTAS: [&str; 4] =
    ["¿Lugar de nacimiento?", "¿Nombre de mascota?", "¿Película favorita?", "¿Nombre del padre o la madre?"];
/// Intentos fallidos de recuperar antes de bloquear.
pub const MAX_INTENTOS_RECUPERAR: u32 = 5;
/// D-646: los que empiezan con todo el oro, por conexión y por día.
pub const NACIDOS_POR_DIA: u32 = 10;
const DIA_MS: i32 = 24 * 60 * 60 * 1000;
/// Minutos de bloqueo (en milisegundos).
pub const BLOQUEO_RECUPERAR_MS: i32 = 15 * 60 * 1000;

/// Comandos que se aceptan antes de entrar al juego.
pub fn es_comando_de_cuenta(texto: &str) -> bool {
    let c = texto.trim().split(' ').next().unwrap_or("").to_uppercase();
    c == "BORRARPJ" || c == "RECUPERAR" || crate::codigos::es_comando(&c)
}

/// Largo máximo del nombre y de la contraseña de una cuenta: lo que deja escribir la pantalla de entrada.
pub const MAX_CLAVE: usize = 30;

/// Contraseña que se puede guardar en el `.cnt` (como la valida el cliente).
pub fn clave_valida(c: &str) -> bool {
    !c.is_empty()
        && c.chars().count() <= MAX_CLAVE
        && c.trim() == c
        && !c.chars().any(|ch| ch.is_control() || (ch as u32) > 0xFF)
}

impl World {
    /// Un comando de [`es_comando_de_cuenta`] antes de entrar al juego.
    pub fn comando_de_cuenta(&mut self, ui: i16, texto: &str) {
        let texto = texto.trim();
        let (cmd, args) = match texto.split_once(' ') {
            Some((c, a)) => (c.to_uppercase(), a),
            None => (texto.to_uppercase(), ""),
        };
        match cmd.as_str() {
            "BORRARPJ" => self.borrar_personaje(ui, args),
            "RECUPERAR" => self.recuperar_cuenta(ui, args),
            c if crate::codigos::es_comando(c) => {
                if let Err(e) = self.comando_codigo(ui, c, args) {
                    tracing::error!("Error al entrar a la cuenta: {e} UserIndex: {ui}");
                    self.close_socket(ui, true);
                    return;
                }
            }
            _ => {}
        }
        self.flush_buffer(ui);
    }

    fn rechazo_cuenta(&mut self, ui: i16, m: &str) {
        self.write_error_msg(ui, m);
    }

    /// Saca un personaje de la lista de la cuenta y corre los que siguen. Si no estaba, no cambia nada.
    pub(crate) fn sacar_de_la_cuenta(&self, cuenta: &str, nombre: &str) -> std::io::Result<()> {
        let path = self.paths.account(cuenta);
        let mut f = ProfileFile::load(&path);
        let num: usize = f.get("PJS", "NumPjs").trim().parse().unwrap_or(0);
        let mut lista: Vec<String> = (1..=num).map(|i| f.get("PJS", &format!("PJ{i}"))).collect();
        let Some(pos) = lista.iter().position(|p| p.trim().eq_ignore_ascii_case(nombre.trim())) else { return Ok(()) };
        lista.remove(pos);
        for i in 1..=num.max(10) {
            f.set("PJS", &format!("PJ{i}"), Some(lista.get(i - 1).map_or("", String::as_str)));
        }
        f.set("PJS", "NumPjs", Some(&lista.len().to_string()));
        f.save(&path)
    }

    /// D-645, al prender el servidor: saca de las cuentas los personajes creados con espacios en las puntas ("Victima "), que daban acceso
    /// al de verdad, y aparta sus charfiles. Al volver a guardarse la cuenta el espacio se pierde: por eso avisa también de los personajes que
    /// están en dos cuentas, que hay que mirar a mano. Devuelve qué hizo.
    pub fn sacar_nombres_mal_armados(&mut self) -> Vec<String> {
        let mut hizo = Vec::new();
        let archivos = |dir: &str| -> Vec<std::path::PathBuf> {
            std::fs::read_dir(self.paths.save(dir)).map(|d| d.flatten().map(|e| e.path()).collect()).unwrap_or_default()
        };
        let mut duenios: std::collections::BTreeMap<String, Vec<String>> = Default::default();
        for p in archivos("Cuentas") {
            let (Some(cuenta), Ok(crudo)) = (p.file_stem().and_then(|n| n.to_str()), std::fs::read(&p)) else { continue };
            let texto = vb6compat::encoding::decode_cp1252(&crudo);
            // `ProfileFile` recorta los valores: hay que mirar el texto.
            let malos: Vec<usize> = texto
                .lines()
                .filter_map(|l| l.split_once('='))
                .filter_map(|(k, v)| Some((k.trim().to_uppercase().strip_prefix("PJ")?.parse().ok()?, v)))
                .filter(|(_, v)| !v.trim().is_empty() && v.trim() != *v)
                .map(|(i, _)| i)
                .collect();
            for n in self.personajes_de_cuenta(cuenta) {
                duenios.entry(n.trim().to_uppercase()).or_default().push(cuenta.to_string());
            }
            if malos.is_empty() {
                continue;
            }
            let mut f = ProfileFile::load(&p);
            let num: usize = f.get("PJS", "NumPjs").trim().parse().unwrap_or(0);
            let (fuera, quedan): (Vec<usize>, Vec<usize>) = (1..=num).partition(|i| malos.contains(i));
            let nombre = |f: &ProfileFile, i: usize| f.get("PJS", &format!("PJ{i}"));
            let sacados: Vec<String> = fuera.iter().map(|&i| nombre(&f, i)).collect();
            let siguen: Vec<String> = quedan.iter().map(|&i| nombre(&f, i)).collect();
            for i in 1..=num.max(10) {
                f.set("PJS", &format!("PJ{i}"), Some(siguen.get(i - 1).map_or("", String::as_str)));
            }
            f.set("PJS", "NumPjs", Some(&siguen.len().to_string()));
            match f.save(&p) {
                Ok(()) => hizo.push(format!("cuenta {cuenta}: sacados {}", sacados.join(", "))),
                Err(e) => tracing::error!("No se pudo corregir {}: {e}", p.display()),
            }
        }
        for p in archivos("Charfile") {
            let Some(n) = p.file_stem().and_then(|n| n.to_str()).filter(|n| n.trim() != *n) else { continue };
            let destino = self.paths.save(&format!("Borrados/{}-con-espacios.chr", n.trim()));
            let r = destino.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|()| std::fs::rename(&p, &destino));
            match r {
                Ok(()) => hizo.push(format!("charfile \"{n}\" apartado en Borrados")),
                Err(e) => tracing::error!("No se pudo apartar {}: {e}", p.display()),
            }
        }
        duenios.values_mut().for_each(|c| c.sort());
        hizo.extend(duenios.iter().filter(|(_, c)| c.len() > 1).map(|(n, c)| format!("REVISAR: {n} está en las cuentas {}", c.join(" y "))));
        for h in &hizo {
            tracing::warn!(target: "hack", "Nombre con espacios en las puntas: {h}");
            self.append_log("PersonajesBorrados.log", &[format!("{} {h} (nombre con espacios)", self.fecha_hora())]);
        }
        hizo
    }

    /// D-646: ¿el personaje que se está creando empieza con todo el oro y las pociones? Creando uno, pasándole el oro a otro y borrándolo
    /// salía oro sin fin: los primeros de cada cuenta (tantos como personajes puede tener) y de cada conexión por día, sí.
    pub(crate) fn comienzo_completo(&mut self, ui: i16, cuenta: &str) -> bool {
        let tope = self.tope_personajes(cuenta);
        if tope == 0 {
            return true;
        }
        let (ahora, ip) = (self.tactual(), self.ip_de(ui));
        self.vinculos.nacidos.retain(|_, (_, t)| (0..DIA_MS).contains(&ahora.wrapping_sub(*t)));
        let hoy = self.vinculos.nacidos.entry(ip).or_insert((0, ahora));
        hoy.0 += 1;
        if self.opts.limite_conexiones_ip && hoy.0 > NACIDOS_POR_DIA {
            return false;
        }
        let p = self.paths.account(&normalize_name(cuenta));
        let antes = || ao_data::accounts::num_pjs(&self.paths, cuenta);
        let n = get_var(&p, "PJS", "Nacidos").trim().parse().unwrap_or_else(|_| antes());
        if n >= tope {
            return false;
        }
        if let Err(e) = vb6compat::ini::write_var(&p, "PJS", "Nacidos", Some(&(n + 1).to_string())) {
            tracing::error!("No se pudo anotar el personaje nuevo en {}: {e}", p.display());
        }
        true
    }

    // ------------------------------------------------------------------ borrar personaje

    /// `BORRARPJ nombre|contraseña` (D-207).
    pub fn borrar_personaje(&mut self, ui: i16, args: &str) {
        if !self.opts.borrar_personaje {
            self.rechazo_cuenta(ui, "Este servidor no permite borrar personajes desde el juego.");
            return;
        }
        let Some(cuenta) = self.users[ui as usize].cuenta_autenticada.clone() else {
            self.rechazo_cuenta(ui, "Primero entrá a tu cuenta.");
            return;
        };
        let Some((nombre, clave)) = args.split_once('|') else {
            self.rechazo_cuenta(ui, "Faltan datos para borrar el personaje.");
            return;
        };
        let nombre = nombre.trim();
        let path_cnt = self.paths.account(&cuenta);
        let pjs = ProfileFile::load(&path_cnt);
        let num: usize = pjs.get("PJS", "NumPjs").trim().parse().unwrap_or(0);
        let lista: Vec<String> = (1..=num).map(|i| pjs.get("PJS", &format!("PJ{i}"))).collect();
        let Some(pos) = lista.iter().position(|p| p.trim().eq_ignore_ascii_case(nombre)) else {
            self.rechazo_cuenta(ui, "Ese personaje no es de tu cuenta.");
            return;
        };
        let nombre = lista[pos].trim().to_string();
        if self.usuario_conectado(&nombre) > 0 {
            self.rechazo_cuenta(ui, "El personaje está conectado. Salí del juego con él antes de borrarlo.");
            return;
        }
        let chr = self.paths.charfile(&nombre);
        if chr.is_file() {
            let clan: i64 = get_var(&chr, "GUILD", "GUILDINDEX").trim().parse().unwrap_or(0);
            if clan > 0 {
                self.rechazo_cuenta(ui, "El personaje es miembro de un clan: primero tiene que salir del clan.");
                return;
            }
        }
        if self.mercado_congelado(&nombre).is_some() || self.mercado_tiene_abiertas(&cuenta, &nombre) {
            self.rechazo_cuenta(ui, "El personaje tiene ventas o compras sin terminar en el mercado: primero hay que cerrarlas desde la web.");
            return;
        }
        if self.subasta_participa(&nombre) || self.casa_participa(&nombre) {
            self.rechazo_cuenta(ui, "El personaje tiene una subasta o una oferta sin terminar: esperá a que cierre o cancelala.");
            return;
        }
        // Va último y espaciado: cada comprobación frena el juego unos milisegundos.
        if self.hash_muy_seguido(&cuenta) {
            self.rechazo_cuenta(ui, "Esperá unos segundos y probá de nuevo.");
            return;
        }
        if !verificar(&self.clave_de_cuenta(&cuenta), clave) {
            let conn = self.users[ui as usize].conn_id;
            let fallos = {
                let n = self.vinculos.fallos_borrar.entry(conn).or_insert(0);
                *n += 1;
                *n
            };
            self.append_log(
                "PersonajesBorrados.log",
                &[format!("{} FALLO contraseña cuenta {cuenta} ({}) para borrar {nombre}", self.fecha_hora(), self.users[ui as usize].ip)],
            );
            self.rechazo_cuenta(ui, "La contraseña de la cuenta no es correcta. El personaje no se borró.");
            if fallos >= 3 {
                self.flush_buffer(ui);
                self.close_socket(ui, true);
            }
            return;
        }
        if self.battle_en_partida_sin_terminar(&nombre) {
            self.rechazo_cuenta(ui, "Todavía no terminó la partida que dejó ese personaje: esperá a que termine.");
            return;
        }
        // Mientras existe el charfile, que dice a qué clan le pidió entrar.
        if let Err(e) = self.clan_retirar_solicitud(&nombre) {
            tracing::warn!("Borrar {nombre}: no se retiró su pedido de clan: {e}");
        }
        // Respaldo: se mueve todo a Borrados/ con la fecha.
        let now = (self.clock)();
        let sello = format!("{:04}{:02}{:02}-{:02}{:02}{:02}", now.year, now.month, now.day, now.hour, now.minute, now.second);
        let base = vb6compat::strings::ucase(&nombre);
        let destino = self.paths.save(&format!("Borrados/{base}-{sello}.chr"));
        let r = (|| -> std::io::Result<()> {
            if let Some(d) = destino.parent() {
                std::fs::create_dir_all(d)?;
            }
            if chr.is_file() {
                // Un `rename` a otra carpeta del mismo disco; si falla, copiar y borrar.
                if std::fs::rename(&chr, &destino).is_err() {
                    std::fs::copy(&chr, &destino)?;
                    std::fs::remove_file(&chr)?;
                }
            }
            Ok(())
        })();
        if let Err(e) = r {
            tracing::error!("No se pudo respaldar {}: {e}", chr.display());
            self.rechazo_cuenta(ui, "No se pudo borrar el personaje. Probá más tarde.");
            return;
        }
        // Amigos y casamiento (antes de mover su lista de amigos a Borrados/).
        if self.opts.amigos || self.opts.casamiento {
            self.vinculos_olvidar(&nombre, "ya no existe");
        }
        self.battle_borrado(&nombre);
        self.cara_borrada(&destino);
        for (dir, ext) in [("Correo", "txt"), ("Amigos", "txt")] {
            let p = self.paths.save(&format!("{dir}/{base}.{ext}"));
            if p.is_file() {
                let d = self.paths.save(&format!("Borrados/{base}-{sello}.{}.{ext}", dir.to_lowercase()));
                let _ = std::fs::rename(&p, &d);
            }
        }
        // La cuenta: se corre la lista.
        let mut nueva = lista;
        nueva.remove(pos);
        if let Err(e) = self.sacar_de_la_cuenta(&cuenta, &nombre) {
            tracing::error!("No se pudo guardar la cuenta {}: {e}", path_cnt.display());
        }
        self.append_log(
            "PersonajesBorrados.log",
            &[format!(
                "{} cuenta {cuenta} ({}) borró a {nombre}: respaldo en Borrados/{base}-{sello}.chr",
                self.fecha_hora(),
                self.users[ui as usize].ip
            )],
        );
        // La lista de personajes de nuevo, como al entrar a la cuenta.
        self.write(ui, &ao_protocol::ServerPacket::ShowAccount);
        self.write_beneficios(ui, &cuenta);
        for (i, pj) in nueva.iter().enumerate() {
            self.write_add_pj(ui, pj, (i + 1) as u8);
            self.write_cara_lista(ui, pj, (i + 1) as u8);
        }
        self.write_show_message_box(ui, &format!("El personaje {nombre} fue borrado."));
    }

    // ------------------------------------------------------------------ recuperar cuenta

    fn bloqueado_recuperar(&mut self, clave: &str) -> bool {
        let ahora = self.tactual();
        match self.vinculos.intentos_recuperar.get(clave) {
            Some((n, t)) if ahora.wrapping_sub(*t) < BLOQUEO_RECUPERAR_MS => *n >= MAX_INTENTOS_RECUPERAR,
            Some(_) => {
                self.vinculos.intentos_recuperar.remove(clave);
                false
            }
            None => false,
        }
    }

    fn fallo_recuperar(&mut self, clave: String) {
        let ahora = self.tactual();
        let e = self.vinculos.intentos_recuperar.entry(clave).or_insert((0, ahora));
        if ahora.wrapping_sub(e.1) >= BLOQUEO_RECUPERAR_MS {
            *e = (0, ahora);
        }
        e.0 += 1;
    }

    /// `RECUPERAR cuenta[|respuesta|nueva]` (D-208). Contesta y cierra la conexión.
    pub fn recuperar_cuenta(&mut self, ui: i16, args: &str) {
        let cerrar = |w: &mut World, ui: i16| {
            w.flush_buffer(ui);
            w.close_socket(ui, true);
        };
        if self.en_battle() {
            self.rechazo_cuenta(ui, crate::battle::cuenta::MSG_CREAR_EN_EL_MUNDO);
            cerrar(self, ui);
            return;
        }
        if !self.opts.recuperar_cuenta {
            self.rechazo_cuenta(ui, "Para recuperar la contraseña escribile a un administrador del juego.");
            cerrar(self, ui);
            return;
        }
        let partes: Vec<&str> = args.splitn(3, '|').collect();
        let cuenta = normalize_name(partes[0]);
        let ip = format!("IP {}", self.users[ui as usize].ip);
        let k_cuenta = format!("CUENTA {cuenta}");
        if self.bloqueado_recuperar(&ip) || self.bloqueado_recuperar(&k_cuenta) {
            self.rechazo_cuenta(ui, "Demasiados intentos fallidos. Esperá 15 minutos y probá de nuevo.");
            cerrar(self, ui);
            return;
        }
        let path = self.paths.account(&cuenta);
        if cuenta.is_empty() || !crate::sociales::nombre_valido(&cuenta) || !path.is_file() {
            self.fallo_recuperar(ip);
            self.rechazo_cuenta(ui, "La cuenta no existe.");
            cerrar(self, ui);
            return;
        }
        // D-546: la respuesta secreta de las cuentas de ejemplo también es pública.
        if !self.opts.cuentas_de_ejemplo && ao_data::accounts::example_account(&self.paths, &cuenta).is_some() {
            self.rechazo_cuenta(ui, crate::tcp::MSG_CUENTA_DE_EJEMPLO);
            cerrar(self, ui);
            return;
        }
        let f = ProfileFile::load(&path);
        let respuesta = f.get(&cuenta, "Respuesta");
        let pregunta = f.get(&cuenta, "Pregunta").trim().parse::<usize>().ok().and_then(|i| PREGUNTAS.get(i).copied());
        let texto_pregunta = pregunta.map(|p| format!("Tu pregunta secreta es: {p}")).unwrap_or_else(|| "Tu cuenta tiene una pregunta secreta.".into());
        if respuesta.trim().is_empty() {
            self.rechazo_cuenta(ui, "Esta cuenta no tiene respuesta secreta. Para recuperarla escribile a un administrador del juego.");
            cerrar(self, ui);
            return;
        }
        if partes.len() < 3 {
            // Sólo la pregunta.
            self.write_show_message_box(ui, &texto_pregunta);
            cerrar(self, ui);
            return;
        }
        let (dada, nueva) = (partes[1], partes[2]);
        if !verificar_respuesta(&respuesta, dada) {
            self.fallo_recuperar(ip);
            self.fallo_recuperar(k_cuenta);
            self.append_log(
                "RecuperarCuenta.log",
                &[format!("{} FALLO cuenta {cuenta} desde {}", self.fecha_hora(), self.users[ui as usize].ip)],
            );
            self.rechazo_cuenta(ui, &format!("La respuesta secreta no es correcta. {texto_pregunta}"));
            cerrar(self, ui);
            return;
        }
        if !clave_valida(nueva) {
            self.rechazo_cuenta(ui, "La contraseña nueva no es válida (hasta 30 letras, sin espacios al principio ni al final).");
            cerrar(self, ui);
            return;
        }
        let mut f = f;
        let guardado = self.clave_para_guardar(nueva).map_err(std::io::Error::other).and_then(|c| {
            f.set(&cuenta, "Password", Some(&c));
            crate::codigos::clave_cambiada(&mut f);
            crate::claves::guardar_cuenta(&path, &f)
        });
        if let Err(e) = guardado {
            tracing::error!("No se pudo guardar la cuenta {}: {e}", path.display());
            self.rechazo_cuenta(ui, "No se pudo cambiar la contraseña. Probá más tarde.");
            cerrar(self, ui);
            return;
        }
        self.vinculos.intentos_recuperar.remove(&k_cuenta);
        self.web_cerrar_sesiones(&cuenta);
        let ip = self.users[ui as usize].ip.clone();
        self.avisar_clave(&ip, &cuenta, "con la respuesta secreta");
        self.append_log(
            "RecuperarCuenta.log",
            &[format!("{} cuenta {cuenta}: contraseña restablecida desde {}", self.fecha_hora(), self.users[ui as usize].ip)],
        );
        self.write_show_message_box(ui, &format!("La contraseña de la cuenta {cuenta} fue restablecida con éxito."));
        cerrar(self, ui);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validaciones() {
        assert!(es_comando_de_cuenta("BORRARPJ Pepe|clave"));
        assert!(es_comando_de_cuenta("recuperar CUENTA"));
        assert!(!es_comando_de_cuenta("GLOBAL hola"));
        assert!(clave_valida("nueva clave"));
        assert!(!clave_valida(" nueva"));
        assert!(!clave_valida(""));
        assert!(!clave_valida(&"x".repeat(31)));
        assert!(verificar_respuesta("Buenos Aires", "  buenos aires "));
        assert!(!verificar_respuesta("Buenos Aires", "Rosario"));
        assert!(!verificar_respuesta("", ""));
    }
}

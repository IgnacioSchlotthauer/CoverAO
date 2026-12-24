//! Entrada al battle con la cuenta del mundo (D-483) y nombres sin repetir entre los dos
//! servidores (D-484). De los archivos del mundo sólo se lee.

use crate::world::World;
use ao_data::accounts::{create_account, is_pj_of_account, normalize_name, MASTER_PASSWORD};
use ao_data::paths::DataPaths;
use ao_data::server_ini::{es_gm, GmList};
use ao_protocol::{PaqueteExtra, ServerPacket};
use vb6compat::ini::{IniReader, ProfileFile};
use vb6compat::strings::cbyte_str;
use vb6compat::{VbError, VbResult};

/// Lo que se le contesta al `.exe` de 2015 y a un cliente nuevo sin actualizar (D3).
pub const MSG_CLIENTE_VIEJO: &str = "El Battle se juega con el cliente nuevo, actualizado a la última versión.";
/// Las cuentas son las del mundo.
pub const MSG_CREAR_EN_EL_MUNDO: &str =
    "Las cuentas se crean y se recuperan en el Mundo. Elegí Mundo en la pantalla de entrada, creá la cuenta y volvé al Battle con ella.";

/// Un nombre de cuenta que no se sale de la carpeta `Cuentas/`.
fn cuenta_valida(name: &str) -> bool {
    !name.is_empty() && !name.contains(['/', '\\', ':', '\0']) && !name.starts_with('.')
}

/// ¿El personaje `nombre` existe en `paths` y es de otra cuenta que `cuenta`?
fn es_de_otra_cuenta(paths: &DataPaths, nombre: &str, cuenta: &str) -> bool {
    if !paths.charfile(nombre).is_file() {
        return false;
    }
    let cuenta = normalize_name(cuenta);
    !(cuenta_valida(&cuenta)
        && paths.account(&cuenta).is_file()
        && is_pj_of_account(paths, nombre, &cuenta).unwrap_or(false))
}

impl World {
    /// Después del saludo del cliente nuevo: avisa que esto es el battle.
    pub fn battle_al_saludar(&mut self, ui: i16) {
        if self.en_battle() {
            self.battle_extra(ui, &PaqueteExtra::ModoBattle);
        }
    }

    /// ¿El cliente de esta conexión puede jugar el battle? Si no, le dice por qué y corta. Se
    /// llama con el primer paquete que no es el saludo.
    pub fn battle_cliente_aceptado(&mut self, ui: i16) -> bool {
        let Some(b) = &self.battle else { return true };
        let u = &self.users[ui as usize];
        if u.cliente_nuevo && u.cliente_nuevo_version >= b.opciones.cliente_minimo {
            return true;
        }
        self.fail_login(ui, MSG_CLIENTE_VIEJO);
        false
    }

    /// Un paquete extra del battle, si el cliente lo entiende.
    pub(crate) fn battle_extra(&mut self, ui: i16, p: &PaqueteExtra) {
        let u = &self.users[ui as usize];
        if u.cliente_nuevo && u.cliente_nuevo_version >= p.version_minima() {
            self.write_raw(ui, &p.bytes());
        }
    }

    /// `ConectarCuenta` del battle: la contraseña se compara con la cuenta **del mundo** y la
    /// lista de personajes es la propia (`Cuentas/` del battle, sin contraseña).
    pub(crate) fn battle_conectar_cuenta(&mut self, ui: i16, name: &str, pass: &str) -> VbResult<()> {
        let name = normalize_name(name);
        let Some(b) = &self.battle else { return Ok(()) };
        if !cuenta_valida(&name) || !b.mundo.account(&name).is_file() {
            self.fail_login(ui, "La cuenta no existe. Las cuentas se crean en el Mundo.");
            return Ok(());
        }
        let password = self.clave_de_cuenta(&name);
        // `reconectar_cuenta` (volver al panel con /SALIR) usa la maestra desde adentro; a los
        // clientes nunca se les acepta (`apagar_opciones`).
        let interna = self.opts.master_password && pass == MASTER_PASSWORD;
        if (password.is_empty() || pass != password) && !interna {
            self.fail_login(ui, "Contraseña incorrecta.");
            return Ok(());
        }
        if !self.paths.account(&name).is_file() {
            create_account(&self.paths, &name, "", "", "", 0).map_err(|_| VbError::FileNotFound)?;
        }
        let leer = IniReader::load(&self.paths.account(&name)).map_err(|_| VbError::FileNotFound)?;
        let num_pjs = cbyte_str(&leer.get_value("PJS", "NumPjs"))?;
        self.users[ui as usize].cuenta_autenticada = Some(name);
        self.write(ui, &ServerPacket::ShowAccount);
        for i in 1..=num_pjs {
            let pj = leer.get_value("PJS", &format!("PJ{i}"));
            self.write_add_pj(ui, &pj, i);
        }
        self.flush_buffer(ui);
        Ok(())
    }

    /// La contraseña de la cuenta: en el battle, la del mundo.
    pub(crate) fn clave_de_cuenta(&self, cuenta: &str) -> String {
        let path = match &self.battle {
            Some(b) => b.mundo.account(cuenta),
            None => self.paths.account(cuenta),
        };
        ProfileFile::load(&path).get(cuenta, "Password")
    }

    /// `false` si no se sabe la IP o está en `[battle] ip_sin_control`.
    pub(super) fn battle_ip_controlada(&self, ip: &str) -> bool {
        !ip.is_empty() && self.battle.as_ref().is_some_and(|b| !b.opciones.ip_sin_control.iter().any(|x| x.trim() == ip))
    }

    /// Una sola sesión de batalla por cuenta y, con `un_personaje_por_ip`, por IP.
    pub(crate) fn battle_puede_entrar(&mut self, ui: i16, name: &str, account: &str) -> bool {
        let Some(b) = &self.battle else { return true };
        let cuenta = normalize_name(account);
        let ip = self.users[ui as usize].ip.clone();
        let por_ip = b.opciones.un_personaje_por_ip && self.battle_ip_controlada(&ip);
        // El mismo personaje lo atiende `check_for_same_name`, que saca al que quedó colgado.
        let otro = |u: &crate::user::User| u.flags.user_logged && !u.name.eq_ignore_ascii_case(name);
        let motivo = self.users[1..].iter().enumerate().find_map(|(i, u)| {
            if i as i16 + 1 == ui || !otro(u) {
                None
            } else if normalize_name(&u.account) == cuenta {
                Some("Ya hay otro personaje de batalla de tu cuenta conectado.")
            } else if por_ip && u.ip == ip {
                Some("Ya hay un personaje de batalla conectado desde tu conexión.")
            } else {
                None
            }
        });
        if let Some(m) = motivo {
            self.fail_login(ui, m);
        }
        motivo.is_none()
    }

    /// En el **battle**: por qué no se puede usar `nombre` (D-484), o `None`.
    pub(crate) fn battle_nombre_rechazado(&self, nombre: &str, cuenta: &str) -> Option<&'static str> {
        let b = self.battle.as_ref()?;
        if es_de_otra_cuenta(&b.mundo, nombre, cuenta) {
            return Some("Ese nombre lo usa un personaje del Mundo de otra cuenta.");
        }
        // Los permisos del staff van por nombre (Server.ini): sólo los hereda el dueño del
        // personaje del mundo.
        let ini = self.paths.state_read("Server.ini");
        let del_staff = [GmList::Admin, GmList::Dios, GmList::SemiDios, GmList::Consejero, GmList::RolesMaster]
            .into_iter()
            .any(|l| es_gm(&ini, l, nombre));
        (del_staff && !b.mundo.charfile(nombre).is_file()).then_some("Ese nombre está reservado.")
    }

    /// En el **mundo** con `[compat] nombres_battle`: ¿`nombre` es de un personaje de batalla
    /// de otra cuenta (D-484)?
    pub(crate) fn nombre_de_battle_ajeno(&self, nombre: &str, cuenta: &str) -> bool {
        match &self.opts.nombres_battle {
            Some(d) if !self.en_battle() => es_de_otra_cuenta(&DataPaths::new(d, d), nombre, cuenta),
            _ => false,
        }
    }
}

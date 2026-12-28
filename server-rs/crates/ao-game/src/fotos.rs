//! D-554: el jugador hace su cara (`caras.rs`) con una foto, sin pasar por el staff.
//!
//! La foto llega en un sobre cifrado ([`ao_protocol::foto`]) y queda en `Fotos/<compra>-<n>.foto`, de donde la toma
//! el servicio que la dibuja con PixelLab (`server-rs/fotos/servicio.py`, aparte porque tarda más de un minuto). El
//! servicio deja `<compra>-<n>.cara` o `<compra>-<n>.error` (qué decirle al jugador) y borra la foto. Mientras
//! funciona toca `Fotos/servicio`: sin eso, la cara la sigue haciendo el staff.
//!
//! Cada compra trae [`INTENTOS`] dibujos y se elige uno. Lo que falla no gasta un intento.

use crate::caras::CaraPropia;
use crate::send::{console_msg, font, SendTarget};
use crate::world::World;
use ao_creditos::Compra;
use ao_data::tienda::Tipo;
use ao_protocol::cara::{self, Cara};
use ao_protocol::extra::VERSION_FOTO;
use ao_protocol::foto::{estado, INTENTOS, LARGO, MAX_PEDAZOS};
use ao_protocol::PaqueteExtra;
use std::path::PathBuf;
use std::time::Duration;

/// Sin noticias del servicio por más de esto, no está.
const LATIDO: Duration = Duration::from_secs(90);
/// Lo que se espera un dibujo.
const ESPERA: Duration = Duration::from_secs(15 * 60);
/// Fotos por día y por compra, contando las que no sirvieron.
const POR_DIA: u8 = 8;
/// Las fotos que nadie dibujó (se cayó el servicio) se borran.
const GUARDADA: Duration = Duration::from_secs(3600);
const NO_SE_PUDO: &str = "No se pudo dibujar tu foto. No perdiste el intento: probá de nuevo en un rato.";

/// Lo de cada personaje conectado.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EstadoFoto {
    /// Los pedazos del sobre que está llegando.
    subida: Vec<u8>,
    pedazos: usize,
    /// Compra e intento que se está dibujando.
    dibujando: Option<(i64, u8)>,
}

/// La foto como la lee el servicio: marca, raza (`RAZAS` de `fotos/dibujar.py`) y los píxeles.
fn archivo_foto(raza: u8, foto: &[u8]) -> Vec<u8> {
    [b"FOTO1", &[raza][..], foto].concat()
}

impl World {
    fn ruta_foto(&self, compra: i64, n: u8, ext: &str) -> PathBuf {
        self.paths.save(&format!("Fotos/{compra}-{n}.{ext}"))
    }

    /// ¿Hace menos de `cuanto` que se escribió?
    fn es_reciente(p: &std::path::Path, cuanto: Duration) -> bool {
        // Con la hora un poco adelantada también es reciente.
        std::fs::metadata(p).and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|e| e < cuanto) || t > std::time::SystemTime::now())
    }

    /// ¿Está el servicio que las dibuja?
    pub(crate) fn hay_servicio_de_fotos(&self) -> bool {
        self.premium.libro.is_some() && Self::es_reciente(&self.paths.save("Fotos/servicio"), LATIDO)
    }

    fn entiende_foto(&self, ui: i16) -> bool {
        let u = &self.users[ui as usize];
        u.cliente_nuevo && u.cliente_nuevo_version >= VERSION_FOTO
    }

    /// La compra de `compras` que espera la cara de `nombre`: la suya o la de un personaje que ya no está en la
    /// cuenta (se borró, o se vendió).
    pub(crate) fn foto_sin_hacer<'a>(&self, compras: &'a [Compra], nombre: &str) -> Option<&'a Compra> {
        let mut v = compras.iter().filter(|c| c.tipo == Tipo::Foto.texto() && !c.devuelta && !c.usada);
        v.clone().find(|c| c.personaje.eq_ignore_ascii_case(nombre)).or_else(|| v.find(|c| !self.personajes_de_cuenta(&c.cuenta).iter().any(|p| p.eq_ignore_ascii_case(&c.personaje))))
    }

    fn mi_foto(&mut self, ui: i16) -> Option<i64> {
        let (cuenta, nombre) = (self.cuenta_de_usuario(ui), self.users[ui as usize].name.clone());
        let compras = self.con_libro(|l| l.compras(&cuenta))?;
        self.foto_sin_hacer(&compras, &nombre).map(|c| c.id)
    }

    /// Cuántos dibujos tiene hechos la compra.
    fn dibujos_de(&self, compra: i64) -> u8 {
        (1..=INTENTOS).take_while(|&n| self.ruta_foto(compra, n, "cara").is_file()).count() as u8
    }

    /// ¿Ya se gastó algo en dibujarla? Entonces no se devuelve.
    pub(crate) fn foto_empezada(&self, compra: i64) -> bool {
        self.dibujos_de(compra) > 0 || self.ruta_foto(compra, 1, "foto").is_file()
    }

    /// No deja fotos olvidadas en el disco.
    pub(crate) fn fotos_limpiar(&self) {
        for p in std::fs::read_dir(self.paths.save("Fotos")).into_iter().flatten().flatten().map(|e| e.path()) {
            if p.extension().is_some_and(|x| x == "foto" || x == "llegando") && !Self::es_reciente(&p, GUARDADA) {
                let _ = std::fs::remove_file(&p);
            }
        }
    }

    /// Lo que el servicio dejó para decirle al jugador, una sola vez.
    fn foto_error(&self, compra: i64, n: u8) -> Option<String> {
        let p = self.ruta_foto(compra, n, "error");
        let b = std::fs::read(&p).ok()?;
        let _ = std::fs::remove_file(&p);
        let _ = std::fs::remove_file(self.ruta_foto(compra, n, "foto"));
        let m = crate::sociales::limpiar_texto(String::from_utf8_lossy(&b).trim(), 200);
        Some(if m.is_empty() { NO_SE_PUDO.into() } else { m })
    }

    /// La compra se terminó (se eligió, la puso el staff o se devolvió).
    pub(crate) fn foto_terminada(&mut self, compra: i64) {
        for n in 1..=INTENTOS {
            for ext in ["foto", "cara", "error"] {
                let _ = std::fs::remove_file(self.ruta_foto(compra, n, ext));
            }
        }
        for u in &mut self.users {
            if u.foto.dibujando.is_some_and(|(c, _)| c == compra) {
                u.foto = EstadoFoto::default();
            }
        }
    }

    /// Le dice a `ui` cómo va su foto y le manda los dibujos que tiene para elegir.
    pub(crate) fn write_foto(&mut self, ui: i16, aviso: &str) {
        let mut aviso = aviso.to_string();
        if !self.entiende_foto(ui) || self.premium.libro.is_none() {
            return;
        }
        let servicio = self.hay_servicio_de_fotos();
        let (mut estado, mut quedan, mut dibujos) = (estado::NADA, 0, 0);
        if let Some(compra) = self.mi_foto(ui) {
            dibujos = self.dibujos_de(compra);
            quedan = INTENTOS - dibujos;
            let n = dibujos + 1;
            // El que no estaba cuando falló se entera al volver.
            if let Some(m) = self.foto_error(compra, n).filter(|_| aviso.is_empty()) {
                aviso = m;
            }
            let falta = quedan > 0 && self.ruta_foto(compra, n, "foto").is_file();
            // También al volver a entrar mientras se dibuja.
            self.users[ui as usize].foto.dibujando = falta.then_some((compra, n));
            estado = if falta { estado::DIBUJANDO } else { estado::COMPRADA };
            for k in 1..=dibujos {
                let Some(c) = std::fs::read(self.ruta_foto(compra, k, "cara")).ok().and_then(|b| Cara::de_bytes(&b).ok()) else { continue };
                let retrato = c.retrato.map(|r| r.bytes()).unwrap_or_default();
                for (parte, datos) in [(cara::CABEZA, c.cabeza.bytes()), (cara::RETRATO, retrato)] {
                    self.write_raw(ui, &PaqueteExtra::CaraDibujo { id: -(k as i32), parte, datos }.bytes());
                }
            }
        }
        self.write_raw(ui, &PaqueteExtra::CaraFoto { servicio, estado, quedan, dibujos, aviso }.bytes());
    }

    /// `FOTO ...` ([`ao_protocol::foto`]).
    pub fn comando_foto(&mut self, ui: i16, args: &str) {
        let (que, resto) = args.split_once(' ').unwrap_or((args, ""));
        match que.to_uppercase().as_str() {
            "ESTADO" => self.write_foto(ui, ""),
            "SUBIR" => {
                let Some((i, n, b)) = cara::pedazo(resto, MAX_PEDAZOS) else { return };
                if i == 0 {
                    let e = &mut self.users[ui as usize].foto;
                    (e.subida, e.pedazos) = (Vec::new(), 0);
                    // Sin esto se guardaría en memoria lo que manda cualquiera.
                    if let Err(m) = self.foto_se_puede(ui) {
                        self.write_foto(ui, &m);
                        return;
                    }
                }
                let e = &mut self.users[ui as usize].foto;
                if i != e.pedazos {
                    return;
                }
                e.subida.extend(b);
                e.pedazos += 1;
                if e.pedazos == n {
                    let sobre = std::mem::take(&mut e.subida);
                    e.pedazos = 0;
                    let aviso = self.foto_recibida(ui, &sobre).err().unwrap_or_default();
                    self.write_foto(ui, &aviso);
                }
            }
            "ELEGIR" => {
                let aviso = self.foto_elegida(ui, resto.trim().parse().unwrap_or(0)).err().unwrap_or_default();
                self.write_foto(ui, &aviso);
            }
            _ => self.info(ui, "Comando desconocido."),
        }
    }

    /// La compra y el intento para una foto nueva, o por qué no.
    fn foto_se_puede(&mut self, ui: i16) -> Result<(i64, u8), String> {
        let compra = self.mi_foto(ui).ok_or("Primero hay que comprar \u{201c}Personaje con tu foto\u{201d}.")?;
        if !self.hay_servicio_de_fotos() {
            return Err("Ahora no se pueden dibujar fotos. Probá más tarde o pasale la foto a alguien del staff.".into());
        }
        let n = self.dibujos_de(compra) + 1;
        if n > INTENTOS {
            return Err("Ya usaste tus dos fotos: elegí uno de los dibujos.".into());
        }
        if self.ruta_foto(compra, n, "foto").is_file() {
            return Err("Todavía se está dibujando la anterior.".into());
        }
        let dia = self.premium_dia();
        if self.premium.fotos_hoy.get(&compra).is_some_and(|h| *h >= (dia, POR_DIA)) {
            return Err("Ya probaste muchas fotos hoy. Seguí mañana.".into());
        }
        Ok((compra, n))
    }

    fn foto_recibida(&mut self, ui: i16, sobre: &[u8]) -> Result<(), String> {
        let u = &self.users[ui as usize];
        let raza = u.raza as u8;
        let foto = match (self.clave_servidor, u.reto) {
            (Some(k), Some(reto)) => ao_protocol::sellado::abrir(&k, &reto, sobre).filter(|f| f.len() == LARGO),
            _ => None,
        };
        let foto = foto.ok_or("La foto llegó mal. Probá de nuevo.")?;
        let (compra, n) = self.foto_se_puede(ui)?;
        let dia = self.premium_dia();
        let hoy = self.premium.fotos_hoy.entry(compra).or_default();
        *hoy = (dia, if hoy.0 == dia { hoy.1 + 1 } else { 1 });
        // Se escribe aparte y se renombra: el servicio nunca la ve a medias.
        let (lista, antes) = (self.ruta_foto(compra, n, "foto"), self.ruta_foto(compra, n, "llegando"));
        let _ = std::fs::remove_file(self.ruta_foto(compra, n, "error"));
        if let Err(e) = std::fs::write(&antes, archivo_foto(raza, &foto)).and_then(|_| std::fs::rename(&antes, &lista)) {
            let _ = std::fs::remove_file(&antes);
            tracing::error!("No se pudo dejar la foto de la compra {compra}: {e}");
            return Err(NO_SE_PUDO.into());
        }
        Ok(())
    }

    fn foto_elegida(&mut self, ui: i16, k: u8) -> Result<(), String> {
        let compra = self.mi_foto(ui).ok_or("Esa cara ya está puesta.")?;
        let c = (1..=INTENTOS).contains(&k).then(|| std::fs::read(self.ruta_foto(compra, k, "cara")).ok()).flatten();
        let c = c.and_then(|b| Cara::de_bytes(&b).ok()).ok_or("Ese dibujo no está.")?;
        let nombre = self.users[ui as usize].name.clone();
        let id = self.guardar_dibujo(&c).map_err(|e| {
            tracing::error!("No se pudo guardar la cara de {nombre}: {e}");
            "No se pudo guardar tu cara. Probá de nuevo.".to_string()
        })?;
        self.cambiar_cara(&nombre, CaraPropia { id, puesta: true, sin_casco: true });
        self.con_libro(|l| l.marcar_usada(compra));
        self.foto_terminada(compra);
        let cuenta = self.cuenta_de_usuario(ui);
        self.premium_log(&format!("{nombre} (cuenta {cuenta}) eligió su cara {id}, hecha con su foto (compra {compra})"));
        // El staff la mira y, si no corresponde, la saca.
        let m = format!("[Tienda] {nombre} se puso una cara hecha con su foto. Si no corresponde: /SACARCARA {nombre} motivo.");
        self.send_data(SendTarget::ToAdmins, 0, &console_msg(1, &m, font::GM));
        self.write_console_msg(1, ui, "¡Listo! Así te ven todos. El casco no se dibuja para que se te vea la cara, pero te defiende igual.", font::GUILD);
        self.tienda_refrescar(ui);
        Ok(())
    }

    /// Una vez por segundo: ¿terminó el dibujo?
    pub(crate) fn foto_segundo(&mut self, ui: i16) {
        let Some((compra, n)) = self.users[ui as usize].foto.dibujando else { return };
        let foto = self.ruta_foto(compra, n, "foto");
        if self.ruta_foto(compra, n, "cara").is_file() {
            self.write_console_msg(1, ui, "¡Tu cara está dibujada! Miralá en la Tienda Legión (/FOTO).", font::GUILD);
            self.write_foto(ui, "");
            self.tienda_refrescar(ui);
        } else if let Some(m) = self.foto_error(compra, n) {
            self.write_console_msg(1, ui, &m, font::GUILD);
            self.write_foto(ui, &m);
        } else if !foto.is_file() || !Self::es_reciente(&foto, ESPERA) {
            let _ = std::fs::remove_file(&foto);
            self.write_console_msg(1, ui, NO_SE_PUDO, font::GUILD);
            self.write_foto(ui, NO_SE_PUDO);
        }
    }
}

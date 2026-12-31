//! D-554: el jugador hace su cara (`caras.rs`) con una foto, sin pasar por el staff.
//!
//! La foto llega en un sobre cifrado ([`ao_protocol::foto`]) y queda en `Fotos/<compra>-<n>.foto`, de donde la toma
//! el servicio que la dibuja con PixelLab (`server-rs/fotos/servicio.py`, aparte porque tarda más de un minuto). El
//! servicio deja `<compra>-<n>.cara` o `<compra>-<n>.error` (qué decirle al jugador) y borra la foto. Mientras
//! funciona toca `Fotos/servicio`: sin eso, la cara la sigue haciendo el staff.
//!
//! Cada compra trae [`INTENTOS`] dibujos. Lo que falla no gasta un intento. Los dibujos quedan guardados: se puede cambiar
//! de uno a otro y usar los que faltan también después de elegir (D-611). Al que no le gusta ninguno le vuelven los
//! créditos, una vez cada [`ENTRE_DEVOLUCIONES`]: cada dibujo gasta PixelLab.

use crate::caras::CaraPropia;
use crate::send::{console_msg, font, SendTarget};
use crate::world::World;
use ao_creditos::Compra;
use ao_data::tienda::Tipo;
use ao_protocol::cara::{self, Cara};
use ao_protocol::extra::{VERSION_FOTO, VERSION_FOTO_ELEGIDA};
use ao_protocol::foto::{estado, INTENTOS, LARGO, MAX_PEDAZOS};
use ao_protocol::PaqueteExtra;
use std::path::PathBuf;
use std::time::Duration;

/// Sin noticias del servicio por más de esto, no está.
const LATIDO: Duration = Duration::from_secs(90);
/// Lo que se espera un dibujo.
const ESPERA: Duration = Duration::from_secs(15 * 60);
/// Fotos por día y por cuenta, contando las que no sirvieron.
const POR_DIA: u8 = 12;
/// Las fotos que nadie dibujó (se cayó el servicio) se borran.
const GUARDADA: Duration = Duration::from_secs(3600);
/// Después de devolver una ya dibujada, la próxima no se devuelve hasta que pase esto.
const ENTRE_DEVOLUCIONES: Duration = Duration::from_secs(30 * 86_400);
/// Segundos entre un cambio de dibujo y el siguiente.
const ENTRE_CAMBIOS: i64 = 5;
const NO_SE_PUDO: &str = "No se pudo dibujar tu foto. No perdiste el intento: probá de nuevo en un rato.";

/// Lo de cada personaje conectado.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EstadoFoto {
    /// Los pedazos del sobre que está llegando.
    subida: Vec<u8>,
    pedazos: usize,
    /// Compra e intento que se está dibujando.
    dibujando: Option<(i64, u8)>,
    /// Cuándo se puso el último dibujo.
    elegida: i64,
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

    /// La compra abierta de `ui` y si ya se puso alguno de sus dibujos.
    fn mi_foto(&mut self, ui: i16) -> Option<(i64, bool)> {
        let (cuenta, nombre) = (self.cuenta_de_usuario(ui), self.users[ui as usize].name.clone());
        let compras = self.con_libro(|l| l.compras(&cuenta))?;
        // La de otro que ya no está va después de los dibujos que le quedan de la suya. El cliente de antes no los puede usar.
        let entiende = self.users[ui as usize].cliente_nuevo_version >= VERSION_FOTO_ELEGIDA;
        let (nueva, elegida) = (self.foto_sin_hacer(&compras, &nombre), self.foto_elegida_de(&compras, &nombre));
        let suya = nueva.is_some_and(|c| c.personaje.eq_ignore_ascii_case(&nombre));
        let quedan = entiende && elegida.is_some_and(|c| self.dibujos_de(c.id) < INTENTOS);
        let c = if quedan && !suya { elegida } else { nueva.or(elegida) };
        c.map(|c| (c.id, c.usada))
    }

    /// La última compra de `nombre` que ya eligió y que tiene los dibujos guardados.
    pub(crate) fn foto_elegida_de<'a>(&self, compras: &'a [Compra], nombre: &str) -> Option<&'a Compra> {
        compras.iter().find(|c| c.tipo == Tipo::Foto.texto() && !c.devuelta && c.usada && c.personaje.eq_ignore_ascii_case(nombre) && self.dibujos_de(c.id) > 0)
    }

    /// Los dibujos que le faltan usar de una que ya eligió.
    pub(crate) fn foto_le_quedan(&self, compras: &[Compra], nombre: &str) -> u8 {
        self.foto_elegida_de(compras, nombre).map_or(0, |c| INTENTOS - self.dibujos_de(c.id))
    }

    /// Por qué no se puede devolver una compra de `compras`, si no se puede.
    pub(crate) fn foto_sin_vuelta(&self, compras: &[Compra], c: &Compra) -> Option<&'static str> {
        if !self.foto_empezada(c.id) {
            return None;
        }
        if (1..=INTENTOS).any(|n| self.ruta_foto(c.id, n, "foto").is_file()) {
            return Some("Tu foto se está dibujando: esperá a que termine.");
        }
        let otra = |x: &Compra| x.id != c.id && Self::es_reciente(&self.paths.save(&format!("Fotos/{}.devuelta", x.id)), ENTRE_DEVOLUCIONES);
        compras.iter().any(otra).then_some("Ya devolviste una cara dibujada hace menos de 30 días: de ésta hay que elegir un dibujo.")
    }

    /// Se devolvió: si tenía dibujos, queda anotado cuándo.
    pub(crate) fn foto_devuelta(&mut self, compra: i64) {
        if self.dibujos_de(compra) > 0 {
            if let Err(e) = std::fs::write(self.paths.save(&format!("Fotos/{compra}.devuelta")), "") {
                tracing::error!("No se pudo anotar la devolución de la compra {compra}: {e}");
            }
        }
        self.foto_terminada(compra);
    }

    /// Borra los dibujos de las compras que `nombre` ya eligió, menos los de `menos`.
    pub(crate) fn foto_olvidar(&mut self, cuenta: &str, nombre: &str, menos: i64) {
        let compras = self.con_libro(|l| l.compras(cuenta)).unwrap_or_default();
        for c in compras.iter().filter(|c| c.tipo == Tipo::Foto.texto() && c.usada && c.id != menos && c.personaje.eq_ignore_ascii_case(nombre)) {
            self.foto_terminada(c.id);
        }
    }

    /// Cuántos dibujos tiene hechos la compra.
    fn dibujos_de(&self, compra: i64) -> u8 {
        (1..=INTENTOS).take_while(|&n| self.ruta_foto(compra, n, "cara").is_file()).count() as u8
    }

    /// ¿Ya se gastó algo en dibujarla? Entonces no se devuelve.
    pub(crate) fn foto_empezada(&self, compra: i64) -> bool {
        self.dibujos_de(compra) > 0 || self.ruta_foto(compra, 1, "foto").is_file()
    }

    /// No deja fotos olvidadas en el disco, ni dibujos de personajes que ya no están en la cuenta.
    pub(crate) fn fotos_limpiar(&mut self) {
        let de_quien = |p: &std::path::Path| p.file_stem()?.to_str()?.split('-').next()?.parse::<i64>().ok();
        for p in std::fs::read_dir(self.paths.save("Fotos")).into_iter().flatten().flatten().map(|e| e.path()) {
            let sobra = match p.extension().and_then(|x| x.to_str()) {
                Some("foto" | "llegando") => !Self::es_reciente(&p, GUARDADA),
                Some("devuelta") => !Self::es_reciente(&p, ENTRE_DEVOLUCIONES),
                Some("cara") => match de_quien(&p).and_then(|id| self.con_libro(|l| l.compra(id))) {
                    Some(Some(c)) => c.devuelta || c.usada && !self.personajes_de_cuenta(&c.cuenta).iter().any(|x| x.eq_ignore_ascii_case(&c.personaje)),
                    Some(None) => true,
                    None => false,
                },
                _ => false,
            };
            if sobra {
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

    /// La compra se terminó (la puso el staff, se devolvió o se borró la cara).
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
        let entiende = self.users[ui as usize].cliente_nuevo_version >= VERSION_FOTO_ELEGIDA;
        if let Some((compra, elegida)) = self.mi_foto(ui).filter(|c| !c.1 || entiende) {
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
            estado = match (falta, elegida) {
                (true, _) => estado::DIBUJANDO,
                (_, true) => estado::ELEGIDA,
                _ => estado::COMPRADA,
            };
            if !entiende {
                // Su ventana tiene lugar para dos: el tercero lo ve al actualizarse.
                dibujos = dibujos.min(2);
                quedan = 2 - dibujos;
            }
            for k in 1..=dibujos {
                let Some(c) = std::fs::read(self.ruta_foto(compra, k, "cara")).ok().and_then(|b| Cara::de_bytes(&b).ok()) else { continue };
                let retrato = c.retrato.map(|r| r.bytes()).unwrap_or_default();
                for (parte, datos) in [(cara::CABEZA, c.cabeza.bytes()), (cara::RETRATO, retrato)] {
                    self.write_raw(ui, &PaqueteExtra::CaraDibujo { id: -(k as i32), parte, datos }.bytes());
                }
            }
        }
        if dibujos == 0 && matches!(estado, estado::NADA | estado::COMPRADA) && aviso.is_empty() && self.ya_devolvio_una(ui) {
            aviso = "Ya devolviste una cara dibujada hace menos de 30 días: ésta no se devuelve si mandás la foto.".into();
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
            "DEVOLVER" => {
                let r = match self.mi_foto(ui) {
                    Some((compra, false)) if self.dibujos_de(compra) > 0 => self.tienda_devolver(ui, compra),
                    Some((_, true)) => Err("Ya te pusiste uno de los dibujos, así que no se devuelve. Podés cambiar por otro cuando quieras.".into()),
                    _ => Err("No tenés ningún dibujo para devolver.".into()),
                };
                match r {
                    Ok(m) => {
                        self.write_console_msg(1, ui, &m, font::GUILD);
                        self.tienda_refrescar(ui);
                    }
                    Err(m) => self.write_foto(ui, &m),
                }
            }
            _ => self.info(ui, "Comando desconocido."),
        }
    }

    fn ya_devolvio_una(&mut self, ui: i16) -> bool {
        let cuenta = self.cuenta_de_usuario(ui);
        let compras = self.con_libro(|l| l.compras(&cuenta)).unwrap_or_default();
        compras.iter().any(|c| Self::es_reciente(&self.paths.save(&format!("Fotos/{}.devuelta", c.id)), ENTRE_DEVOLUCIONES))
    }

    /// La compra y el intento para una foto nueva, o por qué no.
    fn foto_se_puede(&mut self, ui: i16) -> Result<(i64, u8), String> {
        let (compra, elegida) = self.mi_foto(ui).ok_or("Primero hay que comprar \u{201c}Personaje con tu foto\u{201d}.")?;
        if !self.hay_servicio_de_fotos() {
            return Err("Ahora no se pueden dibujar fotos. Probá más tarde o pasale la foto a alguien del staff.".into());
        }
        let n = self.dibujos_de(compra) + 1;
        if n > INTENTOS {
            return Err(if elegida { "Ya usaste tus tres fotos. Para hacer más, comprala de nuevo." } else { "Ya usaste tus tres fotos: elegí uno de los dibujos." }.into());
        }
        if self.ruta_foto(compra, n, "foto").is_file() {
            return Err("Todavía se está dibujando la anterior.".into());
        }
        let (dia, cuenta) = (self.premium_dia(), self.cuenta_de_usuario(ui));
        if self.premium.fotos_hoy.get(&cuenta).is_some_and(|h| *h >= (dia, POR_DIA)) {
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
        let (dia, cuenta) = (self.premium_dia(), self.cuenta_de_usuario(ui));
        let hoy = self.premium.fotos_hoy.entry(cuenta).or_default();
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
        let (compra, _) = self.mi_foto(ui).ok_or("Esa cara ya está puesta.")?;
        let ahora = self.premium_ahora();
        if (0..ENTRE_CAMBIOS).contains(&(ahora - self.users[ui as usize].foto.elegida)) {
            return Err("Esperá unos segundos para volver a cambiarla.".into());
        }
        let c = (1..=INTENTOS).contains(&k).then(|| std::fs::read(self.ruta_foto(compra, k, "cara")).ok()).flatten();
        let c = c.and_then(|b| Cara::de_bytes(&b).ok()).ok_or("Ese dibujo no está.")?;
        let nombre = self.users[ui as usize].name.clone();
        let id = self.guardar_dibujo(&c).map_err(|e| {
            tracing::error!("No se pudo guardar la cara de {nombre}: {e}");
            "No se pudo guardar tu cara. Probá de nuevo.".to_string()
        })?;
        // Primero la compra: si se corta en el medio la vuelve a elegir, y no puede devolver una cara puesta.
        if self.con_libro(|l| l.usar_en(compra, &nombre)) != Some(true) {
            self.borrar_dibujo(id);
            return Err("No se pudo guardar tu cara. Probá de nuevo.".into());
        }
        self.cambiar_cara(&nombre, CaraPropia { id, puesta: true, sin_casco: true });
        self.users[ui as usize].foto.elegida = ahora;
        let cuenta = self.cuenta_de_usuario(ui);
        self.foto_olvidar(&cuenta, &nombre, compra);
        self.premium_log(&format!("{nombre} (cuenta {cuenta}) eligió su cara {id}, hecha con su foto (compra {compra})"));
        // El staff la mira y, si no corresponde, la saca.
        if self.premium.fotos_avisadas.insert((compra, k)) {
            let m = format!("[Tienda] {nombre} se puso una cara hecha con su foto. Si no corresponde: /SACARCARA {nombre} motivo.");
            self.send_data(SendTarget::ToAdmins, 0, &console_msg(1, &m, font::GM));
        }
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

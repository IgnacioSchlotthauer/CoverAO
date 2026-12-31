//! D-553: la cara propia, hecha con una foto. Se compra en la tienda (`Tipo::Foto`) y la pone el staff,
//! que es el que recibe la foto, la dibuja (`tools/foto_personaje.py`) y mira cómo quedó antes de que la
//! vean los demás. El servidor nunca tiene la foto: guarda el dibujo, en `Caras/<número>.cara`
//! ([`ao_protocol::cara`]), y en el charfile (`[CARA]`) qué número es y si el jugador la lleva puesta.
//!
//! Como los aspectos (`premium.rs`), no toca `Char`: a quien la entiende se le avisa aparte
//! ([`PaqueteExtra::CaraDe`]) y pide el dibujo una sola vez. El `.exe` viejo ve la cabeza de siempre. Una
//! cara nueva lleva siempre un número nuevo, así nadie se queda viendo la anterior.

use crate::send::{console_msg, font, Datos, SendTarget};
use crate::world::World;
use ao_creditos::Compra;
use ao_data::tienda::Tipo;
use ao_protocol::cara::{self, Cara};
use ao_protocol::extra::VERSION_CARA;
use ao_protocol::PaqueteExtra;
use std::path::PathBuf;
use vb6compat::ini::ProfileFile;

const SEC: &str = "CARA";
/// Dibujos que se le mandan a cada uno por segundo (los que falten los vuelve a pedir).
const POR_SEGUNDO: u8 = 10;
/// Caras que quedan en memoria.
const EN_MEMORIA: usize = 400;

/// La cara de un personaje: su número (0: no tiene), si la lleva puesta y si se dibuja sin el casco, que la
/// taparía.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CaraPropia {
    pub id: i32,
    pub puesta: bool,
    pub sin_casco: bool,
}

/// Lo de cada personaje conectado.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EstadoCara {
    pub mia: CaraPropia,
    /// La última que se avisó al área.
    enviada: i32,
    /// Dibujos que ya se le mandaron en este segundo.
    pedidas: u8,
    /// Los pedazos de una que está mandando el staff.
    subida: Vec<u8>,
    pedazos: usize,
}

fn de_charfile(f: &ProfileFile) -> CaraPropia {
    let id = f.get(SEC, "Id").trim().parse().unwrap_or(0);
    let si = |clave| id > 0 && f.get(SEC, clave).trim() != "0";
    CaraPropia { id, puesta: si("Puesta"), sin_casco: si("SinCasco") }
}

impl World {
    fn ruta_cara(&self, id: i32) -> PathBuf {
        self.paths.save(&format!("Caras/{id}.cara"))
    }

    fn entiende_cara(&self, ui: i16) -> bool {
        let u = &self.users[ui as usize];
        u.cliente_nuevo && u.cliente_nuevo_version >= VERSION_CARA
    }

    /// El dibujo de una parte, como viaja (vacío: no hay).
    fn dibujo_cara(&mut self, id: i32, parte: u8) -> Vec<u8> {
        if id <= 0 || self.premium.libro.is_none() {
            return Vec::new();
        }
        if !self.premium.caras.contains_key(&id) {
            if self.premium.caras.len() >= EN_MEMORIA {
                self.premium.caras.clear();
            }
            let c = std::fs::read(self.ruta_cara(id)).ok().and_then(|b| Cara::de_bytes(&b).ok());
            let partes = c.map(|c| [c.cabeza.bytes(), c.retrato.map(|r| r.bytes()).unwrap_or_default()]);
            self.premium.caras.insert(id, partes.unwrap_or_default());
        }
        self.premium.caras[&id].get(parte as usize).cloned().unwrap_or_default()
    }

    /// La cabeza de la cara propia que tiene puesta un personaje guardado (vacío: ninguna).
    pub(crate) fn cara_guardada(&mut self, f: &ProfileFile) -> Vec<u8> {
        let c = de_charfile(f);
        if c.puesta { self.dibujo_cara(c.id, cara::CABEZA) } else { Vec::new() }
    }

    // ------------------------------------------------------------------ entrar, guardar y verse

    pub(crate) fn cara_al_entrar(&mut self, ui: i16, f: &ProfileFile) {
        let mut mia = de_charfile(f);
        if mia.id > 0 && !self.ruta_cara(mia.id).is_file() {
            mia = CaraPropia::default();
        }
        self.users[ui as usize].cara = EstadoCara { mia, ..Default::default() };
        let v = self.cara_visible(ui);
        self.users[ui as usize].cara.enviada = v;
        self.write_cara_mia(ui);
        self.write_foto(ui, "");
    }

    /// Lo que va en `[CARA]` del charfile. `true` si cambió.
    pub(crate) fn guardar_cara(&self, ui: i16, f: &mut ProfileFile) -> bool {
        let c = self.users[ui as usize].cara.mia;
        c != de_charfile(f) && {
            poner_en_charfile(f, c);
            true
        }
    }

    fn write_cara_mia(&mut self, ui: i16) {
        if self.entiende_cara(ui) {
            let CaraPropia { id, puesta, sin_casco } = self.users[ui as usize].cara.mia;
            self.write_raw(ui, &PaqueteExtra::CaraMia { id, puesta, sin_casco }.bytes());
        }
    }

    /// La cara con que se ve `ui`: sólo mientras se ve su propia cabeza (ni muerto, ni en barca, ni
    /// transformado).
    pub(crate) fn cara_visible(&self, ui: i16) -> i32 {
        let u = &self.users[ui as usize];
        let se_ve = u.cara.mia.puesta && u.flags.muerto == 0 && u.flags.metamorfosis == 0 && u.ch.head > 0 && u.ch.head == u.orig_char.head;
        if se_ve { u.cara.mia.id } else { 0 }
    }

    /// ¿Se dibuja sin el casco, para que se le vea la cara? Es sólo el dibujo: la defensa sigue.
    pub(crate) fn cara_sin_casco(&self, ui: i16) -> bool {
        self.users[ui as usize].cara.mia.sin_casco && self.cara_visible(ui) > 0
    }

    /// Si `ui` se ve distinto que la última vez, avisa al área.
    pub(crate) fn cara_revisar(&mut self, ui: i16) {
        let u = &self.users[ui as usize];
        let (id, char_index) = (self.cara_visible(ui), u.ch.char_index);
        if id == u.cara.enviada || char_index == 0 {
            return;
        }
        self.users[ui as usize].cara.enviada = id;
        let b = PaqueteExtra::CaraDe { char_index, id }.bytes();
        self.send_datos(SendTarget::ToPCArea, ui, Datos::PorVersion { version: VERSION_CARA, nuevo: &b, viejo: &[] });
    }

    /// A `para`, que acaba de recibir el `CharacterCreate` de `ui`.
    pub(crate) fn write_cara(&mut self, para: i16, ui: i16) {
        let id = self.cara_visible(ui);
        if id > 0 && self.entiende_cara(para) {
            let char_index = self.users[ui as usize].ch.char_index;
            self.write_raw(para, &PaqueteExtra::CaraDe { char_index, id }.bytes());
        }
    }

    /// En la lista de personajes de la cuenta: el dibujo va junto, porque ahí todavía no se puede pedir.
    pub(crate) fn write_cara_lista(&mut self, ui: i16, nombre: &str, lugar: u8) {
        if self.premium.libro.is_none() || !self.entiende_cara(ui) {
            return;
        }
        let f = ProfileFile::load(&self.paths.charfile(nombre));
        let c = de_charfile(&f);
        // El que salió muerto o en barca no muestra su cabeza (`AddPJ` trae la guardada).
        let datos = if c.puesta { self.dibujo_cara(c.id, cara::CABEZA) } else { Vec::new() };
        if !datos.is_empty() {
            self.write_raw(ui, &PaqueteExtra::CaraDibujo { id: c.id, parte: cara::CABEZA, datos }.bytes());
            self.write_raw(ui, &PaqueteExtra::CaraDe { char_index: -(lugar as i16), id: c.id }.bytes());
        }
    }

    pub(crate) fn cara_segundo(&mut self, ui: i16) {
        self.users[ui as usize].cara.pedidas = 0;
        self.foto_segundo(ui);
        self.cara_revisar(ui);
    }

    // ------------------------------------------------------------------ comandos

    /// `CARA ...` ([`ao_protocol::cara`]).
    pub fn comando_cara(&mut self, ui: i16, args: &str) {
        let (que, resto) = args.split_once(' ').unwrap_or((args, ""));
        match que.to_uppercase().as_str() {
            "PEDIR" => {
                let mut a = resto.split(' ').map(|x| x.parse::<i32>().unwrap_or(-1));
                let (id, parte) = (a.next().unwrap_or(0), a.next().unwrap_or(-1));
                let e = &mut self.users[ui as usize].cara;
                if e.pedidas >= POR_SEGUNDO || !(0..=1).contains(&parte) {
                    return;
                }
                e.pedidas += 1;
                let datos = self.dibujo_cara(id, parte as u8);
                self.write_raw(ui, &PaqueteExtra::CaraDibujo { id, parte: parte as u8, datos }.bytes());
            }
            "USAR" => {
                if self.users[ui as usize].cara.mia.id == 0 {
                    return self.info(ui, "Todavía no tenés una cara propia. Se compra en la Tienda Legión (/TIENDA).");
                }
                let puesta = resto.eq_ignore_ascii_case("SI");
                self.cara_usar(ui, puesta);
                self.info(ui, if puesta { "Listo: te ven con tu cara." } else { "Listo: te ven con la cabeza del juego." });
            }
            "CASCO" if self.users[ui as usize].cara.mia.id > 0 => {
                let ver = resto.eq_ignore_ascii_case("SI");
                self.users[ui as usize].cara.mia.sin_casco = !ver;
                self.write_cara_mia(ui);
                self.aspecto_revisar(ui);
                self.info(ui, if ver { "Listo: se ve tu casco." } else { "Listo: tu casco no se ve, pero te sigue defendiendo." });
            }
            "BORRAR" if self.users[ui as usize].cara.mia.id > 0 => {
                let (cuenta, nombre) = (self.cuenta_de_usuario(ui), self.users[ui as usize].name.clone());
                self.foto_olvidar(&cuenta, &nombre, 0);
                self.cambiar_cara(&nombre, CaraPropia::default());
                self.premium_log(&format!("{nombre} (cuenta {cuenta}) borró su cara"));
                self.write_foto(ui, "");
                self.tienda_refrescar(ui);
                self.info(ui, "Listo: se borró tu cara y volviste a la cabeza del juego.");
            }
            "SUBIR" if self.premium_staff(ui) => {
                let e = &mut self.users[ui as usize].cara;
                match cara::pedazo(resto, cara::MAX_PEDAZOS) {
                    Some((i, n, b)) if i == 0 || i == e.pedazos && n > i => {
                        if i == 0 {
                            e.subida.clear();
                        }
                        e.subida.extend(b);
                        e.pedazos = i + 1;
                    }
                    _ => (e.subida, e.pedazos) = (Vec::new(), 0),
                }
            }
            "PONER" if self.premium_staff(ui) => self.staff_poner_cara(ui, resto.trim()),
            "PENDIENTES" if self.premium_staff(ui) => {
                let v = self.con_libro(|l| l.pendientes(&[Tipo::Foto.texto()])).unwrap_or_default();
                if v.is_empty() {
                    self.info(ui, "No hay caras para hacer.");
                }
                for c in v {
                    let f = self.premium_fecha(c.cuando);
                    self.info(ui, &format!("  {f} {} (cuenta {}), compra {}", c.personaje, c.cuenta, c.id));
                }
            }
            "SUBIR" | "PONER" | "PENDIENTES" => {} // Ya se le contestó.
            _ => self.info(ui, "Comando desconocido."),
        }
    }

    pub(crate) fn cara_usar(&mut self, ui: i16, puesta: bool) {
        let c = &mut self.users[ui as usize].cara.mia;
        if c.id > 0 && c.puesta != puesta {
            c.puesta = puesta;
            self.write_cara_mia(ui);
            self.cara_revisar(ui);
            self.aspecto_revisar(ui);
        }
    }

    /// Se compró: el staff conectado se entera.
    pub(crate) fn cara_comprada(&mut self, cuenta: &str, nombre: &str) {
        let m = format!("[Tienda] {nombre} (cuenta {cuenta}) compró su cara propia: pedile la foto. Con /CARA {nombre} se la ponés.");
        self.send_data(SendTarget::ToAdmins, 0, &console_msg(1, &m, font::GM));
    }

    /// Cambia la cara de un personaje, esté conectado o no, y borra el dibujo anterior.
    pub(crate) fn cambiar_cara(&mut self, nombre: &str, nueva: CaraPropia) {
        let t = self.usuario_conectado(nombre);
        let vieja = if t > 0 {
            let v = std::mem::replace(&mut self.users[t as usize].cara.mia, nueva);
            self.write_cara_mia(t);
            self.cara_revisar(t);
            self.aspecto_revisar(t);
            self.guardar_ahora(t);
            v
        } else {
            let p = self.paths.charfile(nombre);
            let mut f = ProfileFile::load(&p);
            let v = de_charfile(&f);
            poner_en_charfile(&mut f, nueva);
            if let Err(e) = f.save(&p) {
                tracing::error!("No se pudo guardar la cara de {nombre}: {e}");
            }
            v
        };
        self.borrar_dibujo(vieja.id);
    }

    /// El dibujo que tiene guardado un personaje que no está jugando (0: ninguno).
    pub(crate) fn cara_del_archivo(&self, nombre: &str) -> i32 {
        de_charfile(&ProfileFile::load(&self.paths.charfile(nombre))).id
    }

    pub(crate) fn borrar_dibujo(&mut self, id: i32) {
        if id > 0 {
            self.premium.caras.remove(&id);
            let _ = std::fs::remove_file(self.ruta_cara(id));
        }
    }

    /// Guarda un dibujo con un número que nunca se usó.
    pub(crate) fn guardar_dibujo(&self, c: &Cara) -> std::io::Result<i32> {
        let ultimo = self.paths.save("Caras/ultima.txt");
        std::fs::create_dir_all(self.paths.save("Caras"))?;
        let mut id = std::fs::read_to_string(&ultimo).ok().and_then(|t| t.trim().parse().ok()).unwrap_or(0) + 1;
        while self.ruta_cara(id).exists() {
            id += 1;
        }
        std::fs::write(&ultimo, id.to_string())?;
        std::fs::write(self.ruta_cara(id), c.bytes())?;
        Ok(id)
    }

    /// `CARA PONER nombre`, después de mandar los pedazos.
    fn staff_poner_cara(&mut self, ui: i16, nombre: &str) {
        let e = &mut self.users[ui as usize].cara;
        let b = std::mem::take(&mut e.subida);
        e.pedazos = 0;
        let c = match Cara::de_bytes(&b) {
            Ok(c) => c,
            Err(m) => return self.info(ui, m),
        };
        let quien = self.users[ui as usize].name.clone();
        let nombre = if nombre.eq_ignore_ascii_case("yo") { quien.clone() } else { nombre.to_string() };
        let Some(cuenta) = self.cuenta_de_personaje(&nombre).filter(|_| self.paths.charfile(&nombre).is_file()) else {
            return self.info(ui, "No encontré ese personaje en ninguna cuenta.");
        };
        let id = match self.guardar_dibujo(&c) {
            Ok(id) => id,
            Err(e) => {
                tracing::error!("No se pudo guardar la cara de {nombre}: {e}");
                return self.info(ui, "No se pudo guardar la cara.");
            }
        };
        self.cambiar_cara(&nombre, CaraPropia { id, puesta: true, sin_casco: true });
        // La compra que estaba esperando: la de este personaje o, si no, otra de su cuenta.
        let mut esperan: Vec<Compra> = self.con_libro(|l| l.pendientes(&[Tipo::Foto.texto()])).unwrap_or_default();
        esperan.retain(|c| c.cuenta == cuenta);
        let compra = esperan.iter().find(|c| c.personaje.eq_ignore_ascii_case(&nombre)).or(esperan.first()).map(|c| c.id);
        let detalle = match compra {
            Some(n) => {
                self.con_libro(|l| l.usar_en(n, &nombre));
                self.foto_terminada(n);
                // Los de antes ya no: ponerse uno borraría la que se acaba de hacer.
                self.foto_olvidar(&cuenta, &nombre, n);
                format!("compra {n}")
            }
            None => "sin compra: queda de regalo".into(),
        };
        let linea = format!("{quien} le puso la cara {id} a {nombre} (cuenta {cuenta}, {detalle})");
        self.premium_log(&linea);
        self.log_gm(&quien, &linea);
        self.info(ui, &format!("Listo: {nombre} ya tiene su cara ({detalle})."));
        let t = self.usuario_conectado(&nombre);
        if t > 0 {
            self.write_foto(t, "");
            self.write_console_msg(1, t, "¡Tu cara ya está! Así te ven todos. Te la sacás y te la ponés desde la Tienda Legión, en Tu cara.", font::GUILD);
        }
    }

    /// `/SACARCARA nombre motivo`.
    pub fn staff_sacar_cara(&mut self, ui: i16, args: &str) {
        if !self.premium_staff(ui) {
            return;
        }
        let quien = self.users[ui as usize].name.clone();
        // El nombre puede tener espacios: el más largo que exista.
        let p: Vec<&str> = args.split_whitespace().collect();
        let hallado = (1..=p.len()).rev().find_map(|n| {
            let nombre = if n == 1 && p[0].eq_ignore_ascii_case("yo") { quien.clone() } else { p[..n].join(" ") };
            (crate::sociales::nombre_valido(&nombre) && self.paths.charfile(&nombre).is_file()).then(|| (nombre, p[n..].join(" ")))
        });
        let Some((nombre, motivo)) = hallado.filter(|x| !x.1.is_empty()) else {
            return self.info(ui, "Va así: /SACARCARA nombre motivo.");
        };
        let t = self.usuario_conectado(&nombre);
        let tiene = if t > 0 { self.users[t as usize].cara.mia } else { de_charfile(&ProfileFile::load(&self.paths.charfile(&nombre))) };
        if tiene.id == 0 {
            return self.info(ui, &format!("{nombre} no tiene una cara propia."));
        }
        // Los dibujos también: si no, se la volvería a poner.
        if let Some(cuenta) = self.cuenta_de_personaje(&nombre) {
            self.foto_olvidar(&cuenta, &nombre, 0);
        }
        self.cambiar_cara(&nombre, CaraPropia::default());
        if t > 0 {
            self.write_foto(t, "");
        }
        let motivo = crate::sociales::limpiar_texto(&motivo, 120);
        let linea = format!("{quien} le sacó la cara {} a {nombre}: {motivo}", tiene.id);
        self.premium_log(&linea);
        self.log_gm(&quien, &linea);
        self.info(ui, &format!("Listo: {nombre} volvió a la cabeza del juego. Si corresponde devolverle los créditos, el número de compra sale en /CREDITOS {nombre}."));
        if t > 0 {
            self.write_console_msg(1, t, &format!("Te sacaron la cara propia: {motivo}."), font::GUILD);
        }
    }

    /// Se borró el personaje: su dibujo también. `chr`: dónde quedó el charfile.
    pub(crate) fn cara_borrada(&mut self, chr: &std::path::Path) {
        let c = de_charfile(&ProfileFile::load(chr));
        self.borrar_dibujo(c.id);
    }
}

pub(crate) fn sin_cara(f: &mut ProfileFile) {
    poner_en_charfile(f, CaraPropia::default());
}

fn poner_en_charfile(f: &mut ProfileFile, c: CaraPropia) {
    let id = c.id.to_string();
    f.set(SEC, "Id", (c.id > 0).then_some(id.as_str()));
    f.set(SEC, "Puesta", (c.id > 0).then_some(if c.puesta { "1" } else { "0" }));
    f.set(SEC, "SinCasco", (c.id > 0).then_some(if c.sin_casco { "1" } else { "0" }));
}

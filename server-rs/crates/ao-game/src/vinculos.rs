//! Amigos (D-205) y casamiento (D-206) de CoverAO V0.9, que el VB6 de este repo no tiene.
//!
//! **Amigos** (V0.9 `HandleAddAmigo`/`HandleDelAmigo`/`HandleOnAmigo`/`HandleMsgAmigo`,
//! `GameLogic.bas` `IntentarAgregarAmigo`/`ObtenerIndexAmigos`): la amistad es mutua; uno la
//! pide (`/ADDAMIGO nick`, el otro tiene que estar conectado) y el otro la acepta con
//! `/ADDAMIGO` al que se la pidió (V0.9 usaba `/FADD` y `/FACCEPT`). Hasta [`MAX_AMIGOS`] por
//! personaje, como V0.9. Cuando un amigo entra o sale del juego se avisa ("Tu amigo X entró al
//! juego.", mensajes 239/240 de V0.9); `/AMIGOS` dice quién está conectado y dónde; `/AMSG
//! texto` habla a los amigos conectados (V0.9 `/FMSG`, que acá es el chat de facción, D-175);
//! `/DELAMIGO nick` lo quita de las dos listas aunque el otro no esté. Las listas van en
//! `Amigos/<NOMBRE>.txt` de la carpeta de guardado (un nombre por línea, temporal y renombrar),
//! no en el charfile, para poder cambiar la del otro aunque esté conectado.
//!
//! **Casamiento** (V0.9 `HandleCasamiento`, `Trabajo.bas` `PuedeCasarse`, `handleDivorciar`):
//! `/CASAR nick` con un sacerdote (`NpcType = 1`) seleccionado a 5 baldosas o menos, la pareja al
//! lado, los dos vivos, de distinto género y solteros. El otro recibe la pregunta y acepta con
//! `/ACEPTO nick` (en V0.9 el cliente reenviaba `Casamiento`). Se anuncia a todos y suena el
//! casamiento (WAV 161). Beneficio, como V0.9 (`PuedeAtacar`): no se puede atacar a la pareja;
//! además la pareja aparece al hacer clic en el personaje y en el panel de amigos. `/DIVORCIO`
//! en cualquier lado, aunque la pareja no esté conectada (V0.9 fallaba). Los casamientos van en
//! `Casamientos.txt` de la carpeta de guardado (`A<TAB>B<TAB>fecha` por línea).

use std::collections::HashMap;

use crate::send::{console_msg, font, SendTarget};
use crate::sociales::{nombre_valido, NO_HABILITADO};
use crate::world::World;
use ao_data::consts::npc_type;
use ao_protocol::extra::Amigo;
use ao_protocol::PaqueteExtra;

/// Amigos por personaje (V0.9 `MAXAMIGOS`).
pub const MAX_AMIGOS: usize = 5;
/// Un pedido de amistad o una propuesta de casamiento vencen a los 2 minutos.
pub const VENCE_PEDIDO_MS: i32 = 120_000;
/// D-645: entre una pregunta y otra a personas distintas.
const ENTRE_PREGUNTAS_MS: i32 = 10_000;
/// Distancia al sacerdote para proponer casamiento (V0.9: 5).
pub const DISTANCIA_SACERDOTE: i32 = 5;
/// Distancia entre los novios (V0.9 pedía 1; 2 deja casarse en diagonal).
pub const DISTANCIA_NOVIOS: i32 = 2;
/// `snd_casamiento` de V0.9 (Declares.bas:563); el cliente trae `WAV/161.wav`.
pub const SND_CASAMIENTO: u8 = 161;
/// Largo máximo de un mensaje a los amigos.
pub const MAX_LARGO_AMSG: usize = 200;

/// Estado en memoria (las listas y los casamientos están en disco).
#[derive(Debug, Default)]
pub struct EstadoVinculos {
    /// Listas de amigos de los conectados: nombre en mayúsculas → nombres de sus amigos.
    pub listas: HashMap<String, Vec<String>>,
    /// Pedidos de amistad: destinatario en mayúsculas → (quién lo pidió, cuándo).
    pub pedidos: HashMap<String, Vec<(String, i32)>>,
    /// Casamientos: nombre en mayúsculas → nombre de la pareja.
    pub parejas: HashMap<String, String>,
    pub parejas_cargadas: bool,
    /// Propuestas de casamiento: quién propuso (mayúsculas) → (a quién, en mayúsculas; cuándo).
    pub propuestas: HashMap<String, (String, i32)>,
    /// D-645: cuándo le preguntó cada uno a cada otro ("QUIEN>A QUIEN") y a cualquiera ("QUIEN>"). La pregunta abre un cartel: se borra
    /// sólo si el otro acepta, para que nadie pueda insistir.
    pub preguntas: HashMap<String, i32>,
    /// D-646: los personajes creados hoy desde cada IP: cuántos y desde cuándo.
    pub nacidos: HashMap<String, (u32, i32)>,
    /// Intentos fallidos de recuperar cuenta (D-208): IP o cuenta → (cantidad, desde cuándo).
    pub intentos_recuperar: HashMap<String, (u32, i32)>,
    /// Contraseñas mal escritas al borrar un personaje (D-207), por conexión.
    pub fallos_borrar: HashMap<i32, u32>,
}

fn up(n: &str) -> String {
    vb6compat::strings::ucase(n.trim())
}

/// Lee una lista de amigos guardada (un nombre por línea; se ignoran las vacías y repetidas).
pub fn lista_de_texto(s: &str) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for l in s.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if !v.iter().any(|x| x.eq_ignore_ascii_case(l)) && v.len() < MAX_AMIGOS {
            v.push(l.to_string());
        }
    }
    v
}

/// Lee `Casamientos.txt`: cada línea `A<TAB>B[<TAB>fecha]`.
pub fn parejas_de_texto(s: &str) -> HashMap<String, String> {
    let mut m = HashMap::new();
    for l in s.lines() {
        let p: Vec<&str> = l.split('\t').collect();
        if p.len() >= 2 && !p[0].trim().is_empty() && !p[1].trim().is_empty() {
            m.insert(up(p[0]), p[1].trim().to_string());
            m.insert(up(p[1]), p[0].trim().to_string());
        }
    }
    m
}

/// Escribe un archivo de estado con un temporal y renombrando.
fn escribir_atomico(p: &std::path::Path, texto: &str) -> std::io::Result<()> {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = p.with_extension("tmp");
    std::fs::write(&tmp, texto)?;
    std::fs::rename(&tmp, p)
}

impl World {
    // ------------------------------------------------------------------ persistencia

    fn ruta_amigos(&self, nombre: &str) -> std::path::PathBuf {
        self.paths.save(&format!("Amigos/{}.txt", up(nombre)))
    }

    /// La lista de amigos de un personaje (de memoria si está conectado, si no del disco).
    pub fn amigos_de(&self, nombre: &str) -> Vec<String> {
        if let Some(l) = self.vinculos.listas.get(&up(nombre)) {
            return l.clone();
        }
        std::fs::read_to_string(self.ruta_amigos(nombre)).map(|s| lista_de_texto(&s)).unwrap_or_default()
    }

    /// Guarda la lista (y la actualiza en memoria si el personaje está conectado).
    pub(crate) fn guardar_amigos(&mut self, nombre: &str, lista: &[String]) -> bool {
        let p = self.ruta_amigos(nombre);
        let r = if lista.is_empty() {
            if p.exists() {
                std::fs::remove_file(&p)
            } else {
                Ok(())
            }
        } else {
            escribir_atomico(&p, &(lista.join("\r\n") + "\r\n"))
        };
        if let Err(e) = &r {
            tracing::error!("No se pudo guardar la lista de amigos {}: {e}", p.display());
            return false;
        }
        let k = up(nombre);
        if self.vinculos.listas.contains_key(&k) {
            self.vinculos.listas.insert(k, lista.to_vec());
        }
        true
    }

    /// D-516: un personaje conectado cambió de nombre. Su lista va con él y en las de los demás
    /// queda el nombre nuevo.
    pub(crate) fn amigos_renombrar(&mut self, viejo: &str, nuevo: &str) {
        let (a, b) = (self.ruta_amigos(viejo), self.ruta_amigos(nuevo));
        if let Some(l) = self.vinculos.listas.remove(&up(viejo)) {
            self.vinculos.listas.insert(up(nuevo), l);
        }
        if a.is_file() {
            if let Err(e) = std::fs::rename(&a, &b) {
                tracing::error!("No se pudo pasar la lista de amigos {}: {e}", a.display());
            }
        }
        let archivos = std::fs::read_dir(self.paths.save("Amigos")).into_iter().flatten().flatten();
        for p in archivos.map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "txt")) {
            let Some(de) = p.file_stem().map(|n| n.to_string_lossy().to_string()) else { continue };
            let mut l = self.amigos_de(&de);
            if let Some(n) = l.iter_mut().find(|n| n.eq_ignore_ascii_case(viejo)) {
                *n = nuevo.to_string();
                self.guardar_amigos(&de, &l);
            }
        }
    }

    fn cargar_parejas(&mut self) {
        if self.vinculos.parejas_cargadas {
            return;
        }
        self.vinculos.parejas_cargadas = true;
        let p = self.paths.save("Casamientos.txt");
        self.vinculos.parejas = std::fs::read_to_string(p).map(|s| parejas_de_texto(&s)).unwrap_or_default();
    }

    fn guardar_parejas(&self) -> bool {
        let mut vistas: Vec<(String, String)> = Vec::new();
        for (k, v) in &self.vinculos.parejas {
            if !vistas.iter().any(|(a, b)| up(a) == up(v) && up(b) == *k) {
                vistas.push((self.nombre_guardado(k), v.clone()));
            }
        }
        vistas.sort();
        let texto: String = vistas.iter().map(|(a, b)| format!("{a}\t{b}\r\n")).collect();
        let p = self.paths.save("Casamientos.txt");
        match escribir_atomico(&p, &texto) {
            Ok(()) => true,
            Err(e) => {
                tracing::error!("No se pudo guardar {}: {e}", p.display());
                false
            }
        }
    }

    /// D-550: un personaje casado cambió de nombre.
    pub(crate) fn parejas_renombrar(&mut self, viejo: &str, nuevo: &str) {
        self.cargar_parejas();
        let Some(otro) = self.vinculos.parejas.remove(&up(viejo)) else { return };
        self.vinculos.parejas.insert(up(&otro), nuevo.to_string());
        self.vinculos.parejas.insert(up(nuevo), otro);
        self.guardar_parejas();
    }

    /// El nombre con sus mayúsculas, tal como lo tiene guardado su pareja.
    fn nombre_guardado(&self, mayus: &str) -> String {
        self.vinculos
            .parejas
            .get(mayus)
            .and_then(|p| self.vinculos.parejas.get(&up(p)))
            .cloned()
            .unwrap_or_else(|| mayus.to_string())
    }

    /// La pareja de un personaje, si está casado (D-206).
    pub fn pareja_de(&self, nombre: &str) -> Option<String> {
        self.vinculos.parejas.get(&up(nombre)).cloned()
    }

    /// ¿Están casados entre sí? (para `PuedeAtacar`).
    pub fn son_pareja(&self, a: i16, b: i16) -> bool {
        let nb = &self.users[b as usize].name;
        self.pareja_de(&self.users[a as usize].name).is_some_and(|p| p.eq_ignore_ascii_case(nb))
    }

    // ------------------------------------------------------------------ paquetes

    fn cliente_con_amigos(&self, ui: i16) -> bool {
        let u = &self.users[ui as usize];
        u.flags.user_logged
            && u.cliente_nuevo
            && u.cliente_nuevo_version >= PaqueteExtra::OroBanco { oro: 0 }.version_minima()
    }

    /// Le manda al cliente nuevo su lista de amigos, sus pedidos y su pareja.
    pub fn enviar_lista_amigos(&mut self, ui: i16) {
        if !self.cliente_con_amigos(ui) {
            return;
        }
        let nombre = self.users[ui as usize].name.clone();
        let mut amigos = Vec::new();
        for a in self.amigos_de(&nombre) {
            let t = self.usuario_conectado(&a);
            amigos.push(if t > 0 {
                let u = &self.users[t as usize];
                let mapa = u.pos.map;
                Amigo {
                    nombre: u.name.clone(),
                    conectado: true,
                    mapa,
                    mapa_nombre: self.map_info(mapa).map(|m| m.name.trim().to_string()).unwrap_or_default(),
                    nivel: u.stats.elv,
                }
            } else {
                Amigo { nombre: a, ..Default::default() }
            });
        }
        let ahora = self.tactual();
        let pedidos = self
            .vinculos
            .pedidos
            .get(&up(&nombre))
            .map(|v| {
                v.iter()
                    .filter(|(_, t)| ahora.wrapping_sub(*t) < VENCE_PEDIDO_MS)
                    .map(|(n, _)| n.clone())
                    .collect()
            })
            .unwrap_or_default();
        let (pareja, pareja_conectada) = match self.pareja_de(&nombre) {
            Some(p) if self.opts.casamiento => {
                let c = self.usuario_conectado(&p) > 0;
                (p, c)
            }
            _ => (String::new(), false),
        };
        let p = PaqueteExtra::ListaAmigos { amigos, pedidos, pareja, pareja_conectada };
        self.write_raw(ui, &p.bytes());
    }

    /// Pregunta de sí o no al cliente nuevo; si acepta, manda `comando`.
    pub fn preguntar(&mut self, ui: i16, texto: &str, comando: &str) {
        if !self.cliente_con_amigos(ui) {
            return;
        }
        let p = PaqueteExtra::PreguntaServidor { texto: texto.into(), comando: comando.into() };
        self.write_raw(ui, &p.bytes());
    }

    // ------------------------------------------------------------------ amigos

    /// Al entrar al juego: carga la lista, avisa a los amigos conectados y le manda el panel.
    pub fn vinculos_al_entrar(&mut self, ui: i16) {
        if self.opts.casamiento || self.opts.amigos {
            self.cargar_parejas();
        }
        if !self.opts.amigos {
            if self.opts.casamiento {
                self.enviar_lista_amigos(ui);
            }
            return;
        }
        let nombre = self.users[ui as usize].name.clone();
        let lista = std::fs::read_to_string(self.ruta_amigos(&nombre)).map(|s| lista_de_texto(&s)).unwrap_or_default();
        self.vinculos.listas.insert(up(&nombre), lista.clone());
        let mut conectados = Vec::new();
        for a in &lista {
            let t = self.usuario_conectado(a);
            if t > 0 && t != ui {
                conectados.push(self.users[t as usize].name.clone());
                if self.amigos_de(a).iter().any(|x| x.eq_ignore_ascii_case(&nombre)) {
                    self.info(t, &format!("Tu amigo {nombre} entró al juego."));
                    self.enviar_lista_amigos(t);
                }
            }
        }
        if !conectados.is_empty() {
            self.info(ui, &format!("Amigos conectados: {}.", conectados.join(", ")));
        }
        self.enviar_lista_amigos(ui);
    }

    /// Al salir del juego: avisa a los amigos conectados y libera la lista.
    pub fn vinculos_al_salir(&mut self, ui: i16) {
        let nombre = self.users[ui as usize].name.clone();
        if nombre.is_empty() {
            return;
        }
        let k = up(&nombre);
        self.vinculos.propuestas.remove(&k);
        let Some(lista) = self.vinculos.listas.remove(&k) else { return };
        for a in &lista {
            let t = self.usuario_conectado(a);
            if t > 0 && t != ui && self.amigos_de(a).iter().any(|x| x.eq_ignore_ascii_case(&nombre)) {
                self.info(t, &format!("Tu amigo {nombre} salió del juego."));
                // Todavía figura conectado: se lo saca de la lista que se manda.
                self.users[ui as usize].flags.user_logged = false;
                self.enviar_lista_amigos(t);
                self.users[ui as usize].flags.user_logged = true;
            }
        }
        if let Some(v) = self.vinculos.pedidos.get_mut(&k) {
            v.clear();
        }
        self.vinculos.pedidos.retain(|_, v| {
            v.retain(|(n, _)| !n.eq_ignore_ascii_case(&nombre));
            !v.is_empty()
        });
    }

    /// `/AMIGOS` (V0.9 `/FLIST`, `HandleOnAmigo`): quién está conectado y dónde.
    pub fn listar_amigos(&mut self, ui: i16) {
        if !self.opts.amigos {
            self.info(ui, NO_HABILITADO);
            return;
        }
        let nombre = self.users[ui as usize].name.clone();
        let lista = self.amigos_de(&nombre);
        if lista.is_empty() {
            self.info(ui, "Tu lista de amigos está vacía. Agregá uno con /ADDAMIGO NICK.");
        } else {
            let partes: Vec<String> = lista
                .iter()
                .map(|a| {
                    let t = self.usuario_conectado(a);
                    if t > 0 {
                        let m = self.users[t as usize].pos.map;
                        let mapa = self.map_info(m).map(|x| x.name.trim().to_string()).unwrap_or_default();
                        format!("{} (conectado, {mapa})", self.users[t as usize].name)
                    } else {
                        format!("{a} (desconectado)")
                    }
                })
                .collect();
            self.info(ui, &format!("Amigos ({}/{MAX_AMIGOS}): {}.", lista.len(), partes.join(", ")));
        }
        self.enviar_lista_amigos(ui);
    }

    /// D-645: `yo` quiere preguntarle algo a `otro`. Si se lo preguntó hace poco, o a cualquiera hace un momento, qué contestarle; si no,
    /// lo anota.
    fn pregunta_repetida(&mut self, yo: &str, otro: &str) -> Option<String> {
        let ahora = self.tactual();
        let hace = |v: &HashMap<String, i32>, k: &str| v.get(k).map(|t| ahora.wrapping_sub(*t)).filter(|t| *t >= 0);
        let (a_el, a_todos) = (format!("{}>{}", up(yo), up(otro)), format!("{}>", up(yo)));
        let p = &mut self.vinculos.preguntas;
        if hace(p, &a_el).is_some_and(|t| t < VENCE_PEDIDO_MS) {
            return Some(format!("Ya le preguntaste a {otro}. Esperá su respuesta."));
        }
        if hace(p, &a_todos).is_some_and(|t| t < ENTRE_PREGUNTAS_MS) {
            return Some("Esperá unos segundos antes de preguntarle a otro.".into());
        }
        p.retain(|_, t| (0..VENCE_PEDIDO_MS).contains(&ahora.wrapping_sub(*t)));
        p.insert(a_el, ahora);
        p.insert(a_todos, ahora);
        None
    }

    /// `/ADDAMIGO nick`: pide la amistad o acepta la que el otro pidió (V0.9 `/FADD`, `/FACCEPT`).
    pub fn agregar_amigo(&mut self, ui: i16, nick: &str) {
        if !self.opts.amigos {
            self.info(ui, NO_HABILITADO);
            return;
        }
        let nick = nick.trim().replace('+', " ");
        if nick.is_empty() {
            self.info(ui, "Utilizá /ADDAMIGO NICK.");
            return;
        }
        let yo = self.users[ui as usize].name.clone();
        if nick.eq_ignore_ascii_case(&yo) {
            self.info(ui, "No podés agregarte a tu propia lista de amigos.");
            return;
        }
        let t = self.usuario_conectado(&nick);
        if t <= 0 {
            self.info(ui, "El usuario no está conectado: tiene que estar en el juego para aceptarte.");
            return;
        }
        let otro = self.users[t as usize].name.clone();
        let mias = self.amigos_de(&yo);
        if mias.iter().any(|x| x.eq_ignore_ascii_case(&otro)) {
            self.info(ui, &format!("{otro} ya está en tu lista de amigos."));
            return;
        }
        if mias.len() >= MAX_AMIGOS {
            self.info(ui, &format!("Tu lista de amigos está llena ({MAX_AMIGOS})."));
            return;
        }
        let suyas = self.amigos_de(&otro);
        if suyas.len() >= MAX_AMIGOS {
            self.info(ui, &format!("La lista de amigos de {otro} está llena."));
            return;
        }
        let ahora = self.tactual();
        let k_yo = up(&yo);
        // ¿El otro me lo había pedido? Entonces es aceptar.
        let pedido = self
            .vinculos
            .pedidos
            .get(&k_yo)
            .is_some_and(|v| v.iter().any(|(n, tt)| n.eq_ignore_ascii_case(&otro) && ahora.wrapping_sub(*tt) < VENCE_PEDIDO_MS));
        if pedido {
            if let Some(v) = self.vinculos.pedidos.get_mut(&k_yo) {
                v.retain(|(n, _)| !n.eq_ignore_ascii_case(&otro));
            }
            let mut a = mias;
            a.push(otro.clone());
            let mut b = suyas;
            b.push(yo.clone());
            if !self.guardar_amigos(&yo, &a) || !self.guardar_amigos(&otro, &b) {
                self.info(ui, "No se pudo guardar la lista de amigos. Probá más tarde.");
                return;
            }
            self.vinculos.preguntas.remove(&format!("{}>{k_yo}", up(&otro)));
            self.info(ui, &format!("{otro} ahora es tu amigo."));
            self.info(t, &format!("{yo} aceptó tu pedido: ahora es tu amigo."));
            self.enviar_lista_amigos(ui);
            self.enviar_lista_amigos(t);
            return;
        }
        if let Some(m) = self.pregunta_repetida(&yo, &otro) {
            self.info(ui, &m);
            return;
        }
        let k_otro = up(&otro);
        let v = self.vinculos.pedidos.entry(k_otro).or_default();
        v.retain(|(n, tt)| !n.eq_ignore_ascii_case(&yo) && ahora.wrapping_sub(*tt) < VENCE_PEDIDO_MS);
        v.push((yo.clone(), ahora));
        self.info(ui, &format!("Le pediste a {otro} que sea tu amigo. Esperá su confirmación."));
        self.info(t, &format!("{yo} quiere agregarte a su lista de amigos. Para aceptarlo escribí /ADDAMIGO {yo}."));
        self.preguntar(t, &format!("{yo} quiere agregarte a su lista de amigos. ¿Aceptás?"), &format!("ADDAMIGO {yo}"));
        self.enviar_lista_amigos(t);
    }

    /// `/DELAMIGO nick` (V0.9 `/FDEL`, `HandleDelAmigo`, `delAmigoOfli`): de las dos listas.
    pub fn quitar_amigo(&mut self, ui: i16, nick: &str) {
        if !self.opts.amigos {
            self.info(ui, NO_HABILITADO);
            return;
        }
        let nick = nick.trim().replace('+', " ");
        let yo = self.users[ui as usize].name.clone();
        let mias = self.amigos_de(&yo);
        // También se rechaza un pedido pendiente con /DELAMIGO.
        let k_yo = up(&yo);
        let mut rechazo = false;
        if let Some(v) = self.vinculos.pedidos.get_mut(&k_yo) {
            let antes = v.len();
            v.retain(|(n, _)| !n.eq_ignore_ascii_case(&nick));
            rechazo = v.len() != antes;
        }
        let Some(i) = mias.iter().position(|x| x.eq_ignore_ascii_case(&nick)) else {
            if rechazo {
                self.info(ui, &format!("Rechazaste el pedido de amistad de {nick}."));
                let t = self.usuario_conectado(&nick);
                if t > 0 {
                    self.info(t, &format!("{yo} rechazó tu pedido de amistad."));
                }
                self.enviar_lista_amigos(ui);
            } else {
                self.info(ui, &format!("{nick} no está en tu lista de amigos."));
            }
            return;
        };
        let otro = mias[i].clone();
        let mut a = mias;
        a.remove(i);
        let mut b = self.amigos_de(&otro);
        b.retain(|x| !x.eq_ignore_ascii_case(&yo));
        if !self.guardar_amigos(&yo, &a) || (nombre_valido(&otro) && !self.guardar_amigos(&otro, &b)) {
            self.info(ui, "No se pudo guardar la lista de amigos. Probá más tarde.");
            return;
        }
        self.info(ui, &format!("{otro} fue quitado de tu lista de amigos."));
        let t = self.usuario_conectado(&otro);
        if t > 0 {
            self.info(t, &format!("{yo} te quitó de su lista de amigos."));
            self.enviar_lista_amigos(t);
        }
        self.enviar_lista_amigos(ui);
    }

    /// `/AMSG texto` (V0.9 `/FMSG`, `HandleMsgAmigo`): a los amigos conectados.
    pub fn mensaje_amigos(&mut self, ui: i16, texto: &str) {
        if !self.opts.amigos {
            self.info(ui, NO_HABILITADO);
            return;
        }
        let texto = crate::sociales::limpiar_texto(texto, MAX_LARGO_AMSG);
        if texto.is_empty() {
            self.info(ui, "Escribí un mensaje: /AMSG TEXTO.");
            return;
        }
        let yo = self.users[ui as usize].name.clone();
        let m = format!("[Amigos] {yo}: {texto}");
        let mut alguno = false;
        for a in self.amigos_de(&yo) {
            let t = self.usuario_conectado(&a);
            if t > 0 {
                self.write_console_msg(1, t, &m, font::GUILDMSG);
                alguno = true;
            }
        }
        if alguno {
            self.write_console_msg(1, ui, &m, font::GUILDMSG);
        } else {
            self.info(ui, "Ninguno de tus amigos está conectado.");
        }
    }

    /// Saca a un personaje borrado de las listas de sus amigos y lo divorcia (D-207).
    pub fn vinculos_olvidar(&mut self, nombre: &str, que_paso: &str) {
        for a in self.amigos_de(nombre) {
            let mut l = self.amigos_de(&a);
            let antes = l.len();
            l.retain(|x| !x.eq_ignore_ascii_case(nombre));
            if l.len() != antes {
                self.guardar_amigos(&a, &l);
                let t = self.usuario_conectado(&a);
                if t > 0 {
                    self.enviar_lista_amigos(t);
                }
            }
        }
        self.cargar_parejas();
        if let Some(p) = self.vinculos.parejas.remove(&up(nombre)) {
            self.vinculos.parejas.remove(&up(&p));
            self.guardar_parejas();
            let t = self.usuario_conectado(&p);
            if t > 0 {
                self.info(t, &format!("{nombre} {que_paso}: ya no estás casado."));
                self.enviar_lista_amigos(t);
            }
        }
    }

    // ------------------------------------------------------------------ casamiento

    /// Chequeos de los novios comunes a `/CASAR` y `/ACEPTO`. `true` si se pueden casar.
    fn pueden_casarse(&mut self, ui: i16, t: i16) -> bool {
        let (yo, otro) = (&self.users[ui as usize], &self.users[t as usize]);
        if yo.flags.muerto == 1 {
            self.info(ui, "¡¡Estás muerto!!");
            return false;
        }
        if otro.flags.muerto == 1 {
            self.info(ui, "El usuario está muerto.");
            return false;
        }
        if ui == t {
            self.info(ui, "¡No podés casarte con vos mismo!");
            return false;
        }
        if yo.genero == otro.genero {
            self.info(ui, "No podés casarte con un usuario de tu mismo género.");
            return false;
        }
        if yo.pos.map != otro.pos.map || crate::inv::distancia(yo.pos, otro.pos) > DISTANCIA_NOVIOS {
            self.info(ui, "Tienen que estar uno al lado del otro.");
            return false;
        }
        let (n1, n2) = (yo.name.clone(), otro.name.clone());
        if self.pareja_de(&n1).is_some() {
            self.info(ui, "Ya estás casado.");
            return false;
        }
        if self.pareja_de(&n2).is_some() {
            self.info(ui, &format!("¡{n2} ya está casado!"));
            return false;
        }
        true
    }

    /// `/CASAR nick` (V0.9 `PuedeCasarse`): la propuesta, frente a un sacerdote.
    pub fn casar(&mut self, ui: i16, nick: &str) {
        if !self.opts.casamiento {
            self.info(ui, NO_HABILITADO);
            return;
        }
        self.cargar_parejas();
        let nick = nick.trim().replace('+', " ");
        if nick.is_empty() {
            self.info(ui, "Utilizá /CASAR NICK frente a un sacerdote, con tu pareja al lado.");
            return;
        }
        let t = self.usuario_conectado(&nick);
        if t <= 0 {
            self.info(ui, "El usuario no está conectado.");
            return;
        }
        if !self.pueden_casarse(ui, t) {
            return;
        }
        let tn = self.users[ui as usize].flags.target_npc;
        let sacerdote = tn > 0
            && self.npc(tn as i32).is_ok_and(|n| n.npc_type == npc_type::REVIVIDOR as i32 && n.pos.map == self.users[ui as usize].pos.map);
        if !sacerdote {
            self.info(ui, "Primero tenés que seleccionar al sacerdote: hacé clic izquierdo sobre él.");
            return;
        }
        let npos = self.npc(tn as i32).map(|n| n.pos).unwrap_or_default();
        if crate::inv::distancia(npos, self.users[ui as usize].pos) > DISTANCIA_SACERDOTE {
            self.info(ui, "Estás muy lejos del sacerdote.");
            return;
        }
        let yo = self.users[ui as usize].name.clone();
        let otro = self.users[t as usize].name.clone();
        if let Some(m) = self.pregunta_repetida(&yo, &otro) {
            self.info(ui, &m);
            return;
        }
        let ahora = self.tactual();
        self.vinculos.propuestas.insert(up(&yo), (up(&otro), ahora));
        self.info(ui, &format!("Le propusiste casamiento a {otro}. Esperá su respuesta."));
        self.info(t, &format!("{yo} te propone casamiento. Para aceptar escribí /ACEPTO {yo}."));
        self.preguntar(t, &format!("{yo} te propone casamiento. ¿Aceptás?"), &format!("ACEPTO {yo}"));
    }

    /// `/ACEPTO nick`: acepta la propuesta de casamiento de `nick`.
    pub fn aceptar_casamiento(&mut self, ui: i16, nick: &str) {
        if !self.opts.casamiento {
            self.info(ui, NO_HABILITADO);
            return;
        }
        self.cargar_parejas();
        let nick = nick.trim().replace('+', " ");
        let t = self.usuario_conectado(&nick);
        let yo = self.users[ui as usize].name.clone();
        let ahora = self.tactual();
        let propuesta = t > 0
            && self
                .vinculos
                .propuestas
                .get(&up(&self.users[t as usize].name))
                .is_some_and(|(a, tt)| *a == up(&yo) && ahora.wrapping_sub(*tt) < VENCE_PEDIDO_MS);
        if !propuesta {
            self.info(ui, if nick.is_empty() { "Utilizá /ACEPTO NICK." } else { "Esa persona no te propuso casamiento (o pasó mucho tiempo)." });
            return;
        }
        if !self.pueden_casarse(ui, t) {
            return;
        }
        let otro = self.users[t as usize].name.clone();
        self.vinculos.propuestas.remove(&up(&otro));
        self.vinculos.parejas.insert(up(&yo), otro.clone());
        self.vinculos.parejas.insert(up(&otro), yo.clone());
        if !self.guardar_parejas() {
            self.vinculos.parejas.remove(&up(&yo));
            self.vinculos.parejas.remove(&up(&otro));
            self.info(ui, "No se pudo registrar el casamiento. Probá más tarde.");
            return;
        }
        self.vinculos.preguntas.remove(&format!("{}>{}", up(&otro), up(&yo)));
        let pos = self.users[ui as usize].pos;
        let mapa = self.map_info(pos.map).map(|m| m.name.trim().to_string()).unwrap_or_default();
        let m = if mapa.is_empty() {
            format!("¡{otro} y {yo} se casaron!")
        } else {
            format!("¡{otro} y {yo} se casaron en {mapa}!")
        };
        self.send_data(SendTarget::ToAll, 0, &console_msg(1, &m, font::GUILD));
        self.send_data(
            SendTarget::ToMap,
            pos.map,
            &ao_protocol::ServerPacket::PlayWave { wave: SND_CASAMIENTO, x: pos.x as u8, y: pos.y as u8 },
        );
        let linea = format!("{} {otro} y {yo} se casaron en el mapa {}", self.fecha_hora(), pos.map);
        self.append_log("Casamientos.log", &[linea]);
        self.enviar_lista_amigos(ui);
        self.enviar_lista_amigos(t);
    }

    /// `/DIVORCIO` (V0.9 `handleDivorciar`), aunque la pareja no esté conectada.
    pub fn divorciar(&mut self, ui: i16) {
        if !self.opts.casamiento {
            self.info(ui, NO_HABILITADO);
            return;
        }
        self.cargar_parejas();
        if self.users[ui as usize].flags.muerto == 1 {
            self.info(ui, "¡¡Estás muerto!!");
            return;
        }
        let yo = self.users[ui as usize].name.clone();
        let Some(p) = self.vinculos.parejas.remove(&up(&yo)) else {
            self.info(ui, "No podés divorciarte porque no estás casado.");
            return;
        };
        self.vinculos.parejas.remove(&up(&p));
        if !self.guardar_parejas() {
            self.vinculos.parejas.insert(up(&yo), p.clone());
            self.vinculos.parejas.insert(up(&p), yo);
            self.info(ui, "No se pudo registrar el divorcio. Probá más tarde.");
            return;
        }
        self.info(ui, &format!("{p} ya no es tu pareja."));
        let t = self.usuario_conectado(&p);
        if t > 0 {
            self.info(t, &format!("{yo} decidió divorciarse de vos."));
            self.enviar_lista_amigos(t);
        }
        let linea = format!("{} {yo} se divorció de {p}", self.fecha_hora());
        self.append_log("Casamientos.log", &[linea]);
        self.enviar_lista_amigos(ui);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listas_y_parejas_de_texto() {
        assert_eq!(lista_de_texto("Pepe\r\n\r\nana\r\nPEPE\r\nJuan\r\n"), vec!["Pepe", "ana", "Juan"]);
        assert_eq!(lista_de_texto("a\nb\nc\nd\ne\nf\ng").len(), MAX_AMIGOS);
        let m = parejas_de_texto("Pepe\tLola\t12/12/2026\r\nroto\r\nJuan Carlos\tAna\r\n");
        assert_eq!(m.get("PEPE").map(String::as_str), Some("Lola"));
        assert_eq!(m.get("LOLA").map(String::as_str), Some("Pepe"));
        assert_eq!(m.get("JUAN CARLOS").map(String::as_str), Some("Ana"));
        assert_eq!(m.len(), 4);
    }
}

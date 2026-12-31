//! Correo de CoverAO V0.9 (`mod_Correos.bas`, REFERENCIA-IMPERIUM #21, D-177).
//!
//! V0.9 guarda las cartas en el charfile (`[CORREO]`) y en `UserList().Correos()`; acá cada
//! personaje tiene su bandeja en `Correo/<NOMBRE>.txt` dentro de la carpeta de guardado, que se
//! lee y se escribe en cada operación (así una carta a alguien desconectado no se pisa al guardar
//! su personaje). Una carta por línea, campos separados por tabulaciones.
//!
//! Igual que V0.9: hasta [`MAX_CORREOS`] cartas por bandeja, enviar cuesta [`COSTO_ENVIO`]
//! monedas, se adjunta un objeto del inventario (y ahora también oro), la bandeja se abre en un
//! buzón y al entrar se avisa si hay cartas nuevas. Distinto: borrar una carta con adjuntos sin
//! retirar no se permite (V0.9 los perdía), retirar con el inventario lleno deja el objeto en la
//! carta (V0.9 lo tiraba al piso), no se adjuntan objetos que no se caen al morir ni de newbie.

use crate::consts::MAXORO;
use crate::inv::{distancia, Obj};
use crate::sociales::{limpiar_texto, nombre_valido, NO_HABILITADO};
use crate::world::World;
use ao_data::maps::WorldPos;
use ao_protocol::extra::accion_correo;
use ao_protocol::{Carta, PaqueteExtra, ServerPacket};
use vb6compat::VbResult;

/// `Max_Correos` (V09/Declares.bas:1284).
pub const MAX_CORREOS: usize = 10;
/// Las cartas del sistema (banco, subastas) entran aunque la bandeja esté llena, hasta esto.
pub const MAX_CORREOS_SISTEMA: usize = ao_protocol::extra::MAX_CARTAS;
/// D-645: avisos sin adjuntos que quedan de cada emisor del sistema.
const MAX_AVISOS: usize = 5;
/// Oro que cuesta mandar una carta (V09/mod_Correos.bas:69).
pub const COSTO_ENVIO: i32 = 1750;
/// Largo máximo del texto de una carta.
pub const MAX_LARGO_CARTA: usize = 400;
/// Distancia al buzón para usar la bandeja (V0.9: 3).
pub const DISTANCIA_BUZON: i32 = 3;

/// Una carta guardada.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CartaGuardada {
    pub emisor: String,
    pub fecha: String,
    pub leida: bool,
    pub obj: i16,
    pub cant: i16,
    pub oro: i32,
    pub texto: String,
}

impl CartaGuardada {
    pub fn tiene_adjuntos(&self) -> bool {
        (self.obj > 0 && self.cant > 0) || self.oro > 0
    }
}

fn escapar(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => o.push_str("\\\\"),
            '\t' => o.push_str("\\t"),
            '\n' => o.push_str("\\n"),
            '\r' => {}
            c => o.push(c),
        }
    }
    o
}

fn desescapar(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('t') => o.push('\t'),
                Some('n') => o.push('\n'),
                Some(x) => o.push(x),
                None => {}
            }
        } else {
            o.push(c);
        }
    }
    o
}

/// Una bandeja a texto (una carta por línea).
pub fn bandeja_a_texto(cartas: &[CartaGuardada]) -> String {
    let mut s = String::new();
    for c in cartas {
        s.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            escapar(&c.emisor),
            escapar(&c.fecha),
            u8::from(c.leida),
            c.obj,
            c.cant,
            c.oro,
            escapar(&c.texto)
        ));
    }
    s
}

/// Lee una bandeja guardada con [`bandeja_a_texto`] (las líneas rotas se saltean).
pub fn bandeja_de_texto(s: &str) -> Vec<CartaGuardada> {
    s.lines()
        .filter_map(|l| {
            let p: Vec<&str> = l.splitn(7, '\t').collect();
            if p.len() != 7 {
                return None;
            }
            Some(CartaGuardada {
                emisor: desescapar(p[0]),
                fecha: desescapar(p[1]),
                leida: p[2] == "1",
                obj: p[3].parse().ok()?,
                cant: p[4].parse().ok()?,
                oro: p[5].parse().ok()?,
                texto: desescapar(p[6]),
            })
        })
        .collect()
}

impl World {
    fn ruta_correo(&self, nombre: &str) -> std::path::PathBuf {
        self.paths.save(&format!("Correo/{}.txt", vb6compat::strings::ucase(nombre.trim())))
    }

    /// Las cartas de un personaje (vacío si no tiene).
    pub fn correo_leer(&self, nombre: &str) -> Vec<CartaGuardada> {
        std::fs::read_to_string(self.ruta_correo(nombre)).map(|s| bandeja_de_texto(&s)).unwrap_or_default()
    }

    /// D-550: la bandeja sigue al personaje que cambió de nombre.
    pub(crate) fn correo_renombrar(&self, viejo: &str, nuevo: &str) {
        let (a, b) = (self.ruta_correo(viejo), self.ruta_correo(nuevo));
        if a.is_file() {
            if let Err(e) = std::fs::rename(&a, &b) {
                tracing::error!("No se pudo pasar el correo {}: {e}", a.display());
            }
        }
    }

    /// D-645: alguien va a llamarse `nombre`. Una carta para otro que se llamaba así y ya no está no es suya: se aparta.
    pub(crate) fn correo_apartar(&self, nombre: &str) {
        let de = self.ruta_correo(nombre);
        if de.is_file() {
            let seg = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
            let a = self.paths.save(&format!("Borrados/{}-{seg}.correo-viejo.txt", vb6compat::strings::ucase(nombre.trim())));
            if let Err(e) = a.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|()| std::fs::rename(&de, &a)) {
                tracing::error!("No se pudo apartar {}: {e}", de.display());
            }
        }
    }

    /// D-566: cambió de dueño. Se van sus cartas; si alguna trae algo sin retirar, queda sin lo que decía.
    pub(crate) fn correo_olvidar(&self, nombre: &str) -> bool {
        let mut cartas = self.correo_leer(nombre);
        cartas.retain(CartaGuardada::tiene_adjuntos);
        for c in &mut cartas {
            (c.emisor, c.texto) = ("Correo".into(), String::new());
        }
        self.correo_guardar(nombre, &cartas)
    }

    /// Guarda la bandeja (escribe un temporal y lo renombra).
    pub fn correo_guardar(&self, nombre: &str, cartas: &[CartaGuardada]) -> bool {
        let p = self.ruta_correo(nombre);
        let r = (|| -> std::io::Result<()> {
            if let Some(d) = p.parent() {
                std::fs::create_dir_all(d)?;
            }
            if cartas.is_empty() {
                if p.exists() {
                    std::fs::remove_file(&p)?;
                }
                return Ok(());
            }
            let tmp = p.with_extension("tmp");
            std::fs::write(&tmp, bandeja_a_texto(cartas))?;
            std::fs::rename(&tmp, &p)
        })();
        if let Err(e) = &r {
            tracing::error!("No se pudo guardar el correo {}: {e}", p.display());
        }
        r.is_ok()
    }

    /// Deja una carta en la bandeja de `destino` y le avisa si está conectado. `Err` con el
    /// motivo si no entra.
    fn correo_depositar(&mut self, destino: &str, carta: CartaGuardada, sistema: bool) -> Result<(), String> {
        let mut cartas = self.correo_leer(destino);
        // D-645: lo que trae un objeto u oro del sistema entra siempre; con el tope se perdía. De los avisos sin nada adentro quedan los
        // últimos de cada emisor, para que nadie llene la casilla de otro.
        if sistema && !carta.tiene_adjuntos() {
            let mios: Vec<usize> = (0..cartas.len()).filter(|&i| !cartas[i].tiene_adjuntos() && cartas[i].emisor == carta.emisor).collect();
            if mios.len() >= MAX_AVISOS {
                cartas.remove(mios[0]);
            }
        }
        if !(sistema && carta.tiene_adjuntos()) && cartas.len() >= if sistema { MAX_CORREOS_SISTEMA } else { MAX_CORREOS } {
            return Err(format!("{destino} no tiene más espacio en su casilla de mensajes."));
        }
        let emisor = carta.emisor.clone();
        cartas.push(carta);
        if !self.correo_guardar(destino, &cartas) {
            return Err("No se pudo enviar la carta. Probá más tarde.".into());
        }
        let t = self.usuario_conectado(destino);
        if t > 0 {
            self.info(t, &format!("Recibiste una carta de [{emisor}]. Leela en un buzón, o con /CORREO frente a un banquero."));
            self.avisar_correo(t);
            if self.correo_cerca(t) {
                self.enviar_bandeja(t);
            }
        }
        Ok(())
    }

    /// Carta del sistema ("Banco", "Subastador", ...) con un objeto y oro opcionales. `false` si no se pudo guardar en el disco: lo que
    /// traía queda anotado en `Correo.log`.
    pub fn correo_sistema(&mut self, destino: &str, emisor: &str, texto: &str, obj: Option<Obj>, oro: i32) -> bool {
        let (o, c) = obj.map(|o| (o.obj_index, o.amount)).unwrap_or((0, 0));
        let carta = CartaGuardada {
            emisor: emisor.into(),
            fecha: self.fecha_hora(),
            leida: false,
            obj: o,
            cant: c,
            oro,
            texto: texto.into(),
        };
        match self.correo_depositar(destino, carta, true) {
            Ok(()) => true,
            Err(e) => {
                tracing::warn!("correo del sistema a {destino}: {e}");
                self.append_log(
                    "Correo.log",
                    &[format!("{} PERDIDO de {emisor} a {destino}: obj {o} x{c}, oro {oro}: {texto}", self.fecha_hora())],
                );
                false
            }
        }
    }

    /// ¿Está al lado del buzón que abrió?
    pub(crate) fn correo_cerca(&self, ui: i16) -> bool {
        let u = &self.users[ui as usize];
        match u.social.correo_en {
            Some(p) => p.map == u.pos.map && distancia(p, u.pos) <= DISTANCIA_BUZON,
            None => false,
        }
    }

    fn cliente_con_correo(&self, ui: i16) -> bool {
        let u = &self.users[ui as usize];
        u.cliente_nuevo && u.cliente_nuevo_version >= PaqueteExtra::CorreoAviso { no_leidas: 0 }.version_minima()
    }

    /// Le manda al cliente nuevo cuántas cartas sin leer tiene.
    fn avisar_correo(&mut self, ui: i16) {
        if !self.cliente_con_correo(ui) {
            return;
        }
        let nombre = self.users[ui as usize].name.clone();
        let n = self.correo_leer(&nombre).iter().filter(|c| !c.leida).count().min(255) as u8;
        self.write_raw(ui, &PaqueteExtra::CorreoAviso { no_leidas: n }.bytes());
    }

    /// Manda la bandeja al cliente nuevo.
    fn enviar_bandeja(&mut self, ui: i16) {
        if !self.cliente_con_correo(ui) {
            return;
        }
        let nombre = self.users[ui as usize].name.clone();
        let cartas = self
            .correo_leer(&nombre)
            .into_iter()
            .map(|c| {
                let (grh, obj_nombre) = match self.data.objs.get(c.obj as i32) {
                    Ok(o) if c.obj > 0 => (o.grh_index as i32, o.name.clone()),
                    _ => (0, String::new()),
                };
                Carta {
                    emisor: c.emisor,
                    fecha: c.fecha,
                    texto: c.texto,
                    leida: c.leida,
                    obj_index: c.obj,
                    cantidad: c.cant,
                    grh,
                    obj_nombre,
                    oro: c.oro,
                }
            })
            .collect();
        self.write_raw(ui, &PaqueteExtra::CorreoBandeja { cartas }.bytes());
    }

    /// `AccionParaCorreo` con el correo (D-177): abre la bandeja.
    pub fn correo_abrir(&mut self, ui: i16, buzon: WorldPos) {
        self.users[ui as usize].social.correo_en = Some(buzon);
        self.write(ui, &ServerPacket::ShowCorreo);
        if self.cliente_con_correo(ui) {
            self.enviar_bandeja(ui);
            self.avisar_correo(ui);
        } else {
            let nombre = self.users[ui as usize].name.clone();
            let c = self.correo_leer(&nombre);
            let nuevas = c.iter().filter(|c| !c.leida).count();
            self.info(
                ui,
                &format!(
                    "Tenés {} carta(s), {nuevas} sin leer. Para leer y mandar cartas usá el cliente nuevo de {}.",
                    c.len(),
                    self.data.server_ini.nombre_juego
                ),
            );
        }
    }

    /// D-661: el buzón que esté a dos baldosas o menos.
    fn buzon_cerca(&self, p: WorldPos) -> Option<WorldPos> {
        (p.y - 2..=p.y + 2).flat_map(|y| (p.x - 2..=p.x + 2).map(move |x| WorldPos { map: p.map, x, y })).find(|b| {
            let oi = self.tile(b.map, b.x, b.y).map_or(0, |t| t.obj_info.obj_index);
            oi > 0 && distancia(*b, p) <= 2 && self.obj(oi).is_ok_and(|o| o.obj_type == ao_data::consts::obj_type::OT_CORREO)
        })
    }

    /// `/CORREO`: cuántas cartas hay.
    pub fn correo_resumen(&mut self, ui: i16) {
        if !self.opts.correo {
            self.info(ui, NO_HABILITADO);
            return;
        }
        let pos = self.users[ui as usize].pos;
        if let Some(p) = self.buzon_cerca(pos) {
            self.correo_abrir(ui, p);
            return;
        }
        // Donde no hay buzón, el banquero hace de oficina de correo (D-177).
        if self.frente_al_banquero(ui) {
            self.correo_abrir(ui, pos);
            return;
        }
        let nombre = self.users[ui as usize].name.clone();
        let c = self.correo_leer(&nombre);
        let nuevas = c.iter().filter(|c| !c.leida).count();
        self.info(
            ui,
            &format!(
                "Tenés {} carta(s) de {MAX_CORREOS}, {nuevas} sin leer. Para abrir el correo hacé doble clic en un buzón, o clic en un banquero y escribí /CORREO.",
                c.len()
            ),
        );
    }

    /// Aviso al entrar (V09/TCP.bas:362 `WriteMensajeSigno`).
    pub fn correo_al_entrar(&mut self, ui: i16) {
        let nombre = self.users[ui as usize].name.clone();
        let nuevas = self.correo_leer(&nombre).iter().filter(|c| !c.leida).count();
        if nuevas > 0 {
            self.info(ui, &format!("Tenés {nuevas} carta(s) sin leer. Leelas en un buzón, o con /CORREO frente a un banquero."));
            self.avisar_correo(ui);
        }
    }

    /// `HandleEnviarCorreo` + `EnviarCorreo` (V09/Protocol.bas:16023, mod_Correos.bas:38).
    pub fn correo_enviar(&mut self, ui: i16, destino: &str, mensaje: &str, slot: u8, cantidad: i16, oro: i32) -> VbResult<()> {
        if !self.opts.correo {
            self.info(ui, NO_HABILITADO);
            return Ok(());
        }
        if self.users[ui as usize].flags.muerto == 1 {
            self.info(ui, "¡¡Estás muerto!!");
            return Ok(());
        }
        if !self.correo_cerca(ui) {
            self.info(ui, "Tenés que estar al lado de un buzón o frente a un banquero para usar el correo.");
            return Ok(());
        }
        let destino = destino.trim();
        if !nombre_valido(destino) || !self.paths.charfile(destino).is_file() {
            self.info(ui, &format!("No existe el personaje [{destino}]."));
            return Ok(());
        }
        let yo = self.users[ui as usize].name.clone();
        if destino.eq_ignore_ascii_case(&yo) {
            self.info(ui, "No podés mandarte cartas a vos mismo.");
            return Ok(());
        }
        if self.mercado_congelado(destino).is_some() {
            self.info(ui, &format!("{destino} está en venta: lo que le mandes le llegaría a otra persona."));
            return Ok(());
        }
        let texto = limpiar_texto(&mensaje.replace(['\r', '\n'], " "), MAX_LARGO_CARTA);
        if texto.is_empty() {
            self.info(ui, "Escribí un mensaje.");
            return Ok(());
        }
        if !(0..=MAXORO).contains(&oro) {
            self.info(ui, "Cantidad de oro inválida.");
            return Ok(());
        }
        let gld = self.users[ui as usize].stats.gld;
        if gld < COSTO_ENVIO + oro {
            if oro > 0 {
                self.info(ui, &format!("No tenés suficiente oro: mandar la carta cuesta {COSTO_ENVIO} monedas más el oro que adjuntás."));
            } else {
                self.info(ui, &format!("No tenés suficiente oro: mandar una carta cuesta {COSTO_ENVIO} monedas."));
            }
            return Ok(());
        }
        // Objeto adjunto.
        let mut adjunto: Option<Obj> = None;
        if slot != 0 {
            if !self.users[ui as usize].invent.valido(slot as i32) || cantidad <= 0 {
                self.info(ui, "Objeto inválido.");
                return Ok(());
            }
            let s = *self.users[ui as usize].invent.slot(slot as i32)?;
            if s.obj_index <= 0 || s.amount < cantidad {
                self.info(ui, "No tenés esa cantidad.");
                return Ok(());
            }
            let newbie = self.obj(s.obj_index)?.newbie == 1;
            if newbie || !self.item_se_cae(s.obj_index)? {
                self.info(ui, "Ese objeto no se puede mandar por correo.");
                return Ok(());
            }
            adjunto = Some(Obj { obj_index: s.obj_index, amount: cantidad });
        }
        if self.correo_leer(destino).len() >= MAX_CORREOS {
            self.info(ui, &format!("{destino} no tiene más espacio en su casilla de mensajes."));
            return Ok(());
        }
        // Se cobra y se saca el objeto; si después no se puede guardar, se devuelve.
        self.users[ui as usize].stats.gld -= COSTO_ENVIO + oro;
        if let Some(o) = adjunto {
            self.quitar_user_inv_item(ui, slot, o.amount)?;
            self.update_user_inv(false, ui, slot)?;
        }
        let carta = CartaGuardada {
            emisor: yo.clone(),
            fecha: self.fecha_hora(),
            leida: false,
            obj: adjunto.map(|o| o.obj_index).unwrap_or(0),
            cant: adjunto.map(|o| o.amount).unwrap_or(0),
            oro,
            texto: texto.clone(),
        };
        self.guardar_ahora(ui);
        match self.correo_depositar(destino, carta, false) {
            Ok(()) => {
                self.info(ui, "El mensaje fue enviado correctamente.");
                let (o, c) = adjunto.map(|o| (o.obj_index, o.amount)).unwrap_or((0, 0));
                self.append_log(
                    "Correo.log",
                    &[format!("{} {yo} -> {destino}: obj {o} x{c}, oro {oro}", self.fecha_hora())],
                );
            }
            Err(e) => {
                self.users[ui as usize].stats.gld += COSTO_ENVIO + oro;
                if let Some(o) = adjunto {
                    if !self.meter_item_en_inventario(ui, o) {
                        let pos = self.users[ui as usize].pos;
                        self.tirar_item_al_piso(pos, o, true);
                    }
                    self.update_user_inv(true, ui, 0)?;
                }
                self.guardar_ahora(ui);
                self.info(ui, &e);
            }
        }
        let gld = self.users[ui as usize].stats.gld;
        self.write(ui, &ServerPacket::UpdateGold { gld });
        Ok(())
    }

    /// `HandlePacketsCorreo` (V09/Protocol.bas:15991): leer, borrar y retirar.
    pub fn correo_accion(&mut self, ui: i16, accion: u8, indice: u8) -> VbResult<()> {
        if !self.opts.correo {
            self.info(ui, NO_HABILITADO);
            return Ok(());
        }
        let nombre = self.users[ui as usize].name.clone();
        if accion == accion_correo::PEDIR {
            if self.correo_cerca(ui) {
                self.enviar_bandeja(ui);
            }
            return Ok(());
        }
        let mut cartas = self.correo_leer(&nombre);
        let i = indice as usize;
        if i == 0 || i > cartas.len() {
            return Ok(());
        }
        let i = i - 1;
        match accion {
            accion_correo::LEER => {
                if !cartas[i].leida {
                    cartas[i].leida = true;
                    self.correo_guardar(&nombre, &cartas);
                    self.avisar_correo(ui);
                }
                return Ok(());
            }
            accion_correo::BORRAR => {
                if cartas[i].tiene_adjuntos() {
                    self.info(ui, "Retirá primero lo que trae la carta.");
                    return Ok(());
                }
                cartas.remove(i);
                self.correo_guardar(&nombre, &cartas);
                self.avisar_correo(ui);
            }
            accion_correo::RETIRAR => {
                if self.users[ui as usize].flags.muerto == 1 {
                    self.info(ui, "¡¡Estás muerto!!");
                    return Ok(());
                }
                if !self.correo_cerca(ui) {
                    self.info(ui, "Tenés que estar al lado de un buzón o frente a un banquero para usar el correo.");
                    return Ok(());
                }
                if !cartas[i].tiene_adjuntos() {
                    self.info(ui, "La carta no trae nada.");
                    return Ok(());
                }
                let c = cartas[i].clone();
                cartas[i].leida = true;
                let entra_oro = c.oro > 0 && self.users[ui as usize].stats.gld as i64 + c.oro as i64 <= MAXORO as i64;
                let o = Obj { obj_index: c.obj, amount: c.cant };
                let entra_obj = c.obj > 0 && c.cant > 0 && self.meter_item_en_inventario(ui, o);
                if entra_oro {
                    cartas[i].oro = 0;
                }
                if entra_obj {
                    (cartas[i].obj, cartas[i].cant) = (0, 0);
                }
                if !self.correo_guardar(&nombre, &cartas) {
                    // D-645: si la carta queda llena en el disco, no se lleva nada.
                    if entra_obj {
                        self.quitar_objetos(o.obj_index, o.amount, ui)?;
                    }
                    self.info(ui, "No se pudo retirar. Probá más tarde.");
                    return Ok(());
                }
                if entra_oro {
                    self.users[ui as usize].stats.gld += c.oro;
                    let gld = self.users[ui as usize].stats.gld;
                    self.write(ui, &ServerPacket::UpdateGold { gld });
                    self.info(ui, &format!("Retiraste {} monedas de oro.", c.oro));
                } else if c.oro > 0 {
                    self.info(ui, "No podés llevar tanto oro encima.");
                }
                if entra_obj {
                    self.update_user_inv(true, ui, 0)?;
                    let n = self.obj(c.obj).map(|o| o.name.clone()).unwrap_or_default();
                    self.info(ui, &format!("Retiraste {} {n}.", c.cant));
                } else if c.obj > 0 && c.cant > 0 {
                    self.info(ui, "No tenés lugar en el inventario.");
                }
                if entra_oro || entra_obj {
                    self.guardar_ahora(ui);
                    self.append_log(
                        "Correo.log",
                        &[format!("{} {nombre} retiró de la carta de {}: obj {} x{}, oro {}", self.fecha_hora(), c.emisor, c.obj, c.cant, c.oro)],
                    );
                }
                self.avisar_correo(ui);
            }
            _ => return Ok(()),
        }
        self.enviar_bandeja(ui);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bandeja_ida_y_vuelta() {
        let c = vec![
            CartaGuardada {
                emisor: "Pepe".into(),
                fecha: "12/12/2026 10:00:00".into(),
                leida: false,
                obj: 15,
                cant: 2,
                oro: 300,
                texto: "Hola\tcon tab\\ y\nsalto".into(),
            },
            CartaGuardada { emisor: "Banco".into(), leida: true, texto: String::new(), ..Default::default() },
        ];
        let t = bandeja_a_texto(&c);
        assert_eq!(t.lines().count(), 2);
        assert_eq!(bandeja_de_texto(&t), c);
        assert_eq!(bandeja_de_texto("roto\n"), vec![]);
    }
}

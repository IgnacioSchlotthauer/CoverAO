//! Barco y montura al moverse (reportes de jugadores):
//!
//! - D-283 (`barco_consistente`): llegar a tierra siempre termina la navegación (y llegar al
//!   agua con un barco navega); el personaje se guarda con su aspecto de a pie y entra sin barco
//!   si quedó en tierra.
//! - D-284 (`navegacion_automatica`): subir y bajar del barco caminando.
//! - D-285 (`control_velocidad`): pasos no más rápidos que el cliente; montado, más rápidos.
//! - D-286 (`desmontar_automatico`): bajar de la montura bajo techo y en los dungeons.
//! - D-634 (`barcas_propias`): cada embarcación se ve como es.
//! - D-417 (`velocidad_staff`): `/VELOCIDAD x` hace caminar más rápido a un GM (cliente nuevo).

use ao_data::consts::obj_type as ot;
use ao_protocol::cuerpos::es_barca;
use ao_protocol::ServerPacket;
use vb6compat::VbResult;

use crate::gamelogic::head_to_pos;
use crate::send::font;
use crate::tcp::{
    body_is_boat, I_CABEZA_MUERTO, I_CUERPO_MUERTO, NINGUN_ARMA, NINGUN_CASCO, NINGUN_ESCUDO,
};
use crate::user::Char;
use crate::world::World;
use ao_data::consts::player_type;

/// D-285: milisegundos por paso a pie que acepta el servidor en promedio. El cliente tarda
/// 32 px / (8 px × 0,018 por ms) ≈ 222 ms por baldosa: se deja un 10 % de margen.
pub const PASO_MINIMO_MS: i32 = 200;
/// D-285: pasos seguidos que se aceptan de golpe (paquetes que llegan juntos por la red).
pub const PASOS_RAFAGA: i32 = 6;
/// D-285: muerto, como `VelocidadMuerto` de V0.9, se aceptan pasos hasta un 30 % más rápidos. Montado, según la montura
/// (D-657): el cliente V0.9 camina un 20 % más rápido con cualquiera (`velocidadMontando = 1.2`), que es lo de la más simple.
pub const PASO_MUERTO_MS: i32 = PASO_MINIMO_MS * 10 / 13;

/// D-417: velocidad mínima y máxima de `/VELOCIDAD`, en centésimas (0,5 a 4).
pub const VELOCIDAD_STAFF_MIN: i16 = 50;
pub const VELOCIDAD_STAFF_MAX: i16 = 400;

/// D-417: "2", "1.5", "1,5" o "x3" en centésimas, si está entre [`VELOCIDAD_STAFF_MIN`] y
/// [`VELOCIDAD_STAFF_MAX`].
pub fn parsear_velocidad_staff(s: &str) -> Option<i16> {
    let s = s.trim().trim_start_matches(['x', 'X']).replace(',', ".");
    let v: f64 = s.parse().ok()?;
    if !v.is_finite() {
        return None;
    }
    let c = (v * 100.0).round();
    (VELOCIDAD_STAFF_MIN as f64..=VELOCIDAD_STAFF_MAX as f64).contains(&c).then_some(c as i16)
}

/// D-286: ¿se baja de la montura en esta baldosa? Techada (`Trigger >= 20`, las casas de
/// CoverAO) como `MoveUserChar` y `DoEquita` de V0.9.
pub fn trigger_bajo_techo(trigger: i32) -> bool {
    trigger >= 20
}

impl World {
    /// Aspecto de a pie, sin barco ni montura: cuerpo (armadura o desnudo), cabeza original y
    /// las animaciones de lo que tiene equipado. Muerto, el fantasma.
    pub fn aspecto_a_pie(&self, ui: i16) -> VbResult<Char> {
        let u = &self.users[ui as usize];
        let mut c = u.ch;
        if u.flags.muerto != 0 {
            c.body = I_CUERPO_MUERTO;
            c.head = I_CABEZA_MUERTO;
            c.weapon_anim = NINGUN_ARMA;
            c.shield_anim = NINGUN_ESCUDO;
            c.casco_anim = NINGUN_CASCO;
            return Ok(c);
        }
        let inv = &u.invent;
        c.head = u.orig_char.head;
        c.body = if inv.armour_eqp_obj_index > 0 {
            self.obj(inv.armour_eqp_obj_index)?.ropaje
        } else {
            crate::inv::cuerpo_desnudo(u.genero, u.raza)
        };
        let arma = if inv.weapon_eqp_obj_index > 0 { inv.weapon_eqp_obj_index } else { inv.nudi_eqp_index };
        c.weapon_anim = if arma > 0 {
            self.obj(arma)?.weapon_anim
        } else {
            NINGUN_ARMA
        };
        c.shield_anim = if inv.escudo_eqp_obj_index > 0 {
            self.obj(inv.escudo_eqp_obj_index)?.shield_anim
        } else {
            NINGUN_ESCUDO
        };
        c.casco_anim = if inv.casco_eqp_obj_index > 0 {
            self.obj(inv.casco_eqp_obj_index)?.casco_anim
        } else {
            NINGUN_CASCO
        };
        Ok(c)
    }

    /// D-634: el cuerpo de la barca `oi`. El VB6 muestra siempre la Barca al subir (84), lleve la que lleve, y al revivir o
    /// volver a entrar una según la facción. `None`: sin la opción.
    pub(crate) fn cuerpo_de_la_barca(&self, oi: i16) -> Option<i16> {
        self.opts.barcas_propias.then(|| self.obj(oi).ok().map(|o| o.ropaje)).flatten().filter(|&b| es_barca(b))
    }

    /// Deja de navegar sin paquetes: aspecto de a pie y `Navegando = 0`. Devuelve si navegaba.
    fn dejar_barco(&mut self, ui: i16) -> VbResult<bool> {
        if self.users[ui as usize].flags.navegando == 0 {
            return Ok(false);
        }
        let c = self.aspecto_a_pie(ui)?;
        let u = &mut self.users[ui as usize];
        u.ch = c;
        u.flags.navegando = 0;
        if u.invent.armour_eqp_obj_index == 0 && u.flags.muerto == 0 {
            u.flags.desnudo = 1;
        }
        Ok(true)
    }

    /// Primer barco del inventario que el usuario sabe usar (`DoNavega`: Navegación, nivel y newbie como `UseInvItem`): el equipado primero.
    pub fn barco_para_navegar(&self, ui: i16) -> Option<u8> {
        let u = &self.users[ui as usize];
        let nav = u.stats.user_skills[(ao_data::consts::skill::NAVEGACION - 1) as usize] as i32;
        let preferido = u.invent.barco_slot;
        let slots = std::iter::once(preferido)
            .chain(u.invent.slots_activos())
            .filter(|&s| s > 0);
        for s in slots {
            let Ok(o) = u.invent.slot(s as i32) else { continue };
            if o.amount <= 0 || o.obj_index <= 0 {
                continue;
            }
            let Ok(d) = self.obj(o.obj_index) else { continue };
            if d.obj_type != ot::OT_BARCOS {
                continue;
            }
            if (d.min_elv != 0 && d.min_elv > u.stats.elv)
                || (d.newbie == 1 && !self.es_newbie(ui))
                || nav < self.navegacion_que_pide(u.clase, d)
            {
                continue;
            }
            return Some(s);
        }
        None
    }

    /// Sube al barco del `slot` (sin chequeos: el llamador ya los hizo) con los paquetes de
    /// `DoNavega`.
    fn subir_al_barco(&mut self, ui: i16, slot: u8) -> VbResult<()> {
        let oi = self.users[ui as usize].invent.slot(slot as i32)?.obj_index;
        let obj = self.obj(oi)?.clone();
        self.do_navega(ui, &obj, slot as i16)
    }

    /// D-283: al llegar con un warp (pasaje, teleport, `/TELEP`...) a `map`/`x`/`y`. Antes de
    /// crear el personaje en el destino: en tierra deja de navegar; en el agua, con un barco que
    /// sepa usar, navega. Devuelve si hay que mandar `NavigateToggle` (después de crearlo).
    pub(crate) fn navegacion_al_llegar(
        &mut self,
        ui: i16,
        map: i16,
        x: i16,
        y: i16,
    ) -> VbResult<bool> {
        if !self.opts.barco_consistente || self.users[ui as usize].flags.vuela == 1 {
            return Ok(false);
        }
        let agua = self.hay_agua(map, x, y);
        let navegando = self.users[ui as usize].flags.navegando == 1;
        if navegando && !agua {
            return self.dejar_barco(ui);
        }
        if !navegando && agua {
            if let Some(s) = self.barco_para_navegar(ui) {
                let oi = self.users[ui as usize].invent.slot(s as i32)?.obj_index;
                let cuerpo = self.cuerpo_de_la_barca(oi).unwrap_or(84);
                let u = &mut self.users[ui as usize];
                u.invent.barco_obj_index = oi;
                u.invent.barco_slot = s;
                u.ch.head = 0;
                u.ch.body = if u.flags.muerto == 0 { cuerpo } else { 87 };
                u.ch.weapon_anim = NINGUN_ARMA;
                u.ch.shield_anim = NINGUN_ESCUDO;
                u.ch.casco_anim = NINGUN_CASCO;
                u.flags.navegando = 1;
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// D-283: al entrar al juego (después de `equipar_barco_al_conectar`): en tierra no se
    /// navega y no se muestra el cuerpo del barco.
    pub(crate) fn navegacion_al_conectar(&mut self, ui: i16) -> VbResult<()> {
        if !self.opts.barco_consistente {
            return Ok(());
        }
        let p = self.users[ui as usize].pos;
        if self.hay_agua(p.map, p.x, p.y) {
            return Ok(());
        }
        let u = &mut self.users[ui as usize];
        if u.flags.navegando == 1 || body_is_boat(u.ch.body) || es_barca(u.ch.body) {
            u.flags.navegando = 1;
            self.dejar_barco(ui)?;
        }
        Ok(())
    }

    /// D-283: aspecto que se guarda en el charfile: navegando, el de a pie (no el barco).
    pub(crate) fn aspecto_para_guardar(&self, ui: i16) -> Option<Char> {
        let u = &self.users[ui as usize];
        if !self.opts.barco_consistente || u.flags.navegando == 0 || u.flags.meta_char.is_some()
        {
            return None;
        }
        self.aspecto_a_pie(ui).ok()
    }

    /// D-284: antes de dar un paso hacia `heading`: de tierra al agua con un barco sube al barco;
    /// navegando hacia tierra, baja. Así `MoveUserChar` lo deja pasar.
    pub(crate) fn navegacion_al_caminar(&mut self, ui: i16, heading: i32) -> VbResult<()> {
        if !self.opts.navegacion_automatica {
            return Ok(());
        }
        let (pos, navegando, vuela) = {
            let u = &self.users[ui as usize];
            (u.pos, u.flags.navegando == 1, u.flags.vuela == 1)
        };
        if vuela {
            return Ok(());
        }
        let mut dest = pos;
        head_to_pos(heading, &mut dest);
        if !navegando {
            if !self.move_to_legal_pos(dest.map, dest.x, dest.y, true, false)?
                || self.bloquea_por_metamorfosis(ui)
            {
                return Ok(());
            }
            match self.barco_para_navegar(ui) {
                Some(s) => self.subir_al_barco(ui, s)?,
                None => {
                    // D-290: el barco que menos skill pide, para decir cuánto falta; el aviso sale
                    // como mucho cada 5 segundos (antes, uno por cada paso contra la costa).
                    let min = self.users[ui as usize]
                        .invent
                        .object
                        .iter()
                        .filter(|o| o.amount > 0)
                        .filter_map(|o| self.obj(o.obj_index).ok().filter(|d| d.obj_type == ot::OT_BARCOS))
                        .map(|d| self.navegacion_que_pide(self.users[ui as usize].clase, d))
                        .min();
                    let t = self.tactual();
                    let ultimo = self.users[ui as usize].counters.aviso_barco;
                    if let Some(hace_falta) = min {
                        if ultimo == 0 || t.wrapping_sub(ultimo) >= 5000 {
                            self.users[ui as usize].counters.aviso_barco = if t == 0 { 1 } else { t };
                            let u = &self.users[ui as usize];
                            let nav = u.stats.user_skills[(ao_data::consts::skill::NAVEGACION - 1) as usize];
                            let msg = format!(
                                "No tenés suficientes conocimientos para usar tu barco: necesitás {hace_falta} puntos en Navegación (tenés {nav})."
                            );
                            self.write_console_msg(1, ui, &msg, font::INFO);
                        }
                    }
                }
            }
        } else if self.move_to_legal_pos(dest.map, dest.x, dest.y, false, true)? {
            let boi = self.users[ui as usize].invent.barco_obj_index;
            let slot = self.users[ui as usize].invent.barco_slot;
            if boi > 0 && slot > 0 {
                let obj = self.obj(boi)?.clone();
                self.do_navega(ui, &obj, slot as i16)?;
            } else if self.dejar_barco(ui)? {
                self.refresh_user_char(ui);
                self.write(ui, &ServerPacket::NavigateToggle);
                self.mascotas_a_tierra(ui)?;
            }
        }
        Ok(())
    }

    /// D-285: ¿acepta el paso? Crédito en ms que se recarga con el tiempo (hasta
    /// [`PASOS_RAFAGA`] pasos) y cada paso gasta [`PASO_MINIMO_MS`]; montado o en
    /// una barca premium, menos según lo que corre (D-657), y muerto [`PASO_MUERTO_MS`]. Los GMs no se controlan.
    pub(crate) fn paso_permitido(&mut self, ui: i16) -> bool {
        if !self.opts.control_velocidad {
            return true;
        }
        let t = self.tactual();
        let u = &self.users[ui as usize];
        if u.flags.privilegios & player_type::USER == 0 {
            return true;
        }
        let costo = if u.flags.muerto == 1 {
            PASO_MUERTO_MS
        } else if u.flags.montando == 1 || u.flags.navegando == 1 {
            let v = ao_protocol::cuerpos::velocidad(u.ch.body, self.aspecto_de(ui).cuerpo);
            PASO_MINIMO_MS * 100 / if u.flags.montando == 1 { v.max(ao_protocol::cuerpos::MONTADO) } else { v }
        } else {
            PASO_MINIMO_MS
        };
        let u = &mut self.users[ui as usize];
        let tope = PASOS_RAFAGA * PASO_MINIMO_MS;
        let c = &mut u.counters;
        let pasado = t.wrapping_sub(c.paso_ultimo).clamp(0, tope);
        c.paso_credito = (c.paso_credito + pasado).min(tope);
        c.paso_ultimo = t;
        if c.paso_credito < costo {
            return false;
        }
        c.paso_credito -= costo;
        true
    }

    /// D-417: velocidad de caminata del usuario en centésimas (100 = normal).
    pub fn velocidad_staff(&self, ui: i16) -> i16 {
        match self.users[ui as usize].flags.velocidad_staff {
            0 => 100,
            v => v,
        }
    }

    /// D-417: `/VELOCIDAD x` (la propia) o `/VELOCIDAD nick x` (la de otro GM; el cliente nuevo
    /// manda así `/MOD nick VELOCIDAD x`). Sólo staff y sólo a staff: el control de velocidad
    /// (D-285) no frena a los GMs, así que a un usuario común nunca se le acepta un paso más
    /// rápido. La velocidad la aplica el cliente nuevo (paquete `VelocidadStaff`); el VB6 no.
    pub(crate) fn comando_velocidad(&mut self, ui: i16, args: &str) {
        if !self.opts.velocidad_staff {
            self.info(ui, crate::sociales::NO_HABILITADO);
            return;
        }
        if !self.es_gm(ui) {
            self.info(ui, "Comando desconocido.");
            return;
        }
        const USO: &str = "Utilice /velocidad MULTIPLICADOR (0.5 a 4, 1 = normal) o /mod NICK VELOCIDAD MULTIPLICADOR.";
        let args = args.trim();
        if args.is_empty() {
            let v = self.velocidad_staff(ui);
            self.info(ui, &format!("Tu velocidad de caminata es x{}. {USO}", v as f32 / 100.0));
            return;
        }
        let (nick, valor) = match args.rsplit_once(' ') {
            Some((n, v)) => (n.trim(), v),
            None => ("", args),
        };
        let Some(v) = parsear_velocidad_staff(valor) else {
            self.info(ui, &format!("Velocidad incorrecta. {USO}"));
            return;
        };
        let destino = if nick.is_empty() { ui } else { self.usuario_conectado(nick) };
        if destino <= 0 {
            self.info(ui, "Usuario offline.");
            return;
        }
        if !self.es_gm(destino) {
            self.info(ui, "Sólo se le puede cambiar la velocidad a un miembro del staff.");
            return;
        }
        self.users[destino as usize].flags.velocidad_staff = if v == 100 { 0 } else { v };
        let p = ao_protocol::PaqueteExtra::VelocidadStaff { centesimas: v };
        let u = &self.users[destino as usize];
        let entiende = u.cliente_nuevo && u.cliente_nuevo_version >= p.version_minima();
        let nombre = u.name.clone();
        if entiende {
            self.write_raw(destino, &p.bytes());
        }
        let x = v as f32 / 100.0;
        if destino != ui {
            self.info(ui, &format!("Velocidad de caminata de {nombre}: x{x}."));
        }
        if entiende {
            self.info(destino, &format!("Velocidad de caminata: x{x}. Vuelve a x1 al salir del juego."));
        } else {
            self.info(ui, "Ese cliente no permite cambiar la velocidad de caminata (sólo el cliente nuevo actualizado).");
        }
        tracing::info!(target: "gm", "{}: /VELOCIDAD {nombre} x{x}", self.users[ui as usize].name);
    }

    /// D-286: montado, al llegar a una baldosa techada o a un dungeon se baja de la montura.
    pub(crate) fn desmontar_si_corresponde(&mut self, ui: i16) -> VbResult<()> {
        if !self.opts.desmontar_automatico || self.users[ui as usize].flags.montando != 1 {
            return Ok(());
        }
        let p = self.users[ui as usize].pos;
        // D-290: también si la baldosa siguiente (hacia donde mira) es techada: se baja una
        // baldosa antes de la puerta en vez de en el umbral.
        let mut sig = p;
        head_to_pos(self.users[ui as usize].ch.heading, &mut sig);
        let techo = trigger_bajo_techo(self.tile(p.map, p.x, p.y)?.trigger)
            || self.tile(sig.map, sig.x, sig.y).is_ok_and(|t| trigger_bajo_techo(t.trigger));
        let dungeon = self.map_info(p.map)?.zona.trim().eq_ignore_ascii_case("DUNGEON");
        if !techo && !dungeon {
            return Ok(());
        }
        self.desmontar(ui)?;
        let msg = if dungeon {
            "No se puede andar montado en los dungeons: te bajaste de la montura."
        } else {
            "No se puede entrar montado bajo techo: te bajaste de la montura."
        };
        self.write_console_msg(1, ui, msg, font::INFO);
        Ok(())
    }
}

#[cfg(test)]
mod tests_velocidad_staff {
    use super::parsear_velocidad_staff as p;

    #[test]
    fn parsea_multiplicadores() {
        assert_eq!(p("1"), Some(100));
        assert_eq!(p("2.5"), Some(250));
        assert_eq!(p("1,5"), Some(150));
        assert_eq!(p("x3"), Some(300));
        assert_eq!(p("0.5"), Some(50));
        assert_eq!(p("4"), Some(400));
        assert_eq!(p("4.01"), None);
        assert_eq!(p("0.49"), None);
        assert_eq!(p("NaN"), None);
        assert_eq!(p("rapido"), None);
        assert_eq!(p(""), None);
    }
}

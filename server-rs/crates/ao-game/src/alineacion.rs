//! Alineación como en Imperium / CoverAO V0.9 (`[compat] alineacion`, MIGRATION_LOG D-094) y
//! pequeñas funciones de NPC que el VB6 de este repo no tiene (veterinaria, D-102). Nada de
//! esto existe en `Servidor/Codigo`: las referencias son `V09/` (CoverAO V0.9, 2023) e `INM/`
//! (InmortalAO), ver `docs-migracion/REFERENCIA-IMPERIUM.md`.

use crate::send::{font, SendTarget};
use crate::usuarios::{chat_over_head, VB_WHITE};
use crate::world::World;
use ao_data::ciudades::Faccion;
use ao_data::consts::player_type;
use ao_protocol::ServerPacket;
use vb6compat::VbResult;

/// `PERDON` (V09/ModFacciones.bas:38): oro que cobra el NPC convertidor al renegado.
pub const PERDON: i32 = 100_000;
/// `/RETIRAR` a renegado: nivel mínimo (V09/Protocol.bas:15543, `ELV <= 14` no puede).
pub const NIVEL_RETIRAR: u8 = 15;
/// Milisegundos para repetir `/RETIRAR` y confirmar.
pub const CONFIRMAR_RETIRO_MS: i32 = 60_000;
/// Diferencia de niveles a partir de la cual matar no cuenta (V09/Modulo_UsUaRiOs.bas:1483).
pub const DIFERENCIA_NIVEL_MUERTE: i32 = 10;

pub const MSG_MISMO_BANDO: &str = "Para poder atacar ciudadanos de un mismo ejercito escribe /RETIRAR. Este como consecuencia te quedaras en estado renegado.";

impl World {
    /// Facción de la ciudad de hogar `hogar` (número de sección de `Ciudades.Dat`, desde 1),
    /// según `CiudadesFaccion.dat`.
    pub fn faccion_de_hogar(&self, hogar: i32) -> Option<Faccion> {
        let c = (hogar >= 1)
            .then(|| self.data.ciudades.get(hogar as usize - 1))
            .flatten()?;
        self.data.ciudades_faccion.get(&c.map).map(|e| e.faccion)
    }

    /// `true` si los seis campos de estado (civil y ejércitos) están en 0: lo que deja
    /// `ConnectNewUser` en el VB6 (TCP.bas:464).
    pub fn sin_alineacion(&self, ui: i16) -> bool {
        let f = &self.users[ui as usize].faccion;
        f.ciudadano == 0
            && f.republicano == 0
            && f.renegado == 0
            && f.armada_real == 0
            && f.milicia == 0
            && f.fuerzas_caos == 0
    }

    /// D-094 #1: al entrar, un personaje sin alineación (recién creado o anterior a D-094)
    /// recibe la de su ciudad de hogar: republicano si es de la Milicia (Illiandor, Suramei,
    /// Lindos...), renegado si es del Caos (Orac) y ciudadano imperial en cualquier otro caso
    /// (Nix y demás ciudades de la Sagrada Orden, las neutrales o un hogar desconocido). Es la
    /// regla de V0.9 (`Hogar = cIlliandor` → republicano, si no imperial, V09/TCP.bas:501-506)
    /// extendida a los hogares que acá se pueden elegir con `/HOGAR`. Los GM no se tocan
    /// (su nombre va con el color de GM mientras no tengan alineación, Modulo_UsUaRiOs.bas:1752).
    pub fn alineacion_al_entrar(&mut self, ui: i16, name: &str) {
        if !self.opts.alineacion || !self.sin_alineacion(ui) {
            return;
        }
        let u = &self.users[ui as usize];
        let gm = player_type::ADMIN
            | player_type::DIOS
            | player_type::SEMI_DIOS
            | player_type::CONSEJERO;
        if u.flags.privilegios & gm != 0 {
            return;
        }
        let fac = self.faccion_de_hogar(u.hogar);
        let hogar = u.hogar;
        let f = &mut self.users[ui as usize].faccion;
        let que = match fac {
            Some(Faccion::Milicia) => {
                f.republicano = 1;
                "republicano"
            }
            Some(Faccion::Caos) => {
                f.renegado = 1;
                "renegado"
            }
            _ => {
                f.ciudadano = 1;
                "ciudadano"
            }
        };
        tracing::info!(target: "alineacion",
            "{name}: sin alineación, queda {que} por su hogar ({hogar})");
    }

    /// Ciudadano imperial o Armada (el "bando" imperial de `PuedeAtacar`).
    pub fn es_bando_imperial(&self, ui: i16) -> bool {
        let f = &self.users[ui as usize].faccion;
        f.ciudadano != 0 || f.armada_real == 1
    }

    /// Republicano o Milicia.
    pub fn es_bando_republicano(&self, ui: i16) -> bool {
        let f = &self.users[ui as usize].faccion;
        f.republicano != 0 || f.milicia == 1
    }

    /// D-094 #6: `a` y `b` son del mismo bando civil/militar (imperial o republicano), como
    /// `PuedeAtacar` de V0.9 (V09/SistemaCombate.bas:1557-1627) e InmortalAO
    /// (INM/SistemaCombate.bas:1241-1250). Renegados y Caos pueden atacarse entre sí.
    pub fn mismo_bando(&self, a: i16, b: i16) -> bool {
        (self.es_bando_imperial(a) && self.es_bando_imperial(b))
            || (self.es_bando_republicano(a) && self.es_bando_republicano(b))
    }

    /// D-260: `PuedeAyudar` de V0.9 (V09/modHechizos.bas:1944) e InmortalAO
    /// (INM/SistemaCombate.bas:1370): el renegado (y el Caos) ayudan a cualquiera; el bando
    /// imperial sólo al imperial y el republicano sólo al republicano.
    pub fn puede_ayudar(&self, ui: i16, tu: i16) -> bool {
        if ui == tu || self.users[ui as usize].faccion.renegado != 0 {
            return true;
        }
        if self.es_bando_imperial(ui) && !self.es_bando_imperial(tu) {
            return false;
        }
        if self.es_bando_republicano(ui) && !self.es_bando_republicano(tu) {
            return false;
        }
        true
    }

    /// `true` si la opción está prendida y `ui` no puede ayudar a `tu` (D-260).
    pub fn ayuda_bloqueada_por_bando(&self, ui: i16, tu: i16) -> bool {
        self.opts.alineacion && self.opts.ayuda_por_bando && !self.puede_ayudar(ui, tu)
    }

    fn char_status_area(&mut self, ui: i16) {
        let ci = self.users[ui as usize].ch.char_index;
        let color = self.user_type_color(ui);
        self.send_data(
            SendTarget::ToPCArea,
            ui,
            &ServerPacket::CharStatus {
                char_index: ci,
                priv_: color as i16,
            },
        );
    }

    /// Pone el hogar en la ciudad por defecto de la alineación actual (D-089), si existe.
    fn hogar_segun_alineacion(&mut self, ui: i16) {
        if let Some(h) = self.hogar_de_faccion(ui) {
            self.users[ui as usize].hogar = h as i32;
        }
    }

    /// D-094 #3 y #4: doble clic al NPC convertidor (`NpcType = 18`), `EntrarImperial` /
    /// `EntrarRepublica` de V0.9 (V09/ModFacciones.bas:39-146): sólo renegados sin clan, cobra
    /// [`PERDON`] de oro y cambia el hogar. Además, como InmortalAO (INM/Acciones.bas:286-322),
    /// pone en 0 las muertes de gente de ese bando, para que D-086 no impida enlistarse después.
    /// `nfac`: 1 Imperio, 2 República.
    pub fn convertidor(&mut self, ui: i16, npc_char: i16, nfac: u8) -> VbResult<()> {
        let dice = |w: &mut World, s: &str| w.write(ui, &chat_over_head(s, npc_char, VB_WHITE));
        let imperio = match nfac {
            1 => true,
            2 => false,
            _ => return Ok(()),
        };
        let u = &self.users[ui as usize];
        let f = u.faccion;
        let ya = if imperio { f.ciudadano != 0 } else { f.republicano != 0 };
        if ya {
            dice(
                self,
                if imperio {
                    "¡No puedo hacerte un ciudadano imperial porque ya lo eres!"
                } else {
                    "¡No puedo hacerte republicano porque ya lo eres!"
                },
            );
            return Ok(());
        }
        if f.renegado == 0 || f.fuerzas_caos == 1 || f.armada_real == 1 || f.milicia == 1 {
            dice(
                self,
                "No aceptamos seguidores de facciones enemigas. Sólo un renegado puede pedir el perdón.",
            );
            return Ok(());
        }
        if u.guild_index > 0 {
            dice(
                self,
                "¡Para realizar esta acción no debes pertenecer a ningún clan!",
            );
            return Ok(());
        }
        if u.stats.gld < PERDON {
            dice(
                self,
                &format!("El perdón cuesta {PERDON} monedas de oro, y no las tienes."),
            );
            return Ok(());
        }
        {
            let u = &mut self.users[ui as usize];
            u.stats.gld -= PERDON;
            let f = &mut u.faccion;
            f.renegado = 0;
            f.rango = 0;
            if imperio {
                f.ciudadano = 1;
                f.republicano = 0;
                f.ciudadanos_matados = 0;
                f.armada_matados = 0;
            } else {
                f.republicano = 1;
                f.ciudadano = 0;
                f.republicanos_matados = 0;
                f.milicianos_matados = 0;
            }
        }
        self.hogar_segun_alineacion(ui);
        self.char_status_area(ui);
        self.refresh_char_status(ui)?;
        let gld = self.users[ui as usize].stats.gld;
        self.write(ui, &ServerPacket::UpdateGold { gld });
        dice(
            self,
            if imperio {
                "Bienvenido al Imperio."
            } else {
                "Bienvenido a la República."
            },
        );
        Ok(())
    }

    /// ¿Es el segundo `/RETIRAR` en un minuto? El primero sólo queda anotado: el que llama explica qué se pierde.
    pub(crate) fn confirma_retiro(&mut self, ui: i16) -> bool {
        let t = self.tactual();
        let p = &mut self.users[ui as usize].flags.retirar_pedido;
        let si = *p != 0 && t.wrapping_sub(*p) <= CONFIRMAR_RETIRO_MS;
        // 0 significa "sin pedido": un tick 0 real se guarda como 1.
        *p = if si { 0 } else if t == 0 { 1 } else { t };
        si
    }

    /// D-094 #5: `/RETIRAR` sin pertenecer a un ejército (`HandleRetirarFaccion` de V0.9,
    /// V09/Protocol.bas:15529-15570): el ciudadano o republicano de nivel 15 o más y sin clan
    /// pasa a renegado y su hogar a Rinkel. Como el cliente no pregunta, hay que escribirlo dos
    /// veces en menos de un minuto. Devuelve `false` si el usuario es de un ejército (sigue el
    /// `HandleLeaveFaction` del VB6, frente al Noble).
    pub fn retirar_a_renegado(&mut self, ui: i16) -> VbResult<bool> {
        let u = &self.users[ui as usize];
        let f = u.faccion;
        if f.armada_real == 1 || f.fuerzas_caos == 1 || f.milicia == 1 {
            return Ok(false);
        }
        if f.renegado != 0 {
            self.write_console_msg(1, ui, "Ya sos renegado.", font::INFO);
            return Ok(true);
        }
        if u.flags.privilegios & player_type::USER == 0 {
            return Ok(true);
        }
        if u.stats.elv < NIVEL_RETIRAR {
            self.write_console_msg(
                1,
                ui,
                &format!("Debes ser nivel {NIVEL_RETIRAR} o más para renunciar a tu ciudadanía."),
                font::INFO,
            );
            return Ok(true);
        }
        if u.guild_index > 0 {
            self.write_console_msg(
                1,
                ui,
                "Para volverte renegado no debes pertenecer a ningún clan.",
                font::INFO,
            );
            return Ok(true);
        }
        if !self.confirma_retiro(ui) {
            self.write_console_msg(
                1,
                ui,
                "Si renunciás a tu ciudadanía quedarás en estado renegado: los guardias de las ciudades te atacarán y tu hogar pasará a ser Rinkel. Para volver tendrás que pagar el perdón. Escribí /RETIRAR otra vez para confirmar.",
                font::WARNING,
            );
            return Ok(true);
        }
        {
            let f = &mut self.users[ui as usize].faccion;
            f.renegado = 1;
            f.ciudadano = 0;
            f.republicano = 0;
            f.rango = 0;
        }
        self.hogar_segun_alineacion(ui);
        self.char_status_area(ui);
        self.refresh_char_status(ui)?;
        self.write_console_msg(
            1,
            ui,
            "Has renunciado a tu ciudadanía: ahora sos renegado.",
            font::WARNING,
        );
        Ok(true)
    }

    /// D-102: doble clic a la Veterinaria (`NpcType = 11` en `NPCs.dat`): cura a las mascotas
    /// del usuario que estén en el mapa (versión sin familiares de INM/Acciones.bas:250-273).
    pub fn veterinaria(&mut self, ui: i16, npc_char: i16) {
        let dice = |w: &mut World, s: &str| w.write(ui, &chat_over_head(s, npc_char, VB_WHITE));
        let mascotas = self.users[ui as usize].mascotas_index;
        let mut curadas = 0;
        let mut alguna = false;
        for m in mascotas {
            if m <= 0 {
                continue;
            }
            let Some(n) = self.npcs.get_mut(m as usize) else {
                continue;
            };
            if !n.flags.npc_active {
                continue;
            }
            alguna = true;
            if n.stats.min_hp < n.stats.max_hp {
                n.stats.min_hp = n.stats.max_hp;
                curadas += 1;
            }
        }
        if curadas > 0 {
            dice(self, "Listo, tus mascotas están como nuevas.");
        } else if alguna {
            dice(self, "Tus mascotas están sanas.");
        } else {
            dice(self, "Acércame a tu mascota y veré lo que puedo hacer por ella.");
        }
    }
}

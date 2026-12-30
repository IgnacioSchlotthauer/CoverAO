//! Port de `ModFacciones.bas`: títulos por rango, enlistado, recompensas y
//! los handlers de facción de `Protocol.bas` (Enlist/Information/Reward/
//! LeaveFaction). La expulsión y `QuitarItemsFaccionarios` viven en
//! `muerte.rs`.

use crate::armaduras_faccion::Ejercito;
use crate::inv::{distancia, Obj};
use crate::send::font;
use crate::usuarios::{chat_over_head, VB_WHITE};
use crate::world::World;
use ao_data::consts::{class, npc_type, race};
use ao_protocol::ServerPacket;
use vb6compat::{VbError, VbResult};

/// `matadosArmada` (ModFacciones.bas:536). Rango fuera de 1..9 → 0.
pub fn matados_armada(rango: u8) -> i16 {
    match rango {
        1..=9 => 15 + 10 * rango as i16,
        _ => 0,
    }
}

/// `matadosCaos` (ModFacciones.bas:558). Ojo: salta de 100 a 120.
pub fn matados_caos(rango: u8) -> i16 {
    match rango {
        1..=7 => 30 + 10 * rango as i16,
        8 => 120,
        9 => 130,
        _ => 0,
    }
}

/// `matadosMilicia` (ModFacciones.bas:580). Nunca se usa en el original:
/// `RecompensaMilicia` consulta `matadosArmada` (R-060).
pub fn matados_milicia(rango: u8) -> i16 {
    match rango {
        1..=6 => 10 + 10 * rango as i16,
        _ => 0,
    }
}

/// `bajos` de las rutinas de vestimenta: 1 para Enano o Gnomo.
fn bajos(raza: i32) -> i16 {
    if raza == race::ENANO as i32 || raza == race::GNOMO as i32 {
        1
    } else {
        0
    }
}

/// Vestimenta por clase con base `base` (Clérigo) y paso 2, como los
/// `Select Case` de ModFacciones.bas. Clase no listada → 0 (R-060).
pub fn ropa_por_clase(base: i16, clase: i32, raza: i32) -> i16 {
    let orden = [
        class::CLERIGO,
        class::MAGO,
        class::GUERRERO,
        class::ASESINO,
        class::BARDO,
        class::DRUIDA,
        class::GLADIADOR,
        class::PALADIN,
        class::CAZADOR,
        class::MERCENARIO,
        class::NIGROMANTE,
    ];
    match orden.iter().position(|&c| c as i32 == clase) {
        Some(i) => base + 2 * i as i16 + bajos(raza),
        None => 0,
    }
}

/// Armadura de la Milicia rango ≥4 (ModFacciones.bas:313-318).
pub fn ropa_milicia_alta(clase: i32, raza: i32) -> i16 {
    let magos = [
        class::CLERIGO,
        class::MAGO,
        class::BARDO,
        class::DRUIDA,
        class::NIGROMANTE,
    ];
    let guerreros = [
        class::GUERRERO,
        class::GLADIADOR,
        class::CAZADOR,
        class::MERCENARIO,
        class::PALADIN,
        class::ASESINO,
    ];
    if magos.iter().any(|&c| c as i32 == clase) {
        1592 + bajos(raza)
    } else if guerreros.iter().any(|&c| c as i32 == clase) {
        1590 + bajos(raza)
    } else {
        0
    }
}

/// D-390: tipo de ropa de facción que le toca a cada clase (el mismo reparto que las
/// listas de clases de las armaduras de facción en `obj.dat`): pesada (Guerrero, Paladín,
/// Gladiador, Cazador, Mercenario, Herrero), liviana (Asesino, Ladrón y los trabajadores que
/// visten cuero) o túnica (Clérigo, Mago, Bardo, Druida, Nigromante, Sastre). El Clérigo
/// recibe su túnica (como en el `Select Case` del VB6) y puede comprar la pesada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoRopa {
    Pesada,
    Liviana,
    Tunica,
}

pub fn tipo_ropa(clase: i32) -> TipoRopa {
    let c = clase as u8;
    if [class::CLERIGO, class::MAGO, class::BARDO, class::DRUIDA, class::NIGROMANTE, class::SASTRE].contains(&c) {
        TipoRopa::Tunica
    } else if [class::ASESINO, class::LADRON, class::PESCADOR, class::LENADOR, class::MINERO, class::CARPINTERO].contains(&c) {
        TipoRopa::Liviana
    } else {
        TipoRopa::Pesada
    }
}

/// D-390: ropa de la Milicia por tipo, 1.ª (al enlistarse) o 2.ª jerarquía (rango 4):
/// pesada 1588 / 1590, liviana 1599 / 1601, túnica 1597 / 1592 (+1 para enanos y gnomos).
pub fn ropa_milicia_por_tipo(clase: i32, raza: i32, segunda: bool) -> i16 {
    let base = match (tipo_ropa(clase), segunda) {
        (TipoRopa::Pesada, false) => 1588,
        (TipoRopa::Pesada, true) => 1590,
        (TipoRopa::Liviana, false) => 1599,
        (TipoRopa::Liviana, true) => 1601,
        (TipoRopa::Tunica, false) => 1597,
        (TipoRopa::Tunica, true) => 1592,
    };
    base + bajos(raza)
}

/// Suma de Integers de VB6: desborde → error 6.
fn suma(v: &[i16]) -> VbResult<i16> {
    v.iter()
        .try_fold(0i16, |a, &b| a.checked_add(b).ok_or(VbError::Overflow))
}

/// D-410 (`corregir_facciones`): qué pasó al querer entregar una ropa de facción.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Entrega {
    Dada,
    YaLaTiene,
    FaltaNivel(u8),
}

impl World {
    /// D-410: ropa de 1.ª o 2.ª jerarquía de `e` que le toca a `ui` (la de su tipo, D-390).
    fn ropa_de_ejercito(&self, ui: i16, e: Ejercito, segunda: bool) -> i16 {
        let (c, z) = (self.users[ui as usize].clase, self.users[ui as usize].raza);
        match (e, segunda) {
            (Ejercito::Armada, false) => self.ropa_clase(1544, c, z),
            (Ejercito::Armada, true) => self.ropa_clase(1566, c, z),
            (Ejercito::Caos, false) => self.ropa_clase(1500, c, z),
            (Ejercito::Caos, true) => self.ropa_clase(1522, c, z),
            (Ejercito::Milicia, s) => ropa_milicia_por_tipo(c, z, s),
        }
    }

    /// D-410: ¿tiene (en el inventario o en el banco) alguna ropa de `e` de esa jerarquía?
    fn tiene_ropa_de(&self, ui: i16, e: Ejercito, jerarquia: u8) -> bool {
        let u = &self.users[ui as usize];
        u.invent
            .object
            .iter()
            .chain(u.banco_invent.object.iter())
            .filter(|o| o.obj_index > 0)
            .any(|o| {
                self.ejercito_de_obj(o.obj_index) == Some(e)
                    && self.obj(o.obj_index).map(|d| d.jerarquia).unwrap_or(0) == jerarquia
            })
    }

    /// D-410: entrega la ropa si no la tiene y le da el nivel (`MinELV`: 40 la 1.ª, 43 la 2.ª).
    fn entregar_ropa(&mut self, ui: i16, e: Ejercito, segunda: bool) -> Entrega {
        let oi = self.ropa_de_ejercito(ui, e, segunda);
        // D-647: una sola vez; si la pierde, la vende el Intendente.
        let bit = if segunda { 2 } else { 1 };
        if self.opts.rangos_faccion_v2 && self.users[ui as usize].carrera.entregado & bit != 0 {
            return Entrega::YaLaTiene;
        }
        if oi <= 0 || self.tiene_ropa_de(ui, e, bit) {
            if oi > 0 {
                self.users[ui as usize].carrera.entregado |= bit;
            }
            return Entrega::YaLaTiene;
        }
        let nivel = self.obj(oi).map(|o| o.min_elv).unwrap_or(0);
        if nivel > self.users[ui as usize].stats.elv {
            return Entrega::FaltaNivel(nivel);
        }
        if self.opts.rangos_faccion_v2 {
            // D-465: con el inventario lleno queda pendiente (el VB6 la tira al piso).
            if !self.meter_item_en_inventario(ui, Obj { obj_index: oi, amount: 1 }) {
                self.info(ui, "No tenés lugar para tu armadura: hacé espacio y volvé a pedir tu /RECOMPENSA.");
                return Entrega::Dada;
            }
            self.users[ui as usize].carrera.entregado |= bit;
        } else {
            self.dar_ropa(ui, oi);
        }
        let j = if segunda { "2ª" } else { "1ª" };
        self.info(ui, &format!("Recibiste tu armadura de {j} Jerarquía."));
        Entrega::Dada
    }

    /// D-410 (regla del dueño: la armadura de facción se consigue después del nivel 40 y de
    /// matar cierta cantidad de personajes). Al enlistarse o al pedir `/RECOMPENSA` entrega la
    /// ropa que corresponde y falta: la de 2.ª desde el rango que la da (6, la Milicia 4) y el
    /// nivel 43; si no, la de 1.ª desde el nivel 40. Las muertes son las de enlistarse (1.ª) y
    /// las de los rangos (2.ª). Sin el nivel no se entrega (no se carga una armadura que no se
    /// puede vestir): se avisa y se entrega en la próxima `/RECOMPENSA`.
    /// D-465: con `rangos_faccion_v2`, la de 1.ª desde el rango 3 y la de 2.ª desde el 6.
    pub(crate) fn entregar_ropa_pendiente(&mut self, ui: i16, e: Ejercito) {
        let mut aviso = Vec::new();
        let rango = self.users[ui as usize].faccion.rango;
        if rango < self.rango_de_jerarquia(e, 1) {
            return;
        }
        if rango >= self.rango_de_jerarquia(e, 2) {
            match self.entregar_ropa(ui, e, true) {
                Entrega::FaltaNivel(n) => aviso.push(format!(
                    "Tu armadura de 2ª Jerarquía te espera: volvé a pedir tu recompensa (/RECOMPENSA) cuando llegues a nivel {n}."
                )),
                _ => return,
            }
        }
        match self.entregar_ropa(ui, e, false) {
            Entrega::FaltaNivel(n) => aviso.push(format!(
                "Tu armadura de 1ª Jerarquía te espera: volvé a pedir tu recompensa (/RECOMPENSA) cuando llegues a nivel {n}."
            )),
            Entrega::Dada | Entrega::YaLaTiene => {}
        }
        for m in aviso {
            self.info(ui, &m);
        }
    }

    /// Ropa al enlistarse. Con `corregir_facciones` (D-410), sólo con el nivel de la ropa;
    /// devuelve `false` si queda pendiente (y ya avisó).
    fn ropa_al_enlistarse(&mut self, ui: i16, e: Ejercito, ropa_vb6: i16) -> bool {
        if !self.opts.corregir_facciones {
            self.dar_ropa(ui, ropa_vb6);
            return true;
        }
        if self.opts.rangos_faccion_v2 {
            // D-465: la de 1.ª es del rango 3.
            return false;
        }
        match self.entregar_ropa(ui, e, false) {
            Entrega::FaltaNivel(n) => {
                self.info(
                    ui,
                    &format!("Tu armadura de 1ª Jerarquía te espera: pedila con /RECOMPENSA cuando llegues a nivel {n}."),
                );
                false
            }
            _ => true,
        }
    }
}

impl World {
    /// `WriteChatOverHead(UserIndex, msg, str(Npclist(TargetNPC).Char.CharIndex), vbWhite)`.
    fn noble_dice(&mut self, ui: i16, msg: &str) {
        let tn = self.users[ui as usize].flags.target_npc;
        let ci = self.npcs[tn as usize].ch.char_index;
        self.write(ui, &chat_over_head(msg, ci, VB_WHITE));
    }

    fn enviar_char_status(&mut self, ui: i16) {
        let ci = self.users[ui as usize].ch.char_index;
        let color = self.user_type_color(ui);
        self.send_data(
            crate::send::SendTarget::ToPCArea,
            ui,
            &ServerPacket::CharStatus {
                char_index: ci,
                priv_: color as i16,
            },
        );
    }

    /// Entrega una vestimenta: `MeterItemEnInventario` o al piso.
    fn dar_ropa(&mut self, ui: i16, obj_index: i16) {
        let mi_obj = Obj {
            obj_index,
            amount: 1,
        };
        if !self.meter_item_en_inventario(ui, mi_obj) {
            let pos = self.users[ui as usize].pos;
            self.tirar_item_al_piso(pos, mi_obj, true);
        }
    }

    /// Vestimenta por clase. D-097 (`corregir_facciones`): las clases que el `Select Case` del
    /// VB6 no lista (Ladrón y las trabajadoras, por el `Case eClass.nigromante` duplicado,
    /// ModFacciones.bas:63-65) reciben una en vez de nada. D-390: la de su tipo de ropa
    /// (Ladrón y trabajadores de cuero la del Asesino, Herrero la del Mercenario, Sastre la del
    /// Mago), no la pesada del Mercenario para todos.
    fn ropa_clase(&self, base: i16, clase: i32, raza: i32) -> i16 {
        match ropa_por_clase(base, clase, raza) {
            0 if self.opts.corregir_facciones => {
                let como = match tipo_ropa(clase) {
                    TipoRopa::Pesada => class::MERCENARIO,
                    TipoRopa::Liviana => class::ASESINO,
                    TipoRopa::Tunica => class::MAGO,
                };
                ropa_por_clase(base, como as i32, raza)
            }
            r => r,
        }
    }

    /// `.GuildIndex > 0 And modGuilds.GuildFounder(.GuildIndex) = .name And
    /// modGuilds.GuildAlignment(.GuildIndex) = "Neutro"` (ModFacciones.bas:113-121).
    fn es_fundador_clan_neutro(&self, ui: i16) -> bool {
        let u = &self.users[ui as usize];
        let gi = u.guild_index;
        // D-530: con los roles el que no puede dejarlo es el líder.
        let suyo = if self.opts.clanes_con_roles { self.guild_leader(gi) } else { self.guild_founder(gi) };
        // D-612: el líder se enlista y después pasa el clan a su ejército.
        gi > 0 && !self.opts.clanes_de_faccion && suyo == u.name && self.guild_alignment(gi) == "Neutro"
    }

    /// `If GuildAlignment(GuildIndex) = "Neutro" Then m_EcharMiembroDeClan(-1, name)`
    /// + mensaje (ModFacciones.bas:146-151).
    fn echar_de_clan_neutro(&mut self, ui: i16) -> VbResult<()> {
        let gi = self.users[ui as usize].guild_index;
        if gi > 0 && !self.opts.clanes_de_faccion && self.guild_alignment(gi) == "Neutro" {
            let name = self.users[ui as usize].name.clone();
            self.m_echar_miembro_de_clan(-1, &name)?;
            self.write_console_msg(
                1,
                ui,
                "Has sido expulsado del clan por tu nueva facción.",
                font::GUILD,
            );
        }
        Ok(())
    }

    /// `FACCIONES/Reenlistadas` del charfile (D-086). CoverAO no lo guarda en memoria: sólo lo
    /// escriben los GMs y el clan con 200 al echar a alguien en forma definitiva
    /// (Protocol.bas:10937, :11011). Vacío o no numérico = 0.
    fn reenlistadas(&self, ui: i16) -> i32 {
        let path = self.paths.charfile(&self.users[ui as usize].name);
        let v = vb6compat::ini::get_var(&path, "FACCIONES", "Reenlistadas");
        vb6compat::strings::val(&v) as i32
    }

    /// D-086: chequeos de AO 0.13 (ao-server ModFacciones.bas `EnlistarArmadaReal` y
    /// `EnlistarCaos`): matar gente de la propia facción (`propios_matados > 0`, sólo Armada y
    /// Milicia) y más de 4 reenlistadas (200 = expulsión definitiva). Devuelve `true` si rechaza.
    fn rechazo_013(
        &mut self,
        ui: i16,
        propios_matados: Option<(i16, &str)>,
        demasiadas: &str,
        definitiva: &str,
    ) -> bool {
        if !self.opts.facciones_013 {
            return false;
        }
        if let Some((m, msg)) = propios_matados {
            if m > 0 {
                self.noble_dice(ui, msg);
                return true;
            }
        }
        let r = self.reenlistadas(ui);
        if r > 4 {
            self.noble_dice(ui, if r == 200 { definitiva } else { demasiadas });
            return true;
        }
        false
    }

    /// D-086: al enlistarse suma una reenlistada y, la primera vez, guarda nivel, fecha y
    /// muertes al ingresar (`NivelIngreso`, `FechaIngreso`, `MatadosIngreso`, que `/INFO` ya
    /// muestra, Modulo_UsUaRiOs.bas:860-861).
    fn anotar_ingreso_013(&mut self, ui: i16, matados: i16) {
        if !self.opts.facciones_013 {
            return;
        }
        let r = self.reenlistadas(ui);
        let path = self.paths.charfile(&self.users[ui as usize].name);
        let w = |k: &str, v: String| crate::clan::wv(&path, "FACCIONES", k, Some(&v));
        w("Reenlistadas", (r + 1).to_string());
        if r == 0 {
            let hoy = self.now();
            w(
                "NivelIngreso",
                self.users[ui as usize].stats.elv.to_string(),
            );
            w(
                "FechaIngreso",
                format!("{}-{}-{}", hoy.year, hoy.month, hoy.day),
            );
            w("MatadosIngreso", matados.to_string());
        }
    }

    /// `EnlistarCaos` (ModFacciones.bas:9).
    pub fn enlistar_caos(&mut self, ui: i16) -> VbResult<()> {
        let f = &self.users[ui as usize].faccion;
        let matados = suma(&[
            f.renegados_matados,
            f.armada_matados,
            f.ciudadanos_matados,
            f.milicianos_matados,
            f.republicanos_matados,
        ])?;
        if f.fuerzas_caos != 0 {
            self.noble_dice(ui, "Ya perteneces a la horda del caos Traeme Mas almas.");
            return Ok(());
        }
        // D-094 #7: el Caos sólo acepta renegados (V09/ModFacciones.bas:157-160). El VB6 acepta
        // a cualquiera y deja `Ciudadano = 1` junto con `FuerzasCaos = 1`.
        if self.opts.alineacion && (f.renegado == 0 || f.armada_real == 1 || f.milicia == 1) {
            self.noble_dice(
                ui,
                "No aceptamos seguidores de otras facciones. Sólo los renegados pueden unirse a la horda.",
            );
            return Ok(());
        }
        if matados < 30 {
            self.noble_dice(
                ui,
                &format!(
                    "Para unirte a nuestras fuerzas debes matar al menos 30 enemigos, solo has matado {matados}"
                ),
            );
            return Ok(());
        }
        if self.users[ui as usize].stats.elv < 40 {
            self.noble_dice(
                ui,
                "Para unirte a nuestras fuerzas debes ser al menos Nivel 40.",
            );
            return Ok(());
        }
        if self.rechazo_013(
            ui,
            None,
            "Has sido expulsado de las fuerzas oscuras demasiadas veces!",
            "Has sido expulsado de las fuerzas oscuras y durante tu rebeldia has atacado a mi ejercito. Vete de aqui!",
        ) {
            return Ok(());
        }
        self.anotar_ingreso_013(ui, matados);
        {
            let f = &mut self.users[ui as usize].faccion;
            f.fuerzas_caos = 1;
            f.renegado = 0;
            f.rango = 1;
            if self.opts.alineacion {
                f.ciudadano = 0;
                f.republicano = 0;
            }
        }
        self.enviar_char_status(ui);
        self.empezar_carrera(ui, Ejercito::Caos);
        let (clase, raza) = (self.users[ui as usize].clase, self.users[ui as usize].raza);
        let ropa = self.ropa_clase(1500, clase, raza);
        if self.ropa_al_enlistarse(ui, Ejercito::Caos, ropa) {
            self.noble_dice(ui, "¡¡¡Bienvenido a la Horda del Caos!!!, aqui tienes tus vestimentas. Cumple bien tu labor exterminando Criminales y me encargaré de recompensarte.");
        } else {
            self.noble_dice(ui, "¡¡¡Bienvenido a la Horda del Caos!!! Cumple bien tu labor exterminando Criminales y me encargaré de recompensarte.");
        }
        Ok(())
    }

    /// El nivel para entrar a la Sagrada Orden y a la Milicia: 25 en el VB6 (ModFacciones.bas:102 y :172); el dueño lo
    /// quiere igual al del Caos (D-651). Si no llega, el noble se lo dice.
    fn falta_nivel_de_ejercito(&mut self, ui: i16) -> bool {
        let nivel = self.opts.nivel_enlistarse;
        let falta = self.users[ui as usize].stats.elv < nivel;
        if falta {
            self.noble_dice(ui, &format!("Para unirte a nuestras fuerzas debes ser al menos de nivel {nivel}"));
        }
        falta
    }

    /// `EnlistarMilicia` (ModFacciones.bas:83).
    pub fn enlistar_milicia(&mut self, ui: i16) -> VbResult<()> {
        let f = &self.users[ui as usize].faccion;
        // D-094 #7: como V0.9 (V09/ModFacciones.bas:257-269) también cuentan los del Caos y
        // hacen falta 15. El VB6: renegados + Armada + ciudadanos, 10.
        let (matados, minimo) = if self.opts.alineacion {
            (
                suma(&[
                    f.renegados_matados,
                    f.caos_matados,
                    f.armada_matados,
                    f.ciudadanos_matados,
                ])?,
                15,
            )
        } else {
            (
                suma(&[f.renegados_matados, f.armada_matados, f.ciudadanos_matados])?,
                10,
            )
        };
        if f.milicia == 1 {
            self.noble_dice(
                ui,
                "Ya perteneces a las tropas milicianas Ve a combatir enemigos",
            );
            return Ok(());
        }
        if f.republicano == 0 {
            self.noble_dice(
                ui,
                "No aceptamos otros seguidores de otras Facciones en la Milicia Republicana.",
            );
            return Ok(());
        }
        if f.fuerzas_caos == 1 || f.armada_real == 1 {
            self.noble_dice(ui, "Sal de aqui, Asqueroso enemigo.");
            return Ok(());
        }
        if matados < minimo {
            self.noble_dice(
                ui,
                &format!(
                    "Para unirte a nuestras fuerzas debes matar al menos {minimo} enemigos, solo has matado {matados}"
                ),
            );
            return Ok(());
        }
        if self.falta_nivel_de_ejercito(ui) {
            return Ok(());
        }
        if self.es_fundador_clan_neutro(ui) {
            self.noble_dice(ui, "Eres el fundador de un clan neutro");
            return Ok(());
        }
        let propios = self.users[ui as usize].faccion.republicanos_matados;
        if self.rechazo_013(
            ui,
            Some((
                propios,
                "Has asesinado gente inocente, no aceptamos asesinos en la Milicia Republicana!",
            )),
            "Has sido expulsado de la Milicia Republicana demasiadas veces!",
            "Has sido expulsado de la Milicia Republicana en forma definitiva. Vete de aqui!",
        ) {
            return Ok(());
        }
        self.anotar_ingreso_013(ui, propios);
        {
            let f = &mut self.users[ui as usize].faccion;
            f.milicia = 1;
            f.republicano = 0;
            f.rango = 1;
        }
        self.enviar_char_status(ui);
        self.empezar_carrera(ui, Ejercito::Milicia);
        let raza = self.users[ui as usize].raza;
        // D-097: 1587 es "Armadura de Nigromante Imperial (Bajos)" (`Real=1`); la de la
        // Milicia para enanos y gnomos es 1589.
        let ropa = if self.opts.corregir_facciones {
            // D-390: pesada, liviana o túnica según la clase (antes 1588 para todos).
            ropa_milicia_por_tipo(self.users[ui as usize].clase, raza, false)
        } else if bajos(raza) == 1 {
            1587
        } else {
            1588
        };
        if self.ropa_al_enlistarse(ui, Ejercito::Milicia, ropa) {
            self.noble_dice(ui, "Bienvenido a la Milicia Republicana, aqui tienes tu Armadura. Cumple bien tu labor exterminando Criminales y me encargaré de recompensarte.");
        } else {
            self.noble_dice(ui, "Bienvenido a la Milicia Republicana. Cumple bien tu labor exterminando Criminales y me encargaré de recompensarte.");
        }
        self.echar_de_clan_neutro(ui)?;
        if self.users[ui as usize].flags.navegando != 0 {
            self.refresh_char_status(ui)?;
        }
        Ok(())
    }

    /// `EnlistarArmadaReal` (ModFacciones.bas:158).
    pub fn enlistar_armada_real(&mut self, ui: i16) -> VbResult<()> {
        let f = &self.users[ui as usize].faccion;
        if f.armada_real == 1 {
            self.noble_dice(
                ui,
                "¡Ya perteneces a las tropas reales! Ve a combatir criminales",
            );
            return Ok(());
        }
        if f.ciudadano != 1 {
            self.noble_dice(
                ui,
                "No aceptamos otros seguidores de otras Facciones en la armada imperial.",
            );
            return Ok(());
        }
        if f.fuerzas_caos == 1 || f.milicia == 1 {
            self.noble_dice(ui, "Sal de aqui, Asqueroso enemigo.");
            return Ok(());
        }
        let matados = suma(&[
            f.renegados_matados,
            f.republicanos_matados,
            f.milicianos_matados,
            f.caos_matados,
        ])?;
        if matados < 15 {
            self.noble_dice(
                ui,
                &format!(
                    "Para unirte a nuestras fuerzas debes matar al menos 15 enemigos, solo has matado {matados}"
                ),
            );
            return Ok(());
        }
        if self.falta_nivel_de_ejercito(ui) {
            return Ok(());
        }
        if self.es_fundador_clan_neutro(ui) {
            self.noble_dice(ui, "Eres el fundador de un clan neutro");
            return Ok(());
        }
        let propios = self.users[ui as usize].faccion.ciudadanos_matados;
        if self.rechazo_013(
            ui,
            Some((
                propios,
                "Has asesinado gente inocente, no aceptamos asesinos en las tropas reales!",
            )),
            "Has sido expulsado de las fuerzas reales demasiadas veces!",
            "Has sido expulsado de las fuerzas reales en forma definitiva. Vete de aqui!",
        ) {
            return Ok(());
        }
        self.anotar_ingreso_013(ui, propios);
        {
            let f = &mut self.users[ui as usize].faccion;
            f.armada_real = 1;
            f.ciudadano = 0;
            f.rango = 1;
        }
        self.enviar_char_status(ui);
        self.empezar_carrera(ui, Ejercito::Armada);
        let (clase, raza) = (self.users[ui as usize].clase, self.users[ui as usize].raza);
        let ropa = self.ropa_clase(1544, clase, raza);
        if self.ropa_al_enlistarse(ui, Ejercito::Armada, ropa) {
            self.noble_dice(ui, "Bienvenido al Ejército Imperial, aqui tienes tus vestimentas. Cumple bien tu labor exterminando Criminales y me encargaré de recompensarte.");
        } else {
            self.noble_dice(ui, "Bienvenido al Ejército Imperial. Cumple bien tu labor exterminando Criminales y me encargaré de recompensarte.");
        }
        self.echar_de_clan_neutro(ui)?;
        if self.users[ui as usize].flags.navegando != 0 {
            self.refresh_char_status(ui)?;
        }
        Ok(())
    }

    /// Parte común de las recompensas: chequea el umbral y sube de rango.
    /// Devuelve el rango nuevo o `None` si no alcanzó.
    fn subir_rango(
        &mut self,
        ui: i16,
        tope: u8,
        matados: i16,
        umbral: fn(u8) -> i16,
        que: &str,
    ) -> Option<u8> {
        let rango = self.users[ui as usize].faccion.rango;
        if rango == tope {
            return None;
        }
        let falta = umbral(rango) as i32;
        if (matados as i32) < falta {
            let msg = format!(
                "Mata {} {que} más para recibir la próxima Recompensa",
                falta - matados as i32
            );
            self.noble_dice(ui, &msg);
            return None;
        }
        // `Rango + 1` sobre Byte: con tope 10/7 nunca llega a 255.
        let f = &mut self.users[ui as usize].faccion;
        f.rango = f.rango.wrapping_add(1);
        Some(f.rango)
    }

    /// `RecompensaArmadaReal` (ModFacciones.bas:241).
    pub fn recompensa_armada_real(&mut self, ui: i16) -> VbResult<()> {
        if self.users[ui as usize].faccion.rango == 10 {
            if self.opts.corregir_facciones {
                self.entregar_ropa_pendiente(ui, Ejercito::Armada);
            }
            return Ok(());
        }
        let f = &self.users[ui as usize].faccion;
        let matados = suma(&[
            f.renegados_matados,
            f.caos_matados,
            f.milicianos_matados,
            f.republicanos_matados,
        ])?;
        let subio = self.subir_rango(ui, 10, matados, matados_armada, "Criminales");
        if self.opts.corregir_facciones {
            self.entregar_ropa_pendiente(ui, Ejercito::Armada);
        } else if let Some(r) = subio {
            if r >= 6 {
                let (c, z) = (self.users[ui as usize].clase, self.users[ui as usize].raza);
                let ropa = self.ropa_clase(1566, c, z);
                self.dar_ropa(ui, ropa);
            }
        }
        Ok(())
    }

    /// `RecompensaMilicia` (ModFacciones.bas:297). Usa `matadosArmada` (R-060).
    pub fn recompensa_milicia(&mut self, ui: i16) -> VbResult<()> {
        if self.users[ui as usize].faccion.rango == 7 {
            if self.opts.corregir_facciones {
                self.entregar_ropa_pendiente(ui, Ejercito::Milicia);
            }
            return Ok(());
        }
        let f = &self.users[ui as usize].faccion;
        let mut matados = suma(&[f.renegados_matados, f.armada_matados, f.ciudadanos_matados])?;
        if self.opts.alineacion {
            // Los mismos enemigos que al enlistarse (V09/ModFacciones.bas:515).
            matados = suma(&[matados, f.caos_matados])?;
        }
        // D-097: la tabla de la Milicia (20, 30... 70), que el VB6 deja sin uso (R-060).
        let umbral: fn(u8) -> i16 = if self.opts.corregir_facciones {
            matados_milicia
        } else {
            matados_armada
        };
        let subio = self.subir_rango(ui, 7, matados, umbral, "Criminales");
        if self.opts.corregir_facciones {
            // D-390: la de su tipo (el Asesino ya no recibe la pesada y las clases sin `Case`,
            // D-097, tampoco); D-410: con el nivel y sin repetirla.
            self.entregar_ropa_pendiente(ui, Ejercito::Milicia);
        } else if let Some(r) = subio {
            if r >= 4 {
                let (c, z) = (self.users[ui as usize].clase, self.users[ui as usize].raza);
                self.dar_ropa(ui, ropa_milicia_alta(c, z));
            }
        }
        Ok(())
    }

    /// `RecompensaCaos` (ModFacciones.bas:331).
    pub fn recompensa_caos(&mut self, ui: i16) -> VbResult<()> {
        if self.users[ui as usize].faccion.rango == 10 {
            if self.opts.corregir_facciones {
                self.entregar_ropa_pendiente(ui, Ejercito::Caos);
            }
            return Ok(());
        }
        let f = &self.users[ui as usize].faccion;
        // D-097: el VB6 copió la suma de la Armada (cuenta a los del propio Caos y no a los
        // imperiales, ModFacciones.bas:341); la de V0.9 es la de `EnlistarCaos`
        // (V09/ModFacciones.bas:567).
        let matados = if self.opts.corregir_facciones {
            suma(&[
                f.renegados_matados,
                f.armada_matados,
                f.ciudadanos_matados,
                f.milicianos_matados,
                f.republicanos_matados,
            ])?
        } else {
            suma(&[
                f.renegados_matados,
                f.caos_matados,
                f.milicianos_matados,
                f.republicanos_matados,
            ])?
        };
        let subio = self.subir_rango(ui, 10, matados, matados_caos, "enemigos");
        if self.opts.corregir_facciones {
            self.entregar_ropa_pendiente(ui, Ejercito::Caos);
        } else if let Some(r) = subio {
            if r >= 6 {
                let (c, z) = (self.users[ui as usize].clase, self.users[ui as usize].raza);
                let ropa = self.ropa_clase(1522, c, z);
                self.dar_ropa(ui, ropa);
            }
        }
        Ok(())
    }

    /// Validación común de Enlist/Information/Reward (Protocol.bas:5195-5320).
    /// Devuelve la facción del NPC noble o `None` si hay que salir.
    fn validar_noble(&mut self, ui: i16, lejos: &str) -> VbResult<Option<u8>> {
        let tn = self.users[ui as usize].flags.target_npc;
        if tn == 0 {
            self.write_console_msg(
                1,
                ui,
                "Primero tenés que seleccionar un personaje: hacé clic izquierdo sobre él.",
                font::INFO,
            );
            return Ok(None);
        }
        let n = self.npc(tn as i32)?;
        if n.npc_type != npc_type::NOBLE as i32 || self.users[ui as usize].flags.muerto != 0 {
            return Ok(None);
        }
        let (npos, fac) = (n.pos, n.flags.faccion);
        if distancia(self.users[ui as usize].pos, npos) > 4 {
            self.write_console_msg(1, ui, lejos, font::INFO);
            return Ok(None);
        }
        Ok(Some(fac))
    }

    /// `HandleEnlist` (Protocol.bas:5195).
    pub fn handle_enlist(&mut self, ui: i16) -> VbResult<()> {
        let noble = self.validar_noble(ui, "Debes acercarte más.")?;
        let veto = self.dias_de_veto(ui);
        if noble.is_some_and(|f| f != 0) && veto > 0 {
            let dias = if veto == 1 { "1 día".to_string() } else { format!("{veto} días") };
            self.noble_dice(ui, &format!("Fuiste expulsado por atacar a los tuyos. Volvé en {dias}."));
            return Ok(());
        }
        match noble {
            Some(1) => self.enlistar_armada_real(ui),
            Some(3) => self.enlistar_caos(ui),
            Some(2) => self.enlistar_milicia(ui),
            _ => Ok(()),
        }
    }

    /// D-465: el ejército del noble de facción `fac`, si `ui` es de los suyos; si no, el noble se
    /// lo dice (los textos del VB6).
    fn ejercito_del_noble(&mut self, ui: i16, fac: u8) -> Option<Ejercito> {
        let (e, no) = match fac {
            1 => (Ejercito::Armada, "No perteneces a las tropas reales!!!"),
            2 => (Ejercito::Milicia, "No perteneces a la tropas milicianas!!!"),
            3 => (Ejercito::Caos, "No perteneces a la legión oscura!!!"),
            _ => return None,
        };
        if self.ejercito_de(ui) == Some(e) {
            return Some(e);
        }
        self.noble_dice(ui, no);
        None
    }

    /// `HandleInformation` (Protocol.bas:5234). Ojo: sólo distingue facción 0
    /// (real) del resto (caos), aunque los nobles reales tengan Faccion=1 (R-061).
    pub fn handle_information(&mut self, ui: i16) -> VbResult<()> {
        let Some(fac) = self.validar_noble(ui, "Estás demasiado lejos.")? else {
            return Ok(());
        };
        if self.opts.rangos_faccion_v2 {
            if let Some(e) = self.ejercito_del_noble(ui, fac) {
                let s = self.informacion_rango(ui, e);
                self.noble_dice(ui, &s);
                self.info(ui, &s);
            }
            return Ok(());
        }
        let f = &self.users[ui as usize].faccion;
        if fac == 0 {
            if f.armada_real == 0 {
                self.noble_dice(ui, "No perteneces a las tropas reales!!!");
                return Ok(());
            }
            self.noble_dice(ui, "Tu deber es combatir criminales, cada 100 criminales que derrotes te daré una recompensa.");
        } else {
            if f.fuerzas_caos == 0 {
                self.noble_dice(ui, "No perteneces a la legión oscura!!!");
                return Ok(());
            }
            self.noble_dice(ui, "Tu deber es sembrar el caos y la desesperanza, cada 100 ciudadanos que derrotes te daré una recompensa.");
        }
        Ok(())
    }

    /// `HandleReward` (Protocol.bas:5279).
    pub fn handle_reward(&mut self, ui: i16) -> VbResult<()> {
        let Some(fac) = self.validar_noble(ui, "Estás demasiado lejos.")? else {
            return Ok(());
        };
        if self.opts.rangos_faccion_v2 {
            if let Some(e) = self.ejercito_del_noble(ui, fac) {
                let s = self.recompensa_rango(ui, e)?;
                self.noble_dice(ui, &s);
                self.info(ui, &s);
            }
            return Ok(());
        }
        let f = self.users[ui as usize].faccion;
        match fac {
            1 => {
                if f.armada_real == 0 {
                    self.noble_dice(ui, "No perteneces a las tropas reales!!!");
                    return Ok(());
                }
                self.recompensa_armada_real(ui)
            }
            3 => {
                if f.fuerzas_caos == 0 {
                    self.noble_dice(ui, "No perteneces a la legión oscura!!!");
                    return Ok(());
                }
                self.recompensa_caos(ui)
            }
            2 => {
                if f.milicia == 0 {
                    self.noble_dice(ui, "No perteneces a la tropas milicianas!!!");
                    return Ok(());
                }
                self.recompensa_milicia(ui)
            }
            _ => Ok(()),
        }
    }

    /// `HandleLeaveFaction` (Protocol.bas:6214).
    pub fn handle_leave_faction(&mut self, ui: i16) -> VbResult<()> {
        if self.users[ui as usize].flags.muerto == 1 {
            self.write_console_msg(1, ui, "¡¡Estás muerto!!", font::INFO);
            return Ok(());
        }
        // D-094 #5: sin ejército, `/RETIRAR` (dos veces) vuelve renegado; no hace falta Noble.
        if self.opts.alineacion && self.retirar_a_renegado(ui)? {
            return Ok(());
        }
        let tn = self.users[ui as usize].flags.target_npc;
        if tn == 0 {
            self.write_console_msg(
                1,
                ui,
                "Primero tenés que seleccionar un personaje: hacé clic izquierdo sobre él.",
                font::INFO,
            );
            return Ok(());
        }
        let n = self.npc(tn as i32)?;
        if n.npc_type != npc_type::NOBLE as i32 {
            return Ok(());
        }
        let fac = n.flags.faccion;
        let f = self.users[ui as usize].faccion;
        // D-651: entró cuando se pedía menos nivel y, si se va, no puede volver hasta tenerlo.
        let desde = self.opts.nivel_enlistarse;
        let suyo = (f.armada_real == 1 && fac == 1) || (f.milicia == 1 && fac == 2) || (f.fuerzas_caos == 1 && fac == 3);
        if suyo && self.users[ui as usize].stats.elv < desde && !self.confirma_retiro(ui) {
            let t = format!("Si te vas perdés tu rango y las armaduras del ejército, y no vas a poder volver hasta el nivel {desde}. Escribí /RETIRAR otra vez para confirmar.");
            self.write_console_msg(1, ui, &t, font::WARNING);
            return Ok(());
        }
        if f.armada_real == 1 {
            if fac == 1 {
                // `Optional Expulsado As Boolean = True` y no se pasa (R-061).
                self.expulsar_faccion_real(ui, true)?;
                self.noble_dice(
                    ui,
                    "Serás bienvenido a la Sagrada Orden si deseas regresar.",
                );
            } else {
                self.noble_dice(ui, "Sal de aquí Enemigo");
            }
        } else if f.fuerzas_caos == 1 {
            if fac == 3 {
                self.expulsar_faccion_caos(ui, false)?;
                self.noble_dice(ui, "Ya volverás arrastrandote.");
            } else {
                self.noble_dice(ui, "Sal de aquí maldito criminal");
            }
        } else if f.milicia == 1 {
            if fac == 2 {
                self.expulsar_faccion_milicia(ui, false)?;
                self.noble_dice(ui, "Que tengas un buen camino!!");
            } else {
                self.noble_dice(ui, "Sal de aquí maldito criminal");
            }
        } else {
            self.noble_dice(ui, "¡No perteneces a ninguna facción!");
        }
        Ok(())
    }
}

/// `TituloCaos` (ModFacciones.bas:470). Rango fuera de 1..10 → "".
pub fn titulo_caos(rango: u8) -> &'static str {
    match rango {
        1 => "Miembro de las Hordas",
        2 => "Guerrero del Caos",
        3 => "Teniente del Caos",
        4 => "Comandante del Caos",
        5 => "General del Caos",
        6 => "Elite del Caos",
        7 => "Asolador de las Sombras",
        8 => "Caballero Negro",
        9 => "Emisario de las Sombras",
        10 => "Avatar del Apocalipsis",
        _ => "",
    }
}

/// `TituloReal` (ModFacciones.bas:494).
pub fn titulo_real(rango: u8) -> &'static str {
    match rango {
        1 => "Legionario",
        2 => "Soldado Real",
        3 => "Teniente Real",
        4 => "Comandante Real",
        5 => "General Real",
        6 => "Elite Real",
        7 => "Guardian del Bien",
        8 => "Caballero Imperial",
        9 => "Justiciero",
        10 => "Guardia Imperial",
        _ => "",
    }
}

/// `TituloMilicia` (ModFacciones.bas:518). Sólo 7 rangos.
pub fn titulo_milicia(rango: u8) -> &'static str {
    match rango {
        1 => "Milicia de Reserva",
        2 => "Miliciano",
        3 => "Miliciano Elite",
        4 => "Soldado de la República",
        5 => "Soldado Raso",
        6 => "Soldado Elite",
        7 => "Comandante de la República",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titulos() {
        // ModFacciones.bas:470-540
        assert_eq!(titulo_caos(10), "Avatar del Apocalipsis");
        assert_eq!(titulo_real(1), "Legionario");
        assert_eq!(titulo_milicia(7), "Comandante de la República");
        assert_eq!(titulo_milicia(8), "");
    }

    #[test]
    fn tablas_matados() {
        // ModFacciones.bas:536-594
        assert_eq!(matados_armada(1), 25);
        assert_eq!(matados_armada(9), 105);
        assert_eq!(matados_armada(10), 0);
        assert_eq!(matados_caos(7), 100);
        assert_eq!(matados_caos(8), 120);
        assert_eq!(matados_caos(9), 130);
        assert_eq!(matados_milicia(6), 70);
        assert_eq!(matados_milicia(7), 0);
    }

    #[test]
    fn vestimentas() {
        // ModFacciones.bas:37-61 (Caos), 199-222 (Armada), 313-318 (Milicia ≥4)
        assert_eq!(
            ropa_por_clase(1500, class::CLERIGO as i32, race::HUMANO as i32),
            1500
        );
        assert_eq!(
            ropa_por_clase(1500, class::NIGROMANTE as i32, race::ENANO as i32),
            1521
        );
        assert_eq!(
            ropa_por_clase(1544, class::MERCENARIO as i32, race::GNOMO as i32),
            1563
        );
        assert_eq!(
            ropa_por_clase(1566, class::PALADIN as i32, race::ELFO as i32),
            1580
        );
        assert_eq!(
            ropa_por_clase(1522, class::LADRON as i32, race::ELFO as i32),
            0
        );
        assert_eq!(
            ropa_milicia_alta(class::DRUIDA as i32, race::ENANO as i32),
            1593
        );
        assert_eq!(
            ropa_milicia_alta(class::ASESINO as i32, race::HUMANO as i32),
            1590
        );
        assert_eq!(
            ropa_milicia_alta(class::PESCADOR as i32, race::HUMANO as i32),
            0
        );
    }

    #[test]
    fn ropa_de_faccion_por_tipo() {
        let h = race::HUMANO as i32;
        let e = race::ENANO as i32;
        assert_eq!(ropa_milicia_por_tipo(class::GUERRERO as i32, h, false), 1588);
        assert_eq!(ropa_milicia_por_tipo(class::GUERRERO as i32, e, true), 1591);
        assert_eq!(ropa_milicia_por_tipo(class::MAGO as i32, h, false), 1597);
        assert_eq!(ropa_milicia_por_tipo(class::CLERIGO as i32, e, true), 1593);
        assert_eq!(ropa_milicia_por_tipo(class::ASESINO as i32, h, true), 1601);
        assert_eq!(ropa_milicia_por_tipo(class::LADRON as i32, e, false), 1600);
        assert_eq!(tipo_ropa(class::HERRERO as i32), TipoRopa::Pesada);
        assert_eq!(tipo_ropa(class::SASTRE as i32), TipoRopa::Tunica);
        assert_eq!(tipo_ropa(class::PESCADOR as i32), TipoRopa::Liviana);
    }

    #[test]
    fn suma_integer_desborda() {
        assert_eq!(suma(&[10, 20]).unwrap(), 30);
        assert!(suma(&[i16::MAX, 1]).is_err());
    }
}

//! Resto de `Trabajo.bas` (fase 5.9): ocultarse, pesca, tala, minería, fundición,
//! herrería, carpintería, robo, doma, meditación e invisibilidad de admin.

use crate::consts::{trigger6, MAXORO};
use crate::inv::{porcentaje, Obj};
use crate::send::{font, SendTarget};
use crate::trabajo::{mod_fundicion, mod_herreria};
use crate::world::World;
use ao_data::consts::{attr, class, obj_type as ot, player_type, skill, MAXMASCOTAS};
use ao_protocol::server::SmithItem;
use ao_protocol::ServerPacket;
use vb6compat::num::{cint, round};
use vb6compat::{VbError, VbResult};

/// Herramientas y productos (Declares.bas:279-397).
pub mod items {
    pub const LINGOTE_HIERRO: i16 = 386;
    pub const LINGOTE_PLATA: i16 = 387;
    pub const LINGOTE_ORO: i16 = 388;
    pub const LENA: i16 = 58;
    pub const HACHA_LENADOR: i16 = 127;
    pub const PIQUETE_MINERO: i16 = 187;
    pub const SERRUCHO_CARPINTERO: i16 = 198;
    pub const CANA_PESCA: i16 = 138;
    pub const RED_PESCA: i16 = 543;
    /// "Caña de Pesca" de CoverAO (D-108).
    pub const CANA_PESCA_COVERAO: i16 = 881;
    pub const MARTILLO_HERRERO: i16 = 389;
    pub const PESCADO: i16 = 139;
    pub const PESCADOS: [i16; 4] = [139, 544, 545, 546];
    /// `iMinerales` (Declares.bas:75).
    pub const HIERRO_CRUDO: i16 = 192;
    pub const PLATA_CRUDA: i16 = 193;
    pub const ORO_CRUDO: i16 = 194;
}

/// `FundirMetal` (Declares.bas:431): pseudo-skill de `WorkLeftClick`.
pub const FUNDIR_METAL: u8 = 88;
/// Cada cuánto (ms) se repite "¡No has pescado nada!" con `avisos_trabajo` (D-110).
pub const REPETIR_AVISO_TRABAJO: i32 = 3000;
/// `ENERGIA_TRABAJO_HERRERO` / `ENERGIA_TRABAJO_NOHERRERO` (Trabajo.bas:32).
const ENERGIA_TRABAJO_HERRERO: i16 = 2;
const ENERGIA_TRABAJO_NOHERRERO: i16 = 6;
/// `MARTILLOHERRERO` / `LABUROCARPINTERO` (Declares.bas:486).
const MARTILLOHERRERO: u8 = 41;
const LABUROCARPINTERO: u8 = 42;
/// `Esfuerzo*` (Declares.bas:247-254).
const ESFUERZO_TALAR_GENERAL: i16 = 4;
const ESFUERZO_TALAR_LENADOR: i16 = 2;
const ESFUERZO_PESCAR_PESCADOR: i16 = 1;
const ESFUERZO_PESCAR_GENERAL: i16 = 3;
const ESFUERZO_EXCAVAR_MINERO: i16 = 2;
const ESFUERZO_EXCAVAR_GENERAL: i16 = 5;

/// `Suerte = Int(-0.00125 * Skill * Skill - 0.3 * Skill + 49)` (Trabajo.bas:831, 1248, 1309).
pub fn suerte_trabajo(sk: u8) -> i16 {
    let s = sk as f64;
    vb6compat::num::int(-0.00125 * s * s - 0.3 * s + 49.0) as i16
}

/// Probabilidad de ocultarse (Trabajo.bas:79).
pub fn suerte_ocultarse(sk: u8) -> f64 {
    let s = sk as f64;
    (((0.000002 * s - 0.0002) * s + 0.0064) * s + 0.1124) * 100.0
}

/// Duración del ocultamiento (Trabajo.bas:86): polinomio de `100 - Skill` por
/// `IntervaloOculto`, asignado a un Integer (`CInt`).
pub fn tiempo_oculto(sk: u8, intervalo_oculto: i16) -> VbResult<i16> {
    let d = 100.0 - sk as f64;
    let mut s = -0.000001 * d.powi(3);
    s += 0.00009229 * d.powi(2);
    s += -0.0088 * d;
    s += 0.9571;
    s *= intervalo_oculto as f64;
    cint(s)
}

/// Tabla de `Suerte` de `DoRobar`/`DoMeditar` (Trabajo.bas:977, 1374).
pub fn suerte_tabla(sk: i16) -> i16 {
    match sk {
        -1..=10 => 35,
        11..=20 => 30,
        21..=30 => 28,
        31..=40 => 24,
        41..=50 => 22,
        51..=60 => 20,
        61..=70 => 18,
        71..=80 => 15,
        81..=90 => 10,
        91..=99 => 7,
        100 => 5,
        _ => 0,
    }
}

/// `MineralesParaLingote` (Trabajo.bas:482). Con el trabajo continuo valen los de `Dat/Trabajo.dat`
/// ([`World::minerales_por_lingote`]).
pub fn minerales_para_lingote(lingote: i16) -> i16 {
    match lingote {
        items::HIERRO_CRUDO => 14,
        items::PLATA_CRUDA => 20,
        items::ORO_CRUDO => 35,
        _ => 10000,
    }
}

impl World {
    /// D-601: los minerales que lleva un lingote de `mineral`.
    pub fn minerales_por_lingote(&self, mineral: i16) -> i16 {
        let [hierro, plata, oro] = self.data.trabajo.lingotes;
        match mineral {
            _ if !self.opts.trabajo_continuo => minerales_para_lingote(mineral),
            items::HIERRO_CRUDO => hierro,
            items::PLATA_CRUDA => plata,
            items::ORO_CRUDO => oro,
            _ => minerales_para_lingote(mineral),
        }
    }

    /// ¿Saca algo este intento? En el VB6 gana con `aciertos` de los [`suerte_trabajo`] números del dado, que con la
    /// habilidad baja rinde muy poco y recién sube al final (minando: 11 % con 7, 17 % con 50, 83 % con 100). D-601: con
    /// `[RENDIMIENTO]` en `Dat/Trabajo.dat` sube parejo con la habilidad hasta el mismo máximo.
    pub(crate) fn sale_el_trabajo(&mut self, sk: u8, aciertos: i32) -> bool {
        match self.data.trabajo.rendimiento.filter(|_| self.opts.trabajo_continuo) {
            Some(r) => self.rng.random_number(1, 10_000) <= r.de_diez_mil(sk, aciertos),
            None => self.rng.random_number(1, suerte_trabajo(sk) as i32) <= aciertos,
        }
    }

    pub(crate) fn skill_de(&self, ui: i16, sk: u8) -> u8 {
        self.skill_efectiva(ui, sk)
    }

    fn es_clase(&self, ui: i16, c: u8) -> bool {
        self.users[ui as usize].clase == c as i32
    }

    fn meter_o_tirar(&mut self, ui: i16, obj: Obj) {
        self.tutorial_hizo(ui, crate::tutorial::Hizo::Junto(obj.obj_index, obj.amount));
        if !self.meter_item_en_inventario(ui, obj) {
            let pos = self.users[ui as usize].pos;
            self.tirar_item_al_piso(pos, obj, true);
        }
    }

    fn mensaje_unico(&mut self, ui: i16, codigo: u8, msg: &str) {
        if self.users[ui as usize].flags.ultimo_mensaje != codigo {
            self.write_console_msg(1, ui, msg, font::INFO);
            self.users[ui as usize].flags.ultimo_mensaje = codigo;
        }
    }

    /// "No conseguiste nada" de pesca, tala y minería: [`Self::mensaje_unico`] (una sola vez
    /// seguida, como el VB6) o, con `avisos_trabajo` (D-110), también si pasaron
    /// [`REPETIR_AVISO_TRABAJO`] ms desde el último, para que cada intento muestre algo sin
    /// llenar la consola con el macro de trabajo.
    pub(crate) fn mensaje_trabajo(&mut self, ui: i16, codigo: u8, msg: &str) {
        if !self.opts.avisos_trabajo {
            return self.mensaje_unico(ui, codigo, msg);
        }
        let t = self.tactual();
        let f = &self.users[ui as usize].flags;
        if f.ultimo_mensaje != codigo || t.wrapping_sub(f.ultimo_mensaje_t) >= REPETIR_AVISO_TRABAJO {
            self.write_console_msg(1, ui, msg, font::INFO);
            let f = &mut self.users[ui as usize].flags;
            f.ultimo_mensaje = codigo;
            f.ultimo_mensaje_t = t;
        }
    }

    /// ¿`oi` es una herramienta de trabajo que se usa equipada (caña, red, hacha, piquete,
    /// martillo, serrucho; con D-161/D-162 también por `Herramienta=` y tijeras, olla y
    /// costurero)? Ver [`World::herramienta_de`].
    pub fn es_herramienta_trabajo(&self, oi: i16) -> bool {
        self.herramienta_de(oi) != 0
    }

    /// Con `avisos_trabajo` (D-110): dice qué herramienta hace falta equipar.
    fn aviso_herramienta(&mut self, ui: i16, msg: &str) {
        if self.opts.avisos_trabajo {
            self.write_console_msg(1, ui, msg, font::INFO);
        }
    }

    pub(crate) fn write_update_sta(&mut self, ui: i16) {
        let v = self.users[ui as usize].stats.min_sta;
        self.write(ui, &ServerPacket::UpdateSta { min_sta: v });
    }

    fn map_pk(&self, ui: i16) -> VbResult<bool> {
        Ok(self.map_info(self.users[ui as usize].pos.map)?.pk)
    }

    /// `DoPermanecerOculto` (Trabajo.bas:36).
    pub fn do_permanecer_oculto(&mut self, ui: i16) {
        let io = self.data.server_ini.intervalos.intervalo_oculto;
        // D-505: con el Anillo de las Sombras se dura oculto el triple (en Imperium Clásico,
        // `DoPermanecerOculto`, Trabajo.bas:62, para siempre).
        if self.anillo_con(ui, ao_data::objs::efecto_magico::CAMINA_OCULTO) && self.rng.random_number(1, 3) != 1 {
            return;
        }
        let u = &mut self.users[ui as usize];
        u.counters.tiempo_oculto -= 1;
        if u.counters.tiempo_oculto > 0 {
            return;
        }
        u.counters.tiempo_oculto = io;
        if u.clase == class::CAZADOR as i32
            && u.stats.user_skills[skill::OCULTARSE as usize - 1] > 90
            && (u.invent.armour_eqp_obj_index == 648 || u.invent.armour_eqp_obj_index == 360)
        {
            return;
        }
        u.counters.tiempo_oculto = 0;
        u.flags.oculto = 0;
        if u.flags.invisible == 0 {
            let ci = u.ch.char_index;
            self.write_console_msg(1, ui, "Has vuelto a ser visible.", font::INFO);
            self.send_data(
                SendTarget::ToPCArea,
                ui,
                &ServerPacket::SetInvisible {
                    char_index: ci,
                    invisible: false,
                },
            );
        }
    }

    /// `DoOcultarse` (Trabajo.bas:69). Errores ⇒ `LogError`.
    pub fn do_ocultarse(&mut self, ui: i16) {
        if self.battle_a_la_vista(ui, ui) {
            return;
        }
        if let Err(e) = self.do_ocultarse_inner(ui) {
            tracing::error!("Error en Sub DoOcultarse: {}", e);
        }
    }

    fn do_ocultarse_inner(&mut self, ui: i16) -> VbResult<()> {
        let sk = self.skill_de(ui, skill::OCULTARSE);
        let suerte = suerte_ocultarse(sk);
        let res = self.rng.random_number(1, 100);
        if res as f64 <= suerte {
            self.users[ui as usize].flags.oculto = 1;
            let t = tiempo_oculto(sk, self.data.server_ini.intervalos.intervalo_oculto)?;
            self.users[ui as usize].counters.tiempo_oculto = t;
            let ci = self.users[ui as usize].ch.char_index;
            self.send_data(
                SendTarget::ToPCArea,
                ui,
                &ServerPacket::SetInvisible {
                    char_index: ci,
                    invisible: true,
                },
            );
            self.write_console_msg(1, ui, "¡Te has escondido entre las sombras!", font::INFO);
            self.subir_skill(ui, skill::OCULTARSE)?;
        } else {
            // D-421: con `avisos_trabajo` el fallo se avisa en cada intento (cada tanto), no
            // solo la primera vez: con poco skill casi siempre falla y parecía que la tecla no
            // hacía nada.
            self.mensaje_trabajo(ui, 4, "¡No has logrado esconderte!");
        }
        let c = &mut self.users[ui as usize].counters;
        c.ocultando = c.ocultando.checked_add(1).ok_or(VbError::Overflow)?;
        Ok(())
    }

    /// `FundirMineral` (Trabajo.bas:227).
    pub fn fundir_mineral(&mut self, ui: i16) -> VbResult<()> {
        let oi = self.users[ui as usize].flags.target_obj_inv_index;
        if oi <= 0 {
            return Ok(());
        }
        let d = self.obj(oi)?;
        let u = &self.users[ui as usize];
        let tope =
            u.stats.user_skills[skill::MINERIA as usize - 1] as f64 / mod_fundicion(u.clase) as f64;
        if d.obj_type == ot::OT_MINERALES && d.min_skill as f64 <= tope {
            self.do_lingotes(ui)
        } else {
            self.write_console_msg(
                1,
                ui,
                "No tenes conocimientos de mineria suficientes para trabajar este mineral.",
                font::INFO,
            );
            Ok(())
        }
    }

    /// `DoLingotes` (Trabajo.bas:496).
    fn do_lingotes(&mut self, ui: i16) -> VbResult<()> {
        self.invisibilidad_al_trabajar(ui);
        let slot = self.users[ui as usize].flags.target_obj_inv_slot;
        if !self.users[ui as usize].invent.valido(slot as i32) {
            return Err(VbError::SubscriptOutOfRange);
        }
        let s = slot as usize - 1;
        let o = self.users[ui as usize].invent.object[s];
        let obji = o.obj_index;
        let necesarios = self.minerales_por_lingote(obji);
        // `A Or B` de VB evalúa ambos lados: con el slot vacío `ObjData(0)` da error 9.
        let no_es_mineral = self.obj(obji)?.obj_type != ot::OT_MINERALES;
        if o.amount < necesarios || no_es_mineral {
            self.write_console_msg(
                1,
                ui,
                "No tienes suficientes minerales para hacer un lingote.",
                font::INFO,
            );
            return Ok(());
        }
        if !self.trabaja_uno_solo(ui) {
            return Ok(()); // D-540
        }
        {
            let o = &mut self.users[ui as usize].invent.object[s];
            o.amount -= necesarios;
            if o.amount < 1 {
                o.amount = 0;
                o.obj_index = 0;
            }
        }
        let tinv = self.users[ui as usize].flags.target_obj_inv_index;
        let mi_obj = Obj {
            amount: 1,
            obj_index: self.obj(tinv)?.lingote_index,
        };
        self.meter_o_tirar(ui, mi_obj);
        self.update_user_inv(false, ui, slot as u8)?;
        self.write_console_msg(1, ui, "¡Has obtenido un lingote!", font::INFO);
        self.users[ui as usize].counters.trabajando += 1;
        Ok(())
    }

    /// `HerreroTieneMateriales` (Trabajo.bas:311).
    fn herrero_tiene_materiales(&mut self, ui: i16, item: i16) -> VbResult<bool> {
        let d = self.obj(item)?;
        let req = [
            (d.ling_h, items::LINGOTE_HIERRO, "hierro"),
            (d.ling_p, items::LINGOTE_PLATA, "plata"),
            (d.ling_o, items::LINGOTE_ORO, "oro"),
        ];
        for (cant, lingote, nombre) in req {
            if cant > 0 && !self.tiene_materiales(lingote, cant, ui) {
                self.write_console_msg(
                    1,
                    ui,
                    &format!("No tenes suficientes lingotes de {nombre}."),
                    font::INFO,
                );
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// `PuedeConstruirHerreria` (Trabajo.bas:341).
    fn puede_construir_herreria(&self, item: i16) -> bool {
        self.data.armas_herrero.contains(&item) || self.data.armaduras_herrero.contains(&item)
    }

    /// Descuenta la energía de un trabajo de herrería/carpintería. `false` si no alcanza.
    fn energia_trabajo(&mut self, ui: i16, es_de_oficio: bool) -> bool {
        let costo = if es_de_oficio {
            ENERGIA_TRABAJO_HERRERO
        } else {
            ENERGIA_TRABAJO_NOHERRERO
        };
        if self.users[ui as usize].stats.min_sta >= costo {
            self.users[ui as usize].stats.min_sta -= costo;
            self.write_update_sta(ui);
            true
        } else {
            self.write_console_msg(1, ui, "No tienes suficiente energía.", font::INFO);
            false
        }
    }

    fn log_construccion(&self, ui: i16, item: i16) -> VbResult<()> {
        let d = self.obj(item)?;
        if d.log == 1 {
            self.log_desarrollo(&format!(
                "{} ha construído 1 {}",
                self.users[ui as usize].name, d.name
            ));
        }
        Ok(())
    }

    /// `HerreroConstruirItem` (Trabajo.bas:360).
    pub fn herrero_construir_item(&mut self, ui: i16, item: i16) -> VbResult<()> {
        self.invisibilidad_al_trabajar(ui);
        // `PuedeConstruir And PuedeConstruirHerreria`: VB evalúa ambos lados del And.
        let tiene = self.herrero_tiene_materiales(ui, item)?;
        // D-646: el mismo tope por clase con que la ventana arma la lista (`WriteBlacksmithWeapons`).
        let skill_ok = f64::from(self.obj(item)?.sk_herreria) <= self.tope_herreria(ui);
        let lista = self.puede_construir_herreria(item);
        if !(tiene && skill_ok && lista) {
            if tiene && !skill_ok {
                self.aviso_skill_construir(ui, "herrería", self.obj(item)?.sk_herreria);
            }
            return Ok(());
        }
        if !self.energia_trabajo(ui, self.es_clase(ui, class::HERRERO)) {
            return Ok(());
        }
        let d = self.obj(item)?;
        let (lh, lp, lo, tipo) = (d.ling_h, d.ling_p, d.ling_o, d.obj_type);
        if lh > 0 {
            self.gastar_materiales(items::LINGOTE_HIERRO, lh, ui)?;
        }
        if lp > 0 {
            self.gastar_materiales(items::LINGOTE_PLATA, lp, ui)?;
        }
        if lo > 0 {
            self.gastar_materiales(items::LINGOTE_ORO, lo, ui)?;
        }
        let msg = match tipo {
            ot::OT_WEAPON => Some("Has construido el arma!."),
            ot::OT_ESCUDO => Some("Has construido el escudo!."),
            ot::OT_CASCO => Some("Has construido el casco!."),
            ot::OT_ARMADURA => Some("Has construido la armadura!."),
            _ => None,
        };
        if let Some(m) = msg {
            self.write_console_msg(1, ui, m, font::INFO);
        }
        self.meter_o_tirar(
            ui,
            Obj {
                amount: 1,
                obj_index: item,
            },
        );
        self.log_construccion(ui, item)?;
        self.subir_skill(ui, skill::HERRERIA)?;
        self.update_user_inv(true, ui, 0)?;
        let p = self.users[ui as usize].pos;
        self.play_wave_pc_area(ui, MARTILLOHERRERO, p.x, p.y);
        self.users[ui as usize].counters.trabajando += 1;
        Ok(())
    }

    /// D-110: el VB6 no decía nada si faltaba skill para construir.
    fn aviso_skill_construir(&mut self, ui: i16, oficio: &str, pide: i16) {
        if self.opts.avisos_trabajo {
            self.write_console_msg(1, ui, &format!("Necesitás {pide} de {oficio} para construir eso."), font::INFO);
        }
    }

    /// `CarpinteroConstruirItem` (Trabajo.bas:428).
    pub fn carpintero_construir_item(&mut self, ui: i16, item: i16) -> VbResult<()> {
        self.invisibilidad_al_trabajar(ui);
        let madera = self.obj(item)?.madera;
        // CarpinteroTieneMateriales (Trabajo.bas:297).
        let tiene = if madera > 0 && !self.tiene_materiales(items::LENA, madera, ui) {
            self.write_console_msg(1, ui, "No tenes suficientes madera.", font::INFO);
            false
        } else {
            true
        };
        let skill_ok = self.obj(item)?.sk_carpinteria <= self.tope_carpinteria(ui); // D-646
        let lista = self.data.obj_carpintero.contains(&item);
        let serrucho = self.herramienta_equipada(ui) == ao_data::objs::herramienta::SERRUCHO;
        if !(tiene && skill_ok && lista && serrucho) {
            if tiene && !serrucho && self.opts.avisos_trabajo {
                self.write_console_msg(1, ui, "Para trabajar la madera tenés que tener el serrucho equipado.", font::INFO);
            } else if tiene && !skill_ok {
                self.aviso_skill_construir(ui, "carpintería", self.obj(item)?.sk_carpinteria);
            }
            return Ok(());
        }
        if !self.energia_trabajo(ui, self.es_clase(ui, class::CARPINTERO)) {
            return Ok(());
        }
        if madera > 0 {
            self.gastar_materiales(items::LENA, madera, ui)?;
        }
        self.write_console_msg(1, ui, "Has construido el objeto!.", font::INFO);
        self.meter_o_tirar(
            ui,
            Obj {
                amount: 1,
                obj_index: item,
            },
        );
        self.log_construccion(ui, item)?;
        self.subir_skill(ui, skill::CARPINTERIA)?;
        self.update_user_inv(true, ui, 0)?;
        let p = self.users[ui as usize].pos;
        self.play_wave_pc_area(ui, LABUROCARPINTERO, p.x, p.y);
        self.users[ui as usize].counters.trabajando += 1;
        Ok(())
    }

    /// La herrería más difícil que hace su clase con lo que sabe: un Herrero, toda; los demás, una parte.
    fn tope_herreria(&self, ui: i16) -> f64 {
        round((self.skill_de(ui, skill::HERRERIA) as f32 / mod_herreria(self.users[ui as usize].clase)) as f64, 0)
    }

    /// `WriteBlacksmithWeapons`/`WriteBlacksmithArmors` (Protocol.bas:14714, 14767):
    /// `SkHerreria <= Round(Skill / ModHerreria(Clase), 0)`.
    /// Devuelve cuántos objetos se listaron.
    pub fn write_blacksmith(&mut self, ui: i16, armas: bool) -> usize {
        let tope = self.tope_herreria(ui);
        let lista = if armas {
            &self.data.armas_herrero
        } else {
            &self.data.armaduras_herrero
        };
        let mut items = Vec::new();
        let validas = self.opts.recetas_validas;
        for &oi in lista.iter() {
            let Ok(d) = self.obj(oi) else {
                tracing::error!("WriteBlacksmith: objeto {oi} inválido");
                if validas {
                    continue;
                }
                return 0;
            };
            // D-111: lo que `HandleCraftBlacksmith` nunca deja construir (`SkHerreria = 0`) y
            // los repetidos (cinco "Dagas" de `ArmasHerrero.dat` apuntan al mismo objeto).
            if validas && (d.sk_herreria == 0 || d.name.is_empty() || items.iter().any(|x: &SmithItem| x.index == oi)) {
                continue;
            }
            if d.sk_herreria as f64 <= tope {
                items.push(SmithItem {
                    name: d.name.clone(),
                    ling_h: d.ling_h,
                    ling_p: d.ling_p,
                    ling_o: d.ling_o,
                    index: oi,
                });
            }
        }
        let n = items.len();
        let p = if armas {
            ServerPacket::BlacksmithWeapons { items }
        } else {
            ServerPacket::BlacksmithArmors { items }
        };
        self.write(ui, &p);
        n
    }

    /// `DoPescar` (Trabajo.bas:811). Errores ⇒ `LogError`.
    pub fn do_pescar(&mut self, ui: i16) {
        self.invisibilidad_al_trabajar(ui);
        if let Err(e) = self.do_pescar_inner(ui) {
            tracing::error!("Error en DoPescar: {}", e);
        }
    }

    fn do_pescar_inner(&mut self, ui: i16) -> VbResult<()> {
        if self.zona_segura_trabajo(ui)? {
            self.write_console_msg(
                1,
                ui,
                "No esta permitido Pescar en zonas seguras.",
                font::INFO,
            );
            return Ok(());
        }
        let pescador = self.es_clase(ui, class::PESCADOR);
        if !self.intento_de_trabajo(ui, pescador, if pescador { ESFUERZO_PESCAR_PESCADOR } else { ESFUERZO_PESCAR_GENERAL })? {
            return Ok(());
        }
        if self.sale_el_trabajo(self.skill_de(ui, skill::PESCA), 6) {
            let amount = if pescador {
                self.rng.random_number(1, 4) as i16
            } else {
                1
            };
            self.meter_o_tirar(
                ui,
                Obj {
                    amount,
                    obj_index: items::PESCADO,
                },
            );
            self.write_console_msg(1, ui, "¡Has pescado un lindo pez!", font::INFO);
        } else {
            self.mensaje_trabajo(ui, 6, "¡No has pescado nada!");
        }
        self.subir_skill(ui, skill::PESCA)?;
        self.users[ui as usize].counters.trabajando += 1;
        Ok(())
    }

    /// `DoPescarRed` (Trabajo.bas:870). Errores ⇒ `LogError`.
    pub fn do_pescar_red(&mut self, ui: i16) {
        self.invisibilidad_al_trabajar(ui);
        if let Err(e) = self.do_pescar_red_inner(ui) {
            tracing::error!("Error en DoPescarRed: {}", e);
        }
    }

    fn do_pescar_red_inner(&mut self, ui: i16) -> VbResult<()> {
        // D-540: el VB6 sólo lo mira con la caña.
        if self.opts.trabajo_continuo && self.zona_segura_trabajo(ui)? {
            self.write_console_msg(1, ui, "No esta permitido Pescar en zonas seguras.", font::INFO);
            return Ok(());
        }
        let pescador = self.es_clase(ui, class::PESCADOR);
        if !self.intento_de_trabajo(ui, pescador, if pescador { ESFUERZO_PESCAR_PESCADOR } else { ESFUERZO_PESCAR_GENERAL })? {
            return Ok(());
        }
        if self.sale_el_trabajo(self.skill_de(ui, skill::PESCA), 5) {
            let amount = if pescador {
                self.rng.random_number(1, 5) as i16
            } else {
                1
            };
            let i = self.rng.random_number(1, 4);
            let obj_index = items::PESCADOS[(i - 1) as usize];
            self.meter_o_tirar(ui, Obj { amount, obj_index });
            self.write_console_msg(1, ui, "¡Has pescado algunos peces!", font::INFO);
        } else if self.opts.avisos_trabajo {
            self.mensaje_trabajo(ui, 6, "¡No has pescado nada!");
        } else {
            self.write_console_msg(1, ui, "¡No has pescado nada!", font::INFO);
        }
        self.subir_skill(ui, skill::PESCA)?;
        Ok(())
    }

    /// `DoTalar` (Trabajo.bas:1229). Errores ⇒ `LogError`.
    pub fn do_talar(&mut self, ui: i16) {
        self.invisibilidad_al_trabajar(ui);
        if let Err(e) = self.do_talar_inner(ui) {
            tracing::error!("Error en DoTalar: {}", e);
        }
    }

    fn do_talar_inner(&mut self, ui: i16) -> VbResult<()> {
        if self.zona_segura_trabajo(ui)? {
            self.write_console_msg(
                1,
                ui,
                "No esta permitido talar en zonas seguras.",
                font::INFO,
            );
            return Ok(());
        }
        let lenador = self.es_clase(ui, class::LENADOR);
        if !self.intento_de_trabajo(ui, lenador, if lenador { ESFUERZO_TALAR_LENADOR } else { ESFUERZO_TALAR_GENERAL })? {
            return Ok(());
        }
        if self.sale_el_trabajo(self.skill_de(ui, skill::TALAR), 6) {
            let amount = if lenador {
                self.rng.random_number(1, 4) as i16
            } else {
                1
            };
            self.meter_o_tirar(
                ui,
                Obj {
                    amount,
                    obj_index: items::LENA,
                },
            );
            self.write_console_msg(1, ui, "¡Has conseguido algo de leña!", font::INFO);
        } else {
            self.mensaje_trabajo(ui, 8, "¡No has obtenido leña!");
        }
        self.subir_skill(ui, skill::TALAR)?;
        self.users[ui as usize].counters.trabajando += 1;
        Ok(())
    }

    /// `DoMineria` (Trabajo.bas:1293). Errores ⇒ `LogError`.
    pub fn do_mineria(&mut self, ui: i16) {
        self.invisibilidad_al_trabajar(ui);
        if let Err(e) = self.do_mineria_inner(ui) {
            tracing::error!("Error en Sub DoMineria: {}", e);
        }
    }

    fn do_mineria_inner(&mut self, ui: i16) -> VbResult<()> {
        let minero = self.es_clase(ui, class::MINERO);
        if !self.intento_de_trabajo(ui, minero, if minero { ESFUERZO_EXCAVAR_MINERO } else { ESFUERZO_EXCAVAR_GENERAL })? {
            return Ok(());
        }
        let sk = self.skill_de(ui, skill::MINERIA);
        let oficio = minero || self.es_clase(ui, class::HERRERO);
        // D-616: los del oficio casi no fallan.
        let del_oficio = self.data.trabajo.rendimiento.filter(|_| oficio && self.opts.trabajo_continuo);
        let sale = match del_oficio {
            Some(r) => self.rng.random_number(1, 10_000) <= r.del_oficio(sk),
            None => self.sale_el_trabajo(sk, 5),
        };
        if sale {
            let to = self.users[ui as usize].flags.target_obj;
            if to == 0 {
                return Ok(());
            }
            let obj_index = self.obj(to)?.mineral_index;
            // D-616: con más habilidad salen más, a todas las clases.
            let amount = if let Some(m) = self.data.trabajo.minerales.filter(|_| self.opts.trabajo_continuo) {
                let (desde, hasta) = ao_data::trabajo::minerales_por_golpe(&m, sk);
                self.rng.random_number(desde, hasta) as i16
            } else if minero {
                self.rng.random_number(1, 6) as i16
            } else {
                1
            };
            self.meter_o_tirar(ui, Obj { amount, obj_index });
            let t = if self.opts.trabajo_continuo && amount > 1 { format!("¡Has extraido {amount} minerales!") } else { "¡Has extraido algunos minerales!".into() };
            self.write_console_msg(1, ui, &t, font::INFO);
        } else {
            self.mensaje_trabajo(ui, 9, "¡No has conseguido nada!");
        }
        self.subir_skill(ui, skill::MINERIA)?;
        self.users[ui as usize].counters.trabajando += 1;
        Ok(())
    }

    /// `DoMeditar` (Trabajo.bas:1352). La tabla de `Suerte` se calcula pero no se usa.
    pub fn do_meditar(&mut self, ui: i16) -> VbResult<()> {
        self.users[ui as usize].counters.idle_count = 0;
        let t_actual = self.tactual();
        let tick = self.get_tick_count() as i32;
        let u = &mut self.users[ui as usize];
        // `TActual - IntervaloMeditar` es resta de Long: puede desbordar (error 6).
        let dif = t_actual
            .checked_sub(u.counters.intervalo_meditar)
            .ok_or(VbError::Overflow)?;
        if dif < 540 {
            return Ok(());
        }
        u.counters.intervalo_meditar = tick;
        let u = &mut self.users[ui as usize];
        u.counters.b_puede_meditar = true;
        if u.stats.min_man >= u.stats.max_man {
            return Ok(());
        }
        // `cant` es Integer.
        let mut cant = vb6compat::num::long_to_int(porcentaje(
            u.stats.max_man as i32,
            self.data.balance.porcentaje_recupero_mana as i32,
        )?)? as i32;
        // D-505: Anillo de la Quinta Esencia (Imperium Clásico `DoMeditar`, Trabajo.bas:2271: 30 %
        // menos de espera, o sea 40 % más de maná en el mismo tiempo).
        if self.anillo_con(ui, ao_data::objs::efecto_magico::ACELERA_MANA) {
            cant += porcentaje(cant, 40)?;
        }
        if cant <= 0 {
            cant = 1;
        }
        let st = &mut self.users[ui as usize].stats;
        st.min_man = vb6compat::num::long_to_int(st.min_man as i32 + cant)?;
        if st.min_man > st.max_man {
            st.min_man = st.max_man;
        }
        let v = st.min_man;
        self.write_console_msg(
            1,
            ui,
            &format!("¡Has recuperado {cant} puntos de mana!"),
            font::INFO,
        );
        self.write(ui, &ServerPacket::UpdateMana { min_man: v });
        self.subir_skill(ui, skill::MEDITAR)
    }

    /// `DoAdminInvisible` (Trabajo.bas:717).
    pub fn do_admin_invisible(&mut self, ui: i16) {
        let u = &mut self.users[ui as usize];
        if u.flags.admin_invisible == 0 {
            u.flags.admin_invisible = 1;
            u.flags.invisible = 1;
            u.flags.oculto = 1;
            u.flags.old_body = u.ch.body;
            u.flags.old_head = u.ch.head;
            u.ch.body = 0;
            u.ch.head = 0;
        } else {
            u.flags.admin_invisible = 0;
            u.flags.invisible = 0;
            u.flags.oculto = 0;
            u.counters.tiempo_oculto = 0;
            u.ch.body = u.flags.old_body;
            u.ch.head = u.flags.old_head;
        }
        self.refresh_user_char(ui);
        let ci = self.users[ui as usize].ch.char_index;
        self.send_data(
            SendTarget::ToPCArea,
            ui,
            &ServerPacket::SetInvisible {
                char_index: ci,
                invisible: false,
            },
        );
    }

    /// `PuedeDomarMascota` (Trabajo.bas:697).
    fn puede_domar_mascota(&self, ui: i16, ni: i16) -> bool {
        let numero = self.npcs[ni as usize].numero;
        let n = self.users[ui as usize]
            .mascotas_type
            .iter()
            .filter(|&&t| t == numero)
            .count();
        n <= 1
    }

    /// `DoDomar` (Trabajo.bas:607).
    pub fn do_domar(&mut self, ui: i16, ni: i16) -> VbResult<()> {
        self.invisibilidad_al_trabajar(ui);
        if self.npc(ni as i32)?.maestro_user == ui {
            self.write_console_msg(1, ui, "Ya domaste a esa criatura.", font::INFO);
            return Ok(());
        }
        if self.users[ui as usize].nro_mascotas >= MAXMASCOTAS as i16 {
            self.write_console_msg(1, ui, "No puedes controlar más criaturas.", font::INFO);
            return Ok(());
        }
        let n = &self.npcs[ni as usize];
        if n.maestro_npc > 0 || n.maestro_user > 0 {
            self.write_console_msg(1, ui, "La criatura ya tiene amo.", font::INFO);
            return Ok(());
        }
        if !self.puede_domar_mascota(ui, ni) {
            self.write_console_msg(
                1,
                ui,
                "No puedes domar mas de dos criaturas del mismo tipo.",
                font::INFO,
            );
            return Ok(());
        }
        let u = &self.users[ui as usize];
        let puntos_domar = (u.stats.user_atributos[attr::CARISMA as usize - 1] as i16)
            * (u.stats.user_skills[skill::DOMAR as usize - 1] as i16);
        let domable = self.npcs[ni as usize].flags.domable;
        let puntos_requeridos = if u.invent.anillo_eqp_obj_index == crate::consts::FLAUTAMAGICA {
            cint(domable as f64 * 0.8)?
        } else {
            domable
        };
        // `A And B` de VB evalúa ambos lados: el RandomNumber se consume siempre.
        let azar = self.rng.random_number(1, 5) == 1;
        if puntos_requeridos <= puntos_domar && azar {
            let index = self.free_mascota_index(ui);
            let numero = self.npcs[ni as usize].numero;
            {
                let u = &mut self.users[ui as usize];
                u.nro_mascotas += 1;
                if !(1..=MAXMASCOTAS as i16).contains(&index) {
                    return Err(VbError::SubscriptOutOfRange);
                }
                u.mascotas_index[index as usize - 1] = ni;
                u.mascotas_type[index as usize - 1] = numero;
            }
            self.npcs[ni as usize].maestro_user = ui;
            self.follow_amo(ni);
            let copia = self.npcs[ni as usize].clone();
            self.respawn_npc(&copia)?;
            self.write_console_msg(1, ui, "La criatura te ha aceptado como su amo.", font::INFO);
            if !self.map_pk(ui)? {
                let nro = self.users[ui as usize].nro_mascotas;
                self.quitar_npc(ni);
                let u = &mut self.users[ui as usize];
                u.mascotas_type[index as usize - 1] = numero;
                u.nro_mascotas = nro;
                self.write_console_msg(
                    1,
                    ui,
                    "No se permiten mascotas en zona segura. Éstas te esperarán afuera.",
                    font::INFO,
                );
            }
        } else {
            self.mensaje_unico(ui, 5, "No has logrado domar la criatura.");
        }
        // `Clase = Druida Or (RandomNumber(1, 3) < 3)`: el Or también evalúa ambos lados.
        let druida = self.es_clase(ui, class::DRUIDA);
        let azar = self.rng.random_number(1, 3) < 3;
        if druida || azar {
            self.subir_skill(ui, skill::DOMAR)?;
        }
        Ok(())
    }

    /// `DoRobar` (Trabajo.bas:939).
    pub fn do_robar(&mut self, ladron: i16, victima: i16) -> VbResult<()> {
        if !self.map_pk(victima)? {
            return Ok(());
        }
        if self.users[ladron as usize].flags.seguro {
            self.write_console_msg(1, ladron, "Debes quitar el seguro para robar", font::FIGHT);
            return Ok(());
        }
        self.invisibilidad_al_trabajar(ladron);
        if self.trigger_zona_pelea(ladron, victima) != trigger6::AUSENTE {
            return Ok(());
        }
        // D-523: ni a uno protegido por su nivel.
        if self.protegido_por_nivel(ladron, victima) {
            return Ok(());
        }
        // D-094 #6: tampoco se roba al propio bando (INM/SistemaCombate.bas:1340-1350).
        if self.opts.alineacion && self.mismo_bando(ladron, victima) {
            self.write_console_msg(
                1,
                ladron,
                "No puedes robar a los de tu propio bando.",
                font::FIGHT,
            );
            return Ok(());
        }
        if self.es_caos(victima) && self.es_caos(ladron) {
            self.write_console_msg(
                1,
                ladron,
                "No puedes robar a otros miembros de las fuerzas del caos",
                font::FIGHT,
            );
            return Ok(());
        }
        self.quitar_sta(ladron, 15)?;
        let anillo = self.users[ladron as usize].invent.anillo_eqp_obj_index;
        let guantes_hurto = if anillo == 0 {
            false
        } else {
            let d = self.obj(anillo)?;
            // D-342: el laúd o la flauta en el lugar del anillo no son guantes de hurto.
            d.obj_type != ao_data::consts::obj_type::OT_INSTRUMENTOS
                && d.defensa_magica_min == 0
                && d.defensa_magica_max == 0
        };
        if self.users[victima as usize].flags.privilegios & player_type::USER == 0 {
            return Ok(());
        }
        let sk = self.skill_de(ladron, skill::ROBAR) as i16;
        let suerte = suerte_tabla(sk);
        let res = self.rng.random_number(1, suerte as i32);
        let nombre_v = self.users[victima as usize].name.clone();
        if res < 3 {
            let r = self.rng.random_number(1, 50) < 25;
            let es_ladron = self.es_clase(ladron, class::LADRON);
            if r && es_ladron {
                if self.tiene_objetos_robables(victima) {
                    self.robar_objeto(ladron, victima)?;
                } else {
                    self.write_console_msg(
                        1,
                        ladron,
                        &format!("{nombre_v} no tiene objetos."),
                        font::INFO,
                    );
                }
            } else if self.users[victima as usize].stats.gld > 0 {
                let mut n: i32 = if es_ladron {
                    if guantes_hurto {
                        self.rng.random_number(100, 1000)
                    } else {
                        self.rng.random_number(80, 800)
                    }
                } else {
                    self.rng.random_number(1, 100)
                };
                let gv = self.users[victima as usize].stats.gld;
                if n > gv {
                    // `N` es Integer: el oro de la víctima (Long) puede no entrar (error 6).
                    n = vb6compat::num::long_to_int(gv)? as i32;
                }
                self.users[victima as usize].stats.gld -= n;
                let gl = &mut self.users[ladron as usize].stats.gld;
                *gl = gl.checked_add(n).ok_or(VbError::Overflow)?;
                if *gl > MAXORO {
                    *gl = MAXORO;
                }
                self.write_console_msg(
                    1,
                    ladron,
                    &format!("Le has robado {n} monedas de oro a {nombre_v}"),
                    font::INFO,
                );
                let gl = self.users[ladron as usize].stats.gld;
                self.write(ladron, &ServerPacket::UpdateGold { gld: gl });
                let gv = self.users[victima as usize].stats.gld;
                self.write(victima, &ServerPacket::UpdateGold { gld: gv });
                self.flush_buffer(victima);
            } else {
                self.write_console_msg(1, ladron, &format!("{nombre_v} no tiene oro."), font::INFO);
            }
        } else {
            let nombre_l = self.users[ladron as usize].name.clone();
            self.write_console_msg(1, ladron, "¡No has logrado robar nada!", font::INFO);
            self.write_console_msg(
                1,
                victima,
                &format!("¡{nombre_l} ha intentado robarte!"),
                font::INFO,
            );
            self.write_console_msg(
                1,
                victima,
                &format!("¡{nombre_l} es un criminal!"),
                font::INFO,
            );
            self.flush_buffer(victima);
        }
        let f = &self.users[ladron as usize].faccion;
        let es_faccion = f.armada_real == 1 || f.fuerzas_caos == 1 || f.milicia == 1;
        if !self.criminal(ladron) && !es_faccion {
            self.volver_criminal(ladron)?;
        }
        // D-094: la víctima ya no puede ser del propio bando; robar a un enemigo no expulsa.
        if self.es_armada(ladron) && !self.opts.alineacion {
            self.expulsar_faccion_real(ladron, true)?;
            self.castigar_expulsion(ladron);
        }
        self.subir_skill(ladron, skill::ROBAR)
    }

    // ------------------------------------------------------------------
    // Handlers de Protocol.bas
    // ------------------------------------------------------------------

    /// `HandleWork` (Protocol.bas:2165).
    pub fn handle_work(&mut self, ui: i16, sk: u8) {
        if self.users[ui as usize].flags.muerto == 1 {
            self.write_console_msg(1, ui, "¡¡Estás muerto!!.", font::INFO);
            return;
        }
        self.cancel_exit(ui);
        match sk {
            // D-627: las habilidades no miran los intervalos ni los mapas sin magia.
            skill::MAGIA if self.habilidad_elegida(ui).is_some() => {
                let uh = self.habilidad_elegida(ui).unwrap_or(0);
                if let Err(e) = self.usar_habilidad(ui, uh) {
                    tracing::warn!("Habilidad {uh} de {ui}: {e:?}");
                }
            }
            // D-426: `AutoLanzar` (V0.9 `HandleCastSpell`) se lanza ya, sin pedir objetivo.
            skill::MAGIA if self.hechizo_elegido_auto_lanzar(ui) => {
                if let Err(e) = self.lanzar_hechizo_automatico(ui) {
                    tracing::warn!("AutoLanzar de {ui}: {e:?}");
                }
            }
            skill::ROBAR | skill::MAGIA | skill::DOMAR => {
                self.write(ui, &ServerPacket::WorkRequestTarget { skill: sk });
            }
            skill::OCULTARSE => {
                let f = &self.users[ui as usize].flags;
                if f.navegando == 1 {
                    self.mensaje_unico(ui, 3, "No podés ocultarte si estás navegando.");
                    return;
                }
                if f.montando == 1 {
                    self.mensaje_unico(ui, 3, "||No podes ocultarte si estas sobre una montura.");
                    return;
                }
                if f.oculto == 1 {
                    self.mensaje_unico(ui, 2, "Ya estás oculto.");
                    return;
                }
                self.do_ocultarse(ui);
            }
            _ => {}
        }
    }

    /// `HandleCraftBlacksmith` (Protocol.bas:2287).
    pub fn handle_craft_blacksmith(&mut self, ui: i16, item: i16) -> VbResult<()> {
        if item < 1 || self.obj(item)?.sk_herreria == 0 {
            return Ok(());
        }
        self.herrero_construir_item(ui, item)
    }

    /// `HandleCraftCarpenter` (Protocol.bas:2319).
    pub fn handle_craft_carpenter(&mut self, ui: i16, item: i16) -> VbResult<()> {
        // D-163/D-164: el cliente nuevo pide las pociones y la ropa por acá.
        if item >= 1 && self.craft_oficio_v09(ui, item)? {
            return Ok(());
        }
        if item < 1 || self.obj(item)?.sk_carpinteria == 0 {
            return Ok(());
        }
        self.carpintero_construir_item(ui, item)
    }

    /// `HandleMeditate` (Protocol.bas:4895).
    pub fn handle_meditate(&mut self, ui: i16) {
        let u = &self.users[ui as usize];
        if u.flags.muerto == 1 {
            self.write_console_msg(
                1,
                ui,
                "¡¡Estás muerto!! Solo podés usar meditar cuando estás vivo.",
                font::INFO,
            );
            return;
        }
        if u.stats.max_man == 0 {
            self.write_console_msg(
                1,
                ui,
                "Sólo las clases mágicas conocen el arte de la meditación",
                font::INFO,
            );
            return;
        }
        self.write(ui, &ServerPacket::MeditateToggle);
        if self.users[ui as usize].flags.meditando {
            self.write_console_msg(1, ui, "Dejas de meditar.", font::INFO);
        }
        let tick = self.get_tick_count() as i32;
        let u = &mut self.users[ui as usize];
        u.flags.meditando = !u.flags.meditando;
        let particle = self.particle_to_level(ui);
        let ci = self.users[ui as usize].ch.char_index;
        if self.users[ui as usize].flags.meditando {
            self.users[ui as usize].counters.intervalo_meditar = tick;
            self.write_console_msg(
                1,
                ui,
                "Te estás concentrando. En 2 segundos comenzarás a meditar.",
                font::INFO,
            );
            self.send_data(
                SendTarget::ToPCArea,
                ui,
                &ServerPacket::CharParticleCreate {
                    particle,
                    char_index: ci,
                },
            );
        } else {
            self.send_data(
                SendTarget::ToPCArea,
                ui,
                &ServerPacket::DestCharParticle {
                    particle,
                    char_index: ci,
                },
            );
        }
    }

    /// Ramas de oficios de `HandleWorkLeftClick` (Protocol.bas:2537-2765). El prólogo
    /// (muerto, rango de visión, `CancelExit`) ya lo hizo el llamador.
    pub fn work_left_click_oficio(&mut self, ui: i16, x: i16, y: i16, sk: u8) -> VbResult<()> {
        let pos = self.users[ui as usize].pos;
        let dist = (pos.x - x).abs() + (pos.y - y).abs();
        match sk {
            skill::PESCA => {
                const SIN_CANA: &str = "Para pescar tenés que tener equipada la caña o la red de pesca.";
                use ao_data::objs::herramienta as h;
                let arma = self.users[ui as usize].invent.weapon_eqp_obj_index;
                if arma == 0 {
                    self.aviso_herramienta(ui, SIN_CANA);
                    return Ok(());
                }
                // D-108: la caña de CoverAO pesca como la `CAÑA_PESCA` del VB6; D-161: también
                // cualquier objeto con `Herramienta=3` (caña) o `4` (red).
                let herr = self.herramienta_de(arma);
                if !self.intervalo_permite_trabajar(ui, true) {
                    return Ok(());
                }
                if self.tile(pos.map, pos.x, pos.y)?.trigger == 1 {
                    self.write_console_msg(
                        1,
                        ui,
                        "No puedes pescar desde donde te encuentras.",
                        font::INFO,
                    );
                    return Ok(());
                }
                if self.hay_agua(pos.map, x, y) {
                    match herr {
                        h::CANA => self.do_pescar(ui),
                        h::RED => {
                            if dist > 2 {
                                self.write_console_msg(
                                    1,
                                    ui,
                                    "Estás demasiado lejos para pescar.",
                                    font::INFO,
                                );
                                return Ok(());
                            }
                            self.do_pescar_red(ui);
                        }
                        _ => {
                            self.aviso_herramienta(ui, SIN_CANA);
                            return Ok(());
                        }
                    }
                    self.play_wave_pc_area(ui, crate::consts::snd::PESCAR, pos.x, pos.y);
                } else {
                    self.write_console_msg(
                        1,
                        ui,
                        "No hay agua donde pescar. Busca un lago, rio o mar.",
                        font::INFO,
                    );
                }
            }
            skill::ROBAR => {
                if !self.map_info(pos.map)?.pk {
                    self.write_console_msg(
                        1,
                        ui,
                        "¡No puedes robar en zonas seguras!.",
                        font::INFO,
                    );
                    return Ok(());
                }
                if !self.intervalo_permite_trabajar(ui, true) {
                    return Ok(());
                }
                self.look_at_tile(ui, pos.map, x, y)?;
                let tu = self.users[ui as usize].flags.target_user;
                if tu > 0 && tu != ui {
                    let t = self.user(tu as i32)?;
                    if t.flags.privilegios & player_type::USER != 0 && t.flags.muerto == 0 {
                        if dist > 2 {
                            self.write_console_msg(1, ui, "Estás demasiado lejos.", font::INFO);
                            return Ok(());
                        }
                        let tmap = t.pos.map;
                        let zs = ao_data::consts::trigger::ZONASEGURA as i32;
                        if self.tile(tmap, x, y)?.trigger == zs
                            || self.tile(pos.map, pos.x, pos.y)?.trigger == zs
                        {
                            self.write_console_msg(1, ui, "No podés robar aquí.", font::WARNING);
                            return Ok(());
                        }
                        self.do_robar(ui, tu)?;
                    }
                } else {
                    self.write_console_msg(1, ui, "No a quien robarle!.", font::INFO);
                }
            }
            skill::TALAR => {
                if !self.intervalo_permite_trabajar(ui, true) {
                    return Ok(());
                }
                let arma = self.users[ui as usize].invent.weapon_eqp_obj_index;
                if arma == 0 {
                    self.write_console_msg(1, ui, "Deberías equiparte el hacha.", font::INFO);
                    return Ok(());
                }
                if self.herramienta_de(arma) != ao_data::objs::herramienta::HACHA {
                    self.aviso_herramienta(ui, "Para talar tenés que tener equipada el hacha de leñador.");
                    return Ok(());
                }
                let oi = self.tile(pos.map, x, y)?.obj_info.obj_index;
                if oi > 0 {
                    if dist > 2 {
                        self.write_console_msg(1, ui, "Estas demasiado lejos.", font::INFO);
                        return Ok(());
                    }
                    if pos.x == x && pos.y == y {
                        self.write_console_msg(1, ui, "No podés talar desde allí.", font::INFO);
                        return Ok(());
                    }
                    if self.obj(oi)?.obj_type == ot::OT_ARBOLES {
                        self.play_wave_pc_area(ui, crate::consts::snd::TALAR, pos.x, pos.y);
                        self.do_talar(ui);
                    }
                } else {
                    self.write_console_msg(1, ui, "No hay ningún árbol ahí.", font::INFO);
                }
            }
            skill::MINERIA => {
                if !self.intervalo_permite_trabajar(ui, true) {
                    return Ok(());
                }
                let arma = self.users[ui as usize].invent.weapon_eqp_obj_index;
                if arma == 0 || self.herramienta_de(arma) != ao_data::objs::herramienta::PIQUETE {
                    self.aviso_herramienta(ui, "Para minar tenés que tener equipado el piquete de minero.");
                    return Ok(());
                }
                let oi = self.tile(pos.map, x, y)?.obj_info.obj_index;
                // D-540: el nombre de la veta sale una vez, no a cada golpe.
                let f = &self.users[ui as usize].flags;
                let la_misma = oi > 0 && (f.target_obj, f.target_obj_map, f.target_obj_x, f.target_obj_y) == (oi, pos.map, x, y);
                if !(self.opts.trabajo_continuo && la_misma) {
                    self.look_at_tile(ui, pos.map, x, y)?;
                }
                if oi > 0 {
                    if dist > 2 {
                        self.write_console_msg(1, ui, "Estás demasiado lejos.", font::INFO);
                        return Ok(());
                    }
                    let o = self.obj(oi)?;
                    // D-109: en los datos de CoverAO los yacimientos son `ObjType=20`.
                    let es_yacimiento = o.obj_type == ot::OT_YACIMIENTO
                        || (self.opts.yacimientos_por_mineral && o.mineral_index > 0);
                    if es_yacimiento {
                        self.do_mineria(ui);
                    } else {
                        self.write_console_msg(1, ui, "Ahí no hay ningún yacimiento.", font::INFO);
                    }
                } else {
                    self.write_console_msg(1, ui, "Ahí no hay ningun yacimiento.", font::INFO);
                }
            }
            skill::BOTANICA if self.opts.alquimia_sastreria => {
                self.work_left_click_botanica(ui, x, y)?;
            }
            skill::DOMAR => {
                self.look_at_tile(ui, pos.map, x, y)?;
                let tn = self.users[ui as usize].flags.target_npc;
                if tn > 0 {
                    let n = self.npc(tn as i32)?;
                    if n.flags.domable > 0 {
                        if dist > 2 {
                            self.write_console_msg(1, ui, "Estás demasiado lejos.", font::INFO);
                            return Ok(());
                        }
                        if n.flags.attacked_by != 0 {
                            self.write_console_msg(
                                1,
                                ui,
                                "No podés domar una criatura que está luchando con un jugador.",
                                font::INFO,
                            );
                            return Ok(());
                        }
                        self.do_domar(ui, tn)?;
                    } else {
                        self.write_console_msg(1, ui, "No podés domar a esa criatura.", font::INFO);
                    }
                } else {
                    self.write_console_msg(1, ui, "No hay ninguna criatura alli!.", font::INFO);
                }
            }
            FUNDIR_METAL => {
                if !self.intervalo_permite_trabajar(ui, true) {
                    return Ok(());
                }
                // D-110: el VB6 usa la fragua del último clic común (`TargetObj`), no la del
                // clic de trabajo: había que mirar la fragua antes de usar el mineral.
                if self.opts.avisos_trabajo {
                    self.look_at_tile(ui, pos.map, x, y)?;
                }
                let to = self.users[ui as usize].flags.target_obj;
                if to > 0 && self.obj(to)?.obj_type == ot::OT_FRAGUA {
                    let f = &self.users[ui as usize].flags;
                    let (slot, tinv) = (f.target_obj_inv_slot, f.target_obj_inv_index);
                    if !self.users[ui as usize].invent.valido(slot as i32) {
                        return Ok(());
                    }
                    let o = self.users[ui as usize].invent.object[slot as usize - 1];
                    if o.obj_index != tinv {
                        if o.obj_index == 0 || o.amount == 0 {
                            self.write_console_msg(1, ui, "No tienes más minerales", font::INFO);
                            return Ok(());
                        }
                        self.write_error_msg(ui, "Has sido expulsado por el sistema anti cheats.");
                        self.flush_buffer(ui);
                        self.close_socket(ui, true);
                        return Ok(());
                    }
                    self.fundir_mineral(ui)?;
                } else {
                    self.write_console_msg(1, ui, "Ahí no hay ninguna fragua.", font::INFO);
                }
            }
            skill::HERRERIA => {
                self.look_at_tile(ui, pos.map, x, y)?;
                let to = self.users[ui as usize].flags.target_obj;
                if to > 0 && self.obj(to)?.obj_type == ot::OT_YUNQUE {
                    let n = self.write_blacksmith(ui, true) + self.write_blacksmith(ui, false);
                    if n == 0 && self.opts.recetas_validas {
                        self.write_console_msg(
                            1,
                            ui,
                            "Todavía no sabés fabricar nada: necesitás más skill de Herrería.",
                            font::INFO,
                        );
                    }
                    self.enviar_materiales_boveda(ui);
                    self.write(ui, &ServerPacket::ShowBlacksmithForm);
                } else {
                    self.write_console_msg(1, ui, "Ahí no hay ningún yunque.", font::INFO);
                }
            }
            _ => {}
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Trabajo.bas:831 — `Int(-0.00125 * Skill^2 - 0.3 * Skill + 49)`.
    #[test]
    fn suerte_de_trabajo() {
        assert_eq!(suerte_trabajo(0), 49);
        assert_eq!(suerte_trabajo(10), 45); // -0.125 - 3 + 49 = 45.875
        assert_eq!(suerte_trabajo(50), 30); // -3.125 - 15 + 49 = 30.875
        assert_eq!(suerte_trabajo(100), 6); // -12.5 - 30 + 49 = 6.5
    }

    /// Trabajo.bas:79 — probabilidad de ocultarse.
    #[test]
    fn ocultarse() {
        assert!((suerte_ocultarse(0) - 11.24).abs() < 1e-9);
        // Skill 100: ((0.0002 - 0.0002)*100 + 0.0064)*100 + 0.1124 = 0.7524 ⇒ 75.24
        assert!((suerte_ocultarse(100) - 75.24).abs() < 1e-9);
        // Skill 100 ⇒ 100-Skill = 0 ⇒ 0.9571 * 500 = 478.55 ⇒ CInt 479.
        assert_eq!(tiempo_oculto(100, 500).unwrap(), 479);
        // Skill 0: -1 + 0.9229 - 0.88 + 0.9571 = 0 ⇒ 0.
        assert_eq!(tiempo_oculto(0, 500).unwrap(), 0);
    }

    /// Trabajo.bas:977 — tabla de Suerte de robar/meditar.
    #[test]
    fn tabla_suerte() {
        assert_eq!(suerte_tabla(0), 35);
        assert_eq!(suerte_tabla(10), 35);
        assert_eq!(suerte_tabla(11), 30);
        assert_eq!(suerte_tabla(55), 20);
        assert_eq!(suerte_tabla(99), 7);
        assert_eq!(suerte_tabla(100), 5);
    }

    /// Trabajo.bas:482.
    #[test]
    fn lingotes() {
        assert_eq!(minerales_para_lingote(items::HIERRO_CRUDO), 14);
        assert_eq!(minerales_para_lingote(items::PLATA_CRUDA), 20);
        assert_eq!(minerales_para_lingote(items::ORO_CRUDO), 35);
        assert_eq!(minerales_para_lingote(1), 10000);
    }
}

//! Herramientas por propiedad (D-161) y los oficios de CoverAO V0.9 que el VB6 de este repo no
//! tiene (D-162..D-164): Botánica (raíces con las Tijeras), Alquimia (pociones con la Olla) y
//! Sastrería (ropa con el Costurero).
//!
//! Referencia: `ref2/sf_coverao/x/Servidor/Codigo` (V0.9): `Trabajo.bas` `DoBotanica`,
//! `druidaConstruirItem`, `SastreConstruirItem`, `Modalquimia`, `ModSastreria`; `Acciones.bas`
//! (`Case TIJERAS`); `Protocol.bas` `WriteAlquimiaObjects`/`WriteSastreObjects`. En V0.9 las
//! herramientas son anillos (`ObjType=18`); en el `obj.dat` de este repo son armas
//! (`ObjType=2`), así que se usan equipadas como el serrucho.

use crate::inv::Obj;
use crate::oficios::suerte_trabajo;
use crate::send::font;
use crate::world::World;
use ao_data::consts::{class, obj_type as ot, skill};
use ao_data::objs::herramienta as h;
use ao_protocol::extra::{oficio, MaterialReceta, Receta};
use ao_protocol::PaqueteExtra;
use vb6compat::VbResult;

/// Números fijos de V0.9 (Declares.bas:362-387).
pub mod items {
    pub const RAIZ: i16 = 888;
    pub const TIJERAS: i16 = 885;
    pub const COSTURERO: i16 = 886;
    pub const OLLA: i16 = 887;
    pub const PIEL_LOBO: i16 = 414;
    pub const PIEL_OSO_PARDO: i16 = 415;
    pub const PIEL_OSO_POLAR: i16 = 1145;
}

/// `EsfuerzoBotanicaGeneral` / `EsfuerzoBotanicaDruida` (Declares.bas:320).
const ESFUERZO_BOTANICA_GENERAL: i16 = 4;
const ESFUERZO_BOTANICA_DRUIDA: i16 = 2;
/// Energía que gasta preparar una poción / coser una prenda (V0.9: 30 y 50 para todas las clases).
pub const ENERGIA_ALQUIMIA: i16 = 30;
pub const ENERGIA_SASTRERIA: i16 = 50;
/// `LABUROCARPINTERO` (V0.9 usa el mismo sonido para alquimia y sastrería).
const LABUROCARPINTERO: u8 = 42;

/// `Modalquimia` (V0.9 Trabajo.bas:971): el druida divide por 1, el resto por 3.
pub fn mod_alquimia(clase: i32) -> u8 {
    if clase == class::DRUIDA as i32 {
        1
    } else {
        3
    }
}

/// `ModSastreria` (V0.9 Trabajo.bas:439): el sastre divide por 1, el resto por 3.
pub fn mod_sastreria(clase: i32) -> u8 {
    if clase == class::SASTRE as i32 {
        1
    } else {
        3
    }
}

impl World {
    /// Qué herramienta es `oi` (un valor de [`ao_data::objs::herramienta`]; 0 = ninguna).
    /// Con `herramientas_por_propiedad` (D-161) manda la clave `Herramienta=` del objeto; si no
    /// la tiene, los números fijos del VB6 (con la caña 881 de D-108 y las tijeras, olla y
    /// costurero de V0.9 con `alquimia_sastreria`).
    pub fn herramienta_de(&self, oi: i16) -> u8 {
        use crate::oficios::items as vb;
        if oi <= 0 {
            return 0;
        }
        if self.opts.herramientas_por_propiedad {
            if let Ok(d) = self.obj(oi) {
                if d.herramienta > 0 {
                    return d.herramienta;
                }
            }
        }
        let v09 = self.opts.alquimia_sastreria;
        match oi {
            vb::HACHA_LENADOR => h::HACHA,
            vb::PIQUETE_MINERO => h::PIQUETE,
            // El VB6 llama `CAÑA_PESCA` al 138 y `RED_PESCA` al 543.
            vb::CANA_PESCA => h::CANA,
            vb::RED_PESCA => h::RED,
            vb::MARTILLO_HERRERO => h::MARTILLO,
            vb::SERRUCHO_CARPINTERO => h::SERRUCHO,
            vb::CANA_PESCA_COVERAO if self.opts.cana_de_pesca => h::CANA,
            items::TIJERAS if v09 => h::TIJERAS,
            items::OLLA if v09 => h::OLLA,
            items::COSTURERO if v09 => h::COSTURERO,
            _ => 0,
        }
    }

    /// La herramienta del arma equipada.
    pub fn herramienta_equipada(&self, ui: i16) -> u8 {
        self.herramienta_de(self.users[ui as usize].invent.weapon_eqp_obj_index)
    }

    /// Usar (doble clic) las tijeras, la olla o el costurero equipados (`UseInvItem` de V0.9,
    /// `Case otAnillo`). `true` si `herr` era una de esas.
    pub fn usar_herramienta_v09(&mut self, ui: i16, herr: u8, equipada: bool) -> bool {
        if !self.opts.alquimia_sastreria || !matches!(herr, h::TIJERAS | h::OLLA | h::COSTURERO) {
            return false;
        }
        if !equipada {
            self.write_console_msg(1, ui, "Antes de usar la herramienta deberías equipártela.", font::INFO);
            return true;
        }
        match herr {
            h::TIJERAS => self.write(
                ui,
                &ao_protocol::ServerPacket::WorkRequestTarget { skill: skill::BOTANICA },
            ),
            h::OLLA => {
                self.abrir_oficio_v09(ui, oficio::ALQUIMIA);
            }
            _ => {
                self.abrir_oficio_v09(ui, oficio::SASTRERIA);
            }
        }
        true
    }

    /// Manda la lista y abre la ventana (sólo el cliente nuevo la tiene). Devuelve cuántas
    /// recetas se mandaron.
    pub fn abrir_oficio_v09(&mut self, ui: i16, que: u8) -> usize {
        let recetas = self.recetas_oficio(ui, que);
        let nombre = if que == oficio::ALQUIMIA { "Alquimia" } else { "Sastrería" };
        let p = PaqueteExtra::RecetasOficio { oficio: que, recetas: Vec::new() };
        let u = &self.users[ui as usize];
        if !u.cliente_nuevo || u.cliente_nuevo_version < p.version_minima() {
            self.write_console_msg(
                1,
                ui,
                &format!("Tu cliente no tiene la ventana de {nombre}: actualizá al cliente nuevo de {}.", self.data.server_ini.nombre_juego),
                font::INFO,
            );
            return 0;
        }
        if recetas.is_empty() {
            let que_hace = if que == oficio::ALQUIMIA { "preparar" } else { "coser" };
            self.write_console_msg(
                1,
                ui,
                &format!("Todavía no sabés {que_hace} nada: necesitás más skill de {nombre}."),
                font::INFO,
            );
            return 0;
        }
        let n = recetas.len();
        self.enviar_materiales_boveda(ui);
        let bytes = PaqueteExtra::RecetasOficio { oficio: que, recetas }.bytes();
        self.write_raw(ui, &bytes);
        n
    }

    /// `WriteAlquimiaObjects` / `WriteSastreObjects` (V0.9 Protocol.bas:13119): lo de
    /// `ObjDruida.dat` / `ObjSastre.dat` con skill `<= Skill \ Mod(Clase)`. Se saltean los
    /// objetos que no existen, sin skill o sin materiales y los repetidos (como D-111).
    pub fn recetas_oficio(&self, ui: i16, que: u8) -> Vec<Receta> {
        let u = &self.users[ui as usize];
        let (lista, sk, md) = if que == oficio::ALQUIMIA {
            (&self.data.obj_druida, skill::ALQUIMIA, mod_alquimia(u.clase))
        } else {
            (&self.data.obj_sastre, skill::SASTRERIA, mod_sastreria(u.clase))
        };
        let tope = (u.stats.user_skills[sk as usize - 1] / md) as i16;
        let mut out: Vec<Receta> = Vec::new();
        for &oi in lista {
            let Ok(d) = self.obj(oi) else { continue };
            let req = self.requisito_oficio(oi, que);
            let mats = self.materiales_oficio(oi, que);
            if req == 0 || mats.is_empty() || d.name.is_empty() || out.iter().any(|r| r.index == oi) {
                continue;
            }
            if req <= tope {
                out.push(Receta {
                    index: oi,
                    nombre: d.name.clone(),
                    materiales: mats
                        .into_iter()
                        .map(|(obj, cantidad)| MaterialReceta {
                            obj,
                            nombre: self.obj(obj).map(|o| o.name.clone()).unwrap_or_default(),
                            cantidad,
                        })
                        .collect(),
                });
            }
        }
        out
    }

    /// Skill que pide `oi` en el oficio (`SkPociones` / `SkSastreria`).
    fn requisito_oficio(&self, oi: i16, que: u8) -> i16 {
        match self.obj(oi) {
            Ok(d) if que == oficio::ALQUIMIA => d.sk_pociones,
            Ok(d) => d.sk_sastreria,
            Err(_) => 0,
        }
    }

    /// Materiales (objeto, cantidad) para fabricar uno.
    fn materiales_oficio(&self, oi: i16, que: u8) -> Vec<(i16, i16)> {
        let Ok(d) = self.obj(oi) else { return Vec::new() };
        let v = if que == oficio::ALQUIMIA {
            vec![(items::RAIZ, d.raices)]
        } else {
            vec![
                (items::PIEL_LOBO, d.piel_lobo),
                (items::PIEL_OSO_PARDO, d.piel_oso_pardo),
                (items::PIEL_OSO_POLAR, d.piel_oso_polar),
            ]
        };
        v.into_iter().filter(|&(_, c)| c > 0).collect()
    }

    /// Pedido de fabricar que llega por `CraftCarpenter` (D-163/D-164): si `item` es una receta
    /// de Alquimia o Sastrería (y no del carpintero), la fabrica y devuelve `true`.
    pub fn craft_oficio_v09(&mut self, ui: i16, item: i16) -> VbResult<bool> {
        if !self.opts.alquimia_sastreria || self.data.obj_carpintero.contains(&item) {
            return Ok(false);
        }
        let que = if self.data.obj_druida.contains(&item) {
            oficio::ALQUIMIA
        } else if self.data.obj_sastre.contains(&item) {
            oficio::SASTRERIA
        } else {
            return Ok(false);
        };
        self.construir_oficio_v09(ui, item, que)?;
        Ok(true)
    }

    /// `druidaConstruirItem` / `SastreConstruirItem` (V0.9 Trabajo.bas:2427, :391): con la
    /// herramienta equipada, la skill (sin dividir por la clase, como V0.9) y los materiales,
    /// gasta la energía y los materiales, da el objeto y sube la skill. No falla nunca (V0.9
    /// tampoco): la skill decide qué se puede fabricar.
    pub fn construir_oficio_v09(&mut self, ui: i16, item: i16, que: u8) -> VbResult<()> {
        self.invisibilidad_al_trabajar(ui);
        let (herr, sk, energia, nombre_herr) = if que == oficio::ALQUIMIA {
            (h::OLLA, skill::ALQUIMIA, ENERGIA_ALQUIMIA, "la olla")
        } else {
            (h::COSTURERO, skill::SASTRERIA, ENERGIA_SASTRERIA, "el costurero")
        };
        let req = self.requisito_oficio(item, que);
        let mats = self.materiales_oficio(item, que);
        if req == 0 || mats.is_empty() {
            return Ok(());
        }
        if self.herramienta_equipada(ui) != herr {
            self.write_console_msg(1, ui, &format!("Para fabricar eso tenés que tener equipado {nombre_herr}."), font::INFO);
            return Ok(());
        }
        if (self.users[ui as usize].stats.user_skills[sk as usize - 1] as i16) < req {
            self.write_console_msg(1, ui, "No tenés suficiente skill para fabricar eso.", font::INFO);
            return Ok(());
        }
        for &(obj, cant) in &mats {
            if !self.tiene_materiales(obj, cant, ui) {
                self.write_console_msg(1, ui, "No tenés suficientes materiales.", font::INFO);
                return Ok(());
            }
        }
        if self.users[ui as usize].stats.min_sta < energia {
            self.write_console_msg(1, ui, "No tienes suficiente energía.", font::INFO);
            return Ok(());
        }
        self.users[ui as usize].stats.min_sta -= energia;
        let sta = self.users[ui as usize].stats.min_sta;
        self.write(ui, &ao_protocol::ServerPacket::UpdateSta { min_sta: sta });
        for &(obj, cant) in &mats {
            self.gastar_materiales(obj, cant, ui)?;
        }
        self.write_console_msg(1, ui, "¡Has construido el objeto!", font::INFO);
        let o = Obj { amount: 1, obj_index: item };
        if !self.meter_item_en_inventario(ui, o) {
            let pos = self.users[ui as usize].pos;
            self.tirar_item_al_piso(pos, o, true);
        }
        self.subir_skill(ui, sk)?;
        self.update_user_inv(true, ui, 0)?;
        let p = self.users[ui as usize].pos;
        self.play_wave_pc_area(ui, LABUROCARPINTERO, p.x, p.y);
        self.users[ui as usize].counters.trabajando += 1;
        Ok(())
    }

    /// Clic de trabajo con las tijeras (V0.9 Acciones.bas `Case TIJERAS` + `DoBotanica`).
    pub fn work_left_click_botanica(&mut self, ui: i16, x: i16, y: i16) -> VbResult<()> {
        if !self.opts.alquimia_sastreria || !self.intervalo_permite_trabajar(ui, true) {
            return Ok(());
        }
        if self.herramienta_equipada(ui) != h::TIJERAS {
            self.write_console_msg(1, ui, "Para juntar raíces tenés que tener equipadas las tijeras.", font::INFO);
            return Ok(());
        }
        let pos = self.users[ui as usize].pos;
        let oi = self.tile(pos.map, x, y)?.obj_info.obj_index;
        if oi <= 0 || self.obj(oi)?.obj_type != ot::OT_ARBOLES {
            self.write_console_msg(1, ui, "No hay ningún árbol ahí.", font::INFO);
            return Ok(());
        }
        if (pos.x - x).abs() + (pos.y - y).abs() > 2 {
            self.write_console_msg(1, ui, "Estás demasiado lejos.", font::INFO);
            return Ok(());
        }
        if self.zona_segura_trabajo(ui)? {
            self.write_console_msg(1, ui, "No puedes juntar raíces en zona segura.", font::INFO);
            return Ok(());
        }
        self.play_wave_pc_area(ui, crate::consts::snd::TALAR, pos.x, pos.y);
        self.do_botanica(ui)
    }

    /// `DoBotanica` (V0.9 Trabajo.bas:1918).
    pub fn do_botanica(&mut self, ui: i16) -> VbResult<()> {
        self.invisibilidad_al_trabajar(ui);
        let druida = self.users[ui as usize].clase == class::DRUIDA as i32;
        if !self.intento_de_trabajo(ui, druida, if druida { ESFUERZO_BOTANICA_DRUIDA } else { ESFUERZO_BOTANICA_GENERAL })? {
            return Ok(());
        }
        let sk = self.users[ui as usize].stats.user_skills[skill::BOTANICA as usize - 1];
        let suerte = suerte_trabajo(sk);
        let res = self.rng.random_number(1, suerte as i32);
        if res <= 6 {
            let amount = if druida { self.rng.random_number(1, 6) } else { self.rng.random_number(1, 2) } as i16;
            let o = Obj { amount, obj_index: items::RAIZ };
            if !self.meter_item_en_inventario(ui, o) {
                let pos = self.users[ui as usize].pos;
                self.tirar_item_al_piso(pos, o, true);
            }
            self.write_console_msg(1, ui, &format!("¡Has obtenido raíces! ({amount})"), font::INFO);
        } else {
            self.mensaje_trabajo(ui, 10, "¡No has obtenido raíces!");
        }
        self.subir_skill(ui, skill::BOTANICA)?;
        self.users[ui as usize].counters.trabajando += 1;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modificadores_de_clase() {
        assert_eq!(mod_alquimia(class::DRUIDA as i32), 1);
        assert_eq!(mod_alquimia(class::MAGO as i32), 3);
        assert_eq!(mod_sastreria(class::SASTRE as i32), 1);
        assert_eq!(mod_sastreria(class::GUERRERO as i32), 3);
    }
}

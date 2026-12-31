//! D-585 (P-249): el Proveedor. "Que haya un mercader en las ciudades el cual vos podés cargarle cuáles son los ítems que
//! comprás cada vez que te morís y comprar todo en ese mismo y de 1 click, así no tenés que recorrer toda la ciudad."
//!
//! Un NPC ([`NPC_PROVEEDOR`]) cerca del banco de cada ciudad guarda la lista de cada personaje: objetos y cuántos quiere
//! tener. "Comprar todo" trae lo que falta de los comerciantes de esa ciudad, con el precio, el descuento y las reglas de
//! cada uno. Si el oro que lleva no alcanza sigue con el del banco. Lo que se viste y no tiene reemplazo queda puesto.
//!
//! Una lista de [`GRATIS`] objetos es de todos; con el producto de la tienda son [`pt::LISTAS_COMPRAS`] de [`CON_PRODUCTO`].

use crate::comercio::{precio_compra, precio_mostrado};
use crate::send::font;
use crate::world::World;
use ao_data::consts::{obj_type as ot, skill};
use crate::inv::{distancia, Obj};
use ao_protocol::{tienda as pt, PaqueteExtra};
use std::collections::BTreeMap;
use vb6compat::ini::ProfileFile;
use vb6compat::VbResult;

/// `NpcType` del Proveedor (libre en los datos de CoverAO).
pub const NPC_PROVEEDOR: i32 = 20;
/// Cuántos objetos entran en la lista de todos, y en cada una con el producto de la tienda.
pub const GRATIS: usize = 12;
pub const CON_PRODUCTO: usize = 30;
/// Hasta dónde se puede estar del Proveedor.
const DISTANCIA: i32 = 3;
/// Lo más que se puede pedir de un objeto: una pila.
const MAX_PILA: i16 = 10_000;
/// Sección del charfile.
const SEC: &str = "COMPRAS";

/// (objeto, cuántos quiere tener).
pub type Lista = Vec<(i16, i16)>;

/// `38-200,39-100`. Lo que no se entiende o está repetido no cuenta.
fn leer_lista(s: &str) -> Lista {
    let mut l = Lista::new();
    for p in s.split([',', ' ']) {
        let Some((o, c)) = p.split_once('-') else { continue };
        let (Ok(o), Ok(c)) = (o.trim().parse::<i16>(), c.trim().parse::<i16>()) else { continue };
        if o > 0 && c > 0 && !l.iter().any(|x| x.0 == o) {
            l.push((o, c.min(MAX_PILA)));
        }
    }
    l
}

fn escribir_lista(l: &Lista) -> String {
    l.iter().map(|(o, c)| format!("{o}-{c}")).collect::<Vec<_>>().join(",")
}

impl World {
    pub(crate) fn compras_al_entrar(&mut self, ui: i16) {
        let f = ProfileFile::load(&self.paths.charfile(&self.users[ui as usize].name));
        let mut l: Vec<Lista> = (1..=pt::LISTAS_COMPRAS).map(|n| leer_lista(&f.get(SEC, &format!("Lista{n}")))).collect();
        l.iter_mut().for_each(|l| l.truncate(CON_PRODUCTO));
        self.users[ui as usize].compras = l;
    }

    pub(crate) fn guardar_compras(&self, ui: i16, path: &std::path::Path) {
        let listas = &self.users[ui as usize].compras;
        let mut f = ProfileFile::load(path);
        let mut cambio = false;
        for (i, l) in listas.iter().enumerate() {
            let (k, v) = (format!("Lista{}", i + 1), escribir_lista(l));
            if f.get(SEC, &k) != v {
                f.set(SEC, &k, (!v.is_empty()).then_some(v.as_str()));
                cambio = true;
            }
        }
        if cambio {
            if let Err(e) = f.save(path) {
                tracing::error!("No se pudo guardar la lista de compras de {}: {e}", self.users[ui as usize].name);
            }
        }
    }

    /// (listas, objetos en cada una) que tiene la cuenta.
    fn tope_compras(&mut self, ui: i16) -> (usize, usize) {
        if self.tiene_listas_de_compras(ui) {
            (pt::LISTAS_COMPRAS as usize, CON_PRODUCTO)
        } else {
            (1, GRATIS)
        }
    }

    /// Lo que venden los comerciantes de la ciudad de `mapa`: objeto -> (NPC, casilla).
    fn en_venta_en_la_ciudad(&self, mapa: i16) -> BTreeMap<i16, (i16, u8)> {
        let centro = ao_data::maps::WorldPos { map: mapa, x: 0, y: 0 };
        let mut v = BTreeMap::new();
        for ni in 1..=self.last_npc {
            let n = &self.npcs[ni as usize];
            if !n.flags.npc_active || n.comercia != 1 || n.npc_type == crate::inv::NPC_TRANSPORTADOR || !self.mapa_de_la_ciudad(centro, n.pos.map) {
                continue;
            }
            for (s, o) in n.invent.object.iter().enumerate().take(n.invent.capacidad as usize) {
                // Los pergaminos se compran una vez; los pasajes, donde sale el barco.
                let entra = o.obj_index > 0
                    && o.amount > 0
                    && self.obj(o.obj_index).is_ok_and(|d| !matches!(d.obj_type, ot::OT_PASAJES | ot::OT_PERGAMINOS | ot::OT_LLAVES));
                if entra {
                    v.entry(o.obj_index).or_insert((ni, s as u8 + 1));
                }
            }
        }
        v
    }

    fn entiende_compras(&self, ui: i16) -> bool {
        let u = &self.users[ui as usize];
        u.cliente_nuevo && u.cliente_nuevo_version >= ao_protocol::extra::VERSION_COMPRAS
    }

    /// El Proveedor que lo atiende. Si no hay, le dice por qué.
    fn proveedor_cerca(&mut self, ui: i16) -> Option<i16> {
        let u = &self.users[ui as usize];
        if u.flags.muerto == 1 {
            self.write_console_msg(1, ui, "¡¡Estás muerto!!", font::INFO);
            return None;
        }
        if u.flags.comerciando {
            return None;
        }
        let p = u.pos;
        let ni = (1..=self.last_npc).find(|&i| {
            let n = &self.npcs[i as usize];
            n.flags.npc_active && n.npc_type == NPC_PROVEEDOR && distancia(n.pos, p) <= DISTANCIA
        });
        let Some(ni) = ni else {
            self.write_console_msg(1, ui, "Acercate al Proveedor: está cerca del banco de cada ciudad.", font::INFO);
            return None;
        };
        (!self.npc_rechaza_enemigo(ui, ni)).then_some(ni)
    }

    /// Doble clic en el Proveedor.
    pub(crate) fn proveedor_hablar(&mut self, ui: i16) {
        if self.proveedor_cerca(ui).is_none() {
            return;
        }
        if !self.entiende_compras(ui) {
            self.write_console_msg(1, ui, "El Proveedor atiende con el cliente nuevo.", font::INFO);
            return;
        }
        self.write_compras(ui, true);
    }

    fn write_compras(&mut self, ui: i16, abrir: bool) {
        let desc = self.descuento_user(ui);
        let productos = self
            .en_venta_en_la_ciudad(self.users[ui as usize].pos.map)
            .into_keys()
            .filter_map(|o| Some((o, precio_mostrado(self.obj(o).ok()?.valor, desc))))
            .collect();
        let (listas, max_objetos) = self.tope_compras(ui);
        let u = &self.users[ui as usize];
        // La lista entera aunque sea más larga que el tope (compró y devolvió): se ve y se puede achicar.
        let p = PaqueteExtra::Compras {
            abrir,
            max_objetos: max_objetos as u8,
            banco: u.stats.banco,
            productos,
            listas: (0..listas).map(|i| u.compras.get(i).cloned().unwrap_or_default()).collect(),
        };
        self.write_raw(ui, &p.bytes());
    }

    /// `/COMPRAS LISTA n 38-200 39-100` y `/COMPRAS COMPRAR n`, de la ventana del cliente nuevo.
    pub(crate) fn comando_compras(&mut self, ui: i16, args: &str) -> VbResult<()> {
        let mut p = args.splitn(3, ' ');
        let que = p.next().unwrap_or("").to_uppercase();
        let n = p.next().and_then(|x| x.parse::<usize>().ok()).unwrap_or(0);
        let (listas, objetos) = self.tope_compras(ui);
        if !(1..=listas).contains(&n) {
            self.proveedor_hablar(ui);
            return Ok(());
        }
        match que.as_str() {
            "LISTA" => {
                let mut l = leer_lista(p.next().unwrap_or(""));
                l.retain(|x| self.obj(x.0).is_ok());
                l.truncate(objetos);
                let c = &mut self.users[ui as usize].compras;
                c.resize(c.len().max(n), Lista::new());
                c[n - 1] = l;
            }
            "COMPRAR" => self.comprar_lista(ui, n - 1)?,
            _ => {}
        }
        Ok(())
    }

    fn comprar_lista(&mut self, ui: i16, n: usize) -> VbResult<()> {
        if self.proveedor_cerca(ui).is_none() {
            return Ok(());
        }
        let lista = self.users[ui as usize].compras.get(n).cloned().unwrap_or_default();
        let venta = self.en_venta_en_la_ciudad(self.users[ui as usize].pos.map);
        let desc = self.descuento_user(ui);
        let (mut gastado, mut compro) = (0i32, 0);
        let (mut no_se_vende, mut sin_oro, mut sin_lugar) = (vec![], vec![], vec![]);
        for (oi, quiere) in lista {
            let tengo: i32 = self.users[ui as usize].invent.object.iter().filter(|o| o.obj_index == oi).map(|o| o.amount as i32).sum();
            let falta = (quiere as i32 - tengo).clamp(0, MAX_PILA as i32) as i16;
            if falta == 0 {
                continue;
            }
            let (nombre, valor) = self.obj(oi).map(|o| (o.name.clone(), o.valor))?;
            let Some(&(ni, slot)) = venta.get(&oi) else {
                no_se_vende.push(nombre);
                continue;
            };
            let cant = falta.min(self.npcs[ni as usize].invent.object[slot as usize - 1].amount);
            if cant < 1 {
                no_se_vende.push(nombre);
                continue;
            }
            // D-268: lo de facción, sólo para el ejército y el rango. Avisa sola.
            if !self.puede_comprar_faccionaria(ui, oi) {
                continue;
            }
            let precio = precio_compra(valor, desc, cant)?;
            let st = &self.users[ui as usize].stats;
            if (st.gld.max(0) as i64 + st.banco.max(0) as i64) < precio as i64 {
                sin_oro.push(nombre);
                continue;
            }
            if self.casilla_para(ui, oi, cant).is_none() || !self.meter_item_en_inventario(ui, Obj { obj_index: oi, amount: cant }) {
                sin_lugar.push(nombre);
                continue;
            }
            let st = &mut self.users[ui as usize].stats;
            let de_encima = precio.min(st.gld.max(0));
            st.gld -= de_encima;
            st.banco -= precio - de_encima;
            gastado = gastado.saturating_add(precio);
            compro += 1;
            self.quitar_npc_inv_item(ni, slot, cant)?;
            let quien = self.users[ui as usize].name.clone();
            self.log_obj_comercio(oi, cant, &format!("{quien} compró del Proveedor"))?;
            self.vestir_si_no_tiene(ui, oi);
        }
        if compro > 0 {
            self.update_user_inv(true, ui, 0)?;
            self.write_update_user_stats(ui)?;
            self.subir_skill(ui, skill::COMERCIAR)?;
            self.write_console_msg(1, ui, &format!("Compraste lo que te faltaba por {} de oro.", crate::mercado_web::miles(gastado as i64)), font::INFO);
        } else if no_se_vende.is_empty() && sin_oro.is_empty() && sin_lugar.is_empty() {
            self.write_console_msg(1, ui, "No te falta nada de la lista.", font::INFO);
        }
        for (que, l) in [("No te alcanzó el oro para", sin_oro), ("No te entró en el inventario", sin_lugar), ("En esta ciudad no se vende", no_se_vende)] {
            if !l.is_empty() {
                self.write_console_msg(1, ui, &format!("{que}: {}.", l.join(", ")), font::INFO);
            }
        }
        self.write_compras(ui, false);
        Ok(())
    }

    /// Se pone lo recién comprado si en esa casilla de equipo no lleva nada.
    fn vestir_si_no_tiene(&mut self, ui: i16, oi: i16) {
        let inv = &self.users[ui as usize].invent;
        let libre = self.ranura_de(oi).filter(|&r| crate::equipo::ranura_equipable(r)).is_some_and(|r| inv.object[r as usize - 1].obj_index == 0);
        let slot = inv.object.iter().take(inv.max_slots as usize).position(|o| o.obj_index == oi);
        if let Some(s) = slot.filter(|_| libre && self.clase_puede_usar_item(ui, oi)) {
            // D-617: a su casilla de equipo, como con el doble clic.
            self.equipar_con_ranuras(ui, s as u8 + 1);
            self.users[ui as usize].redir_uso = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_lista_va_y_vuelve() {
        let l = leer_lista("38-200,39-100");
        assert_eq!(l, [(38, 200), (39, 100)]);
        assert_eq!(leer_lista(&escribir_lista(&l)), l);
        // Del cliente viene separada por espacios. Repetidos, ceros y basura no entran.
        assert_eq!(leer_lista("38-200 38-5 x-1 40-0 -3-4 41-32000 42"), [(38, 200), (41, 10_000)]);
        assert!(leer_lista("").is_empty());
    }
}

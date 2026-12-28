//! C-273 (P-249): la ventana del Proveedor. A la izquierda lo que se vende en la ciudad, a la derecha la lista de lo que el
//! personaje quiere tener siempre, y un botón que compra lo que falta (D-585).
//!
//! La lista se guarda en el servidor, con el personaje. Los cambios se mandan al cerrar la ventana y antes de comprar.

use macroquad::prelude::*;

use crate::app::{App, Item};
use crate::cantidad_rapida::costo;
use crate::datos_juego::{miles, DatosJuego};
use crate::grilla::{self, ROJO};
use crate::info_objetos::Lugar;
use crate::oscuro::{O_APAGADO, O_DORADO_OSC, O_TEXTO, O_TITULO};
use crate::ui::{r, Alin, OpcCampo, Trazo, R};

const FILA: f32 = 26.0;
/// Renglones de la lista a la vista.
const VISIBLES: usize = 9;
const MAX_PILA: i64 = 10_000;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Renglon {
    pub obj: i16,
    pub cant: String,
}

#[derive(Debug, Clone, Default)]
pub struct VCompras {
    /// (objeto, precio de uno).
    productos: Vec<(i16, f32)>,
    listas: Vec<Vec<Renglon>>,
    /// Las que cambiaron y el servidor no sabe.
    cambiadas: Vec<bool>,
    max: usize,
    banco: i64,
    en: usize,
    buscar: String,
    scroll: usize,
    scroll_lista: usize,
}

/// Cuántos poner al agregar algo: lo que se gasta va de a 100.
fn cantidad_inicial(tipo: i32) -> i64 {
    match tipo {
        // Comida, poción, bebida, flechas.
        1 | 11 | 13 | 32 => 100,
        _ => 1,
    }
}

impl VCompras {
    fn precio(&self, obj: i16) -> Option<f32> {
        self.productos.iter().find(|p| p.0 == obj).map(|p| p.1)
    }

    fn agregar(&mut self, obj: i16, cant: i64) -> bool {
        let l = &mut self.listas[self.en];
        if l.len() >= self.max || l.iter().any(|x| x.obj == obj) {
            return false;
        }
        l.push(Renglon { obj, cant: cant.clamp(1, MAX_PILA).to_string() });
        self.cambiadas[self.en] = true;
        true
    }

    /// El comando con la lista `n`, si cambió.
    fn guardar(&mut self, n: usize) -> Option<String> {
        if !std::mem::take(&mut self.cambiadas[n]) {
            return None;
        }
        let l: Vec<String> = self.listas[n].iter().filter_map(|x| Some(format!("{}-{}", x.obj, x.cant.trim().parse::<i64>().ok().filter(|c| *c > 0)?))).collect();
        Some(format!("COMPRAS LISTA {} {}", n + 1, l.join(" ")).trim_end().to_string())
    }
}

/// Lo que falta comprar: `quiere` menos lo que lleva.
fn falta(quiere: &str, tengo: i64) -> i64 {
    (quiere.trim().parse::<i64>().unwrap_or(0) - tengo).clamp(0, MAX_PILA)
}

impl App {
    pub fn recibir_compras(&mut self, abrir: bool, max: u8, banco: i32, productos: Vec<(i16, f32)>, listas: Vec<Vec<(i16, i16)>>) {
        if !abrir && self.v.compras.is_none() {
            return;
        }
        let mut v = self.v.compras.take().unwrap_or_default();
        (v.productos, v.max, v.banco) = (productos, max as usize, banco as i64);
        if abrir || v.listas.len() != listas.len() {
            v.cambiadas = vec![false; listas.len()];
            v.listas = listas.into_iter().map(|l| l.into_iter().map(|(obj, c)| Renglon { obj, cant: c.to_string() }).collect()).collect();
            v.en = v.en.min(v.listas.len().saturating_sub(1));
        }
        let datos = self.datos_juego();
        let orden = |o: i16| datos.as_deref().and_then(|d| d.objeto(o as i32)).map(|o| (o.tipo, o.nivel, o.nombre.clone()));
        v.productos.sort_by_cached_key(|p| orden(p.0));
        if !v.listas.is_empty() {
            self.v.compras = Some(v);
        }
    }

    pub fn cerrar_compras(&mut self) {
        if let Some(mut v) = self.v.compras.take() {
            for n in 0..v.listas.len() {
                if let Some(c) = v.guardar(n) {
                    self.comando_extra(c);
                }
            }
        }
    }

    fn cp_boton(&mut self, a: R, t: &str, puede: bool) -> bool {
        let si = self.ui.boton_oscuro(a, t, puede);
        if si {
            self.son.wav_nombre("click", 0);
        }
        si
    }

    fn cp_item(&self, d: Option<&DatosJuego>, obj: i16, precio: f32) -> Item {
        let o = d.and_then(|d| d.objeto(obj as i32));
        Item {
            obj,
            nombre: o.map_or_else(|| format!("Objeto {obj}"), |o| o.nombre.clone()),
            cantidad: 1,
            grh: o.map_or(0, |o| o.grh as i16),
            tipo: o.map_or(0, |o| o.tipo as u8),
            precio,
            puede_usar: true,
            ..Default::default()
        }
    }

    fn cp_tengo(&self, obj: i16) -> i64 {
        self.inv.iter().chain(&self.equipo).filter(|i| i.obj == obj).map(|i| i.cantidad as i64).sum()
    }

    /// Ventana *Lista de compras*.
    pub fn v_compras(&mut self) {
        let Some(mut v) = self.v.compras.take() else { return };
        let datos = self.datos_juego();
        let d = datos.as_deref();
        let a = r(130.0, 90.0, 540.0, 404.0);
        let (cerrar, y0) = self.ventana_oscura(a, "Lista de compras");
        let (x, w) = (a.x + 18.0, a.w - 36.0);
        let (gw, gh) = grilla::tamano(6, 8);

        // Lo que se vende.
        self.ui.campo("compras.buscar", r(x, y0, gw, 22.0), &mut v.buscar, OpcCampo { clave: false, max: 30, solo_numeros: false });
        if v.buscar.is_empty() && self.ui.foco != Some(crate::ui::id("compras.buscar")) {
            self.texto_madera("Buscar entre lo que venden acá", r(x + 6.0, y0, gw - 10.0, 22.0), 12.0, O_APAGADO, Alin::Izq);
        }
        let b = v.buscar.trim().to_lowercase();
        let ven: Vec<Item> = v.productos.iter().map(|p| self.cp_item(d, p.0, p.1)).filter(|i| b.is_empty() || i.nombre.to_lowercase().contains(&b)).collect();
        let g = self.grilla(x, y0 + 28.0, 6, 8, ven.len(), &mut v.scroll);
        for (i, c) in g.celdas {
            let it = &ven[i];
            let en_lista = v.listas[v.en].iter().any(|l| l.obj == it.obj);
            self.casillero(c, it.grh as i32, &it.nombre, None, None, en_lista);
            if !self.usable_por_mi(it.obj) {
                self.ui.rect(r(c.x + 1.0, c.y + 1.0, c.w - 2.0, c.h - 2.0), Color::new(0.7, 0.05, 0.05, 0.28));
            }
        }
        if let Some(i) = g.encima {
            self.ayuda_item(&ven[i], Lugar::Tienda);
        }
        if let Some((i, _)) = g.click {
            if v.agregar(ven[i].obj, cantidad_inicial(ven[i].tipo as i32)) {
                self.son.wav_nombre("click", 0);
                v.scroll_lista = usize::MAX;
            } else if v.listas[v.en].len() >= v.max {
                self.aviso(format!("En la lista entran {} objetos.", v.max));
            }
        }

        // La lista.
        let (lx, lw) = (x + gw + 16.0, w - gw - 16.0);
        if v.listas.len() > 1 {
            let bw = (lw - 8.0) / 3.0;
            for n in 0..v.listas.len() {
                let c = r(lx + n as f32 * (bw + 4.0), y0, bw, 22.0);
                if self.cp_boton(c, &format!("Lista {}", n + 1), true) {
                    (v.en, v.scroll_lista) = (n, 0);
                }
                if v.en == n {
                    self.ui.borde(r(c.x - 1.0, c.y - 1.0, c.w + 2.0, c.h + 2.0), O_TITULO);
                }
            }
        } else {
            self.texto_madera("Lo que querés tener siempre", r(lx, y0, lw - 50.0, 22.0), 12.0, O_TITULO, Alin::Izq);
            self.texto_madera(&format!("{} de {}", v.listas[v.en].len(), v.max), r(lx + lw - 60.0, y0, 60.0, 22.0), 11.0, O_APAGADO, Alin::Der);
        }
        let caja = r(lx, y0 + 28.0, lw, VISIBLES as f32 * FILA + 2.0);
        self.ui.rect(caja, Color::new(0.0, 0.0, 0.0, 0.35));
        self.ui.borde(caja, O_DORADO_OSC);
        let total = self.cp_lista(&mut v, d, caja);

        if self.cp_boton(r(lx, caja.y + caja.h + 6.0, lw, 22.0), "Agregar lo que llevo encima", v.listas[v.en].len() < v.max) {
            for it in self.inv.iter().chain(&self.equipo) {
                if !it.vacio() && v.precio(it.obj).is_some() {
                    let cant = self.cp_tengo(it.obj);
                    v.agregar(it.obj, cant);
                }
            }
        }

        // Abajo: cuánto sale y el botón.
        let y = y0 + 28.0 + gh + 10.0;
        let (oro, banco) = (self.user.oro as i64, v.banco);
        let alcanza = total <= oro + banco;
        let t = if v.listas[v.en].is_empty() {
            "Tocá lo que quieras tener siempre y poné cuántos.".to_string()
        } else if total == 0 {
            "No te falta nada.".into()
        } else {
            format!("Lo que falta cuesta {} de oro", miles(total))
        };
        self.ui.texto_caja(&t, r(x, y, w - 150.0, 17.0), Alin::Izq, 13.0, if alcanza { O_TITULO } else { ROJO }, true, Trazo::Sombra);
        self.texto_madera(&format!("Llevás {} y tenés {} en el banco", miles(oro), miles(banco)), r(x, y + 18.0, w - 150.0, 14.0), 11.0, O_APAGADO, Alin::Izq);
        if self.cp_boton(r(x + w - 140.0, y + 1.0, 140.0, 30.0), "Comprar todo", total > 0) {
            if let Some(c) = v.guardar(v.en) {
                self.comando_extra(c);
            }
            self.comando_extra(format!("COMPRAS COMPRAR {}", v.en + 1));
        }
        self.fin_oscuro();
        self.v.compras = Some(v);
        if cerrar {
            self.cerrar_compras();
        }
    }

    /// Los renglones de la lista. Devuelve lo que cuesta lo que falta.
    fn cp_lista(&mut self, v: &mut VCompras, d: Option<&DatosJuego>, caja: R) -> i64 {
        let n = v.listas[v.en].len();
        let max = n.saturating_sub(VISIBLES);
        if caja.contiene(self.ui.mouse) && self.ui.rueda != 0.0 {
            v.scroll_lista = if self.ui.rueda > 0.0 { v.scroll_lista.min(max).saturating_sub(1) } else { v.scroll_lista.saturating_add(1) };
        }
        v.scroll_lista = v.scroll_lista.min(max);
        let (mut total, mut borrar) = (0, None);
        for i in 0..n {
            let mut l = v.listas[v.en][i].clone();
            let precio = v.precio(l.obj);
            let cuantos = falta(&l.cant, self.cp_tengo(l.obj));
            total += precio.filter(|_| cuantos > 0).map_or(0, |p| costo(p, cuantos));
            let Some(k) = i.checked_sub(v.scroll_lista).filter(|k| *k < VISIBLES) else { continue };
            let f = r(caja.x + 3.0, caja.y + 1.0 + k as f32 * FILA, caja.w - 6.0, FILA);
            let it = self.cp_item(d, l.obj, precio.unwrap_or(0.0));
            self.grh_ui(it.grh as i32, f.x + 1.0, f.y + 2.0, 22.0, 22.0, WHITE);
            let zona = r(f.x, f.y, f.w - 78.0, f.h);
            let c = if precio.is_none() { O_APAGADO } else if cuantos > 0 { O_TEXTO } else { Color::new(0.55, 0.80, 0.50, 1.0) };
            self.texto_madera(&it.nombre, r(f.x + 27.0, f.y, zona.w - 29.0, f.h), 12.0, c, Alin::Izq);
            if zona.contiene(self.ui.mouse) {
                self.ayuda_item(&it, Lugar::Tienda);
                let extra = match precio {
                    None => "En esta ciudad no se vende.".to_string(),
                    Some(_) if cuantos == 0 => "Ya tenés los que querés.".into(),
                    Some(p) => format!("Te faltan {}: {} de oro.", miles(cuantos), miles(costo(p, cuantos))),
                };
                if let Some(a) = self.ui.ayuda.as_mut() {
                    *a = format!("{a}\n{extra}");
                }
            }
            self.ui.campo(&format!("compras.{}", l.obj), r(f.x + f.w - 74.0, f.y + 3.0, 48.0, 20.0), &mut l.cant, OpcCampo { clave: false, max: 5, solo_numeros: true });
            let q = r(f.x + f.w - 22.0, f.y + 3.0, 20.0, 20.0);
            if self.cp_boton(q, "×", true) {
                borrar = Some(i);
            }
            self.ui.ayuda_si(q, "Sacarlo de la lista");
            if l != v.listas[v.en][i] {
                v.listas[v.en][i] = l;
                v.cambiadas[v.en] = true;
            }
        }
        if let Some(i) = borrar {
            v.listas[v.en].remove(i);
            v.cambiadas[v.en] = true;
        }
        total
    }
}

/// `compras [vacia|listas]` de la demostración: lo que se vende en una ciudad y una lista armada.
pub fn demo(app: &mut App, arg: &str) {
    let datos = app.datos_juego();
    let precio = |o: i16| datos.as_deref().and_then(|d| d.objeto(o as i32)).map_or(10.0, |o| o.valor as f32);
    let cosas: Vec<i16> = (1..=700).filter(|&o| datos.as_deref().and_then(|d| d.objeto(o as i32)).is_some_and(|o| o.valor > 0 && matches!(o.tipo, 1 | 2 | 3 | 11 | 13 | 16 | 17 | 32))).take(140).collect();
    let lista: Vec<(i16, i16)> = cosas.iter().step_by(13).take(11).map(|&o| (o, 1 + (o % 3) * 100)).chain([(1000, 1)]).collect();
    let listas = match arg {
        "vacia" => vec![vec![]],
        "listas" => vec![lista, vec![], vec![]],
        _ => vec![lista],
    };
    let max = if listas.len() > 1 { 30 } else { 12 };
    app.recibir_compras(true, max, 2_345_000, cosas.iter().map(|&o| (o, precio(o))).collect(), listas);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arma_el_comando_y_cuenta_lo_que_falta() {
        let mut v = VCompras { listas: vec![vec![], vec![]], cambiadas: vec![false; 2], max: 2, ..Default::default() };
        assert_eq!(v.guardar(0), None);
        assert!(v.agregar(38, 200) && !v.agregar(38, 5) && v.agregar(1, 1) && !v.agregar(2, 1));
        assert_eq!(v.guardar(0).as_deref(), Some("COMPRAS LISTA 1 38-200 1-1"));
        assert_eq!(v.guardar(0), None);
        // Vacío o en cero no se manda.
        v.listas[0][0].cant.clear();
        v.cambiadas[0] = true;
        assert_eq!(v.guardar(0).as_deref(), Some("COMPRAS LISTA 1 1-1"));
        v.listas[0].clear();
        v.cambiadas[0] = true;
        assert_eq!(v.guardar(0).as_deref(), Some("COMPRAS LISTA 1"));
        assert_eq!((falta("200", 50), falta("200", 300), falta("", 0)), (150, 0, 0));
    }
}

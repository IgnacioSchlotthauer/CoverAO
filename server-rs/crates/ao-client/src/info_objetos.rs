//! Descripción de los objetos al pasar el mouse por el inventario, la bóveda o un comercio.
//!
//! Como el tooltip del inventario de Argentum Online 2.0 (`frmMain`: "Nombre (cantidad)" y el
//! golpe/defensa mínimo-máximo o el texto del objeto, sacado de su índice local de objetos), pero
//! con lo que trae `Init/coverao-datos.json` ([`crate::datos_juego`]): tipo, golpe o defensa,
//! nivel, clases que no lo pueden usar, valor, qué hace y la descripción. Si el archivo no está
//! (cliente sin parchear) se muestra lo que manda el servidor en `ChangeInventorySlot`
//! (nombre, cantidad, golpe, defensa, precio).

use crate::app::Item;
use crate::datos_juego::{miles, DatosJuego, ObjInfo};

/// Dónde está el objeto (cambia qué precio se muestra).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lugar {
    Inventario,
    Boveda,
    /// En la lista del comerciante: el precio es el que cobra.
    Tienda,
    /// En la lista del herrero o del carpintero: en vez del valor, lo que hace falta.
    Construir,
}

/// `ObjType` de armas y defensas (los que muestran golpe o defensa en vez del texto).
const OT_ARMA: i32 = 2;
const OT_ARMADURA: i32 = 3;
const OT_CASCO: i32 = 17;
const OT_ESCUDO: i32 = 16;
const OT_MUNICION: i32 = 32;

/// Nombre del tipo de objeto cuando el archivo de datos no lo trae.
fn nombre_tipo(t: i32) -> &'static str {
    match t {
        1 => "Comida",
        2 => "Arma",
        3 => "Armadura",
        4 => "Árbol",
        5 => "Dinero",
        6 => "Puerta",
        7 => "Contenedor",
        8 => "Cartel",
        9 => "Llave",
        10 => "Foro",
        11 => "Poción",
        12 => "Libro",
        13 => "Bebida",
        14 => "Leña",
        15 => "Fogata",
        16 => "Escudo",
        17 => "Casco",
        18 => "Herramienta",
        19 => "Teletransporte",
        21 => "Yacimiento",
        22 => "Mineral",
        23 => "Pergamino",
        25 => "Instrumento",
        26 => "Yunque",
        27 => "Fragua",
        31 => "Barco",
        32 => "Flechas",
        33 => "Botella vacía",
        34 => "Botella llena",
        35 => "Mancha",
        36 => "Mapa",
        _ => "Objeto",
    }
}

/// Líneas del tooltip: la primera es el título ("Nombre (cantidad)").
pub fn lineas(it: &Item, info: Option<&ObjInfo>, lugar: Lugar) -> Vec<String> {
    let mut l = Vec::new();
    let nombre = info.map(|o| o.nombre.as_str()).filter(|n| !n.is_empty()).unwrap_or(&it.nombre);
    let nombre = if it.nombre.is_empty() { nombre } else { it.nombre.as_str() };
    l.push(if lugar == Lugar::Construir {
        nombre.to_string()
    } else if it.cantidad > 1 || lugar != Lugar::Tienda { format!("{nombre} ({})", miles(it.cantidad as i64)) } else { nombre.to_string() });
    let tipo = info.map(|o| o.tipo).unwrap_or(it.tipo as i32);
    let tipo_nombre = info.map(|o| o.tipo_nombre.clone()).filter(|t| !t.is_empty()).unwrap_or_else(|| nombre_tipo(tipo).to_string());
    l.push(format!("Tipo: {tipo_nombre}"));
    // Golpe / defensa (del archivo si está; si no, lo que manda el servidor).
    let (min_hit, max_hit) = info.map(|o| (o.min_hit, o.max_hit)).filter(|h| h.1 > 0).unwrap_or((it.min_hit as i32, it.max_hit as i32));
    if max_hit > 0 && matches!(tipo, OT_ARMA | OT_MUNICION) || (max_hit > 0 && info.is_none()) {
        l.push(format!("Golpe: {min_hit}/{max_hit}"));
    }
    let (min_def, max_def) = info.map(|o| (o.min_def, o.max_def)).filter(|d| d.1 > 0).unwrap_or((it.def as i32, it.def as i32));
    if max_def > 0 && (matches!(tipo, OT_ARMADURA | OT_CASCO | OT_ESCUDO) || info.is_none()) {
        l.push(if min_def == max_def { format!("Defensa: {max_def}") } else { format!("Defensa: {min_def}/{max_def}") });
    }
    if let Some(o) = info {
        let efecto = o.efecto.trim();
        let repetido = efecto.is_empty()
            || efecto == format!("Golpe {min_hit}-{max_hit}")
            || efecto == format!("Defensa {min_def}-{max_def}")
            || efecto == format!("Defensa {max_def}");
        if !repetido {
            l.push(format!("Efecto: {efecto}"));
        }
        if o.nivel > 0 {
            l.push(format!("Nivel mínimo: {}", o.nivel));
        }
        if !o.clases_prohibidas.is_empty() {
            l.push(format!("No lo pueden usar: {}", o.clases_prohibidas.join(", ")));
        }
        if o.newbie {
            l.push("Objeto de newbie".to_string());
        }
    }
    match lugar {
        Lugar::Tienda if it.precio > 0.0 => l.push(format!("Precio: {} monedas", miles(it.precio.round() as i64))),
        Lugar::Construir => {}
        _ => {
            if let Some(v) = info.map(|o| o.valor).filter(|v| *v > 0) {
                l.push(format!("Valor: {} monedas", miles(v)));
            } else if it.precio > 0.0 {
                l.push(format!("Valor: {} monedas", miles(it.precio.round() as i64)));
            }
        }
    }
    if !it.puede_usar && lugar == Lugar::Inventario {
        l.push("No lo podés usar.".to_string());
    }
    if let Some(d) = info.map(|o| o.descripcion.trim()).filter(|d| !d.is_empty()) {
        l.push(String::new());
        l.push(d.to_string());
    }
    l
}

/// Busca el objeto en los datos (por número; si el servidor no lo mandó, por nombre).
pub fn buscar<'a>(datos: Option<&'a DatosJuego>, it: &Item) -> Option<&'a ObjInfo> {
    let d = datos?;
    if it.obj > 0 {
        if let Some(o) = d.objeto(it.obj as i32) {
            return Some(o);
        }
    }
    if it.nombre.is_empty() {
        return None;
    }
    d.objetos.values().find(|o| o.nombre.eq_ignore_ascii_case(&it.nombre))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn espada() -> Item {
        Item { obj: 2, nombre: "Espada Larga".into(), cantidad: 1, tipo: 2, min_hit: 4, max_hit: 8, puede_usar: true, ..Default::default() }
    }

    #[test]
    fn sin_datos_muestra_lo_del_servidor() {
        let l = lineas(&espada(), None, Lugar::Inventario);
        assert_eq!(l[0], "Espada Larga (1)");
        assert!(l.contains(&"Tipo: Arma".to_string()));
        assert!(l.contains(&"Golpe: 4/8".to_string()));
        let mut casco = Item { nombre: "Casco".into(), cantidad: 1, tipo: 17, def: 3, puede_usar: false, ..Default::default() };
        casco.precio = 120.0;
        let l = lineas(&casco, None, Lugar::Inventario);
        assert!(l.contains(&"Defensa: 3".to_string()), "{l:?}");
        assert!(l.contains(&"Valor: 120 monedas".to_string()));
        assert!(l.contains(&"No lo podés usar.".to_string()));
    }

    #[test]
    fn con_datos() {
        let d = DatosJuego::desde_json(
            r#"{"objetos":{"2":{"nombre":"Espada Larga","tipo":2,"tipo_nombre":"Arma","valor":350,"min_hit":4,"max_hit":8,
            "nivel":5,"clases_prohibidas":["Mago","Druida"],"efecto":"Golpe 4-8","descripcion":"Una espada."},
            "38":{"nombre":"Poción Roja","tipo":11,"tipo_nombre":"Poción","valor":20,"efecto":"Cura 30 de vida"}}}"#,
        )
        .unwrap();
        let it = espada();
        let l = lineas(&it, buscar(Some(&d), &it), Lugar::Inventario);
        assert_eq!(
            l,
            vec!["Espada Larga (1)", "Tipo: Arma", "Golpe: 4/8", "Nivel mínimo: 5", "No lo pueden usar: Mago, Druida", "Valor: 350 monedas", "", "Una espada."]
        );
        // Sin número de objeto se busca por nombre; en la tienda va el precio del comerciante.
        let pocion = Item { nombre: "Poción Roja".into(), cantidad: 1, tipo: 11, precio: 25.0, ..Default::default() };
        let l = lineas(&pocion, buscar(Some(&d), &pocion), Lugar::Tienda);
        assert_eq!(l, vec!["Poción Roja", "Tipo: Poción", "Efecto: Cura 30 de vida", "Precio: 25 monedas"]);
        // En la lista del herrero: sin cantidad ni precio.
        let l = lineas(&it, buscar(Some(&d), &it), Lugar::Construir);
        assert_eq!(l, vec!["Espada Larga", "Tipo: Arma", "Golpe: 4/8", "Nivel mínimo: 5", "No lo pueden usar: Mago, Druida", "", "Una espada."]);
    }
}

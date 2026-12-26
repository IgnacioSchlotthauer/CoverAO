//! C-227: la guía dentro del battle. El mismo `/GUIA` y el mismo botón que en el mundo
//! ([`crate::guia_clase`]), pero con lo del battle: cómo se juega, cómo se ganan las monedas y qué
//! le venden los intendentes a cada clase.
//!
//! Los datos vienen en `Init/coverao-guia.json`, en la sección `batalla`, que arma
//! `server-rs/tools/battle_datos.py` con los números de `Battle.dat`. Con un archivo de antes, sin
//! esa sección, se avisa que llega con la próxima actualización.

use std::collections::HashMap;

use macroquad::prelude::*;
use serde::Deserialize;

use crate::app::{nombre_clase, App, Vid};
use crate::datos_juego::miles;
use crate::guia_clase::{nombre_ranura, raza_baja, stats, GuiaDatos, ObjGuia, VGuia};
use crate::oscuro::{O_APAGADO, O_DORADO, O_DORADO_OSC, O_TEXTO, O_TITULO};
use crate::ui::{r, Alin, Trazo, R};

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct GuiaBattle {
    pub paginas: Vec<Pagina>,
    pub clases: Vec<ClaseBattle>,
    /// Lo que se vende: objeto -> monedas y quién.
    pub ventas: HashMap<i32, Venta>,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Pagina {
    pub titulo: String,
    pub secciones: Vec<Seccion>,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Seccion {
    pub titulo: String,
    /// Cada una, `[texto]` o `[qué, cuánto]`.
    pub lineas: Vec<Vec<String>>,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Venta {
    pub monedas: i64,
    pub npc: String,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct ClaseBattle {
    pub numero: u8,
    /// Con qué nace: ranura -> objeto (`Cuerpo (bajos)` es la ropa de Enano y Gnomo).
    pub kit: HashMap<String, i32>,
    /// Lo mejor de cada escalón (Sacro I a IV) que mejora lo del anterior.
    pub escalones: Vec<HashMap<String, i32>>,
}

const ESCALONES: [&str; 5] = ["De arranque", "Sacro I", "Sacro II", "Sacro III", "Sacro IV"];
const RANURAS: [&str; 4] = ["Cuerpo", "Cabeza", "Escudo", "Arma"];
/// Letra y alto de renglón de las páginas de texto.
const LETRA: f32 = 12.0;
const ALTO: f32 = 16.0;
/// Lugar para el "cuánto" a la derecha.
const VALOR: f32 = 170.0;
const VERDE: Color = Color::new(0.55, 0.95, 0.55, 1.0);

/// Un renglón de una página de texto.
#[derive(Debug, Clone, PartialEq)]
struct Renglon {
    texto: String,
    /// Sólo en el primero de cada línea.
    valor: String,
    titulo: bool,
    /// Primero de una línea con viñeta.
    punto: bool,
}

fn renglones(p: &Pagina, ancho: f32, envolver: impl Fn(&str, f32) -> Vec<String>) -> Vec<Renglon> {
    let mut v = Vec::new();
    for (i, s) in p.secciones.iter().enumerate() {
        if i > 0 {
            v.push(Renglon { texto: String::new(), valor: String::new(), titulo: false, punto: false });
        }
        v.push(Renglon { texto: s.titulo.clone(), valor: String::new(), titulo: true, punto: false });
        for l in &s.lineas {
            let (Some(t), valor) = (l.first(), l.get(1).cloned().unwrap_or_default()) else { continue };
            let w = ancho - if valor.is_empty() { 0.0 } else { VALOR };
            for (k, t) in envolver(t, w).into_iter().enumerate() {
                let valor = if k == 0 { valor.clone() } else { String::new() };
                v.push(Renglon { texto: t, valor, titulo: false, punto: k == 0 });
            }
        }
    }
    v
}

/// Lo de una fila de la tabla: `(ranura, objeto)`, en el orden de [`RANURAS`].
fn fila(c: &ClaseBattle, escalon: usize, bajos: bool) -> [Option<i32>; 4] {
    let vacia = HashMap::new();
    let m = if escalon == 0 { &c.kit } else { c.escalones.get(escalon - 1).unwrap_or(&vacia) };
    RANURAS.map(|s| m.get(if s == "Cuerpo" && bajos { "Cuerpo (bajos)" } else { s }).copied())
}

impl GuiaBattle {
    /// Cuánto sale todo lo de una fila.
    fn total(&self, f: &[Option<i32>]) -> i64 {
        f.iter().flatten().filter_map(|o| self.ventas.get(o)).map(|v| v.monedas).sum()
    }

    /// Las clases que tienen guía, por orden alfabético.
    fn orden(&self) -> Vec<u8> {
        let mut v: Vec<u8> = self.clases.iter().map(|c| c.numero).collect();
        v.sort_by_key(|n| nombre_clase(*n));
        v
    }
}

/// La de al lado en `orden`, dando la vuelta.
fn vecina(orden: &[u8], n: u8, d: isize) -> u8 {
    let i = orden.iter().position(|x| *x == n).unwrap_or(0) as isize;
    orden[(i + d).rem_euclid(orden.len() as isize) as usize]
}

impl App {
    /// El contenido de la ventana. Lo llama `v_guia` conectado al battle.
    pub(crate) fn guia_battle(&mut self, a: R, y0: f32, v: &mut VGuia) {
        let datos = self.datos_guia();
        let Some((g, b)) = datos.as_deref().and_then(|g| Some((g, g.batalla.as_ref()?))) else {
            self.guia_aviso(a, "La guía del Battle llega con la próxima actualización del cliente. Mientras tanto, escribí /AYUDA.");
            return;
        };
        let (x0, ancho) = (a.x + 22.0, a.w - 44.0);
        // Solapas: las de texto y la del equipo.
        let n = b.paginas.len() + 1;
        let sw = ((ancho - (n as f32 - 1.0) * 6.0) / n as f32).floor();
        for i in 0..n {
            let t = b.paginas.get(i).map_or("Equipo de mi clase", |p| p.titulo.as_str());
            if self.rk_solapa(r(x0 + i as f32 * (sw + 6.0), y0, sw, 24.0), t, v.pagina == i) {
                (v.pagina, v.scroll) = (i, 0);
            }
        }
        let dy = if self.flechas_para(Vid::Guia, "") {
            let (dx, dy) = self.flecha();
            if dx != 0 {
                (v.pagina, v.scroll) = ((v.pagina as i32 + dx).rem_euclid(n as i32) as usize, 0);
            }
            dy as i64
        } else {
            0
        };
        let y = y0 + 36.0;
        let c = r(x0, y, ancho, a.y + a.h - 30.0 - y);
        let pie = match b.paginas.get(v.pagina) {
            Some(p) => {
                self.gb_texto(p, c, dy, v);
                "←/→ o las solapas: cambiar de página · Esc: cerrar"
            }
            None => {
                self.gb_equipo(g, b, c, v);
                "Lo mejor de cada escalón. En verde, lo que tenés; en dorado, lo que ya te alcanza. Pasá el mouse para ver los números."
            }
        };
        let pie = self.ui.acortar(pie, ancho, 10.0);
        self.ui.texto_caja(&pie, r(x0, a.y + a.h - 24.0, ancho, 12.0), Alin::Centro, 10.0, O_APAGADO, false, Trazo::Sombra);
    }

    fn gb_texto(&mut self, p: &Pagina, c: R, dy: i64, v: &mut VGuia) {
        let rs = renglones(p, c.w - 36.0, |t, w| self.ui.envolver(t, w, LETRA));
        v.scroll = (v.scroll as i64 + dy).max(0) as usize;
        for (i, f) in self.gm_filas(c, rs.len(), ALTO, &mut v.scroll) {
            let l = &rs[i];
            let x = f.x + if l.titulo { 8.0 } else { 20.0 };
            if l.punto {
                self.ui.texto_caja("·", r(f.x + 10.0, f.y, 8.0, ALTO), Alin::Izq, LETRA, O_TITULO, true, Trazo::Sombra);
            }
            let (tam, col) = if l.titulo { (13.0, O_TITULO) } else { (LETRA, O_TEXTO) };
            self.ui.texto_caja(&l.texto, r(x, f.y, f.w - 28.0, ALTO), Alin::Izq, tam, col, l.titulo, Trazo::Sombra);
            if !l.valor.is_empty() {
                let caja = r(f.x + f.w - VALOR - 8.0, f.y, VALOR, ALTO);
                self.ui.texto_caja(&l.valor, caja, Alin::Der, LETRA, O_DORADO, true, Trazo::Sombra);
            }
        }
    }

    fn gb_equipo(&mut self, g: &GuiaDatos, b: &GuiaBattle, a: R, v: &mut VGuia) {
        let propia = self.user.mini.clase;
        let orden = b.orden();
        let n = if v.clase == 0 { propia } else { v.clase };
        let Some(c) = b.clases.iter().find(|c| c.numero == n) else {
            let t = if propia == 0 { "Esperando los datos de tu personaje..." } else { "Esta clase no pelea en el Battle." };
            self.guia_aviso(a, t);
            return;
        };
        let bajos = v.bajos.unwrap_or_else(|| raza_baja(self.user.mini.raza));
        // Encabezado.
        let titulo = if n == propia { nombre_clase(n).to_string() } else { format!("{} (tu clase: {})", nombre_clase(n), nombre_clase(propia)) };
        let mut elegir = |x: u8| v.clase = if x == propia { 0 } else { x };
        if self.ui.boton_oscuro(r(a.x, a.y, 22.0, 20.0), "<", true) {
            elegir(vecina(&orden, n, -1));
        }
        let wt = self.ui.ancho_texto_ex(&titulo, 15.0, true).min(330.0);
        self.ui.texto_caja(&titulo, r(a.x + 28.0, a.y + 1.0, 330.0, 18.0), Alin::Izq, 15.0, O_TITULO, true, Trazo::Sombra);
        if self.ui.boton_oscuro(r(a.x + 34.0 + wt, a.y, 22.0, 20.0), ">", true) {
            elegir(vecina(&orden, n, 1));
        }
        self.ui.ayuda_si(r(a.x, a.y, 62.0 + wt, 20.0), "< / >: mirar otra clase");
        let monedas = format!("Tenés {} monedas", miles(self.battle.barra.monedas as i64));
        self.ui.texto_caja(&monedas, r(a.x + a.w - 330.0, a.y + 2.0, 220.0, 16.0), Alin::Der, 12.0, O_DORADO, true, Trazo::Sombra);
        let mut casilla = bajos;
        if self.ui.casilla(a.x + a.w - 84.0, a.y + 3.0, "Bajos", &mut casilla) {
            v.bajos = Some(casilla);
        }
        self.ui.ayuda_si(r(a.x + a.w - 84.0, a.y, 84.0, 20.0), "Ropa (Bajos) de Enano y Gnomo");

        // La tabla: un escalón por fila, una ranura por columna.
        let (y, rotulo, sep) = (a.y + 30.0, 78.0, 6.0);
        let w = ((a.w - rotulo - sep * 3.0) / 4.0).floor();
        let x_de = |k: usize| a.x + rotulo + k as f32 * (w + sep);
        for (k, s) in RANURAS.iter().enumerate() {
            self.ui.texto_caja(s, r(x_de(k), y, w, 14.0), Alin::Centro, 12.0, O_TITULO, true, Trazo::Sombra);
        }
        let y = y + 18.0;
        let h = ((a.y + a.h - y) / ESCALONES.len() as f32).floor();
        for (e, nombre) in ESCALONES.iter().enumerate() {
            let fy = y + e as f32 * h;
            let f = fila(c, e, bajos);
            let total = b.total(&f);
            self.ui.texto_caja(nombre, r(a.x, fy + 14.0, rotulo - 6.0, 16.0), Alin::Izq, 13.0, O_TITULO, true, Trazo::Sombra);
            let sub = match (e, total) {
                (0, _) => "con esto nacés".to_string(),
                (_, 0) => "nada para vos".to_string(),
                _ => format!("todo: {}", miles(total)),
            };
            self.ui.texto_caja(&sub, r(a.x, fy + 32.0, rotulo - 4.0, 12.0), Alin::Izq, 10.0, O_APAGADO, false, Trazo::Plano);
            for (k, o) in f.iter().enumerate() {
                self.gb_celda(g, b, *o, RANURAS[k], r(x_de(k), fy, w, h - 5.0));
            }
        }
    }

    fn gb_celda(&mut self, g: &GuiaDatos, b: &GuiaBattle, obj: Option<i32>, ranura: &str, a: R) {
        self.ui.rect(a, Color::new(0.0, 0.0, 0.0, 0.40));
        let Some((o, x)) = obj.and_then(|o| Some((o, g.objetos.get(&o)?))) else {
            self.ui.borde(a, Color::new(O_DORADO_OSC.r, O_DORADO_OSC.g, O_DORADO_OSC.b, 0.35));
            self.ui.texto_caja("—", a, Alin::Centro, 12.0, O_APAGADO, false, Trazo::Plano);
            return;
        };
        let mio = |it: &&crate::app::Item| it.obj as i32 == o;
        let (equipado, tengo) = {
            let mut v = self.inv.iter().chain(self.equipo.iter()).filter(mio).peekable();
            (self.inv.iter().chain(self.equipo.iter()).filter(mio).any(|it| it.equipado), v.peek().is_some())
        };
        self.ui.borde(a, if tengo { VERDE } else { O_DORADO_OSC });
        self.grh_ui(x.grh, a.x + 4.0, a.y + (a.h - 32.0) / 2.0, 32.0, 32.0, WHITE);
        let (tx, tw) = (a.x + 40.0, a.w - 43.0);
        let mut nombre = self.ui.envolver(sin_bajos(&x.nombre), tw, 11.0);
        if nombre.len() > 3 {
            nombre.truncate(3);
            nombre[2] = self.ui.acortar(&format!("{}...", nombre[2]), tw, 11.0);
        }
        let venta = b.ventas.get(&o);
        let (abajo, col) = match venta {
            _ if equipado => ("puesto".to_string(), VERDE),
            _ if tengo => ("lo tenés".to_string(), VERDE),
            Some(v) => (miles(v.monedas), if v.monedas <= self.battle.barra.monedas as i64 { O_DORADO } else { O_APAGADO }),
            None => (String::new(), O_APAGADO),
        };
        let alto = nombre.len() as f32 * 13.0 + if abajo.is_empty() { 0.0 } else { 14.0 };
        let mut y = a.y + ((a.h - alto) / 2.0).max(1.0);
        for l in &nombre {
            self.ui.texto_caja(l, r(tx, y, tw, 13.0), Alin::Izq, 11.0, O_TEXTO, false, Trazo::Sombra);
            y += 13.0;
        }
        self.ui.texto_caja(&abajo, r(tx, y, tw, 14.0), Alin::Izq, 11.0, col, true, Trazo::Sombra);
        if a.contiene(self.ui.mouse) {
            self.ui.ayuda = Some(ayuda(x, ranura, venta));
        }
    }
}

/// "Túnica del Archimago (Bajos)" sin el "(Bajos)": ya lo dice la casilla.
fn sin_bajos(n: &str) -> &str {
    n.trim_end_matches("(Bajos)").trim_end()
}

fn ayuda(o: &ObjGuia, ranura: &str, v: Option<&Venta>) -> String {
    let st = stats(o);
    let mut t = o.nombre.clone();
    t += &format!("\n{}{}{st}", nombre_ranura(ranura), if st.is_empty() { "" } else { " · " });
    t += &match v {
        Some(v) => format!("\n{} monedas · {}", miles(v.monedas), v.npc),
        None => "\nCon esto nace el personaje".into(),
    };
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    fn guia() -> GuiaBattle {
        serde_json::from_str(
            r#"{"paginas":[{"titulo":"Monedas","secciones":[
                {"titulo":"Cuánto","lineas":[["Matar, a alguien","10"],["Sin valor"],[]]},
                {"titulo":"Otra","lineas":[["x"]]}]}],
              "clases":[
                {"numero":2,"kit":{"Cuerpo":1,"Cuerpo (bajos)":2},"escalones":[{"Cuerpo":3,"Arma":4}]},
                {"numero":1,"kit":{}}],
              "ventas":{"3":{"monedas":500,"npc":"Intendente de Ropas"},"4":{"monedas":250,"npc":"Intendente de Armas"}}}"#,
        )
        .unwrap()
    }

    #[test]
    fn renglones_con_valor() {
        let g = guia();
        let v = renglones(&g.paginas[0], 300.0, |t, _| t.split(", ").map(str::to_string).collect());
        let t: Vec<(&str, &str, bool, bool)> = v.iter().map(|l| (l.texto.as_str(), l.valor.as_str(), l.titulo, l.punto)).collect();
        assert_eq!(
            t,
            [
                ("Cuánto", "", true, false),
                ("Matar", "10", false, true),
                ("a alguien", "", false, false),
                ("Sin valor", "", false, true),
                ("", "", false, false),
                ("Otra", "", true, false),
                ("x", "", false, true)
            ]
        );
    }

    #[test]
    fn filas_de_la_tabla() {
        let g = guia();
        let c = &g.clases[0];
        assert_eq!(fila(c, 0, false), [Some(1), None, None, None]);
        assert_eq!(fila(c, 0, true), [Some(2), None, None, None]);
        assert_eq!(fila(c, 1, false), [Some(3), None, None, Some(4)]);
        assert_eq!((g.total(&fila(c, 1, false)), g.total(&fila(c, 0, false))), (750, 0));
        assert_eq!(fila(c, 4, false), [None; 4], "un escalón que no vino");
        // Clérigo y Mago, por orden alfabético y dando la vuelta.
        let o = g.orden();
        assert_eq!(o, [1, 2]);
        assert_eq!((vecina(&o, 2, 1), vecina(&o, 1, -1), vecina(&o, 1, 1)), (1, 2, 2));
        assert_eq!(sin_bajos("Túnica Dorada (Bajos)"), "Túnica Dorada");
    }
}

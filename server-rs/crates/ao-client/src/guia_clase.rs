//! C-199: "Guía de mi clase". Pedido del dueño: ver dentro del juego la progresión de la clase
//! del personaje (lo mismo que `docs-migracion/GUIA-PROGRESION.pdf`): para su nivel y los que
//! siguen, qué equipo comprar o fabricar y qué hechizos comprar, dónde y a qué precio.
//!
//! Los datos no se escriben acá: los arma `server-rs/tools/guia_datos.py --json` (la misma
//! lógica que el PDF, con `datos-editados/` encima de `Servidor/`) y el pipeline los mete en el
//! parche del cliente como `Init/coverao-guia.json`. Si se agregan hechizos u objetos a los
//! datos, la guía cambia sola con el próximo parche.
//!
//! La ventana (panel oscuro, las dos interfaces): la clase y el nivel del personaje, lo mejor
//! para su nivel (marcando lo que tiene equipado) y una lista por nivel con lo nuevo de cada uno
//! (íconos, nombre, niveles en que conviene usarlo, precio y dónde; los hechizos marcan los que
//! ya sabe) y los hitos ("Primer equipo Sacro I", "Nuevo hechizo de caza: ..."). Se mueve con
//! ↑/↓, RePág/AvPág, la ruedita; Inicio vuelve al nivel del personaje; Escape la cierra. Para
//! Enano y Gnomo muestra la ropa "(Bajos)"; la casilla "Bajos" deja ver la otra.

use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;

use macroquad::prelude::*;
use serde::Deserialize;

use crate::app::{nombre_clase, nombre_raza, App, Vid};
use crate::datos_juego::miles;
use crate::oscuro::{O_APAGADO, O_DORADO, O_DORADO_OSC, O_TEXTO, O_TITULO};
use crate::ui::{r, Alin, Trazo, R};

/// Ruta del archivo dentro de la carpeta del cliente.
pub const ARCHIVO: &str = "Init/coverao-guia.json";

/// De dónde sale un objeto.
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Fuente {
    /// `tienda`, `oficio`, `faccion` o `mision`.
    pub tipo: String,
    /// "Herrero de Armaduras", "Sastrería (skill 90)", "Misión «...»"...
    pub texto: String,
    pub ciudades: Vec<String>,
    /// Materiales de un oficio.
    pub detalle: String,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct ObjGuia {
    pub nombre: String,
    pub grh: i32,
    pub nivel: i32,
    /// `Cuerpo`, `Cabeza`, `Escudo`, `Arma`, `Nudillos`, `Flechas` o vacío (pergaminos).
    pub ranura: String,
    /// `Tienda`, `Fabricado`, `Sacro I`..`Sacro IV`, `Facción`, `Misión`.
    pub tramo: String,
    /// 0 si no se compra (fabricado, misión).
    pub precio: i64,
    pub donde: Vec<Fuente>,
    pub golpe: Option<[i32; 2]>,
    pub defensa: Option<[i32; 2]>,
    pub dano_magico: i32,
    pub rm: i32,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct HechizoGuia {
    pub nombre: String,
    pub efecto: String,
    pub mana: i32,
    pub skill: i32,
    pub ataque: bool,
    #[serde(flatten)]
    pub gasto: Gasto,
}

/// D-627: lo que gasta una habilidad (todo 0 en un hechizo o si el archivo es viejo).
#[derive(Debug, Clone, Copy, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Gasto {
    /// En % de la vida y de la energía máximas.
    pub vida_pct: i32,
    pub energia_pct: i32,
    /// Cuánto hay que esperar para volver a usarla.
    pub espera_ms: i32,
}

impl Gasto {
    fn es_habilidad(&self) -> bool {
        *self != Gasto::default()
    }

    /// `10 % de vida`.
    fn texto(&self) -> String {
        let v = [(self.vida_pct, "vida"), (self.energia_pct, "energía")];
        v.iter().filter(|x| x.0 > 0).map(|(p, que)| format!("{p} % de {que}")).collect::<Vec<_>>().join(" y ")
    }
}

/// Un hechizo nuevo y el pergamino que lo enseña.
#[derive(Debug, Clone, Copy, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct HechizoNivel {
    pub hechizo: i32,
    pub obj: i32,
    /// Lo que gasta esta clase, si no es lo del hechizo (D-615).
    pub mana: i32,
    #[serde(flatten)]
    pub gasto: Gasto,
}

impl HechizoNivel {
    /// Lo que gasta si es una habilidad. Puede venir en el nivel o en la lista de hechizos.
    fn habilidad(&self, g: &GuiaDatos) -> Option<Gasto> {
        let general = g.hechizos.get(&self.hechizo).map(|h| h.gasto).unwrap_or_default();
        [self.gasto, general].into_iter().find(Gasto::es_habilidad)
    }

    /// `maná 450` o, en una habilidad, `10 % de vida`.
    fn cuesta(&self, g: &GuiaDatos) -> String {
        match self.habilidad(g) {
            Some(a) => a.texto(),
            None if self.mana > 0 => format!("maná {}", self.mana),
            None => format!("maná {}", g.hechizos.get(&self.hechizo).map_or(0, |h| h.mana)),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct NivelGuia {
    pub nivel: i32,
    pub vida: i32,
    pub mana: i32,
    /// Tope de skills a ese nivel.
    pub skill: i32,
    /// Lo mejor que se consigue para cada ranura a ese nivel.
    pub equipo: HashMap<String, i32>,
    /// Ranuras que cambian en este nivel.
    pub nuevos: Vec<String>,
    /// Alternativa fabricada (Sacro) que le gana a lo de tienda, desde el 30.
    pub fabricado: HashMap<String, i32>,
    /// Ranuras cuya alternativa fabricada cambia (o aparece) en este nivel.
    pub fabricados_nuevos: Vec<String>,
    pub hechizos: Vec<HechizoNivel>,
    pub hitos: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct ClaseGuia {
    pub numero: u8,
    pub nombre: String,
    pub vida_por_nivel: f32,
    pub mana_por_nivel: i32,
    /// Con qué pelea ("báculos", "dagas (apuñalar)"...).
    pub arma: String,
    pub nudillos: bool,
    /// En orden; `Cuerpo (bajos)` es la ropa de Enano y Gnomo.
    pub ranuras: Vec<String>,
    pub familiares: Vec<String>,
    /// Del 1 al 50.
    pub niveles: Vec<NivelGuia>,
    /// Hechizos que la clase no llega a usar (maná o skill).
    pub hechizos_sin_nivel: Vec<HechizoNivel>,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct GuiaDatos {
    pub version: u32,
    pub ciudades_principales: Vec<String>,
    pub objetos: HashMap<i32, ObjGuia>,
    pub hechizos: HashMap<i32, HechizoGuia>,
    pub clases: Vec<ClaseGuia>,
    /// C-227: la del battle. Los archivos de antes no la traen.
    pub batalla: Option<crate::guia_battle::GuiaBattle>,
}

impl GuiaDatos {
    /// Lee `<dir>/Init/coverao-guia.json`; `None` si no está o no se entiende.
    pub fn cargar(dir: &Path) -> Option<Self> {
        let texto = std::fs::read_to_string(ao_recursos::buscar(dir, ARCHIVO)).ok()?;
        Self::desde_json(&texto)
    }

    pub fn desde_json(texto: &str) -> Option<Self> {
        serde_json::from_str(texto).ok()
    }

    pub fn clase(&self, n: u8) -> Option<&ClaseGuia> {
        self.clases.iter().find(|c| c.numero == n)
    }

    /// Dónde se consigue `o`, en una línea por fuente ("Sastre: Nix, Orac (también Fuerte
    /// Arandae)", "Sastrería (skill 90): 600 pieles de lobo").
    pub fn donde(&self, o: &ObjGuia) -> Vec<String> {
        o.donde
            .iter()
            .map(|f| {
                let ciudades = texto_ciudades(&f.ciudades, &self.ciudades_principales);
                match (ciudades.is_empty(), f.detalle.is_empty()) {
                    (false, _) => format!("{}: {ciudades}", f.texto),
                    (true, false) => format!("{}: {}", f.texto, f.detalle),
                    (true, true) => f.texto.clone(),
                }
            })
            .collect()
    }
}

/// Las ciudades de una fuente: "todas las ciudades" si están todas las principales; las que no
/// son principales (Fuerte Arandae) van como "también ...".
pub fn texto_ciudades(ciudades: &[String], principales: &[String]) -> String {
    let prin: Vec<&str> = ciudades
        .iter()
        .filter(|c| principales.contains(c))
        .map(|c| c.as_str())
        .collect();
    let otras: Vec<&str> = ciudades
        .iter()
        .filter(|c| !principales.contains(c))
        .map(|c| c.as_str())
        .collect();
    let faltan: Vec<&str> = principales
        .iter()
        .filter(|c| !ciudades.contains(c))
        .map(|c| c.as_str())
        .collect();
    let mut s = if !principales.is_empty() && faltan.is_empty() {
        "todas las ciudades".to_string()
    } else if faltan.len() <= 2 && prin.len() >= 6 {
        format!("todas menos {}", faltan.join(" y "))
    } else {
        prin.join(", ")
    };
    if !otras.is_empty() {
        if s.is_empty() {
            s = otras.join(", ");
        } else {
            s += &format!(" (también {})", otras.join(", "));
        }
    }
    s
}

/// ¿La raza usa la ropa "(Bajos)"? Gnomo (4) y Enano (5), como `check_raza_usa_ropa`.
pub fn raza_baja(raza: u8) -> bool {
    matches!(raza, 4 | 5)
}

/// Ranuras que se muestran: la ropa de altos o la de bajos, no las dos.
pub fn ranuras_visibles(c: &ClaseGuia, bajos: bool) -> Vec<&str> {
    c.ranuras
        .iter()
        .map(|s| s.as_str())
        .filter(|s| {
            if bajos {
                *s != "Cuerpo"
            } else {
                *s != "Cuerpo (bajos)"
            }
        })
        .collect()
}

/// "Cuerpo (bajos)" se ve como "Cuerpo".
pub fn nombre_ranura(s: &str) -> &str {
    if s.starts_with("Cuerpo") {
        "Cuerpo"
    } else {
        s
    }
}

/// Algo nuevo en un nivel.
#[derive(Debug, Clone, PartialEq)]
pub enum Entrada {
    /// Equipo para `ranura`, que conviene usar hasta `hasta` (`None`: hasta el 50).
    /// `fabricado`: la alternativa de un oficio (Sacro), no lo de tienda.
    Obj {
        ranura: String,
        obj: i32,
        hasta: Option<i32>,
        fabricado: bool,
    },
    /// Hechizo nuevo (con su pergamino).
    Hechizo(HechizoNivel),
}

/// Una fila de la lista: un nivel con lo nuevo y sus hitos.
#[derive(Debug, Clone, PartialEq)]
pub struct Fila {
    pub nivel: i32,
    pub hitos: Vec<String>,
    pub entradas: Vec<Entrada>,
}

/// Filas de la guía de `c`: los niveles en los que pasa algo y, siempre, el del personaje.
pub fn filas(c: &ClaseGuia, bajos: bool, nivel_actual: i32) -> Vec<Fila> {
    let visibles = ranuras_visibles(c, bajos);
    let mut out = Vec::new();
    for (k, n) in c.niveles.iter().enumerate() {
        let mut entradas = Vec::new();
        for s in &visibles {
            if !n.nuevos.iter().any(|x| x == s) {
                continue;
            }
            let Some(&obj) = n.equipo.get(*s) else {
                continue;
            };
            // Hasta el nivel anterior al próximo cambio de esa ranura.
            let hasta = c.niveles[k + 1..]
                .iter()
                .find(|m| m.nuevos.iter().any(|x| x == s))
                .map(|m| m.nivel - 1);
            entradas.push(Entrada::Obj {
                ranura: s.to_string(),
                obj,
                hasta,
                fabricado: false,
            });
        }
        // La alternativa fabricada va después de lo de tienda (pedido del dueño: hasta el 40 lo
        // principal es lo que se compra; el Sacro, al lado).
        for s in &visibles {
            if !n.fabricados_nuevos.iter().any(|x| x == s) {
                continue;
            }
            let Some(&obj) = n.fabricado.get(*s) else {
                continue;
            };
            let hasta = c.niveles[k + 1..]
                .iter()
                .find(|m| {
                    m.fabricado.get(*s) != Some(&obj) || m.fabricados_nuevos.iter().any(|x| x == s)
                })
                .map(|m| m.nivel - 1);
            entradas.push(Entrada::Obj {
                ranura: s.to_string(),
                obj,
                hasta,
                fabricado: true,
            });
        }
        entradas.extend(n.hechizos.iter().map(|h| Entrada::Hechizo(*h)));
        if !entradas.is_empty() || !n.hitos.is_empty() || n.nivel == nivel_actual {
            out.push(Fila {
                nivel: n.nivel,
                hitos: n.hitos.clone(),
                entradas,
            });
        }
    }
    out
}

/// Lo que conviene llevar aprendido a ese nivel: los dos últimos hechizos de ataque, los dos últimos de los otros y
/// todas las habilidades (D-627: se usan de a una, según el momento), con el nivel de cada uno.
fn hechizos_de_ahora(g: &GuiaDatos, c: &ClaseGuia, nivel: i32) -> Vec<(i32, HechizoNivel)> {
    let todos: Vec<_> = c.niveles.iter().filter(|n| n.nivel <= nivel).flat_map(|n| n.hechizos.iter().map(|h| (n.nivel, *h))).collect();
    let (habilidades, hechizos): (Vec<_>, Vec<_>) = todos.into_iter().partition(|(_, h)| h.habilidad(g).is_some());
    let ultimos = |ataque: bool| {
        let suyo = |h: &HechizoNivel| g.hechizos.get(&h.hechizo).is_some_and(|x| x.ataque == ataque);
        hechizos.iter().rev().filter(|(_, h)| suyo(h)).take(2).copied().collect::<Vec<_>>()
    };
    [ultimos(true), ultimos(false), habilidades].concat()
}

/// Fila del nivel `nivel` o, si no tiene, la última anterior.
pub fn fila_de_nivel(filas: &[Fila], nivel: i32) -> usize {
    filas.iter().rposition(|f| f.nivel <= nivel).unwrap_or(0)
}

/// Columnas de entradas por fila.
const COLUMNAS: usize = 2;
const ALTO_ENTRADA: f32 = 40.0;
const ALTO_HITO: f32 = 15.0;

/// Alto de una fila en la lista.
pub fn alto_fila(f: &Fila) -> f32 {
    let lineas = f.entradas.len().div_ceil(COLUMNAS).max(1);
    8.0 + f.hitos.len() as f32 * ALTO_HITO + lineas as f32 * ALTO_ENTRADA
}

/// Primera fila más abajo a la que se puede bajar para que las últimas llenen `alto`.
pub fn scroll_maximo(filas: &[Fila], alto: f32) -> usize {
    let mut usado = 0.0;
    for (i, f) in filas.iter().enumerate().rev() {
        usado += alto_fila(f);
        if usado > alto {
            return (i + 1).min(filas.len().saturating_sub(1));
        }
    }
    0
}

/// La ventana abierta.
#[derive(Debug, Clone, Default)]
pub struct VGuia {
    /// Clase que se mira (0 = la del personaje).
    pub clase: u8,
    /// Primera fila visible.
    pub scroll: usize,
    /// Ropa de bajos (`None`: según la raza).
    pub bajos: Option<bool>,
    /// Ya se bajó hasta el nivel del personaje.
    pub centrada: bool,
    /// La lista con todos los niveles (C-276). Sin esto, sólo lo de ahora y lo que sigue.
    pub completa: bool,
    /// Página de la guía del battle o sección de "Primeros pasos".
    pub pagina: usize,
    /// C-256: está en la solapa "Primeros pasos".
    pub pasos: bool,
    /// Se apretó algo que la cierra.
    pub cerrar: bool,
    pub partido: crate::primeros_pasos::Partido,
}

/// Golpe, defensa y lo demás de un objeto ("Def 34–37 · RM +15").
pub fn stats(o: &ObjGuia) -> String {
    let mut s = Vec::new();
    if let Some([a, b]) = o.golpe {
        s.push(format!("Golpe {a}–{b}"));
    }
    if o.dano_magico > 0 {
        s.push(format!("Daño mágico +{}", o.dano_magico));
    }
    if let Some([a, b]) = o.defensa {
        s.push(format!("Def {a}–{b}"));
    }
    if o.rm > 0 {
        s.push(format!("RM +{}", o.rm));
    }
    s.join(" · ")
}

/// Precio y dónde, en una línea corta.
fn precio_donde(g: &GuiaDatos, o: &ObjGuia) -> String {
    let donde = g.donde(o);
    let primero = donde
        .first()
        .cloned()
        .unwrap_or_else(|| "No se consigue".into());
    let mas = if donde.len() > 1 {
        format!(" (+{})", donde.len() - 1)
    } else {
        String::new()
    };
    if o.precio > 0 {
        format!("${} · {primero}{mas}", miles(o.precio))
    } else {
        format!("{primero}{mas}")
    }
}

/// Texto de la ayuda de una entrada.
fn ayuda_entrada(g: &GuiaDatos, e: &Entrada, nivel_fila: i32) -> String {
    let mut l = Vec::new();
    match e {
        Entrada::Obj {
            ranura,
            obj,
            hasta,
            fabricado,
        } => {
            let Some(o) = g.objetos.get(obj) else {
                return String::new();
            };
            l.push(format!("{} ({})", o.nombre, o.tramo));
            if *fabricado {
                l.push(
                    "Alternativa fabricada: la hace un artesano con el oficio (o se le compra)"
                        .into(),
                );
            }
            let st = stats(o);
            l.push(if st.is_empty() {
                nombre_ranura(ranura).to_string()
            } else {
                format!("{} · {st}", nombre_ranura(ranura))
            });
            let hasta = hasta
                .map(|h| format!("hasta el nivel {h}"))
                .unwrap_or_else(|| "hasta el final".into());
            l.push(format!(
                "Pide nivel {} · conviene desde el {nivel_fila}, {hasta}",
                o.nivel
            ));
            if o.precio > 0 {
                l.push(format!("Precio: ${} (menos con Comercio)", miles(o.precio)));
            }
            for d in g.donde(o) {
                l.push(format!("· {d}"));
            }
        }
        Entrada::Hechizo(e) => {
            let h = g.hechizos.get(&e.hechizo).cloned().unwrap_or_default();
            l.push(h.nombre.clone());
            let pide = match e.habilidad(g) {
                Some(a) if a.espera_ms > 0 => format!("se puede volver a usar a los {} s", a.espera_ms / 1000),
                Some(_) => "sin maná".into(),
                None => format!("Magia {}", h.skill),
            };
            l.push([h.efecto, e.cuesta(g), pide].join(" · "));
            if let Some(o) = g.objetos.get(&e.obj) {
                l.push(format!("Pergamino: {}", o.nombre));
                if o.precio > 0 {
                    l.push(format!("Precio: ${}", miles(o.precio)));
                }
                for d in g.donde(o) {
                    l.push(format!("· {d}"));
                }
            }
        }
    }
    l.join("\n")
}

impl App {
    /// Abre (o cierra, si ya estaba) la guía. Pide las estadísticas al servidor: la clase y la
    /// raza llegan con ellas (`MiniStats`).
    pub fn abrir_guia(&mut self) {
        if self.v.guia.take().is_some() {
            return;
        }
        if self.user.mini.clase == 0 {
            self.enviar(ao_protocol::ClientPacket::RequestEstadisticas);
        }
        let pasos = !self.battle.activo && self.user.nivel < crate::primeros_pasos::NIVEL_NOVATO;
        self.v.guia = Some(VGuia { pasos, ..Default::default() });
    }

    /// Los datos de la guía (en la carpeta de recursos o junto al ejecutable), leídos una vez.
    pub(crate) fn datos_guia(&mut self) -> Option<Rc<GuiaDatos>> {
        if self.v.guia_datos.is_none() {
            let d = GuiaDatos::cargar(&self.r.dir)
                .or_else(|| GuiaDatos::cargar(&crate::config::carpeta_exe()));
            match &d {
                Some(d) => crate::registro::info(&format!(
                    "guía de clases: {} clases, {} objetos",
                    d.clases.len(),
                    d.objetos.len()
                )),
                None => crate::registro::info(
                    "sin Init/coverao-guia.json: la guía de mi clase no tiene datos",
                ),
            }
            self.v.guia_datos = Some(d.map(Rc::new));
        }
        self.v.guia_datos.clone().flatten()
    }

    pub fn v_guia(&mut self) {
        let Some(mut v) = self.v.guia.take() else {
            return;
        };
        let battle = self.battle.activo;
        let corta = !battle && !v.pasos && !v.completa;
        let a = if corta { r(64.0, 62.0, 672.0, 476.0) } else { r(64.0, 34.0, 672.0, 540.0) };
        let (cerrar, y0) = self.ventana_oscura(a, if battle { "Guía del Battle" } else { "Guía" });
        let seguir = if battle {
            self.guia_battle(a, y0, &mut v);
            true
        } else {
            if let Some(i) = self.fila_solapas(r(a.x + 22.0, y0, 290.0, 22.0), 140.0, &["Mi clase", "Primeros pasos"], Some(v.pasos as usize)) {
                v.pasos = i == 1;
                (v.scroll, v.centrada) = (0, false);
            }
            if v.pasos {
                self.primeros_pasos(a, y0 + 34.0, &mut v);
                !v.cerrar
            } else {
                self.v_guia_cuerpo(a, y0 + 32.0, &mut v)
            }
        };
        self.fin_oscuro();
        if cerrar || self.ui.escape || !seguir {
            self.ui.escape = false;
            self.ui.foco = None;
            return;
        }
        self.v.guia = Some(v);
    }

    /// Mensaje centrado en el panel (sin datos, sin clase).
    pub(crate) fn guia_aviso(&mut self, a: R, texto: &str) {
        let mut y = a.y + a.h / 2.0 - 30.0;
        for l in self.ui.envolver(texto, a.w - 80.0, 13.0) {
            self.ui.texto_caja(
                &l,
                r(a.x + 40.0, y, a.w - 80.0, 16.0),
                Alin::Centro,
                13.0,
                O_TEXTO,
                false,
                Trazo::Sombra,
            );
            y += 18.0;
        }
    }

    /// Devuelve `false` si se cerró.
    fn v_guia_cuerpo(&mut self, a: R, y0: f32, v: &mut VGuia) -> bool {
        let Some(g) = self.datos_guia() else {
            self.guia_aviso(a, "Faltan los datos de la guía (Init/coverao-guia.json). Llegan con la próxima actualización del cliente.");
            return true;
        };
        let propia = self.user.mini.clase;
        let n_clase = if v.clase == 0 { propia } else { v.clase };
        let Some(c) = g.clase(n_clase) else {
            self.guia_aviso(a, "Esperando los datos de tu personaje...");
            return true;
        };
        // D-450: la guía llega hasta el 50 (del 51 al 60 no cambia nada: no hay equipo ni
        // hechizos nuevos); el título muestra el nivel real.
        let nivel_real = (self.user.nivel as i32).max(1);
        let nivel = nivel_real.min(50);
        let raza = self.user.mini.raza;
        let bajos = v.bajos.unwrap_or_else(|| raza_baja(raza));
        let x0 = a.x + 22.0;
        let ancho = a.w - 44.0;

        // Encabezado: la clase (se puede mirar otra), el nivel y la raza.
        let nombres: Vec<&str> = g.clases.iter().map(|c| c.nombre.as_str()).collect();
        let sel = g.clases.iter().position(|x| x.numero == n_clase).unwrap_or(0);
        if let Some(i) = self.ui.desplegable("guia.clase", r(x0, y0, 150.0, 20.0), &nombres, sel) {
            v.clase = g.clases[i].numero;
            v.centrada = false;
        }
        let titulo = if n_clase == propia { format!("Nivel {nivel_real} · {}", nombre_raza(raza)) } else { format!("Tu clase es {}", nombre_clase(propia)) };
        self.ui.texto_caja(&titulo, r(x0 + 160.0, y0 + 1.0, 250.0, 18.0), Alin::Izq, 14.0, O_TITULO, true, Trazo::Sombra);
        if v.completa {
            let mut b = bajos;
            if self.ui.casilla(a.x + a.w - 106.0, y0 + 3.0, "Bajos", &mut b) {
                v.bajos = Some(b);
            }
            self.ui.ayuda_si(r(a.x + a.w - 106.0, y0, 84.0, 20.0), "Ropa (Bajos) de Enano y Gnomo");
        }
        let fila_n = &c.niveles[(nivel - 1).clamp(0, c.niveles.len() as i32 - 1) as usize];
        let mut info = format!("Vida ≈{} · ", fila_n.vida);
        if c.mana_por_nivel > 0 {
            info += &format!("Maná {} · ", miles(fila_n.mana as i64));
        }
        info += &format!("Habilidades hasta {} · Pelea con {}", fila_n.skill, c.arma);
        if c.nudillos {
            info += " o nudillos";
        }
        let info = self.ui.acortar(&info, ancho, 11.0);
        self.ui.texto_caja(
            &info,
            r(x0, y0 + 23.0, ancho, 14.0),
            Alin::Izq,
            11.0,
            O_APAGADO,
            false,
            Trazo::Sombra,
        );

        // Lo mejor para el nivel del personaje.
        let y = y0 + 42.0;
        self.ui.texto_caja(
            &format!("Lo mejor para el nivel {nivel}"),
            r(x0, y, 200.0, 14.0),
            Alin::Izq,
            11.0,
            O_TITULO,
            true,
            Trazo::Sombra,
        );
        let ranuras: Vec<String> = ranuras_visibles(c, bajos)
            .into_iter()
            .map(String::from)
            .collect();
        let n = ranuras.len().max(1) as f32;
        let wc = ((ancho - (n - 1.0) * 6.0) / n).floor();
        for (k, s) in ranuras.iter().enumerate() {
            let caja = r(x0 + k as f32 * (wc + 6.0), y + 16.0, wc, 42.0);
            self.ui.rect(caja, Color::new(0.0, 0.0, 0.0, 0.40));
            let obj = fila_n.equipo.get(s).copied();
            let fab = fila_n.fabricado.get(s).copied();
            // D-439: lo equipado puede estar en las ranuras de equipo.
            let equipado = obj.is_some_and(|o| {
                self.inv
                    .iter()
                    .chain(self.equipo.iter())
                    .any(|it| it.equipado && it.obj as i32 == o)
            });
            let fab_equipado = fab.is_some_and(|o| {
                self.inv
                    .iter()
                    .chain(self.equipo.iter())
                    .any(|it| it.equipado && it.obj as i32 == o)
            });
            self.ui.borde(
                caja,
                if equipado || fab_equipado {
                    Color::new(0.45, 0.85, 0.45, 0.9)
                } else {
                    O_DORADO_OSC
                },
            );
            let etiqueta = match fab.and_then(|f| g.objetos.get(&f)) {
                Some(f) => format!("{} · o {}", nombre_ranura(s), f.tramo),
                None => nombre_ranura(s).to_string(),
            };
            let etiqueta = self.ui.acortar(&etiqueta, wc - 44.0, 10.0);
            self.ui.texto_caja(
                &etiqueta,
                r(caja.x + 40.0, caja.y + 3.0, wc - 44.0, 12.0),
                Alin::Izq,
                10.0,
                O_APAGADO,
                false,
                Trazo::Plano,
            );
            match obj.and_then(|o| g.objetos.get(&o).map(|x| (o, x))) {
                Some((o, x)) => {
                    self.grh_ui(x.grh, caja.x + 4.0, caja.y + 5.0, 32.0, 32.0, WHITE);
                    let nom = self.ui.acortar(&x.nombre, wc - 44.0, 11.0);
                    self.ui.texto_caja(
                        &nom,
                        r(caja.x + 40.0, caja.y + 15.0, wc - 44.0, 13.0),
                        Alin::Izq,
                        11.0,
                        O_TEXTO,
                        false,
                        Trazo::Sombra,
                    );
                    let est = if equipado {
                        "equipado".to_string()
                    } else if fab_equipado {
                        "equipado: el fabricado".to_string()
                    } else {
                        stats(x)
                    };
                    let est = self.ui.acortar(&est, wc - 44.0, 10.0);
                    let col = if equipado {
                        Color::new(0.55, 0.95, 0.55, 1.0)
                    } else {
                        O_APAGADO
                    };
                    self.ui.texto_caja(
                        &est,
                        r(caja.x + 40.0, caja.y + 28.0, wc - 44.0, 12.0),
                        Alin::Izq,
                        10.0,
                        col,
                        false,
                        Trazo::Plano,
                    );
                    let desde = c
                        .niveles
                        .iter()
                        .rev()
                        .find(|m| m.nivel <= nivel && m.nuevos.iter().any(|z| z == s))
                        .map(|m| m.nivel)
                        .unwrap_or(1);
                    let hasta = c
                        .niveles
                        .iter()
                        .find(|m| m.nivel > nivel && m.nuevos.iter().any(|z| z == s))
                        .map(|m| m.nivel - 1);
                    if caja.contiene(self.ui.mouse) {
                        let mut t = ayuda_entrada(
                            &g,
                            &Entrada::Obj {
                                ranura: s.clone(),
                                obj: o,
                                hasta,
                                fabricado: false,
                            },
                            desde,
                        );
                        if let Some(f) = fila_n.fabricado.get(s).and_then(|f| g.objetos.get(f)) {
                            t += &format!(
                                "\n\nO fabricado ({}): {} · {}",
                                f.tramo,
                                f.nombre,
                                stats(f)
                            );
                            for d in g.donde(f) {
                                t += &format!("\n· {d}");
                            }
                        }
                        self.ui.ayuda = Some(t);
                    }
                }
                None => {
                    self.ui.texto_caja(
                        "-",
                        r(caja.x + 40.0, caja.y + 15.0, wc - 44.0, 13.0),
                        Alin::Izq,
                        11.0,
                        O_APAGADO,
                        false,
                        Trazo::Plano,
                    );
                }
            }
        }

        if !v.completa {
            self.guia_corta(&g, c, bajos, nivel, r(x0, y + 68.0, ancho, a.y + a.h - 18.0 - (y + 68.0)), v);
            return true;
        }

        // La lista por nivel.
        if self.ui.boton_oscuro(r(a.x + a.w - 262.0, y0, 146.0, 20.0), "Volver a mi nivel", true) {
            v.completa = false;
        }
        let lista = r(x0, y + 66.0, ancho - 10.0, a.y + a.h - 30.0 - (y + 66.0));
        self.ui.rect(lista, Color::new(0.0, 0.0, 0.0, 0.30));
        self.ui.borde(lista, O_DORADO_OSC);
        let fs = filas(c, bajos, nivel);
        let max = scroll_maximo(&fs, lista.h - 4.0);
        if !v.centrada {
            v.centrada = true;
            v.scroll = fila_de_nivel(&fs, nivel).min(max);
        }
        // Teclado (con la guía arriba) y ruedita.
        if self.flechas_para(Vid::Guia, "") {
            let (_, dy) = self.flecha();
            let mut s = v.scroll as i64 + dy as i64;
            if is_key_pressed(KeyCode::PageDown) {
                s += 4;
            }
            if is_key_pressed(KeyCode::PageUp) {
                s -= 4;
            }
            if is_key_pressed(KeyCode::Home) {
                s = fila_de_nivel(&fs, nivel) as i64;
            }
            v.scroll = s.clamp(0, max as i64) as usize;
        }
        if lista.contiene(self.ui.mouse) && self.ui.rueda != 0.0 {
            let d: i64 = if self.ui.rueda > 0.0 { -1 } else { 1 };
            v.scroll = (v.scroll as i64 + d).clamp(0, max as i64) as usize;
            self.ui.rueda = 0.0;
        }
        v.scroll = v.scroll.min(max);
        let mut yy = lista.y + 2.0;
        let fondo = lista.y + lista.h - 2.0;
        let mut ultima = v.scroll;
        // La última fila puede quedar cortada (recortada al recuadro).
        let recorte = r(lista.x + 1.0, lista.y + 1.0, lista.w - 2.0, lista.h - 2.0);
        self.ui.recortar(Some(recorte));
        for (i, f) in fs.iter().enumerate().skip(v.scroll) {
            if yy >= fondo {
                break;
            }
            let h = alto_fila(f);
            if yy + h <= fondo {
                ultima = i;
            }
            self.dibujar_fila_guia(
                &g,
                f,
                r(lista.x + 2.0, yy, lista.w - 4.0, h),
                nivel,
                recorte,
            );
            yy += h;
        }
        self.ui.recortar(None);
        // Barra de desplazamiento.
        let barra = r(lista.x + lista.w + 3.0, lista.y, 6.0, lista.h);
        self.ui.rect(barra, Color::new(0.0, 0.0, 0.0, 0.35));
        if !fs.is_empty() {
            let total = fs.len() as f32;
            let vis = (ultima + 1 - v.scroll) as f32;
            let hh = (barra.h * vis / total).max(14.0).min(barra.h);
            let yb = barra.y
                + (barra.h - hh)
                    * if max > 0 {
                        v.scroll as f32 / max as f32
                    } else {
                        0.0
                    };
            self.ui.rect(r(barra.x, yb, barra.w, hh), O_DORADO);
        }
        let pie = "↑/↓, RePág/AvPág o la ruedita: moverse · Inicio: tu nivel · Esc: cerrar · Pasá el mouse para ver dónde se consigue";
        let pie = self.ui.acortar(pie, ancho, 10.0);
        self.ui.texto_caja(
            &pie,
            r(x0, a.y + a.h - 24.0, ancho, 12.0),
            Alin::Centro,
            10.0,
            O_APAGADO,
            false,
            Trazo::Sombra,
        );
        true
    }

    /// C-276: los hechizos que convienen ahora y lo que se consigue en los próximos niveles.
    fn guia_corta(&mut self, g: &GuiaDatos, c: &ClaseGuia, bajos: bool, nivel: i32, a: R, v: &mut VGuia) {
        const ALTO: f32 = 40.0;
        let mut y = a.y;
        let wc = ((a.w - 14.0) / 2.0).floor();
        let hechizos = hechizos_de_ahora(g, c, nivel);
        if !hechizos.is_empty() {
            let habilidades = hechizos.iter().filter(|(_, h)| h.habilidad(g).is_some()).count();
            let titulo = match habilidades {
                0 => "Tus mejores hechizos",
                n if n == hechizos.len() => "Las habilidades de tu clase",
                _ => "Tus mejores hechizos y habilidades",
            };
            self.etiqueta_oscura(titulo, a.x, y);
            y += 18.0;
            for (i, (n, h)) in hechizos.iter().enumerate() {
                let e = Entrada::Hechizo(*h);
                self.dibujar_entrada_guia(g, &e, r(a.x + (i % 2) as f32 * (wc + 14.0), y + (i / 2) as f32 * ALTO, wc, 38.0), *n, false, a);
            }
            y += hechizos.len().div_ceil(2) as f32 * ALTO + 8.0;
        }
        self.etiqueta_oscura("Lo que sigue", a.x, y + 3.0);
        if self.ui.boton_oscuro(r(a.x + a.w - 170.0, y, 170.0, 20.0), "Ver todos los niveles", true) {
            (v.completa, v.centrada) = (true, false);
        }
        y += 25.0;
        let pie = a.y + a.h;
        let mut hay = false;
        for f in filas(c, bajos, 0).iter().filter(|f| f.nivel > nivel && !f.entradas.is_empty()) {
            if y + 40.0 > pie {
                break;
            }
            hay = true;
            self.guia_renglon(g, f, r(a.x, y, a.w, 40.0));
            y += 43.0;
        }
        if !hay {
            self.sb_texto("Ya tenés lo último de tu clase.", a.x, y, a.w, 12.0, O_APAGADO);
        }
    }

    /// Un nivel en un renglón: el número y los dibujos. El detalle, en el cartelito de cada uno.
    fn guia_renglon(&mut self, g: &GuiaDatos, f: &Fila, a: R) {
        self.ui.rect(a, Color::new(0.0, 0.0, 0.0, 0.40));
        self.ui.borde(a, O_DORADO_OSC);
        self.ui.texto_caja(&format!("Nivel {}", f.nivel), r(a.x + 10.0, a.y, 70.0, a.h), Alin::Izq, 13.0, O_TITULO, true, Trazo::Sombra);
        let entran = ((a.w - 90.0) / 38.0) as usize;
        for (i, e) in f.entradas.iter().take(entran).enumerate() {
            let (Entrada::Obj { obj, .. } | Entrada::Hechizo(HechizoNivel { obj, .. })) = e;
            let c = r(a.x + 84.0 + i as f32 * 38.0, a.y + 3.0, 34.0, 34.0);
            self.ui.rect(c, Color::new(0.0, 0.0, 0.0, 0.45));
            self.ui.borde(c, O_DORADO_OSC);
            if let Some(o) = g.objetos.get(obj) {
                self.grh_ui(o.grh, c.x + 1.0, c.y + 1.0, 32.0, 32.0, WHITE);
            }
            if c.contiene(self.ui.mouse) {
                self.ui.ayuda = Some(ayuda_entrada(g, e, f.nivel));
            }
        }
    }

    fn dibujar_fila_guia(&mut self, g: &GuiaDatos, f: &Fila, a: R, nivel: i32, recorte: R) {
        let actual = f.nivel == nivel;
        let pasado = f.nivel < nivel;
        if actual {
            self.ui.rect(a, Color::new(0.80, 0.64, 0.33, 0.16));
            self.ui.borde(a, O_DORADO);
        } else {
            self.ui
                .rect(r(a.x, a.y + a.h - 1.0, a.w, 1.0), O_DORADO_OSC);
        }
        let apagar = |c: Color| {
            if pasado {
                Color::new(c.r, c.g, c.b, c.a * 0.55)
            } else {
                c
            }
        };
        // Nivel.
        self.ui.texto_caja(
            "Nivel",
            r(a.x, a.y + 5.0, 46.0, 11.0),
            Alin::Centro,
            9.0,
            apagar(O_APAGADO),
            false,
            Trazo::Plano,
        );
        self.ui.texto_caja(
            &f.nivel.to_string(),
            r(a.x, a.y + 15.0, 46.0, 20.0),
            Alin::Centro,
            18.0,
            apagar(if actual { O_TITULO } else { O_TEXTO }),
            true,
            Trazo::Sombra,
        );
        if actual {
            self.ui.texto_caja(
                "(vos)",
                r(a.x, a.y + 35.0, 46.0, 11.0),
                Alin::Centro,
                9.0,
                O_TITULO,
                false,
                Trazo::Plano,
            );
        }
        let x = a.x + 50.0;
        let w = a.w - 54.0;
        let mut y = a.y + 4.0;
        for h in &f.hitos {
            let t = self.ui.acortar(&format!("» {h}"), w, 11.0);
            self.ui.texto_caja(
                &t,
                r(x, y, w, ALTO_HITO),
                Alin::Izq,
                11.0,
                apagar(O_TITULO),
                true,
                Trazo::Sombra,
            );
            y += ALTO_HITO;
        }
        if f.entradas.is_empty() {
            self.ui.texto_caja(
                "Nada nuevo: seguí con lo que tenés.",
                r(x, y + 12.0, w, 13.0),
                Alin::Izq,
                11.0,
                O_APAGADO,
                false,
                Trazo::Plano,
            );
            return;
        }
        let wc = ((w - 6.0) / COLUMNAS as f32).floor();
        for (k, e) in f.entradas.iter().enumerate() {
            let caja = r(
                x + (k % COLUMNAS) as f32 * (wc + 6.0),
                y + (k / COLUMNAS) as f32 * ALTO_ENTRADA,
                wc,
                ALTO_ENTRADA - 2.0,
            );
            self.dibujar_entrada_guia(g, e, caja, f.nivel, pasado, recorte);
        }
    }

    fn dibujar_entrada_guia(
        &mut self,
        g: &GuiaDatos,
        e: &Entrada,
        a: R,
        nivel_fila: i32,
        pasado: bool,
        recorte: R,
    ) {
        let (obj, titulo, etiqueta, tengo, linea2) = match e {
            Entrada::Obj {
                ranura,
                obj,
                hasta,
                fabricado,
            } => {
                let Some(o) = g.objetos.get(obj) else { return };
                let equipado = self
                    .inv
                    .iter()
                    .chain(self.equipo.iter())
                    .any(|it| it.obj as i32 == *obj && it.equipado);
                let en_inv = self
                    .inv
                    .iter()
                    .chain(self.equipo.iter())
                    .any(|it| it.obj as i32 == *obj);
                let rango = match hasta {
                    Some(h) if *h > nivel_fila => format!("niv. {nivel_fila}–{h}"),
                    Some(_) => format!("niv. {nivel_fila}"),
                    None => format!("niv. {nivel_fila}+"),
                };
                let tengo = if equipado {
                    Some("equipado")
                } else if en_inv {
                    Some("lo tenés")
                } else {
                    None
                };
                if *fabricado {
                    let oficio = o
                        .donde
                        .iter()
                        .find(|f| f.tipo == "oficio")
                        .map(|f| f.texto.clone())
                        .unwrap_or_else(|| "un oficio".into());
                    let l2 = format!("Fabricado: {oficio}, o comprado a un artesano");
                    (
                        *obj,
                        o.nombre.clone(),
                        format!("o fabricado · {} · {rango}", o.tramo),
                        tengo,
                        l2,
                    )
                } else {
                    (
                        *obj,
                        o.nombre.clone(),
                        format!("{} · {rango}", nombre_ranura(ranura)),
                        tengo,
                        precio_donde(g, o),
                    )
                }
            }
            Entrada::Hechizo(e) => {
                let h = g.hechizos.get(&e.hechizo).cloned().unwrap_or_default();
                let sabe = self.hechizos.iter().any(|(id, _)| *id as i32 == e.hechizo);
                let tipo = match e.habilidad(g) {
                    Some(_) => "Habilidad",
                    None if h.ataque => "Hechizo de ataque",
                    None => "Hechizo",
                };
                let l2 = g
                    .objetos
                    .get(&e.obj)
                    .map(|o| precio_donde(g, o))
                    .unwrap_or_default();
                (
                    e.obj,
                    h.nombre.clone(),
                    format!("{tipo} · {}", e.cuesta(g)),
                    sabe.then_some("ya lo sabés"),
                    l2,
                )
            }
        };
        let apagar = |c: Color| {
            if pasado {
                Color::new(c.r, c.g, c.b, c.a * 0.6)
            } else {
                c
            }
        };
        let icono = r(a.x, a.y + 2.0, 34.0, 34.0);
        self.ui.rect(icono, Color::new(0.0, 0.0, 0.0, 0.45));
        self.ui.borde(
            icono,
            if tengo.is_some() {
                Color::new(0.45, 0.85, 0.45, 0.9)
            } else {
                O_DORADO_OSC
            },
        );
        if let Some(o) = g.objetos.get(&obj) {
            self.grh_ui(
                o.grh,
                icono.x + 1.0,
                icono.y + 1.0,
                32.0,
                32.0,
                if pasado {
                    Color::new(1.0, 1.0, 1.0, 0.6)
                } else {
                    WHITE
                },
            );
        }
        let xt = a.x + 39.0;
        let wt = a.w - 41.0;
        let wet = self.ui.ancho_texto(&etiqueta, 9.0).min(wt * 0.5);
        let t = self.ui.acortar(&titulo, wt - wet - 6.0, 12.0);
        self.ui.texto_caja(
            &t,
            r(xt, a.y + 2.0, wt - wet - 4.0, 14.0),
            Alin::Izq,
            12.0,
            apagar(O_TEXTO),
            true,
            Trazo::Sombra,
        );
        self.ui.texto_caja(
            &etiqueta,
            r(a.x + a.w - wet - 2.0, a.y + 4.0, wet, 11.0),
            Alin::Der,
            9.0,
            apagar(O_APAGADO),
            false,
            Trazo::Plano,
        );
        let (l2, c2) = match tengo {
            Some(t) => (format!("{t} · {linea2}"), Color::new(0.55, 0.95, 0.55, 1.0)),
            None => (linea2, Color::new(0.85, 0.78, 0.62, 1.0)),
        };
        let l2 = self.ui.acortar(&l2, wt, 10.0);
        self.ui.texto_caja(
            &l2,
            r(xt, a.y + 19.0, wt, 13.0),
            Alin::Izq,
            10.0,
            apagar(c2),
            false,
            Trazo::Plano,
        );
        if a.contiene(self.ui.mouse) && recorte.contiene(self.ui.mouse) {
            self.ui.ayuda = Some(ayuda_entrada(g, e, nivel_fila));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clase_ejemplo() -> ClaseGuia {
        let niv = |n: i32, equipo: &[(&str, i32)], nuevos: &[&str], hz: &[i32], hitos: &[&str]| {
            NivelGuia {
                nivel: n,
                equipo: equipo.iter().map(|(s, o)| (s.to_string(), *o)).collect(),
                nuevos: nuevos.iter().map(|s| s.to_string()).collect(),
                hechizos: hz
                    .iter()
                    .map(|&h| HechizoNivel {
                        hechizo: h,
                        obj: 900 + h,
                        ..Default::default()
                    })
                    .collect(),
                hitos: hitos.iter().map(|s| s.to_string()).collect(),
                ..Default::default()
            }
        };
        let mut niveles = Vec::new();
        for n in 1..=50 {
            let cuerpo = if n >= 6 { 2 } else { 1 };
            let bajos = if n >= 10 { 12 } else { 11 };
            let nuevos: Vec<&str> = match n {
                1 => vec!["Cuerpo", "Cuerpo (bajos)"],
                6 => vec!["Cuerpo"],
                10 => vec!["Cuerpo (bajos)"],
                _ => vec![],
            };
            let hz: &[i32] = if n == 5 { &[7] } else { &[] };
            let hitos: &[&str] = if n == 30 {
                &["Primer equipo Sacro I"]
            } else {
                &[]
            };
            let mut nv = niv(
                n,
                &[("Cuerpo", cuerpo), ("Cuerpo (bajos)", bajos)],
                &nuevos,
                hz,
                hitos,
            );
            // Sacro de 30 a 39 (después lo de tienda le gana).
            if (30..40).contains(&n) {
                nv.fabricado.insert("Cuerpo".into(), 50);
                if n == 30 {
                    nv.fabricados_nuevos.push("Cuerpo".into());
                }
            }
            niveles.push(nv);
        }
        ClaseGuia {
            numero: 2,
            nombre: "Mago".into(),
            ranuras: vec!["Cuerpo".into(), "Cuerpo (bajos)".into()],
            niveles,
            ..Default::default()
        }
    }

    #[test]
    fn filas_por_nivel_con_altos_o_bajos() {
        let c = clase_ejemplo();
        let f = filas(&c, false, 3);
        let niveles: Vec<i32> = f.iter().map(|x| x.nivel).collect();
        // 1 (ropa), 3 (el del personaje), 5 (hechizo), 6 (ropa de altos), 30 (hito).
        assert_eq!(niveles, vec![1, 3, 5, 6, 30]);
        assert_eq!(
            f[0].entradas,
            vec![Entrada::Obj {
                ranura: "Cuerpo".into(),
                obj: 1,
                hasta: Some(5),
                fabricado: false
            }]
        );
        assert_eq!(
            f[2].entradas,
            vec![Entrada::Hechizo(HechizoNivel { hechizo: 7, obj: 907, ..Default::default() })]
        );
        // El Sacro va como alternativa, hasta el último nivel en que le gana a la tienda.
        assert_eq!(f[4].nivel, 30);
        assert_eq!(
            f[4].entradas,
            vec![Entrada::Obj {
                ranura: "Cuerpo".into(),
                obj: 50,
                hasta: Some(39),
                fabricado: true
            }]
        );
        let f = filas(&c, true, 3);
        let niveles: Vec<i32> = f.iter().map(|x| x.nivel).collect();
        assert_eq!(niveles, vec![1, 3, 5, 10, 30]);
        assert_eq!(
            f[3].entradas,
            vec![Entrada::Obj {
                ranura: "Cuerpo (bajos)".into(),
                obj: 12,
                hasta: None,
                fabricado: false
            }]
        );
        assert_eq!(fila_de_nivel(&f, 3), 1);
        assert_eq!(fila_de_nivel(&f, 20), 3);
    }

    /// D-627: lo que gasta una habilidad en vez de "maná 0", venga en el nivel o en la lista de hechizos.
    #[test]
    fn las_habilidades_dicen_lo_que_cuestan() {
        let g = GuiaDatos::desde_json(
            r#"{"hechizos":{"157":{"nombre":"Grito de guerra","efecto":"golpes más fuertes","vida_pct":10,"espera_ms":45000},
                "158":{"nombre":"Segundo aliento","efecto":"cura"},
                "7":{"nombre":"Curar","mana":12,"skill":5},"9":{"nombre":"Dardo","mana":30,"ataque":true}},
              "clases":[{"numero":14,"niveles":[
                {"nivel":1,"hechizos":[{"hechizo":9,"obj":1,"mana":25},{"hechizo":7,"obj":2}]},
                {"nivel":16,"hechizos":[{"hechizo":157,"obj":3}]},
                {"nivel":30,"hechizos":[{"hechizo":158,"obj":4,"energia_pct":60,"vida_pct":5,"espera_ms":60000}]}]}]}"#,
        )
        .unwrap();
        let v = hechizos_de_ahora(&g, &g.clases[0], 50);
        let cuestan: Vec<(i32, String)> = v.iter().map(|(n, h)| (*n, h.cuesta(&g))).collect();
        let e = |n: i32, s: &str| (n, s.to_string());
        assert_eq!(cuestan, vec![e(1, "maná 25"), e(1, "maná 12"), e(16, "10 % de vida"), e(30, "5 % de vida y 60 % de energía")]);
        assert_eq!(hechizos_de_ahora(&g, &g.clases[0], 29).len(), 3);
        let ayuda = |k: usize| ayuda_entrada(&g, &Entrada::Hechizo(v[k].1), v[k].0);
        assert_eq!(ayuda(2), "Grito de guerra\ngolpes más fuertes · 10 % de vida · se puede volver a usar a los 45 s");
        assert!(ayuda(1).ends_with("maná 12 · Magia 5"), "{}", ayuda(1));
    }

    #[test]
    fn ciudades_y_razas() {
        let p: Vec<String> = ["Nix", "Orac"].iter().map(|s| s.to_string()).collect();
        let c = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(
            texto_ciudades(&c(&["Fuerte Arandae", "Nix", "Orac"]), &p),
            "todas las ciudades (también Fuerte Arandae)"
        );
        assert_eq!(texto_ciudades(&c(&["Nix"]), &p), "Nix");
        assert_eq!(
            texto_ciudades(&c(&["Fuerte Arandae"]), &p),
            "Fuerte Arandae"
        );
        let p8 = c(&["A", "B", "C", "D", "E", "F", "G", "H"]);
        assert_eq!(
            texto_ciudades(&c(&["A", "B", "C", "D", "E", "F"]), &p8),
            "todas menos G y H"
        );
        assert_eq!(texto_ciudades(&c(&["A", "B"]), &p8), "A, B");
        assert!(raza_baja(4) && raza_baja(5) && !raza_baja(1));
        assert_eq!(nombre_ranura("Cuerpo (bajos)"), "Cuerpo");
    }

    #[test]
    fn scroll_maximo_deja_ver_las_ultimas() {
        let c = clase_ejemplo();
        let f = filas(&c, false, 3);
        let alto: f32 = f.iter().map(alto_fila).sum();
        assert_eq!(scroll_maximo(&f, alto + 10.0), 0);
        assert_eq!(scroll_maximo(&f, alto_fila(&f[4]) + 1.0), 4);
    }

    /// La guía que arma `tools/guia_datos.py --json` con los datos de verdad: las 18 clases,
    /// los niveles 1 a 50 y todo lo que nombra existe. Necesita `python3` (si no está, se
    /// avisa y no se prueba) y `Servidor/` (el pipeline lo baja).
    #[test]
    fn guia_generada_de_los_datos() {
        let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let script = raiz.join("server-rs/tools/guia_datos.py");
        if !raiz.join("Servidor/Dat/obj.dat").exists() {
            eprintln!("sin Servidor/Dat: no se prueba la guía generada");
            return;
        }
        let salida =
            std::env::temp_dir().join(format!("coverao-guia-test-{}.json", std::process::id()));
        let res = std::process::Command::new("python3")
            .arg("-I")
            .arg(&script)
            .arg("--json")
            .arg(&salida)
            .env("PYTHONHASHSEED", "0")
            .output();
        let Ok(res) = res else {
            eprintln!("sin python3: no se prueba la guía generada");
            return;
        };
        assert!(
            res.status.success(),
            "guia_datos.py falló: {}",
            String::from_utf8_lossy(&res.stderr)
        );
        let texto = std::fs::read_to_string(&salida).unwrap();
        let _ = std::fs::remove_file(&salida);
        let g = GuiaDatos::desde_json(&texto).expect("el cliente entiende la guía");
        assert_eq!(g.version, 1);
        assert!(!g.ciudades_principales.is_empty());
        assert_eq!(g.clases.len(), 18);
        for n in 1..=18u8 {
            let c = g.clase(n).unwrap_or_else(|| panic!("falta la clase {n}"));
            assert_eq!(c.nombre, nombre_clase(n), "nombre de la clase {n}");
            let niveles: Vec<i32> = c.niveles.iter().map(|x| x.nivel).collect();
            assert_eq!(niveles, (1..=50).collect::<Vec<_>>(), "{}", c.nombre);
            assert!(
                c.ranuras.iter().any(|s| s == "Cuerpo")
                    && c.ranuras.iter().any(|s| s == "Cuerpo (bajos)"),
                "{}",
                c.nombre
            );
            for niv in &c.niveles {
                for (s, o) in &niv.equipo {
                    assert!(c.ranuras.contains(s), "{} {s}", c.nombre);
                    assert!(
                        g.objetos.contains_key(o),
                        "{} nivel {}: falta el objeto {o}",
                        c.nombre,
                        niv.nivel
                    );
                }
                for s in &niv.nuevos {
                    assert!(
                        niv.equipo.contains_key(s),
                        "{} nivel {}: {s} nuevo sin objeto",
                        c.nombre,
                        niv.nivel
                    );
                }
                // Lo principal hasta el 40 es lo que se compra; el Sacro va como alternativa.
                if niv.nivel <= 40 {
                    for (s, o) in &niv.equipo {
                        assert!(
                            !g.objetos[o].tramo.starts_with("Sacro"),
                            "{} nivel {} {s}: {} es Sacro",
                            c.nombre,
                            niv.nivel,
                            g.objetos[o].nombre
                        );
                    }
                }
                for (s, o) in &niv.fabricado {
                    let t = &g
                        .objetos
                        .get(o)
                        .unwrap_or_else(|| panic!("falta el objeto {o}"))
                        .tramo;
                    assert!(
                        niv.nivel >= 30 && (t.starts_with("Sacro") || t == "Fabricado"),
                        "{} nivel {} {s}: {t}",
                        c.nombre,
                        niv.nivel
                    );
                }
                for h in &niv.hechizos {
                    assert!(
                        g.hechizos.contains_key(&h.hechizo) && g.objetos.contains_key(&h.obj),
                        "{} nivel {}",
                        c.nombre,
                        niv.nivel
                    );
                }
            }
            // Siempre hay algo que ponerse desde el nivel 1 y la guía tiene filas.
            assert!(c.niveles[0].equipo.contains_key("Cuerpo"), "{}", c.nombre);
            assert!(
                filas(c, false, 1).len() > 3 && filas(c, true, 50).len() > 3,
                "{}",
                c.nombre
            );
        }
        // C-227: la del battle, con las 12 clases que pelean y todo lo que nombra.
        let b = g.batalla.as_ref().expect("la guía del battle");
        assert_eq!((b.clases.len(), b.paginas.len()), (12, 3));
        assert!(b.paginas.iter().flat_map(|p| &p.secciones).all(|s| !s.titulo.is_empty() && !s.lineas.is_empty()));
        for c in &b.clases {
            assert!(crate::battle::clase_de_pelea(c.numero as usize - 1), "{}", c.numero);
            assert!(c.kit.contains_key("Cuerpo") && c.kit.contains_key("Cuerpo (bajos)") && c.kit.contains_key("Arma"));
            assert_eq!(c.escalones.len(), 4);
            assert!(c.kit.values().all(|o| g.objetos.contains_key(o)));
            for (s, o) in c.escalones.iter().flatten() {
                let v = b.ventas.get(o).unwrap_or_else(|| panic!("{} {s}: nadie vende {o}", c.numero));
                assert!(v.monedas > 0 && v.npc.starts_with("Intendente") && g.objetos[o].tramo.starts_with("Sacro"));
            }
        }
        // Las clases con maná compran hechizos y las guerreras, habilidades: el Paladín y el Asesino, las dos cosas (D-627).
        for c in &g.clases {
            let todos = || c.niveles.iter().flat_map(|n| &n.hechizos);
            let habilidades = todos().filter(|h| h.habilidad(&g).is_some()).count();
            let suyas = match c.nombre.as_str() {
                "Guerrero" | "Mercenario" | "Gladiador" | "Cazador" | "Ladrón" => 4,
                "Paladín" | "Asesino" => 3,
                _ => 0,
            };
            assert_eq!(habilidades, suyas, "{}", c.nombre);
            assert_eq!(todos().count() > habilidades, c.mana_por_nivel > 0, "{}", c.nombre);
            for h in todos().filter_map(|h| h.habilidad(&g)) {
                assert!(h.espera_ms >= 40_000 && h.vida_pct + h.energia_pct > 0, "{}: {h:?}", c.nombre);
            }
        }
        for o in g.objetos.values() {
            assert!(!o.nombre.is_empty());
        }
    }
}

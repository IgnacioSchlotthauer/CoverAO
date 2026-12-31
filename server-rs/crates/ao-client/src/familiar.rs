//! Panel del familiar (D-350, C-190), como `frmFamiliar` de CoverAO Expansiones: retrato y
//! nombre a la izquierda; nivel, golpe y las barras de experiencia y salud a la derecha;
//! "Habilidades especiales" abajo, y los botones Invocar / Retirar.
//!
//! El servidor manda `PaqueteExtra::Familiar` al entrar y cada vez que algo cambia; con
//! `abrir` (al escribir `/FAMILIAR`) abre la ventana. Los botones contestan con `Comando`
//! "FAMILIAR INVOCAR" / "FAMILIAR RETIRAR" (el mismo casteo de 3 s que el hechizo "Llamado al
//! familiar"). Se abre con `/FAMILIAR`, desde el menú de la pluma del chat en la clásica o (C-197)
//! con el botón "Familiar" de la pestaña Menú (y del panel de la derecha en la nueva).
//!
//! D-351 / C-191 (D-352 / C-193: una mejora cada 3 niveles): con `PaqueteExtra::FamiliarTipos`
//! (saludo 6) el recuadro de habilidades
//! lista las de la criatura por nivel (las que ya usa, la próxima con su nivel y las que
//! faltan) y, mientras no eligió, el botón "Elegir criatura" abre la grilla con los retratos de
//! las criaturas de su clase, la descripción de Expansiones y sus habilidades por nivel;
//! "Elegir" manda `Comando` "FAMILIAR TIPO n".
//!
//! D-424: con `PaqueteExtra::FamiliaresPropios` (saludo 9) el personaje tiene todas las
//! criaturas de su clase, cada una con su nivel y su vida; el botón "Mis familiares..." abre la
//! grilla con el retrato, el nombre, el nivel y la vida de cada una, y "Elegir" manda `Comando`
//! "FAMILIAR ELEGIR n": la elegida es la que llama "Llamado al familiar" (si había otra afuera,
//! el servidor la retira; entre cambios hay 10 s).

use macroquad::prelude::*;

use crate::app::*;
use crate::clasica_ventanas::{centrado, sub};
use crate::ui;
use ao_protocol::extra::{
    estado_familiar, FamiliarPropio, HabilidadFamiliar, InfoFamiliar, OpcionFamiliar,
};

/// La ventana abierta.
#[derive(Debug, Clone, Default)]
pub struct VFamiliar {
    /// Mostrando la grilla para elegir la criatura.
    pub elegir: bool,
    /// Criatura marcada en la grilla.
    pub sel: usize,
    /// C-197: cuándo se abrió (`get_time`), para esperar la respuesta del servidor antes de
    /// decir que no hay datos.
    pub abierto: f64,
}

/// Lo último de `PaqueteExtra::FamiliarTipos` y (D-424) de `PaqueteExtra::FamiliaresPropios`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TiposFamiliar {
    pub puede_elegir: bool,
    pub actual: i16,
    pub opciones: Vec<OpcionFamiliar>,
    /// D-424: todas las criaturas del personaje con su progreso (vacío con un servidor viejo).
    pub propios: Vec<FamiliarPropio>,
}

impl TiposFamiliar {
    /// Llegó `FamiliarTipos` (no toca la lista de `FamiliaresPropios`).
    pub fn fijar_tipos(&mut self, puede_elegir: bool, actual: i16, opciones: Vec<OpcionFamiliar>) {
        self.puede_elegir = puede_elegir;
        self.actual = actual;
        self.opciones = opciones;
    }

    /// Llegó `FamiliaresPropios` (D-424).
    pub fn fijar_propios(&mut self, seleccionado: i16, familiares: Vec<FamiliarPropio>) {
        if seleccionado != 0 {
            self.actual = seleccionado;
        }
        self.propios = familiares;
    }

    /// El progreso propio de la criatura `tipo`.
    pub fn propio(&self, tipo: i16) -> Option<&FamiliarPropio> {
        self.propios.iter().find(|p| p.tipo == tipo)
    }
}

/// Cómo se muestra una habilidad en el panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoHabilidad {
    /// Ya la usa.
    Aprendida,
    /// La próxima que aprende.
    Proxima,
    /// Más adelante.
    Bloqueada,
}

/// Estado de cada habilidad para un familiar de nivel `nivel`.
pub fn estados_habilidades(hs: &[HabilidadFamiliar], nivel: u8) -> Vec<EstadoHabilidad> {
    let proxima = hs.iter().filter(|h| h.nivel > nivel).map(|h| h.nivel).min();
    hs.iter()
        .map(|h| {
            if h.nivel <= nivel {
                EstadoHabilidad::Aprendida
            } else if Some(h.nivel) == proxima {
                EstadoHabilidad::Proxima
            } else {
                EstadoHabilidad::Bloqueada
            }
        })
        .collect()
}

/// Qué mejoras entran en una lista de `caben` renglones: las 3 últimas aprendidas y las
/// siguientes.
pub fn ventana_lista(est: &[EstadoHabilidad], caben: usize) -> std::ops::Range<usize> {
    let n = est.len();
    if n <= caben {
        return 0..n;
    }
    let proxima = est
        .iter()
        .position(|e| *e != EstadoHabilidad::Aprendida)
        .unwrap_or(n);
    let inicio = proxima.saturating_sub(3).min(n - caben);
    inicio..inicio + caben
}

/// Se puede abrir la grilla de elegir. D-424 (servidor que manda `FamiliaresPropios`): con
/// más de una criatura, siempre (si hay una afuera el servidor la retira). Antes: no eligió y
/// el familiar está retirado.
pub fn puede_elegir(d: &InfoFamiliar, t: &TiposFamiliar) -> bool {
    if !t.propios.is_empty() {
        return t.propios.len() > 1 && !t.opciones.is_empty();
    }
    t.puede_elegir
        && !t.opciones.is_empty()
        && matches!(
            d.estado,
            estado_familiar::RETIRADO | estado_familiar::MUERTO
        )
}

/// Línea de un familiar propio en la grilla: "Nv 7 · 30/43" (o "Incapacitado").
pub fn resumen_propio(p: &FamiliarPropio) -> String {
    if p.estado == estado_familiar::MUERTO {
        format!("Nv {} · Incapacitado", p.nivel)
    } else {
        format!("Nv {} · {}/{}", p.nivel, p.min_hp.max(0), p.max_hp)
    }
}

/// Qué botones se pueden apretar: (Invocar, Retirar).
pub fn botones_familiar(d: &InfoFamiliar) -> (bool, bool) {
    match d.estado {
        estado_familiar::RETIRADO => (true, false),
        estado_familiar::INVOCADO => (false, true),
        _ => (false, false),
    }
}

/// Estado en palabras.
pub fn texto_estado(d: &InfoFamiliar) -> &'static str {
    match d.estado {
        estado_familiar::SIN_FAMILIAR => "Tu clase no tiene familiar.",
        estado_familiar::RETIRADO => "Descansando",
        estado_familiar::INVOCADO => "A tu lado",
        estado_familiar::INVOCANDO => "Acudiendo a tu llamado...",
        estado_familiar::MUERTO => "Incapacitado: llévalo a la Veterinaria",
        _ => "",
    }
}

/// Textos de las barras: ("exp/siguiente", "vida/máxima").
pub fn textos_barras(d: &InfoFamiliar) -> (String, String) {
    let exp = if d.exp_siguiente > 0 {
        format!("{}/{}", d.exp, d.exp_siguiente)
    } else {
        "Nivel máximo".to_string()
    };
    (exp, format!("{}/{}", d.min_hp.max(0), d.max_hp))
}

/// Segundos que se espera el panel del servidor antes de decir que no llegó.
pub const ESPERA_DATOS: f64 = 3.0;

/// C-197: lo que muestra el panel en vez de los datos cuando no hay familiar que mostrar
/// (título y explicación), o `None` si hay datos. `datos`: lo último de `PaqueteExtra::Familiar`;
/// `espera`: segundos desde que se abrió; `clase`: el nombre de la clase del personaje.
pub fn aviso_sin_familiar(
    datos: Option<&InfoFamiliar>,
    t: &TiposFamiliar,
    espera: f64,
    clase: &str,
) -> Option<(&'static str, String)> {
    match datos {
        None if espera < ESPERA_DATOS => Some(("Consultando a tu familiar...", "Esperando la respuesta del servidor.".to_string())),
        None => Some(("No hay datos del familiar.", "El servidor no tiene los familiares habilitados o no respondió. Probá de nuevo con /FAMILIAR.".to_string())),
        Some(d) if d.estado == estado_familiar::SIN_FAMILIAR && t.propios.is_empty() && t.opciones.is_empty() => {
            let porque = if crate::pantallas::familiares_de_clase(clase).is_empty() {
                format!("Tu clase ({clase}) no tiene familiar.")
            } else {
                "Tu personaje todavía no tiene familiar.".to_string()
            };
            Some(("Sin familiar", format!("{porque} Lo tienen los magos, clérigos, bardos, nigromantes, druidas y cazadores.")))
        }
        Some(_) => None,
    }
}

/// Corta `t` en renglones de como mucho `max` caracteres (por palabras).
pub fn renglones(t: &str, max: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut linea = String::new();
    for p in t.split_whitespace() {
        if !linea.is_empty() && linea.chars().count() + 1 + p.chars().count() > max {
            out.push(std::mem::take(&mut linea));
        }
        if !linea.is_empty() {
            linea.push(' ');
        }
        linea.push_str(p);
    }
    if !linea.is_empty() {
        out.push(linea);
    }
    out
}

impl App {
    /// `/FAMILIAR`: abre la ventana y pide el estado al servidor.
    pub fn abrir_familiar(&mut self) {
        self.v.familiar = Some(VFamiliar {
            abierto: get_time(),
            ..Default::default()
        });
        self.comando_extra("FAMILIAR");
    }

    pub fn v_familiar(&mut self) {
        use crate::ui::r;
        let Some(mut v) = self.v.familiar.take() else {
            return;
        };
        let a = centrado(420.0, 480.0);
        if self.ventana(a, "Familiar") || self.ui.escape {
            self.ui.escape = false;
            self.ui.foco = None;
            return;
        }
        let t = self.v.tipos_familiar.clone();
        // C-197: sin familiar (o sin datos todavía) un aviso claro en vez del panel vacío.
        let clase = nombre_clase(self.user.mini.clase);
        if let Some((titulo, texto)) = aviso_sin_familiar(
            self.v.datos_familiar.as_ref(),
            &t,
            get_time() - v.abierto,
            clase,
        ) {
            let lineas = renglones(&texto, 56);
            let alto = 44.0 + lineas.len() as f32 * 18.0;
            let f = sub(
                a,
                20.0,
                ((a.h - alto) / 2.0 - 20.0).round(),
                a.w - 40.0,
                alto,
            );
            self.ui.marco(f, titulo);
            let mut y = f.y + 26.0;
            for l in lineas {
                self.ui.texto_caja(
                    &l,
                    r(f.x + 8.0, y, f.w - 16.0, 14.0),
                    ui::Alin::Centro,
                    12.0,
                    BLACK,
                    false,
                    ui::Trazo::Plano,
                );
                y += 18.0;
            }
            if self.ui.boton(
                sub(a, (a.w - 120.0) / 2.0, a.h - 44.0, 120.0, 26.0),
                "Cerrar",
            ) {
                return;
            }
            self.v.familiar = Some(v);
            return;
        }
        let d = self.v.datos_familiar.clone().unwrap_or_default();
        if v.elegir && puede_elegir(&d, &t) {
            self.v_familiar_elegir(a, &mut v, &t);
            if self.v.familiar.is_none() {
                self.v.familiar = Some(v);
            }
            return;
        }
        v.elegir = false;
        // Retrato.
        let caja = sub(a, 14.0, 12.0, 130.0, 150.0);
        self.ui.rect(caja, Color::from_rgba(12, 28, 30, 255));
        self.ui.borde(caja, ui::C_BORDE_OSCURO);
        if d.cuerpo > 0 {
            let dentro = r(caja.x + 2.0, caja.y + 2.0, caja.w - 4.0, caja.h - 4.0);
            self.dibujar_criatura_en(d.cuerpo as i32, d.cabeza as i32, dentro, dentro);
        }
        let n = sub(a, 14.0, 168.0, 130.0, 22.0);
        self.ui.rect(n, Color::new(0.0, 0.0, 0.0, 0.35));
        let nombre = if d.nombre.is_empty() {
            "-".to_string()
        } else {
            d.nombre.clone()
        };
        self.ui.texto_caja(
            &nombre,
            n,
            ui::Alin::Centro,
            12.0,
            BLACK,
            true,
            ui::Trazo::Plano,
        );
        self.ui.texto_caja(
            &d.tipo,
            sub(a, 14.0, 190.0, 130.0, 16.0),
            ui::Alin::Centro,
            10.0,
            ui::C_GRIS,
            false,
            ui::Trazo::Plano,
        );
        // Datos.
        let x = 160.0;
        self.ui.texto(
            &format!("Nivel: {}", d.nivel),
            a.x + x,
            a.y + 14.0,
            13.0,
            BLACK,
        );
        self.ui.texto(
            &format!("Golpe: {}/{}", d.min_hit, d.max_hit),
            a.x + x,
            a.y + 36.0,
            13.0,
            BLACK,
        );
        let (texp, thp) = textos_barras(&d);
        self.ui
            .texto("Experiencia", a.x + x, a.y + 62.0, 12.0, BLACK);
        let max_exp = if d.exp_siguiente > 0 {
            d.exp_siguiente as f32
        } else {
            1.0
        };
        let val_exp = if d.exp_siguiente > 0 {
            d.exp as f32
        } else {
            1.0
        };
        self.ui.barra(
            sub(a, x, 78.0, 244.0, 16.0),
            val_exp,
            max_exp,
            Color::from_rgba(200, 170, 40, 255),
            &texp,
        );
        self.ui.texto("Salud", a.x + x, a.y + 104.0, 12.0, BLACK);
        self.ui.barra(
            sub(a, x, 120.0, 244.0, 16.0),
            d.min_hp.max(0) as f32,
            d.max_hp.max(1) as f32,
            Color::from_rgba(190, 30, 30, 255),
            &thp,
        );
        self.ui
            .texto(texto_estado(&d), a.x + x, a.y + 146.0, 11.0, ui::C_GRIS);
        // Botones.
        let (inv, ret) = botones_familiar(&d);
        if self
            .ui
            .boton_ex(sub(a, x, 166.0, 118.0, 24.0), "Invocar", inv)
        {
            self.comando_extra("FAMILIAR INVOCAR");
        }
        if self
            .ui
            .boton_ex(sub(a, x + 126.0, 166.0, 118.0, 24.0), "Retirar", ret)
        {
            self.comando_extra("FAMILIAR RETIRAR");
        }
        if (t.puede_elegir || t.propios.len() > 1) && !t.opciones.is_empty() {
            let ok = puede_elegir(&d, &t);
            let txt = if t.propios.is_empty() {
                "Elegir criatura..."
            } else {
                "Mis familiares..."
            };
            if self.ui.boton_ex(sub(a, x, 194.0, 244.0, 22.0), txt, ok) {
                v.elegir = true;
                v.sel = t
                    .opciones
                    .iter()
                    .position(|o| o.numero == t.actual)
                    .unwrap_or(0);
            }
        }
        // Habilidades especiales.
        let f = sub(a, 8.0, 224.0, a.w - 16.0, 246.0);
        self.ui.marco(f, "Habilidades especiales");
        let actual = t
            .opciones
            .iter()
            .find(|o| o.numero == t.actual && t.actual != 0);
        match actual {
            Some(o) if !o.habilidades.is_empty() => {
                self.dibujar_habilidades(
                    &o.habilidades,
                    d.nivel,
                    sub(f, 10.0, 20.0, f.w - 20.0, f.h - 40.0),
                    false,
                );
            }
            _ => {
                let mut y = f.y + 20.0;
                for l in renglones(&d.habilidad, 62).into_iter().take(9) {
                    self.ui.texto(&l, f.x + 10.0, y, 11.0, BLACK);
                    y += 14.0;
                }
            }
        }
        let pie = if !t.propios.is_empty() {
            "Cada familiar sube por su cuenta. /FAMILIAR NOMBRE x: nombre (una vez)."
        } else if t.puede_elegir {
            "Elegí tu criatura una sola vez (retirada). /FAMILIAR NOMBRE x: nombre."
        } else {
            "/FAMILIAR NOMBRE x pone el nombre (una vez)."
        };
        self.ui
            .texto(pie, f.x + 10.0, f.y + f.h - 20.0, 10.0, ui::C_GRIS);
        if self.v.familiar.is_none() {
            self.v.familiar = Some(v);
        }
    }

    /// Mejoras por nivel (D-351: una cada 3 niveles): aprendidas en negro con "+", la próxima
    /// resaltada y las que faltan en gris. Si no entran todas, muestra las últimas aprendidas
    /// y las siguientes, con cuántas quedan arriba y abajo. `compacta`: un renglón por mejora,
    /// sin la descripción.
    fn dibujar_habilidades(
        &mut self,
        hs: &[HabilidadFamiliar],
        nivel: u8,
        a: crate::ui::R,
        compacta: bool,
    ) {
        let est = estados_habilidades(hs, nivel);
        let alto = if compacta { 13.0 } else { 24.0 };
        let hechas = est
            .iter()
            .filter(|e| **e == EstadoHabilidad::Aprendida)
            .count();
        let tit = format!("Nivel {nivel}: {hechas} de {} mejoras", hs.len());
        self.ui.texto(&tit, a.x, a.y, 10.0, ui::C_GRIS);
        let caben = (((a.h - 14.0 - 24.0) / alto).floor().max(1.0)) as usize;
        let rango = ventana_lista(&est, caben);
        let mut y = a.y + 14.0;
        if rango.start > 0 {
            self.ui.texto(
                &format!("... {} anteriores", rango.start),
                a.x,
                y,
                10.0,
                ui::C_GRIS,
            );
            y += 12.0;
        }
        for i in rango.clone() {
            let (h, e) = (&hs[i], est[i]);
            let (marca, col) = match e {
                EstadoHabilidad::Aprendida => ("+", BLACK),
                EstadoHabilidad::Proxima => (">", Color::from_rgba(150, 80, 0, 255)),
                EstadoHabilidad::Bloqueada => ("-", ui::C_GRIS),
            };
            let sufijo = if e == EstadoHabilidad::Proxima {
                " (próxima)"
            } else {
                ""
            };
            let titulo = self.ui.acortar(
                &format!("{marca} Nivel {}: {}{sufijo}", h.nivel, h.nombre),
                a.w,
                11.0,
            );
            self.ui
                .texto_ex(&titulo, a.x, y, 11.0, col, e != EstadoHabilidad::Bloqueada);
            if !compacta {
                let desc = self.ui.acortar(&h.desc, a.w - 14.0, 10.0);
                self.ui.texto(
                    &desc,
                    a.x + 14.0,
                    y + 11.0,
                    10.0,
                    if e == EstadoHabilidad::Aprendida {
                        BLACK
                    } else {
                        ui::C_GRIS
                    },
                );
            }
            y += alto;
        }
        if rango.end < hs.len() {
            self.ui.texto(
                &format!("... y {} más (/FAMILIAR INFO)", hs.len() - rango.end),
                a.x,
                y,
                10.0,
                ui::C_GRIS,
            );
        }
    }

    /// Grilla para elegir la criatura (D-351). D-424: con los familiares propios, cada casilla
    /// muestra además el nombre, el nivel y la vida de esa criatura, y la elegida lleva un borde
    /// dorado y "Elegido".
    fn v_familiar_elegir(&mut self, a: crate::ui::R, v: &mut VFamiliar, t: &TiposFamiliar) {
        use crate::ui::r;
        let n = t.opciones.len();
        let con_propios = !t.propios.is_empty();
        v.sel = v.sel.min(n.saturating_sub(1));
        let cabecera = if con_propios {
            "Elegí qué familiar llamar. Cada uno sube de nivel por su cuenta."
        } else {
            "Elegí la criatura que te acompañará. Sólo se elige una vez."
        };
        self.ui.texto(cabecera, a.x + 12.0, a.y + 8.0, 11.0, BLACK);
        let por_fila = 4usize;
        let extra = if con_propios { 18.0 } else { 0.0 };
        let (cw, ch) = (
            94.0,
            if n > por_fila {
                78.0 + extra
            } else {
                104.0 + extra
            },
        );
        for (i, o) in t.opciones.iter().enumerate() {
            let (fx, fy) = ((i % por_fila) as f32, (i / por_fila) as f32);
            let c = sub(a, 14.0 + fx * (cw + 6.0), 26.0 + fy * (ch + 4.0), cw, ch);
            let marcado = i == v.sel;
            let es_actual = con_propios && o.numero == t.actual;
            self.ui.rect(
                c,
                if marcado {
                    Color::from_rgba(40, 70, 60, 255)
                } else {
                    Color::from_rgba(12, 28, 30, 255)
                },
            );
            self.ui.borde(
                c,
                if marcado || es_actual {
                    ui::C_TITULO
                } else {
                    ui::C_BORDE_OSCURO
                },
            );
            if es_actual {
                self.ui
                    .borde(r(c.x + 1.0, c.y + 1.0, c.w - 2.0, c.h - 2.0), ui::C_TITULO);
            }
            let pie = 16.0 + extra;
            if o.cuerpo > 0 {
                let dentro = r(c.x + 2.0, c.y + 2.0, c.w - 4.0, c.h - pie - 2.0);
                self.dibujar_criatura_en(o.cuerpo as i32, o.cabeza as i32, dentro, dentro);
            }
            let propio = t.propio(o.numero);
            let titulo = propio
                .map(|p| p.nombre.as_str())
                .filter(|x| !x.is_empty())
                .unwrap_or(&o.nombre);
            let nombre = self.ui.acortar(titulo, c.w - 4.0, 10.0);
            self.ui.texto_caja(
                &nombre,
                r(c.x, c.y + c.h - pie, c.w, 14.0),
                ui::Alin::Centro,
                10.0,
                WHITE,
                marcado,
                ui::Trazo::Plano,
            );
            if let Some(p) = propio {
                let barra = r(c.x + 4.0, c.y + c.h - 18.0, c.w - 8.0, 14.0);
                let col = if p.estado == estado_familiar::MUERTO {
                    ui::C_GRIS
                } else {
                    Color::from_rgba(190, 30, 30, 255)
                };
                self.ui.barra(
                    barra,
                    p.min_hp.max(0) as f32,
                    p.max_hp.max(1) as f32,
                    col,
                    &resumen_propio(p),
                );
            }
            if es_actual {
                self.ui.texto_caja(
                    "Elegido",
                    r(c.x, c.y + 2.0, c.w, 12.0),
                    ui::Alin::Centro,
                    9.0,
                    ui::C_TITULO,
                    true,
                    ui::Trazo::Plano,
                );
            }
            if self.ui.click && !self.ui.click_usado && c.contiene(self.ui.mouse) {
                self.ui.click_usado = true;
                v.sel = i;
            }
        }
        let filas = n.div_ceil(por_fila).max(1) as f32;
        let y0 = 26.0 + filas * (ch + 4.0) + 4.0;
        let Some(o) = t.opciones.get(v.sel) else {
            return;
        };
        let propio = t.propio(o.numero);
        let f = sub(a, 8.0, y0, a.w - 16.0, a.h - y0 - 40.0);
        self.ui.marco(f, &o.nombre);
        let mut y = f.y + 18.0;
        if let Some(p) = propio {
            let estado = match p.estado {
                estado_familiar::MUERTO => "incapacitado",
                estado_familiar::INVOCADO => "a tu lado",
                estado_familiar::INVOCANDO => "acudiendo",
                _ => "descansando",
            };
            let exp = if p.exp_siguiente > 0 {
                format!("{}/{}", p.exp, p.exp_siguiente)
            } else {
                "máxima".to_string()
            };
            let linea = format!(
                "{}: nivel {}, vida {}/{}, experiencia {exp}, {estado}.",
                p.nombre,
                p.nivel,
                p.min_hp.max(0),
                p.max_hp
            );
            let linea = self.ui.acortar(&linea, f.w - 20.0, 11.0);
            self.ui.texto_ex(&linea, f.x + 10.0, y, 11.0, BLACK, true);
            y += 15.0;
        }
        for l in renglones(&o.desc, 66) {
            self.ui.texto(&l, f.x + 10.0, y, 11.0, BLACK);
            y += 14.0;
        }
        if o.habilidades.is_empty() {
            self.ui.texto(
                "Sin hechizos: pelea cuerpo a cuerpo.",
                f.x + 10.0,
                y + 4.0,
                11.0,
                ui::C_GRIS,
            );
        } else {
            // Con los familiares propios, las mejoras al nivel de esa criatura.
            let nivel = propio
                .map(|p| p.nivel)
                .or_else(|| self.v.datos_familiar.as_ref().map(|d| d.nivel))
                .unwrap_or(1);
            self.dibujar_habilidades(
                &o.habilidades,
                nivel,
                r(f.x + 10.0, y + 4.0, f.w - 20.0, f.y + f.h - y - 8.0),
                true,
            );
        }
        let by = a.h - 32.0;
        let es_actual = o.numero == t.actual;
        let (texto, habilitado) = match (con_propios, es_actual) {
            (true, true) => ("Elegido", false),
            (true, false) => ("Elegir", true),
            (false, true) => ("Elegir (actual)", true),
            (false, false) => ("Elegir", true),
        };
        if self
            .ui
            .boton_ex(sub(a, a.w - 260.0, by, 120.0, 24.0), texto, habilitado)
        {
            // El servidor viejo sólo conoce `TIPO` (D-424 lo deja como alias de `ELEGIR`).
            let cmd = if con_propios { "ELEGIR" } else { "TIPO" };
            self.comando_extra(format!("FAMILIAR {cmd} {}", v.sel + 1));
            v.elegir = false;
        }
        if self
            .ui
            .boton(sub(a, a.w - 132.0, by, 120.0, 24.0), "Volver")
        {
            v.elegir = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn estado_del_panel() {
        let mut d = InfoFamiliar {
            estado: estado_familiar::RETIRADO,
            nombre: "Chispa".into(),
            tipo: "Elemental de fuego".into(),
            nivel: 3,
            exp: 50,
            exp_siguiente: 180,
            min_hp: 30,
            max_hp: 43,
            ..Default::default()
        };
        assert_eq!(botones_familiar(&d), (true, false));
        assert_eq!(textos_barras(&d), ("50/180".into(), "30/43".into()));
        d.estado = estado_familiar::INVOCADO;
        assert_eq!(botones_familiar(&d), (false, true));
        assert_eq!(texto_estado(&d), "A tu lado");
        d.estado = estado_familiar::INVOCANDO;
        assert_eq!(botones_familiar(&d), (false, false));
        d.estado = estado_familiar::MUERTO;
        d.min_hp = 0;
        assert_eq!(botones_familiar(&d), (false, false));
        assert!(texto_estado(&d).contains("Veterinaria"));
        d.nivel = 50;
        d.exp_siguiente = 0;
        assert_eq!(textos_barras(&d).0, "Nivel máximo");
        assert_eq!(botones_familiar(&InfoFamiliar::default()), (false, false));
        assert_eq!(
            renglones("uno dos tres cuatro", 8),
            vec!["uno dos", "tres", "cuatro"]
        );
    }

    #[test]
    fn aviso_sin_familiar_c197() {
        let t = TiposFamiliar::default();
        // Recién abierto y sin datos: esperando; después, que no llegaron.
        assert_eq!(
            aviso_sin_familiar(None, &t, 0.5, "Mago").map(|x| x.0),
            Some("Consultando a tu familiar...")
        );
        assert_eq!(
            aviso_sin_familiar(None, &t, ESPERA_DATOS + 1.0, "Mago").map(|x| x.0),
            Some("No hay datos del familiar.")
        );
        // Una clase sin familiar.
        let sin = InfoFamiliar::default();
        let (titulo, texto) = aviso_sin_familiar(Some(&sin), &t, 0.0, "Guerrero").unwrap();
        assert_eq!(titulo, "Sin familiar");
        assert!(
            texto.starts_with("Tu clase (Guerrero) no tiene familiar."),
            "{texto}"
        );
        assert!(aviso_sin_familiar(Some(&sin), &t, 0.0, "Mago")
            .unwrap()
            .1
            .starts_with("Tu personaje todavía"));
        // Con familiar: el panel de siempre.
        let con = InfoFamiliar {
            estado: estado_familiar::RETIRADO,
            ..Default::default()
        };
        assert_eq!(aviso_sin_familiar(Some(&con), &t, 0.0, "Mago"), None);
        // Con criaturas para elegir tampoco se tapa el panel.
        let t2 = TiposFamiliar {
            opciones: vec![OpcionFamiliar::default()],
            ..Default::default()
        };
        assert_eq!(aviso_sin_familiar(Some(&sin), &t2, 0.0, "Mago"), None);
    }

    #[test]
    fn habilidades_y_elegir() {
        let h = |nivel: u8| HabilidadFamiliar {
            nivel,
            nombre: format!("h{nivel}"),
            desc: String::new(),
        };
        let hs = [h(1), h(15), h(30), h(40), h(40)];
        use EstadoHabilidad::*;
        assert_eq!(
            estados_habilidades(&hs, 1),
            vec![Aprendida, Proxima, Bloqueada, Bloqueada, Bloqueada]
        );
        assert_eq!(
            estados_habilidades(&hs, 30),
            vec![Aprendida, Aprendida, Aprendida, Proxima, Proxima]
        );
        assert_eq!(estados_habilidades(&hs, 50), vec![Aprendida; 5]);
        let mut d = InfoFamiliar {
            estado: estado_familiar::RETIRADO,
            ..Default::default()
        };
        let mut t = TiposFamiliar {
            puede_elegir: true,
            actual: 128,
            opciones: vec![OpcionFamiliar {
                numero: 128,
                ..Default::default()
            }],
            ..Default::default()
        };
        assert!(puede_elegir(&d, &t));
        d.estado = estado_familiar::INVOCADO;
        assert!(!puede_elegir(&d, &t), "invocado no");
        d.estado = estado_familiar::RETIRADO;
        t.puede_elegir = false;
        assert!(!puede_elegir(&d, &t), "ya eligió");
        // D-424: con los familiares propios se elige siempre que haya más de uno (aunque esté
        // invocado: el servidor lo retira).
        let p = |tipo: i16, nivel: u8| FamiliarPropio {
            tipo,
            nivel,
            max_hp: 40,
            min_hp: 30,
            estado: estado_familiar::RETIRADO,
            ..Default::default()
        };
        t.fijar_propios(132, vec![p(128, 7), p(132, 1)]);
        assert_eq!(t.actual, 132);
        d.estado = estado_familiar::INVOCADO;
        assert!(puede_elegir(&d, &t));
        assert_eq!(t.propio(128).map(|x| x.nivel), Some(7));
        assert_eq!(resumen_propio(&p(128, 7)), "Nv 7 · 30/40");
        assert_eq!(
            resumen_propio(&FamiliarPropio {
                nivel: 3,
                estado: estado_familiar::MUERTO,
                ..Default::default()
            }),
            "Nv 3 · Incapacitado"
        );
        // `FamiliarTipos` no borra la lista.
        t.fijar_tipos(
            true,
            132,
            vec![OpcionFamiliar {
                numero: 128,
                ..Default::default()
            }],
        );
        assert_eq!(t.propios.len(), 2);
        t.fijar_propios(0, vec![p(128, 7)]);
        assert!(!puede_elegir(&d, &t), "una sola criatura");
        // Si no entran, las 3 últimas aprendidas y las que siguen.
        let hs: Vec<_> = (0..18u8)
            .map(|i| h(if i == 0 { 1 } else { i * 3 }))
            .collect();
        assert_eq!(ventana_lista(&estados_habilidades(&hs, 1), 6), 0..6);
        assert_eq!(ventana_lista(&estados_habilidades(&hs, 20), 6), 4..10);
        assert_eq!(ventana_lista(&estados_habilidades(&hs, 50), 6), 12..18);
        assert_eq!(ventana_lista(&estados_habilidades(&hs, 20), 40), 0..18);
    }
}

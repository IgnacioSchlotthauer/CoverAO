//! C-229: la ventana de títulos del battle (`/TITULOS`, el Heraldo de la base o el botón de
//! "Partidas"): cuándo termina la temporada, los títulos y colores propios y los que se compran, cómo
//! se ve el nombre con cada uno y el cambio de nombre. Todo sale de `PaqueteExtra::BattleVitrina`.

use crate::app::{AlConfirmar, App, Vid};
use crate::oscuro::{O_APAGADO, O_DORADO, O_TEXTO, O_TITULO};
use crate::ui::{r, Alin, OpcCampo, Trazo, R};
use ao_protocol::battle::{articulo, aura as marca, miles, Articulo};
use ao_protocol::PaqueteExtra;
use macroquad::prelude::*;

const FILA: f32 = 24.0;

/// La ventana abierta. Vacía hasta que contesta el servidor.
#[derive(Debug, Clone, Default)]
pub struct VTitulos {
    pub temporada: Vec<String>,
    pub articulos: Vec<Articulo>,
    pub cambio_nombre: i32,
    /// Nombre nuevo que se está escribiendo.
    nuevo: String,
    scroll: [usize; 2],
}

/// Qué hace el botón de un artículo: texto, comando y pregunta antes de mandarlo.
pub fn accion(a: &Articulo) -> (String, String, Option<String>) {
    let (cmd, que) = match a.tipo {
        articulo::TITULO => ("TITULO", "el título"),
        articulo::AURA => ("AURA", "el aura"),
        _ => ("COLOR", "el color"),
    };
    match a.estado {
        articulo::PUESTO => ("Sacarme".into(), format!("{cmd} NADA"), None),
        articulo::PROPIO => ("Ponerme".into(), format!("{cmd} {}", a.nombre), None),
        _ => (
            miles(a.precio),
            format!("TITULOS COMPRAR {cmd} {}", a.nombre),
            Some(format!("¿Comprar {que} {} por {} monedas?", a.nombre, miles(a.precio))),
        ),
    }
}

/// `[0; 3]` = el color de siempre.
pub fn color_de(rgb: [u8; 3]) -> Option<Color> {
    (rgb != [0; 3]).then(|| Color::from_rgba(rgb[0], rgb[1], rgb[2], 255))
}

impl App {
    /// Abre la ventana (o la cierra, si ya estaba) y pide lo que va adentro.
    pub fn abrir_titulos(&mut self) {
        if self.v.titulos.take().is_none() {
            self.v.titulos = Some(VTitulos::default());
            self.comando_extra("TITULOS VER");
        }
    }

    pub fn recibir_vitrina(&mut self, p: PaqueteExtra) {
        let PaqueteExtra::BattleVitrina { abrir, nombre, cambio_nombre, temporada, articulos } = p else { return };
        // Después de `/CAMBIARNOMBRE` es otro.
        self.user.nombre = nombre;
        if abrir && self.v.titulos.is_none() {
            self.v.titulos = Some(VTitulos::default());
            self.v.al_frente(Vid::Titulos);
        }
        if let Some(v) = self.v.titulos.as_mut() {
            if v.nuevo.eq_ignore_ascii_case(&self.user.nombre) {
                v.nuevo.clear();
            }
            (v.cambio_nombre, v.temporada, v.articulos) = (cambio_nombre, temporada, articulos);
        }
    }

    pub fn v_titulos(&mut self) {
        let Some(mut v) = self.v.titulos.take() else { return };
        let a = r(80.0, 52.0, 640.0, 494.0);
        let (cerrar, y0) = self.ventana_oscura(a, "Títulos y nombre");
        let (x0, ancho) = (a.x + 18.0, a.w - 36.0);
        let mut y = y0;
        if v.temporada.is_empty() {
            self.ti_texto("Buscando tus títulos...", r(x0, y, ancho, 18.0), O_APAGADO, Alin::Centro);
        }
        for (i, t) in v.temporada.iter().enumerate() {
            for l in self.ui.envolver(t, ancho, 12.0) {
                self.ti_texto(&l, r(x0, y, ancho, 16.0), if i == 0 { O_TITULO } else { O_TEXTO }, Alin::Izq);
                y += 16.0;
            }
            y += 3.0;
        }
        y += 6.0;
        // Las dos listas, hasta donde empieza lo del nombre.
        let abajo = a.y + a.h - 96.0;
        let w = (ancho - 14.0) / 2.0;
        // Cómo queda el nombre: con lo puesto o con lo que está debajo del puntero.
        let puesto = |tipo: u8| v.articulos.iter().find(|x| x.tipo == tipo && x.estado == articulo::PUESTO).cloned();
        let mut muestra = [puesto(articulo::TITULO), puesto(articulo::COLOR)];
        let mut aura = puesto(articulo::AURA);
        for (k, titulo) in ["Títulos", "Auras y color del nombre"].into_iter().enumerate() {
            let x = x0 + k as f32 * (w + 14.0);
            self.etiqueta_oscura(titulo, x, y);
            let caja = r(x, y + 18.0, w, abajo - y - 18.0);
            let suyos: Vec<Articulo> = v.articulos.iter().filter(|x| usize::from(x.tipo != articulo::TITULO) == k).cloned().collect();
            for (i, f) in self.sb_filas(caja, suyos.len(), FILA, &mut v.scroll[k]) {
                if f.contiene(self.ui.mouse) {
                    self.ui.rect(f, Color::new(1.0, 0.9, 0.6, 0.07));
                    let cual = if suyos[i].tipo == articulo::AURA { &mut aura } else { &mut muestra[k] };
                    *cual = Some(suyos[i].clone());
                }
                self.ti_articulo(f, &suyos[i]);
            }
        }

        // El nombre: cómo se ve y cambiarlo.
        let base = r(x0, abajo + 10.0, w, 66.0);
        self.ui.rect(base, Color::new(0.16, 0.2, 0.12, 0.9));
        self.ui.borde(base, O_DORADO);
        // El aura, detrás.
        let marca = match aura.as_ref().map(|a| a.nombre.as_str()) {
            Some("Aura de oro") => marca::ORO,
            Some("Aura de plata") => marca::PLATA,
            Some("Aura de bronce") => marca::BRONCE,
            Some(_) => marca::SEMANA,
            None => marca::NINGUNA,
        };
        if let Some((g, c)) = crate::mundo::aura_battle(marca, get_time()) {
            self.ui.recortar(Some(base));
            self.r.dibujar_grh_aditivo(g, 0, base.x + base.w / 2.0 - 16.0, base.y + 65.0, c, true);
            self.ui.recortar(None);
        }
        let color = muestra[1].as_ref().and_then(|c| color_de(c.rgb)).unwrap_or(WHITE);
        let nombre = self.user.nombre.clone();
        self.ui.texto_caja(&nombre, r(base.x, base.y + 14.0, base.w, 18.0), Alin::Centro, 14.0, color, true, Trazo::Contorno);
        if let Some(t) = &muestra[0] {
            let t = format!("<{}>", t.nombre);
            self.ui.texto_caja(&t, r(base.x, base.y + 32.0, base.w, 18.0), Alin::Centro, 12.0, color, false, Trazo::Contorno);
        }
        let x = x0 + w + 14.0;
        self.etiqueta_oscura("Cambiar el nombre", x, abajo + 10.0);
        let o = OpcCampo { clave: false, max: 20, solo_numeros: false };
        self.ui.campo("titulos.nombre", r(x, abajo + 29.0, w - 104.0, 22.0), &mut v.nuevo, o);
        let hay = v.cambio_nombre > 0 && !v.nuevo.trim().is_empty() && self.battle.barra.monedas >= v.cambio_nombre;
        if self.ui.boton_oscuro(r(x + w - 98.0, abajo + 28.0, 98.0, 24.0), &miles(v.cambio_nombre), hay) {
            self.son.wav_nombre("click", 0);
            let n = v.nuevo.trim().to_string();
            let t = format!("¿Llamarte {n} por {} monedas? Tu nombre de ahora queda libre para otro.", miles(v.cambio_nombre));
            self.v.confirmar = Some((t, AlConfirmar::Extra(format!("CAMBIARNOMBRE {n}"))));
        }
        self.ti_texto("Sólo letras y espacios. Se cambia en la base.", r(x, abajo + 58.0, w, 16.0), O_APAGADO, Alin::Izq);

        self.fin_oscuro();
        if cerrar || self.ui.escape {
            self.ui.escape = false;
            return;
        }
        self.v.titulos = Some(v);
    }

    fn ti_articulo(&mut self, f: R, a: &Articulo) {
        let color = match a.estado {
            _ if a.tipo != articulo::TITULO => color_de(a.rgb).unwrap_or(WHITE),
            articulo::EN_VENTA => O_APAGADO,
            _ => O_TEXTO,
        };
        let (texto, cmd, pregunta) = accion(a);
        let puede = a.estado != articulo::EN_VENTA || self.battle.barra.monedas >= a.precio;
        let b = r(f.x + f.w - 84.0, f.y + 2.0, 80.0, FILA - 4.0);
        let hasta = b.x - f.x - 14.0;
        self.ti_texto(&self.ui.acortar(&a.nombre, hasta, 12.0), r(f.x + 8.0, f.y, hasta, FILA), color, Alin::Izq);
        if a.estado == articulo::PUESTO {
            self.ui.rect(r(f.x + 1.0, f.y + 4.0, 3.0, FILA - 8.0), O_TITULO);
        }
        if pregunta.is_some() {
            let t = if puede { "Comprarlo, en monedas." } else { "Todavía no te alcanzan las monedas." };
            self.ui.ayuda_si(b, t);
        }
        if self.ui.boton_oscuro(b, &texto, puede) {
            self.son.wav_nombre("click", 0);
            match pregunta {
                Some(t) => self.v.confirmar = Some((t, AlConfirmar::Extra(cmd))),
                None => self.comando_extra(cmd),
            }
        }
    }

    fn ti_texto(&self, s: &str, a: R, c: Color, al: Alin) {
        self.ui.texto_caja(s, a, al, 12.0, c, false, Trazo::Sombra);
    }
}

/// `titulos` de la demostración: datos de mentira.
pub fn demo(app: &mut App) {
    use articulo::*;
    app.battle.activo = true;
    app.battle.barra.monedas = 1650;
    let a = |tipo, nombre: &str, precio, estado, rgb| Articulo { tipo, nombre: nombre.into(), precio, estado, rgb };
    let nombre = app.user.nombre.clone();
    app.recibir_vitrina(PaqueteExtra::BattleVitrina {
        abrir: true,
        nombre,
        cambio_nombre: 3000,
        temporada: vec![
            "Temporada 2: empezó el 22/02/2027 y termina en 5 semanas, el lunes 19/04/2027 a las 6.".into(),
            "Se llevan un título los tres primeros en muertes (con 50 o más) y en el Elo de cada arena, y el mejor de cada clase. Al terminar no se pierde el personaje, ni el equipo, ni las monedas.".into(),
            "La temporada 1 terminó el 22/02/2027. Gran verdugo T1: Rustico. Campeón 1v1 T1: Pepe. Campeón 2v2 T1: Morgolock.".into(),
        ],
        articulos: vec![
            a(TITULO, "Gran verdugo T1", 0, PUESTO, [0; 3]),
            a(TITULO, "Mejor Guerrero T1", 0, PROPIO, [0; 3]),
            a(TITULO, "Verdugo", 500, EN_VENTA, [0; 3]),
            a(TITULO, "Implacable", 800, EN_VENTA, [0; 3]),
            a(TITULO, "Inquebrantable", 1200, EN_VENTA, [0; 3]),
            a(TITULO, "Cazador de cabezas", 2000, EN_VENTA, [0; 3]),
            a(AURA, "Aura de oro", 0, PUESTO, [255, 200, 60]),
            a(AURA, "Aura de la semana", 0, PROPIO, [195, 130, 255]),
            a(COLOR, "Campeón", 0, PUESTO, [255, 205, 60]),
            a(COLOR, "Celeste", 1500, PROPIO, [120, 200, 255]),
            a(COLOR, "Esmeralda", 1500, EN_VENTA, [90, 225, 160]),
            a(COLOR, "Violeta", 1500, EN_VENTA, [190, 140, 255]),
            a(COLOR, "Coral", 1500, EN_VENTA, [255, 140, 120]),
            a(COLOR, "Rosa", 1500, EN_VENTA, [255, 150, 215]),
        ],
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn botones() {
        let a = |tipo, estado| Articulo { tipo, nombre: "Cazador de cabezas".into(), precio: 2000, estado, rgb: [0; 3] };
        let (t, c, p) = accion(&a(articulo::TITULO, articulo::EN_VENTA));
        assert_eq!((t.as_str(), c.as_str()), ("2.000", "TITULOS COMPRAR TITULO Cazador de cabezas"));
        assert_eq!(p.as_deref(), Some("¿Comprar el título Cazador de cabezas por 2.000 monedas?"));
        assert_eq!(accion(&a(articulo::COLOR, articulo::PROPIO)), ("Ponerme".into(), "COLOR Cazador de cabezas".into(), None));
        assert_eq!(accion(&a(articulo::TITULO, articulo::PUESTO)).1, "TITULO NADA");
        assert_eq!(accion(&a(articulo::AURA, articulo::PUESTO)).1, "AURA NADA");
        assert_eq!(color_de([0; 3]), None);
    }
}

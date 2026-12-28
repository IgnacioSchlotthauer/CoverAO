//! C-224: la ventana de Ranking del battle (`/RANKING`, el botón del menú o el cronista de la
//! base). Una solapa por tabla, los períodos que tiene cada una, el filtro por clase y la fila
//! propia siempre a la vista. Las tablas y lo que se puede elegir salen de
//! [`ao_protocol::battle`]; los números, del servidor (`PaqueteExtra::BattleRanking`).

use crate::app::{nombre_clase, nombre_raza, App, Vid, CLASES};
use crate::battle::clase_de_pelea;
use crate::oscuro::{O_APAGADO, O_DORADO, O_TEXTO, O_TITULO};
use crate::ui::{self, r, Alin, Trazo, R};
use ao_protocol::battle::{centesimas, FilaRanking, Periodo, Tabla};
use ao_protocol::PaqueteExtra;
use macroquad::prelude::*;

/// Con la ventana abierta se vuelve a pedir la tabla cada tantos segundos.
const REFRESCO: f64 = 15.0;
/// Alto de cada fila.
const FILA: f32 = 17.0;

/// Lo que mandó el servidor.
#[derive(Debug, Clone, PartialEq)]
pub struct Datos {
    pub tabla: Tabla,
    pub periodo: Periodo,
    pub clase: u8,
    pub temporada: i16,
    pub minimo: i16,
    pub filas: Vec<FilaRanking>,
    pub propia: Option<FilaRanking>,
}

/// La ventana abierta: lo elegido y, cuando llega, la tabla.
#[derive(Debug, Clone)]
pub struct VRanking {
    pub tabla: Tabla,
    pub periodo: Periodo,
    /// 0 = todas.
    pub clase: u8,
    pub datos: Option<Datos>,
    pub scroll: usize,
    /// El desplegable de clases está abierto.
    abierto: bool,
    scroll_clases: usize,
    /// Cuándo se pidió la tabla por última vez.
    pedido: f64,
}

impl VRanking {
    fn nueva() -> Self {
        Self {
            tabla: Tabla::Muertes,
            periodo: Periodo::Dia,
            clase: 0,
            datos: None,
            scroll: 0,
            abierto: false,
            scroll_clases: 0,
            pedido: f64::MIN,
        }
    }

    /// Cambia de tabla: el período sigue si la nueva lo tiene, y la clase si se puede filtrar.
    fn elegir_tabla(&mut self, t: Tabla) {
        self.tabla = t;
        if !t.periodos().contains(&self.periodo) {
            self.periodo = t.periodos()[0];
        }
        if !t.por_clase() {
            self.clase = 0;
        }
        self.cambio();
    }

    fn cambio(&mut self) {
        self.scroll = 0;
        self.abierto = false;
        self.pedido = f64::MIN;
    }

    /// La tabla que llegó, si es la elegida.
    fn al_dia(&self) -> Option<&Datos> {
        self.datos.as_ref().filter(|d| (d.tabla, d.periodo, d.clase) == (self.tabla, self.periodo, self.clase))
    }

    fn comando(&self) -> String {
        format!("RANKING {} {} {}", self.tabla.clave(), self.periodo.clave(), self.clase)
    }
}

/// El paquete como lo usa la ventana (`None`: una tabla que este cliente no conoce).
pub fn datos(p: PaqueteExtra) -> Option<Datos> {
    let PaqueteExtra::BattleRanking { tabla, periodo, clase, temporada, minimo, filas, propia } = p else { return None };
    Some(Datos { tabla: Tabla::de(tabla)?, periodo: Periodo::de(periodo)?, clase, temporada, minimo, filas, propia })
}

/// Clases del desplegable: "Todas" y las que pelean, por orden alfabético: `(número, nombre)`.
pub fn clases() -> Vec<(u8, String)> {
    let mut v: Vec<(u8, String)> =
        (0..CLASES.len()).filter(|c| clase_de_pelea(*c)).map(|c| (c as u8 + 1, CLASES[c].to_string())).collect();
    v.sort_by(|a, b| a.1.cmp(&b.1));
    v.insert(0, (0, "Todas las clases".into()));
    v
}

/// El nombre de la solapa. Con `match`: si se agrega una tabla sin nombre no compila (C-261: con la
/// lista de nueve, la décima cerraba el juego al abrir la ventana).
fn corto(t: Tabla) -> &'static str {
    match t {
        Tabla::Muertes => "Muertes",
        Tabla::Kd => "K/D",
        Tabla::Racha => "Racha",
        Tabla::Curacion => "Curación",
        Tabla::Monedas => "Monedas",
        Tabla::Elo1 => "1 vs 1",
        Tabla::Elo2 => "2 vs 2",
        Tabla::Equipos => "Equipos",
        Tabla::Eventos => "Eventos",
        Tabla::Torneos => "Torneos",
    }
}

/// Lo que se lee abajo de la fila propia.
pub fn nota(d: &Datos) -> String {
    let Some(f) = &d.propia else { return "El staff no participa del ranking.".into() };
    if f.puesto > 0 {
        return match d.tabla {
            Tabla::Kd => format!("Entran los que tienen {} muertes o más en el período.", d.minimo),
            Tabla::Curacion => "Cuenta la vida que les curás a otros en la pelea.".into(),
            Tabla::Elo1 | Tabla::Elo2 => format!("Entran los que jugaron {} partidas o más en la temporada.", d.minimo),
            Tabla::Equipos => "Cuentan las batallas por equipos ganadas.".into(),
            Tabla::Eventos => "Cuentan las batallas por la bandera y por la colina ganadas.".into(),
            Tabla::Monedas => "Cuentan las monedas ganadas peleando, no las de vender equipo.".into(),
            _ => "Si dos empatan, va primero el que murió menos veces.".into(),
        };
    }
    if d.clase != 0 && d.clase != f.clase {
        return format!("Tu clase es {}: no entrás en esta tabla.", nombre_clase(f.clase));
    }
    match d.tabla {
        Tabla::Kd => format!("Para entrar hacen falta {} muertes en el período: llevás {}.", d.minimo, f.muertes),
        Tabla::Elo1 | Tabla::Elo2 => {
            format!("Para entrar hacen falta {} partidas en la temporada: jugaste {}.", d.minimo, f.asistencias)
        }
        _ => "Todavía no entraste en esta tabla.".into(),
    }
}

/// Oro, plata y bronce.
fn color_puesto(p: u16) -> Color {
    match p {
        1 => Color::from_rgba(255, 215, 80, 255),
        2 => Color::from_rgba(215, 220, 230, 255),
        3 => Color::from_rgba(225, 150, 90, 255),
        _ => O_APAGADO,
    }
}

impl App {
    /// Abre (o cierra, si ya estaba) el ranking.
    pub fn abrir_ranking(&mut self) {
        if self.v.ranking.take().is_none() {
            self.v.ranking = Some(VRanking::nueva());
        }
    }

    /// Llegó una tabla. Sin la ventana abierta (el cronista de la base) la abre con ella.
    pub fn recibir_ranking(&mut self, p: PaqueteExtra) {
        let Some(d) = datos(p) else { return };
        match self.v.ranking.as_mut() {
            Some(v) => v.datos = Some(d),
            None => {
                let mut v = VRanking::nueva();
                (v.tabla, v.periodo, v.clase, v.pedido) = (d.tabla, d.periodo, d.clase, get_time());
                v.datos = Some(d);
                self.v.ranking = Some(v);
                self.v.al_frente(Vid::Ranking);
            }
        }
    }

    pub fn v_ranking(&mut self) {
        let Some(mut v) = self.v.ranking.take() else { return };
        let ahora = get_time();
        if ahora - v.pedido > REFRESCO {
            v.pedido = ahora;
            self.comando_extra(v.comando());
        }
        let a = r(60.0, 26.0, 680.0, 548.0);
        let (cerrar, y0) = self.ventana_oscura(a, "Ranking del Battle");
        let combo = r(a.x + a.w - 18.0 - 190.0, y0 + 36.0, 190.0, 22.0);
        let clases = clases();
        let lista = r(combo.x, combo.y + combo.h, combo.w, clases.len() as f32 * 17.0 + 4.0);
        // Con el desplegable abierto, la tabla de abajo no recibe ni el clic ni la ruedita.
        let (click, rueda) = (self.ui.click, self.ui.rueda);
        let sobre_lista = v.abierto && lista.contiene(self.ui.mouse);
        if sobre_lista {
            self.ui.click = false;
            self.ui.rueda = 0.0;
        }
        self.rk_cuerpo(a, y0, combo, &clases, &mut v);
        if sobre_lista {
            self.ui.click = click;
            self.ui.rueda = rueda;
        }
        if v.abierto {
            self.rk_desplegado(lista, combo, &clases, &mut v);
        }
        self.fin_oscuro();
        if self.ui.escape && v.abierto {
            self.ui.escape = false;
            v.abierto = false;
        }
        if cerrar || self.ui.escape {
            self.ui.escape = false;
            return;
        }
        self.v.ranking = Some(v);
    }

    fn rk_cuerpo(&mut self, a: R, y0: f32, combo: R, clases: &[(u8, String)], v: &mut VRanking) {
        let x0 = a.x + 18.0;
        let ancho = a.w - 36.0;
        let mut y = y0;
        // Tablas.
        let n = Tabla::TODAS.len() as f32;
        let sw = ((ancho - (n - 1.0) * 6.0) / n).floor();
        for (i, t) in Tabla::TODAS.into_iter().enumerate() {
            if self.rk_solapa(r(x0 + i as f32 * (sw + 6.0), y, sw, 24.0), corto(t), v.tabla == t) {
                v.elegir_tabla(t);
            }
        }
        y += 36.0;
        // Períodos y clase.
        for (i, p) in v.tabla.periodos().iter().enumerate() {
            if self.rk_solapa(r(x0 + i as f32 * 96.0, y, 90.0, 22.0), p.nombre(), v.periodo == *p) {
                v.periodo = *p;
                v.cambio();
            }
        }
        if v.tabla.por_clase() {
            let t = clases.iter().find(|c| c.0 == v.clase).map_or("Todas las clases", |c| c.1.as_str());
            if self.gm_combo(combo, t, v.abierto) {
                v.abierto = !v.abierto;
                self.son.wav_nombre("click", 0);
            }
        }
        y += 34.0;

        // Encabezado y filas.
        let cols = v.tabla.columnas();
        let cw = 62.0;
        let x_num = x0 + ancho - 14.0 - cols.len() as f32 * cw;
        let medidas = [(x0 + 34.0, 168.0), (x0 + 206.0, 86.0), (x0 + 294.0, 70.0), (x0 + 338.0, 50.0)];
        for (t, (x, w)) in ["Personaje", "Clase", "Raza", "Equipo"].into_iter().zip(medidas) {
            self.rk_texto(t, x, y, w, O_TITULO, if t == "Equipo" { Alin::Der } else { Alin::Izq });
        }
        self.ui.ayuda_si(r(medidas[3].0, y, 50.0, 16.0), "Poder de equipo: 0 con lo de tienda, 4 con todo el Sacro IV.");
        for (i, c) in cols.iter().enumerate() {
            self.rk_texto(c, x_num + i as f32 * cw, y, cw, O_TITULO, Alin::Der);
        }
        y += 18.0;
        let caja = r(x0, y, ancho, 20.0 * FILA + 4.0);
        let d = v.al_dia().cloned();
        let filas = d.as_ref().map_or(&[][..], |d| &d.filas);
        let cajas = self.sb_filas(caja, filas.len(), FILA, &mut v.scroll);
        let yo = self.user.nombre.clone();
        let dibujar = |app: &mut App, f: &FilaRanking, c: R| {
            let mio = f.nombre.eq_ignore_ascii_case(&yo);
            let col = if mio { Color::from_rgba(255, 225, 90, 255) } else { O_TEXTO };
            let puesto = if f.puesto > 0 { format!("{}", f.puesto) } else { "—".into() };
            app.rk_texto(&puesto, c.x, c.y, 26.0, color_puesto(f.puesto), Alin::Der);
            let textos = [f.nombre.as_str(), nombre_clase(f.clase), nombre_raza(f.raza), &centesimas(f.pe as i32)];
            for (i, (t, (x, w))) in textos.into_iter().zip(medidas).enumerate() {
                let al = if i == 3 { Alin::Der } else { Alin::Izq };
                app.rk_texto(t, x, c.y, w, if i == 0 { col } else { O_APAGADO }, al);
            }
            for (i, t) in cols.iter().enumerate() {
                let c2 = if i == 0 { O_TITULO } else { col };
                app.rk_texto(&v.tabla.celda(f, t), x_num + i as f32 * cw, c.y, cw, c2, Alin::Der);
            }
        };
        for (i, c) in cajas {
            if filas[i].nombre.eq_ignore_ascii_case(&self.user.nombre) {
                self.ui.rect(c, ui::C_SELEC);
            } else if i % 2 == 1 {
                self.ui.rect(c, Color::new(1.0, 0.9, 0.6, 0.04));
            }
            dibujar(self, &filas[i], c);
        }
        let vacia = match &d {
            None => Some("Buscando la tabla..."),
            Some(d) if d.filas.is_empty() => Some("Todavía no hay nadie en esta tabla. ¡Podés ser el primero!"),
            _ => None,
        };
        if let Some(t) = vacia {
            self.ui.texto_caja(t, caja, Alin::Centro, 13.0, O_APAGADO, false, Trazo::Sombra);
        }
        y += caja.h + 8.0;

        // La fila propia y su nota.
        let mia = r(x0, y, ancho, FILA + 6.0);
        self.ui.rect(mia, Color::new(0.0, 0.0, 0.0, 0.55));
        self.ui.borde(mia, O_DORADO);
        if let Some(d) = &d {
            if let Some(f) = &d.propia {
                dibujar(self, f, r(mia.x + 2.0, mia.y + 3.0, mia.w - 10.0, FILA));
            }
            self.rk_texto(&nota(d), x0, y + 28.0, ancho - 190.0, O_APAGADO, Alin::Izq);
            let t = match d.periodo {
                Periodo::Dia => "El día empieza a las 6".to_string(),
                Periodo::Semana => "La semana empieza el lunes a las 6".to_string(),
                Periodo::Temporada => format!("Temporada {}", d.temporada),
                Periodo::Total => "Desde que se creó el personaje".to_string(),
            };
            self.rk_texto(&t, x0 + ancho - 220.0, y + 28.0, 220.0, O_APAGADO, Alin::Der);
        }
    }

    /// Botón de solapa, con la raya de "elegida".
    pub(crate) fn rk_solapa(&mut self, c: R, t: &str, elegida: bool) -> bool {
        let toco = self.ui.boton_oscuro(c, t, true) && !elegida;
        if elegida {
            self.ui.rect(r(c.x + 3.0, c.y + c.h + 2.0, c.w - 6.0, 2.0), O_TITULO);
        }
        if toco {
            self.son.wav_nombre("click", 0);
        }
        toco
    }

    fn rk_texto(&self, s: &str, x: f32, y: f32, w: f32, c: Color, al: Alin) {
        let t = self.ui.acortar(s, w, 12.0);
        self.ui.texto_caja(&t, r(x, y, w, FILA), al, 12.0, c, false, Trazo::Sombra);
    }

    /// Las clases, encima de la tabla.
    fn rk_desplegado(&mut self, caja: R, combo: R, clases: &[(u8, String)], v: &mut VRanking) {
        self.ui.rect(caja, Color::new(0.05, 0.04, 0.03, 1.0));
        self.ui.borde(caja, O_DORADO);
        let items: Vec<String> = clases.iter().map(|c| c.1.clone()).collect();
        let sel = clases.iter().position(|c| c.0 == v.clase);
        if let Some((i, _)) = self.ui.lista(caja, &items, sel, &mut v.scroll_clases, 17.0) {
            v.clase = clases[i].0;
            v.cambio();
        } else if self.ui.click && !caja.contiene(self.ui.mouse) && !combo.contiene(self.ui.mouse) {
            v.abierto = false;
        }
    }
}

/// `/PROBARVENTANA RANKING [tabla]` y la demostración: una tabla de mentira.
pub fn demo(app: &mut App, arg: &str) {
    let tabla = Tabla::de(arg.trim().parse().unwrap_or(0)).unwrap_or(Tabla::Muertes);
    let fila = |i: u16| FilaRanking {
        puesto: i,
        nombre: if i == 4 { app.user.nombre.clone() } else { format!("Personaje {i}") },
        clase: [3, 2, 1, 9, 10, 17][i as usize % 6],
        raza: i as u8 % 6 + 1,
        pe: 400 - i * 13,
        valor: 3000 / i as i32,
        muertes: 300 / i as i32,
        recibidas: 20 + i as i32,
        asistencias: 60 / i as i32,
    };
    app.battle.activo = true;
    let mut v = VRanking::nueva();
    v.elegir_tabla(tabla);
    v.pedido = f64::MAX;
    let filas: Vec<FilaRanking> = (1..=20).map(fila).collect();
    v.datos = Some(Datos {
        tabla,
        periodo: v.periodo,
        clase: 0,
        temporada: 1,
        minimo: 50,
        propia: Some(filas[3].clone()),
        filas,
    });
    app.v.ranking = Some(v);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// C-261: con diez tablas y nueve nombres, abrir la ventana cerraba el juego.
    #[test]
    fn todas_las_tablas_tienen_nombre() {
        let mut vistos = std::collections::HashSet::new();
        for t in Tabla::TODAS {
            assert!(!corto(t).is_empty() && vistos.insert(corto(t)), "{t:?}");
        }
    }

    #[test]
    fn elegir() {
        let mut v = VRanking::nueva();
        v.clase = 2;
        assert_eq!(v.comando(), "RANKING MUERTES DIA 2");
        v.elegir_tabla(Tabla::Kd);
        assert_eq!(v.comando(), "RANKING KD SEMANA 2", "no hay K/D del día");
        v.periodo = Periodo::Temporada;
        v.elegir_tabla(Tabla::Racha);
        assert_eq!(v.comando(), "RANKING RACHA TEMPORADA 0", "la racha no se filtra por clase");
        v.elegir_tabla(Tabla::Monedas);
        assert_eq!(v.comando(), "RANKING MONEDAS SEMANA 0");
    }

    #[test]
    fn lista_de_clases() {
        let c = clases();
        assert_eq!(c.len(), 13);
        assert_eq!((c[0].0, c[1].1.as_str()), (0, "Asesino"));
        assert!(c.iter().any(|x| *x == (2, "Mago".into())));
    }

    #[test]
    fn notas() {
        let p = |tabla: u8, clase: u8, propia| {
            datos(PaqueteExtra::BattleRanking { tabla, periodo: 1, clase, temporada: 1, minimo: 50, filas: vec![], propia }).unwrap()
        };
        let yo = |puesto| Some(FilaRanking { puesto, clase: 3, muertes: 12, ..Default::default() });
        assert_eq!(nota(&p(1, 0, yo(0))), "Para entrar hacen falta 50 muertes en el período: llevás 12.");
        assert_eq!(nota(&p(0, 2, yo(0))), "Tu clase es Guerrero: no entrás en esta tabla.");
        assert_eq!(nota(&p(0, 3, yo(0))), "Todavía no entraste en esta tabla.");
        assert_eq!(nota(&p(0, 0, None)), "El staff no participa del ranking.");
        assert!(nota(&p(1, 0, yo(7))).contains("50 muertes"));
        let elo = PaqueteExtra::BattleRanking {
            tabla: Tabla::Elo1 as u8,
            periodo: 1,
            clase: 0,
            temporada: 1,
            minimo: 10,
            filas: vec![],
            propia: Some(FilaRanking { asistencias: 4, ..Default::default() }),
        };
        assert_eq!(nota(&datos(elo).unwrap()), "Para entrar hacen falta 10 partidas en la temporada: jugaste 4.");
        assert!(datos(PaqueteExtra::ModoBattle).is_none());
        let rara = PaqueteExtra::BattleRanking { tabla: 10, periodo: 1, clase: 0, temporada: 1, minimo: 0, filas: vec![], propia: None };
        assert!(datos(rara).is_none(), "una tabla de un servidor más nuevo");
    }
}

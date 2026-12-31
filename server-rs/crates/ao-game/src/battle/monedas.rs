//! Cuánto paga cada muerte (PLAN-BATTLEMAP 4.2 y 4.4). Son cuentas puras: no miran el mundo.

use super::marca::por_cortar;
use ao_data::battle::{TablaAbuso, TablaMonedas};

/// Lo que hay que saber de una muerte para pagarla.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Muerte {
    pub pe_asesino: f64,
    pub pe_victima: f64,
    /// Veces que ya mató a la misma víctima en los últimos `misma_victima_min` minutos.
    pub previas: usize,
    /// Misma cuenta o misma IP.
    pub mismo_origen: bool,
    /// Rachas de los dos justo antes de esta muerte.
    pub racha_asesino: i32,
    pub racha_victima: i32,
    /// La víctima era el último que lo mató, hace poco.
    pub venganza: bool,
    pub primera_sangre: bool,
    /// La víctima acababa de aparecer.
    pub recien_aparecido: bool,
    /// La víctima tiene poco tiempo de juego.
    pub nuevo: bool,
    /// Se dejó matar, o se turna para morir con el que la mató.
    pub pasiva: bool,
    pub intercambio: bool,
    /// Un GM congeló al que mató.
    pub congelado: bool,
}

/// Resultado: qué suma y por qué.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Pago {
    /// Vale para las estadísticas de los dos.
    pub cuenta: bool,
    /// Paga monedas y suma a la racha.
    pub paga: bool,
    pub racha: i32,
    /// `(concepto, monedas)`. Lo que no paga trae un solo concepto con 0.
    pub partes: Vec<(String, i32)>,
    /// Por qué la base fue más baja, para el que cobra y el registro.
    pub notas: Vec<&'static str>,
}

impl Pago {
    pub fn total(&self) -> i32 {
        self.partes.iter().map(|p| p.1).sum()
    }

    /// Los conceptos que no son la base, para el aviso: `cortó una racha de 6, venganza`.
    pub fn motivo(&self) -> String {
        let v: Vec<&str> = self.partes.iter().filter(|p| p.0 != BASE).map(|p| p.0.as_str()).collect();
        v.join(", ")
    }

    /// Para el registro: `muerte 12, cortó una racha de 6 12`.
    pub fn detalle(&self) -> String {
        let partes: Vec<String> = self.partes.iter().map(|(c, n)| format!("{c} {n}")).collect();
        let notas = if self.notas.is_empty() { String::new() } else { format!(" [{}]", self.notas.join(", ")) };
        partes.join(", ") + &notas
    }
}

const BASE: &str = "muerte";
/// Motivo que sólo ve el congelado, no todos.
pub const CONGELADO: &str = "tu personaje está congelado";

/// Multiplicador por la diferencia de equipo, en %.
pub fn equipo_pct(t: &TablaMonedas, asesino: f64, victima: f64) -> f64 {
    let dif = victima - asesino;
    if dif >= 0.0 {
        100.0 + (dif * t.equipo_mas_pct as f64).min(t.equipo_mas_tope as f64)
    } else {
        100.0 - (-dif * t.equipo_menos_pct as f64).min(t.equipo_menos_tope as f64)
    }
}

/// % que rinde la muerte (o la asistencia) número `previas + 1` contra la misma víctima.
pub fn rendimiento_pct(a: &TablaAbuso, previas: usize) -> i32 {
    a.misma_victima_pct.get(previas).or(a.misma_victima_pct.last()).copied().unwrap_or(100)
}

/// Lo que cobra el que dio el golpe final.
pub fn por_muerte(t: &TablaMonedas, a: &TablaAbuso, m: &Muerte) -> Pago {
    let no_paga = |cuenta: bool, motivo: &str| Pago {
        cuenta,
        paga: false,
        racha: m.racha_asesino,
        partes: vec![(motivo.to_string(), 0)],
        notas: Vec::new(),
    };
    if m.congelado {
        return no_paga(false, CONGELADO);
    }
    if m.mismo_origen {
        return no_paga(false, "misma cuenta o conexión");
    }
    if m.intercambio {
        return no_paga(true, "intercambio de muertes");
    }
    if m.pasiva {
        return no_paga(true, "víctima pasiva");
    }
    let rinde = rendimiento_pct(a, m.previas);
    if rinde <= 0 {
        return no_paga(true, "misma víctima");
    }
    let mut base = t.base as f64 * equipo_pct(t, m.pe_asesino, m.pe_victima) / 100.0 * rinde as f64 / 100.0;
    let mut notas = Vec::new();
    for (si, pct, nota) in [
        (m.recien_aparecido, t.recien_aparecido_pct, "recién aparecido"),
        (m.nuevo, a.nuevo_pct, "personaje nuevo"),
    ] {
        if si {
            base = base * pct as f64 / 100.0;
            notas.push(nota);
        }
    }
    let racha = m.racha_asesino + 1;
    let mut partes = vec![(BASE.to_string(), (base.round() as i32).max(1))];
    if m.primera_sangre {
        partes.push(("primera sangre".to_string(), t.primera_sangre));
    }
    if let Some((n, monedas)) = t.rachas.iter().find(|r| r.0 == racha) {
        partes.push((format!("racha de {n}"), *monedas));
    }
    if m.racha_victima >= t.cortar_racha_desde {
        let que = if m.racha_victima >= t.cabeza_desde { "cabeza con precio, racha" } else { "cortó una racha" };
        partes.push((format!("{que} de {}", m.racha_victima), por_cortar(t, m.racha_victima)));
    }
    if m.venganza {
        partes.push(("venganza".to_string(), t.venganza));
    }
    Pago { cuenta: true, paga: true, racha, partes, notas }
}

/// Lo que cobra el que ayudó, con el mismo rendimiento por repetir víctima. 0 = nada.
pub fn por_asistencia(t: &TablaMonedas, a: &TablaAbuso, previas: usize) -> i32 {
    match rendimiento_pct(a, previas) {
        r if r <= 0 => 0,
        r => ((t.asistencia * r) as f64 / 100.0).round().max(1.0) as i32,
    }
}

/// Tope diario: hasta `tope_diario` se cobra todo y de ahí en más `tope_diario_pct` %.
pub fn con_tope_diario(a: &TablaAbuso, hoy: i32, n: i32) -> i32 {
    if n <= 0 {
        return 0;
    }
    let entero = (a.tope_diario - hoy).clamp(0, n);
    let resto = (n - entero) as f64 * a.tope_diario_pct as f64 / 100.0;
    (entero + resto.round() as i32).max(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ao_data::battle::BattleDat;
    use ao_data::paths::DataPaths;

    /// Las tablas de verdad (`datos-editados/Dat/Battle.dat`).
    fn tablas() -> (TablaMonedas, TablaAbuso) {
        let raiz = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../datos-editados");
        let d = BattleDat::load(&DataPaths::new(&raiz, &raiz)).unwrap();
        (d.monedas, d.abuso)
    }

    fn total(m: Muerte) -> i32 {
        let (t, a) = tablas();
        por_muerte(&t, &a, &m).total()
    }

    #[test]
    fn base_y_ejemplo_del_plan() {
        assert_eq!(total(Muerte::default()), 10);
        // PE 1 mata a PE 3 que llevaba 6 seguidas: 10 × 1,2 + 12 = 24.
        let m = Muerte { pe_asesino: 1.0, pe_victima: 3.0, racha_victima: 6, ..Default::default() };
        assert_eq!(total(m.clone()), 24);
        let (t, a) = tablas();
        let p = por_muerte(&t, &a, &m);
        assert_eq!(p.motivo(), "cortó una racha de 6");
        assert_eq!(p.detalle(), "muerte 12, cortó una racha de 6 12");
        assert!(p.cuenta && p.paga && p.racha == 1);
    }

    #[test]
    fn diferencia_de_equipo_con_topes() {
        let (mut t, _) = tablas();
        for (a, v, pct) in [(0.0, 0.0, 100.0), (0.0, 1.0, 110.0), (0.0, 4.0, 140.0), (4.0, 0.0, 60.0), (2.0, 1.5, 95.0)] {
            assert!((equipo_pct(&t, a, v) - pct).abs() < 1e-9, "{a} contra {v}");
        }
        // Los topes de ×1,5 y ×0,5, con una tabla más empinada.
        (t.equipo_mas_pct, t.equipo_menos_pct) = (30, 30);
        assert_eq!((equipo_pct(&t, 0.0, 4.0), equipo_pct(&t, 4.0, 0.0)), (150.0, 50.0));
        assert_eq!(total(Muerte { pe_victima: 4.0, ..Default::default() }), 14);
        assert_eq!(total(Muerte { pe_asesino: 4.0, ..Default::default() }), 6);
    }

    #[test]
    fn extras() {
        for (antes, extra) in [(0, 0), (2, 5), (3, 0), (4, 10), (9, 20), (14, 30), (19, 50), (20, 0)] {
            assert_eq!(total(Muerte { racha_asesino: antes, ..Default::default() }), 10 + extra, "racha {antes} + 1");
        }
        for (racha, extra) in [(4, 0), (5, 10), (6, 12), (20, 40), (50, 40)] {
            assert_eq!(total(Muerte { racha_victima: racha, ..Default::default() }), 10 + extra, "cortar {racha}");
        }
        let (t, a) = tablas();
        let corta = |racha| por_muerte(&t, &a, &Muerte { racha_victima: racha, ..Default::default() }).motivo();
        assert_eq!((corta(9).as_str(), corta(10).as_str()), ("cortó una racha de 9", "cabeza con precio, racha de 10"));
        assert_eq!([9, 10, 12, 30].map(|r| crate::battle::marca::precio(&t, r)), [0, 20, 24, 40]);
        assert_eq!(total(Muerte { venganza: true, ..Default::default() }), 15);
        assert_eq!(total(Muerte { primera_sangre: true, ..Default::default() }), 25);
        assert_eq!(total(Muerte { recien_aparecido: true, ..Default::default() }), 5);
    }

    /// 100, 50, 25 y 0 %: la 4.ª no paga ni los extras ni suma a la racha, pero cuenta.
    #[test]
    fn misma_victima() {
        let (t, a) = tablas();
        for (previas, n) in [(0, 10), (1, 5), (2, 3), (3, 0), (10, 0)] {
            let p = por_muerte(&t, &a, &Muerte { previas, ..Default::default() });
            assert_eq!(p.total(), n, "{previas} previas");
            assert!(p.cuenta);
            assert_eq!((p.paga, p.racha), (n > 0, i32::from(n > 0)));
        }
        let p = por_muerte(&t, &a, &Muerte { previas: 3, racha_asesino: 4, venganza: true, ..Default::default() });
        assert_eq!((p.total(), p.racha, p.motivo().as_str()), (0, 4, "misma víctima"));
        for (previas, n) in [(0, 4), (1, 2), (2, 1), (3, 0)] {
            assert_eq!(por_asistencia(&t, &a, previas), n);
        }
    }

    #[test]
    fn nuevos_pasivos_e_intercambio() {
        let (t, a) = tablas();
        let p = por_muerte(&t, &a, &Muerte { nuevo: true, primera_sangre: true, ..Default::default() });
        assert_eq!((p.total(), p.motivo().as_str()), (5 + 15, "primera sangre"), "sólo la base");
        assert_eq!(p.detalle(), "muerte 5, primera sangre 15 [personaje nuevo]");
        assert_eq!(total(Muerte { nuevo: true, recien_aparecido: true, ..Default::default() }), 3);
        for (m, motivo) in [
            (Muerte { pasiva: true, ..Default::default() }, "víctima pasiva"),
            (Muerte { intercambio: true, pasiva: true, ..Default::default() }, "intercambio de muertes"),
        ] {
            let p = por_muerte(&t, &a, &Muerte { venganza: true, racha_asesino: 4, ..m });
            assert_eq!((p.total(), p.motivo().as_str(), p.cuenta, p.paga, p.racha), (0, motivo, true, false, 4));
        }
    }

    #[test]
    fn misma_ip_o_cuenta_no_cuenta() {
        let (t, a) = tablas();
        let p = por_muerte(&t, &a, &Muerte { mismo_origen: true, racha_victima: 20, primera_sangre: true, ..Default::default() });
        assert_eq!((p.cuenta, p.paga, p.total(), p.racha), (false, false, 0, 0));
    }

    /// Por poco que valga, una muerte que cuenta paga al menos 1.
    #[test]
    fn minimo_uno() {
        let (mut t, a) = tablas();
        t.base = 1;
        let m = Muerte { previas: 2, recien_aparecido: true, pe_asesino: 4.0, ..Default::default() };
        assert_eq!(por_muerte(&t, &a, &m).total(), 1);
    }

    #[test]
    fn tope_diario() {
        let (_, a) = tablas();
        for (hoy, n, cobra) in [(0, 24, 24), (1476, 24, 24), (1490, 24, 14), (1500, 24, 6), (9000, 10, 3), (9000, 1, 1), (0, 0, 0)] {
            assert_eq!(con_tope_diario(&a, hoy, n), cobra, "{hoy} + {n}");
        }
    }
}

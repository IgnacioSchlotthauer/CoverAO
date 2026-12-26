//! C-233: la guerra de bandos del battle (D-521). La ventana (`/BANDO` o desde "Partidas") muestra cómo
//! va la semana, quiénes sumaron más y lo que aportó uno, y ahí se elige el bando. El emblema de cada
//! uno se ve al lado de su nombre.

use crate::app::{AlConfirmar, App, Vid};
use crate::oscuro::{O_APAGADO, O_DORADO, O_TEXTO, O_TITULO};
use crate::ui::{r, Alin, Trazo, R};
use ao_protocol::battle::{miles, BANDOS};
use ao_protocol::PaqueteExtra;
use macroquad::prelude::*;

/// Con la ventana abierta se vuelve a pedir cada tantos segundos.
const REFRESCO: f64 = 10.0;
pub const COLOR: [Color; 2] = [Color::new(1.0, 0.76, 0.24, 1.0), Color::new(0.74, 0.60, 1.0, 1.0)];
/// Los emblemas, de 64 píxeles, y los que van al lado del nombre (`tools/graficos_nuevos/bandos.py`).
const EMBLEMA: [i32; 2] = [17729, 17730];
const EMBLEMA_CHICO: [i32; 2] = [17731, 17732];
/// Lado del emblema chico.
pub const LADO_CHICO: f32 = 11.0;

/// El emblema que va al lado del nombre del que es del bando `n` (1 o 2).
pub fn emblema_chico(n: u8) -> Option<i32> {
    EMBLEMA_CHICO.get((n as usize).checked_sub(1)?).copied()
}

/// Lo que mandó el servidor.
#[derive(Debug, Clone, PartialEq)]
pub struct Bandos {
    /// El propio: 0 o 1.
    pub propio: Option<usize>,
    puede: [bool; 2],
    dias: u8,
    puntos: [i32; 2],
    semanas: [u8; 2],
    miembros: [i16; 2],
    aporte: i32,
    hoy: i32,
    tope: i32,
    minimo: i32,
    cambio: i32,
    anterior: String,
    reglas: Vec<String>,
    mejores: [Vec<(String, i32)>; 2],
}

impl Bandos {
    pub fn nuevo(p: PaqueteExtra) -> Option<(bool, Self)> {
        let PaqueteExtra::BattleBandos {
            abrir,
            propio,
            puede,
            dias,
            puntos,
            semanas,
            miembros,
            aporte,
            hoy,
            tope,
            minimo,
            cambio,
            anterior,
            reglas,
            mejores,
        } = p
        else {
            return None;
        };
        let propio = (propio as usize).checked_sub(1).filter(|e| *e < BANDOS.len());
        Some((
            abrir,
            Self { propio, puede, dias, puntos, semanas, miembros, aporte, hoy, tope, minimo, cambio, anterior, reglas, mejores },
        ))
    }

    /// La parte de los puntos que tiene el Alba, de 0 a 1.
    fn parte(&self) -> f32 {
        let [a, b] = self.puntos.map(|p| p.max(0) as f32);
        if a + b > 0.0 { a / (a + b) } else { 0.5 }
    }

    /// Lo que aportó uno y si le alcanza para cobrar.
    fn lo_mio(&self) -> String {
        if self.propio.is_none() {
            return "Todavía no elegiste bando. Es por toda la temporada y la primera vez no sale nada.".into();
        }
        let falta = self.minimo - self.aporte;
        let cobra = if falta > 0 {
            let puntos = if falta == 1 { "1 punto".into() } else { format!("{} puntos", miles(falta)) };
            format!("te falta{} {puntos} para cobrar si gana", if falta == 1 { "" } else { "n" })
        } else {
            "si gana, cobrás".into()
        };
        format!("Aportaste {} esta semana: {cobra}. Hoy sumaste {} de {}.", miles(self.aporte), miles(self.hoy), miles(self.tope))
    }
}

/// La ventana abierta.
#[derive(Debug, Clone)]
pub struct VBandos {
    /// Cuándo se pidió por última vez.
    pedido: f64,
}

impl App {
    pub fn recibir_bandos(&mut self, p: PaqueteExtra) {
        let Some((abrir, b)) = Bandos::nuevo(p) else { return };
        if abrir && self.v.bandos.is_none() {
            self.v.bandos = Some(VBandos { pedido: get_time() });
            self.v.al_frente(Vid::Bandos);
        }
        self.battle.bandos = Some(b);
    }

    pub fn v_bandos(&mut self) {
        let Some(mut v) = self.v.bandos.take() else { return };
        let ahora = get_time();
        if ahora - v.pedido > REFRESCO {
            v.pedido = ahora;
            self.comando_extra("BANDO VER");
        }
        let a = r(70.0, 18.0, 660.0, 564.0);
        let (cerrar, y0) = self.ventana_oscura(a, "Guerra de bandos");
        let (x, w) = (a.x + 18.0, a.w - 36.0);
        if let Some(b) = self.battle.bandos.clone() {
            let falta = match b.dias {
                1 => "Queda 1 día de esta semana.".to_string(),
                n => format!("Quedan {n} días de esta semana."),
            };
            let t = format!("{falta} {}", b.anterior);
            self.ui.texto_caja(t.trim_end(), r(x, y0, w, 16.0), Alin::Centro, 12.0, O_TEXTO, false, Trazo::Sombra);
            let mut y = y0 + 24.0;
            self.pinta_barra(r(x, y, w, 16.0), &b);
            y += 24.0;
            let medio = (w - 12.0) / 2.0;
            for e in 0..2 {
                self.pinta_bando(r(x + e as f32 * (medio + 12.0), y, medio, 288.0), &b, e);
            }
            y += 296.0;
            let color = b.propio.map_or(O_TITULO, |e| COLOR[e]);
            self.ui.texto_caja(&b.lo_mio(), r(x, y, w, 18.0), Alin::Centro, 13.0, color, true, Trazo::Sombra);
            y += 24.0;
            for regla in &b.reglas {
                for (i, l) in self.ui.envolver(regla, w - 12.0, 12.0).iter().enumerate() {
                    if y + 15.0 > a.y + a.h - 10.0 {
                        break;
                    }
                    if i == 0 {
                        self.ui.rect(r(x + 1.0, y + 6.0, 4.0, 4.0), O_DORADO);
                    }
                    self.ui.texto_caja(l, r(x + 12.0, y, w - 12.0, 15.0), Alin::Izq, 12.0, O_TEXTO, false, Trazo::Sombra);
                    y += 15.0;
                }
                y += 3.0;
            }
        }
        self.fin_oscuro();
        if cerrar || self.ui.escape {
            self.ui.escape = false;
            return;
        }
        self.v.bandos = Some(v);
    }

    /// Cómo se reparten los puntos de la semana.
    fn pinta_barra(&self, a: R, b: &Bandos) {
        let corte = (a.w * b.parte()).round();
        let tono = |c: Color| Color::new(c.r * 0.62, c.g * 0.62, c.b * 0.62, 1.0);
        self.ui.rect(r(a.x, a.y, corte, a.h), tono(COLOR[0]));
        self.ui.rect(r(a.x + corte, a.y, a.w - corte, a.h), tono(COLOR[1]));
        self.ui.borde(a, O_DORADO);
    }

    fn pinta_bando(&mut self, a: R, b: &Bandos, e: usize) {
        let mio = b.propio == Some(e);
        self.ui.rect(a, Color::new(0.0, 0.0, 0.0, 0.42));
        self.ui.borde(a, if mio { COLOR[e] } else { O_DORADO });
        self.r.dibujar_grh_escalado(EMBLEMA[e], 0, a.x + 10.0, a.y + 10.0, 64.0, 64.0, WHITE, 0.0);
        let (x, w) = (a.x + 84.0, a.w - 94.0);
        let titulo = format!("El {}", BANDOS[e]);
        self.ui.texto_caja(&titulo, r(x, a.y + 8.0, w, 20.0), Alin::Izq, 16.0, COLOR[e], true, Trazo::Sombra);
        let t = format!("{} puntos", miles(b.puntos[e]));
        self.ui.texto_caja(&t, r(x, a.y + 28.0, w, 18.0), Alin::Izq, 14.0, O_TEXTO, true, Trazo::Sombra);
        let t = format!("Semanas ganadas: {}", b.semanas[e]);
        self.ui.texto_caja(&t, r(x, a.y + 46.0, w, 15.0), Alin::Izq, 12.0, O_APAGADO, false, Trazo::Sombra);
        let t = format!("Jugando esta semana: {}", miles(b.miembros[e] as i32));
        self.ui.texto_caja(&t, r(x, a.y + 61.0, w, 15.0), Alin::Izq, 12.0, O_APAGADO, false, Trazo::Sombra);

        let (x, w) = (a.x + 12.0, a.w - 24.0);
        let mut y = a.y + 84.0;
        self.ui.texto_caja("Los que más aportaron", r(x, y, w, 16.0), Alin::Izq, 12.0, O_TITULO, true, Trazo::Sombra);
        y += 18.0;
        if b.mejores[e].is_empty() {
            self.ui.texto_caja("Todavía nadie.", r(x, y, w, 17.0), Alin::Izq, 12.0, O_APAGADO, false, Trazo::Sombra);
        }
        for (nombre, puntos) in &b.mejores[e] {
            let yo = nombre.eq_ignore_ascii_case(&self.user.nombre);
            let color = if yo { O_TITULO } else { O_TEXTO };
            let n = self.ui.acortar(nombre, w - 60.0, 12.0);
            self.ui.texto_caja(&n, r(x, y, w, 17.0), Alin::Izq, 12.0, color, yo, Trazo::Sombra);
            self.ui.texto_caja(&miles(*puntos), r(x, y, w, 17.0), Alin::Der, 12.0, color, yo, Trazo::Sombra);
            y += 17.0;
        }
        let boton = r(x, a.y + a.h - 36.0, w, 28.0);
        if mio {
            self.ui.texto_caja("Es tu bando", boton, Alin::Centro, 13.0, COLOR[e], true, Trazo::Sombra);
            return;
        }
        let otro = b.propio.is_some();
        if !b.puede[e] {
            // El servidor tampoco deja: el otro tiene menos gente.
            self.ui.ayuda_si(boton, "Este bando ya tiene más gente que el otro. Cuando se emparejen vas a poder entrar.");
        }
        let alcanza = !otro || self.battle.barra.monedas >= b.cambio;
        let texto = if otro { format!("Cambiarme: {} monedas", miles(b.cambio)) } else { format!("Entrar al {}", BANDOS[e]) };
        if self.ui.boton_oscuro(boton, &texto, b.puede[e] && alcanza) {
            self.son.wav_nombre("click", 0);
            let cmd = format!("BANDO {}", BANDOS[e].to_uppercase());
            self.v.confirmar = Some(if otro {
                let t = format!(
                    "¿Cambiarte al {} por {} monedas? Lo que aportaste al {} se pierde.",
                    BANDOS[e],
                    miles(b.cambio),
                    BANDOS[1 - e]
                );
                (t, AlConfirmar::Extra(format!("{cmd} SI")))
            } else {
                let t = format!("¿Entrar al {}? Es por toda la temporada: cambiarte después sale {} monedas.", BANDOS[e], miles(b.cambio));
                (t, AlConfirmar::Extra(cmd))
            });
        }
    }
}

/// `bandos [propio]` de la demostración: con datos de mentira.
pub fn demo(app: &mut App, arg: &str) {
    app.battle.activo = true;
    app.battle.barra.monedas = 1500;
    app.recibir_bandos(de_mentira(arg.trim().parse().unwrap_or(1), &app.user.nombre));
    if let Some(v) = app.v.bandos.as_mut() {
        v.pedido = f64::MAX;
    }
    for (i, (_, p)) in app.mundo.personajes.iter_mut().enumerate() {
        p.bando = 1 + (i % 2) as u8;
    }
}

fn de_mentira(propio: u8, yo: &str) -> PaqueteExtra {
    let lista = |n: usize, de: i32| -> Vec<(String, i32)> {
        (0..n)
            .map(|i| (if i == 2 && de == 60 { yo.to_string() } else { format!("Personaje {}", i + de as usize) }, de * 3 - 19 * i as i32))
            .collect()
    };
    PaqueteExtra::BattleBandos {
        abrir: true,
        propio,
        puede: [propio == 2, propio != 2],
        dias: 3,
        puntos: if propio == 0 { [0; 2] } else { [1240, 985] },
        semanas: [3, 2],
        miembros: [14, 12],
        aporte: if propio == 0 { 0 } else { 14 },
        hoy: 12,
        tope: 60,
        minimo: 20,
        cambio: 1000,
        anterior: "La semana pasada ganó el Ocaso, 1.310 a 1.284.".into(),
        reglas: vec![
            "Suman para tu bando: cada muerte que paga de uno del otro, 1; ganarle a uno del otro una arena, 3; una batalla por equipos, 5; un evento, 8; y ganar un torneo, 15. Hasta 60 por día.".into(),
            "Los sábados a las 21 hay batalla de bandos: todos los del Alba contra todos los del Ocaso. El que gana suma 100 de una vez.".into(),
            "La semana termina el lunes a la mañana. En el bando que gana, los que aportaron 20 o más cobran 200 monedas, estén o no conectados. Si empatan, 100 para los dos.".into(),
            "El bando que gana más semanas en la temporada les da un título a los suyos.".into(),
        ],
        mejores: if propio == 0 { [vec![], vec![]] } else { [lista(8, 60), lista(5, 50)] },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lo_que_se_lee() {
        let (abrir, mut b) = Bandos::nuevo(de_mentira(1, "Ana")).unwrap();
        assert!(abrir && b.propio == Some(0));
        assert!((b.parte() - 0.557).abs() < 0.001, "{}", b.parte());
        assert_eq!(b.lo_mio(), "Aportaste 14 esta semana: te faltan 6 puntos para cobrar si gana. Hoy sumaste 12 de 60.");
        b.aporte = 19;
        assert!(b.lo_mio().contains("te falta 1 punto para"));
        b.aporte = 20;
        assert!(b.lo_mio().contains("si gana, cobrás"));
        let b = Bandos::nuevo(de_mentira(0, "Ana")).unwrap().1;
        assert!(b.propio.is_none() && b.parte() == 0.5 && b.lo_mio().contains("no elegiste"));
        assert_eq!([0, 1, 2, 3].map(emblema_chico), [None, Some(17731), Some(17732), None]);
    }
}

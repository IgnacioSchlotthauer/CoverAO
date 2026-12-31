//! D-627 (P-292): las habilidades de las clases guerreras: cuál está activa y cuánto le queda, cuánto falta para volver a
//! usar cada una, y cómo se ve: el renglón de los estados, la sombra sobre su ícono y el símbolo al lado del personaje.
//!
//! Todo lo decide el servidor ([`PaqueteExtra::Habilidad`]). Acá sólo corre el reloj entre un aviso y otro.

use ao_protocol::PaqueteExtra;
use macroquad::prelude::*;

use crate::app::{App, Intervalos};
use crate::atajos::GRH_HECHIZO;
use crate::clasica::rgb;
use crate::cursores::SKILL_MAGIA;
use crate::datos_juego::HabilidadInfo;
use crate::ui::{self, r, R};

/// La que tiene activa un personaje.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Activa {
    pub hechizo: i16,
    /// Hora (`get_time()`) en que termina.
    pub hasta: f64,
    /// Ataques que le quedan que no fallan.
    pub aciertos: u8,
    /// Ya usó todos esos ataques: hasta que termine sólo queda la guardia baja.
    pub gastada: bool,
    /// Cuánto menos daño recibe, en % (negativo: cuánto más).
    pub defensa: i8,
}

impl Activa {
    /// La del aviso; `None` si dice que no hay ninguna.
    fn nueva(hechizo: i16, queda_ms: i32, aciertos: u8, defensa: i8, ahora: f64) -> Option<Activa> {
        let hasta = ahora + queda_ms as f64 / 1000.0;
        (hechizo > 0 && queda_ms > 0).then_some(Activa { hechizo, hasta, aciertos, gastada: false, defensa })
    }

    /// Los segundos que le quedan, si no terminó.
    pub fn queda(&self, ahora: f64) -> Option<f64> {
        Some(self.hasta - ahora).filter(|s| *s > 0.0)
    }

    /// `Ojo de halcón: 2 ataques, 4 s`.
    fn renglon(&self, nombre: &str, ahora: f64) -> Option<String> {
        let que = match self.aciertos {
            0 if self.gastada && self.defensa < 0 => "guardia baja, ".to_string(),
            0 => String::new(),
            1 => "1 ataque, ".to_string(),
            n => format!("{n} ataques, "),
        };
        Some(format!("{nombre}: {que}{} s", self.queda(ahora)?.ceil()))
    }

    /// El símbolo al lado del personaje: si es el escudo y con cuánta opacidad. Se apaga al terminar.
    pub fn simbolo(&self, ahora: f64) -> Option<(bool, f32)> {
        let queda = self.queda(ahora)?;
        (self.defensa != 0).then_some((self.defensa > 0, 0.9 * (queda / 0.4).min(1.0) as f32))
    }
}

/// Las del propio personaje.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Propias {
    pub activa: Option<Activa>,
    /// Hora desde la que puede usar cualquiera.
    comun: f64,
    /// Hora desde la que puede volver a usar cada una.
    esperas: Vec<(i16, f64)>,
    /// D-637: los hechizos de área de su libro y la hora desde la que puede lanzar otro.
    area: (Vec<i16>, f64),
}

impl Propias {
    /// Un aviso del servidor: la activa, y lo que falta para volver a usar `hechizo` y para usar cualquier otra.
    fn recibir(&mut self, activa: Option<Activa>, (hechizo, espera_ms): (i16, i32), comun_ms: i32, ahora: f64) {
        let antes = self.activa.take();
        self.activa = activa.map(|a| Activa {
            gastada: a.aciertos == 0 && antes.is_some_and(|b| b.hechizo == a.hechizo && (b.gastada || b.aciertos > 0)),
            ..a
        });
        self.comun = ahora + comun_ms.max(0) as f64 / 1000.0;
        // Ninguna y sin nada que esperar: empezó un reto o una ronda y se borró todo.
        let todas = hechizo <= 0 && comun_ms <= 0;
        self.esperas.retain(|(n, hasta)| !todas && *n != hechizo && *hasta > ahora);
        if hechizo > 0 && espera_ms > 0 {
            self.esperas.push((hechizo, ahora + espera_ms as f64 / 1000.0));
        }
    }

    /// Los segundos que faltan para poder lanzar otro de área, si `hechizo` es uno.
    fn falta_area(&self, hechizo: i16, ahora: f64) -> Option<f64> {
        self.area.0.contains(&hechizo).then_some(self.area.1 - ahora).filter(|s| *s > 0.0)
    }

    /// Los segundos que faltan para poder usar esa: la mayor entre su espera y la común.
    fn falta(&self, hechizo: i16, sin_comun: bool, ahora: f64) -> Option<f64> {
        let propia = self.esperas.iter().find(|x| x.0 == hechizo).map_or(0.0, |x| x.1);
        let comun = if sin_comun { 0.0 } else { self.comun };
        Some(propia.max(comun) - ahora).filter(|s| *s > 0.0)
    }
}

/// Al usar una habilidad, el hechizo que esperaba su objetivo ya no sale: el servidor cambió de hechizo. La flecha o la
/// herramienta que esperaba el suyo, sí. Devuelve la skill que sigue esperando el clic.
pub(crate) fn sin_objetivo(iv: &mut Intervalos, usando_skill: u8, ahora: f64) -> u8 {
    let magia = usando_skill == SKILL_MAGIA;
    if magia || ahora < iv.pidio_hechizo {
        iv.objetivo_guardado = None;
    }
    iv.pidio_hechizo = 0.0;
    if magia { 0 } else { usando_skill }
}

impl App {
    pub(crate) fn recibir_habilidad(&mut self, p: PaqueteExtra) {
        let PaqueteExtra::Habilidad { char_index, hechizo, queda_ms, aciertos, defensa, espera_ms, comun_ms } = p else { return };
        let ahora = get_time();
        let activa = Activa::nueva(hechizo, queda_ms, aciertos, defensa, ahora);
        // Las esperas sólo vienen con la propia: al entrar puede llegar antes que el número del personaje.
        if char_index == self.mundo.user_char || espera_ms > 0 || comun_ms > 0 {
            self.user.habilidades.recibir(activa, (hechizo, espera_ms), comun_ms, ahora);
        } else if let Some(p) = self.mundo.personajes.get_mut(&char_index) {
            p.habilidad = activa;
        }
    }

    pub(crate) fn recibir_espera_de_area(&mut self, espera_ms: i32, hechizos: Vec<i16>) {
        self.user.habilidades.area = (hechizos, get_time() + espera_ms.max(0) as f64 / 1000.0);
    }

    /// La propia va también en el personaje: al cambiar de mapa el servidor lo vuelve a crear.
    pub(crate) fn habilidad_en_mi_personaje(&mut self) {
        if let Some(p) = self.mundo.personajes.get_mut(&self.mundo.user_char) {
            p.habilidad = self.user.habilidades.activa;
        }
    }

    /// Si ese hechizo es una habilidad, lo que dicen los datos.
    pub fn habilidad(&mut self, hechizo: i16) -> Option<HabilidadInfo> {
        self.datos_juego()?.habilidades.get(&(hechizo as i32)).copied()
    }

    /// El dibujo de un hechizo en los atajos: el de su pergamino si es una habilidad.
    pub fn grh_hechizo(&mut self, hechizo: i16) -> i32 {
        self.habilidad(hechizo).map(|h| h.grh).filter(|g| *g > 0).unwrap_or(GRH_HECHIZO)
    }

    /// Los segundos que faltan para poder usar esa habilidad o ese hechizo de área.
    pub fn espera_habilidad(&mut self, hechizo: i16) -> Option<f64> {
        let Some(h) = self.habilidad(hechizo) else { return self.user.habilidades.falta_area(hechizo, get_time()) };
        self.user.habilidades.falta(hechizo, h.sin_comun, get_time())
    }

    /// La sombra con los segundos que faltan, encima del ícono dibujado en `a`.
    pub fn sombra_espera(&mut self, a: R, hechizo: i16) {
        let Some(falta) = self.espera_habilidad(hechizo) else { return };
        self.ui.rect(a, Color::new(0.0, 0.0, 0.0, 0.5));
        let t = format!("{}", falta.ceil());
        self.ui.texto_caja(&t, r(a.x, a.y + 4.0, a.w, 17.0), ui::Alin::Centro, 15.0, rgb(255, 230, 150), true, ui::Trazo::Contorno);
    }

    /// Lo que dice el bloque de estados de la que está activa.
    pub(crate) fn renglon_habilidad(&self) -> Option<String> {
        let a = self.user.habilidades.activa?;
        let nombre = self.hechizos.iter().find(|h| h.0 == a.hechizo).map_or("Habilidad", |h| h.1.as_str());
        a.renglon(nombre, get_time())
    }
}

/// `habilidad`: el comando de demostración (ver `bench::demo_cuadro`). `habilidad 167,156,157`: las propias, de los datos
/// publicados, con la primera activa, y un rival a cada lado con la defensa subida y bajada.
pub fn demo(app: &mut App, arg: &str) {
    let mut lista: Vec<i16> = arg.split([',', ' ']).filter_map(|n| n.trim().parse().ok()).collect();
    if lista.is_empty() {
        lista = vec![167, 156, 166, 168];
    }
    // Sin los datos nuevos publicados, se inventan para poder mirarlo.
    let mut d = app.datos_juego().map(|d| (*d).clone()).unwrap_or_default();
    for (k, n) in lista.iter().enumerate() {
        d.habilidades.entry(*n as i32).or_insert(HabilidadInfo { grh: [17387, 17388, 17389, 542][k % 4], sin_comun: *n == 156 });
        let nombre = match n {
            156 => "Romper cadenas",
            157 => "Grito de guerra",
            159 => "Muro de acero",
            166 => "Hierbas del monte",
            167 => "Ojo de halcón",
            168 => "Paso del zorro",
            _ => "Habilidad",
        };
        app.hechizos[k] = (*n, nombre.to_string());
        let a = app.atajo_de_hechizo(k).unwrap_or_default();
        app.asignar_atajo(k, a);
        if let Some(m) = app.cfg.macros.get_mut(k) {
            (m.accion, m.hechizo) = (2, k as u8 + 1);
        }
    }
    app.datos = Some(Some(std::rc::Rc::new(d)));
    app.hechizos[lista.len()] = (6, "Curar Veneno".into());
    let (yo, x, y) = (app.mundo.user_char, app.mundo.user_x, app.mundo.user_y);
    for (ci, dx) in [(900, -2), (901, 1)] {
        let mut p = app.mundo.personajes.get(&yo).cloned().unwrap_or_default();
        (p.x, p.y, p.nombre, p.dialogo) = (x + dx, y, format!("Rival {}", ci - 899), None);
        app.mundo.personajes.insert(ci, p);
        if let Some(b) = app.mundo.bm(x + dx, y) {
            b.personaje = ci;
        }
    }
    let h = |char_index, hechizo, defensa, aciertos, espera_ms, comun_ms| PaqueteExtra::Habilidad {
        char_index,
        hechizo,
        queda_ms: 60_000,
        aciertos,
        defensa,
        espera_ms,
        comun_ms,
    };
    for (k, n) in lista.iter().enumerate().skip(1) {
        app.paquete_extra(h(yo, *n, 0, 0, [0, 7_000, 41_000, 0][k % 4], 10_000));
    }
    let aciertos = if matches!(lista[0], 160 | 167) { 2 } else { 0 };
    app.paquete_extra(h(yo, lista[0], -20, aciertos, 58_000, 10_000));
    app.paquete_extra(h(900, 159, 30, 0, 0, 0));
    app.paquete_extra(h(901, 157, -15, 0, 0, 0));
}

#[cfg(test)]
mod tests {
    use super::*;

    const OJO: i16 = 167;
    const HIERBAS: i16 = 166;
    const ROMPER: i16 = 156;

    fn usar(p: &mut Propias, n: i16, ms: (i32, u8, i8), espera: i32, ahora: f64) {
        p.recibir(Activa::nueva(n, ms.0, ms.1, ms.2, ahora), (n, espera), 10_000, ahora);
    }

    #[test]
    fn el_renglon_cuenta_ataques_y_segundos() {
        let mut p = Propias::default();
        usar(&mut p, OJO, (6000, 3, -20), 60_000, 100.0);
        let dice = |p: &Propias, ahora: f64| p.activa.and_then(|a| a.renglon("Ojo de halcón", ahora));
        assert_eq!(dice(&p, 100.0).as_deref(), Some("Ojo de halcón: 3 ataques, 6 s"));
        usar(&mut p, OJO, (4000, 1, -20), 58_000, 102.0);
        assert_eq!(dice(&p, 102.1).as_deref(), Some("Ojo de halcón: 1 ataque, 4 s"));
        // Gastó el último: sigue recibiendo más daño hasta que termina, también con otro aviso igual.
        for t in [103.0, 104.0] {
            usar(&mut p, OJO, (((106.0 - t) * 1000.0) as i32, 0, -20), 57_000, t);
        }
        assert_eq!(dice(&p, 104.0).as_deref(), Some("Ojo de halcón: guardia baja, 2 s"));
        assert_eq!(dice(&p, 105.95).as_deref(), Some("Ojo de halcón: guardia baja, 1 s"));
        // El reloj solo la termina, aunque el aviso no haya llegado.
        assert_eq!(dice(&p, 106.0), None);
        // La que nunca tuvo ataques seguros no dice nada de más.
        usar(&mut p, 157, (6000, 0, -15), 45_000, 200.0);
        assert_eq!(p.activa.and_then(|a| a.renglon("Grito de guerra", 200.0)).as_deref(), Some("Grito de guerra: 6 s"));
    }

    #[test]
    fn se_muestra_la_espera_mas_larga() {
        let mut p = Propias::default();
        assert_eq!(p.falta(OJO, false, 0.0), None);
        usar(&mut p, OJO, (6000, 3, -20), 60_000, 100.0);
        assert_eq!(p.falta(OJO, false, 100.0), Some(60.0));
        // Las otras esperan la común, menos la que saca la parálisis.
        assert_eq!(p.falta(HIERBAS, false, 104.0), Some(6.0));
        assert_eq!(p.falta(ROMPER, true, 104.0), None);
        assert_eq!(p.falta(HIERBAS, false, 110.0), None);
        assert_eq!(p.falta(OJO, false, 159.5), Some(0.5));
        assert_eq!(p.falta(OJO, false, 160.0), None);
        // Usarla de nuevo no deja anotada la espera vieja.
        usar(&mut p, OJO, (6000, 3, -20), 60_000, 161.0);
        assert_eq!((p.esperas.len(), p.falta(OJO, false, 161.0)), (1, Some(60.0)));
    }

    #[test]
    fn el_aviso_de_que_termino_no_toca_las_esperas() {
        let mut p = Propias::default();
        usar(&mut p, HIERBAS, (0, 0, 0), 60_000, 90.0);
        usar(&mut p, OJO, (6000, 3, -20), 60_000, 100.0);
        p.recibir(None, (OJO, 54_000), 4_000, 106.0);
        assert_eq!((p.activa, p.falta(OJO, false, 106.0)), (None, Some(54.0)));
        p.recibir(None, (0, 0), 4_000, 106.0);
        assert_eq!((p.falta(OJO, false, 106.0), p.falta(HIERBAS, false, 106.0)), (Some(54.0), Some(44.0)));
        // En un reto o en una ronda del Battle se borra todo.
        p.recibir(None, (0, 0), 0, 107.0);
        assert_eq!(p, Propias { comun: 107.0, ..Default::default() });
        assert_eq!((p.falta(OJO, false, 107.0), p.falta(HIERBAS, false, 107.0)), (None, None));
    }

    #[test]
    fn el_clic_siguiente_no_se_pierde() {
        const FLECHAS: u8 = 6;
        let iv = |pidio_hechizo| Intervalos { pidio_hechizo, objetivo_guardado: Some(((50, 50), 11.0)), trabajo: 3.0, atacar: 4.0, ..Default::default() };
        // Tiraba flechas: la que esperaba salir sale igual, y no se corre ninguna espera.
        let mut a = iv(0.0);
        assert_eq!(sin_objetivo(&mut a, FLECHAS, 10.0), FLECHAS);
        assert_eq!((a.objetivo_guardado, a.trabajo, a.atacar), (Some(((50, 50), 11.0)), 3.0, 4.0));
        // Había un hechizo esperando a quién tirárselo, o recién pedido: ese ya no sale.
        for (skill, pidio) in [(SKILL_MAGIA, 0.0), (0, 10.5)] {
            let mut a = iv(pidio);
            assert_eq!(sin_objetivo(&mut a, skill, 10.0), 0);
            assert_eq!((a.objetivo_guardado, a.pidio_hechizo), (None, 0.0));
        }
    }

    /// Salir del juego hace un `Usuario` nuevo: no queda nada del personaje anterior.
    #[test]
    fn otro_personaje_no_hereda_nada() {
        let mut u = crate::app::Usuario::default();
        usar(&mut u.habilidades, OJO, (6000, 3, -20), 60_000, 100.0);
        u = Default::default();
        assert_eq!((u.habilidades.activa, u.habilidades.falta(OJO, false, 100.0)), (None, None));
    }

    #[test]
    fn el_simbolo_va_con_la_defensa() {
        let a = |defensa| Activa::nueva(159, 6000, 0, defensa, 10.0).unwrap();
        assert_eq!(a(30).simbolo(11.0), Some((true, 0.9)));
        assert_eq!(a(-25).simbolo(11.0), Some((false, 0.9)));
        assert_eq!((a(0).simbolo(11.0), a(30).simbolo(16.0)), (None, None));
        assert!(a(30).simbolo(15.9).unwrap().1 < 0.3, "se apaga de a poco");
        assert_eq!((Activa::nueva(0, 6000, 0, 30, 10.0), Activa::nueva(159, 0, 0, 30, 10.0)), (None, None));
    }
}

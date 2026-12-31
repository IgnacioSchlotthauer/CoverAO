//! C-272 (P-236): el grupo. La ventana, las barras de los compañeros en la pantalla y las invitaciones.
//!
//! Antes había que crear la party, pararse al lado del líder, hacerle clic, pedir entrar, y que él escribiera el nombre de
//! uno. Ahora se invita con un botón y el otro contesta con otro (D-584). Todo llega en
//! [`ao_protocol::PaqueteExtra::Grupo`] y se manda como `/GRUPO ...`.

use ao_protocol::{AvisoGrupo, MiembroGrupo};
use macroquad::prelude::*;

use crate::app::{nombre_clase, App};
use crate::oscuro::{O_APAGADO, O_DORADO, O_DORADO_OSC, O_TEXTO, O_TITULO};
use crate::ui::{r, Alin, OpcCampo, Trazo, R};

/// Cuántos entran en un grupo (`PARTY_MAXMEMBERS`).
const MAXIMO: usize = 5;
const FILA: f32 = 38.0;
const AVISO: f32 = 30.0;
const VIDA: Color = Color::new(0.72, 0.13, 0.10, 1.0);
const MANA: Color = Color::new(0.16, 0.36, 0.78, 1.0);

#[derive(Debug, Default)]
pub struct Grupo {
    pub miembros: Vec<MiembroGrupo>,
    pub avisos: Vec<AvisoGrupo>,
    nick: String,
}

impl Grupo {
    pub fn recibir(&mut self, miembros: Vec<MiembroGrupo>, avisos: Vec<AvisoGrupo>) {
        (self.miembros, self.avisos) = (miembros, avisos);
    }
}

/// Lo que dice el cartel de una invitación.
fn texto_aviso(a: &AvisoGrupo) -> (String, String) {
    let quien = format!("{} nivel {}", nombre_clase(a.clase), a.nivel);
    if a.pide {
        (format!("{} quiere entrar a tu grupo", a.nombre), quien)
    } else {
        let son = if a.cuantos > 1 { format!(". Son {} en el grupo", a.cuantos) } else { String::new() };
        (format!("{} te invita a su grupo", a.nombre), quien + &son)
    }
}

impl App {
    fn gr_boton(&mut self, a: R, t: &str, puede: bool) -> bool {
        let si = self.ui.boton_oscuro(a, t, puede);
        if si {
            self.son.wav_nombre("click", 0);
        }
        si
    }

    fn gr_texto(&self, s: &str, a: R, tam: f32, c: Color, al: Alin) {
        self.ui.texto_caja(s, a, al, tam, c, false, Trazo::Sombra);
    }

    /// Barra finita, sin número.
    fn gr_barra(&self, a: R, parte: u8, c: Color) {
        self.ui.rect(a, Color::new(0.0, 0.0, 0.0, 0.8));
        self.ui.rect(r(a.x + 1.0, a.y + 1.0, (a.w - 2.0) * parte.min(100) as f32 / 100.0, a.h - 2.0), c);
    }

    fn soy_lider(&self) -> bool {
        self.grupo.miembros.first().is_some_and(|m| m.nombre.eq_ignore_ascii_case(&self.user.nombre))
    }

    /// Los jugadores a la vista que se pueden invitar, del más cercano al más lejano.
    fn invitables(&self) -> Vec<String> {
        let (x, y) = (self.mundo.user_x, self.mundo.user_y);
        let mut l: Vec<(i32, String)> = self
            .mundo
            .personajes
            .iter()
            .filter(|(ci, p)| **ci != self.mundo.user_char && !p.invisible && !crate::mundo::es_codigo_npc(p.privilegios))
            .map(|(ci, p)| ((p.x - x).abs().max((p.y - y).abs()), self.nombre_pj(*ci)))
            .filter(|(_, n)| !n.is_empty() && !self.grupo.miembros.iter().any(|m| m.nombre.eq_ignore_ascii_case(n)))
            .collect();
        l.sort();
        l.into_iter().map(|p| p.1).collect()
    }

    /// Dónde está uno, en pocas palabras.
    fn donde_esta(&mut self, m: &MiembroGrupo) -> (String, Color) {
        if m.muerto {
            return ("Muerto".into(), Color::new(0.90, 0.42, 0.34, 1.0));
        }
        if m.mapa == self.mundo.mapa {
            return if m.cobra { ("Acá".into(), O_APAGADO) } else { ("Lejos: no cobra".into(), O_DORADO) };
        }
        let n = self.datos_juego().and_then(|d| d.mapa(m.mapa as i32).map(|i| i.nombre.trim().to_string())).filter(|n| !n.is_empty());
        (n.unwrap_or_else(|| "En otro mapa".into()), O_DORADO)
    }

    /// El aviso se saca ya: mientras contesta el servidor no se ve de nuevo.
    fn contestar_grupo(&mut self, nombre: &str, si: bool) {
        self.comando_extra(format!("GRUPO {} {nombre}", if si { "SI" } else { "NO" }));
        self.grupo.avisos.retain(|a| a.nombre != nombre);
    }

    /// Ventana *Grupo*.
    pub fn v_grupo(&mut self) {
        let miembros = self.grupo.miembros.clone();
        let (hay, lider) = (!miembros.is_empty(), self.soy_lider());
        let invita = !hay || (lider && miembros.len() < MAXIMO);
        let cerca = if invita { self.invitables() } else { vec![] };
        let filas_cerca = cerca.len().min(6).div_ceil(3) as f32;
        let avisos = self.grupo.avisos.clone();
        let cuerpo = if hay { miembros.len() as f32 * FILA + 26.0 } else { 36.0 };
        let campo = if !invita {
            0.0
        } else if cerca.is_empty() {
            if hay { 32.0 } else { 24.0 }
        } else {
            46.0 + filas_cerca * 26.0
        };
        let alto = 59.0 + avisos.len() as f32 * AVISO + cuerpo + campo;
        let a = r(230.0, ((600.0 - alto) / 2.0 - 40.0).max(20.0).round(), 340.0, alto);
        let (cerrar, mut y) = self.ventana_oscura(a, "Grupo");
        let (x, w) = (a.x + 16.0, a.w - 32.0);
        for v in avisos {
            let t = self.ui.acortar(&texto_aviso(&v).0, w - 112.0, 12.0);
            self.gr_texto(&t, r(x, y, w - 112.0, 22.0), 12.0, O_TITULO, Alin::Izq);
            self.ui.ayuda_si(r(x, y, w - 112.0, 22.0), &texto_aviso(&v).1);
            let si = self.gr_boton(r(x + w - 108.0, y, 66.0, 22.0), if v.pide { "Aceptar" } else { "Entrar" }, true);
            if si || self.gr_boton(r(x + w - 38.0, y, 38.0, 22.0), "No", true) {
                self.contestar_grupo(&v.nombre, si);
            }
            y += AVISO;
        }
        if hay {
            for (i, m) in miembros.iter().enumerate() {
                let f = r(x, y + i as f32 * FILA, w, FILA - 4.0);
                self.fila_grupo(f, m, i == 0, lider);
            }
            y += miembros.len() as f32 * FILA + 2.0;
        } else {
            let t = "Invitá hasta 4 personas. La experiencia se reparte entre los que están cerca.";
            for (i, l) in self.ui.envolver(t, w, 12.0).iter().enumerate() {
                self.gr_texto(l, r(x, y + i as f32 * 15.0, w, 15.0), 12.0, O_APAGADO, Alin::Izq);
            }
            y += 36.0;
        }
        if invita {
            let mut t = std::mem::take(&mut self.grupo.nick);
            let enter = self.ui.campo("grupo.nick", r(x, y, w - 88.0, 24.0), &mut t, OpcCampo { clave: false, max: 30, solo_numeros: false });
            if t.is_empty() && self.ui.foco != Some(crate::ui::id("grupo.nick")) {
                self.gr_texto("Nombre del personaje", r(x + 6.0, y, w - 100.0, 24.0), 12.0, O_APAGADO, Alin::Izq);
            }
            if (self.gr_boton(r(x + w - 80.0, y, 80.0, 24.0), "Invitar", !t.trim().is_empty()) || enter) && !t.trim().is_empty() {
                self.comando_extra(format!("GRUPO INVITAR {}", t.trim()));
                t.clear();
            }
            self.grupo.nick = t;
            y += 32.0;
            if !cerca.is_empty() {
                self.gr_texto("Cerca tuyo:", r(x, y, w, 14.0), 11.0, O_APAGADO, Alin::Izq);
                y += 18.0;
                let cw = (w - 12.0) / 3.0;
                for (i, n) in cerca.iter().take(6).enumerate() {
                    let c = r(x + (i % 3) as f32 * (cw + 6.0), y + (i / 3) as f32 * 26.0, cw, 22.0);
                    let corto = self.ui.acortar(n, cw - 10.0, 12.0);
                    if self.gr_boton(c, &corto, true) {
                        self.comando_extra(format!("GRUPO INVITAR {n}"));
                    }
                    self.ui.ayuda_si(c, &format!("Invitar a {n}"));
                }
                y += filas_cerca * 26.0;
            }
        }
        if hay {
            let mut ver = self.cfg.juego.vida_grupo;
            if self.ui.casilla(x, y + 5.0, "Ver sus barras en la pantalla", &mut ver) {
                self.cfg.juego.vida_grupo = ver;
                self.guardar_config();
            }
            if self.gr_boton(r(x + w - 90.0, y, 90.0, 24.0), "Salir", true) {
                self.comando_extra("GRUPO SALIR");
            }
        }
        self.fin_oscuro();
        if cerrar {
            self.v.party = false;
        }
    }

    fn fila_grupo(&mut self, f: R, m: &MiembroGrupo, es_lider: bool, mando: bool) {
        self.ui.rect(f, Color::new(0.0, 0.0, 0.0, 0.35));
        self.ui.borde(f, O_DORADO_OSC);
        let mut x = f.x + 8.0;
        if es_lider {
            let c = r(f.x + 4.0, f.y + 3.0, 14.0, 14.0);
            self.ui.rombo(c.x + 7.0, c.y + 7.0, 4.5, O_TITULO);
            self.ui.ayuda_si(c, "Líder del grupo");
            x += 12.0;
        }
        let botones = mando && !es_lider;
        let der = f.x + f.w - if botones { 104.0 } else { 6.0 };
        let nombre = self.ui.acortar(&m.nombre, 120.0, 12.0);
        self.gr_texto(&nombre, r(x, f.y + 2.0, 130.0, 15.0), 12.0, O_TEXTO, Alin::Izq);
        let ancho = self.ui.ancho_texto(&nombre, 12.0);
        let clase = self.ui.acortar(&format!("{} {}", nombre_clase(m.clase), m.nivel), der - x - ancho - 8.0, 11.0);
        self.gr_texto(&clase, r(x + ancho + 8.0, f.y + 2.0, der - x - ancho - 8.0, 15.0), 11.0, O_APAGADO, Alin::Izq);
        self.gr_barra(r(f.x + 8.0, f.y + 19.0, 84.0, 6.0), m.vida, VIDA);
        if m.mana != 255 {
            self.gr_barra(r(f.x + 8.0, f.y + 26.0, 84.0, 5.0), m.mana, MANA);
        }
        let (donde, c) = self.donde_esta(m);
        let donde = self.ui.acortar(&donde, der - f.x - 100.0, 11.0);
        self.gr_texto(&donde, r(f.x + 100.0, f.y + 18.0, der - f.x - 100.0, 14.0), 11.0, c, Alin::Izq);
        if botones {
            if self.gr_boton(r(der + 2.0, f.y + 6.0, 46.0, 22.0), "Líder", true) {
                self.comando_extra(format!("GRUPO LIDER {}", m.nombre));
            }
            self.ui.ayuda_si(r(der + 2.0, f.y + 6.0, 46.0, 22.0), "Que pase a mandar en el grupo");
            if self.gr_boton(r(der + 52.0, f.y + 6.0, 46.0, 22.0), "Echar", true) {
                self.comando_extra(format!("GRUPO ECHAR {}", m.nombre));
            }
        }
    }

    /// Las barras de los compañeros (a la izquierda) y la invitación sin contestar (arriba), sobre la vista.
    pub fn panel_grupo(&mut self) {
        let vista = self.vista();
        if self.cfg.juego.vida_grupo && self.grupo.miembros.len() > 1 {
            let mut y = vista.y + 96.0;
            for m in self.grupo.miembros.clone() {
                if m.nombre.eq_ignore_ascii_case(&self.user.nombre) {
                    continue;
                }
                let a = r(vista.x + 6.0, y, 92.0, 27.0);
                self.ui.rect(a, Color::new(0.0, 0.0, 0.0, 0.42));
                let c = if m.muerto || !m.cobra { O_APAGADO } else { crate::hud::COLOR_PARTY };
                let n = self.ui.acortar(&m.nombre, a.w - 6.0, 11.0);
                self.ui.texto_contorno(&n, a.x + 3.0, a.y + 1.0, 11.0, c, true);
                self.gr_barra(r(a.x + 3.0, a.y + 14.0, a.w - 6.0, 6.0), m.vida, VIDA);
                if m.mana != 255 {
                    self.gr_barra(r(a.x + 3.0, a.y + 20.0, a.w - 6.0, 4.0), m.mana, MANA);
                }
                let (donde, _) = self.donde_esta(&m);
                self.ui.ayuda_si(a, &format!("{}: {} nivel {}. {donde}.", m.nombre, nombre_clase(m.clase), m.nivel));
                y += 30.0;
            }
        }
        // Con la ventana abierta se contesta ahí.
        let Some(v) = self.grupo.avisos.last().filter(|_| !self.v.party).cloned() else { return };
        let a = r((vista.x + (vista.w - 290.0) / 2.0).round(), vista.y + 54.0 + self.battle.alto_panel(), 290.0, 74.0);
        self.ui.panel_oscuro(a);
        let (t, d) = texto_aviso(&v);
        let t = self.ui.acortar(&t, a.w - 20.0, 13.0);
        self.gr_texto(&t, r(a.x + 10.0, a.y + 7.0, a.w - 20.0, 17.0), 13.0, O_TITULO, Alin::Centro);
        self.gr_texto(&d, r(a.x + 10.0, a.y + 24.0, a.w - 20.0, 14.0), 11.0, O_APAGADO, Alin::Centro);
        let si = if v.pide { "Aceptar" } else { "Entrar" };
        let si = self.gr_boton(r(a.x + 45.0, a.y + 43.0, 95.0, 23.0), si, true);
        if si || self.gr_boton(r(a.x + 150.0, a.y + 43.0, 95.0, 23.0), "No", true) {
            self.contestar_grupo(&v.nombre, si);
        }
        // Un clic en el cartel no camina ni ataca en el mundo.
        if a.contiene(self.ui.mouse) && (self.ui.click || self.ui.click_der) {
            self.ui.click_usado = true;
        }
    }

    /// C-305: el pedido de amistad o de casamiento de otro, debajo de la invitación de grupo. Como ventana cortaba la pelea: no se podía
    /// caminar ni tomar pociones hasta contestarla.
    pub(crate) fn panel_pregunta(&mut self) {
        /// Lo que dura el pedido en el servidor.
        const DURA_S: f64 = 120.0;
        let Some((texto, comando, desde)) = self.v.pregunta_servidor.clone() else { return };
        if get_time() - desde > DURA_S {
            self.v.pregunta_servidor = None;
            return;
        }
        let vista = self.vista();
        let abajo = if self.v.party || self.grupo.avisos.is_empty() { 0.0 } else { 80.0 };
        let l = self.ui.envolver(&texto, 270.0, 12.0);
        let alto = 40.0 + l.len() as f32 * 15.0;
        let a = r((vista.x + (vista.w - 290.0) / 2.0).round(), vista.y + 54.0 + self.battle.alto_panel() + abajo, 290.0, alto);
        self.ui.panel_oscuro(a);
        for (i, t) in l.iter().enumerate() {
            self.gr_texto(t, r(a.x + 10.0, a.y + 7.0 + i as f32 * 15.0, a.w - 20.0, 15.0), 12.0, O_TITULO, Alin::Centro);
        }
        let si = self.gr_boton(r(a.x + 45.0, a.y + alto - 30.0, 95.0, 23.0), "Aceptar", true);
        if si || self.gr_boton(r(a.x + 150.0, a.y + alto - 30.0, 95.0, 23.0), "No", true) {
            self.v.pregunta_servidor = None;
        }
        if si {
            self.comando_extra(comando);
        }
        if a.contiene(self.ui.mouse) && (self.ui.click || self.ui.click_der) {
            self.ui.click_usado = true;
        }
    }
}

/// `grupo [lider|invitan|piden|pregunta|solo]` de la demostración, con datos de mentira.
pub fn demo(app: &mut App, arg: &str) {
    let m = |nombre: &str, clase, nivel, vida, mana, cobra, muerto, mapa| MiembroGrupo {
        nombre: nombre.into(), clase, nivel, vida, mana, lider: false, muerto, cobra, mapa, x: 50, y: 50,
    };
    let (aca, yo) = (app.mundo.mapa, app.user.nombre.clone());
    let mut l = vec![
        m(&yo, 1, 42, 100, 80, true, false, aca),
        m("Galadwen", 2, 41, 62, 35, true, false, aca),
        m("Thorgrim el Grande", 3, 44, 18, 255, false, false, aca),
        m("Nimue", 4, 39, 0, 0, false, true, aca),
        m("Sir Aldric", 8, 43, 90, 70, false, false, 34),
    ];
    let aviso = |pide| AvisoGrupo { nombre: "Galadwen".into(), pide, clase: 2, nivel: 41, cuantos: if pide { 0 } else { 3 }, quedan: 60 };
    match arg {
        "pregunta" => {
            app.v.pregunta_servidor = Some(("Galadwen quiere agregarte a su lista de amigos. ¿Aceptás?".into(), "NADA".into(), get_time()));
            (app.grupo.miembros, app.grupo.avisos) = (vec![], vec![aviso(false)]);
        }
        "solo" => (app.grupo.miembros, app.grupo.avisos) = (vec![], vec![]),
        "invitan" => (app.grupo.miembros, app.grupo.avisos) = (vec![], vec![aviso(false)]),
        "piden" => {
            l.truncate(3);
            (app.grupo.miembros, app.grupo.avisos) = (l, vec![aviso(true)]);
        }
        "lider" => (app.grupo.miembros, app.grupo.avisos) = (l, vec![]),
        _ => {
            l.swap(0, 1);
            (app.grupo.miembros, app.grupo.avisos) = (l, vec![]);
        }
    }
    app.v.party = !matches!(arg, "invitan" | "pregunta");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_cartel_dice_quien_y_que_quiere() {
        let mut a = AvisoGrupo { nombre: "Ana".into(), pide: false, clase: 1, nivel: 20, cuantos: 1, quedan: 60 };
        assert_eq!(texto_aviso(&a), ("Ana te invita a su grupo".into(), "Clérigo nivel 20".into()));
        a.cuantos = 3;
        assert_eq!(texto_aviso(&a).1, "Clérigo nivel 20. Son 3 en el grupo");
        a.pide = true;
        assert_eq!(texto_aviso(&a).0, "Ana quiere entrar a tu grupo");
    }
}

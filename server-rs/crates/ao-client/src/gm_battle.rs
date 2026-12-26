//! C-226: la solapa "Battle" del panel de `/MOD`, que sólo aparece conectado al servidor de
//! batalla. Los botones arman el `/BATTLE` de siempre con `PANEL` adelante, y el servidor contesta
//! acá (`PaqueteExtra::BattleGm`) en vez de llenar la consola (D-496).

use macroquad::prelude::*;

use ao_protocol::battle::{miles, tema_gm};

use crate::app::App;
use crate::gm_mod::{nick_cmd, VGmMod, S_BATTLE};
use crate::oscuro::{O_APAGADO, O_DORADO_OSC, O_TEXTO, O_TITULO};
use crate::ui::{r, Alin, OpcCampo, Trazo, R};

/// Lo último que contestó el servidor.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Datos {
    pub tema: u8,
    pub titulo: String,
    pub filas: Vec<Vec<String>>,
}

/// Lo de la solapa.
#[derive(Default)]
pub struct VBattle {
    pub datos: Option<Datos>,
    scroll: usize,
    pub monedas: String,
    pub motivo: String,
    pub temporada: String,
    /// Días sin arenas (D-510).
    pub dias: String,
    /// Jugadores del evento que se lanza (D-517).
    pub jugadores: String,
}

/// Una línea del recuadro: el rótulo de la izquierda, el texto y de qué fila de datos es.
#[derive(Debug, Clone, PartialEq)]
struct Linea {
    rotulo: String,
    texto: String,
    color: Color,
    fila: usize,
}

/// Alto de cada línea y ancho de los rótulos de la ficha.
const ALTO: f32 = 16.0;
const ROTULO: f32 = 82.0;

/// `/BATTLE PANEL MONEDAS nick n motivo`, o qué falta.
fn comando_monedas(nick: &str, n: &str, motivo: &str) -> Result<String, String> {
    let limpio: String = n.trim().chars().filter(|c| *c != '.').collect();
    let n = limpio.parse::<i64>().map_err(|_| "Escribí cuántas monedas: 500, o -500 para sacar.".to_string())?;
    if n == 0 || n.abs() > 1_000_000 {
        return Err("Entre 1 y 1.000.000 por vez, con - para sacar.".into());
    }
    if motivo.trim().is_empty() {
        return Err("Escribí el motivo: queda en el registro.".into());
    }
    Ok(format!("/BATTLE PANEL MONEDAS {} {n} {}", nick_cmd(nick), motivo.trim()))
}

fn comando_temporada(nick: &str, t: &str) -> Result<String, String> {
    match t.trim() {
        "" => Ok(format!("/BATTLE PANEL RESETSTATS {}", nick_cmd(nick))),
        t => match t.parse::<u16>() {
            Ok(t) if t > 0 => Ok(format!("/BATTLE PANEL RESETSTATS {} {t}", nick_cmd(nick))),
            _ => Err("La temporada es un número.".into()),
        },
    }
}

/// El evento empieza a los minutos de siempre (`GmMin` de `Battle.dat`).
fn comando_evento(modo: &str, jugadores: &str) -> Result<String, String> {
    match jugadores.trim() {
        "" => Ok(format!("/BATTLE PANEL EVENTO {modo}")),
        n if n.parse::<u16>().is_ok_and(|n| n >= 2 && n % 2 == 0) => Ok(format!("/BATTLE PANEL EVENTO {modo} {n}")),
        _ => Err("Los jugadores van en total y de a dos: 4, 6, 10. Vacío, los de siempre.".into()),
    }
}

fn comando_veto(nick: &str, dias: &str) -> Result<String, String> {
    match dias.trim().parse::<u16>() {
        Ok(d) if d <= 3650 => Ok(format!("/BATTLE PANEL BANRANKED {} {d}", nick_cmd(nick))),
        _ => Err("Escribí cuántos días sin arenas: 7, o 0 para que vuelva a jugar.".into()),
    }
}

/// La pregunta antes de un comando de esta solapa que cambia algo.
pub fn pregunta(cmd: &str) -> Option<String> {
    let mut p = cmd.strip_prefix("/BATTLE PANEL ")?.splitn(4, ' ');
    let (que, nick) = (p.next()?, p.next()?.replace('+', " "));
    let (n, motivo) = (p.next(), p.next());
    let nick = if nick.eq_ignore_ascii_case("yo") { "tu personaje".to_string() } else { nick };
    Some(match (que, n, motivo) {
        ("CONGELAR", ..) => format!("¿Congelar a {nick}? Va a poder jugar, pero sin ganar monedas ni aparecer en el ranking."),
        ("BANRANKED", Some("0"), _) => format!("¿Dejar que {nick} vuelva a jugar arenas?"),
        ("BANRANKED", Some(d), _) => {
            format!("¿Dejar a {nick} sin arenas por {d} {}? Puede jugar todo lo demás.", if d == "1" { "día" } else { "días" })
        }
        ("MONEDAS", Some(n), Some(m)) => {
            let cuantas = miles(n.trim_start_matches('-').parse().ok()?);
            if n.starts_with('-') {
                format!("¿Sacarle {cuantas} monedas a {nick}? Motivo: {m}.")
            } else {
                format!("¿Darle {cuantas} monedas a {nick}? Motivo: {m}.")
            }
        }
        ("RESETSTATS", t, _) => {
            let t = t.map_or("la temporada de ahora".to_string(), |t| format!("la temporada {t}"));
            format!("¿Borrar las estadísticas de {nick} en {t}? No se puede deshacer.")
        }
        _ => return None,
    })
}

/// "12" = "+12"; "0" = "sin monedas".
fn cobro(n: &str) -> String {
    if n == "0" {
        "sin monedas".into()
    } else {
        format!("+{n}")
    }
}

/// Lo que se lee de cada fila según el tema; `envolver` parte el texto en renglones del ancho dado.
fn lineas(d: &Datos, ancho: f32, envolver: impl Fn(&str, f32) -> Vec<String>) -> Vec<Linea> {
    let mut v = Vec::new();
    let mut poner = |fila: usize, rotulo: &str, texto: &str, sangria: f32, color: Color| {
        for (i, t) in envolver(texto, ancho - sangria).into_iter().enumerate() {
            v.push(Linea { rotulo: if i == 0 { rotulo.to_string() } else { String::new() }, texto: t, color, fila });
        }
    };
    for (i, f) in d.filas.iter().enumerate() {
        match (d.tema, &f[..]) {
            (tema_gm::FICHA, [que, valor]) => poner(i, que, valor, ROTULO, O_TEXTO),
            (tema_gm::DENUNCIAS, [cuando, quien, contra, motivo]) => {
                poner(i, "", &format!("{cuando}  {quien} contra {contra}"), 0.0, O_TITULO);
                poner(i, "", motivo, 0.0, O_TEXTO);
            }
            (tema_gm::MUERTES, [cuando, ase, vic, monedas, detalle]) => {
                poner(i, "", &format!("{cuando}  {ase} mató a {vic}  {}", cobro(monedas)), 0.0, O_TEXTO);
                poner(i, "", detalle, 0.0, O_APAGADO);
            }
            _ => poner(i, "", &f.join("  "), 0.0, O_TEXTO),
        }
    }
    v
}

impl App {
    /// Contestó el servidor. Sin el panel abierto no hay dónde mostrarlo: se cerró mientras tanto.
    pub fn recibir_gm_battle(&mut self, d: Datos) {
        let Some(v) = self.v.gm_mod.as_mut() else { return };
        if d.tema != tema_gm::AVISO {
            v.battle.scroll = 0;
            v.battle.datos = Some(d);
            // La ficha que se pide sola después de un cambio no tapa lo que se hizo.
            v.aviso.take_if(|a| a.0.starts_with("Enviado:"));
            return;
        }
        // Lo que se hizo; si se estaba viendo la ficha, se pide de nuevo para que se note.
        v.aviso = Some((d.titulo, false));
        let ficha = v.battle.datos.as_ref().filter(|x| x.tema == tema_gm::FICHA).map(|x| nick_cmd(&x.titulo));
        if let (S_BATTLE, Some(n)) = (v.solapa, ficha) {
            self.comando_extra(format!("BATTLE PANEL INFO {n}"));
        }
    }

    /// La solapa entera. Devuelve el comando a mandar y si hay que confirmarlo.
    pub(crate) fn gm_battle(&mut self, c: R, v: &mut VGmMod) -> Option<(String, bool)> {
        let mut accion: Option<Result<(String, bool), String>> = None;
        let n = nick_cmd(&v.nick);
        let (w, medio) = (214.0, 104.0);
        let mut y = c.y;
        let boton = |app: &mut App, x: f32, y: f32, w: f32, t: &str| app.ui.boton_oscuro(r(c.x + x, y, w, 24.0), t, true);
        if boton(self, 0.0, y, medio, "Ver ficha") {
            accion = Some(Ok((format!("/BATTLE PANEL INFO {n}"), false)));
        }
        if boton(self, medio + 6.0, y, medio, "Denuncias") {
            accion = Some(Ok(("/BATTLE PANEL DENUNCIAS".into(), false)));
        }
        y += 38.0;
        self.etiqueta_oscura("Moderar", c.x, y);
        y += 20.0;
        if boton(self, 0.0, y, w, "Mandar a la base") {
            accion = Some(Ok((format!("/BATTLE PANEL SACAR {n}"), false)));
        }
        y += 28.0;
        if boton(self, 0.0, y, medio, "Congelar") {
            accion = Some(Ok((format!("/BATTLE PANEL CONGELAR {n}"), true)));
        }
        if boton(self, medio + 6.0, y, medio, "Descongelar") {
            accion = Some(Ok((format!("/BATTLE PANEL DESCONGELAR {n}"), false)));
        }
        y += 28.0;
        self.ui.campo("gmbat.dias", r(c.x, y + 1.0, 44.0, 22.0), &mut v.battle.dias, OpcCampo { clave: false, max: 4, solo_numeros: true });
        if boton(self, 50.0, y, w - 50.0, "Días sin arenas") {
            accion = Some(comando_veto(&v.nick, &v.battle.dias).map(|c| (c, true)));
        }
        y += 32.0;
        let campo_x = c.x + 64.0;
        self.etiqueta_oscura("Monedas", c.x, y + 3.0);
        let a = r(campo_x, y, 60.0, 22.0);
        let dar = boton(self, 130.0, y, w - 130.0, "Dar o sacar");
        self.ui.campo("gmbat.monedas", a, &mut v.battle.monedas, OpcCampo { clave: false, max: 9, solo_numeros: false });
        self.ui.ayuda_si(a, "Con - adelante, se las saca.");
        y += 26.0;
        self.etiqueta_oscura("Motivo", c.x, y + 3.0);
        let a = r(campo_x, y, w - 64.0, 22.0);
        self.ui.campo("gmbat.motivo", a, &mut v.battle.motivo, OpcCampo { clave: false, max: 80, solo_numeros: false });
        if dar {
            accion = Some(comando_monedas(&v.nick, &v.battle.monedas, &v.battle.motivo).map(|c| (c, true)));
        }
        y += 32.0;
        self.etiqueta_oscura("Temporada (vacío: la de ahora)", c.x, y);
        y += 18.0;
        self.ui.campo("gmbat.temporada", r(c.x, y + 1.0, 44.0, 22.0), &mut v.battle.temporada, OpcCampo { clave: false, max: 3, solo_numeros: true });
        if boton(self, 50.0, y, w - 50.0, "Borrar estadísticas") {
            accion = Some(comando_temporada(&v.nick, &v.battle.temporada).map(|c| (c, true)));
        }
        y += 28.0;
        if boton(self, 0.0, y, w, "Ver temporada") {
            accion = Some(Ok(("/BATTLE PANEL TEMPORADA".into(), false)));
        }
        y += 32.0;
        self.etiqueta_oscura("Lanzar evento, con jugadores:", c.x, y + 3.0);
        let a = r(c.x + w - 34.0, y, 34.0, 22.0);
        self.ui.campo("gmbat.jugadores", a, &mut v.battle.jugadores, OpcCampo { clave: false, max: 2, solo_numeros: true });
        self.ui.ayuda_si(a, "En total, de a dos. Vacío: los que hacen falta siempre.");
        y += 26.0;
        for (x, ancho, t, modo) in [
            (0.0, 52.0, "Bandera", "BANDERA"),
            (54.0, 46.0, "Colina", "COLINA"),
            (102.0, 48.0, "Bandos", "BANDOS"),
            (152.0, 62.0, "Suspender", "CANCELAR"),
        ] {
            if boton(self, x, y, ancho, t) {
                let n = if modo == "CANCELAR" { "" } else { &v.battle.jugadores };
                accion = Some(comando_evento(modo, n).map(|c| (c, false)));
            }
        }
        y += 28.0;
        for (i, (t, que)) in [("Abrir torneo", ""), ("Suspenderlo", " CANCELAR")].into_iter().enumerate() {
            if boton(self, i as f32 * 108.0, y, 106.0, t) {
                accion = Some(Ok((format!("/BATTLE PANEL TORNEO{que}"), false)));
            }
        }

        // Lo que contestó el servidor.
        let caja = r(c.x + w + 18.0, c.y, c.w - w - 18.0, c.h);
        let Some(d) = v.battle.datos.clone() else {
            self.ui.rect(caja, Color::new(0.0, 0.0, 0.0, 0.35));
            self.ui.borde(caja, O_DORADO_OSC);
            let t = "Elegí un personaje arriba y tocá \"Ver ficha\", o mirá las denuncias.";
            self.ui.texto_caja(t, caja, Alin::Centro, 12.0, O_APAGADO, false, Trazo::Sombra);
            return self.gm_battle_accion(accion, v);
        };
        let de_dos = matches!(d.tema, tema_gm::MUERTES);
        let tw = caja.w - if de_dos { 100.0 } else { 0.0 };
        self.ui.texto_caja(&self.ui.acortar(&d.titulo, tw, 14.0), r(caja.x, caja.y, tw, 20.0), Alin::Izq, 14.0, O_TITULO, true, Trazo::Sombra);
        if de_dos && self.ui.boton_oscuro(r(caja.x + caja.w - 92.0, caja.y - 2.0, 92.0, 22.0), "Denuncias", true) {
            accion = Some(Ok(("/BATTLE PANEL DENUNCIAS".into(), false)));
        }
        let lista = r(caja.x, caja.y + 24.0, caja.w, caja.h - 24.0);
        let ls = lineas(&d, lista.w - 24.0, |t, w| self.ui.envolver(t, w, 12.0));
        let elegible = d.tema == tema_gm::DENUNCIAS;
        let mut scroll = v.battle.scroll;
        let sobre = |f: &R, m: Vec2| f.contiene(m);
        let visibles = self.gm_filas(lista, ls.len(), ALTO, &mut scroll);
        let bajo = visibles.iter().find(|(_, f)| sobre(f, self.ui.mouse)).map(|(i, _)| ls[*i].fila);
        for (i, f) in visibles {
            let l = &ls[i];
            if elegible && bajo == Some(l.fila) {
                self.ui.rect(f, Color::new(1.0, 0.9, 0.6, 0.07));
                if sobre(&f, self.ui.mouse) && self.ui.click && !self.ui.click_usado {
                    self.ui.click_usado = true;
                    if let [_, quien, contra, _] = &d.filas[l.fila][..] {
                        v.nick = contra.clone();
                        accion = Some(Ok((format!("/BATTLE PANEL ENTRE {} {}", nick_cmd(contra), nick_cmd(quien)), false)));
                    }
                }
            }
            let sangria = if d.tema == tema_gm::FICHA { ROTULO } else { 0.0 };
            if !l.rotulo.is_empty() {
                self.gm_texto(&l.rotulo, f.x + 6.0, f.y, ROTULO - 8.0, 12.0, O_TITULO);
            }
            self.gm_texto(&l.texto, f.x + 6.0 + sangria, f.y, f.w - 8.0 - sangria, 12.0, l.color);
        }
        v.battle.scroll = scroll;
        if elegible && bajo.is_some() {
            self.ui.ayuda_si(lista, "Clic en una denuncia: las últimas 20 muertes entre los dos.");
        }
        self.gm_battle_accion(accion, v)
    }

    fn gm_battle_accion(&mut self, a: Option<Result<(String, bool), String>>, v: &mut VGmMod) -> Option<(String, bool)> {
        match a? {
            Ok(x) => Some(x),
            Err(e) => {
                v.aviso = Some((e, true));
                None
            }
        }
    }
}

/// Datos de mentira para `/PROBARVENTANA GMMOD 5`: "ficha", "denuncias" o "muertes".
pub fn demo(cual: &str) -> VBattle {
    let f = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let datos = match cual {
        "denuncias" => Datos {
            tema: tema_gm::DENUNCIAS,
            titulo: "Denuncias, de la última para atrás".into(),
            filas: vec![
                f(&["24/12/2026 21:40:12", "Carla", "Pepe", "se deja matar por el hermano en la esquina de abajo"]),
                f(&["24/12/2026 20:15:44", "Beto", "Ana María", "me insultó"]),
            ],
        },
        "muertes" => Datos {
            tema: tema_gm::MUERTES,
            titulo: "Últimas 2 muertes: Pepe 1, Carla 1".into(),
            filas: vec![
                f(&["24/12/2026 21:38:02", "Pepe", "Carla", "12", "muerte 12 (coliseo)"]),
                f(&["24/12/2026 21:30:55", "Carla", "Pepe", "0", "víctima pasiva 0 (novatos)"]),
            ],
        },
        _ => Datos {
            tema: tema_gm::FICHA,
            titulo: "Pepe".into(),
            filas: vec![
                f(&["Personaje", "Mago Elfo, conectado, Coliseo (118-50-42)"]),
                f(&["Monedas", "1.250 (ganó 4.050 y gastó 2.800 en total)"]),
                f(&["Equipo", "poder 2,00"]),
                f(&["Racha", "3 (la más larga, 11)"]),
                f(&["Hoy", "mató 14, murió 6, asist. 3, K/D 2,33, monedas 160"]),
                f(&["Sospecha", "24/12/2026 21:30:55 Carla mató a Pepe, que no se defendió"]),
            ],
        },
    };
    VBattle { datos: Some(datos), ..Default::default() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comandos_del_panel() {
        assert_eq!(comando_monedas("Ana María", "1.500", " premio del torneo ").unwrap(), "/BATTLE PANEL MONEDAS Ana+María 1500 premio del torneo");
        assert_eq!(comando_monedas("Pepe", "-200", "abuso").unwrap(), "/BATTLE PANEL MONEDAS Pepe -200 abuso");
        for (n, m) in [("", "x"), ("0", "x"), ("mil", "x"), ("2000000", "x"), ("100", "  ")] {
            assert!(comando_monedas("Pepe", n, m).is_err(), "{n:?} {m:?}");
        }
        assert_eq!(comando_temporada("Pepe", "").unwrap(), "/BATTLE PANEL RESETSTATS Pepe");
        assert_eq!(comando_temporada("Pepe", " 2 ").unwrap(), "/BATTLE PANEL RESETSTATS Pepe 2");
        assert!(comando_temporada("Pepe", "0").is_err());
        assert_eq!(comando_evento("COLINA", " ").unwrap(), "/BATTLE PANEL EVENTO COLINA");
        assert_eq!(comando_evento("BANDERA", "6").unwrap(), "/BATTLE PANEL EVENTO BANDERA 6");
        assert!(comando_evento("BANDERA", "5").is_err() && comando_evento("BANDERA", "0").is_err());
    }

    #[test]
    fn preguntas() {
        let p = |c: &str| pregunta(&format!("/BATTLE PANEL {c}")).unwrap_or_default();
        assert_eq!(p("MONEDAS Ana+María -1500 dejarse matar"), "¿Sacarle 1.500 monedas a Ana María? Motivo: dejarse matar.");
        assert_eq!(p("MONEDAS Pepe 20 premio"), "¿Darle 20 monedas a Pepe? Motivo: premio.");
        assert_eq!(comando_veto("Ana María", "7").unwrap(), "/BATTLE PANEL BANRANKED Ana+María 7");
        assert!(comando_veto("Pepe", "").is_err());
        assert_eq!(p("BANRANKED Ana+María 1"), "¿Dejar a Ana María sin arenas por 1 día? Puede jugar todo lo demás.");
        assert_eq!(p("BANRANKED Pepe 0"), "¿Dejar que Pepe vuelva a jugar arenas?");
        assert_eq!(p("RESETSTATS Pepe"), "¿Borrar las estadísticas de Pepe en la temporada de ahora? No se puede deshacer.");
        assert_eq!(p("RESETSTATS Pepe 2"), "¿Borrar las estadísticas de Pepe en la temporada 2? No se puede deshacer.");
        assert!(p("CONGELAR yo").starts_with("¿Congelar a tu personaje?"));
        assert_eq!(pregunta("/BAN Pepe"), None);
    }

    /// Cada tema tiene sus renglones, y los partidos no repiten el rótulo.
    #[test]
    fn renglones() {
        let partir = |t: &str, _: f32| t.split(", ").map(str::to_string).collect::<Vec<_>>();
        let de = |cual: &str| lineas(&demo(cual).datos.unwrap(), 400.0, partir);
        let l = de("ficha");
        assert_eq!((l[0].rotulo.as_str(), l[0].texto.as_str(), l[0].fila), ("Personaje", "Mago Elfo", 0));
        assert_eq!((l[1].rotulo.as_str(), l[1].texto.as_str(), l[1].fila), ("", "conectado", 0));
        let l = de("denuncias");
        assert_eq!(l.iter().map(|l| l.fila).collect::<Vec<_>>(), [0, 0, 1, 1]);
        assert!(l[2].texto.ends_with("Beto contra Ana María"));
        let l = de("muertes");
        assert!(l[0].texto.ends_with("Pepe mató a Carla  +12"));
        // Una fila con otra cantidad de columnas no se pierde.
        let raro = Datos { tema: tema_gm::FICHA, titulo: String::new(), filas: vec![vec!["a".into()]] };
        assert_eq!(lineas(&raro, 400.0, partir)[0].texto, "a");
    }
}

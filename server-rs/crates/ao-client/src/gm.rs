//! Ventanas de GM del cliente viejo: `frmPanelGm` (el panel con un botón por comando),
//! `frmCambiaMotd` (editar el mensaje del día) y los `InputBox` / `MsgBox` que usaban.
//!
//! Los botones no arman paquetes: escriben el comando (`/IRA nick`, `/CARCEL nick@motivo@10`...)
//! y lo pasan por [`App::comando`], el mismo camino que el chat (`ParseUserCommand` en el viejo),
//! así el formato se valida en un solo lugar.

use ao_protocol::ClientPacket as C;
use macroquad::prelude::*;

use crate::app::*;
use crate::clasica_ventanas::{centrado, sub, FILA};
use crate::ui::{self, r, OpcCampo};

/// Un botón del panel. Las posiciones son las del `.frm` en twips (÷ 15 = píxeles), relativas
/// al `Frame` de su solapa.
struct Boton {
    solapa: u8,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    texto: &'static str,
    /// Comando: `{n}` es el nick elegido y `{0}`, `{1}`... las respuestas de `pasos`.
    comando: &'static str,
    /// Un `InputBox` por elemento.
    pasos: &'static [&'static str],
    /// "¿Seguro...?" (vacío = sin confirmación).
    confirmar: &'static str,
    /// La última respuesta puede quedar vacía.
    vacio_ok: bool,
}

const fn b(
    solapa: u8,
    x: i32,
    y: i32,
    w: i32,
    texto: &'static str,
    comando: &'static str,
) -> Boton {
    Boton {
        solapa,
        x,
        y,
        w,
        h: 315,
        texto,
        comando,
        pasos: &[],
        confirmar: "",
        vacio_ok: false,
    }
}

const fn bc(
    solapa: u8,
    x: i32,
    y: i32,
    w: i32,
    texto: &'static str,
    comando: &'static str,
    confirmar: &'static str,
) -> Boton {
    Boton {
        solapa,
        x,
        y,
        w,
        h: 315,
        texto,
        comando,
        pasos: &[],
        confirmar,
        vacio_ok: false,
    }
}

#[allow(clippy::too_many_arguments)]
const fn bp(
    solapa: u8,
    x: i32,
    y: i32,
    w: i32,
    texto: &'static str,
    comando: &'static str,
    pasos: &'static [&'static str],
    confirmar: &'static str,
) -> Boton {
    Boton {
        solapa,
        x,
        y,
        w,
        h: 315,
        texto,
        comando,
        pasos,
        confirmar,
        vacio_ok: false,
    }
}

/// Solapas, en el orden de los botones `TabStrip` del formulario (de izquierda a derecha).
const SOLAPAS: [(&str, f32); 6] = [
    ("Mensajes", 57.0),
    ("Info", 33.0),
    ("Jugador", 49.0),
    ("Yo", 33.0),
    ("Mundo", 57.0),
    ("Admin", 49.0),
];
const S_MENSAJES: u8 = 0;
const S_INFO: u8 = 1;
const S_JUGADOR: u8 = 2;
const S_YO: u8 = 3;
const S_MUNDO: u8 = 4;
const S_ADMIN: u8 = 5;
/// Alto del `Frame` de cada solapa (twips).
const ALTO_SOLAPA: [i32; 6] = [1455, 2415, 7695, 1935, 2415, 1815];

const MSG: &[&str] = &["Escriba el mensaje."];
const CLAN: &[&str] = &["Escriba el nombre del clan."];

#[rustfmt::skip]
const BOTONES: &[Boton] = &[
    // ---- Message
    b(S_MENSAJES, 240, 120, 855, "/HORA", "/HORA"),
    b(S_MENSAJES, 1320, 120, 1335, "/MOTDCAMBIA", "/MOTDCAMBIA"),
    bp(S_MENSAJES, 2880, 120, 855, "/TALKAS", "/TALKAS {0}", MSG, ""),
    bp(S_MENSAJES, 240, 600, 1095, "/GMSG", "/GMSG {0}", MSG, ""),
    bp(S_MENSAJES, 1440, 600, 1095, "/RMSG", "/RMSG {0}", MSG, ""),
    bp(S_MENSAJES, 2640, 600, 1095, "/SMSG", "/SMSG {0}", MSG, ""),
    bp(S_MENSAJES, 240, 1080, 1095, "/REALMSG", "/REALMSG {0}", MSG, ""),
    bp(S_MENSAJES, 1440, 1080, 1095, "/CAOSMSG", "/CAOSMSG {0}", MSG, ""),
    bp(S_MENSAJES, 2640, 1080, 1095, "/CIUMSG", "/CIUMSG {0}", MSG, ""),
    // ---- Info
    b(S_INFO, 480, 120, 1335, "/SHOW SOS", "/SHOW SOS"),
    bc(S_INFO, 2160, 120, 1335, "/BORRAR SOS", "/BORRAR SOS", "¿Seguro desea borrar el SOS?"),
    b(S_INFO, 480, 600, 1335, "/TRABAJANDO", "/TRABAJANDO"),
    b(S_INFO, 2160, 600, 1335, "/OCULTANDO", "/OCULTANDO"),
    bp(S_INFO, 480, 1080, 1335, "/NENE", "/NENE {0}", &["Indique el mapa."], ""),
    b(S_INFO, 2160, 1080, 1335, "/ONLINEMAP", "/ONLINEMAP"),
    b(S_INFO, 480, 1560, 1335, "/ONLINEREAL", "/ONLINEREAL"),
    b(S_INFO, 2160, 1560, 1335, "/ONLINECAOS", "/ONLINECAOS"),
    b(S_INFO, 480, 2040, 3015, "/ONLINEGM", "/ONLINEGM"),
    // ---- Player (todos actúan sobre el nick elegido)
    b(S_JUGADOR, 120, 960, 1095, "/IRCERCA", "/IRCERCA {n}"),
    bp(S_JUGADOR, 1320, 960, 1095, "/TELEP", "/TELEP {n} {0}", &["Indique la posición (MAPA X Y)."], ""),
    b(S_JUGADOR, 2520, 960, 1095, "/SUM", "/SUM {n}"),
    b(S_JUGADOR, 120, 1320, 1095, "/DONDE", "/DONDE {n}"),
    b(S_JUGADOR, 2520, 1320, 1095, "/IRA", "/IRA {n}"),
    b(S_JUGADOR, 120, 1920, 1095, "/INFO", "/INFO {n}"),
    b(S_JUGADOR, 1320, 1920, 1095, "/STAT", "/STAT {n}"),
    b(S_JUGADOR, 2520, 1920, 1095, "/BAL", "/BAL {n}"),
    b(S_JUGADOR, 120, 2280, 1095, "/INV", "/INV {n}"),
    b(S_JUGADOR, 1320, 2280, 1095, "/BOV", "/BOV {n}"),
    b(S_JUGADOR, 2520, 2280, 1095, "/SKILLS", "/SKILLS {n}"),
    b(S_JUGADOR, 120, 2880, 1095, "/NICK2IP", "/NICK2IP {n}"),
    b(S_JUGADOR, 1320, 2880, 1095, "/LASTIP", "/LASTIP {n}"),
    b(S_JUGADOR, 2520, 2880, 1095, "/LASTEMAIL", "/LASTEMAIL {n}"),
    b(S_JUGADOR, 120, 3480, 1095, "/PENAS", "/PENAS {n}"),
    bp(S_JUGADOR, 1320, 3480, 1095, "/CARCEL", "/CARCEL {n}@{0}@{1}", &["Escriba el motivo de la pena.", "Indique el tiempo de condena (entre 0 y 60 minutos)."], ""),
    bp(S_JUGADOR, 2520, 3480, 1335, "/ADVERTENCIA", "/ADVERTENCIA {n}@{0}", &["Escriba el motivo de la advertencia."], ""),
    b(S_JUGADOR, 120, 3840, 1095, "/ECHAR", "/ECHAR {n}"),
    b(S_JUGADOR, 1320, 3840, 1095, "/SILENCIAR", "/SILENCIAR {n}"),
    bp(S_JUGADOR, 2520, 3840, 1335, "/BORRARPENA", "/BORRARPENA {n}@{0}@{1}", &["Indique el número de la pena a borrar.", "Escriba el texto que la reemplaza."], "¿Seguro desea borrar la pena {0} a {n}?"),
    bp(S_JUGADOR, 120, 4200, 1095, "/BAN", "/BAN {n}@{0}", &["Escriba el motivo del ban."], "¿Seguro desea banear a {n}?"),
    bc(S_JUGADOR, 1320, 4200, 1095, "/UNBAN", "/UNBAN {n}", "¿Seguro desea unbanear a {n}?"),
    bc(S_JUGADOR, 2520, 4200, 1335, "/RAJARCLAN", "/RAJARCLAN {n}", "¿Seguro desea expulsar a {n} de su clan?"),
    b(S_JUGADOR, 120, 4800, 1095, "/REVIVIR", "/REVIVIR {n}"),
    bc(S_JUGADOR, 1320, 4800, 1095, "/EJECUTAR", "/EJECUTAR {n}", "¿Seguro desea ejecutar a {n}?"),
    bc(S_JUGADOR, 120, 5160, 1095, "/CONDEN", "/CONDEN {n}", "¿Seguro desea volver criminal a {n}?"),
    b(S_JUGADOR, 1320, 5160, 1095, "/PERDON", "/PERDON {n}"),
    bc(S_JUGADOR, 2520, 5160, 1095, "/RAJAR", "/RAJAR {n}", "¿Seguro desea resetear la facción de {n}?"),
    b(S_JUGADOR, 120, 5760, 1095, "/ESTUPIDO", "/ESTUPIDO {n}"),
    b(S_JUGADOR, 1320, 5760, 1335, "/NOESTUPIDO", "/NOESTUPIDO {n}"),
    bc(S_JUGADOR, 120, 6480, 1815, "/NOCAOS", "/NOCAOS {n}", "¿Seguro desea expulsar a {n} de la legión oscura?"),
    bc(S_JUGADOR, 2040, 6480, 1815, "/NOREAL", "/NOREAL {n}", "¿Seguro desea expulsar a {n} de la armada real?"),
    bc(S_JUGADOR, 120, 6960, 2295, "/ACEPTCONSE", "/ACEPTCONSE {n}", "¿Seguro desea aceptar a {n} como consejero real?"),
    bc(S_JUGADOR, 120, 7320, 2295, "/ACEPTCONSECAOS", "/ACEPTCONSECAOS {n}", "¿Seguro desea aceptar a {n} como consejero del caos?"),
    Boton { solapa: S_JUGADOR, x: 2520, y: 6960, w: 1335, h: 675, texto: "/KICKCONSE", comando: "/KICKCONSE {n}", pasos: &[], confirmar: "¿Seguro desea destituir a {n} de su cargo de consejero?", vacio_ok: false },
    // ---- Me
    b(S_YO, 600, 120, 1215, "/INVISIBLE", "/INVISIBLE"),
    b(S_YO, 2280, 120, 1215, "/IGNORADO", "/IGNORADO"),
    b(S_YO, 600, 600, 1215, "/NAVE", "/NAVE"),
    b(S_YO, 2280, 600, 1215, "/SHOWNAME", "/SHOWNAME"),
    Boton { solapa: S_YO, x: 600, y: 1080, w: 1215, h: 315, texto: "/CHATCOLOR", comando: "/CHATCOLOR {0}", pasos: &["Defina el color (R G B). Deje en blanco para usar el default."], confirmar: "", vacio_ok: true },
    bp(S_YO, 2280, 1080, 1215, "/SETDESC", "/SETDESC {0}", &["Escriba una DESC."], ""),
    bp(S_YO, 600, 1560, 2895, "/REM", "/REM {0}", &["Escriba el comentario."], ""),
    // ---- World
    b(S_MUNDO, 720, 120, 1095, "/LLUVIA", "/LLUVIA"),
    b(S_MUNDO, 2280, 120, 1095, "/LIMPIAR", "/LIMPIAR"),
    b(S_MUNDO, 720, 720, 2655, "/CC", "/CC"),
    bp(S_MUNDO, 720, 1200, 1095, "/CT", "/CT {0}", &["Indique la posición donde lleva el portal (MAPA X Y)."], ""),
    bc(S_MUNDO, 2280, 1200, 1095, "/DT", "/DT", "¿Seguro desea destruir el portal?"),
    bp(S_MUNDO, 720, 1680, 1095, "/CI", "/CI {0}", &["Indique el número del objeto a crear."], "¿Seguro desea crear el objeto {0}?"),
    bc(S_MUNDO, 2280, 1680, 1095, "/DEST", "/DEST", "¿Seguro desea destruir el objeto sobre el que está parado?"),
    b(S_MUNDO, 720, 2040, 1095, "/PISO", "/PISO"),
    bc(S_MUNDO, 2280, 2040, 1095, "/MASSDEST", "/MASSDEST", "¿Seguro desea destruir todos los items del mapa?"),
    // ---- Admin
    bp(S_ADMIN, 240, 120, 1095, "/IP2NICK", "/IP2NICK {0}", &["Escriba la ip."], ""),
    Boton { solapa: S_ADMIN, x: 1440, y: 120, w: 975, h: 315, texto: "/BANIP", comando: "/BANIP {0} {1}", pasos: &["Escriba el ip o el nick del PJ.", "Escriba el motivo del ban."], confirmar: "¿Seguro desea banear la ip {0}?", vacio_ok: false },
    bp(S_ADMIN, 2520, 120, 1215, "/UNBANIP", "/UNBANIP {0}", &["Escriba el ip."], "¿Seguro desea unbanear la ip {0}?"),
    b(S_ADMIN, 240, 480, 1095, "/BANIPLIST", "/BANIPLIST"),
    b(S_ADMIN, 1440, 480, 2295, "/BANIPRELOAD", "/BANIPRELOAD"),
    bp(S_ADMIN, 480, 1080, 1335, "/SHOWCMSG", "/SHOWCMSG {0}", &["Escriba el nombre del clan que desea escuchar."], ""),
    bp(S_ADMIN, 1920, 1080, 1575, "/MIEMBROSCLAN", "/MIEMBROSCLAN {0}", CLAN, ""),
    bp(S_ADMIN, 480, 1440, 3015, "/BANCLAN", "/BANCLAN {0}", CLAN, "¿Seguro desea banear al clan {0}?"),
];

/// Separaciones entre los grupos de botones de la solapa *Player*: en el formulario son de 16
/// píxeles; acá se dejan en 8 para que el panel (565 de alto en el viejo, más la barra de
/// título) entre en la pantalla de 800×600.
const GRUPOS_JUGADOR: [i32; 8] = [960, 1920, 2880, 3480, 4800, 5760, 6480, 6960];

/// Posición vertical (en píxeles, dentro del marco) de un control de la solapa `solapa` que en
/// el `.frm` está en `y` twips.
fn y_control(solapa: usize, y: i32) -> f32 {
    let px = y as f32 / 15.0;
    if solapa != S_JUGADOR as usize {
        return px;
    }
    px - 8.0 * GRUPOS_JUGADOR.iter().filter(|g| y >= **g).count() as f32
}

/// Alto en píxeles del marco de la solapa.
fn alto_marco(solapa: usize) -> f32 {
    let h = ALTO_SOLAPA[solapa] as f32 / 15.0;
    if solapa == S_JUGADOR as usize {
        h - 8.0 * GRUPOS_JUGADOR.len() as f32
    } else {
        h
    }
}

/// Reemplaza `{n}` por el nick y `{0}`, `{1}`... por las respuestas.
/// El nick de un pedido de ayuda: el servidor manda "hh:mm:ss NOMBRE" (`Cola::push`); el cliente viejo lo
/// sacaba con `mid$(…, 10)`.
pub fn nick_del_sos(linea: &str) -> String {
    linea.chars().skip(9).collect()
}

/// El comando de una plantilla con lo que se contestó. En /BANIP la primera respuesta es el nick (en /TELEP ya
/// viene en la plantilla y la respuesta es "MAPA X Y").
fn completar(plantilla: &str, respuestas: &[String]) -> String {
    let mut r = respuestas.to_vec();
    if plantilla.starts_with("/BANIP ") {
        r[0] = con_mas(plantilla, &r[0]);
    }
    armar(plantilla, "", &r)
}

/// /BANIP y /TELEP separan por espacios: el nick va con '+' (el servidor lo vuelve a poner).
fn con_mas(plantilla: &str, nick: &str) -> String {
    if plantilla.starts_with("/TELEP ") || plantilla.starts_with("/BANIP ") {
        nick.trim().replace(' ', "+")
    } else {
        nick.to_string()
    }
}

pub fn armar(plantilla: &str, nick: &str, respuestas: &[String]) -> String {
    let mut s = plantilla.replace("{n}", nick);
    for (i, r) in respuestas.iter().enumerate() {
        s = s.replace(&format!("{{{i}}}"), r);
    }
    s.trim_end().to_string()
}

/// `cmdOk_Click` de `frmCambiaMotd`: cada línea tiene que terminar con `~R~G~B~negrita~cursiva`
/// (exactamente cinco `~` y algo después del último). Devuelve el número de la primera línea
/// mal formada.
pub fn validar_motd(texto: &str) -> Result<(), usize> {
    for (i, l) in texto.split('\n').enumerate() {
        let l = l.trim_end_matches('\r');
        // El viejo no cuenta un `~` que sea la última letra de la línea.
        let n = l
            .char_indices()
            .filter(|(p, c)| *c == '~' && p + 1 < l.len())
            .count();
        if n != 5 {
            return Err(i + 1);
        }
    }
    Ok(())
}

/// Texto del MOTD como lo manda el cliente viejo: sin el salto final y con `\r\n` entre líneas.
pub fn motd_para_enviar(texto: &str) -> String {
    let lineas: Vec<&str> = texto
        .split('\n')
        .map(|l| l.trim_end_matches('\r'))
        .collect();
    let mut fin = lineas.len();
    while fin > 0 && lineas[fin - 1].is_empty() {
        fin -= 1;
    }
    lineas[..fin].join("\r\n")
}

/// Colores de los botones de `frmCambiaMotd`.
const COLORES_MOTD: [(&str, &str); 8] = [
    ("Azul", "~50~70~250"),
    ("Rojo", "~255~0~0"),
    ("Blanco", "~255~255~255"),
    ("Gris", "~157~157~157"),
    ("Amarillo", "~244~244~0"),
    ("Morado", "~128~0~128"),
    ("Verde", "~23~104~26"),
    ("Marron", "~97~58~31"),
];

/// Anchos de solapas que ocupan `total` (se pisan 1 píxel, como el `TabStrip`), cada una con
/// su texto (`textos`, anchos medidos) más el margen, y el sobrante repartido parejo.
fn repartir_solapas(textos: &[f32], total: f32) -> Vec<f32> {
    let n = textos.len() as f32;
    let disponible = total + (n - 1.0);
    let justo: f32 = textos.iter().map(|t| t + 10.0).sum();
    if justo <= disponible {
        let extra = (disponible - justo) / n;
        textos.iter().map(|t| t + 10.0 + extra).collect()
    } else {
        let f = disponible / justo;
        textos.iter().map(|t| (t + 10.0) * f).collect()
    }
}

impl App {
    /// `ShowGMPanelForm`: abre el panel y pide la lista de usuarios (`Form_Load`).
    pub fn abrir_panel_gm(&mut self) {
        let nick = self.v.panel_gm.take().map(|p| p.nick).unwrap_or_default();
        self.v.panel_gm = Some(VPanelGm {
            pestana: S_JUGADOR as usize,
            nick,
            ..Default::default()
        });
        self.enviar(C::RequestUserList);
    }

    /// `frmPanelGm` (280 px de ancho; el alto depende de la solapa).
    pub fn v_panel_gm(&mut self) {
        let Some(mut v) = self.v.panel_gm.take() else {
            return;
        };
        let solapa = v.pestana.min(SOLAPAS.len() - 1);
        let alto_marco = alto_marco(solapa);
        // Barra de solapas (24) + marco + botón Cerrar (25) y márgenes.
        let a = centrado(280.0, 24.0 + alto_marco + 8.0 + 25.0 + 6.0);
        if self.ventana(a, "Panel GM") || self.ui.escape {
            self.ui.escape = false;
            self.ui.foco = None;
            return;
        }
        // `TabStrip`. Con las solapas medievales (letra más grande) los anchos salen del texto
        // y se reparten en el ancho del marco: con los del `.frm` "Mensajes" no entraba y la
        // última se salía de la ventana.
        let anchos: Vec<f32> = if self.ui.medieval {
            let textos: Vec<f32> = SOLAPAS
                .iter()
                .map(|(t, _)| self.ui.ancho_texto_ex(t, 12.0, true))
                .collect();
            repartir_solapas(&textos, 265.0)
        } else {
            SOLAPAS.iter().map(|(_, w)| *w).collect()
        };
        let mut x = a.x + 8.0;
        for (i, ((t, _), w)) in SOLAPAS.iter().zip(&anchos).enumerate() {
            let caja = r(x, a.y + 4.0, *w, 18.0);
            if self.ui.pestana(caja, t, solapa == i) {
                v.pestana = i;
                self.son.wav_nombre("click", 0);
            }
            x += *w - 1.0;
        }
        let f = sub(a, 8.0, 24.0, 265.0, alto_marco);
        self.ui.marco(f, "");
        let tx = |v: i32| v as f32 / 15.0;
        let mut desplegada = None;
        let jugador = solapa == S_JUGADOR as usize;
        if jugador {
            // `cmdActualiza` y `cboListaUsus`: un campo para el nick y la flecha que despliega
            // la lista de conectados.
            if self
                .ui
                .boton(sub(f, tx(120), tx(120), tx(3675), 17.0), "Actualizar")
            {
                self.enviar(C::RequestUserList);
            }
            let campo = sub(f, tx(120), tx(480), tx(3675) - 18.0, 21.0);
            self.ui.campo(
                "gm.nick",
                campo,
                &mut v.nick,
                OpcCampo {
                    clave: false,
                    max: 30,
                    solo_numeros: false,
                },
            );
            let flecha = r(campo.x + campo.w, campo.y, 18.0, 21.0);
            if self.ui.boton(flecha, "▼") {
                v.sel = if v.sel.is_some() { None } else { Some(0) };
                self.ui.foco = None;
            }
            if v.sel.is_some() {
                desplegada = Some(r(
                    campo.x,
                    campo.y + 21.0,
                    campo.w + 18.0,
                    14.0 * FILA + 4.0,
                ));
            }
        }
        // Con la lista desplegada, los botones de abajo no reciben el click.
        let click = self.ui.click;
        if desplegada.is_some_and(|d| d.contiene(self.ui.mouse)) {
            self.ui.click = false;
        }
        let mut elegido = None;
        for (k, bt) in BOTONES
            .iter()
            .enumerate()
            .filter(|(_, bt)| bt.solapa as usize == solapa)
        {
            let caja = sub(f, tx(bt.x), y_control(solapa, bt.y), tx(bt.w), tx(bt.h));
            if self.ui.boton(caja, bt.texto) {
                elegido = Some(k);
            }
        }
        let cerrar = self.ui.boton(sub(a, 0.0, a.h - 27.0, a.w, 25.0), "Cerrar");
        self.ui.click = click;
        if let Some(d) = desplegada {
            let items = if v.usuarios.is_empty() {
                vec!["(nadie conectado)".to_string()]
            } else {
                v.usuarios.clone()
            };
            if !self.ui.windows {
                // La lista desplegada tapa los botones de abajo.
                self.ui.rect(d, Color::new(0.04, 0.04, 0.05, 1.0));
            }
            if let Some((i, _)) = self.ui.lista(d, &items, None, &mut v.scroll, FILA) {
                if let Some(n) = v.usuarios.get(i) {
                    v.nick = n.clone();
                }
                v.sel = None;
            } else if self.ui.click && !self.ui.click_usado {
                v.sel = None;
            }
        }
        if cerrar {
            self.ui.foco = None;
            return;
        }
        if let Some(k) = elegido {
            v.sel = None;
            let nick = v.nick.trim().to_string();
            self.v.panel_gm = Some(v);
            self.boton_gm(&BOTONES[k], &nick);
            return;
        }
        self.v.panel_gm = Some(v);
    }

    fn boton_gm(&mut self, bt: &Boton, nick: &str) {
        if bt.comando.contains("{n}") && nick.is_empty() {
            self.aviso("Elegí un usuario de la lista del panel (o escribí su nombre).");
            return;
        }
        let comando = bt.comando.replace("{n}", &con_mas(bt.comando, nick));
        let confirmar = (!bt.confirmar.is_empty()).then(|| bt.confirmar.replace("{n}", nick));
        if bt.pasos.is_empty() {
            match confirmar {
                Some(t) => self.v.confirmar = Some((t, AlConfirmar::Comando(comando))),
                None => self.comando(&comando),
            }
            return;
        }
        let titulo = if nick.is_empty() || !bt.comando.contains("{n}") {
            bt.texto.to_string()
        } else {
            format!("{} a {nick}", bt.texto)
        };
        self.v.pregunta = Some(VPregunta {
            titulo,
            pasos: bt.pasos.iter().map(|s| s.to_string()).collect(),
            plantilla: comando,
            confirmar,
            vacio_ok: bt.vacio_ok,
            ..Default::default()
        });
        self.ui.foco = Some(ui::id("pregunta"));
    }

    /// `InputBox`: un texto, un campo y Aceptar / Cancelar; uno por cada paso de la pregunta.
    pub fn v_pregunta(&mut self) {
        let Some(mut p) = self.v.pregunta.take() else {
            return;
        };
        let a = centrado(360.0, 112.0);
        if self.ventana(a, &p.titulo) {
            self.ui.foco = None;
            return;
        }
        let paso = p.respuestas.len().min(p.pasos.len().saturating_sub(1));
        let texto = p.pasos.get(paso).cloned().unwrap_or_default();
        for (i, l) in self
            .ui
            .envolver(&texto, 255.0, 11.0)
            .iter()
            .enumerate()
            .take(4)
        {
            self.ui
                .texto(l, a.x + 10.0, a.y + 10.0 + i as f32 * 14.0, 11.0, BLACK);
        }
        let aceptar = self.ui.boton(sub(a, 278.0, 8.0, 74.0, 23.0), "Aceptar");
        let cancelar = self.ui.boton(sub(a, 278.0, 36.0, 74.0, 23.0), "Cancelar") || self.ui.escape;
        self.ui.foco = Some(ui::id("pregunta"));
        let enter = self.ui.campo(
            "pregunta",
            sub(a, 10.0, 80.0, 342.0, 21.0),
            &mut p.actual,
            OpcCampo {
                clave: false,
                max: 200,
                solo_numeros: false,
            },
        );
        if cancelar {
            self.ui.escape = false;
            self.ui.enter = false;
            self.ui.foco = None;
            return;
        }
        if aceptar || enter {
            self.ui.enter = false;
            let ultimo = paso + 1 >= p.pasos.len();
            let valor = p.actual.trim().to_string();
            if valor.is_empty() && !(p.vacio_ok && ultimo) {
                // Como el `If LenB(tStr) <> 0` del viejo: sin texto no se hace nada.
                self.ui.foco = None;
                return;
            }
            p.respuestas.push(valor);
            p.actual.clear();
            if !ultimo {
                self.v.pregunta = Some(p);
                return;
            }
            self.ui.foco = None;
            let comando = completar(&p.plantilla, &p.respuestas);
            match p.confirmar {
                Some(t) => {
                    self.v.confirmar =
                        Some((armar(&t, "", &p.respuestas), AlConfirmar::Comando(comando)))
                }
                None => self.comando(&comando),
            }
            return;
        }
        self.v.pregunta = Some(p);
    }

    /// `MsgBox ... vbYesNo`: Aceptar / Cancelar, con el panel oscuro de los avisos (C-195;
    /// antes `preg.jpg` en la clásica y una ventana "Atención" en la nueva).
    pub fn v_confirmar(&mut self) {
        let Some((texto, accion)) = self.v.confirmar.take() else {
            return;
        };
        self.ui.rect(
            r(0.0, 0.0, ui::ANCHO, ui::ALTO),
            Color::new(0.0, 0.0, 0.0, 0.35),
        );
        // Sólo con el botón: el Enter que escribió el comando llega en este mismo cuadro.
        let b = self.dialogo_oscuro(None, &texto, &["Aceptar", "Cancelar"]);
        let (si, no) = (b == Some(0), b == Some(1));
        let no = no || self.ui.escape;
        if no {
            self.ui.escape = false;
            return;
        }
        if si {
            match accion {
                AlConfirmar::Comando(c) => self.comando(&c),
                AlConfirmar::DejarFaccion => self.enviar(C::LeaveFaction),
                AlConfirmar::Extra(c) => self.comando_extra(c),
            }
            return;
        }
        self.v.confirmar = Some((texto, accion));
    }

    /// `frmCambiaMotd` (345×361): el texto, los ocho colores, negrita / cursiva y Aceptar, que
    /// manda `SetMOTD`.
    pub fn v_motd(&mut self) {
        let Some(mut v) = self.v.motd.take() else {
            return;
        };
        let a = centrado(345.0, 361.0);
        if self.ventana(a, "\"ZMOTD\"") || self.ui.escape {
            self.ui.escape = false;
            self.ui.foco = None;
            return;
        }
        let nota = "No olvides agregar los colores al final de cada línea (ver tabla de abajo)";
        for (i, l) in self
            .ui
            .envolver(nota, 297.0, 11.0)
            .iter()
            .enumerate()
            .take(2)
        {
            self.ui
                .texto_centrado(l, a.x + 172.0, a.y + 5.0 + i as f32 * 14.0, 11.0, BLACK);
        }
        self.ui.campo_multilinea(
            "motd.texto",
            sub(a, 24.0, 44.0, 297.0, 161.0),
            &mut v.texto,
            1000,
        );
        for (k, (nombre, codigo)) in COLORES_MOTD.iter().enumerate() {
            let caja = sub(
                a,
                40.0 + (k % 4) as f32 * 64.0,
                216.0 + (k / 4) as f32 * 40.0,
                57.0,
                25.0,
            );
            if self.ui.boton(caja, nombre) {
                v.texto += &format!("{codigo}~{}~{}", v.negrita as u8, v.cursiva as u8);
                self.ui.foco = Some(ui::id("motd.texto"));
            }
        }
        self.ui
            .casilla(a.x + 72.0, a.y + 289.0, "Negrita", &mut v.negrita);
        self.ui
            .casilla(a.x + 192.0, a.y + 289.0, "Cursiva", &mut v.cursiva);
        if self.ui.boton(sub(a, 40.0, 320.0, 257.0, 25.0), "Aceptar") {
            let texto = motd_para_enviar(&v.texto);
            match validar_motd(&texto) {
                Err(n) => self.mensaje(format!("Error en el formato de la línea {n}.")),
                Ok(()) => {
                    self.enviar(C::SetMOTD { new_motd: texto });
                    self.ui.foco = None;
                    return;
                }
            }
        }
        self.v.motd = Some(v);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// C-308: el pedido de ayuda llega como "hh:mm:ss NOMBRE".
    #[test]
    fn nick_de_un_pedido_de_ayuda() {
        assert_eq!(nick_del_sos("12:34:56 JUAN"), "JUAN");
        assert_eq!(nick_del_sos("09:05:00 JUAN PEREZ"), "JUAN PEREZ");
        assert_eq!(nick_del_sos(""), "");
    }

    #[test]
    fn nick_con_espacio() {
        assert_eq!(con_mas("/BANIP {0} {1}", "Juan Perez"), "Juan+Perez");
        assert_eq!(con_mas("/BANIP {0} {1}", "203.0.113.7"), "203.0.113.7");
        assert_eq!(con_mas("/TELEP {n} {0}", "Juan Perez"), "Juan+Perez");
        assert_eq!(con_mas("/BAN {n}@{0}", "Juan Perez"), "Juan Perez");
        // Lo que se manda al final: en /TELEP la respuesta es la posición.
        let b = BOTONES.iter().find(|b| b.comando.starts_with("/TELEP ")).unwrap();
        let plantilla = b.comando.replace("{n}", &con_mas(b.comando, "Juan Perez"));
        assert_eq!(completar(&plantilla, &["34 50 60".into()]), "/TELEP Juan+Perez 34 50 60");
        assert_eq!(completar("/BANIP {0} {1}", &["Juan Perez".into(), "usa macro".into()]), "/BANIP Juan+Perez usa macro");
        for p in ["/BANIP {0} {1}", "/TELEP {n} {0}"] {
            assert!(BOTONES.iter().any(|b| b.comando == p), "{p}");
        }
    }

    #[test]
    fn comandos_del_panel() {
        let r = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(armar("/IRA {n}", "Pepe", &[]), "/IRA Pepe");
        assert_eq!(
            armar("/CARCEL Pepe@{0}@{1}", "", &r(&["insultos", "10"])),
            "/CARCEL Pepe@insultos@10"
        );
        assert_eq!(armar("/CHATCOLOR {0}", "", &r(&[""])), "/CHATCOLOR");
        assert_eq!(
            armar("¿Seguro desea crear el objeto {0}?", "", &r(&["12"])),
            "¿Seguro desea crear el objeto 12?"
        );
    }

    /// Las solapas medievales llenan justo el marco (265 px, pisándose 1 px), nunca se salen
    /// y cada una es al menos tan ancha como su texto cuando sobra lugar.
    #[test]
    fn solapas_repartidas_en_el_marco() {
        let fin = |w: &[f32]| w.iter().sum::<f32>() - (w.len() as f32 - 1.0);
        let cortos = [40.0, 20.0, 35.0, 12.0, 38.0, 30.0];
        let w = repartir_solapas(&cortos, 265.0);
        assert!((fin(&w) - 265.0).abs() < 0.01, "{w:?}");
        assert!(w.iter().zip(cortos).all(|(w, t)| *w >= t + 10.0));
        let largos = [60.0, 26.0, 50.0, 16.0, 44.0, 40.0];
        let w = repartir_solapas(&largos, 265.0);
        assert!((fin(&w) - 265.0).abs() < 0.01, "{w:?}");
        // Más angostas en proporción (el texto se achica para entrar).
        assert!(w[0] > w[1] && w[2] > w[3]);
    }

    /// Cada botón del `frmPanelGm` está, cae dentro de su marco y no pisa a otro de su solapa.
    #[test]
    fn botones_del_panel() {
        assert!(BOTONES.len() >= 75, "faltan botones: {}", BOTONES.len());
        for (i, a) in BOTONES.iter().enumerate() {
            assert!(
                a.comando.starts_with(a.texto.split(' ').next().unwrap()),
                "{}",
                a.texto
            );
            assert!(
                a.x >= 0 && a.x + a.w <= 3975,
                "{} se sale a lo ancho",
                a.texto
            );
            assert!(
                a.y + a.h <= ALTO_SOLAPA[a.solapa as usize],
                "{} se sale a lo alto",
                a.texto
            );
            let n = a.pasos.len();
            for k in 0..3 {
                assert_eq!(
                    a.comando.contains(&format!("{{{k}}}")),
                    k < n,
                    "{}: pasos y comando no coinciden",
                    a.texto
                );
            }
            for o in &BOTONES[i + 1..] {
                let separados = a.solapa != o.solapa
                    || a.x + a.w <= o.x
                    || o.x + o.w <= a.x
                    || a.y + a.h <= o.y
                    || o.y + o.h <= a.y;
                assert!(separados, "{} pisa a {}", a.texto, o.texto);
            }
        }
        // Los de la solapa Player son los únicos que usan el nick.
        assert!(BOTONES
            .iter()
            .all(|b| (b.solapa == S_JUGADOR) == b.comando.contains("{n}")));
    }

    #[test]
    fn panel_entra_en_pantalla() {
        for s in 0..SOLAPAS.len() {
            // Marco + solapas + Cerrar + la barra de título medieval (30) y el borde.
            assert!(
                alto_marco(s) + 63.0 + 36.0 <= 600.0,
                "la solapa {s} no entra"
            );
        }
        // Las filas de Player siguen sin tocarse (21 px de alto cada botón).
        let mut ys: Vec<f32> = BOTONES
            .iter()
            .filter(|b| b.solapa == S_JUGADOR)
            .map(|b| y_control(S_JUGADOR as usize, b.y))
            .collect();
        ys.sort_by(|a, b| a.partial_cmp(b).unwrap());
        ys.dedup();
        assert!(ys.windows(2).all(|w| w[1] - w[0] >= 21.0), "{ys:?}");
        assert!(y_control(S_JUGADOR as usize, 7320) + 21.0 <= alto_marco(S_JUGADOR as usize));
    }

    #[test]
    fn formato_del_motd() {
        assert!(validar_motd("Bienvenidos~255~255~255~1~0").is_ok());
        assert!(validar_motd("uno~1~1~1~1~1\ndos~2~2~2~0~0").is_ok());
        assert_eq!(validar_motd("uno~1~1~1~1~1\nsin colores"), Err(2));
        assert_eq!(validar_motd("faltan~1~1~1"), Err(1));
        assert_eq!(validar_motd("sobra~1~1~1~1~1~1"), Err(1));
        assert_eq!(
            motd_para_enviar("a~1~1~1~1~1\nb~1~1~1~0~0\n\n"),
            "a~1~1~1~1~1\r\nb~1~1~1~0~0"
        );
        assert_eq!(motd_para_enviar("a\r\nb"), "a\r\nb");
    }
}

//! P-17: panel de GM que se abre escribiendo `/MOD` solo (pedido del dueño: "que se abra un HUD
//! para hacer todos, con desplegables, así no tengo que andar acordándome comandos").
//!
//! Sólo arma los comandos de texto que ya existen y los pasa por [`App::comando`], el mismo
//! camino que el chat: no hay permisos nuevos en el servidor. `/MOD nick OPCION valor` escrito
//! entero sigue funcionando como siempre.
//!
//! Para saber si el que lo pide es del staff, `/MOD` solo manda `GMPanel` (lo mismo que
//! `/PANELGM`): el servidor contesta `ShowGMPanelForm` únicamente a los GMs y, con el pedido
//! pendiente ([`crate::app::Ventanas::gm_mod_pedido`]), el cliente abre este panel en vez del
//! panel clásico.
//!
//! Solapas:
//! - **Editar personaje**: todo lo que atiende `HandleEditChar` del servidor (`ORO`, `EXP`,
//!   `LEVEL`, `SKILLS`, `SKILLSLIBRES`, `CLASE`, `RAZA`, `SEX`, `BODY`, `HEAD`, `CIU`, `CRI`) y
//!   la velocidad del staff (D-417), con desplegables para las listas.
//! - **Teletransportar**: buscador de mapas por nombre o número con la vista del mapa (clic
//!   para elegir X e Y), `/TELEP` y `/CT`.
//! - **Criaturas**: buscador de NPCs con su imagen y datos, `/ACC` o `/RACC`.
//! - **Objetos**: buscador por nombre o número con el ícono, tipo y nivel, cantidad y `/CI`.
//! - **Comandos rápidos**: los botones de siempre (`/IRA`, `/SUM`, `/INVISIBLE`,
//!   `/IGNORADO`, `/SHOW SOS`...), con confirmación en los que no tienen vuelta atrás.
//! - **Battle**: sólo en el servidor de batalla ([`crate::gm_battle`], C-226).
//!
//! Los nombres, tipos, niveles, gráficos y mapas salen de `Init/coverao-datos.json`
//! ([`crate::datos_juego`]); sin ese archivo se puede igual escribir el número.

use std::collections::HashMap;

use ao_protocol::ClientPacket as C;
use macroquad::prelude::*;

use crate::app::{AlConfirmar, App, CLASES, SKILLS};
use crate::datos_juego::{miles, DatosJuego};
use crate::oscuro::{O_APAGADO, O_DORADO, O_DORADO_OSC, O_TEXTO, O_TITULO};
use crate::ui::{self, r, Alin, OpcCampo, Trazo, R};

// ------------------------------------------------------------------ Lógica (sin pantalla)

/// Minúsculas y sin tildes (para buscar sin que importen): "Poción" → "pocion".
pub fn normalizar(s: &str) -> String {
    s.chars()
        .flat_map(|c| {
            let c = match c {
                'á' | 'à' | 'ä' | 'â' | 'Á' | 'À' | 'Ä' | 'Â' => 'a',
                'é' | 'è' | 'ë' | 'ê' | 'É' | 'È' | 'Ë' | 'Ê' => 'e',
                'í' | 'ì' | 'ï' | 'î' | 'Í' | 'Ì' | 'Ï' | 'Î' => 'i',
                'ó' | 'ò' | 'ö' | 'ô' | 'Ó' | 'Ò' | 'Ö' | 'Ô' => 'o',
                'ú' | 'ù' | 'ü' | 'û' | 'Ú' | 'Ù' | 'Ü' | 'Û' => 'u',
                'ñ' | 'Ñ' => 'n',
                c => c,
            };
            c.to_lowercase()
        })
        .collect()
}

/// Como lo compara el servidor (`LISTA_CLASES`, `SKILLS_NAMES`): sin tildes en las vocales
/// (la ñ queda) y con `+` en vez de espacios ("Tácticas de combate" → "Tacticas+de+combate").
pub fn para_servidor(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            'Á' => 'A',
            'É' => 'E',
            'Í' => 'I',
            'Ó' => 'O',
            'Ú' | 'Ü' => 'U',
            ' ' => '+',
            c => c,
        })
        .collect()
}

/// Busca en `todos` por número o por nombre (sin mayúsculas ni tildes) y devuelve hasta `max`
/// números, los mejores primero:
/// 1. el número exacto; 2. números que empiezan con lo escrito (de menor a mayor);
/// 3. nombres que empiezan con lo escrito; 4. nombres con una palabra que empieza con la
///    primera palabra escrita y que tienen todas las demás; 5. nombres que contienen todas las
///    palabras. Dentro de 3..5, los nombres más cortos primero.
///
/// Sin texto devuelve los primeros por número. Los de nombre vacío (huecos de `obj.dat`) no
/// aparecen.
pub fn buscar<T>(todos: &HashMap<i32, T>, nombre: impl Fn(&T) -> &str, texto: &str, max: usize) -> Vec<i32> {
    let q = normalizar(texto.trim());
    let mut v: Vec<(u8, usize, i32)> = Vec::new();
    let num = q.parse::<i32>().ok();
    let palabras: Vec<&str> = q.split_whitespace().collect();
    for (&id, t) in todos {
        let n = nombre(t).trim();
        if n.is_empty() {
            continue;
        }
        if q.is_empty() {
            v.push((0, id as usize, id));
            continue;
        }
        let n = normalizar(n);
        let rango = if num == Some(id) {
            Some(0)
        } else if num.is_some() && id.to_string().starts_with(&q) {
            Some(1)
        } else if n.starts_with(&q) {
            Some(2)
        } else if palabras.iter().all(|p| n.contains(p)) {
            let palabra = n.split(|c: char| !c.is_alphanumeric()).any(|w| w.starts_with(palabras[0]));
            Some(if palabra { 3 } else { 4 })
        } else {
            None
        };
        if let Some(k) = rango {
            let orden = if k <= 1 { id.max(0) as usize } else { n.chars().count() };
            v.push((k, orden, id));
        }
    }
    v.sort_unstable();
    v.truncate(max);
    v.into_iter().map(|x| x.2).collect()
}

/// Qué valor pide una opción de `/MOD`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Valor {
    /// Un número entre los dos (inclusive).
    Numero(i64, i64),
    /// Uno de la lista (se muestra tal cual y se manda con [`para_servidor`]).
    Lista(&'static [&'static str]),
    /// Una skill de [`SKILLS`] y su valor.
    Skill,
}

/// Una opción de `/MOD` (lo que atiende `HandleEditChar` en `ao-game/src/gm_a.rs`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OpcionMod {
    /// La palabra del comando (`ORO`, `EXP`...).
    pub clave: &'static str,
    pub nombre: &'static str,
    pub ayuda: &'static str,
    pub valor: Valor,
    /// El servidor lo cambia también con el personaje desconectado (en su archivo).
    pub desconectado: bool,
}

/// Las razas que entiende `/MOD nick RAZA` (el servidor no reconoce "Orco", R-076).
pub const RAZAS_MOD: [&str; 5] = ["Humano", "Elfo", "Drow", "Enano", "Gnomo"];
pub const SEXOS: [&str; 2] = ["Hombre", "Mujer"];
/// Multiplicadores de `/VELOCIDAD` (0.5 a 4, D-417).
pub const VELOCIDADES: [&str; 7] = ["0.5", "0.75", "1", "1.5", "2", "3", "4"];
/// Máximo de `/MOD ORO` (`MAXORO`); más de 5.000.000 sólo si el servidor lo permite.
pub const MAX_ORO: i64 = 90_000_000;

#[rustfmt::skip]
pub const OPCIONES: &[OpcionMod] = &[
    OpcionMod { clave: "ORO", nombre: "Oro encima", ayuda: "Fija el oro que lleva encima (no suma). Más de 5.000.000 sólo si el servidor lo tiene habilitado.", valor: Valor::Numero(0, MAX_ORO), desconectado: false },
    OpcionMod { clave: "EXP", nombre: "Experiencia (suma)", ayuda: "Suma experiencia a la que tiene; si alcanza, sube de nivel. Como mucho 20.000.000 por vez.", valor: Valor::Numero(1, 20_000_000), desconectado: false },
    OpcionMod { clave: "LEVEL", nombre: "Nivel", ayuda: "Cambia sólo el número de nivel: con qué se puede equipar, qué hechizos y a qué mapas entra. La vida, el maná y el golpe quedan como estaban; para subir como jugando, sumale experiencia.", valor: Valor::Numero(1, 60), desconectado: false },
    OpcionMod { clave: "SKILLS", nombre: "Skill", ayuda: "Pone una skill en el valor elegido.", valor: Valor::Skill, desconectado: true },
    OpcionMod { clave: "SKILLSLIBRES", nombre: "Skills libres", ayuda: "Puntos de skill para repartir.", valor: Valor::Numero(0, 32_767), desconectado: true },
    OpcionMod { clave: "CLASE", nombre: "Clase", ayuda: "Cambia la clase del personaje.", valor: Valor::Lista(&CLASES), desconectado: false },
    OpcionMod { clave: "RAZA", nombre: "Raza", ayuda: "Cambia la raza del personaje.", valor: Valor::Lista(&RAZAS_MOD), desconectado: false },
    OpcionMod { clave: "SEX", nombre: "Sexo", ayuda: "Cambia el sexo del personaje.", valor: Valor::Lista(&SEXOS), desconectado: false },
    OpcionMod { clave: "BODY", nombre: "Cuerpo (body)", ayuda: "Número de cuerpo (Init/personajes.ind). Se ve enseguida.", valor: Valor::Numero(0, 32_767), desconectado: true },
    OpcionMod { clave: "HEAD", nombre: "Cabeza (head)", ayuda: "Número de cabeza (Init/cabezas.ind). Se ve enseguida.", valor: Valor::Numero(0, 32_767), desconectado: true },
    OpcionMod { clave: "CIU", nombre: "Ciudadanos matados", ayuda: "Contador de ciudadanos que mató (facción).", valor: Valor::Numero(0, 65_000), desconectado: false },
    OpcionMod { clave: "CRI", nombre: "Criminales matados", ayuda: "Contador de criminales que mató (facción).", valor: Valor::Numero(0, 65_000), desconectado: false },
    OpcionMod { clave: "VELOCIDAD", nombre: "Velocidad de caminata (staff)", ayuda: "Multiplicador de la velocidad de caminata de un miembro del staff (1 = normal).", valor: Valor::Lista(&VELOCIDADES), desconectado: false },
    OpcionMod { clave: "CREDITOS", nombre: "Créditos de la tienda (suma)", ayuda: "Regala créditos a la cuenta de ese personaje; con un número negativo saca de los regalados. Queda anotado quién los dio.", valor: Valor::Numero(-100_000, 100_000), desconectado: true },
];

/// Texto del desplegable para elegirse a uno mismo.
pub const YO: &str = "(yo)";

/// El nick como va en el comando: `YO` si está vacío o es uno mismo; los espacios como `+`
/// (el servidor los vuelve a poner).
pub fn nick_cmd(nick: &str) -> String {
    let n = nick.trim();
    if n.is_empty() || n == YO || n.eq_ignore_ascii_case("yo") {
        "YO".into()
    } else {
        n.replace(' ', "+")
    }
}

/// Lee un número escrito (acepta puntos de miles: "1.000").
fn numero(s: &str) -> Option<i64> {
    let t: String = s.trim().chars().filter(|c| *c != '.').collect();
    t.parse().ok()
}

/// Arma `/MOD nick OPCION valor` (o `/VELOCIDAD x` para uno mismo).
pub fn comando_mod(nick: &str, op: &OpcionMod, valor: &str, eleccion: usize) -> Result<String, String> {
    let n = nick_cmd(nick);
    match op.valor {
        Valor::Numero(min, max) => {
            let Some(v) = numero(valor) else { return Err("Escribí un número.".into()) };
            if !(min..=max).contains(&v) {
                return Err(format!("El valor tiene que estar entre {} y {}.", miles(min), miles(max)));
            }
            if op.clave == "CREDITOS" {
                // No es de `/MOD`: el nombre va con sus espacios.
                return Ok(format!("/DARCREDITOS {} {v} desde el panel de staff", n.replace('+', " ")));
            }
            Ok(format!("/MOD {n} {} {v}", op.clave))
        }
        Valor::Lista(l) => {
            let Some(v) = l.get(eleccion) else { return Err("Elegí un valor de la lista.".into()) };
            let v = para_servidor(v);
            if op.clave == "VELOCIDAD" && n == "YO" {
                Ok(format!("/VELOCIDAD {v}"))
            } else {
                Ok(format!("/MOD {n} {} {v}", op.clave))
            }
        }
        Valor::Skill => {
            let Some(s) = SKILLS.get(eleccion) else { return Err("Elegí una skill.".into()) };
            let Some(v) = numero(valor) else { return Err("Escribí el valor de la skill.".into()) };
            if !(0..=100).contains(&v) {
                return Err("La skill tiene que estar entre 0 y 100.".into());
            }
            Ok(format!("/MOD {n} SKILLS {} {v}", para_servidor(s)))
        }
    }
}

/// `/TELEP nick mapa x y`.
pub fn comando_telep(nick: &str, mapa: Option<i32>, x: &str, y: &str) -> Result<String, String> {
    let Some(m) = mapa.filter(|m| (1..=i16::MAX as i32).contains(m)) else { return Err("Elegí un mapa.".into()) };
    let (Some(x), Some(y)) = (numero(x), numero(y)) else { return Err("Escribí la posición X e Y.".into()) };
    if !(1..=100).contains(&x) || !(1..=100).contains(&y) {
        return Err("X e Y van de 1 a 100.".into());
    }
    Ok(format!("/TELEP {} {m} {x} {y}", nick_cmd(nick)))
}

/// `/CT mapa x y` (portal desde donde está el GM).
pub fn comando_ct(mapa: Option<i32>, x: &str, y: &str) -> Result<String, String> {
    comando_telep("", mapa, x, y).map(|c| c.replacen("/TELEP YO ", "/CT ", 1))
}

/// Máximo de `/CI` (lo que entra en una casilla).
pub const MAX_CI: i64 = 10_000;

/// `/CI objeto cantidad`.
pub fn comando_ci(obj: Option<i32>, cantidad: &str) -> Result<String, String> {
    let Some(o) = obj.filter(|o| (1..=i16::MAX as i32).contains(o)) else { return Err("Elegí un objeto.".into()) };
    let Some(c) = numero(cantidad) else { return Err("Escribí la cantidad.".into()) };
    if !(1..=MAX_CI).contains(&c) {
        return Err(format!("La cantidad va de 1 a {}.", miles(MAX_CI)));
    }
    Ok(format!("/CI {o} {c}"))
}

/// `/ACC npc` o `/RACC npc` (con respawn).
pub fn comando_acc(npc: Option<i32>, respawn: bool) -> Result<String, String> {
    let Some(n) = npc.filter(|n| (1..=i16::MAX as i32).contains(n)) else { return Err("Elegí una criatura.".into()) };
    Ok(format!("/{} {n}", if respawn { "RACC" } else { "ACC" }))
}

/// Un botón de la solapa de comandos rápidos.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rapido {
    /// 0: sobre el personaje elegido; 1: uno mismo; 2: criatura marcada y mundo.
    pub grupo: u8,
    pub texto: &'static str,
    /// `{n}` es el nick elegido.
    pub comando: &'static str,
    /// Pregunta antes ("¿Seguro...?").
    pub confirmar: bool,
}

const fn q(grupo: u8, texto: &'static str, comando: &'static str) -> Rapido {
    Rapido { grupo, texto, comando, confirmar: false }
}
const fn qc(grupo: u8, texto: &'static str, comando: &'static str) -> Rapido {
    Rapido { grupo, texto, comando, confirmar: true }
}

pub const GRUPOS: [&str; 3] = ["Sobre el personaje elegido", "Yo", "Criatura marcada y mundo"];

#[rustfmt::skip]
pub const RAPIDOS: &[Rapido] = &[
    q(0, "Ir a él (/IRA)", "/IRA {n}"),
    q(0, "Traerlo (/SUM)", "/SUM {n}"),
    q(0, "Ir cerca", "/IRCERCA {n}"),
    q(0, "¿Dónde está?", "/DONDE {n}"),
    q(0, "Info", "/INFO {n}"),
    q(0, "Estadísticas", "/STAT {n}"),
    q(0, "Inventario", "/INV {n}"),
    q(0, "Bóveda", "/BOV {n}"),
    q(0, "Skills", "/SKILLS {n}"),
    q(0, "Revivir", "/REVIVIR {n}"),
    q(0, "Ponerle una cara", "/CARA {n}"),
    q(0, "Silenciar", "/SILENCIAR {n}"),
    q(0, "Perdonar", "/PERDON {n}"),
    qc(0, "Echar", "/ECHAR {n}"),
    qc(0, "Volver criminal", "/CONDEN {n}"),
    qc(0, "Resetear facción", "/RAJAR {n}"),
    qc(0, "Echar de la Armada", "/NOREAL {n}"),
    qc(0, "Echar del Caos", "/NOCAOS {n}"),
    qc(0, "Ejecutar", "/EJECUTAR {n}"),
    q(1, "Invisible", "/INVISIBLE"),
    q(1, "Ignorado", "/IGNORADO"),
    q(1, "Navegar", "/NAVE"),
    q(1, "Mostrar nombre", "/SHOWNAME"),
    q(1, "Ir al clic (/TELEPLOC)", "/TELEPLOC"),
    q(1, "Ver SOS", "/SHOW SOS"),
    q(1, "GMs conectados", "/ONLINEGM"),
    q(1, "Gente en el mapa", "/ONLINEMAP"),
    q(1, "Trabajando", "/TRABAJANDO"),
    q(1, "Ocultando", "/OCULTANDO"),
    q(1, "Hora", "/HORA"),
    q(1, "Caras para hacer", "/CARA"),
    q(1, "Panel clásico", "/PANELGM"),
    q(2, "Matar (/MATA)", "/MATA"),
    q(2, "Matar con respawn", "/RMATA"),
    q(2, "Criaturas del mapa", "/NENE"),
    q(2, "Destruir objetos", "/DEST"),
    q(2, "Lluvia", "/LLUVIA"),
    q(2, "Noche", "/NOCHE"),
    qc(2, "Limpiar el mundo", "/LIMPIAR"),
    q(2, "Grabar personajes", "/GRABAR"),
];

/// El comando de un botón rápido para `nick`.
pub fn comando_rapido(b: &Rapido, nick: &str) -> Result<String, String> {
    if b.comando.contains("{n}") {
        let n = nick.trim();
        if n.is_empty() || n == YO {
            return Err("Elegí un personaje arriba.".into());
        }
        Ok(b.comando.replace("{n}", n))
    } else {
        Ok(b.comando.to_string())
    }
}

// ------------------------------------------------------------------ Estado de la ventana

pub const SOLAPAS: [&str; 6] = ["Editar personaje", "Teletransportar", "Criaturas", "Objetos", "Comandos rápidos", "Battle"];
const S_EDITAR: usize = 0;
const S_TELEP: usize = 1;
const S_NPC: usize = 2;
const S_OBJ: usize = 3;
const S_RAPIDOS: usize = 4;
/// La última, y sólo en el battle.
pub const S_BATTLE: usize = 5;

/// Qué desplegable está abierto.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Desp {
    Nick,
    Opcion,
    Valor,
}

/// Resultado de una búsqueda guardado (se rehace sólo si cambia el texto).
#[derive(Default, Clone, Debug)]
pub struct Busqueda {
    pub texto: String,
    hecha: Option<String>,
    pub ids: Vec<i32>,
    pub sel: Option<i32>,
    pub scroll: usize,
}

impl Busqueda {
    fn al_dia<T>(&mut self, todos: Option<&HashMap<i32, T>>, nombre: impl Fn(&T) -> &str) {
        if self.hecha.as_deref() == Some(self.texto.as_str()) {
            return;
        }
        self.hecha = Some(self.texto.clone());
        self.scroll = 0;
        self.ids = match todos {
            Some(t) => buscar(t, nombre, &self.texto, 300),
            None => Vec::new(),
        };
        // Sin datos (o un número que no figura): igual se puede usar el número escrito.
        if let Ok(n) = self.texto.trim().parse::<i32>() {
            if n > 0 && !self.ids.contains(&n) {
                self.ids.insert(0, n);
            }
        }
        if self.ids.len() == 1 {
            self.sel = self.ids.first().copied();
        }
    }
}

/// La ventana de `/MOD`.
#[derive(Default)]
pub struct VGmMod {
    pub solapa: usize,
    pub nick: String,
    pub usuarios: Vec<String>,
    pub abierto: Option<Desp>,
    caja_lista: Option<R>,
    scroll_lista: usize,
    pub opcion: usize,
    pub valor: String,
    pub eleccion: usize,
    pub mapas: Busqueda,
    pub x: String,
    pub y: String,
    vista: Option<(i32, Option<Texture2D>)>,
    pub npcs: Busqueda,
    pub respawn: bool,
    pub objs: Busqueda,
    pub cantidad: String,
    pub battle: crate::gm_battle::VBattle,
    /// Último aviso (texto, es error).
    pub aviso: Option<(String, bool)>,
}

impl VGmMod {
    pub fn nuevo(nick: String) -> VGmMod {
        VGmMod { nick, x: "50".into(), y: "50".into(), cantidad: "1".into(), ..Default::default() }
    }

    /// El comando de la solapa elegida (o por qué todavía no se puede).
    pub fn comando(&self) -> Result<String, String> {
        match self.solapa {
            S_EDITAR => comando_mod(&self.nick, &OPCIONES[self.opcion.min(OPCIONES.len() - 1)], &self.valor, self.eleccion),
            S_TELEP => comando_telep(&self.nick, self.mapas.sel, &self.x, &self.y),
            S_NPC => comando_acc(self.npcs.sel, self.respawn),
            S_OBJ => comando_ci(self.objs.sel, &self.cantidad),
            _ => Err(String::new()),
        }
    }
}

// ------------------------------------------------------------------ Ventana

/// Alto de una fila de las listas de texto.
const FILA: f32 = 18.0;
/// Alto de una fila de la lista de objetos (con el ícono).
const FILA_OBJ: f32 = 36.0;

impl App {
    /// Abre el panel de `/MOD` y pide la lista de conectados.
    pub fn abrir_gm_mod(&mut self) {
        if self.v.gm_mod.is_none() {
            let nick = self.v.panel_gm.as_ref().map(|p| p.nick.clone()).unwrap_or_default();
            self.v.gm_mod = Some(VGmMod::nuevo(nick));
        }
        self.enviar(C::RequestUserList);
    }

    /// `/MOD` sin nada: le pregunta al servidor si es GM (`GMPanel`); la respuesta
    /// (`ShowGMPanelForm`) abre el panel.
    pub fn pedir_gm_mod(&mut self) {
        self.v.gm_mod_pedido = true;
        self.enviar(C::GMPanel);
    }

    pub fn v_gm_mod(&mut self) {
        let Some(mut v) = self.v.gm_mod.take() else { return };
        let a = r(40.0, 28.0, 720.0, 548.0);
        let (cerrar, y0) = self.ventana_oscura(a, "Panel de GM");
        // Con un desplegable abierto, lo de abajo no recibe el clic ni la ruedita.
        let (click, rueda) = (self.ui.click, self.ui.rueda);
        let sobre_lista = v.abierto.is_some() && v.caja_lista.is_some_and(|c| c.contiene(self.ui.mouse));
        if sobre_lista {
            self.ui.click = false;
            self.ui.rueda = 0.0;
        }
        let accion = self.gm_cuerpo(a, y0, &mut v);
        if sobre_lista {
            self.ui.click = click;
            self.ui.rueda = rueda;
        }
        self.gm_desplegada(&mut v);
        self.fin_oscuro();
        if self.ui.escape && v.abierto.is_some() {
            self.ui.escape = false;
            v.abierto = None;
        }
        if cerrar || self.ui.escape {
            self.ui.escape = false;
            self.ui.foco = None;
            return;
        }
        self.v.gm_mod = Some(v);
        if let Some((cmd, confirmar)) = accion {
            self.gm_ejecutar(cmd, confirmar);
        }
    }

    /// Manda el comando (o pregunta antes) y lo anota en el panel.
    fn gm_ejecutar(&mut self, cmd: String, confirmar: bool) {
        if confirmar {
            let t = crate::gm_battle::pregunta(&cmd).unwrap_or_else(|| format!("¿Seguro que querés ejecutar {cmd}?"));
            self.v.confirmar = Some((t, AlConfirmar::Comando(cmd.clone())));
        } else {
            self.comando(&cmd);
        }
        // El PANEL de los del battle es cosa del cliente: a mano se escribe sin eso.
        let cmd = cmd.replacen("/BATTLE PANEL ", "/BATTLE ", 1);
        if let Some(v) = self.v.gm_mod.as_mut() {
            v.aviso = Some((format!("{} {cmd}", if confirmar { "Confirmá:" } else { "Enviado:" }), false));
        }
    }

    /// Texto claro del panel.
    pub(crate) fn gm_texto(&self, s: &str, x: f32, y: f32, w: f32, tam: f32, c: Color) {
        let t = self.ui.acortar(s, w, tam);
        self.ui.texto_caja(&t, r(x, y, w, tam + 4.0), Alin::Izq, tam, c, false, Trazo::Sombra);
    }

    /// Caja de un desplegable cerrado: el valor y la flecha. Devuelve `true` al hacer clic.
    pub(crate) fn gm_combo(&mut self, caja: R, texto: &str, abierto: bool) -> bool {
        let hover = caja.contiene(self.ui.mouse);
        self.ui.rect(caja, Color::new(0.0, 0.0, 0.0, if hover { 0.70 } else { 0.55 }));
        self.ui.borde(caja, if abierto || hover { O_DORADO } else { O_DORADO_OSC });
        self.gm_texto(texto, caja.x + 6.0, caja.y + (caja.h - 16.0) / 2.0, caja.w - 26.0, 12.0, O_TEXTO);
        self.ui.texto_caja(if abierto { "▲" } else { "▼" }, r(caja.x + caja.w - 20.0, caja.y, 18.0, caja.h), Alin::Centro, 11.0, O_DORADO, false, Trazo::Plano);
        if hover && self.ui.click && !self.ui.click_usado {
            self.ui.click_usado = true;
            return true;
        }
        false
    }

    /// Abre o cierra el desplegable `d`, que se despliega debajo de `caja`.
    fn gm_alternar(v: &mut VGmMod, d: Desp, caja: R, n: usize) {
        if v.abierto == Some(d) {
            v.abierto = None;
            return;
        }
        v.abierto = Some(d);
        v.scroll_lista = 0;
        let alto = (n.clamp(1, 14) as f32) * 16.0 + 4.0;
        v.caja_lista = Some(r(caja.x, caja.y + caja.h, caja.w.max(180.0), alto));
    }

    /// Lo de adentro. Devuelve el comando a mandar (y si hay que confirmarlo).
    fn gm_cuerpo(&mut self, a: R, y0: f32, v: &mut VGmMod) -> Option<(String, bool)> {
        let x0 = a.x + 18.0;
        let ancho = a.w - 36.0;
        let mut y = y0;
        // Solapas.
        let solapas = if self.battle.activo { &SOLAPAS[..] } else { &SOLAPAS[..S_BATTLE] };
        let n = solapas.len() as f32;
        let sw = ((ancho - (n - 1.0) * 6.0) / n).floor();
        for (i, t) in solapas.iter().enumerate() {
            let c = r(x0 + i as f32 * (sw + 6.0), y, sw, 24.0);
            if self.ui.boton_oscuro(c, t, true) && v.solapa != i {
                v.solapa = i;
                v.abierto = None;
                v.aviso = None;
                self.ui.foco = None;
                self.son.wav_nombre("click", 0);
            }
            if v.solapa == i {
                self.ui.rect(r(c.x + 3.0, c.y + c.h + 2.0, c.w - 6.0, 2.0), O_TITULO);
            }
        }
        y += 34.0;
        // Personaje elegido (no hace falta para crear criaturas ni objetos: es donde está el GM).
        if matches!(v.solapa, S_EDITAR | S_TELEP | S_RAPIDOS | S_BATTLE) {
            self.etiqueta_oscura("Personaje:", x0, y + 4.0);
            let campo = r(x0 + 78.0, y, 210.0, 22.0);
            self.ui.campo("gmmod.nick", campo, &mut v.nick, OpcCampo { clave: false, max: 30, solo_numeros: false });
            let flecha = r(campo.x + campo.w + 2.0, y, 22.0, 22.0);
            if self.ui.boton_oscuro(flecha, "▼", true) {
                let total = v.usuarios.len() + 1;
                Self::gm_alternar(v, Desp::Nick, r(campo.x, campo.y, campo.w + 24.0, campo.h), total);
            }
            if self.ui.boton_oscuro(r(flecha.x + 30.0, y, 52.0, 22.0), "Yo", true) {
                v.nick = YO.into();
            }
            if self.ui.boton_oscuro(r(flecha.x + 88.0, y, 128.0, 22.0), "Actualizar lista", true) {
                self.enviar(C::RequestUserList);
            }
            let quien = if nick_cmd(&v.nick) == "YO" { "Vos mismo".to_string() } else { format!("{} conectados", v.usuarios.len()) };
            self.gm_texto(&quien, flecha.x + 226.0, y + 4.0, 160.0, 11.0, O_APAGADO);
        } else {
            let t = if v.solapa == S_NPC { "La criatura aparece al lado tuyo." } else { "El objeto cae al piso, al lado tuyo: levantalo enseguida si hay gente." };
            self.gm_texto(t, x0, y + 4.0, ancho, 12.0, O_APAGADO);
        }
        y += 30.0;
        self.ui.separador_oscuro(a.x + a.w / 2.0, y, ancho);
        y += 10.0;
        let pie = a.y + a.h - 58.0;
        let cuerpo = r(x0, y, ancho, pie - 8.0 - y);
        let datos = self.datos_juego();
        let mut accion = None;
        match v.solapa {
            S_EDITAR => self.gm_editar(cuerpo, v),
            S_TELEP => accion = self.gm_telep(cuerpo, v, datos.as_deref()),
            S_NPC => self.gm_npcs(cuerpo, v, datos.as_deref()),
            S_OBJ => self.gm_objetos(cuerpo, v, datos.as_deref()),
            S_BATTLE => accion = self.gm_battle(cuerpo, v),
            _ => accion = self.gm_rapidos(cuerpo, v),
        }
        // Pie: el comando que se va a mandar y "Enviar".
        let caja = r(x0, pie, ancho - 140.0, 30.0);
        self.ui.rect(caja, Color::new(0.0, 0.0, 0.0, 0.55));
        self.ui.borde(caja, O_DORADO_OSC);
        let cmd = v.comando();
        let directa = matches!(v.solapa, S_RAPIDOS | S_BATTLE);
        let (texto, col) = match (&cmd, &v.aviso) {
            (_, Some((t, true))) => (t.clone(), Color::new(1.0, 0.55, 0.45, 1.0)),
            (Ok(c), _) => (format!("Comando: {c}"), O_TITULO),
            (Err(e), _) if directa => (v.aviso.as_ref().map(|x| x.0.clone()).unwrap_or_else(|| e.clone()), O_APAGADO),
            (Err(e), _) => (e.clone(), O_APAGADO),
        };
        let texto = if directa && texto.is_empty() { "Cada botón manda el comando en el momento.".to_string() } else { texto };
        self.gm_texto(&texto, caja.x + 8.0, caja.y + 7.0, caja.w - 16.0, 12.0, col);
        if let Some((t, false)) = &v.aviso {
            if !directa {
                self.gm_texto(t, x0, pie + 34.0, ancho, 11.0, O_APAGADO);
            }
        }
        let ok = cmd.is_ok() && !directa;
        if self.ui.boton_oscuro(r(x0 + ancho - 130.0, pie, 130.0, 30.0), "Enviar", ok) && ok {
            if let Ok(c) = cmd {
                accion = Some((c, false));
            }
        }
        accion
    }

    /// Solapa "Editar personaje".
    fn gm_editar(&mut self, c: R, v: &mut VGmMod) {
        let op = OPCIONES[v.opcion.min(OPCIONES.len() - 1)];
        let mut y = c.y + 4.0;
        self.etiqueta_oscura("¿Qué querés cambiar?", c.x, y);
        y += 20.0;
        let combo = r(c.x, y, 300.0, 24.0);
        if self.gm_combo(combo, op.nombre, v.abierto == Some(Desp::Opcion)) {
            Self::gm_alternar(v, Desp::Opcion, combo, OPCIONES.len());
        }
        y += 34.0;
        for l in self.ui.envolver(op.ayuda, 300.0, 12.0).iter().take(4) {
            self.gm_texto(l, c.x, y, 300.0, 12.0, O_APAGADO);
            y += 16.0;
        }
        y += 10.0;
        match op.valor {
            Valor::Numero(min, max) => {
                self.etiqueta_oscura(&format!("Valor ({} a {})", miles(min), miles(max)), c.x, y);
                y += 20.0;
                self.ui.campo("gmmod.valor", r(c.x, y, 180.0, 24.0), &mut v.valor, OpcCampo { clave: false, max: 12, solo_numeros: true });
            }
            Valor::Lista(l) => {
                self.etiqueta_oscura("Valor", c.x, y);
                y += 20.0;
                let combo = r(c.x, y, 300.0, 24.0);
                let t = l.get(v.eleccion).copied().unwrap_or("(elegí)");
                if self.gm_combo(combo, t, v.abierto == Some(Desp::Valor)) {
                    Self::gm_alternar(v, Desp::Valor, combo, l.len());
                }
            }
            Valor::Skill => {
                self.etiqueta_oscura("Skill", c.x, y);
                y += 20.0;
                let combo = r(c.x, y, 300.0, 24.0);
                let t = SKILLS.get(v.eleccion).copied().unwrap_or("(elegí)");
                if self.gm_combo(combo, t, v.abierto == Some(Desp::Valor)) {
                    Self::gm_alternar(v, Desp::Valor, combo, SKILLS.len());
                }
                y += 34.0;
                self.etiqueta_oscura("Valor (0 a 100)", c.x, y);
                y += 20.0;
                self.ui.campo("gmmod.valor", r(c.x, y, 120.0, 24.0), &mut v.valor, OpcCampo { clave: false, max: 3, solo_numeros: true });
            }
        }
        // A la derecha, el resumen.
        let d = r(c.x + 330.0, c.y + 4.0, c.w - 330.0, 190.0);
        self.ui.rect(d, Color::new(0.0, 0.0, 0.0, 0.35));
        self.ui.borde(d, O_DORADO_OSC);
        let mut y = d.y + 10.0;
        let quien = if nick_cmd(&v.nick) == "YO" { "vos mismo".to_string() } else { v.nick.trim().to_string() };
        let filas = [
            ("Personaje", quien),
            ("Cambia", op.nombre.to_string()),
            ("Comando", format!("/MOD nick {} ...", op.clave)),
            ("Desconectado", if op.desconectado { "Sí: se cambia en su archivo".into() } else { "No: tiene que estar conectado".into() }),
        ];
        for (k, t) in filas {
            self.etiqueta_oscura(k, d.x + 10.0, y);
            self.gm_texto(&t, d.x + 110.0, y, d.w - 120.0, 12.0, O_TEXTO);
            y += 22.0;
        }
        y += 6.0;
        let nota = "Los GMs con rango de Role Master sólo pueden algunas opciones; el servidor contesta por consola si no se puede.";
        for l in self.ui.envolver(nota, d.w - 20.0, 11.0).iter().take(4) {
            self.gm_texto(l, d.x + 10.0, y, d.w - 20.0, 11.0, O_APAGADO);
            y += 14.0;
        }
    }

    /// Marco de una lista con desplazamiento: devuelve las filas visibles (índice, caja).
    pub(crate) fn gm_filas(&mut self, a: R, n: usize, alto: f32, scroll: &mut usize) -> Vec<(usize, R)> {
        self.ui.rect(a, Color::new(0.0, 0.0, 0.0, 0.55));
        self.ui.borde(a, O_DORADO_OSC);
        let visibles = ((a.h - 4.0) / alto).floor().max(1.0) as usize;
        let max = n.saturating_sub(visibles);
        if a.contiene(self.ui.mouse) && self.ui.rueda != 0.0 {
            *scroll = if self.ui.rueda > 0.0 { scroll.saturating_sub(1) } else { (*scroll + 1).min(max) };
        }
        *scroll = (*scroll).min(max);
        if max > 0 {
            let h = (a.h * visibles as f32 / n as f32).max(12.0);
            let by = a.y + (a.h - h) * (*scroll as f32 / max as f32);
            self.ui.rect(r(a.x + a.w - 5.0, by, 3.0, h), O_DORADO_OSC);
        }
        (*scroll..n.min(*scroll + visibles)).map(|i| (i, r(a.x + 2.0, a.y + 2.0 + (i - *scroll) as f32 * alto, a.w - 10.0, alto))).collect()
    }

    /// Fila clickeable (resalta lo elegido y lo que está bajo el mouse).
    fn gm_fila(&mut self, f: R, elegida: bool) -> bool {
        let hover = f.contiene(self.ui.mouse);
        if elegida {
            self.ui.rect(f, ui::C_SELEC);
        } else if hover {
            self.ui.rect(f, Color::new(1.0, 0.9, 0.6, 0.07));
        }
        if hover && self.ui.click && !self.ui.click_usado {
            self.ui.click_usado = true;
            return true;
        }
        false
    }

    /// Campo de búsqueda con su etiqueta. Devuelve la `y` de abajo.
    fn gm_buscador(&mut self, x: f32, y: f32, w: f32, id: &str, etiqueta: &str, b: &mut Busqueda) -> f32 {
        self.etiqueta_oscura(etiqueta, x, y);
        self.ui.campo(id, r(x, y + 18.0, w, 22.0), &mut b.texto, OpcCampo { clave: false, max: 40, solo_numeros: false });
        y + 46.0
    }

    /// Solapa "Teletransportar".
    fn gm_telep(&mut self, c: R, v: &mut VGmMod, d: Option<&DatosJuego>) -> Option<(String, bool)> {
        let iz = 300.0;
        let y = self.gm_buscador(c.x, c.y, iz, "gmmod.mapa", "Buscar mapa (nombre o número)", &mut v.mapas);
        v.mapas.al_dia(d.map(|d| &d.mapas), |m| m.nombre.as_str());
        let lista = r(c.x, y, iz, c.y + c.h - y);
        let ids = v.mapas.ids.clone();
        for (i, f) in self.gm_filas(lista, ids.len(), FILA, &mut v.mapas.scroll) {
            let id = ids[i];
            if self.gm_fila(f, v.mapas.sel == Some(id)) {
                v.mapas.sel = Some(id);
            }
            let m = d.and_then(|d| d.mapa(id));
            self.gm_texto(&format!("{id}"), f.x + 4.0, f.y + 1.0, 40.0, 12.0, O_TITULO);
            let nombre = m.map(|m| m.nombre.as_str()).unwrap_or("(sin datos)");
            self.gm_texto(nombre, f.x + 46.0, f.y + 1.0, f.w - 120.0, 12.0, O_TEXTO);
            if let Some(m) = m {
                self.ui.texto_caja(&m.zona, r(f.x, f.y, f.w - 4.0, f.h), Alin::Der, 11.0, O_APAGADO, false, Trazo::Sombra);
            }
        }
        // Vista del mapa elegido.
        let dx = c.x + iz + 20.0;
        let lado = 236.0;
        let vista = r(dx, c.y, lado, lado);
        self.ui.rect(vista, Color::new(0.0, 0.0, 0.0, 0.7));
        self.ui.borde(vista, O_DORADO_OSC);
        let mut accion = None;
        if let Some(m) = v.mapas.sel {
            if v.vista.as_ref().map(|x| x.0) != Some(m) {
                v.vista = Some((m, self.gm_textura_mapa(m)));
            }
            match v.vista.as_ref().and_then(|x| x.1.clone()) {
                Some(t) => self.ui.imagen(&t, vista, WHITE),
                None => self.ui.texto_caja("Sin vista (falta el mapa)", vista, Alin::Centro, 12.0, O_APAGADO, false, Trazo::Sombra),
            }
            if vista.contiene(self.ui.mouse) && self.ui.click && !self.ui.click_usado {
                self.ui.click_usado = true;
                let px = (((self.ui.mouse.x - vista.x) / lado * 100.0).floor() as i32 + 1).clamp(1, 100);
                let py = (((self.ui.mouse.y - vista.y) / lado * 100.0).floor() as i32 + 1).clamp(1, 100);
                v.x = px.to_string();
                v.y = py.to_string();
            }
            if let (Some(px), Some(py)) = (numero(&v.x), numero(&v.y)) {
                if (1..=100).contains(&px) && (1..=100).contains(&py) {
                    let cx = vista.x + (px as f32 - 0.5) / 100.0 * lado;
                    let cy = vista.y + (py as f32 - 0.5) / 100.0 * lado;
                    self.ui.rect(r(cx - 6.0, cy - 0.5, 12.0, 1.5), Color::new(1.0, 0.2, 0.15, 1.0));
                    self.ui.rect(r(cx - 0.5, cy - 6.0, 1.5, 12.0), Color::new(1.0, 0.2, 0.15, 1.0));
                }
            }
            let nombre = d.and_then(|d| d.mapa(m)).map(|x| x.nombre.clone()).unwrap_or_default();
            self.gm_texto(&format!("Mapa {m} {nombre}"), dx, vista.y + lado + 4.0, lado + 120.0, 12.0, O_TITULO);
        } else {
            self.ui.texto_caja("Elegí un mapa de la lista", vista, Alin::Centro, 12.0, O_APAGADO, false, Trazo::Sombra);
        }
        // Posición y portal.
        let px = dx + lado + 14.0;
        let mut y = c.y;
        self.etiqueta_oscura("X", px, y + 4.0);
        self.ui.campo("gmmod.x", r(px + 18.0, y, 52.0, 22.0), &mut v.x, OpcCampo { clave: false, max: 3, solo_numeros: true });
        y += 30.0;
        self.etiqueta_oscura("Y", px, y + 4.0);
        self.ui.campo("gmmod.y", r(px + 18.0, y, 52.0, 22.0), &mut v.y, OpcCampo { clave: false, max: 3, solo_numeros: true });
        y += 34.0;
        for l in self.ui.envolver("Clic en la vista para elegir la posición.", c.x + c.w - px, 11.0).iter().take(3) {
            self.gm_texto(l, px, y, c.x + c.w - px, 11.0, O_APAGADO);
            y += 14.0;
        }
        y += 10.0;
        let bw = c.x + c.w - px;
        let ir = comando_telep(YO, v.mapas.sel, &v.x, &v.y);
        if self.ui.boton_oscuro(r(px, y, bw, 26.0), "Ir yo", ir.is_ok()) {
            if let Ok(cmd) = ir {
                accion = Some((cmd, false));
            }
        }
        y += 32.0;
        let ct = comando_ct(v.mapas.sel, &v.x, &v.y);
        if self.ui.boton_oscuro(r(px, y, bw, 26.0), "Crear portal", ct.is_ok()) {
            if let Ok(cmd) = ct {
                accion = Some((cmd, false));
            }
        }
        accion
    }

    /// El mapa `n` pintado con los colores del minimapa (una baldosa por píxel).
    fn gm_textura_mapa(&self, n: i32) -> Option<Texture2D> {
        let ruta = ao_recursos::buscar(&self.r.dir, &format!("Recursos/mapa{n}.csm"));
        let m = std::fs::read(ruta).ok().and_then(|b| ao_recursos::csm::Mapa::leer(&b).ok())?;
        let px: Vec<u8> = crate::mapa_mundo::pintar_baldosas(&m, &self.r.graficos.minimapa).concat();
        let t = crate::recursos::textura_rgba(100, 100, &px);
        t.set_filter(FilterMode::Nearest);
        Some(t)
    }

    /// Solapa "Criaturas".
    fn gm_npcs(&mut self, c: R, v: &mut VGmMod, d: Option<&DatosJuego>) {
        let iz = 340.0;
        let y = self.gm_buscador(c.x, c.y, iz, "gmmod.npc", "Buscar criatura (nombre o número)", &mut v.npcs);
        v.npcs.al_dia(d.map(|d| &d.npcs), |n| n.nombre.as_str());
        let lista = r(c.x, y, iz, c.y + c.h - y);
        let ids = v.npcs.ids.clone();
        for (i, f) in self.gm_filas(lista, ids.len(), FILA, &mut v.npcs.scroll) {
            let id = ids[i];
            if self.gm_fila(f, v.npcs.sel == Some(id)) {
                v.npcs.sel = Some(id);
            }
            let n = d.and_then(|d| d.npc(id));
            self.gm_texto(&format!("{id}"), f.x + 4.0, f.y + 1.0, 40.0, 12.0, O_TITULO);
            self.gm_texto(n.map(|n| n.nombre.as_str()).unwrap_or("(sin datos)"), f.x + 46.0, f.y + 1.0, f.w - 110.0, 12.0, O_TEXTO);
            if n.is_some_and(|n| n.hostil) {
                self.ui.texto_caja("hostil", r(f.x, f.y, f.w - 4.0, f.h), Alin::Der, 11.0, Color::new(0.95, 0.45, 0.35, 1.0), false, Trazo::Sombra);
            }
        }
        let dx = c.x + iz + 20.0;
        let dw = c.x + c.w - dx;
        let Some(id) = v.npcs.sel else {
            self.gm_texto("Elegí una criatura de la lista.", dx, c.y + 30.0, dw, 12.0, O_APAGADO);
            return;
        };
        let marco = r(dx, c.y, 120.0, 150.0);
        self.ui.rect(marco, Color::new(0.0, 0.0, 0.0, 0.7));
        self.ui.borde(marco, O_DORADO_OSC);
        let n = d.and_then(|d| d.npc(id)).cloned();
        let hay = n.as_ref().is_some_and(|n| n.cuerpo > 0) && {
            let caja = r(marco.x + 1.0, marco.y + 1.0, marco.w - 2.0, marco.h - 2.0);
            let (cu, ca) = n.as_ref().map(|n| (n.cuerpo, n.cabeza)).unwrap_or_default();
            self.dibujar_criatura_en(cu, ca, caja, caja)
        };
        if !hay {
            self.ui.texto_caja("Sin imagen", marco, Alin::Centro, 11.0, O_APAGADO, false, Trazo::Sombra);
        }
        let tx = marco.x + marco.w + 12.0;
        let tw = c.x + c.w - tx;
        let mut y = c.y;
        let nombre = n.as_ref().map(|n| n.nombre.clone()).unwrap_or_else(|| format!("NPC {id}"));
        self.ui.texto_caja(&self.ui.acortar(&nombre, tw, 15.0), r(tx, y, tw, 20.0), Alin::Izq, 15.0, O_TITULO, true, Trazo::Sombra);
        y += 24.0;
        if let Some(n) = &n {
            let filas = [
                ("Número", id.to_string()),
                ("Vida", miles(n.vida)),
                ("Golpe", format!("{}-{}", n.min_hit, n.max_hit)),
                ("Defensa", n.defensa.to_string()),
                ("Experiencia", miles(n.exp)),
                ("Oro", miles(n.oro)),
                ("Hostil", if n.hostil { "Sí".into() } else { "No".into() }),
            ];
            for (k, t) in filas {
                self.etiqueta_oscura(k, tx, y);
                self.gm_texto(&t, tx + 90.0, y, tw - 90.0, 12.0, O_TEXTO);
                y += 18.0;
            }
        }
        let y = c.y + 160.0;
        let mut rs = v.respawn;
        self.ui.casilla(dx, y, "Con respawn (/RACC): vuelve a aparecer al morir", &mut rs);
        v.respawn = rs;
    }

    /// Solapa "Objetos".
    fn gm_objetos(&mut self, c: R, v: &mut VGmMod, d: Option<&DatosJuego>) {
        let iz = 360.0;
        let y = self.gm_buscador(c.x, c.y, iz, "gmmod.obj", "Buscar objeto (nombre o número)", &mut v.objs);
        v.objs.al_dia(d.map(|d| &d.objetos), |o| o.nombre.as_str());
        let lista = r(c.x, y, iz, c.y + c.h - y);
        let ids = v.objs.ids.clone();
        for (i, f) in self.gm_filas(lista, ids.len(), FILA_OBJ, &mut v.objs.scroll) {
            let id = ids[i];
            let elegida = v.objs.sel == Some(id);
            if self.gm_fila(f, elegida) {
                v.objs.sel = Some(id);
            }
            let o = d.and_then(|d| d.objeto(id));
            let nombre = o.map(|o| o.nombre.clone()).unwrap_or_else(|| format!("Objeto {id}"));
            self.casillero(r(f.x + 1.0, f.y + 1.0, 34.0, 34.0), o.map(|o| o.grh).unwrap_or(0), &nombre, None, None, false);
            self.gm_texto(&nombre, f.x + 42.0, f.y + 2.0, f.w - 46.0, 12.0, O_TEXTO);
            let mut sub = format!("#{id}");
            if let Some(o) = o {
                if !o.tipo_nombre.is_empty() {
                    sub += &format!(" · {}", o.tipo_nombre);
                }
                if o.nivel > 0 {
                    sub += &format!(" · Nivel {}", o.nivel);
                }
            }
            self.gm_texto(&sub, f.x + 42.0, f.y + 18.0, f.w - 46.0, 11.0, O_APAGADO);
        }
        let dx = c.x + iz + 20.0;
        let dw = c.x + c.w - dx;
        let Some(id) = v.objs.sel else {
            self.gm_texto("Elegí un objeto de la lista.", dx, c.y + 30.0, dw, 12.0, O_APAGADO);
            return;
        };
        let o = d.and_then(|d| d.objeto(id)).cloned();
        let icono = r(dx, c.y, 68.0, 68.0);
        self.ui.rect(icono, Color::new(0.0, 0.0, 0.0, 0.7));
        self.ui.borde(icono, O_DORADO_OSC);
        if let Some(g) = o.as_ref().map(|o| o.grh).filter(|g| *g > 0 && self.r.graficos.get(*g).is_some()) {
            self.grh_ui(g, icono.x + 2.0, icono.y + 2.0, 64.0, 64.0, WHITE);
        }
        let tx = icono.x + icono.w + 10.0;
        let tw = c.x + c.w - tx;
        let nombre = o.as_ref().map(|o| o.nombre.clone()).unwrap_or_else(|| format!("Objeto {id}"));
        for (k, l) in self.ui.envolver_ex(&nombre, tw, 14.0, true).iter().take(2).enumerate() {
            self.ui.texto_caja(l, r(tx, c.y + k as f32 * 18.0, tw, 18.0), Alin::Izq, 14.0, O_TITULO, true, Trazo::Sombra);
        }
        let mut y = c.y + 40.0;
        let tipo = o.as_ref().map(|o| o.tipo_nombre.clone()).filter(|t| !t.is_empty()).unwrap_or_else(|| "Objeto".into());
        self.gm_texto(&format!("#{id} · {tipo}"), tx, y, tw, 12.0, O_APAGADO);
        y = (y + 18.0).max(c.y + 76.0);
        if let Some(o) = &o {
            let mut filas: Vec<(&str, String)> = Vec::new();
            if !o.efecto.is_empty() {
                filas.push(("Efecto", o.efecto.clone()));
            }
            if o.max_hit > 0 {
                filas.push(("Golpe", format!("{}-{}", o.min_hit, o.max_hit)));
            }
            if o.max_def > 0 {
                filas.push(("Defensa", format!("{}-{}", o.min_def, o.max_def)));
            }
            filas.push(("Nivel", if o.nivel > 0 { o.nivel.to_string() } else { "cualquiera".into() }));
            filas.push(("Valor", miles(o.valor)));
            if !o.clases_prohibidas.is_empty() {
                filas.push(("No la usan", o.clases_prohibidas.join(", ")));
            }
            if o.newbie {
                filas.push(("Newbie", "Sí".into()));
            }
            for (k, t) in filas {
                self.etiqueta_oscura(k, dx, y);
                self.gm_texto(&t, dx + 86.0, y, dw - 86.0, 12.0, O_TEXTO);
                y += 18.0;
            }
            for l in self.ui.envolver(&o.descripcion, dw, 11.0).iter().take(3) {
                self.gm_texto(l, dx, y, dw, 11.0, O_APAGADO);
                y += 14.0;
            }
        }
        let y = c.y + c.h - 56.0;
        self.etiqueta_oscura(&format!("Cantidad (1 a {})", miles(MAX_CI)), dx, y);
        self.ui.campo("gmmod.cant", r(dx, y + 18.0, 90.0, 24.0), &mut v.cantidad, OpcCampo { clave: false, max: 5, solo_numeros: true });
        for (k, n) in ["1", "10", "100", "1000"].iter().enumerate() {
            if self.ui.boton_oscuro(r(dx + 98.0 + k as f32 * 54.0, y + 18.0, 50.0, 24.0), n, true) {
                v.cantidad = n.to_string();
            }
        }
    }

    /// Solapa "Comandos rápidos".
    fn gm_rapidos(&mut self, c: R, v: &mut VGmMod) -> Option<(String, bool)> {
        let mut accion = None;
        let cols = 5usize;
        let bw = ((c.w - (cols as f32 - 1.0) * 6.0) / cols as f32).floor();
        let mut y = c.y;
        for (g, titulo) in GRUPOS.iter().enumerate() {
            self.etiqueta_oscura(titulo, c.x, y);
            y += 20.0;
            let botones: Vec<&Rapido> = RAPIDOS.iter().filter(|b| b.grupo as usize == g).collect();
            for (k, b) in botones.iter().enumerate() {
                let caja = r(c.x + (k % cols) as f32 * (bw + 6.0), y + (k / cols) as f32 * 28.0, bw, 24.0);
                if self.ui.boton_oscuro(caja, b.texto, true) {
                    match comando_rapido(b, &v.nick) {
                        Ok(cmd) => accion = Some((cmd, b.confirmar)),
                        Err(e) => v.aviso = Some((e, true)),
                    }
                }
            }
            y += botones.len().div_ceil(cols) as f32 * 28.0 + 8.0;
        }
        accion
    }

    /// La lista del desplegable abierto, encima de todo.
    fn gm_desplegada(&mut self, v: &mut VGmMod) {
        let (Some(d), Some(caja)) = (v.abierto, v.caja_lista) else { return };
        let items: Vec<String> = match d {
            Desp::Nick => std::iter::once(YO.to_string()).chain(v.usuarios.iter().cloned()).collect(),
            Desp::Opcion => OPCIONES.iter().map(|o| o.nombre.to_string()).collect(),
            Desp::Valor => match OPCIONES[v.opcion.min(OPCIONES.len() - 1)].valor {
                Valor::Lista(l) => l.iter().map(|s| s.to_string()).collect(),
                Valor::Skill => SKILLS.iter().map(|s| s.to_string()).collect(),
                Valor::Numero(..) => Vec::new(),
            },
        };
        let sel = match d {
            Desp::Nick => None,
            Desp::Opcion => Some(v.opcion),
            Desp::Valor => Some(v.eleccion),
        };
        self.ui.rect(caja, Color::new(0.05, 0.04, 0.03, 1.0));
        self.ui.borde(caja, O_DORADO);
        if let Some((i, _)) = self.ui.lista(caja, &items, sel, &mut v.scroll_lista, 16.0) {
            match d {
                Desp::Nick => v.nick = items[i].clone(),
                Desp::Opcion => {
                    if v.opcion != i {
                        v.opcion = i;
                        v.eleccion = 0;
                        v.valor.clear();
                        v.aviso = None;
                    }
                }
                Desp::Valor => v.eleccion = i,
            }
            v.abierto = None;
        } else if self.ui.click && !self.ui.click_usado && !caja.contiene(self.ui.mouse) {
            v.abierto = None;
        }
    }
}

/// Modo de demostración y `/PROBARVENTANA GMMOD`: abre el panel en la solapa `arg` (número)
/// con usuarios de mentira y, si hay más texto, lo busca (`3 espada` busca espadas).
pub fn demo(app: &mut App, arg: &str) {
    let (solapa, texto) = arg.trim().split_once(' ').unwrap_or((arg.trim(), ""));
    let mut v = VGmMod::nuevo("Pepe".into());
    v.usuarios = vec!["Pepe".into(), "Rustico".into(), "Morgolock".into(), "Ana María".into()];
    v.solapa = solapa.parse::<usize>().unwrap_or(0).min(SOLAPAS.len() - 1);
    v.valor = "1000".into();
    let datos = app.datos_juego();
    match v.solapa {
        S_EDITAR if !texto.is_empty() => v.opcion = texto.parse::<usize>().unwrap_or(0).min(OPCIONES.len() - 1),
        S_TELEP => {
            v.mapas.texto = texto.to_string();
            v.mapas.al_dia(datos.as_deref().map(|d| &d.mapas), |m| m.nombre.as_str());
            v.mapas.sel = v.mapas.ids.first().copied();
            v.x = "62".into();
            v.y = "41".into();
        }
        S_NPC => {
            v.npcs.texto = texto.to_string();
            v.npcs.al_dia(datos.as_deref().map(|d| &d.npcs), |n| n.nombre.as_str());
            v.npcs.sel = v.npcs.ids.first().copied();
        }
        S_OBJ => {
            v.objs.texto = texto.to_string();
            v.objs.al_dia(datos.as_deref().map(|d| &d.objetos), |o| o.nombre.as_str());
            v.objs.sel = v.objs.ids.first().copied();
            v.cantidad = "100".into();
        }
        S_BATTLE => {
            app.battle.activo = true;
            v.battle = crate::gm_battle::demo(texto);
        }
        _ => {}
    }
    app.v.gm_mod = Some(v);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::datos_juego::ObjInfo;

    fn objs() -> HashMap<i32, ObjInfo> {
        let o = |n: &str| ObjInfo { nombre: n.into(), ..Default::default() };
        HashMap::from([
            (38, o("Poción Roja")),
            (37, o("Poción Azul")),
            (2, o("Espada Larga")),
            (382, o("Espada Corta")),
            (380, o("Daga")),
            (3, o("")),
            (900, o("Gran Poción de Maná")),
        ])
    }

    #[test]
    fn buscar_por_texto_y_numero() {
        let t = objs();
        fn n(o: &ObjInfo) -> &str {
            o.nombre.as_str()
        }
        // Sin tildes ni mayúsculas; los que empiezan con lo escrito primero, los cortos antes.
        assert_eq!(buscar(&t, n, "pocion", 10), vec![37, 38, 900]);
        assert_eq!(buscar(&t, n, "POCIÓN roja", 10), vec![38]);
        // Por palabra dentro del nombre.
        assert_eq!(buscar(&t, n, "corta", 10), vec![382]);
        assert_eq!(buscar(&t, n, "mana", 10), vec![900]);
        // Por número: el exacto y después los que empiezan igual, de menor a mayor.
        assert_eq!(buscar(&t, n, "38", 10), vec![38, 380, 382]);
        assert_eq!(buscar(&t, n, "2", 10), vec![2]);
        // Vacío: por número, sin los huecos sin nombre; y respeta el máximo.
        assert_eq!(buscar(&t, n, "", 3), vec![2, 37, 38]);
        assert!(buscar(&t, n, "nada parecido", 10).is_empty());
    }

    #[test]
    fn busqueda_con_y_sin_datos() {
        let t = objs();
        let mut b = Busqueda { texto: "espada".into(), ..Default::default() };
        b.al_dia(Some(&t), |o| o.nombre.as_str());
        assert_eq!(b.ids, vec![2, 382]);
        assert_eq!(b.sel, None);
        b.texto = "espada l".into();
        b.al_dia(Some(&t), |o| o.nombre.as_str());
        assert_eq!((b.ids.clone(), b.sel), (vec![2], Some(2)));
        // Sin el archivo de datos el número escrito igual sirve.
        let mut b = Busqueda { texto: "1234".into(), ..Default::default() };
        b.al_dia(None::<&HashMap<i32, ObjInfo>>, |o| o.nombre.as_str());
        assert_eq!((b.ids.clone(), b.sel), (vec![1234], Some(1234)));
    }

    #[test]
    fn textos_para_el_servidor() {
        assert_eq!(normalizar("Leñador ÁRBOL Pócima"), "lenador arbol pocima");
        assert_eq!(para_servidor("Tácticas de combate"), "Tacticas+de+combate");
        assert_eq!(para_servidor("Clérigo"), "Clerigo");
        assert_eq!(para_servidor("Leñador"), "Leñador");
        assert_eq!(nick_cmd("  "), "YO");
        assert_eq!(nick_cmd(YO), "YO");
        assert_eq!(nick_cmd("Ana María"), "Ana+María");
    }

    fn op(clave: &str) -> OpcionMod {
        *OPCIONES.iter().find(|o| o.clave == clave).unwrap()
    }

    #[test]
    fn comandos_de_mod() {
        assert_eq!(comando_mod("Pepe", &op("ORO"), "1.000", 0).unwrap(), "/MOD Pepe ORO 1000");
        assert!(comando_mod("Pepe", &op("ORO"), "-5", 0).is_err());
        assert!(comando_mod("Pepe", &op("ORO"), "", 0).is_err());
        assert!(comando_mod("Pepe", &op("ORO"), "90000001", 0).is_err());
        assert_eq!(comando_mod("", &op("LEVEL"), "40", 0).unwrap(), "/MOD YO LEVEL 40");
        assert_eq!(comando_mod("Ana María", &op("EXP"), "500", 0).unwrap(), "/MOD Ana+María EXP 500");
        assert_eq!(comando_mod("Ana Paz", &op("CREDITOS"), "500", 0).unwrap(), "/DARCREDITOS Ana Paz 500 desde el panel de staff");
        assert_eq!(comando_mod("", &op("CREDITOS"), "-20", 0).unwrap(), "/DARCREDITOS YO -20 desde el panel de staff");
        assert_eq!(comando_mod("Pepe", &op("CLASE"), "", 0).unwrap(), "/MOD Pepe CLASE Clerigo");
        assert_eq!(comando_mod("Pepe", &op("CLASE"), "", 12).unwrap(), "/MOD Pepe CLASE Leñador");
        assert!(comando_mod("Pepe", &op("CLASE"), "", 99).is_err());
        assert_eq!(comando_mod("Pepe", &op("RAZA"), "", 3).unwrap(), "/MOD Pepe RAZA Enano");
        assert_eq!(comando_mod("Pepe", &op("SEX"), "", 1).unwrap(), "/MOD Pepe SEX Mujer");
        assert_eq!(comando_mod("Pepe", &op("SKILLS"), "100", 0).unwrap(), "/MOD Pepe SKILLS Tacticas+de+combate 100");
        assert!(comando_mod("Pepe", &op("SKILLS"), "101", 0).is_err());
        assert_eq!(comando_mod("Pepe", &op("SKILLSLIBRES"), "10", 0).unwrap(), "/MOD Pepe SKILLSLIBRES 10");
        assert_eq!(comando_mod("Pepe", &op("BODY"), "21", 0).unwrap(), "/MOD Pepe BODY 21");
        assert_eq!(comando_mod("Pepe", &op("CIU"), "3", 0).unwrap(), "/MOD Pepe CIU 3");
        // Velocidad: a uno mismo con /VELOCIDAD, a otro con /MOD.
        assert_eq!(comando_mod(YO, &op("VELOCIDAD"), "", 3).unwrap(), "/VELOCIDAD 1.5");
        assert_eq!(comando_mod("Pepe", &op("VELOCIDAD"), "", 6).unwrap(), "/MOD Pepe VELOCIDAD 4");
        // Todas las claves las entiende el `/MOD` del chat (comandos.rs).
        for o in OPCIONES {
            assert!(
                ["ORO", "EXP", "BODY", "HEAD", "CIU", "CRI", "LEVEL", "CLASE", "SKILLS", "SKILLSLIBRES", "SEX", "RAZA", "VELOCIDAD", "CREDITOS"].contains(&o.clave),
                "{}",
                o.clave
            );
        }
    }

    #[test]
    fn otros_comandos() {
        assert_eq!(comando_telep("Pepe", Some(34), "50", "60").unwrap(), "/TELEP Pepe 34 50 60");
        assert_eq!(comando_telep(YO, Some(1), "1", "100").unwrap(), "/TELEP YO 1 1 100");
        assert!(comando_telep("Pepe", None, "50", "50").is_err());
        assert!(comando_telep("Pepe", Some(1), "0", "50").is_err());
        assert!(comando_telep("Pepe", Some(1), "50", "").is_err());
        assert_eq!(comando_ct(Some(7), "10", "20").unwrap(), "/CT 7 10 20");
        assert_eq!(comando_ci(Some(38), "1.000").unwrap(), "/CI 38 1000");
        assert!(comando_ci(Some(38), "0").is_err());
        assert!(comando_ci(Some(38), "10001").is_err());
        assert!(comando_ci(None, "1").is_err());
        assert_eq!(comando_acc(Some(501), false).unwrap(), "/ACC 501");
        assert_eq!(comando_acc(Some(501), true).unwrap(), "/RACC 501");
        assert!(comando_acc(None, true).is_err());
        let ira = RAPIDOS.iter().find(|b| b.comando == "/IRA {n}").unwrap();
        assert_eq!(comando_rapido(ira, "Pepe").unwrap(), "/IRA Pepe");
        assert!(comando_rapido(ira, YO).is_err());
        let inv = RAPIDOS.iter().find(|b| b.comando == "/INVISIBLE").unwrap();
        assert_eq!(comando_rapido(inv, "").unwrap(), "/INVISIBLE");
        // Los que no tienen vuelta atrás preguntan.
        for c in ["/ECHAR {n}", "/EJECUTAR {n}", "/RAJAR {n}", "/LIMPIAR"] {
            assert!(RAPIDOS.iter().find(|b| b.comando == c).unwrap().confirmar, "{c}");
        }
    }

    #[test]
    fn comando_de_la_solapa() {
        let mut v = VGmMod::nuevo("Pepe".into());
        v.valor = "100".into();
        assert_eq!(v.comando().unwrap(), "/MOD Pepe ORO 100");
        v.solapa = S_TELEP;
        assert!(v.comando().is_err());
        v.mapas.sel = Some(1);
        assert_eq!(v.comando().unwrap(), "/TELEP Pepe 1 50 50");
        v.solapa = S_OBJ;
        v.objs.sel = Some(38);
        assert_eq!(v.comando().unwrap(), "/CI 38 1");
        v.solapa = S_NPC;
        v.npcs.sel = Some(10);
        v.respawn = true;
        assert_eq!(v.comando().unwrap(), "/RACC 10");
        v.solapa = S_RAPIDOS;
        assert!(v.comando().is_err());
    }
}

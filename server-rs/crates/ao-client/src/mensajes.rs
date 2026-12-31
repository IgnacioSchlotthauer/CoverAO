//! Tipos de mensaje de la consola (P-90, P-91): qué líneas se muestran, según las casillas de
//! *Opciones → Consola*, y cuáles se juntan en una sola con "(x5)".
//!
//! El servidor manda los mensajes como texto ya armado (así los espera el cliente viejo), así que
//! el tipo se saca del texto. Lo que no se reconoce es [`Tipo::Otro`] y se muestra siempre: nunca
//! se esconde algo por no conocerlo.

use crate::app::Canal;
use macroquad::prelude::Color;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Tipo {
    /// Charla, avisos importantes y todo lo que no se reconoce: siempre se ve.
    #[default]
    Otro,
    /// Lo que pegan y lanzan el jugador y sus mascotas.
    Dado,
    /// Lo que le pegan y le lanzan.
    Recibido,
    /// Golpes del otro que no llegaron (la criatura falló, lo paró el escudo) y los propios que no apuñalaron:
    /// sale uno por golpe y corría de la consola el daño que se hizo (P-242).
    Fallos,
    /// Experiencia, oro y botín.
    Ganancias,
    /// Resultado de cada intento de trabajar (pescar, talar, minar...).
    Trabajo,
    /// Las palabras mágicas de los hechizos: ya salen arriba de la cabeza.
    PalabrasMagicas,
    /// "Estás demasiado lejos", "No tenés suficiente maná"...
    NoSePudo,
    /// Guardado del mundo y mantenimiento.
    Servidor,
}

/// Qué tipos se muestran en la consola (`[consola]` de `coverao.toml`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Consola {
    /// La solapa elegida: `"todo"`, `"chat"`, `"combate"`, `"global"`, `"clan"`, `"grupo"` o
    /// `"faccion"`.
    pub solapa: String,
    /// A dónde va lo que se escribe sin prefijo (C-239).
    pub escribir: Destino,
    /// Juntar los mensajes iguales en una línea con "(x5)".
    pub agrupar: bool,
    pub dados: bool,
    pub recibidos: bool,
    pub fallos: bool,
    pub ganancias: bool,
    pub trabajo: bool,
    pub palabras_magicas: bool,
    pub no_se_pudo: bool,
    pub servidor: bool,
    /// Tamaño de la letra: 0 chica, 1 mediana, 2 grande (C-271).
    pub letra: u8,
}

impl Default for Consola {
    fn default() -> Self {
        Consola {
            solapa: "todo".into(),
            escribir: Destino::Normal,
            agrupar: true,
            dados: true,
            recibidos: true,
            fallos: false,
            ganancias: true,
            trabajo: true,
            palabras_magicas: false,
            no_se_pudo: true,
            servidor: false,
            letra: 0,
        }
    }
}

/// Los tamaños de letra de la consola que se pueden elegir.
pub const LETRAS: [&str; 3] = ["Chica", "Mediana", "Grande"];

impl Consola {
    pub fn muestra(&self, t: Tipo) -> bool {
        match t {
            Tipo::Otro => true,
            Tipo::Dado => self.dados,
            Tipo::Recibido => self.recibidos,
            Tipo::Fallos => self.fallos,
            Tipo::Ganancias => self.ganancias,
            Tipo::Trabajo => self.trabajo,
            Tipo::PalabrasMagicas => self.palabras_magicas,
            Tipo::NoSePudo => self.no_se_pudo,
            Tipo::Servidor => self.servidor,
        }
    }

    /// (letra, alto del renglón). La mediana es la del cliente viejo.
    pub fn letra(&self) -> (f32, f32) {
        [(9.75, 11.0), (11.0, 12.5), (12.5, 14.0)][self.letra.min(2) as usize]
    }

    /// La solapa como filtro de canal (`None` = todos).
    pub fn filtro(&self) -> Option<Canal> {
        match self.solapa.as_str() {
            "chat" => Some(Canal::Chat),
            "combate" => Some(Canal::Combate),
            "global" => Some(Canal::Global),
            "clan" => Some(Canal::Clan),
            "grupo" => Some(Canal::Grupo),
            "faccion" => Some(Canal::Faccion),
            _ => None,
        }
    }

    pub fn nombre_solapa(f: Option<Canal>) -> &'static str {
        match f {
            None => "todo",
            Some(Canal::Chat) => "chat",
            Some(Canal::Combate) => "combate",
            Some(Canal::Global) => "global",
            Some(Canal::Clan) => "clan",
            Some(Canal::Grupo) => "grupo",
            Some(Canal::Faccion) => "faccion",
        }
    }

    /// Elige la solapa. Las que son de un solo canal también eligen dónde se escribe; al salir de una
    /// de ésas se vuelve a hablar normal, salvo que se haya elegido otro canal a mano.
    pub fn elegir_solapa(&mut self, f: Option<Canal>) {
        let antes = self.filtro().and_then(Destino::de_solapa);
        self.solapa = Self::nombre_solapa(f).into();
        match f.and_then(Destino::de_solapa) {
            Some(d) => self.escribir = d,
            None if antes == Some(self.escribir) => self.escribir = Destino::Normal,
            None => {}
        }
    }
}

/// Las solapas de la consola, en orden.
pub const SOLAPAS: [(Option<Canal>, &str); 7] = [
    (None, "Todo"),
    (Some(Canal::Chat), "Chat"),
    (Some(Canal::Combate), "Combate"),
    (Some(Canal::Global), "Global"),
    (Some(Canal::Clan), "Clan"),
    (Some(Canal::Grupo), "Grupo"),
    (Some(Canal::Faccion), "Facción"),
];

/// Canales del chat: a quién le llega lo que se escribe (C-239).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Destino {
    #[default]
    Normal,
    Gritar,
    Global,
    Clan,
    Grupo,
    Faccion,
    /// C-291: los avisos del staff (`/AVISO`). Sólo lo tienen los GM.
    Gm,
}

impl Destino {
    pub const TODOS: [Destino; 7] =
        [Self::Normal, Self::Gritar, Self::Global, Self::Clan, Self::Grupo, Self::Faccion, Self::Gm];

    /// Los que puede elegir.
    pub fn lista(gm: bool) -> &'static [Destino] {
        const TODOS: &[Destino] = &Destino::TODOS;
        if gm { TODOS } else { &TODOS[..TODOS.len() - 1] }
    }

    pub fn nombre(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Gritar => "Gritar",
            Self::Global => "Global",
            Self::Clan => "Clan",
            Self::Grupo => "Grupo",
            Self::Faccion => "Facción",
            Self::Gm => "GM",
        }
    }

    /// A quién le llega, para la ayuda del selector.
    pub fn ayuda(self) -> &'static str {
        match self {
            Self::Normal => "Lo leen los que están cerca.",
            Self::Gritar => "Lo leen todos los del mapa.",
            Self::Global => "Lo leen todos los conectados.",
            Self::Clan => "Lo lee tu clan, esté donde esté.",
            Self::Grupo => "Lo lee tu grupo, esté donde esté.",
            Self::Faccion => "Lo leen los alistados en tu mismo ejército.",
            Self::Gm => "Lo leen todos los conectados, como aviso del staff con tu nombre.",
        }
    }

    pub fn color(self) -> Color {
        match self {
            Self::Normal => Color::from_rgba(235, 235, 235, 255),
            Self::Gritar => Color::from_rgba(255, 110, 90, 255),
            Self::Global => Color::from_rgba(230, 150, 90, 255),
            Self::Clan => Color::from_rgba(228, 199, 27, 255),
            Self::Grupo => Color::from_rgba(255, 180, 250, 255),
            Self::Faccion => Color::from_rgba(130, 170, 255, 255),
            Self::Gm => Color::from_rgba(90, 230, 120, 255),
        }
    }

    /// El que sigue (o el anterior) en la lista.
    pub fn otro(self, atras: bool, gm: bool) -> Self {
        let l = Self::lista(gm);
        l[(self as usize + if atras { l.len() - 1 } else { 1 }) % l.len()]
    }

    fn de_solapa(c: Canal) -> Option<Self> {
        match c {
            Canal::Chat | Canal::Combate => None,
            Canal::Global => Some(Self::Global),
            Canal::Clan => Some(Self::Clan),
            Canal::Grupo => Some(Self::Grupo),
            Canal::Faccion => Some(Self::Faccion),
        }
    }
}

/// Canal de un `ConsoleMsg`. El servidor no manda de cuál es: se sabe por la consola, la letra
/// (`FontTypeNames`) y cómo empieza.
pub fn canal(consola: u8, fuente: u8, texto: &str) -> Canal {
    const PARTY: u8 = 6;
    const GUILD: u8 = 8;
    const GUILDMSG: u8 = 10;
    const EJERCITOS: [&str; 3] = ["[Armada Real] ", "[Legión Oscura] ", "[Milicia] "];
    match (consola, fuente) {
        (2, _) => Canal::Combate,
        (3, _) if EJERCITOS.iter().any(|e| texto.starts_with(e)) => Canal::Faccion,
        (3, _) => Canal::Global,
        (_, PARTY) => Canal::Grupo,
        (_, GUILD | GUILDMSG) if !texto.starts_with("[Amigos]") => Canal::Clan,
        _ => Canal::Chat,
    }
}

/// Minúsculas, sin tildes ni los signos del principio: el juego mezcla "¡¡Estas muerto!!" con
/// "Estás muerto." y así alcanza con un solo patrón.
fn simplificar(texto: &str) -> String {
    texto
        .trim_start_matches(|c: char| !c.is_alphanumeric())
        .chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' => 'u',
            c => c,
        })
        .collect()
}

/// Tipo de un mensaje de la consola por su texto (no el de la charla: ver [`es_charla`]).
pub fn tipo(texto: &str) -> Tipo {
    let t = simplificar(texto);
    let empieza = |l: &[&str]| l.iter().any(|p| t.starts_with(p));
    let tiene = |l: &[&str]| l.iter().any(|p| t.contains(p));
    if es_charla(texto) {
        return Tipo::Otro;
    }
    if empieza(&["servidor> iniciando worldsave", "servidor> worldsave", "worldsave en"]) {
        return Tipo::Servidor;
    }
    if empieza(&["la criatura fallo", "has rechazado el ataque", "no has logrado apuñalar"]) || t.contains(" te ataco y fallo") {
        return Tipo::Fallos;
    }
    if empieza(&["le has pegado", "le has causado", "has fallado el golpe", "el usuario rechazo", "has apuñalado", "tu golpe"]) {
        return Tipo::Dado;
    }
    if empieza(&["la criatura te ha pegado", "la criatura te ha quitado"]) || tiene(&[" te ha pegado ", " te ha quitado ", " te ha apuñalado"]) {
        return Tipo::Recibido;
    }
    if (empieza(&["has ganado ", "ganaste ", "agarraste "]) && tiene(&["puntos de experiencia", "monedas de oro"]) && !tiene(&["subasta"])) || empieza(&["has matado a la criatura"]) {
        return Tipo::Ganancias;
    }
    if empieza(&[
        "no has pescado nada",
        "has pescado",
        "has conseguido algo de leña",
        "no has conseguido leña",
        "has extraido ",
        "no has conseguido nada",
        "has obtenido raices",
        "no has obtenido",
        "has obtenido un lingote",
        "has construido el objeto",
    ]) {
        return Tipo::Trabajo;
    }
    if empieza(&[
        "estas demasiado lejos",
        "estas muy lejos",
        "estas lejos",
        "no tienes suficiente energia",
        "no tenes suficiente energia",
        "no tenes suficiente mana",
        "no tienes suficiente mana",
        "target invalido",
        "estas muerto",
    ]) {
        return Tipo::NoSePudo;
    }
    Tipo::Otro
}

/// `[Nombre] texto` o `Nombre> texto`: lo dijo alguien, no es un aviso del juego.
fn es_charla(texto: &str) -> bool {
    texto.starts_with('[')
}

/// Cuántas líneas para atrás se busca una igual para juntarlas y hasta cuántos segundos después.
pub const AGRUPAR_LINEAS: usize = 4;
pub const AGRUPAR_SEGUNDOS: f64 = 12.0;

/// El texto con la cuenta: `Has fallado (x3)`.
pub fn con_cuenta(texto: &str, veces: u32) -> String {
    if veces > 1 {
        format!("{texto} (x{veces})")
    } else {
        texto.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tipos_por_texto() {
        for (t, e) in [
            ("¡¡¡La criatura fallo el golpe!!!", Tipo::Fallos),
            ("¡¡¡Has rechazado el ataque con el escudo!!!", Tipo::Fallos),
            ("¡¡Pepe te ataco y fallo!!", Tipo::Fallos),
            ("¡¡¡Has fallado el golpe!!!", Tipo::Dado),
            ("¡¡Le has pegado a la criatura por 120!!", Tipo::Dado),
            ("¡¡La criatura te ha pegado en el torso por 30!!", Tipo::Recibido),
            ("¡¡Pepe te ha pegado en la cabeza por 90!!", Tipo::Recibido),
            ("Has ganado 1500 puntos de experiencia.", Tipo::Ganancias),
            ("¡Agarraste 1.250 monedas de oro!", Tipo::Ganancias),
            ("¡Ganaste 90.000 monedas de oro de Conde Varkhul!", Tipo::Ganancias),
            ("¡Ganaste la subasta de 1 Sable por 500 monedas de oro!", Tipo::Otro),
            ("¡Has extraido 5 minerales!", Tipo::Trabajo),
            ("¡No has pescado nada!", Tipo::Trabajo),
            ("Estás demasiado lejos.", Tipo::NoSePudo),
            ("¡¡Estas muerto!!", Tipo::NoSePudo),
            ("No tenes suficiente mana.", Tipo::NoSePudo),
            ("Servidor> Iniciando WorldSave", Tipo::Servidor),
            ("Worldsave en 1 minuto ...", Tipo::Servidor),
            // Lo importante, la charla y lo desconocido nunca se esconden.
            ("¡Has subido de nivel!", Tipo::Otro),
            ("Has ganado 12 puntos de vida.", Tipo::Otro),
            ("¡¡La criatura te ha envenenado!!", Tipo::Otro),
            ("No estás en modo de combate", Tipo::Otro),
            ("Servidor> El servidor se reinicia en 5 minutos", Tipo::Otro),
            ("[Pepe]Le has pegado a la criatura por 3", Tipo::Otro),
            ("", Tipo::Otro),
        ] {
            assert_eq!(tipo(t), e, "{t}");
        }
    }

    #[test]
    fn de_fabrica_se_ve_lo_importante() {
        let c = Consola::default();
        assert_eq!(c.filtro(), None);
        for (t, se_ve) in [
            (Tipo::Otro, true),
            (Tipo::Dado, true),
            (Tipo::Recibido, true),
            (Tipo::Ganancias, true),
            (Tipo::Fallos, false),
            (Tipo::PalabrasMagicas, false),
            (Tipo::Servidor, false),
        ] {
            assert_eq!(c.muestra(t), se_ve, "{t:?}");
        }
        for (f, _) in SOLAPAS {
            let c = Consola { solapa: Consola::nombre_solapa(f).into(), ..Default::default() };
            assert_eq!(c.filtro(), f);
        }
    }

    #[test]
    fn la_solapa_elige_donde_se_escribe() {
        let mut c = Consola::default();
        c.elegir_solapa(Some(Canal::Clan));
        assert_eq!((c.filtro(), c.escribir), (Some(Canal::Clan), Destino::Clan));
        c.elegir_solapa(Some(Canal::Grupo));
        assert_eq!(c.escribir, Destino::Grupo);
        // Volver a una mezclada: normal.
        c.elegir_solapa(None);
        assert_eq!(c.escribir, Destino::Normal);
        // El elegido a mano no se pierde por mirar otra solapa.
        c.escribir = Destino::Clan;
        c.elegir_solapa(Some(Canal::Combate));
        c.elegir_solapa(Some(Canal::Chat));
        assert_eq!(c.escribir, Destino::Clan);
        // Se guarda en `coverao.toml` y un archivo de antes habla normal.
        let t = toml::to_string(&c).unwrap();
        assert_eq!(toml::from_str::<Consola>(&t).unwrap(), c);
        assert_eq!(toml::from_str::<Consola>("solapa = \"chat\"").unwrap().escribir, Destino::Normal);
    }

    #[test]
    fn los_canales_dan_la_vuelta() {
        for (i, d) in Destino::TODOS.into_iter().enumerate() {
            assert_eq!(d as usize, i);
            assert_eq!(d.otro(false, true).otro(true, true), d);
        }
        // El de los GM no lo ve nadie más.
        assert_eq!(Destino::Faccion.otro(false, false), Destino::Normal);
        assert_eq!(Destino::Faccion.otro(false, true), Destino::Gm);
        assert!(!Destino::lista(false).contains(&Destino::Gm));
    }

    #[test]
    fn canal_de_cada_mensaje() {
        for (c, f, t, espera) in [
            (1, 3, "Hola", Canal::Chat),
            (2, 1, "¡Le has pegado!", Canal::Combate),
            (3, 22, "[Global] Ana: hola", Canal::Global),
            (3, 11, "[Armada Real] Ana: hola", Canal::Faccion),
            (3, 12, "[Legión Oscura] Ana: hola", Canal::Faccion),
            (3, 19, "[Milicia] Ana: hola", Canal::Faccion),
            (1, 6, " [Ana] hola", Canal::Grupo),
            (1, 8, "Dejas el clan.", Canal::Clan),
            (1, 10, "Compañeros de tu clan conectados: Ana", Canal::Clan),
            (1, 10, "[Amigos] Ana: hola", Canal::Chat),
        ] {
            assert_eq!(canal(c, f, t), espera, "{t}");
        }
    }
}

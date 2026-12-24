//! Tipos de mensaje de la consola (P-90, P-91): qué líneas se muestran, según las casillas de
//! *Opciones → Consola*, y cuáles se juntan en una sola con "(x5)".
//!
//! El servidor manda los mensajes como texto ya armado (así los espera el cliente viejo), así que
//! el tipo se saca del texto. Lo que no se reconoce es [`Tipo::Otro`] y se muestra siempre: nunca
//! se esconde algo por no conocerlo.

use crate::app::Canal;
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
    /// Golpes del otro que no llegaron: la criatura falló, lo paró el escudo.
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
    /// La solapa elegida: `"todo"`, `"chat"`, `"combate"` o `"global"`.
    pub solapa: String,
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
}

impl Default for Consola {
    fn default() -> Self {
        Consola {
            solapa: "todo".into(),
            agrupar: true,
            dados: true,
            recibidos: true,
            fallos: false,
            ganancias: true,
            trabajo: true,
            palabras_magicas: false,
            no_se_pudo: true,
            servidor: false,
        }
    }
}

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

    /// La solapa como filtro de canal (`None` = todos).
    pub fn filtro(&self) -> Option<Canal> {
        match self.solapa.as_str() {
            "chat" => Some(Canal::Chat),
            "combate" => Some(Canal::Combate),
            "global" => Some(Canal::Global),
            _ => None,
        }
    }

    pub fn nombre_solapa(f: Option<Canal>) -> &'static str {
        match f {
            None => "todo",
            Some(Canal::Chat) => "chat",
            Some(Canal::Combate) => "combate",
            Some(Canal::Global) => "global",
        }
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
    if empieza(&["la criatura fallo", "has rechazado el ataque"]) || t.contains(" te ataco y fallo") {
        return Tipo::Fallos;
    }
    if empieza(&["le has pegado", "le has causado", "has fallado el golpe", "el usuario rechazo", "has apuñalado", "no has logrado apuñalar", "tu golpe"]) {
        return Tipo::Dado;
    }
    if empieza(&["la criatura te ha pegado", "la criatura te ha quitado"]) || tiene(&[" te ha pegado ", " te ha quitado ", " te ha apuñalado"]) {
        return Tipo::Recibido;
    }
    if (empieza(&["has ganado "]) && tiene(&["puntos de experiencia", "monedas de oro"])) || empieza(&["has matado a la criatura"]) {
        return Tipo::Ganancias;
    }
    if empieza(&[
        "no has pescado nada",
        "has pescado",
        "has conseguido algo de leña",
        "no has conseguido leña",
        "has extraido algunos minerales",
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
        for f in [None, Some(Canal::Chat), Some(Canal::Combate), Some(Canal::Global)] {
            let c = Consola { solapa: Consola::nombre_solapa(f).into(), ..Default::default() };
            assert_eq!(c.filtro(), f);
        }
    }
}

//! Aviso al entrar o salir de una ciudad segura o enemiga (REFERENCIA-IMPERIUM §6 #46).
//!
//! El servidor no avisa nada: las ciudades por facción (D-075, `CiudadesFaccion.dat`) llegan al
//! cliente en `Init/coverao-datos.json` (`faccion`, `ciudad`, `ciudad_segura` de cada mapa) y el
//! bando propio sale del color del nombre (`CharacterCreate.privileges` / `CharStatus`, la tabla
//! de `UserTypeColor`). Las reglas son las de `ao-game/src/ciudades.rs`: una ciudad segura
//! protege a los de su facción (o a todos si es neutral) y sus guardias atacan a los de las
//! otras dos.

use macroquad::prelude::Color;

use crate::app::{App, Canal};

/// Bando de un jugador (como `World::bando` del servidor).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Bando {
    /// Ciudadano imperial o Armada Real (Sagrada Orden).
    Real,
    /// Republicano o miliciano.
    Milicia,
    /// Renegado o Fuerzas del Caos.
    Caos,
}

/// Qué es para el jugador el mapa donde está.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Zona {
    /// Sin ciudad (campo, dungeon) o sin datos.
    Ninguna,
    /// Ciudad segura para él (de su facción o neutral).
    Segura,
    /// Ciudad de otra facción: los guardias lo atacan.
    Enemiga,
    /// Ciudad de una facción, sin bando propio (GM o sin alineación): ni protege ni ataca.
    Ajena,
}

/// Bando según el código de color del nombre (`UserTypeColor`: 1 renegado, 2 ciudadano, 3 Caos,
/// 4 república / Milicia, 5 GM, 6 Armada).
pub fn bando(privilegios: u8) -> Option<Bando> {
    match privilegios {
        2 | 6 => Some(Bando::Real),
        4 => Some(Bando::Milicia),
        1 | 3 => Some(Bando::Caos),
        _ => None,
    }
}

fn bando_de_ciudad(faccion: &str) -> Option<Bando> {
    match faccion {
        "Real" => Some(Bando::Real),
        "Milicia" => Some(Bando::Milicia),
        "Caos" => Some(Bando::Caos),
        _ => None,
    }
}

/// Zona de un mapa con facción `faccion` (`Real`, `Milicia`, `Caos`, `Neutral` o vacío) para un
/// jugador del bando `b`.
pub fn zona(faccion: &str, ciudad_segura: bool, b: Option<Bando>) -> Zona {
    if faccion.is_empty() {
        return Zona::Ninguna;
    }
    if faccion == "Neutral" {
        return if ciudad_segura {
            Zona::Segura
        } else {
            Zona::Ninguna
        };
    }
    match (bando_de_ciudad(faccion), b) {
        (Some(c), Some(b)) if c == b => {
            if ciudad_segura {
                Zona::Segura
            } else {
                Zona::Ninguna
            }
        }
        (Some(_), Some(_)) => Zona::Enemiga,
        (Some(_), None) => Zona::Ajena,
        (None, _) => Zona::Ninguna,
    }
}

fn nombre_faccion(f: &str) -> &'static str {
    match f {
        "Real" => "la Sagrada Orden",
        "Milicia" => "la República",
        "Caos" => "las Fuerzas del Caos",
        _ => "nadie",
    }
}

/// Texto del aviso al pasar de `antes` a `ahora` (`None` = no hay nada que decir) y si es de
/// peligro (rojo) o no (verde).
/// `newbie`: nivel 12 o menos; los guardias defensores (D-120) no atacan a los newbies salvo
/// `AtacaNewbies=1`, así que el aviso no les dice que los van a atacar (C-074).
pub fn aviso(
    antes: Zona,
    ahora: Zona,
    ciudad: &str,
    faccion: &str,
    newbie: bool,
) -> Option<(String, bool)> {
    let lugar = if ciudad.is_empty() {
        "esta ciudad".to_string()
    } else {
        ciudad.to_string()
    };
    match ahora {
        Zona::Segura if antes != Zona::Segura => {
            let de = match faccion {
                "" => String::new(),
                "Neutral" => " (ciudad neutral)".to_string(),
                f => format!(" (ciudad de {})", nombre_faccion(f)),
            };
            Some((format!("Entraste a {lugar}{de}: zona segura, acá no te pueden atacar."), false))
        }
        Zona::Enemiga if antes != Zona::Enemiga && newbie => Some((
            format!(
                "¡Cuidado! {lugar} es de {}: no es zona segura para vos y, cuando dejes de ser newbie, sus guardias te van a atacar.",
                nombre_faccion(faccion)
            ),
            true,
        )),
        Zona::Enemiga if antes != Zona::Enemiga => Some((
            format!("¡Cuidado! {lugar} es de {}: sus guardias te van a atacar y no es zona segura para vos.", nombre_faccion(faccion)),
            true,
        )),
        Zona::Ajena if antes != Zona::Ajena => {
            Some((format!("{lugar} es de {}: acá no estás protegido.", nombre_faccion(faccion)), true))
        }
        Zona::Ninguna => match antes {
            Zona::Segura => Some(("Saliste de la zona segura.".to_string(), true)),
            Zona::Enemiga | Zona::Ajena => Some(("Saliste de la ciudad.".to_string(), false)),
            Zona::Ninguna => None,
        },
        _ => None,
    }
}

/// Cómo se llama el mapa de las sedes de los clanes (`tools/clanes_datos.py`).
const SEDE: &str = "Sede de clan";

impl App {
    /// Una vez por cambio de mapa (o de bando): avisa en la consola la zona en la que se entró.
    pub fn atender_zona(&mut self) {
        if !self.logged || self.mundo.mapa <= 0 {
            return;
        }
        let Some(privilegios) = self
            .mundo
            .personajes
            .get(&self.mundo.user_char)
            .map(|p| p.privilegios)
        else {
            return;
        };
        let mapa = self.mundo.mapa;
        let Some(datos) = self.datos_juego() else {
            return;
        };
        let (faccion, ciudad, segura) = match datos.mapa(mapa as i32) {
            Some(m) => (m.faccion.clone(), m.ciudad.clone(), m.ciudad_segura),
            None => (String::new(), String::new(), false),
        };
        // C-237: la sede del clan es de los suyos.
        let en_sede = datos.mapa(mapa as i32).is_some_and(|m| m.nombre == SEDE);
        let (ahora, ciudad) = if en_sede {
            (Zona::Segura, "la sede de tu clan".to_string())
        } else {
            (zona(&faccion, segura, bando(privilegios)), ciudad)
        };
        let antes = match self.zona_avisada {
            Some((m, z)) if m == mapa && z == ahora => return,
            Some((_, z)) => z,
            None => Zona::Ninguna,
        };
        self.zona_avisada = Some((mapa, ahora));
        if let Some((texto, peligro)) = aviso(
            antes,
            ahora,
            &ciudad,
            &faccion,
            (1..=12).contains(&self.user.nivel),
        ) {
            let color = if peligro {
                Color::from_rgba(255, 90, 60, 255)
            } else {
                Color::from_rgba(90, 220, 110, 255)
            };
            self.consola(texto, color, true, false, Canal::Chat);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bandos_por_color() {
        assert_eq!(bando(2), Some(Bando::Real));
        assert_eq!(bando(6), Some(Bando::Real));
        assert_eq!(bando(4), Some(Bando::Milicia));
        assert_eq!(bando(1), Some(Bando::Caos));
        assert_eq!(bando(3), Some(Bando::Caos));
        assert_eq!(bando(5), None);
        assert_eq!(bando(0), None);
    }

    #[test]
    fn zonas_por_faccion() {
        let real = Some(Bando::Real);
        assert_eq!(zona("", false, real), Zona::Ninguna);
        assert_eq!(zona("Neutral", true, real), Zona::Segura);
        assert_eq!(zona("Neutral", true, None), Zona::Segura);
        assert_eq!(zona("Real", true, real), Zona::Segura);
        assert_eq!(zona("Real", false, real), Zona::Ninguna);
        assert_eq!(zona("Milicia", true, real), Zona::Enemiga);
        assert_eq!(zona("Caos", true, Some(Bando::Milicia)), Zona::Enemiga);
        assert_eq!(zona("Real", true, None), Zona::Ajena);
    }

    #[test]
    fn avisos_de_zona() {
        let (t, _) = aviso(Zona::Enemiga, Zona::Segura, "la sede de tu clan", "", false).unwrap();
        assert_eq!(t, "Entraste a la sede de tu clan: zona segura, acá no te pueden atacar.");
        let (t, peligro) = aviso(Zona::Ninguna, Zona::Segura, "Nix", "Real", false).unwrap();
        assert!(t.contains("Nix") && t.contains("Sagrada Orden") && !peligro);
        let (t, peligro) =
            aviso(Zona::Segura, Zona::Enemiga, "Illiandor", "Milicia", false).unwrap();
        assert!(t.contains("guardias") && peligro);
        let (t, _) = aviso(Zona::Segura, Zona::Enemiga, "Nix", "Real", true).unwrap();
        assert!(t.contains("newbie"));
        assert_eq!(
            aviso(Zona::Segura, Zona::Ninguna, "", "", false).unwrap().0,
            "Saliste de la zona segura."
        );
        // De un mapa de la misma ciudad segura a otro: nada.
        assert!(aviso(Zona::Segura, Zona::Segura, "Nix", "Real", false).is_none());
        assert!(aviso(Zona::Ninguna, Zona::Ninguna, "", "", false).is_none());
    }
}

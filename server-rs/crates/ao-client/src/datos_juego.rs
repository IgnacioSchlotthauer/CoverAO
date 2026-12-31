//! Datos del juego que arma el servidor para el cliente: `Init/coverao-datos.json`.
//!
//! Lo genera `ao-publicar datos-cliente` con los datos del servidor (y los editados encima) y
//! llega a los jugadores con los parches. Tiene los objetos (nombre, tipo, gráfico, valor,
//! golpe, defensa, nivel, clases prohibidas, descripción y qué hacen), las criaturas (vida,
//! experiencia, oro y drops con su probabilidad) y los mapas (nombre, zona, si se puede pelear
//! y qué criaturas hay). Si el archivo no está (cliente sin parchear), [`DatosJuego::cargar`]
//! devuelve `None` y la interfaz lo muestra sin esa información.

use serde::Deserialize;
use std::collections::HashMap;
use std::path::Path;

/// Ruta del archivo dentro de la carpeta del cliente.
pub const ARCHIVO: &str = "Init/coverao-datos.json";

/// Un objeto de `obj.dat`.
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct ObjInfo {
    pub nombre: String,
    /// `ObjType` del servidor (2 arma, 3 armadura, 11 poción...).
    pub tipo: i32,
    /// El tipo en palabras ("Arma", "Poción"...).
    pub tipo_nombre: String,
    pub grh: i32,
    pub valor: i64,
    pub min_hit: i32,
    pub max_hit: i32,
    pub min_def: i32,
    pub max_def: i32,
    /// Nivel mínimo para usarlo (0 = cualquiera).
    pub nivel: i32,
    pub clases_prohibidas: Vec<String>,
    pub descripcion: String,
    /// Qué hace, en pocas palabras ("Cura 30 de vida", "Golpe 4-8", "Defensa 2-5"...); puede
    /// estar vacío.
    pub efecto: String,
    pub newbie: bool,
    /// D-413: "altas", "bajas", "orcos" o "ninguna" para la ropa de cuerpo y las monturas; vacío si no depende de la raza.
    pub razas: String,
    /// D-413: "Mujer" u "Hombre" si sólo la puede vestir uno.
    pub sexo: String,
    /// D-413: "Armada Real", "Caos" o "Milicia" si es de facción.
    pub faccion: String,
    /// D-413: resistencia mágica (los "(RM +N)").
    pub resistencia_magica: i32,
    /// D-413: daño mágico que suma el arma a los hechizos.
    pub dano_magico: i32,
}

/// Un objeto que puede soltar una criatura al morir.
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct DropInfo {
    pub obj: i32,
    pub nombre: String,
    pub cantidad: i32,
    /// De 0 a 1 (cada objeto se tira por separado).
    pub probabilidad: f64,
}

/// Una criatura de `NPCs.dat`.
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct NpcInfo {
    pub nombre: String,
    pub vida: i64,
    /// Experiencia total que da (repartida en los golpes y al matarla).
    pub exp: i64,
    /// Oro que suelta al morir.
    pub oro: i64,
    pub hostil: bool,
    pub atacable: bool,
    pub tipo: i32,
    pub min_hit: i32,
    pub max_hit: i32,
    pub defensa: i32,
    /// `PoderAtaque` y `PoderEvasion` (0 si no vinieron).
    pub poder_ataque: i32,
    pub poder_evasion: i32,
    /// `Body` y `Head` de `NPCs.dat`, para dibujarla (0 en un archivo viejo).
    pub cuerpo: i32,
    pub cabeza: i32,
    /// Se pelea en grupo (D-524).
    pub jefe: bool,
    /// Cómo pelea: lo que llama, lo que marca en el piso, si escapa... (D-535 a D-537).
    pub pelea: String,
    pub drops: Vec<DropInfo>,
}

/// Cuántas criaturas de un tipo hay en un mapa.
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct NpcEnMapa {
    pub npc: i32,
    pub cantidad: u32,
}

/// Un mapa del servidor.
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct MapaInfo {
    pub nombre: String,
    /// `ciudad`, `campo` o `dungeon`.
    pub zona: String,
    pub terreno: String,
    /// `true`: se puede atacar a otros jugadores.
    pub pk: bool,
    /// Tiene partes de zona segura.
    pub zona_segura: bool,
    /// Facción de la ciudad (`Real`, `Milicia`, `Caos`, `Neutral`) o vacío.
    pub faccion: String,
    pub ciudad: String,
    /// Zona segura para los de su facción (o para todos si es neutral).
    pub ciudad_segura: bool,
    pub npcs: Vec<NpcEnMapa>,
    /// Puertas por las que se llega desde otros mapas: `(mapa, x, y)`.
    pub entradas: Vec<(i32, i32, i32)>,
}

/// Modificadores de una raza (`Balance.dat [MODRAZA]`).
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct RazaInfo {
    /// `Humano`, `Elfo`, `Drow`, `Gnomo`, `Enano`, `Orco`.
    pub nombre: String,
    /// Fuerza, agilidad, inteligencia, carisma y constitución.
    pub modificadores: [i32; 5],
}

/// D-627: una habilidad de las clases guerreras.
#[derive(Debug, Clone, Copy, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct HabilidadInfo {
    /// El dibujo del pergamino que la enseña (0: no se sabe).
    pub grh: i32,
    /// No la frena la espera común entre una habilidad y otra.
    pub sin_comun: bool,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct DatosJuego {
    pub version: u32,
    pub objetos: HashMap<i32, ObjInfo>,
    pub npcs: HashMap<i32, NpcInfo>,
    pub mapas: HashMap<i32, MapaInfo>,
    /// Vacío en un archivo viejo (sin la clave) o sin `Balance.dat`.
    pub razas: Vec<RazaInfo>,
    /// D-579: la ficha de cada hechizo (vacío en un archivo viejo).
    pub hechizos: HashMap<i32, String>,
    /// D-627: cuáles de los hechizos son habilidades (vacío en un archivo viejo).
    pub habilidades: HashMap<i32, HabilidadInfo>,
}

impl DatosJuego {
    /// Lee `<dir>/Init/coverao-datos.json`; `None` si no está o no se entiende.
    pub fn cargar(dir: &Path) -> Option<Self> {
        let ruta = ao_recursos::buscar(dir, ARCHIVO);
        let texto = std::fs::read_to_string(ruta).ok()?;
        Self::desde_json(&texto)
    }

    pub fn desde_json(texto: &str) -> Option<Self> {
        serde_json::from_str(texto).ok()
    }

    pub fn objeto(&self, n: i32) -> Option<&ObjInfo> {
        self.objetos.get(&n)
    }

    pub fn npc(&self, n: i32) -> Option<&NpcInfo> {
        self.npcs.get(&n)
    }

    pub fn mapa(&self, n: i32) -> Option<&MapaInfo> {
        self.mapas.get(&n)
    }

    /// Modificadores de la raza `nombre` (sin distinguir mayúsculas), si vinieron.
    pub fn mod_raza(&self, nombre: &str) -> Option<[i32; 5]> {
        self.razas
            .iter()
            .find(|r| r.nombre.eq_ignore_ascii_case(nombre))
            .map(|r| r.modificadores)
    }
}

/// D-446 (P-72): ¿un personaje de clase `clase`, raza `raza` y género `genero` (los números del
/// servidor, desde 1; 0 = no se sabe todavía) puede usar el objeto? Como lo decide el servidor
/// al equiparlo o usarlo: la clase no está entre las prohibidas (`ClasePuedeUsarItem` con
/// `clases_prohibidas_v09`), la ropa de cuerpo es de su altura (`CheckRazaUsaRopa`: Humano,
/// Elfo, Drow y Orco visten la de altos; Gnomo y Enano la de bajos) y la ropa de un solo sexo es
/// del suyo (`SexoPuedeUsarItem`). La facción no cuenta, y el nivel va aparte ([`alcanza_el_nivel`]). Sin el dato (clase o
/// raza 0) no se descarta.
pub fn puede_usar(o: &ObjInfo, clase: u8, raza: u8, genero: u8) -> bool {
    if let Some(c) = crate::app::CLASES.get((clase as usize).wrapping_sub(1)) {
        let c = crate::gm_mod::normalizar(c);
        if o.clases_prohibidas.iter().any(|p| crate::gm_mod::normalizar(p) == c) {
            return false;
        }
    }
    // `race`: 1 Humano, 2 Elfo, 3 Drow, 4 Gnomo, 5 Enano, 6 Orco.
    let alta = matches!(raza, 1 | 2 | 3 | 6);
    let baja = matches!(raza, 4 | 5);
    match o.razas.as_str() {
        "altas" if baja => return false,
        "bajas" if alta => return false,
        "orcos" if (alta || baja) && raza != 6 => return false,
        "ninguna" if alta || baja => return false,
        _ => {}
    }
    // `eGenero`: 1 Hombre, 2 Mujer.
    !matches!((o.sexo.as_str(), genero), ("Mujer", 1) | ("Hombre", 2))
}

/// P-309: ¿alcanza el nivel para usarlo? Con nivel 0 (todavía no se sabe), sí.
pub fn alcanza_el_nivel(o: &ObjInfo, nivel: u8) -> bool {
    nivel == 0 || nivel as i32 >= o.nivel
}

/// Número con puntos de miles: `23000` → `"23.000"`.
pub fn miles(n: i64) -> String {
    let s = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(c);
    }
    if n < 0 {
        out.insert(0, '-');
    }
    out
}

/// Probabilidad como porcentaje legible: `0.09` → `"9%"`, `0.005` → `"0,5%"`.
pub fn porcentaje(p: f64) -> String {
    let v = (p * 100.0).clamp(0.0, 100.0);
    if (v - v.round()).abs() < 0.05 {
        format!("{}%", v.round() as i64)
    } else {
        format!("{v:.1}%").replace('.', ",")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EJEMPLO: &str = r#"{"version":1,
        "objetos":{"38":{"nombre":"Poción Roja","tipo":11,"grh":542,"valor":20,"efecto":"Cura 30 de vida","algo_nuevo":1}},
        "npcs":{"501":{"nombre":"Lobo","vida":75,"exp":23000,"oro":120,"hostil":true,"atacable":true,"tipo":0,
            "cuerpo":10,"cabeza":0,"poder_ataque":80,"poder_evasion":50,
            "drops":[{"obj":414,"nombre":"Piel de Lobo","cantidad":1,"probabilidad":0.09}]}},
        "mapas":{"1":{"nombre":"Ullathorpe","zona":"ciudad","pk":true,"npcs":[{"npc":501,"cantidad":3}]}}}"#;

    #[test]
    fn leer_ejemplo() {
        let d = DatosJuego::desde_json(EJEMPLO).unwrap();
        assert_eq!(d.objeto(38).unwrap().efecto, "Cura 30 de vida");
        assert_eq!(
            d.objeto(38).unwrap().clases_prohibidas,
            Vec::<String>::new()
        );
        let lobo = d.npc(501).unwrap();
        assert_eq!((lobo.exp, lobo.oro), (23000, 120));
        assert_eq!(
            (
                lobo.cuerpo,
                lobo.cabeza,
                lobo.poder_ataque,
                lobo.poder_evasion
            ),
            (10, 0, 80, 50)
        );
        assert_eq!(porcentaje(lobo.drops[0].probabilidad), "9%");
        assert_eq!(
            d.mapa(1).unwrap().npcs[0],
            NpcEnMapa {
                npc: 501,
                cantidad: 3
            }
        );
        assert!(d.mapa(2).is_none());
        assert!(DatosJuego::desde_json("no es json").is_none());
        // Un archivo sin `razas` (generado antes de agregarlas) se sigue leyendo.
        assert!(d.razas.is_empty());
        assert_eq!(d.mod_raza("Humano"), None);
        // Ni sin `habilidades` (D-627), ni si a una le falta algo.
        assert!(d.habilidades.is_empty());
        let d = DatosJuego::desde_json(r#"{"habilidades":{"156":{"grh":17076,"sin_comun":true},"157":{}}}"#).unwrap();
        assert_eq!(d.habilidades[&156], HabilidadInfo { grh: 17076, sin_comun: true });
        assert_eq!(d.habilidades[&157], HabilidadInfo::default());
    }

    #[test]
    fn razas() {
        let d = DatosJuego::desde_json(
            r#"{"razas":[{"nombre":"Humano","modificadores":[2,1,1,0,2]},{"nombre":"Orco","modificadores":[5,-2,-6,-4,3]}]}"#,
        )
        .unwrap();
        assert_eq!(d.mod_raza("humano"), Some([2, 1, 1, 0, 2]));
        assert_eq!(d.mod_raza("Orco"), Some([5, -2, -6, -4, 3]));
        assert_eq!(d.mod_raza("Elfo"), None);
    }

    #[test]
    fn formatos() {
        assert_eq!(miles(0), "0");
        assert_eq!(miles(999), "999");
        assert_eq!(miles(23000), "23.000");
        assert_eq!(miles(1234567), "1.234.567");
        assert_eq!(porcentaje(0.005), "0,5%");
        assert_eq!(porcentaje(1.0), "100%");
    }

    #[test]
    fn sin_archivo() {
        assert!(DatosJuego::cargar(Path::new("/no/existe")).is_none());
    }

    #[test]
    fn el_nivel_tambien_cuenta() {
        let o = ObjInfo { nivel: 10, ..Default::default() };
        assert!(!alcanza_el_nivel(&o, 9) && alcanza_el_nivel(&o, 10));
        assert!(alcanza_el_nivel(&o, 0), "sin saber el nivel no se descarta");
    }

    /// D-446 (P-72): con los datos reales (`Servidor/` con `datos-editados/` encima, como los
    /// arma `ao-publicar datos-cliente`), qué objetos se ven en rojo para cada personaje. Antes la
    /// tienda entera salía en rojo: el servidor no manda si se puede usar y quedaba en `false`.
    #[test]
    fn puede_usar_con_objetos_reales() {
        use std::path::Path;
        let servidor = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../Servidor");
        let editados = servidor.join("../datos-editados");
        if !servidor.join("Dat").is_dir() || !editados.join("Dat/obj.dat").is_file() {
            return;
        }
        let d = ao_publicar::datos_cliente::armar(&ao_publicar::datos_cliente::Origen {
            servidor,
            editados: Some(editados),
        })
        .unwrap();
        let d = DatosJuego::desde_json(&serde_json::to_string(&d).unwrap()).unwrap();
        let o = |i: i32| d.objeto(i).unwrap_or_else(|| panic!("sin el objeto {i}"));
        // Clases (desde 1): 2 Mago, 3 Guerrero, 18 Nigromante. Razas: 1 Humano, 5 Enano.
        // Géneros: 1 Hombre, 2 Mujer.
        const MAGO: u8 = 2;
        const GUERRERO: u8 = 3;
        const NIGROMANTE: u8 = 18;
        const HUMANO: u8 = 1;
        const ENANO: u8 = 5;
        const HOMBRE: u8 = 1;
        const MUJER: u8 = 2;
        // Pergamino general (Proyectil Mágico, 199): para todos.
        for c in 1..=18 {
            assert!(puede_usar(o(199), c, HUMANO, HOMBRE), "clase {c}");
        }
        // Pergamino de mago (Dardo de Escarcha, 1719, CP del resto) y de nigromante (Toque
        // Sombrío, 1724).
        assert!(puede_usar(o(1719), MAGO, HUMANO, HOMBRE));
        assert!(!puede_usar(o(1719), GUERRERO, HUMANO, HOMBRE));
        assert!(!puede_usar(o(1719), NIGROMANTE, HUMANO, HOMBRE));
        assert!(puede_usar(o(1724), NIGROMANTE, ENANO, MUJER));
        assert!(!puede_usar(o(1724), MAGO, HUMANO, HOMBRE));
        // Armadura de Placas Completa (195, de altos) y su versión de bajos (243).
        assert!(puede_usar(o(195), GUERRERO, HUMANO, HOMBRE));
        assert!(!puede_usar(o(195), GUERRERO, ENANO, HOMBRE));
        assert!(puede_usar(o(243), GUERRERO, ENANO, HOMBRE));
        assert!(!puede_usar(o(243), GUERRERO, HUMANO, HOMBRE));
        // Cota de Mallas (Mujer) (499).
        assert!(puede_usar(o(499), GUERRERO, HUMANO, MUJER));
        assert!(!puede_usar(o(499), GUERRERO, HUMANO, HOMBRE));
        // Lo que vende el herrero de armas sin restricciones (Espada Larga, 2) y un báculo
        // (Báculo de Cristal, 1611) para el mago.
        assert!(puede_usar(o(2), GUERRERO, ENANO, MUJER));
        assert!(puede_usar(o(1611), MAGO, HUMANO, HOMBRE));
        // Sin saber todavía la clase ni la raza (antes de `MiniStats`), nada en rojo.
        for i in [195, 243, 499, 1719, 1724] {
            assert!(puede_usar(o(i), 0, 0, 0), "objeto {i}");
        }
    }
}

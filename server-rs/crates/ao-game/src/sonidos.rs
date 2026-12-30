//! Sonidos con número de 16 bits para el cliente nuevo (D-448).
//!
//! `PlayWave` (VB6) lleva el sonido en un byte, así que los números 1–255 son los únicos que
//! entiende el ejecutable viejo, y en su `Recursos/WAV` están todos ocupados. Los sonidos
//! propios que pidió el dueño ("exceptuando casos puntuales no quiero sonidos repetidos") viven
//! en `cliente-editado/WAV/<n>.wav` con n > 255 y llegan al cliente nuevo en el parche; los
//! datos (`WAV=` de `Hechizos.dat`, `SND1..3` de `NPCs.dat`) y el código los nombran con ese
//! número.
//!
//! Al mandarlos ([`World::play_wave`]): un cliente nuevo con saludo
//! [`ao_protocol::extra::VERSION_SONIDO_EXT`] o más recibe [`PaqueteExtra::SonidoExt`] con el número
//! entero; el resto (el VB6, un cliente nuevo más viejo, o con `[compat] sonidos_ext = false`)
//! recibe `PlayWave` con el sonido de [`respaldo`]: el original que ese número reemplazó, que
//! es lo que se oía antes. La lista completa y el criterio están en
//! `docs-migracion/SONIDOS-NUEVOS.md`.

use crate::send::{Datos, SendTarget};
use crate::world::World;
use ao_protocol::{PaqueteExtra, ServerPacket};

/// Último número que entiende `PlayWave`.
pub const MAXIMO_VIEJO: i32 = 255;

/// Sonido nuevo (> 255) → sonido original (1..=255) que reemplaza, para el VB6 y los clientes
/// nuevos más viejos. Ordenado por número (lo comprueba un test).
pub const RESPALDO: &[(u16, u8)] = &[
    (400, 26), // Llamarada
    (401, 26), // Tempestad
    (402, 26), // Llamarada arcana
    (403, 26), // Marchitar
    (404, 26), // Lanza de sombras
    (405, 26), // Enjambre de avispas
    (406, 26), // Desolación
    (407, 26), // Azote lóbrego
    (408, 26), // Azote
    (409, 26), // Castigo de la Guardia
    (410, 26), // Estallido elemental
    (411, 26), // Furia de los elementos
    (412, 26), // Corte umbrío
    (413, 26), // Garra de la muerte
    (414, 26), // Puñal de las sombras
    (415, 27), // Hechizo de NPC
    (416, 27), // Rayo solar
    (417, 27), // Lamento de las almas
    (418, 27), // Furia del bosque
    (419, 27), // Ira de la Naturaleza
    (420, 27), // Rayo de fe
    (421, 27), // Balada cortante
    (422, 27), // Zarzas desgarradoras
    (423, 32), // Desatar la ira
    (424, 16), // Proyectil eléctrico
    (425, 16), // Maldición
    (426, 16), // Palabra sagrada
    (427, 16), // Toque sombrío
    (428, 16), // Espinas punzantes
    (429, 16), // Daga espectral
    (430, 16), // Aguijón sombrío
    (431, 83), // Misil mágico
    (432, 83), // Ráfaga ígnea
    (433, 89), // Llama bendita
    (434, 89), // Sol purificador
    (435, 89), // Juicio del cruzado
    (436, 89), // Ira divina
    (437, 89), // Espada de los cielos
    (438, 8), // Hechizo de la vaca loca
    (439, 8), // Luz punitiva
    (440, 8), // Luz justiciera
    (441, 8), // Martillo de luz
    (442, 8), // Golpe de luz
    (443, 65), // Terremoto
    (444, 65), // Tormento del abismo
    (445, 65), // Ira de Gaia
    (446, 65), // Hoja del vacío
    (447, 56), // HechizoNPCC
    (448, 56), // Semillas de fuego
    (449, 56), // Haz arcano
    (450, 56), // Descarga de la Guardia
    (451, 94), // Acorde disonante
    (452, 94), // Réquiem atronador
    (453, 94), // Alarido de la sirena
    (454, 75), // Tormenta ácida
    (455, 75), // Tornado
    (456, 49), // Nota hiriente
    (457, 109), // Esfera de relámpagos
    (458, 109), // Canto del trueno
    (459, 17), // Intimidar al espíritu
    (460, 92), // Cobijo seguro de Leomundo
    (461, 124), // Raíces asfixiantes
    (462, 55), // Resucitar familiar o mascota
    (463, 10), // HechizoNPCB
    (464, 10), // Flecha de la Guardia
    (465, 70), // Fuente de vida
    (466, 18), // Círculo curativo
    (467, 72), // Pregonar la palabra de Dios
    (468, 72), // Destello divino
    (469, 69), // Honor del Paladín
    (470, 69), // Prevención del mal
    (471, 105), // Inmovilizar
    (472, 46), // Poción amarilla (agilidad)
    (473, 46), // Poción verde (fuerza)
    (474, 46), // Poción roja (vida)
    (475, 46), // Poción azul (maná)
    (476, 46), // Poción para la parálisis
    (477, 46), // Poción anti-estupidez
    (478, 98), // Demonios (muerte)
    (479, 142), // Guardián (muerte)
    (480, 142), // Castigador (muerte)
    (481, 142), // Asolador de la Muerte (muerte)
    (482, 142), // Vampiro transformado (muerte)
    (483, 35), // Hombre lobo (ataque)
    (484, 9), // Hombre lobo (herido)
    (485, 8), // Vaca (herida)
    (486, 102), // Cíclope (muerte)
    (487, 49), // Bardo (ataque)
    (488, 46), // Bandido (ataque)
    (489, 46), // Señor de la Oscuridad (ataque, D-509)
    (490, 142), // Señor de la Oscuridad (muerte, D-509)
    (491, 105), // Enredar (D-523)
    (492, 108), // Soltarse (D-523)
    (493, 105), // Traba (D-523)
    (494, 2),   // Boleadoras (D-523)
    (495, 46),   // Conde Varkhul (ataque, D-526)
    (496, 142),  // Conde Varkhul (muerte, D-526)
    (497, 46),   // Coloso de Zafiro (ataque, D-526)
    (498, 142),  // Coloso de Zafiro (muerte, D-526)
    (499, 142),  // Esqueleto Guardián (muerte, D-526)
    (500, 142),  // Fantasma (muerte, D-526)
    (501, 142),  // Espectro Encadenado (muerte, D-526)
    (502, 142),  // Vampiresa (muerte, D-526)
    (503, 9),    // Bestia de las Cavernas (herida, D-526)
    (504, 142),  // Guardia Lagarto (muerte, D-526)
    (505, 142),  // Gusano Gigante (muerte, D-526)
    (506, 46),   // Desgarrador (ataque, D-526)
    (507, 142),  // Gigante Rompehuesos (muerte, D-526)
    (508, 142),  // Brasa Viva (muerte, D-526)
    (509, 142),  // Fuego Fatuo (muerte, D-526)
    (510, 142),  // Rata Madre (muerte, D-535)
    (511, 142),  // Bruja de Huesos (muerte, D-535)
    (512, 142),  // Tejedora (muerte, D-535)
    (513, 142),  // Centurión Maldito (muerte, D-535)
    (514, 142),  // Heraldo de la Ceniza (muerte, D-535)
    (515, 98),   // Un jefe llama criaturas (D-535)
    (516, 26),   // Charco de veneno (D-536)
    (517, 217),  // Destello que ciega (D-536)
    (518, 27),   // Fuego en el piso (D-536)
    (519, 64),   // Temblor (D-536)
    (520, 245), // Metamorfosis: Gólem (D-597)
    (521, 245), // Metamorfosis: Dragón (D-597)
    (522, 245), // Metamorfosis: Lobo (D-597)
    (523, 245), // Metamorfosis: Ogro (D-597)
    (524, 245), // Metamorfosis: Jabalí (D-597)
    (525, 245), // Metamorfosis: Árbol (D-597)
    (526, 245), // Metamorfosis: Oso Pardo (D-597)
    (528, 245), // Metamorfosis: Araña (D-597)
    (529, 245), // Metamorfosis: Demonio (D-597)
    (530, 245), // Metamorfosis: Serpiente (D-597)
    (531, 245), // Metamorfosis: Murciélago (D-597)
    (532, 245), // Metamorfosis: Tigre (D-597)
    (533, 130), // Materializar: Bebida (D-597)
    (534, 203), // Mirada penetrante (D-597)
    (535, 75),  // Bomba mágica (D-597)
    (536, 10),  // Golpe: Momia (D-603)
    (537, 10),  // Golpe: Golem de bronce (D-603)
    (538, 10),  // Golpe: Golem de piedra (D-603)
    (539, 10),  // Golpe: Golem de plata (D-603)
    (540, 10),  // Golpe: Golem de oro (D-603)
    (541, 10),  // Golpe: Golem infernal (D-603)
    (542, 10),  // Golpe: Golem de hielo (D-603)
    (543, 10),  // Golpe: Golem protector del Fuego (D-603)
    (544, 10),  // Golpe: Golem protector del Aire (D-603)
    (545, 10),  // Golpe: Golem de Escarcha (D-603)
    (546, 10),  // Golpe: zombis (D-603)
    (547, 10),  // Golpe: esqueletos (D-603)
    (548, 10),  // Golpe: fantasmas (D-603)
    (549, 10),  // Golpe: vampiros y liches (D-603)
    (550, 10),  // Golpe: goblins y duendes (D-603)
    (551, 10),  // Golpe: orcos (D-603)
    (552, 10),  // Golpe: ogros y gigantes (D-603)
    (553, 10),  // Golpe: Ent (D-603)
    (554, 10),  // Golpe: aves (D-603)
    (555, 10),  // Golpe: insectos (D-603)
    (556, 10),  // Golpe: mordidas (D-603)
    (557, 10),  // Golpe: fuego (D-603)
    (558, 10),  // Golpe: agua y barro (D-603)
    (559, 10),  // Golpe: reptiles (D-603)
    (560, 10),  // Golpe: demonios (D-603)
    (561, 10),  // Golpe: dragones (D-603)
    (562, 10),  // Golpe: gente con espada (D-603)
    (563, 10),  // Golpe: hechiceros (D-603)
    (564, 108), // Romper cadenas (D-627)
    (565, 17),  // Grito de guerra (D-627)
    (566, 18),  // Segundo aliento (D-627)
    (567, 37),  // Muro de acero (D-627)
    (568, 25),  // Pulso firme (D-627)
    (569, 18),  // Vendaje de campaña (D-627)
    (570, 2),   // Precio de sangre (D-627)
    (571, 17),  // Sed de arena (D-627)
    (572, 2),   // Juego de piernas (D-627)
    (573, 10),  // Golpe de arena (D-627)
    (574, 18),  // Hierbas del monte (D-627)
    (575, 215), // Ojo de halcón (D-627)
    (576, 2),   // Paso del zorro (D-627)
    (577, 8),   // Voto del cruzado (D-627)
    (578, 37),  // Égida de la fe (D-627)
    (579, 18),  // Plegaria de batalla (D-627)
    (580, 135), // Punto débil (D-627)
    (581, 2),   // Paso de sombra (D-627)
    (582, 85),  // Filo hambriento (D-627)
    (583, 103), // Ensañarse (D-627)
    (584, 76),  // Escurrirse (D-627)
    (585, 46),  // Remiendo apurado (D-627)
    (586, 46),  // Cae un Cofre de Pociones (D-641)
    (587, 46),  // Se abre un Cofre de Pociones (D-641)
    (588, 46),  // Cae un Cofre de Reliquias (D-644)
    (589, 46),  // Se abre un Cofre de Reliquias (D-644)
];

/// D-603: los golpes propios (`Snd1` de las criaturas que pegan cuerpo a cuerpo, `tools/sonidos/golpes.py`). Suenan cuando el golpe da y en lugar de
/// `snd::IMPACTO`, el golpe seco de siempre, que en un golem parecía un flechazo.
pub const GOLPES: std::ops::RangeInclusive<i32> = 536..=563;

/// Boleadoras en el aire (D-523).
pub const BOLEADORAS: i32 = 494;
/// Un jefe llama a sus criaturas (D-535).
pub const INVOCADOR: i32 = 515;
/// Cae un ataque en zona de veneno, ceguera, fuego o temblor (D-536).
pub const ZONA: [i32; 4] = [516, 517, 518, 519];

/// Sonidos de beber cada poción (D-448): antes todas sonaban con `snd::BEBER` (46), que queda
/// para las bebidas y de respaldo.
pub mod pocion {
    /// Amarilla (agilidad, `TipoPocion = 1`).
    pub const AGILIDAD: i32 = 472;
    /// Verde (fuerza, 2).
    pub const FUERZA: i32 = 473;
    /// Roja (vida, 3).
    pub const VIDA: i32 = 474;
    /// Azul (maná, 4).
    pub const MANA: i32 = 475;
    /// Remover parálisis (`Case 7`).
    pub const PARALISIS: i32 = 476;
    /// Anti-estupidez (9, D-083).
    pub const ESTUPIDEZ: i32 = 477;
}

/// El sonido que se manda con `PlayWave` en lugar de `wave`: el mismo si es de 1 a 255, el de
/// [`RESPALDO`] si es nuevo, `None` si no hay (0, negativo o un número nuevo sin respaldo: no
/// suena nada).
pub fn respaldo(wave: i32) -> Option<u8> {
    if (1..=MAXIMO_VIEJO).contains(&wave) {
        return Some(wave as u8);
    }
    let n = u16::try_from(wave).ok()?;
    RESPALDO.binary_search_by_key(&n, |&(k, _)| k).ok().map(|i| RESPALDO[i].1)
}

impl World {
    /// `SendData(route, idx, PrepareMessagePlayWave(wave, x, y))` con `wave` de 16 bits: a cada
    /// conexión le llega `SonidoExt` o `PlayWave` con el [`respaldo`] según su cliente.
    pub fn play_wave(&mut self, route: SendTarget, idx: i16, wave: i32, x: i16, y: i16) {
        let (x, y) = (crate::send::to_u8(x as i32), crate::send::to_u8(y as i32));
        let viejo = respaldo(wave).map(|w| crate::send::encode(&ServerPacket::PlayWave { wave: w, x, y })).unwrap_or_default();
        if wave <= MAXIMO_VIEJO || !self.opts.sonidos_ext || wave > i16::MAX as i32 {
            self.send_datos(route, idx, Datos::Todos(&viejo));
            return;
        }
        let p = PaqueteExtra::SonidoExt { wave: wave as u16, x, y };
        let nuevo = p.bytes();
        self.send_datos(route, idx, Datos::PorVersion { version: p.version_minima(), nuevo: &nuevo, viejo: &viejo });
    }

    /// [`play_wave`](Self::play_wave) a un solo usuario (en su buffer de salida, como `Write*`).
    pub fn write_wave(&mut self, ui: i16, wave: i32, x: i16, y: i16) {
        let (x, y) = (crate::send::to_u8(x as i32), crate::send::to_u8(y as i32));
        let u = &self.users[ui as usize];
        let nuevo = u.cliente_nuevo && u.cliente_nuevo_version >= ao_protocol::extra::VERSION_SONIDO_EXT;
        if wave > MAXIMO_VIEJO && wave <= i16::MAX as i32 && self.opts.sonidos_ext && nuevo {
            self.write_raw(ui, &PaqueteExtra::SonidoExt { wave: wave as u16, x, y }.bytes());
        } else if let Some(w) = respaldo(wave) {
            self.write(ui, &ServerPacket::PlayWave { wave: w, x, y });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn respaldo_ordenado_y_valido() {
        for w in RESPALDO.windows(2) {
            assert!(w[0].0 < w[1].0, "RESPALDO desordenado o repetido: {w:?}");
        }
        for &(n, v) in RESPALDO {
            assert!(n as i32 > MAXIMO_VIEJO && v > 0, "{n} -> {v}");
            assert_eq!(respaldo(n as i32), Some(v));
        }
        assert_eq!(respaldo(83), Some(83));
        assert_eq!(respaldo(0), None);
        assert_eq!(respaldo(-3), None);
        assert_eq!(respaldo(40_000), None);
    }
}

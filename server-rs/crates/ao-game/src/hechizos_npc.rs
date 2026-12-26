//! D-423 (`[compat] hechizos_npc_variados`): cómo elige hechizo una criatura.
//!
//! `NpcLanzaUnSpell` (AI_NPC.bas:857) elige al azar entre `Sp1..SpN` y lanza en cada turno de
//! ataque (`IntervaloNpcPuedeAtacar`, 1,6 s). Con listas como `Paralizar` + `Apocalipsis`, la
//! mitad de los turnos son parálisis; si el usuario ya está paralizado ese turno se pierde (no
//! hace nada y tampoco pega), y las criaturas con sólo `Paralizar` (Medusa, Chamán Ártico) no
//! hacen otra cosa. Para el staff además el daño no se ve (`NpcLanzaSpellSobreUser` sólo daña
//! a los usuarios comunes y no muestra nada), así que probando con un GM "todos paralizan".
//!
//! Con la opción:
//! - **Daño** (`SubeHP=2`) es lo normal.
//! - **Control** (paralizar, inmovilizar, estupidez, bajar fuerza/agilidad/energía): nunca si
//!   el objetivo ya está paralizado o inmovilizado (o estúpido, para la estupidez); después de
//!   uno, al menos [`LANZAMIENTOS_ENTRE_CONTROLES`] lanzamientos de daño; y cuando se puede, una
//!   chance de [`CHANCE_CONTROL`] (en promedio 1 de cada 6 lanzamientos si tiene daño).
//! - **Curar** (`SubeHP=1`) no se lanza sobre el enemigo, y los hechizos sin efecto sobre un
//!   usuario (Detectar invisibilidad, Señal a tu mascota) no gastan el turno.
//! - Si no queda nada para lanzar, la criatura no gasta el turno: pega si está al lado.

use ao_data::spells::Hechizo;

use crate::world::World;

/// Lanzamientos de daño mínimos entre dos controles.
pub const LANZAMIENTOS_ENTRE_CONTROLES: u8 = 3;
/// Chance (1 en N) de controlar cuando se puede.
pub const CHANCE_CONTROL: i32 = 3;

/// Qué hace un hechizo de criatura sobre su objetivo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClaseHechizoNpc {
    Dano,
    /// Parálisis o inmovilización.
    Inmoviliza,
    /// Estupidez.
    Estupidez,
    /// Baja fuerza, agilidad o energía (Terror del Rey Dragón).
    Debilita,
    Cura,
    /// Nada sobre un usuario (Detectar invisibilidad, Señal a tu mascota...).
    Nada,
}

impl ClaseHechizoNpc {
    pub fn es_control(self) -> bool {
        matches!(self, Self::Inmoviliza | Self::Estupidez | Self::Debilita)
    }
}

/// Clase de un hechizo según lo que `NpcLanzaSpellSobreUser` hace con él.
pub fn clase_hechizo_npc(sp: &Hechizo) -> ClaseHechizoNpc {
    if sp.sube_h_p == 2 {
        ClaseHechizoNpc::Dano
    } else if sp.paraliza == 1 || sp.inmoviliza == 1 {
        ClaseHechizoNpc::Inmoviliza
    } else if sp.estupidez == 1 {
        ClaseHechizoNpc::Estupidez
    } else if sp.sube_fuerza == 2 || sp.sube_agilidad == 2 || sp.sube_sta == 2 {
        ClaseHechizoNpc::Debilita
    } else if sp.sube_h_p == 1 {
        ClaseHechizoNpc::Cura
    } else {
        ClaseHechizoNpc::Nada
    }
}

/// Estado del objetivo que importa para elegir.
#[derive(Debug, Clone, Copy, Default)]
pub struct ObjetivoHechizo {
    pub paralizado: bool,
    pub estupido: bool,
    /// Otra criatura: no se la puede debilitar ni volver estúpida.
    pub es_npc: bool,
}

impl World {
    /// Elige el hechizo que `ni` le tira a un objetivo en el estado `obj`, o `None` si no tiene
    /// nada útil para tirarle. No cambia el contador de controles (ver
    /// [`World::contar_hechizo_npc`]).
    pub fn elegir_hechizo_npc(&mut self, ni: i16, obj: ObjetivoHechizo) -> Option<i16> {
        let (lista, desde_control) = {
            let n = &self.npcs[ni as usize];
            let k = (n.flags.lanza_spells as usize).min(n.spells.len());
            (n.spells[..k].to_vec(), n.hechizos_sin_control)
        };
        let mut dano = Vec::new();
        let mut control = Vec::new();
        for h in lista {
            let Ok(sp) = self.data.spells.get(h as i32) else { continue };
            match clase_hechizo_npc(sp) {
                ClaseHechizoNpc::Dano => dano.push(h),
                ClaseHechizoNpc::Inmoviliza if !obj.paralizado => control.push(h),
                ClaseHechizoNpc::Estupidez if !obj.estupido && !obj.es_npc => control.push(h),
                ClaseHechizoNpc::Debilita if !obj.es_npc => control.push(h),
                _ => {}
            }
        }
        let puede_controlar = !control.is_empty() && desde_control >= LANZAMIENTOS_ENTRE_CONTROLES;
        let controla = puede_controlar && (dano.is_empty() || self.rng.random_number(1, CHANCE_CONTROL) == 1);
        let de = if controla { &control } else { &dano };
        if de.is_empty() {
            return None;
        }
        let i = self.rng.random_number(1, de.len() as i32) as usize - 1;
        Some(de[i])
    }

    /// Anota que `ni` lanzó `h`: un control reinicia la cuenta de lanzamientos desde el último.
    pub fn contar_hechizo_npc(&mut self, ni: i16, h: i16) {
        let control = self.data.spells.get(h as i32).map(|sp| clase_hechizo_npc(sp).es_control()).unwrap_or(false);
        let n = &mut self.npcs[ni as usize];
        n.hechizos_sin_control = if control { 0 } else { n.hechizos_sin_control.saturating_add(1) };
    }
}

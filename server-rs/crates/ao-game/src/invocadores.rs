//! D-535 (`[compat] jefes_que_invocan`): jefes que llaman criaturas durante la pelea.
//!
//! El VB6 tenía un solo caso, escrito a mano: al rey pretoriano no se lo podía atacar mientras
//! quedara vivo parte de su ejército (`PuedeAtacarNPC`, SistemaCombate.bas). Acá la regla sale de
//! `NPCs.dat` y sirve para cualquier jefe (criatura con `ReapareceMin`):
//!
//! | Clave | Qué hace |
//! |---|---|
//! | `InvocaNpc` | la criatura que llama; sin esto, nada de lo demás corre |
//! | `InvocaCuantos` | cuántas llama; una más con [`VIDA_FINAL`] % de vida o menos |
//! | `InvocaCada` | segundos que está sola desde que cae la última hasta que llama de nuevo; 0: sólo llama al bajar a cada una de [`VIDA_LLAMA`] |
//! | `InvocaProtege` | 1: mientras quede una viva no se le puede hacer daño |
//! | `InvocaCura` | milésimas de su vida que recupera por segundo por cada una viva |
//! | `InvocaLibera` | cada cuántos segundos les saca la parálisis, si alguna está paralizada |
//! | `InvocaFrase`, `LiberaFrase`, `SolaFrase` | lo que dice al llamarlas, al soltarlas y al quedarse sola |
//! | `GuardaDistancia` | no se acerca a menos de esas casillas (esta corre aunque no llame a nadie) |
//!
//! Las que llama no dan experiencia, oro ni objetos (si no, convendría no matar nunca al jefe) y
//! desaparecen con él. Si se alejan mucho vuelven a su lado. Pegarles cuenta como pelear con el jefe para repartir el oro.

use ao_data::maps::WorldPos;
use vb6compat::VbResult;

use crate::send::{font, SendTarget};
use crate::usuarios::chat_over_head;
use crate::world::World;

/// Vida (%) a la que llama un jefe con `InvocaCada=0`.
pub const VIDA_LLAMA: [i64; 3] = [75, 50, 25];
/// Con esta vida (%) o menos llama a una más.
pub const VIDA_FINAL: i64 = 30;
/// A más casillas que estas del jefe, vuelven con él.
const LEJOS: i16 = 11;
/// Cada cuántos segundos cobra la vida de `InvocaCura`.
const CURA_CADA: i32 = 2;
/// El efecto de Curar heridas graves (`Hechizos.dat`, 5).
const FX_CURA: i16 = 9;
const COLOR_FRASE: i32 = 0x0060_60FF;

/// Lo que dice `NPCs.dat` y cómo viene la pelea.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Invocador {
    pub npc: i16,
    pub cuantos: i16,
    pub cada: i32,
    pub libera: i32,
    pub cura: i32,
    pub protege: bool,
    pub distancia: i16,
    pub frase_llama: String,
    pub frase_libera: String,
    pub frase_sola: String,
    /// Cuántas veces llamó.
    pub llamadas: usize,
    /// Desde cuándo está sola (`tactual`).
    pub sola_desde: Option<i32>,
    pub libero: i32,
    pub curo: i32,
}

impl World {
    fn invoca(&self, ni: i16) -> bool {
        self.opts.jefes_que_invocan && self.npcs[ni as usize].invoca.npc > 0 && self.es_jefe(ni)
    }

    /// ¿Las criaturas que llamó le frenan todo el daño?
    pub fn jefe_protegido(&self, ni: i16) -> bool {
        let n = &self.npcs[ni as usize];
        n.invoca.protege && n.mascotas > 0 && self.invoca(ni)
    }

    /// Le avisa a `ui` que primero hay que matar a las otras. `false`: se lo puede atacar.
    pub(crate) fn avisar_jefe_protegido(&mut self, ni: i16, ui: i16) -> bool {
        if !self.jefe_protegido(ni) {
            return false;
        }
        let otra = self.npcs.iter().find(|n| n.flags.npc_active && n.maestro_npc == ni).map(|n| n.name.clone());
        let texto = format!(
            "A {} no le entra nada mientras le queden criaturas ({}): matalas primero.",
            self.npcs[ni as usize].name.trim(),
            otra.unwrap_or_default()
        );
        self.write_console_msg(1, ui, &texto, font::FIGHT);
        true
    }

    /// La mascota o la invocación de un jugador deja de atacar a un jefe protegido.
    pub(crate) fn mascota_contra_protegido(&mut self, atacante: i16, victima: i16) -> bool {
        let amo = self.npcs[atacante as usize].maestro_user;
        let frena = if amo > 0 { self.avisar_jefe_protegido(victima, amo) } else { self.jefe_protegido(victima) };
        if frena {
            self.npcs[atacante as usize].target_npc = 0;
        }
        frena
    }

    pub(crate) fn jefe_dice(&mut self, ni: i16, frase: &str) {
        if !frase.is_empty() {
            let ci = self.npcs[ni as usize].ch.char_index;
            self.send_data(SendTarget::ToNPCArea, ni, &chat_over_head(frase, ci, COLOR_FRASE));
        }
    }

    /// Lo que hace con sus criaturas en un turno de IA. `true`: gastó el turno.
    pub(crate) fn invocador_turno(&mut self, ni: i16) -> VbResult<bool> {
        if !self.invoca(ni) {
            return Ok(false);
        }
        let ahora = self.tactual();
        let n = &self.npcs[ni as usize];
        let pasaron = |desde: i32, segundos: i32| ahora.wrapping_sub(desde) >= segundos * 1000;
        let vida = n.stats.min_hp as i64 * 100 / n.stats.max_hp.max(1) as i64;
        if n.mascotas > 0 {
            self.traer_invocadas(ni)?;
            let n = &self.npcs[ni as usize];
            if n.invoca.cura > 0 && pasaron(n.invoca.curo, CURA_CADA) {
                self.curar_jefe(ni, ahora);
            }
            let i = &self.npcs[ni as usize].invoca;
            if i.libera > 0 && pasaron(i.libero, i.libera) && self.npcs[ni as usize].can_attack == 1 {
                return Ok(self.soltar_invocadas(ni, ahora));
            }
            return Ok(false);
        }
        if n.invoca.llamadas > 0 && n.invoca.sola_desde.is_none() {
            let frase = n.invoca.frase_sola.clone();
            self.npcs[ni as usize].invoca.sola_desde = Some(ahora);
            self.jefe_dice(ni, &frase);
            return Ok(false);
        }
        let toca = match n.invoca.sola_desde {
            _ if n.invoca.cada == 0 => VIDA_LLAMA.get(n.invoca.llamadas).is_some_and(|&v| vida <= v),
            Some(desde) => pasaron(desde, n.invoca.cada),
            None => true,
        };
        if !toca {
            return Ok(false);
        }
        self.llamar_criaturas(ni, vida, ahora)?;
        Ok(true)
    }

    fn llamar_criaturas(&mut self, ni: i16, vida: i64, ahora: i32) -> VbResult<()> {
        let (npc, cuantos, pos, frase) = {
            let n = &self.npcs[ni as usize];
            let mas = if vida <= VIDA_FINAL { 1 } else { 0 };
            (n.invoca.npc, n.invoca.cuantos + mas, n.pos, n.invoca.frase_llama.clone())
        };
        for _ in 0..cuantos {
            self.nace_invocada(ni, npc, pos)?;
        }
        let n = &mut self.npcs[ni as usize];
        n.can_attack = 0;
        n.invoca.llamadas += 1;
        n.invoca.sola_desde = None;
        n.invoca.libero = ahora;
        n.invoca.curo = ahora;
        self.npc_wave(ni, crate::sonidos::INVOCADOR);
        self.jefe_dice(ni, &frase);
        Ok(())
    }

    fn nace_invocada(&mut self, ni: i16, npc: i16, pos: WorldPos) -> VbResult<i16> {
        let nueva = self.spawn_npc(npc, pos, true, false)?;
        if nueva > 0 {
            self.npcs[nueva as usize].maestro_npc = ni;
            self.npcs[ni as usize].mascotas += 1;
        }
        Ok(nueva)
    }

    /// Las que se alejaron más de [`LEJOS`] vuelven al lado del jefe con la vida que tenían: si no,
    /// alcanza con llevárselas (o con que se pierdan) para que la pelea no termine nunca.
    fn traer_invocadas(&mut self, ni: i16) -> VbResult<()> {
        let pos = self.npcs[ni as usize].pos;
        let lejos: Vec<i16> = (1..=self.last_npc)
            .filter(|&k| {
                let n = &self.npcs[k as usize];
                n.flags.npc_active && n.maestro_npc == ni && (n.pos.x - pos.x).abs().max((n.pos.y - pos.y).abs()) > LEJOS
            })
            .collect();
        for k in lejos {
            let (npc, vida) = (self.npcs[k as usize].numero, self.npcs[k as usize].stats.min_hp);
            self.quitar_npc(k);
            let nueva = self.nace_invocada(ni, npc, pos)?;
            if nueva > 0 {
                self.npcs[nueva as usize].stats.min_hp = vida;
            }
        }
        Ok(())
    }

    /// Les saca la parálisis a las que la tengan. `true` si soltó a alguna.
    fn soltar_invocadas(&mut self, ni: i16, ahora: i32) -> bool {
        let mut alguna = false;
        for n in self.npcs.iter_mut().filter(|n| n.flags.npc_active && n.maestro_npc == ni) {
            if n.flags.paralizado == 1 || n.flags.inmovilizado == 1 {
                (n.flags.paralizado, n.flags.inmovilizado, n.contadores.paralisis) = (0, 0, 0);
                alguna = true;
            }
        }
        if alguna {
            let n = &mut self.npcs[ni as usize];
            n.can_attack = 0;
            n.invoca.libero = ahora;
            let frase = n.invoca.frase_libera.clone();
            self.jefe_dice(ni, &frase);
        }
        alguna
    }

    fn curar_jefe(&mut self, ni: i16, ahora: i32) {
        let n = &mut self.npcs[ni as usize];
        n.invoca.curo = ahora;
        if n.stats.min_hp >= n.stats.max_hp {
            return;
        }
        let suma = n.stats.max_hp as i64 * (n.invoca.cura * CURA_CADA) as i64 * n.mascotas as i64 / 1000;
        n.stats.min_hp = (n.stats.min_hp as i64 + suma).min(n.stats.max_hp as i64) as i32;
        let char_index = n.ch.char_index;
        self.send_data(
            SendTarget::ToNPCArea,
            ni,
            &ao_protocol::ServerPacket::CreateFX { char_index, fx: FX_CURA, fx_loops: 0 },
        );
    }

    /// Al sacar un jefe del mapa, por muerte o por un GM, se van las que había llamado.
    pub(crate) fn quitar_invocadas(&mut self, ni: i16) {
        if self.npcs[ni as usize].invoca.npc == 0 {
            return;
        }
        for k in 1..=self.last_npc {
            let n = &self.npcs[k as usize];
            if n.flags.npc_active && n.maestro_npc == ni {
                self.quitar_npc(k);
            }
        }
        self.npcs[ni as usize].invoca = Invocador::default();
    }
}

//! Invocaciones y resucitar en el battle (D-510): sólo en las batallas por equipos. Las criaturas
//! pelean para su dueño (el daño y las muertes son de él), no se les puede pegar a las de un
//! compañero y se van con la partida. Los familiares y las monturas siguen afuera.

use crate::send::font;
use crate::world::World;
use ao_data::consts::MAXMASCOTAS;
use ao_protocol::battle::Modo;

pub const MSG_SOLO_EQUIPOS: &str = "En el Battle eso sólo se puede en las batallas por equipos.";

impl World {
    /// ¿Está peleando una batalla por equipos (no en la cuenta ni en el final)?
    fn battle_en_equipos(&self, ui: i16) -> bool {
        self.battle_partida_de(ui)
            .and_then(|id| self.battle.as_ref()?.partida(id))
            .is_some_and(|p| p.modo == Modo::Equipos)
            && !self.battle_partida_quieta(ui)
    }

    /// Antes de una invocación. `false`: ya se le avisó que no.
    pub(crate) fn battle_puede_invocar(&mut self, ui: i16) -> bool {
        let puede = !self.en_battle() || self.battle_en_equipos(ui);
        if !puede {
            self.write_console_msg(1, ui, MSG_SOLO_EQUIPOS, font::INFO);
        }
        puede
    }

    /// Antes de resucitar a `tu`: a un compañero y en una batalla por equipos.
    pub(crate) fn battle_puede_resucitar(&mut self, ui: i16, tu: i16) -> bool {
        if !self.en_battle() {
            return true;
        }
        let m = if !self.battle_en_equipos(ui) {
            MSG_SOLO_EQUIPOS
        } else if !self.battle_companieros(ui, tu) {
            "Sólo podés resucitar a los de tu equipo."
        } else {
            return true;
        };
        self.write_console_msg(1, ui, m, font::INFO);
        false
    }

    fn battle_companieros(&self, a: i16, b: i16) -> bool {
        let clave = |i: i16| self.users[i as usize].name.to_uppercase();
        let p = self.battle_partida_de(a).filter(|id| self.battle_partida_de(b) == Some(*id));
        p.and_then(|id| self.battle.as_ref()?.partida(id)).is_some_and(|p| {
            let equipo = |n: String| p.miembro(&n).map(|m| m.equipo);
            equipo(clave(a)) == equipo(clave(b))
        })
    }

    /// ¿La criatura `ni` le puede hacer algo a `vic`? Las que no son de nadie, siempre.
    pub(crate) fn battle_criatura_puede(&mut self, ni: i16, vic: i16) -> bool {
        let amo = self.npcs[ni as usize].maestro_user;
        !self.en_battle() || amo <= 0 || (self.battle_partida_deja(amo, vic).is_ok() && !self.battle_protegido(vic))
    }

    /// `PuedeAtacarNPC` con la criatura de alguien: `None` = que decidan las reglas de siempre.
    pub(crate) fn battle_puede_atacar_criatura(&mut self, att: i16, ni: i16) -> Option<bool> {
        let amo = self.npcs[ni as usize].maestro_user;
        if !self.en_battle() || amo <= 0 {
            return None;
        }
        let r = if amo == att { Err("Es tu criatura.") } else { self.battle_partida_deja(att, amo) };
        match r {
            Ok(()) => self.battle_cortar_proteccion(att),
            Err(porque) => self.write_console_msg(1, att, porque, font::FIGHT),
        }
        Some(r.is_ok())
    }

    /// La criatura de `amo` le sacó `dano` a `vic`: es daño del dueño.
    pub(crate) fn battle_dano_de_criatura(&mut self, ni: i16, vic: i16, dano: i32) {
        let amo = self.npcs[ni as usize].maestro_user;
        if amo > 0 {
            self.battle_dano(amo, vic, dano);
        }
    }

    /// Las criaturas de `ui` desaparecen sin contar como muertas.
    pub(super) fn battle_sacar_criaturas(&mut self, ui: i16) {
        self.users[ui as usize].invocacion.pendiente = None;
        for i in 0..MAXMASCOTAS as usize {
            let m = self.users[ui as usize].mascotas_index[i];
            if m > 0 {
                self.quitar_npc(m);
            }
        }
        let u = &mut self.users[ui as usize];
        (u.nro_mascotas, u.mascotas_index, u.mascotas_type) = Default::default();
    }
}

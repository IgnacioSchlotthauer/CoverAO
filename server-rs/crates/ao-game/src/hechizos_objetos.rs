//! D-251 (`[compat] efecto_magico`): `EfectoMagico`, `CuantoAumento`, `QueSkill` y
//! `QueAtributo` de `obj.dat`, como CoverAO V0.9. Fuentes: `InvUsuario.bas` `EquiparInvItem`
//! (970-985) y `Desequipar` (745-758), `SistemaCombate.bas` `CalcularDaño` (429-432) y
//! `modHechizos.bas` (`DecirPalabrasMagicas` 317, daño de hechizos 557, 1487, 1713).
//!
//! En V0.9 los anillos "mágicos" son `otItemsMagicos = 21`; en este `obj.dat` llevan
//! `ObjType=18`, que es el anillo del VB6 (`anillo_eqp_*`), así que se aplican al anillo
//! equipado. Como en V0.9, la skill o el atributo se suman al equipar y se restan al quitar
//! (quedan guardados en el personaje mientras el anillo esté puesto, y el anillo sigue puesto al
//! volver a entrar). Diferencias: no baja de 0 ni pasa de 255, el atributo también se suma a la
//! copia que restauran las pociones (si no, al terminar una poción se perdía el bonus y al quitar
//! el anillo se restaba igual), y al repartir skills libres el tope de 100 cuenta el bonus del
//! anillo (si no, poner un punto en esa skill devolvía el bonus como puntos libres).

use crate::world::World;
use ao_data::consts::{NUMATRIBUTOS, NUMSKILLS};
use ao_data::objs::efecto_magico as em;
use ao_protocol::ServerPacket;
use vb6compat::VbResult;

impl World {
    /// `EfectoMagico` del anillo equipado (0 si no hay o la opción está apagada).
    fn efecto_anillo(&self, ui: i16) -> Option<&ao_data::objs::ObjData> {
        if !self.opts.efecto_magico {
            return None;
        }
        let oi = self.users[ui as usize].invent.anillo_eqp_obj_index;
        if oi <= 0 {
            return None;
        }
        self.obj(oi).ok()
    }

    /// Al equipar (`poner`) o quitar el anillo `oi`: suma o resta su `CuantoAumento` a la skill
    /// o al atributo (`EfectoMagico` 3 y 2).
    pub fn aplicar_efecto_magico(&mut self, ui: i16, oi: i16, poner: bool) -> VbResult<()> {
        if !self.opts.efecto_magico || oi <= 0 {
            return Ok(());
        }
        let (efecto, cant, qs, qa) = {
            let d = self.obj(oi)?;
            (d.efecto_magico, d.cuanto_aumento.clamp(0, 255) as u8, d.que_skill, d.que_atributo)
        };
        let mover = |v: u8| if poner { v.saturating_add(cant) } else { v.saturating_sub(cant) };
        match efecto {
            em::MODIFICA_ATRIBUTO if (1..=NUMATRIBUTOS).contains(&qa) => {
                let i = (qa - 1) as usize;
                let st = &mut self.users[ui as usize].stats;
                st.user_atributos[i] = mover(st.user_atributos[i]);
                if st.user_atributos_backup[i] > 0 {
                    st.user_atributos_backup[i] = mover(st.user_atributos_backup[i]);
                }
                let v = st.user_atributos[i];
                match i {
                    0 => self.write(ui, &ServerPacket::Fuerza { user_atributos: v }),
                    1 => self.write(ui, &ServerPacket::Agilidad { user_atributos: v }),
                    _ => {}
                }
            }
            em::MODIFICA_SKILL if (1..=NUMSKILLS).contains(&qs) => {
                let s = &mut self.users[ui as usize].stats.user_skills[(qs - 1) as usize];
                *s = mover(*s);
            }
            _ => {}
        }
        Ok(())
    }

    /// Lo que el anillo equipado suma a la skill `sk` (1..27): el tope de 100 al repartir
    /// skills libres se corre en esto.
    pub fn bonus_skill_anillo(&self, ui: i16, sk: u8) -> u8 {
        match self.efecto_anillo(ui) {
            Some(d) if d.efecto_magico == em::MODIFICA_SKILL && d.que_skill == sk => {
                d.cuanto_aumento.clamp(0, 255) as u8
            }
            _ => 0,
        }
    }

    /// `AumentaGolpe` (6): lo que el anillo suma al golpe contra un NPC.
    pub fn golpe_magico_vs_npc(&self, ui: i16, ni: i16) -> i32 {
        if ni <= 0 {
            return 0;
        }
        match self.efecto_anillo(ui) {
            Some(d) if d.efecto_magico == em::AUMENTA_GOLPE => d.cuanto_aumento as i32,
            _ => 0,
        }
    }

    /// `DañoMagico` (14) del arma equipada: lo que suma al daño de los hechizos.
    pub fn dano_magico_arma(&self, ui: i16) -> i32 {
        if !self.opts.efecto_magico {
            return 0;
        }
        let oi = self.users[ui as usize].invent.weapon_eqp_obj_index;
        match self.obj(oi) {
            Ok(d) if oi > 0 && d.efecto_magico == em::DANO_MAGICO => d.cuanto_aumento as i32,
            _ => 0,
        }
    }

    /// `Silencio` (16): con el anillo equipado no se dicen las palabras mágicas.
    pub fn anillo_de_silencio(&self, ui: i16) -> bool {
        matches!(self.efecto_anillo(ui), Some(d) if d.efecto_magico == em::SILENCIO)
    }
}

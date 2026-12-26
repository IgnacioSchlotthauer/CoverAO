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
use crate::consts::MAXSKILLPOINTS;
use ao_data::objs::efecto_magico as em;
use ao_protocol::ServerPacket;
use crate::send::font;
use vb6compat::VbResult;

/// D-505: los anillos de skill traían `QueSkill` con la numeración vieja de Argentum (2 = Magia,
/// 5 = Combate con armas…), así que subían otra: (objeto, skill que subía, cuánto).
const SKILL_VIEJA: [(i16, u8, u8); 9] = [
    (653, 2, 20),
    (734, 5, 20),
    (735, 8, 20),
    (737, 1, 30),
    (738, 19, 40),
    (739, 7, 30),
    (858, 5, 10),
    (974, 3, 20),
    (975, 20, 20),
];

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

    /// D-505: ¿el anillo puesto tiene el `EfectoMagico` `efecto` (con `efectos_anillos`)?
    pub fn anillo_con(&self, ui: i16, efecto: u8) -> bool {
        self.opts.efectos_anillos && self.efecto_anillo(ui).is_some_and(|d| d.efecto_magico == efecto)
    }

    /// Lo que suma el anillo `oi` a una skill o un atributo: (efecto, cuál, cuánto).
    fn bonus_del_anillo(&self, oi: i16) -> (u8, u8, u8) {
        match self.obj(oi) {
            Ok(d) if d.efecto_magico == em::MODIFICA_ATRIBUTO => (d.efecto_magico, d.que_atributo, d.cuanto_aumento.clamp(0, 255) as u8),
            Ok(d) if d.efecto_magico == em::MODIFICA_SKILL => (d.efecto_magico, d.que_skill, d.cuanto_aumento.clamp(0, 255) as u8),
            // D-509: vida y maná máximos.
            Ok(d) if self.opts.efectos_anillos && matches!(d.efecto_magico, em::VIDA_MAXIMA | em::MANA_MAXIMO) => {
                (d.efecto_magico, 0, d.cuanto_aumento.clamp(0, 255) as u8)
            }
            _ => (0, 0, 0),
        }
    }

    /// Al equipar (`poner`) o quitar el anillo `oi`: suma o resta su `CuantoAumento` a la skill
    /// o al atributo (`EfectoMagico` 3 y 2). Al quitarlo se resta lo que se sumó (D-505), aunque
    /// los datos del anillo hayan cambiado mientras estaba puesto.
    pub fn aplicar_efecto_magico(&mut self, ui: i16, oi: i16, poner: bool) -> VbResult<()> {
        if !self.opts.efecto_magico || oi <= 0 {
            return Ok(());
        }
        self.obj(oi)?;
        let guardado = std::mem::take(&mut self.users[ui as usize].invent.anillo_bonus);
        let bonus = if poner || guardado.0 == 0 { self.bonus_del_anillo(oi) } else { guardado };
        self.mover_bonus(ui, bonus, poner);
        if poner {
            self.users[ui as usize].invent.anillo_bonus = bonus;
        }
        if matches!(bonus.0, em::VIDA_MAXIMA | em::MANA_MAXIMO) {
            self.write_update_user_stats(ui)?;
        }
        Ok(())
    }

    fn mover_bonus(&mut self, ui: i16, (efecto, cual, cant): (u8, u8, u8), poner: bool) {
        let mover = |v: u8| if poner { v.saturating_add(cant) } else { v.saturating_sub(cant) };
        match efecto {
            em::MODIFICA_ATRIBUTO if (1..=NUMATRIBUTOS).contains(&cual) => {
                let i = (cual - 1) as usize;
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
            em::MODIFICA_SKILL if (1..=NUMSKILLS).contains(&cual) => {
                let s = &mut self.users[ui as usize].stats.user_skills[(cual - 1) as usize];
                *s = mover(*s);
            }
            // D-509: no llena la barra al ponerlo (si no, sacarlo y ponerlo curaría) y al quitarlo
            // se pierde lo que sobra.
            em::VIDA_MAXIMA => {
                let st = &mut self.users[ui as usize].stats;
                st.max_hp = if poner { st.max_hp.saturating_add(cant as i16) } else { (st.max_hp - cant as i16).max(1) };
                st.min_hp = st.min_hp.min(st.max_hp);
            }
            em::MANA_MAXIMO if self.users[ui as usize].stats.max_man > 0 => {
                let st = &mut self.users[ui as usize].stats;
                st.max_man = if poner { st.max_man.saturating_add(cant as i16) } else { (st.max_man - cant as i16).max(0) };
                st.min_man = st.min_man.min(st.max_man);
            }
            _ => {}
        }
    }

    /// D-509: vida máxima que está sumando el anillo puesto (0 si no es de esos).
    pub fn vida_del_anillo(&self, ui: i16) -> i16 {
        let (efecto, _, cant) = self.users[ui as usize].invent.anillo_bonus;
        if efecto == em::VIDA_MAXIMA { cant as i16 } else { 0 }
    }

    /// D-509: `CuantoAumento` del anillo puesto si su efecto es `efecto` (defensa, golpe o daño de
    /// hechizos); 0 si no.
    pub fn suma_del_anillo(&self, ui: i16, efecto: u8) -> i32 {
        if !self.opts.efectos_anillos {
            return 0;
        }
        match self.efecto_anillo(ui) {
            Some(d) if d.efecto_magico == efecto => (d.cuanto_aumento as i32).max(0),
            _ => 0,
        }
    }

    /// D-505: al entrar con un anillo puesto, su bono ya está sumado en lo guardado. Si los datos
    /// del anillo cambiaron desde entonces, se saca el viejo y se pone el de ahora. Un personaje
    /// guardado antes de que existiera `AnilloBonus` tiene sumada la skill de la numeración vieja.
    pub fn anillo_al_cargar(&mut self, ui: i16, guardado: Option<(u8, u8, u8)>) {
        let oi = self.users[ui as usize].invent.anillo_eqp_obj_index;
        if !self.opts.efecto_magico || oi <= 0 {
            return;
        }
        let ahora = self.bonus_del_anillo(oi);
        let antes = guardado.unwrap_or_else(|| {
            SKILL_VIEJA.iter().find(|v| v.0 == oi).map_or(ahora, |v| (em::MODIFICA_SKILL, v.1, v.2))
        });
        if antes != ahora {
            self.mover_bonus(ui, antes, false);
            self.mover_bonus(ui, ahora, true);
        }
        self.users[ui as usize].invent.anillo_bonus = ahora;
    }

    /// D-505: la skill con la que se pelea, se apuñala, se roba o se oculta: con el anillo cuenta
    /// hasta 100, así sirve mientras la skill crece y no desbalancea con todo al máximo (medido
    /// en 3 contra 3 a nivel 50: el Cazador con el +40 pasaba de ganar 69 % a 79 %).
    pub fn skill_efectiva(&self, ui: i16, sk: u8) -> u8 {
        let v = self.users[ui as usize].stats.user_skills[(sk - 1) as usize];
        if self.opts.efectos_anillos { v.min(MAXSKILLPOINTS) } else { v }
    }

    /// D-505: tope de una poción o un hechizo que sube el atributo `i` (0 = Fuerza): el doble del
    /// valor propio, sin contar lo que suma el anillo; nunca menos de lo que ya se tenía.
    pub fn tope_atributo(&self, ui: i16, i: usize, antes: u8) -> i32 {
        let u = &self.users[ui as usize];
        let orig = u.stats.user_atributos_backup[i] as i32;
        let (efecto, cual, cant) = u.invent.anillo_bonus;
        if self.opts.efectos_anillos && efecto == em::MODIFICA_ATRIBUTO && cual as usize == i + 1 {
            return (2 * (orig - cant as i32)).max(antes as i32);
        }
        2 * orig
    }

    /// D-505: un golpe que acertó, con el Orbe de la Ponzoña: 10 % de envenenar al rival
    /// (Imperium Clásico `UserEnvenena`, SistemaCombate.bas:2798: 5 %).
    pub fn anillo_envenena_usuario(&mut self, ui: i16, vic: i16) {
        if !self.anillo_con(ui, em::ENVENENA)
            || self.users[vic as usize].flags.envenenado != 0
            || self.rng.random_number(1, 100) > 10
        {
            return;
        }
        self.users[vic as usize].flags.envenenado = 1;
        let (an, vn) = (self.users[ui as usize].name.clone(), self.users[vic as usize].name.clone());
        self.write_console_msg(1, vic, &format!("¡{an} te envenenó!"), font::FIGHT);
        self.write_console_msg(1, ui, &format!("¡Tu orbe envenenó a {vn}!"), font::FIGHT);
    }

    /// D-505: ídem contra una criatura.
    pub fn anillo_envenena_npc(&mut self, ui: i16, ni: i16) {
        if !self.anillo_con(ui, em::ENVENENA)
            || self.npcs[ni as usize].flags.envenenado != 0
            || self.es_jefe(ni)
            || self.rng.random_number(1, 100) > 10
        {
            return;
        }
        let n = &mut self.npcs[ni as usize];
        n.flags.envenenado = 1;
        n.contadores.veneno_restante = crate::ai_npc::VENENO_NPC_TICS;
        self.write_console_msg(1, ui, "¡Tu orbe envenenó a la criatura!", font::FIGHT);
    }

    /// D-505: daño extra de un golpe con la Orbe Ígnea: 40 en 15 de cada 100 golpes.
    pub fn fuego_del_anillo(&mut self, ui: i16) -> i32 {
        if !self.anillo_con(ui, em::INCINERA) || self.rng.random_number(1, 100) > 15 {
            return 0;
        }
        self.write_console_msg(1, ui, "¡El fuego de tu orbe lo quema!", font::FIGHT);
        40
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

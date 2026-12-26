//! Creación del personaje de batalla (D-484): nace en el nivel máximo, con atributos fijos, la
//! vida promedio de su clase y raza, las skills de pelear al 100, sus hechizos y el kit de
//! tienda. Dos personajes de la misma clase, raza y género nacen iguales.

use crate::consts::{STAT_MAXHIT_OVER36, STAT_MAXHIT_UNDER36, STAT_MAXHP, STAT_MAXMAN, STAT_MAXSTA};
use crate::gamelogic::heading;
use crate::niveles::{aumentos_clase, promedio_vida};
use crate::user::UserObj;
use crate::world::World;
use ao_data::accounts::normalize_name;
use ao_data::battle::clave_clase;
use ao_data::consts::{attr, class, race, skill, MAXUSERHECHIZOS};
use vb6compat::ini::ProfileFile;
use vb6compat::num::cbyte;
use vb6compat::{VbError, VbResult};

/// D5: todos los atributos en 18 (lo máximo de la creación normal) más el modificador de raza.
pub const ATRIBUTO: u8 = 18;

/// Skills que nacen en 100: las de pelear, y Liderazgo, que hace falta para armar una party.
pub const SKILLS: [u8; 11] = [
    skill::ARMAS,
    skill::ARTES,
    skill::APUNALAR,
    skill::TACTICAS,
    skill::DEFENSA_ESCUDOS,
    skill::MAGIA,
    skill::RESISTENCIA,
    skill::PROYECTILES,
    skill::MEDITAR,
    skill::OCULTARSE,
    skill::LIDERAZGO,
];

/// Los números de un personaje de `nivel`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Numeros {
    pub hp: i16,
    pub mana: i16,
    pub energia: i16,
    pub golpe_min: i16,
    pub golpe_max: i16,
}

/// Lo que tendría un personaje que subió desde el nivel 1 con suerte promedio: la vida es
/// `15 + (nivel - 1) × promedio` (la misma cuenta de D-076) y el maná, la energía y el golpe,
/// que no dependen de la suerte, se suman nivel por nivel con las reglas de `CheckUserLevel`.
/// `nivel` es el de las fórmulas: del 51 al 60 no se gana nada.
pub fn numeros(clase: i32, nivel: u8, atributos: &[u8; 5], promedio: f64) -> VbResult<Numeros> {
    let int = atributos[attr::INTELIGENCIA as usize - 1];
    let agi = atributos[attr::AGILIDAD as usize - 1] as i32;
    let hp = (15.0 + (nivel as f64 - 1.0) * promedio).round().clamp(1.0, STAT_MAXHP as f64) as i16;
    // `ConnectNewUser`: energía 20 × azar(1, Agilidad / 6), con 1 contado como 2.
    let tiradas = (agi / 6).max(1);
    let media = (1..=tiradas).map(|t| t.max(2)).sum::<i32>() as f64 / tiradas as f64;
    let mut n = Numeros {
        hp,
        mana: match clase {
            c if c == class::MAGO as i32 => int as i16 * 3,
            c if [class::CLERIGO, class::DRUIDA, class::BARDO, class::ASESINO, class::NIGROMANTE]
                .iter()
                .any(|x| *x as i32 == c) =>
            {
                50
            }
            _ => 0,
        },
        energia: (20.0 * media).round() as i16,
        golpe_min: 1,
        golpe_max: 2,
    };
    for elv in 2..=nivel {
        let (golpe, mana, energia) = aumentos_clase(clase, elv, int)?;
        let tope = if elv < 36 { STAT_MAXHIT_UNDER36 } else { STAT_MAXHIT_OVER36 };
        n.mana = (n.mana + mana).min(STAT_MAXMAN);
        n.energia = (n.energia + energia).min(STAT_MAXSTA);
        n.golpe_min = (n.golpe_min + golpe).min(tope);
        n.golpe_max = (n.golpe_max + golpe).min(tope);
    }
    Ok(n)
}

impl World {
    /// Atributos de nacimiento de la raza.
    fn battle_atributos(&self, raza: u8) -> VbResult<[u8; 5]> {
        let m = self.data.balance.mod_raza(raza);
        let at = |x: f32| cbyte((ATRIBUTO as f32 + x) as f64);
        Ok([at(m.fuerza)?, at(m.agilidad)?, at(m.inteligencia)?, at(m.carisma)?, at(m.constitucion)?])
    }

    /// Nivel máximo con vida, maná, energía y golpe de su clase y raza, todo lleno. También al
    /// entrar: si cambia el balance, los personajes viejos quedan parejos con los nuevos.
    pub(crate) fn battle_poner_numeros(&mut self, ui: i16) -> VbResult<()> {
        let (clase, raza) = (self.users[ui as usize].clase, self.users[ui as usize].raza);
        let atributos = self.battle_atributos(cbyte(raza as f64)?)?;
        let mod_vida = *self
            .data
            .balance
            .mod_vida
            .get((clase - 1) as usize)
            .ok_or(VbError::SubscriptOutOfRange)?;
        let con = atributos[attr::CONSTITUCION as usize - 1] as i16;
        let promedio = promedio_vida(mod_vida, con, self.opts.constitucion_minima_vida)
            .max(self.opts.vida_minima_por_nivel as f64);
        let nivel = self.nivel_maximo();
        self.users[ui as usize].stats.elv = nivel;
        let n = numeros(clase, self.nivel_formulas(ui), &atributos, promedio)?;
        let s = &mut self.users[ui as usize].stats;
        s.exp = 0.0;
        s.elu = 0;
        s.skill_pts = 0;
        (s.max_hp, s.min_hp) = (n.hp, n.hp);
        (s.max_man, s.min_man) = (n.mana, n.mana);
        (s.max_sta, s.min_sta) = (n.energia, n.energia);
        (s.min_hit, s.max_hit) = (n.golpe_min, n.golpe_max);
        (s.max_agu, s.min_agu) = (100, 100);
        (s.max_ham, s.min_ham) = (100, 100);
        Ok(())
    }

    /// Deja en el libro exactamente los hechizos de la clase, sin cambiar el orden que eligió
    /// el jugador. Con `Battle.dat` nuevo, los personajes viejos reciben los que falten.
    pub(crate) fn battle_poner_hechizos(&mut self, ui: i16) {
        let Some(b) = &self.battle else { return };
        let lista = b.datos.hechizos(self.users[ui as usize].clase);
        let libro = &mut self.users[ui as usize].stats.user_hechizos;
        let mut nuevo: Vec<i16> = libro.iter().copied().filter(|h| lista.contains(h)).collect();
        nuevo.extend(lista.iter().filter(|h| !libro.contains(h)));
        nuevo.resize(MAXUSERHECHIZOS as usize, 0);
        libro.copy_from_slice(&nuevo);
    }

    /// `ConnectNewUser` del battle. El nombre ya pasó por las reglas de siempre y no existe acá.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn battle_crear(
        &mut self,
        ui: i16,
        name: &str,
        account: &str,
        raza: u8,
        genero: u8,
        clase: u8,
        cabeza: i16,
    ) -> VbResult<()> {
        let Some(b) = &self.battle else { return Ok(()) };
        let (datos, max) = (b.datos.clone(), b.opciones.max_personajes);
        let cuenta = normalize_name(account);
        let num: u32 =
            ProfileFile::load(&self.paths.account(&cuenta)).get("PJS", "NumPjs").trim().parse().unwrap_or(0);
        let rechazo = if clave_clase(clase as i32).is_none() {
            Some("Esa clase es de trabajo: en el Battle sólo hay clases de pelea.".to_string())
        } else if !(race::HUMANO..=race::ORCO).contains(&raza) || !(1..=2).contains(&genero) {
            Some("Elegí la raza y el género del personaje.".to_string())
        } else if num >= max as u32 {
            Some(format!("Ya tenés {max} personajes de batalla, el máximo por cuenta. Borrá uno para crear otro."))
        } else {
            self.battle_nombre_rechazado(name, account).map(str::to_string)
        };
        if let Some(m) = rechazo {
            self.write_error_msg(ui, &m);
            return Ok(());
        }
        let atributos = self.battle_atributos(raza)?;
        {
            let u = &mut self.users[ui as usize];
            u.flags.muerto = 0;
            u.flags.escondido = 0;
            u.name = name.to_string();
            u.clase = clase as i32;
            u.raza = raza as i32;
            u.genero = genero as i32;
            u.email = Some(String::new());
            u.hogar = 1;
            u.stats.user_atributos = atributos;
            u.stats.user_skills = Default::default();
            for s in SKILLS {
                u.stats.user_skills[s as usize - 1] = 100;
            }
            u.stats.user_hechizos = [0; MAXUSERHECHIZOS as usize];
            u.stats.gld = 0;
            u.stats.banco = 0;
            u.ch.heading = heading::SOUTH;
        }
        self.dar_cuerpo_y_cabeza(ui)?;
        self.battle_poner_numeros(ui)?;
        self.battle_poner_hechizos(ui);
        let kit = datos.kit(clase as i32, raza as i32).to_vec();
        {
            let u = &mut self.users[ui as usize];
            u.orig_char = u.ch;
            if cabeza > 0 {
                u.orig_char.head = cabeza;
            }
            u.ch.weapon_anim = crate::tcp::NINGUN_ARMA;
            u.ch.shield_anim = crate::tcp::NINGUN_ESCUDO;
            u.ch.casco_anim = crate::tcp::NINGUN_CASCO;
            u.invent = Default::default();
            for (i, o) in kit.iter().enumerate() {
                u.invent.object[i] = UserObj { obj_index: *o, amount: 1, ..Default::default() };
            }
            u.invent.nro_items = kit.len() as i16;
        }
        self.reset_facciones(ui);
        let f = &mut self.users[ui as usize].faccion;
        (f.ciudadano, f.republicano, f.renegado) = (0, 0, 0);
        self.battle_clan_borrado(name);
        // Se lo pone solo al terminar de entrar, con las mismas reglas que si hiciera clic.
        if let Some(b) = &mut self.battle {
            // Uno borrado con el mismo nombre no deja nada.
            b.jugadores.remove(&name.to_uppercase());
            let j = b.jugador(name);
            j.por_equipar = kit;
            j.cargado = true;
        }
        self.save_user(ui, &name.to_uppercase(), account, name);
        self.connect_user(ui, name, account)
    }
}

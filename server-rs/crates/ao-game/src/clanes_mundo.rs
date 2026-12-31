//! D-530 (P-139, P-142, P-143): los clanes del Mundo con roles, permisos, oro, bóveda, registro, mejoras y
//! una sede propia (`[compat] clanes_con_roles`). Diseño: `docs-migracion/PLAN-CLANES.md`; números en
//! `Dat/Clanes.dat`.
//!
//! Los clanes siguen siendo los de `modGuilds` (`guilds.rs`, `clan.rs`): los miembros, el líder, las
//! solicitudes y las relaciones están en los mismos archivos. Esto agrega `guilds/bienes-N.json`, con lo
//! que el VB6 no tenía. El rol Líder es siempre el `Leader` de `guildsinfo.inf`.
//!
//! Se maneja con `CLAN ...` ([`World::comando_clan`]) desde la ventana del cliente nuevo. El oro, la
//! bóveda, las mejoras y la sede piden estar al lado de un Maestre de Clanes ([`NPC_MAESTRE_CLANES`]).
//!
//! **Sin duplicar**: al guardar algo primero se graba el personaje (sin eso) y después el clan; al sacar,
//! al revés. Si el servidor se corta en el medio se pierde el movimiento, nunca se duplica.
//!
//! **Sede**: un mapa aparte por clan, copia del de `[SEDE] Mapa`, que se arma la primera vez que entra
//! alguien. Al cliente se le dice que está en el mapa original ([`World::mapa_para_cliente`]). El personaje
//! se guarda en el lugar desde donde entró.

use crate::clan::Clan;
use crate::guilds::{alineacion, Servicio};
use crate::inv::{distancia, Obj};
use crate::world::World;
use ao_data::consts::obj_type::{OT_FLECHAS, OT_POCIONES, OT_POTS_INVI, OT_REMUEVE};
use ao_data::maps::WorldPos;
use ao_protocol::battle::miles;
use ao_protocol::clan::{
    mejora, movimiento, puede, rol, EnBoveda, Escalon, Miembro, OtroClan, Permiso, Renglon, Requisito, Ventana,
    PERMISOS_INICIALES, SIN_TOPE,
};
use ao_protocol::{ClientPacket, PaqueteExtra, ServerPacket};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};
use vb6compat::strings::ucase;
use vb6compat::VbResult;

/// `NpcType` del Maestre de Clanes (libre en los datos de CoverAO).
pub const NPC_MAESTRE_CLANES: i32 = 17;
/// A cuántas casillas atiende.
const DISTANCIA: i32 = 5;
const DIA_S: i64 = 86_400;
/// Movimientos que se ven en la ventana.
const REGISTRO: usize = 200;
/// Oro que entra en la caja de un clan.
const ORO_MAXIMO: i32 = 2_000_000_000;
/// Cuántas unidades entran en un lugar de la bóveda.
const PILA: i32 = 10_000;
/// Los objetos que valen menos que esto cuentan de a cien para el tope diario (pociones, flechas).
const BARATO: i32 = 1000;
const OFICIALES: usize = 4;
/// Mapas de sede que pueden existir a la vez.
const MAX_SEDES: usize = 200;

/// Lo que se guarda de cada miembro.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ficha {
    /// Como lo escribió el jugador.
    pub nombre: String,
    pub rol: u8,
    /// Segundos desde 1970: cuándo entró, desde cuándo puede sacar cosas y la última vez que jugó.
    pub entro: i64,
    pub saca_desde: i64,
    pub visto: i64,
    pub clase: u8,
    pub nivel: u8,
    /// D-665: entró antes de poder enlistarse y todavía no está en un ejército.
    pub por_enlistarse: bool,
    /// El día de lo que sacó, y cuánto.
    pub dia: i64,
    pub objetos: i32,
    pub oro: i32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Anotacion {
    pub cuando: i64,
    pub que: u8,
    pub quien: String,
    pub detalle: String,
    pub cantidad: i32,
}

/// Lo que un clan tiene además de lo del VB6.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bienes {
    /// Por nombre en mayúsculas.
    pub fichas: BTreeMap<String, Ficha>,
    pub oro: i32,
    /// Por lugar: objeto y cantidad (0: vacío).
    pub boveda: Vec<(i16, i32)>,
    /// Mejoras compradas de bóveda y de cupo.
    pub nivel: [u8; 2],
    /// `(puede, objetos, oro)` de Recluta a Líder.
    pub permisos: [(u8, i32, i32); 5],
    pub registro: VecDeque<Anotacion>,
    pub disuelto: bool,
    /// El archivo no se pudo leer: no se toca nada para no pisarlo.
    #[serde(skip)]
    pub roto: bool,
}

impl Default for Bienes {
    fn default() -> Self {
        Self {
            fichas: BTreeMap::new(),
            oro: 0,
            boveda: Vec::new(),
            nivel: [0; 2],
            permisos: PERMISOS_INICIALES.map(|p| (p.puede, p.objetos, p.oro)),
            registro: VecDeque::new(),
            disuelto: false,
            roto: false,
        }
    }
}

impl Bienes {
    pub fn permiso(&self, r: u8) -> Permiso {
        if !(rol::RECLUTA..=rol::LIDER).contains(&r) {
            return Permiso::default();
        }
        if r == rol::LIDER {
            return PERMISOS_INICIALES[4];
        }
        let (puede, objetos, oro) = self.permisos[r as usize - 1];
        Permiso { puede, objetos, oro }
    }

    fn rol(&self, nombre: &str) -> u8 {
        self.fichas.get(&ucase(nombre)).map_or(rol::NINGUNO, |f| f.rol)
    }

    fn cuantos(&self, r: u8) -> usize {
        self.fichas.values().filter(|f| f.rol == r).count()
    }

    fn vacia(&self) -> bool {
        self.oro == 0 && self.boveda.iter().all(|c| c.0 == 0)
    }

    /// El que manda si se va `quien`: el de más rol y, entre iguales, el más antiguo, de los que `sirve`.
    fn sucesor(&self, quien: &str, sirve: impl Fn(&Ficha) -> bool) -> Option<String> {
        self.fichas
            .iter()
            .filter(|(n, f)| **n != ucase(quien) && sirve(f))
            .max_by_key(|(_, f)| (f.rol, std::cmp::Reverse(f.entro)))
            .map(|(n, _)| n.clone())
    }

    /// Junta `cant` de `obj` en una pila o en el primer lugar libre. Devuelve si entró.
    fn meter(&mut self, obj: i16, cant: i32, lugares: usize) -> bool {
        if self.boveda.len() < lugares {
            self.boveda.resize(lugares, (0, 0));
        }
        let entra = &mut self.boveda[..lugares];
        let l = entra.iter().position(|c| c.0 == obj && c.1 + cant <= PILA).or_else(|| entra.iter().position(|c| c.0 == 0));
        let Some(l) = l else { return false };
        entra[l] = (obj, entra[l].1 + cant);
        true
    }
}

/// Lo que el servidor recuerda de los clanes mientras anda.
#[derive(Debug, Clone, Default)]
pub struct ClanesMundo {
    /// Por `GuildIndex`, a medida que se usan.
    bienes: BTreeMap<i16, Bienes>,
    /// Quién tiene la ventana abierta (y su nombre, por si el lugar pasó a otro).
    mirando: Vec<(i16, String)>,
    /// El mapa de la sede de cada clan.
    sedes: BTreeMap<i16, i16>,
    /// Desfase del reloj, para las pruebas.
    pub desfase_s: i64,
}

impl ClanesMundo {
    pub fn dejar_de_mirar(&mut self, ui: i16) {
        self.mirando.retain(|m| m.0 != ui);
    }
}

/// Cuánto cuenta sacar `cant` de algo que vale `valor` para el tope por día.
pub fn cuenta_como(valor: i32, cant: i32) -> i32 {
    if valor < BARATO { (cant + 99) / 100 } else { cant }
}

impl World {
    fn clan_ahora(&self) -> i64 {
        let real = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
        real + self.sociales.clanes.desfase_s
    }

    /// El día en la hora del servidor.
    fn clan_dia(&self) -> i64 {
        (self.clan_ahora() + self.opts.utc_offset_secs).div_euclid(DIA_S)
    }

    fn bienes_ruta(&self, gi: i16) -> std::path::PathBuf {
        self.paths.save(&format!("guilds/bienes-{gi}.json"))
    }

    /// Los bienes de `gi`, con una ficha por cada miembro.
    pub fn bienes(&mut self, gi: i16) -> VbResult<&mut Bienes> {
        let ahora = self.clan_ahora();
        if !self.sociales.clanes.bienes.contains_key(&gi) {
            self.clan(gi)?;
            let p = self.bienes_ruta(gi);
            let leido = match std::fs::read(&p) {
                Ok(b) => serde_json::from_slice::<Bienes>(&b).map_err(|e| e.to_string()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Bienes::default()),
                Err(e) => Err(e.to_string()),
            };
            let b = leido.unwrap_or_else(|e| {
                self.log_error(&format!("No se pudo leer {}: {e}. No se tocan los bienes de ese clan.", p.display()));
                Bienes { roto: true, ..Default::default() }
            });
            self.sociales.clanes.bienes.insert(gi, b);
        }
        let c = self.clan(gi)?;
        let (lista, lider) = (c.get_member_list().unwrap_or_default(), ucase(c.get_leader().trim()));
        let b = self.sociales.clanes.bienes.get_mut(&gi).expect("recién cargado");
        b.fichas.retain(|n, _| lista.contains(n));
        for n in &lista {
            // Los que ya estaban antes de los roles entran como Miembros, sin espera.
            let f = b.fichas.entry(n.clone()).or_insert_with(|| Ficha {
                nombre: n.clone(),
                rol: rol::MIEMBRO,
                entro: ahora,
                visto: ahora,
                ..Default::default()
            });
            if *n == lider {
                f.rol = rol::LIDER;
            } else if f.rol == rol::LIDER {
                f.rol = rol::MIEMBRO;
            }
        }
        Ok(b)
    }

    fn guardar_bienes(&self, gi: i16) {
        let Some(b) = self.sociales.clanes.bienes.get(&gi).filter(|b| !b.roto) else { return };
        let p = self.bienes_ruta(gi);
        let guardar = || -> std::io::Result<()> {
            if let Some(d) = p.parent() {
                std::fs::create_dir_all(d)?;
            }
            let tmp = p.with_extension("tmp");
            std::fs::write(&tmp, serde_json::to_vec(b)?)?;
            std::fs::rename(&tmp, &p)
        };
        if let Err(e) = guardar() {
            self.log_error(&format!("No se pudo guardar {}: {e}", p.display()));
        }
    }

    /// D-550: un personaje cambió de nombre estando desconectado.
    pub(crate) fn clan_renombrar(&mut self, viejo: &str, nuevo: &str) {
        for gi in 1..=self.cantidad_de_clanes() {
            // La ficha antes que la lista: `bienes` saca a los que no están en ella.
            let con_ficha = self.opts.clanes_con_roles && self.bienes(gi).is_ok_and(|b| b.fichas.contains_key(&ucase(viejo)));
            let Ok(c) = self.clan(gi) else { continue };
            c.renombrar(viejo, nuevo);
            if !con_ficha {
                continue;
            }
            if let Some(b) = self.sociales.clanes.bienes.get_mut(&gi) {
                if let Some(mut f) = b.fichas.remove(&ucase(viejo)) {
                    f.nombre = nuevo.to_string();
                    b.fichas.insert(ucase(nuevo), f);
                }
                for a in b.registro.iter_mut().filter(|a| a.quien.eq_ignore_ascii_case(viejo)) {
                    a.quien = nuevo.to_string();
                }
            }
            self.guardar_bienes(gi);
        }
    }

    /// Anota un movimiento en el registro del clan y en `clanes.log`.
    fn clan_anotar(&mut self, gi: i16, que: u8, quien: &str, detalle: &str, cantidad: i32) -> VbResult<()> {
        let cuando = self.clan_ahora();
        let b = self.bienes(gi)?;
        b.registro.push_front(Anotacion { cuando, que, quien: quien.into(), detalle: detalle.into(), cantidad });
        b.registro.truncate(REGISTRO);
        let clan = self.guild_name(gi);
        self.log_clanes(&format!("[{clan}] {quien}: movimiento {que} {detalle} x{cantidad}"));
        Ok(())
    }

    /// Existe para los demás: no se disolvió y su líder es un personaje que existe (los clanes que venían
    /// con los datos originales no tienen a nadie).
    pub fn clan_activo(&mut self, gi: i16) -> bool {
        let Ok(lider) = self.clan(gi).map(|c| c.get_leader()) else { return false };
        !lider.trim().is_empty() && self.paths.charfile(lider.trim()).exists() && self.bienes(gi).is_ok_and(|b| !b.disuelto)
    }

    pub fn clan_cupo(&mut self, gi: i16) -> VbResult<u8> {
        let n = self.bienes(gi)?.nivel[mejora::CUPO as usize];
        Ok(escalon(&self.data.reglas_clan.cupo, n))
    }

    fn clan_lugares(&mut self, gi: i16) -> VbResult<u8> {
        let n = self.bienes(gi)?.nivel[mejora::BOVEDA as usize];
        Ok(escalon(&self.data.reglas_clan.boveda, n))
    }

    // ---------------------------------------------------------------- permisos

    /// El rol de `ui` en su clan.
    pub fn clan_rol(&mut self, ui: i16) -> VbResult<u8> {
        let gi = self.users[ui as usize].guild_index;
        if gi <= 0 || gi > self.cantidad_de_clanes() {
            return Ok(rol::NINGUNO);
        }
        let nombre = self.users[ui as usize].name.clone();
        Ok(self.bienes(gi)?.rol(&nombre))
    }

    /// Con los roles, si `ui` puede `que` ([`puede`]) en su clan.
    pub fn clan_permite(&mut self, ui: i16, que: u8) -> VbResult<bool> {
        let r = self.clan_rol(ui)?;
        let gi = self.users[ui as usize].guild_index;
        Ok(r != rol::NINGUNO && self.bienes(gi)?.permiso(r).puede & que != 0)
    }

    /// Antes de que `nombre` deje el clan `gi`: si lo saca `quien` (-1: el juego), mira que pueda; si es el
    /// líder y lo saca el juego, le pasa el mando al que sigue. Devuelve si se va.
    pub fn clan_antes_de_salir(&mut self, gi: i16, nombre: &str, quien: i16) -> VbResult<bool> {
        if quien != -1 {
            return self.clan_puede_sacar(quien, nombre, gi);
        }
        if self.bienes(gi)?.disuelto || self.bienes(gi)?.rol(nombre) != rol::LIDER || self.clan_pasar_mando(gi, nombre)? {
            return Ok(true);
        }
        // Está solo: se queda y el clan toma la alineación que le va.
        let ui = self.name_index(nombre);
        if ui > 0 {
            let al = match self.alineacion_de_su_ejercito(ui) {
                Some(a) if a != alineacion::MILICIA || self.opts.clanes_de_faccion => a,
                _ => alineacion::NEUTRO,
            };
            if self.clan(gi)?.alineacion != al {
                self.clan_mut(gi)?.cambiar_alineacion(al);
                if self.clan_sin_ejercito(gi)? {
                    self.info(ui, "Tu clan quedó sin ejército: no puede sumar gente hasta que entres en uno y lo pases.");
                } else {
                    self.info(ui, &format!("Tu clan pasó a tener alineación {}.", crate::guilds::alineacion_to_string(al)));
                }
            }
        }
        Ok(false)
    }

    /// `m_ValidarPermanencia` con los roles: sale el que no va con la alineación.
    pub fn clan_validar_permanencia(&mut self, ui: i16) -> VbResult<(bool, bool, bool)> {
        let gi = self.users[ui as usize].guild_index;
        if gi <= 0 || gi > self.cantidad_de_clanes() {
            return Ok((true, false, false));
        }
        let nombre = self.users[ui as usize].name.clone();
        let otro_lider = self.clan_ver_ejercito(gi, &nombre)?;
        if self.clan_permite_quedarse(ui, gi)? {
            return Ok((true, false, otro_lider));
        }
        let lider = self.bienes(gi)?.rol(&nombre) == rol::LIDER;
        let sale = self.m_echar_miembro_de_clan(-1, &nombre)? > 0;
        Ok((!sale, false, lider && sale))
    }

    /// Con los roles, si `quien` puede sacar a `nombre` del clan `gi`.
    fn clan_puede_sacar(&mut self, quien: i16, nombre: &str, gi: i16) -> VbResult<bool> {
        let yo = self.users[quien as usize].name.clone();
        let suyo = self.users[quien as usize].guild_index == gi;
        let es_gm = self.es_gm(quien);
        let b = self.bienes(gi)?;
        let (mio, otro) = (b.rol(&yo), b.rol(nombre));
        // El líder no se va sin dejar a otro (o disuelve).
        if otro == rol::LIDER {
            return Ok(false);
        }
        if ucase(&yo) == ucase(nombre) {
            return Ok(true);
        }
        Ok((es_gm && !suyo) || (mio > otro && b.permiso(mio).puede & puede::ECHAR != 0))
    }

    /// Lo dice y devuelve `false` si `ui` no está con un Maestre de Clanes que lo atienda.
    fn clan_con_maestre(&mut self, ui: i16) -> bool {
        if self.users[ui as usize].flags.muerto == 1 {
            self.info(ui, "¡¡Estás muerto!!");
            return false;
        }
        match self.maestre_cerca(ui) {
            Some(ni) => !self.npc_rechaza_enemigo(ui, ni),
            None => {
                self.info(ui, "Para eso tenés que estar al lado del puesto de Clanes: hay uno con el banquero de cada ciudad.");
                false
            }
        }
    }

    fn maestre_cerca(&self, ui: i16) -> Option<i16> {
        let p = self.users[ui as usize].pos;
        (1..=self.last_npc).find(|&i| {
            let n = &self.npcs[i as usize];
            n.flags.npc_active && n.npc_type == NPC_MAESTRE_CLANES && distancia(n.pos, p) <= DISTANCIA
        })
    }

    /// Clic en el Maestre de Clanes.
    pub fn clan_hablar_maestre(&mut self, ui: i16, ni: i16) -> VbResult<()> {
        if self.users[ui as usize].flags.muerto == 1 {
            self.info(ui, "¡¡Estás muerto!!");
        } else if distancia(self.npcs[ni as usize].pos, self.users[ui as usize].pos) > DISTANCIA {
            self.info(ui, "Estás demasiado lejos del puesto de Clanes.");
        } else if !self.npc_rechaza_enemigo(ui, ni) {
            self.clan_abrir(ui)?;
        }
        Ok(())
    }

    // ---------------------------------------------------------------- la ventana

    /// ¿El cliente de `ui` entiende la ventana de clanes?
    pub fn clan_entiende(&self, ui: i16) -> bool {
        let u = &self.users[ui as usize];
        self.opts.clanes_con_roles && u.cliente_nuevo && u.cliente_nuevo_version >= ao_protocol::extra::VERSION_CLAN_MUNDO
    }

    fn clan_mandar(&mut self, ui: i16, p: PaqueteExtra) {
        if self.clan_entiende(ui) {
            self.write_raw(ui, &p.bytes());
        }
    }

    pub fn clan_abrir(&mut self, ui: i16) -> VbResult<()> {
        if !self.clan_entiende(ui) {
            self.info(ui, "Los clanes se manejan con el cliente nuevo.");
            return Ok(());
        }
        let n = self.users[ui as usize].name.clone();
        self.sociales.clanes.mirando.retain(|m| m.0 != ui);
        self.sociales.clanes.mirando.push((ui, n));
        let v = self.clan_ventana(ui, true)?;
        self.clan_mandar(ui, PaqueteExtra::ClanMundo(Box::new(v)));
        self.enviar_oro_banco(ui);
        Ok(())
    }

    /// La ventana como la ve `ui`.
    pub fn clan_ventana(&mut self, ui: i16, abrir: bool) -> VbResult<Ventana> {
        let gi = self.users[ui as usize].guild_index;
        let con_clan = gi > 0 && gi <= self.cantidad_de_clanes();
        let mut v = Ventana { abrir, cerca: self.maestre_cerca(ui).is_some(), sede: self.hay_sedes(), ..Default::default() };
        v.en_sede = self.sede_de(self.users[ui as usize].pos.map).is_some();
        let activos: Vec<i16> = (1..=self.cantidad_de_clanes()).filter(|&i| self.clan_activo(i)).collect();
        for i in activos {
            let cupo = self.clan_cupo(i)?;
            let relacion = if con_clan && i != gi {
                match self.clan(gi)?.get_relacion(i).unwrap_or(0) {
                    crate::guilds::relacion::GUERRA => 1,
                    crate::guilds::relacion::ALIADOS => 2,
                    _ => 0,
                }
            } else {
                0
            };
            let c = self.clan(i)?;
            v.clanes.push(OtroClan {
                nombre: c.guild_name.clone(),
                alineacion: self.clan_alineacion(i)?,
                miembros: c.cantidad_de_miembros().unwrap_or(0).clamp(0, 255) as u8,
                cupo,
                relacion,
            });
        }
        if !con_clan {
            v.requisitos = self.clan_requisitos(ui);
            return Ok(v);
        }
        let (ahora, dia, yo) = (self.clan_ahora(), self.clan_dia(), ucase(&self.users[ui as usize].name));
        v.nombre = self.guild_name(gi);
        v.alineacion = self.clan_alineacion(gi)?;
        v.cupo = self.clan_cupo(gi)?;
        v.lugares = self.clan_lugares(gi)?;
        let reglas = self.data.reglas_clan.clone();
        let jugando: Vec<(String, u8, u8)> = self
            .guild_online_members(gi)
            .into_iter()
            .map(|i| &self.users[i as usize])
            .map(|u| (ucase(&u.name), u.clase as u8, u.stats.elv))
            .collect();
        let b = self.bienes(gi)?;
        v.oro = b.oro;
        v.rol = b.rol(&yo);
        for r in rol::RECLUTA..=rol::LIDER {
            v.permisos[r as usize - 1] = b.permiso(r);
        }
        if let Some(f) = b.fichas.get(&yo) {
            v.espera = ((f.saca_desde - ahora + DIA_S - 1) / DIA_S).clamp(0, 255) as u8;
            if f.dia == dia {
                (v.objetos_hoy, v.oro_hoy) = (f.objetos, f.oro);
            }
        }
        for (n, f) in &b.fichas {
            let esta = jugando.iter().find(|j| j.0 == *n);
            v.miembros.push(Miembro {
                nombre: f.nombre.clone(),
                rol: f.rol,
                clase: esta.map_or(f.clase, |j| j.1),
                nivel: esta.map_or(f.nivel, |j| j.2),
                conectado: esta.is_some(),
                dias: ((ahora - f.visto) / DIA_S).clamp(0, 9999) as i16,
            });
        }
        v.miembros.sort_by(|a, b| b.rol.cmp(&a.rol).then_with(|| a.nombre.cmp(&b.nombre)));
        for (que, tabla) in [(mejora::BOVEDA, &reglas.boveda), (mejora::CUPO, &reglas.cupo)] {
            for &(valor, oro) in tabla.iter().skip(b.nivel[que as usize] as usize + 1) {
                v.mejoras.push(Escalon { que, valor, oro });
            }
        }
        let ve_pedidos = v.mio().puede & puede::SOLICITUDES != 0;
        let c = self.clan(gi)?;
        v.noticias = c.get_guild_news();
        if ve_pedidos {
            v.solicitudes = c.get_aspirantes()?.into_iter().filter(|n| !n.is_empty()).collect();
        }
        Ok(v)
    }

    /// La alineación como la nombra la ventana.
    fn clan_alineacion(&self, gi: i16) -> VbResult<String> {
        Ok(if self.clan_sin_ejercito(gi)? { ao_protocol::clan::SIN_EJERCITO.into() } else { self.guild_alignment(gi) })
    }

    /// D-612: el líder pasa un clan de los de antes a su ejército. Tienen que estar todos en el mismo: nadie
    /// queda afuera sin que lo decida el líder.
    fn clan_pasar_a_ejercito(&mut self, ui: i16, gi: i16) -> VbResult<()> {
        if self.clan_rol(ui)? != rol::LIDER {
            self.info(ui, "Sólo el líder puede pasar el clan a un ejército.");
            return Ok(());
        }
        if !self.clan_sin_ejercito(gi)? {
            self.info(ui, &format!("Tu clan ya es de un ejército: {}.", self.guild_alignment(gi)));
            return Ok(());
        }
        let Some(al) = self.alineacion_de_su_ejercito(ui) else {
            self.info(ui, "Primero tenés que estar vos en un ejército: la Armada Real, la Milicia o el Caos.");
            return Ok(());
        };
        let nombre = crate::guilds::alineacion_to_string(al);
        let miembros: Vec<String> = self.bienes(gi)?.fichas.values().map(|f| f.nombre.clone()).collect();
        let antes = self.clan(gi)?.alineacion;
        // Con la alineación nueva puesta, los que no podrían entrar.
        self.clan_mut(gi)?.alineacion = al;
        let mut faltan = Vec::new();
        for m in &miembros {
            let mi = self.name_index(m);
            let va = if mi > 0 { self.m_estado_permite_entrar(mi, gi) } else { self.m_estado_permite_entrar_char(m, gi) };
            if !va.unwrap_or(false) {
                faltan.push(m.clone());
            }
        }
        self.clan_mut(gi)?.alineacion = antes;
        if !faltan.is_empty() {
            let mas = if faltan.len() > 8 { format!(" y {} más", faltan.len() - 8) } else { String::new() };
            faltan.truncate(8);
            self.info(
                ui,
                &format!(
                    "Todos tienen que estar en tu ejército ({nombre}) o, antes del nivel {}, ser de tu bando. Faltan: {}{mas}. Que se enlisten, o sacalos del clan.",
                    self.nivel_de_ejercito(al),
                    faltan.join(", ")
                ),
            );
            return Ok(());
        }
        self.clan_mut(gi)?.cambiar_alineacion(al);
        for m in &miembros {
            self.clan_anotar_ejercito(gi, m)?;
        }
        self.clan_avisar(gi, format!("¡El clan ahora es de un ejército: {nombre}!"));
        self.log_clanes(&format!("{} pasó a ser de {nombre}", self.guild_name(gi)));
        self.clan_cambio(gi)
    }

    /// Lo que hace falta para fundar un clan, y si `ui` lo cumple.
    fn clan_requisitos(&self, ui: i16) -> Vec<Requisito> {
        let Some(r) = &self.data.fundar_clan else { return Vec::new() };
        let st = &self.users[ui as usize].stats;
        let skill = st.user_skills[(ao_data::consts::skill::LIDERAZGO - 1) as usize] as i32;
        // D-646: a nivel 25 el tope de una habilidad es 63.
        let desde = ao_protocol::skills::nivel_para(r.liderazgo as i32);
        let cuando = if self.opts.skills_tope_nivel && st.elv < desde { format!("; se llega en el nivel {desde}") } else { String::new() };
        let mut v = vec![
            Requisito { texto: format!("Ser nivel {}", r.nivel), grh: 0, cumple: st.elv >= r.nivel },
            Requisito { texto: format!("{} skills en Liderazgo (tenés {skill}{cuando})", r.liderazgo), grh: 0, cumple: skill >= r.liderazgo as i32 },
            Requisito { texto: format!("{} de oro encima", miles(r.oro)), grh: 0, cumple: st.gld >= r.oro },
        ];
        if self.opts.clanes_de_faccion {
            let texto = match self.alineacion_de_su_ejercito(ui) {
                Some(a) => format!("Estar en un ejército: {}", crate::guilds::alineacion_to_string(a)),
                None => "Estar en la Armada, la Milicia o el Caos".into(),
            };
            v.insert(0, Requisito { texto, grh: 0, cumple: self.alineacion_de_su_ejercito(ui).is_some() });
        }
        for &(obj, cant) in &r.objetos {
            let (nombre, grh) = self.obj(obj).map_or_else(|_| (format!("objeto {obj}"), 0), |o| (o.name.clone(), o.grh_index as i32));
            v.push(Requisito { texto: format!("{cant} {nombre}"), grh, cumple: self.tiene_objetos(obj, cant, ui) });
        }
        v
    }

    fn clan_boveda_de(&mut self, gi: i16) -> VbResult<Vec<EnBoveda>> {
        let cosas = self.bienes(gi)?.boveda.clone();
        Ok(cosas
            .into_iter()
            .enumerate()
            .filter(|(_, c)| c.0 > 0)
            .map(|(i, (obj, cantidad))| {
                let (nombre, grh) = self.obj(obj).map_or_else(|_| (format!("objeto {obj}"), 0), |o| (o.name.clone(), o.grh_index as i32));
                EnBoveda { lugar: i as u8 + 1, obj, cantidad, grh, nombre }
            })
            .collect())
    }

    /// Manda la bóveda, si la puede ver.
    fn clan_mandar_boveda(&mut self, ui: i16) -> VbResult<()> {
        if self.clan_permite(ui, puede::VER_BOVEDA)? {
            let b = self.clan_boveda_de(self.users[ui as usize].guild_index)?;
            self.clan_mandar(ui, PaqueteExtra::ClanBoveda(b));
        }
        Ok(())
    }

    fn clan_mandar_registro(&mut self, ui: i16) -> VbResult<()> {
        if !self.clan_permite(ui, puede::VER_REGISTRO)? {
            return Ok(());
        }
        let ahora = self.clan_ahora();
        let gi = self.users[ui as usize].guild_index;
        let l = self
            .bienes(gi)?
            .registro
            .iter()
            .map(|a| Renglon {
                hace_min: ((ahora - a.cuando) / 60).clamp(0, i32::MAX as i64) as i32,
                que: a.que,
                quien: a.quien.clone(),
                detalle: a.detalle.clone(),
                cantidad: a.cantidad,
            })
            .collect();
        self.clan_mandar(ui, PaqueteExtra::ClanRegistro(l));
        Ok(())
    }

    /// Guarda el clan y actualiza la ventana de los suyos que la tienen abierta.
    pub fn clan_cambio(&mut self, gi: i16) -> VbResult<()> {
        self.guardar_bienes(gi);
        let mirando = std::mem::take(&mut self.sociales.clanes.mirando);
        for (ui, n) in mirando {
            let u = &self.users[ui as usize];
            if !u.flags.user_logged || u.name != n {
                continue;
            }
            if u.guild_index == gi {
                let v = self.clan_ventana(ui, false)?;
                self.clan_mandar(ui, PaqueteExtra::ClanMundo(Box::new(v)));
                self.clan_mandar_boveda(ui)?;
            }
            self.sociales.clanes.mirando.push((ui, n));
        }
        Ok(())
    }

    /// Le vuelve a mandar la ventana a `ui`, si la tiene abierta (entró, salió o fundó).
    pub fn clan_refrescar(&mut self, ui: i16) -> VbResult<()> {
        if self.sociales.clanes.mirando.iter().any(|m| m.0 == ui) {
            let v = self.clan_ventana(ui, false)?;
            self.clan_mandar(ui, PaqueteExtra::ClanMundo(Box::new(v)));
        }
        Ok(())
    }

    // ---------------------------------------------------------------- comandos

    /// `CLAN ...` del cliente nuevo.
    pub fn comando_clan(&mut self, ui: i16, args: &str) -> VbResult<()> {
        if !self.opts.clanes_con_roles {
            self.info(ui, crate::sociales::NO_HABILITADO);
            return Ok(());
        }
        let (sub, resto) = args.trim().split_once(' ').unwrap_or((args.trim(), ""));
        let resto = resto.trim();
        let nums: Vec<i32> = resto.split_whitespace().filter_map(|x| x.parse().ok()).collect();
        match sub.to_uppercase().as_str() {
            "" | "ABRIR" => return self.clan_abrir(ui),
            "VER" => return self.clan_refrescar(ui),
            "CERRAR" => {
                self.sociales.clanes.mirando.retain(|m| m.0 != ui);
                return Ok(());
            }
            _ => {}
        }
        let gi = self.users[ui as usize].guild_index;
        if gi <= 0 || gi > self.cantidad_de_clanes() {
            self.info(ui, "No sos de ningún clan.");
            return Ok(());
        }
        if self.bienes(gi)?.roto {
            self.info(ui, "Hay un problema con los datos de tu clan. Avisale a un administrador.");
            return Ok(());
        }
        match sub.to_uppercase().as_str() {
            "BOVEDA" => self.clan_mandar_boveda(ui)?,
            "REGISTRO" => self.clan_mandar_registro(ui)?,
            "ROL" => {
                if let Some((r, n)) = resto.split_once(' ') {
                    self.clan_cambiar_rol(ui, gi, n, r.parse().unwrap_or(0))?;
                }
            }
            "MANDO" => self.clan_ceder_mando(ui, gi, resto)?,
            // Los de siempre, para que la ventana los pueda preguntar antes.
            "ECHAR" => {
                self.handle_guild_packet(ui, ClientPacket::GuildKickMember { user_name: resto.into() })?;
            }
            "GUERRA" => {
                self.handle_guild_packet(ui, ClientPacket::GuildDeclareWar { guild: resto.into() })?;
                self.clan_cambio(gi)?;
            }
            "DISOLVER" if resto.eq_ignore_ascii_case("SI") => self.clan_disolver(ui, gi)?,
            "DEPOSITAR" if nums.len() == 1 => self.clan_oro(ui, gi, nums[0].max(0))?,
            "RETIRAR" if nums.len() == 1 => self.clan_oro(ui, gi, -nums[0].max(0))?,
            "METER" if nums.len() == 2 => self.clan_meter(ui, gi, nums[0], nums[1])?,
            "SACAR" if nums.len() == 2 => self.clan_sacar(ui, gi, nums[0], nums[1])?,
            "MOVER" if nums.len() == 2 => self.clan_mover(ui, gi, nums[0], nums[1])?,
            "PERMISO" if nums.len() == 4 => self.clan_permiso(ui, gi, nums[0], nums[1], nums[2], nums[3])?,
            "MEJORAR" if nums.len() == 1 => self.clan_mejorar(ui, gi, nums[0])?,
            "SEDE" => self.clan_ir_a_la_sede(ui, gi)?,
            "EJERCITO" => self.clan_pasar_a_ejercito(ui, gi)?,
            "SALIRSEDE" => self.sede_salir(ui)?,
            _ => self.info(ui, "No se entendió el pedido del clan."),
        }
        Ok(())
    }

    fn clan_avisar(&mut self, gi: i16, m: String) {
        self.send_guild_console(gi, m);
    }

    /// Pone a `nombre` en el rol `r`.
    fn clan_cambiar_rol(&mut self, ui: i16, gi: i16, nombre: &str, r: u8) -> VbResult<()> {
        let mio = self.clan_rol(ui)?;
        let asciende = self.clan_permite(ui, puede::ASCENDER)?;
        let espera = self.data.reglas_clan.espera_dias * DIA_S;
        let ahora = self.clan_ahora();
        let b = self.bienes(gi)?;
        let antes = b.rol(nombre);
        // Los reclutas y los miembros, con el permiso; los oficiales, el Segundo; al Segundo, el líder.
        let alcanza = match antes.max(r) {
            rol::RECLUTA | rol::MIEMBRO => asciende,
            rol::OFICIAL => mio >= rol::SEGUNDO,
            rol::SEGUNDO => mio == rol::LIDER,
            _ => false,
        };
        let error = if antes == rol::NINGUNO || r == rol::NINGUNO || r > rol::SEGUNDO {
            Some("Ese personaje no es de tu clan.")
        } else if !alcanza || mio <= antes {
            Some("Tu rol en el clan no te deja hacer eso.")
        } else if antes == r {
            return Ok(());
        } else if r == rol::SEGUNDO && b.cuantos(rol::SEGUNDO) > 0 {
            Some("El clan ya tiene un Segundo al mando.")
        } else if r == rol::OFICIAL && b.cuantos(rol::OFICIAL) >= OFICIALES {
            Some("El clan ya tiene 4 oficiales.")
        } else {
            None
        };
        if let Some(e) = error {
            self.info(ui, e);
            return Ok(());
        }
        let f = b.fichas.get_mut(&ucase(nombre)).expect("tiene rol");
        f.rol = r;
        if r > antes {
            f.saca_desde = ahora + espera;
        }
        let (n, yo) = (f.nombre.clone(), self.users[ui as usize].name.clone());
        self.clan_anotar(gi, movimiento::ROL, &yo, &format!("{n}: {}", rol::nombre(r)), 0)?;
        self.clan_avisar(gi, format!("{n} ahora es {} del clan.", rol::nombre(r)));
        self.clan_cambio(gi)
    }

    /// `quien` pasa a ser el líder; el anterior queda como Miembro o, si había lugar, Segundo.
    fn clan_nombrar_lider(&mut self, gi: i16, quien: &str) -> VbResult<()> {
        let anterior = ucase(self.clan(gi)?.get_leader().trim());
        let nombre = self.bienes(gi)?.fichas.get(&ucase(quien)).map_or_else(|| quien.to_string(), |f| f.nombre.clone());
        self.clan(gi)?.set_leader(&nombre);
        let b = self.bienes(gi)?;
        let libre = b.cuantos(rol::SEGUNDO) == 0;
        if let Some(f) = b.fichas.get_mut(&anterior).filter(|f| f.rol != rol::LIDER) {
            f.rol = if libre { rol::SEGUNDO } else { rol::MIEMBRO };
        }
        self.clan_anotar(gi, movimiento::ROL, &nombre, &format!("{nombre}: {}", rol::nombre(rol::LIDER)), 0)?;
        self.clan_avisar(gi, format!("{nombre} es el nuevo líder del clan."));
        Ok(())
    }

    fn clan_ceder_mando(&mut self, ui: i16, gi: i16, nombre: &str) -> VbResult<()> {
        if self.clan_rol(ui)? != rol::LIDER {
            self.info(ui, "Sólo el líder puede dejarle el mando a otro.");
            return Ok(());
        }
        if !(rol::RECLUTA..rol::LIDER).contains(&self.bienes(gi)?.rol(nombre)) {
            self.info(ui, "Ese personaje no es de tu clan.");
            return Ok(());
        }
        // D-665: si no hay ninguno del ejército, a cualquiera; si no, el líder no podría irse nunca.
        let b = self.bienes(gi)?;
        let elegido = ucase(nombre);
        if b.fichas.get(&elegido).is_some_and(|f| f.por_enlistarse) && b.fichas.values().any(|f| f.rol != rol::LIDER && !f.por_enlistarse) {
            self.info(ui, "Todavía no está en el ejército del clan: dejale el mando a uno que sí.");
            return Ok(());
        }
        self.clan_nombrar_lider(gi, nombre)?;
        self.clan_cambio(gi)
    }

    /// `/CERRARCLAN` (D-647): es el «Disolver el clan» de la ventana. El cliente viejo no la tiene: pide estar solo, como el VB6.
    pub(crate) fn clan_cerrar(&mut self, ui: i16, gi: i16) -> VbResult<()> {
        if self.bienes(gi)?.roto {
            self.info(ui, "Hay un problema con los datos de tu clan. Avisale a un administrador.");
            return Ok(());
        }
        if self.clan_rol(ui)? != rol::LIDER {
            self.info(ui, "Sólo el líder puede disolver el clan.");
            return Ok(());
        }
        if self.clan_entiende(ui) {
            self.info(ui, "El clan se disuelve desde esta ventana, con el botón Disolver el clan.");
            return self.clan_abrir(ui);
        }
        if self.bienes(gi)?.fichas.len() > 1 {
            self.info(ui, "Para cerrar el clan primero tenés que echar a todos los miembros.");
            return Ok(());
        }
        self.clan_disolver(ui, gi)
    }

    /// Termina el clan: sólo el líder y con todo vacío.
    fn clan_disolver(&mut self, ui: i16, gi: i16) -> VbResult<()> {
        if self.clan_rol(ui)? != rol::LIDER {
            self.info(ui, "Sólo el líder puede disolver el clan.");
            return Ok(());
        }
        if !self.bienes(gi)?.vacia() {
            self.info(ui, "Antes de disolver el clan hay que sacar todo el oro y los objetos de la bóveda.");
            return Ok(());
        }
        let nombre = self.guild_name(gi);
        self.clan_avisar(gi, format!("El clan {nombre} se disolvió."));
        self.bienes(gi)?.disuelto = true;
        for n in self.clan(gi)?.get_member_list().unwrap_or_default() {
            self.m_echar_miembro_de_clan(-1, &n)?;
        }
        self.guardar_bienes(gi);
        self.log_clanes(&format!("{nombre} disuelto por {}", self.users[ui as usize].name));
        self.clan_refrescar(ui)
    }

    /// Lo que `ui` todavía puede sacar hoy, o por qué no puede.
    fn clan_cuota(&mut self, ui: i16, gi: i16, oro: bool) -> VbResult<Result<i32, String>> {
        let (ahora, dia, yo) = (self.clan_ahora(), self.clan_dia(), ucase(&self.users[ui as usize].name));
        let b = self.bienes(gi)?;
        let p = b.permiso(b.rol(&yo));
        let Some(f) = b.fichas.get_mut(&yo) else { return Ok(Err("No sos de ese clan.".into())) };
        if f.dia != dia {
            (f.dia, f.objetos, f.oro) = (dia, 0, 0);
        }
        if f.saca_desde > ahora {
            let d = (f.saca_desde - ahora + DIA_S - 1) / DIA_S;
            let d = if d == 1 { "1 día".into() } else { format!("{d} días") };
            return Ok(Err(format!("Al entrar al clan o subir de rol hay que esperar para sacar cosas: te falta {d}.")));
        }
        let (tope, hoy) = if oro { (p.oro, f.oro) } else { (p.objetos, f.objetos) };
        Ok(match tope {
            SIN_TOPE => Ok(i32::MAX),
            0 => Err("Tu rol en el clan no puede sacar eso.".into()),
            t => Ok((t - hoy).max(0)),
        })
    }

    /// Deposita `n` de oro (negativo: saca). Sale del que lleva encima y, si no alcanza, de su cuenta del banco.
    fn clan_oro(&mut self, ui: i16, gi: i16, n: i32) -> VbResult<()> {
        if n == 0 || !self.clan_con_maestre(ui) {
            return Ok(());
        }
        let (encima, banco) = (self.users[ui as usize].stats.gld, self.users[ui as usize].stats.banco);
        let caja = self.bienes(gi)?.oro;
        let yo = self.users[ui as usize].name.clone();
        if n > 0 {
            if (encima as i64 + banco as i64) < n as i64 {
                self.info(ui, "No tenés esa cantidad de oro, ni sumando lo del banco.");
                return Ok(());
            }
            if n > ORO_MAXIMO - caja {
                self.info(ui, "No entra más oro en la caja del clan.");
                return Ok(());
            }
        } else {
            let saca = -n;
            match self.clan_cuota(ui, gi, true)? {
                Err(e) => {
                    self.info(ui, &e);
                    return Ok(());
                }
                Ok(q) if q < saca => {
                    self.info(ui, &format!("Hoy podés sacar hasta {} de oro del clan.", miles(q)));
                    return Ok(());
                }
                Ok(_) => {}
            }
            if caja < saca {
                self.info(ui, "El clan no tiene tanto oro.");
                return Ok(());
            }
            if crate::consts::MAXORO - encima < saca {
                self.info(ui, "No podés llevar tanto oro encima.");
                return Ok(());
            }
            if let Some(f) = self.bienes(gi)?.fichas.get_mut(&ucase(&yo)) {
                f.oro += saca;
            }
        }
        self.bienes(gi)?.oro = caja + n;
        let queda = (encima - n).max(0);
        self.users[ui as usize].stats.gld = queda;
        self.write(ui, &ServerPacket::UpdateGold { gld: queda });
        if n > encima {
            self.users[ui as usize].stats.banco = banco - (n - encima);
            self.enviar_oro_banco(ui);
        }
        let que = if n > 0 { movimiento::DEPOSITO_ORO } else { movimiento::RETIRO_ORO };
        self.clan_anotar(gi, que, &yo, "", n.abs())?;
        self.clan_grabar_los_dos(ui, gi, n > 0);
        self.clan_cambio(gi)
    }

    /// Graba el personaje y el clan; primero el que se queda sin la cosa.
    fn clan_grabar_los_dos(&mut self, ui: i16, gi: i16, da_el_personaje: bool) {
        if da_el_personaje {
            self.guardar_ahora(ui);
            self.guardar_bienes(gi);
        } else {
            self.guardar_bienes(gi);
            self.guardar_ahora(ui);
        }
    }

    /// Guarda en la bóveda `cant` de lo que hay en `slot` del inventario.
    fn clan_meter(&mut self, ui: i16, gi: i16, slot: i32, cant: i32) -> VbResult<()> {
        if !self.clan_con_maestre(ui) {
            return Ok(());
        }
        let inv = &self.users[ui as usize].invent;
        if self.users[ui as usize].flags.comerciando || !(1..=inv.max_slots as i32).contains(&slot) || cant < 1 {
            return Ok(());
        }
        let s = *inv.slot(slot)?;
        if s.obj_index <= 0 {
            return Ok(());
        }
        let cant = cant.min(s.amount as i32);
        let o = self.obj(s.obj_index)?;
        let (nombre, de_faccion, newbie) = (o.name.clone(), o.real == 1 || o.caos == 1 || o.milicia == 1, o.newbie == 1);
        let no = if s.equipped != 0 {
            Some("Primero desequipalo.")
        } else if newbie || de_faccion || !self.item_se_cae(s.obj_index)? {
            Some("Ese objeto no se puede guardar en la bóveda del clan.")
        } else {
            None
        };
        if let Some(e) = no {
            self.info(ui, e);
            return Ok(());
        }
        let lugares = self.clan_lugares(gi)? as usize;
        if !self.bienes(gi)?.meter(s.obj_index, cant, lugares) {
            self.info(ui, "La bóveda del clan está llena.");
            return Ok(());
        }
        self.quitar_user_inv_item(ui, slot as u8, cant as i16)?;
        self.update_user_inv(false, ui, slot as u8)?;
        let yo = self.users[ui as usize].name.clone();
        self.clan_anotar(gi, movimiento::DEPOSITO, &yo, &nombre, cant)?;
        self.clan_grabar_los_dos(ui, gi, true);
        self.clan_cambio(gi)
    }

    /// Saca de la bóveda `cant` de lo que hay en `lugar`.
    fn clan_sacar(&mut self, ui: i16, gi: i16, lugar: i32, cant: i32) -> VbResult<()> {
        if !self.clan_con_maestre(ui) || self.users[ui as usize].flags.comerciando || lugar < 1 || cant < 1 {
            return Ok(());
        }
        let i = lugar as usize - 1;
        let (obj, hay) = self.bienes(gi)?.boveda.get(i).copied().unwrap_or_default();
        if obj <= 0 {
            // Otro lo sacó antes.
            return self.clan_mandar_boveda(ui);
        }
        let cant = cant.min(hay);
        // Lo que no tiene precio (gemas, cofres, equipo que sólo sueltan las criaturas) cuenta de a uno; flechas y pociones, no.
        let (nombre, valor) = self.obj(obj).map(|o| {
            let de_a_uno = !o.reliquias.is_empty() || o.valor <= 0 && !matches!(o.obj_type, OT_FLECHAS | OT_POCIONES | OT_REMUEVE | OT_POTS_INVI);
            (o.name.clone(), if de_a_uno { i32::MAX } else { o.valor })
        })?;
        let cuenta = cuenta_como(valor, cant);
        match self.clan_cuota(ui, gi, false)? {
            Err(e) => {
                self.info(ui, &e);
                return Ok(());
            }
            Ok(q) if q < cuenta => {
                let q = if q == 0 { "Hoy ya no podés sacar más objetos del clan.".into() } else { format!("Hoy podés sacar {q} objetos más del clan.") };
                self.info(ui, &q);
                return Ok(());
            }
            Ok(_) => {}
        }
        if !self.meter_item_en_inventario(ui, Obj { amount: cant as i16, obj_index: obj }) {
            return Ok(());
        }
        let yo = self.users[ui as usize].name.clone();
        let b = self.bienes(gi)?;
        b.boveda[i] = if cant == hay { (0, 0) } else { (obj, hay - cant) };
        if let Some(f) = b.fichas.get_mut(&ucase(&yo)) {
            f.objetos = f.objetos.saturating_add(cuenta);
        }
        self.clan_anotar(gi, movimiento::RETIRO, &yo, &nombre, cant)?;
        self.clan_grabar_los_dos(ui, gi, false);
        self.clan_cambio(gi)
    }

    /// Acomoda la bóveda: intercambia dos lugares.
    fn clan_mover(&mut self, ui: i16, gi: i16, a: i32, b: i32) -> VbResult<()> {
        let lugares = self.clan_lugares(gi)? as i32;
        // El que no puede sacar nada tampoco desordena.
        if !(1..=lugares).contains(&a) || !(1..=lugares).contains(&b) || self.clan_rol(ui)? < rol::MIEMBRO || !self.clan_con_maestre(ui) {
            return Ok(());
        }
        let bi = self.bienes(gi)?;
        bi.boveda.resize(bi.boveda.len().max(lugares as usize), (0, 0));
        bi.boveda.swap(a as usize - 1, b as usize - 1);
        self.clan_cambio(gi)
    }

    /// El líder cambia lo que puede un rol.
    fn clan_permiso(&mut self, ui: i16, gi: i16, r: i32, bits: i32, objetos: i32, oro: i32) -> VbResult<()> {
        if self.clan_rol(ui)? != rol::LIDER {
            self.info(ui, "Sólo el líder puede cambiar los permisos.");
            return Ok(());
        }
        if !(rol::RECLUTA as i32..rol::LIDER as i32).contains(&r) {
            return Ok(());
        }
        let p = (bits as u8 & puede::TODOS, objetos.clamp(SIN_TOPE, 10_000), oro.clamp(SIN_TOPE, ORO_MAXIMO));
        let b = self.bienes(gi)?;
        if b.permisos[r as usize - 1] == p {
            return Ok(());
        }
        b.permisos[r as usize - 1] = p;
        let yo = self.users[ui as usize].name.clone();
        self.clan_anotar(gi, movimiento::PERMISOS, &yo, rol::nombre(r as u8), 0)?;
        self.clan_cambio(gi)
    }

    fn clan_mejorar(&mut self, ui: i16, gi: i16, que: i32) -> VbResult<()> {
        if self.clan_rol(ui)? < rol::SEGUNDO {
            self.info(ui, "Las mejoras las compran el líder y el Segundo al mando.");
            return Ok(());
        }
        let (tabla, texto) = match que as u8 {
            mejora::BOVEDA => (self.data.reglas_clan.boveda.clone(), "Bóveda"),
            mejora::CUPO => (self.data.reglas_clan.cupo.clone(), "Cupo"),
            _ => return Ok(()),
        };
        if !self.clan_con_maestre(ui) {
            return Ok(());
        }
        let b = self.bienes(gi)?;
        let n = b.nivel[que as usize] as usize + 1;
        let Some(&(valor, oro)) = tabla.get(n) else {
            self.info(ui, "Esa mejora ya está al máximo.");
            return Ok(());
        };
        if b.oro < oro {
            self.info(ui, &format!("El clan necesita {} de oro en su caja.", miles(oro)));
            return Ok(());
        }
        b.oro -= oro;
        b.nivel[que as usize] = n as u8;
        let yo = self.users[ui as usize].name.clone();
        self.clan_anotar(gi, movimiento::MEJORA, &yo, &format!("{texto}: {valor}"), oro)?;
        self.clan_avisar(gi, format!("El clan mejoró. {texto}: {valor} {}.", if que as u8 == mejora::CUPO { "miembros" } else { "lugares" }));
        self.clan_cambio(gi)
    }

    // ---------------------------------------------------------------- lo que pasa en `guilds.rs`

    /// Un personaje entró al clan `gi` recién aceptado, o lo fundó.
    pub fn clan_al_entrar(&mut self, gi: i16, nombre: &str, funda: bool) -> VbResult<()> {
        let ahora = self.clan_ahora();
        let espera = if funda { 0 } else { self.data.reglas_clan.espera_dias * DIA_S };
        let ui = self.name_index(nombre);
        let (nombre, clase, nivel) = match ui {
            u if u > 0 => {
                let u = &self.users[u as usize];
                (u.name.clone(), u.clase as u8, u.stats.elv)
            }
            _ => (nombre.to_string(), 0, 0),
        };
        let r = if funda { rol::LIDER } else { rol::RECLUTA };
        if funda {
            // Sin nada de un clan borrado que tuvo el mismo número.
            self.sociales.clanes.bienes.insert(gi, Bienes::default());
        }
        let f = Ficha { nombre: nombre.clone(), rol: r, entro: ahora, saca_desde: ahora + espera, visto: ahora, clase, nivel, ..Default::default() };
        self.bienes(gi)?.fichas.insert(ucase(&nombre), f);
        self.clan_anotar_ejercito(gi, &nombre)?;
        self.clan_anotar(gi, movimiento::ENTRO, &nombre, "", 0)?;
        self.clan_cambio(gi)
    }

    /// `nombre` ya no está en el clan `gi` (`por`: quién lo echó).
    pub fn clan_al_salir(&mut self, gi: i16, nombre: &str, por: &str) -> VbResult<()> {
        let ui = self.name_index(nombre);
        if ui > 0 && self.sede_de(self.users[ui as usize].pos.map) == Some(gi) {
            self.sede_salir(ui)?;
        }
        if por.is_empty() || ucase(por) == ucase(nombre) {
            self.clan_anotar(gi, movimiento::SALIO, nombre, "", 0)?;
        } else {
            self.clan_anotar(gi, movimiento::ECHADO, por, nombre, 0)?;
        }
        self.clan_cambio(gi)?;
        if ui > 0 {
            self.clan_refrescar(ui)?;
        }
        Ok(())
    }

    /// `nombre`, que es el líder, deja el clan: manda el que sigue. Devuelve si había otro.
    pub fn clan_pasar_mando(&mut self, gi: i16, nombre: &str) -> VbResult<bool> {
        let Some(s) = self.clan_sucesor_alistado(gi, nombre)?.or(self.bienes(gi)?.sucesor(nombre, |_| true)) else { return Ok(false) };
        self.clan_nombrar_lider(gi, &s)?;
        Ok(true)
    }

    /// Los de `gi` que están jugando. De ellos, `visto` es cuándo entraron.
    fn clan_jugando(&mut self, gi: i16) -> VbResult<Vec<String>> {
        let nombres: Vec<String> = self.bienes(gi)?.fichas.keys().cloned().collect();
        Ok(nombres.into_iter().filter(|n| self.name_index(n) > 0).collect())
    }

    /// D-665: el que sigue a `quien` entre los que están en el ejército del clan, juegan y ya no son Reclutas.
    fn clan_sucesor_alistado(&mut self, gi: i16, quien: &str) -> VbResult<Option<String>> {
        let desde = self.clan_ahora() - self.data.reglas_clan.ausencia_dias * DIA_S;
        let jugando = self.clan_jugando(gi)?;
        Ok(self.bienes(gi)?.sucesor(quien, |f| {
            !f.por_enlistarse && f.rol >= rol::MIEMBRO && (f.visto >= desde || jugando.contains(&ucase(&f.nombre)))
        }))
    }

    /// Un miembro entró al juego (o salió): se anota cuándo y cómo está.
    pub fn clan_visto(&mut self, ui: i16) -> VbResult<()> {
        let u = &self.users[ui as usize];
        let (gi, nombre, clase, nivel) = (u.guild_index, u.name.clone(), u.clase as u8, u.stats.elv);
        if !self.opts.clanes_con_roles || gi <= 0 || gi > self.cantidad_de_clanes() {
            return Ok(());
        }
        let ahora = self.clan_ahora();
        if let Some(f) = self.bienes(gi)?.fichas.get_mut(&ucase(&nombre)) {
            (f.nombre, f.clase, f.nivel, f.visto) = (nombre.clone(), clase, nivel, ahora);
        }
        self.clan_ver_ejercito(gi, &nombre)?;
        self.guardar_bienes(gi);
        Ok(())
    }

    /// D-665: `ui` entró a `gi` antes de poder enlistarse y todavía no lo hizo.
    pub(crate) fn clan_por_enlistarse(&mut self, ui: i16, gi: i16) -> VbResult<bool> {
        let nombre = ucase(&self.users[ui as usize].name);
        // Como en `clan_anotar_ejercito`, primero en memoria. Si no se pudo leer el archivo, no se echa a nadie por eso.
        let dice = |b: &Bienes| b.fichas.get(&nombre).map(|f| b.roto || f.por_enlistarse);
        if let Some(si) = self.sociales.clanes.bienes.get(&gi).and_then(dice) {
            return Ok(si);
        }
        Ok(dice(self.bienes(gi)?).unwrap_or(false))
    }

    /// D-665: pone al día la marca de `nombre` y, si es el líder y dejó el ejército antes del 40, le pasa el mando a uno que siga en él.
    /// Devuelve si cambió el líder.
    fn clan_ver_ejercito(&mut self, gi: i16, nombre: &str) -> VbResult<bool> {
        if self.clan_anotar_ejercito(gi, nombre)? != Some(true) || self.bienes(gi)?.rol(nombre) != rol::LIDER {
            return Ok(false);
        }
        let Some(s) = self.clan_sucesor_alistado(gi, nombre)? else { return Ok(false) };
        self.clan_nombrar_lider(gi, &s)?;
        self.clan_cambio(gi)?;
        Ok(true)
    }

    /// D-665: pone al día `por_enlistarse` de `nombre` y, si cambió, devuelve cómo quedó. Se prende con un nivel que todavía no alcanza
    /// para el ejército y se apaga al enlistarse: el que llega a ese nivel adentro se queda, y el que deja el ejército después, no.
    fn clan_anotar_ejercito(&mut self, gi: i16, nombre: &str) -> VbResult<Option<bool>> {
        if !self.opts.clanes_de_faccion || gi <= 0 || gi > self.cantidad_de_clanes() || self.clan_sin_ejercito(gi)? {
            return Ok(None);
        }
        let al = self.clan(gi)?.alineacion;
        let ui = self.name_index(nombre);
        let falta = match if ui > 0 { self.servicio_de(ui, al) } else { self.servicio_de_char(nombre, al)? } {
            Servicio::Enlistado => false,
            Servicio::TodaviaNo => true,
            Servicio::Podria | Servicio::Otro => return Ok(None),
        };
        // Se mira cada pocos segundos: casi siempre alcanza con lo que ya está en memoria.
        let clave = ucase(nombre);
        if self.sociales.clanes.bienes.get(&gi).and_then(|b| b.fichas.get(&clave)).is_some_and(|f| f.por_enlistarse == falta) {
            return Ok(None);
        }
        if self.bienes(gi)?.fichas.get(&clave).map_or(true, |f| f.por_enlistarse == falta) {
            return Ok(None);
        }
        if ui > 0 && !falta && self.servicio_de_char(nombre, al)? != Servicio::Enlistado {
            // Primero el personaje: si el servidor se corta en el medio, no vuelve sin ejército y sin la marca.
            self.guardar_ahora(ui);
        }
        if let Some(f) = self.bienes(gi)?.fichas.get_mut(&clave) {
            f.por_enlistarse = falta;
        }
        self.guardar_bienes(gi);
        Ok(Some(falta))
    }

    /// D-665: al que entró a un clan sin ejército, cuando llega al nivel para enlistarse.
    pub(crate) fn clan_avisar_nivel_de_ejercito(&mut self, ui: i16) -> VbResult<()> {
        let u = &self.users[ui as usize];
        let (gi, nivel) = (u.guild_index, u.stats.elv);
        if !self.opts.clanes_de_faccion || gi <= 0 || gi > self.cantidad_de_clanes() {
            return Ok(());
        }
        let al = self.clan(gi)?.alineacion;
        if nivel == self.nivel_de_ejercito(al) && self.clan_por_enlistarse(ui, gi)? {
            let e = crate::guilds::alineacion_to_string(al);
            self.info(
                ui,
                &format!("Ya tenés nivel para entrar al ejército de tu clan ({e}). Con las muertes que pide, hacé clic en el líder del ejército, en su ciudad, y escribí /ENLISTAR. Mientras tanto seguís en el clan."),
            );
        }
        Ok(())
    }

    /// Cada WorldSave, en lugar de las elecciones: si el líder no juega hace mucho, manda el que sigue.
    pub fn clanes_por_ausencia(&mut self) -> VbResult<()> {
        let tope = self.data.reglas_clan.ausencia_dias * DIA_S;
        for gi in 1..=self.cantidad_de_clanes() {
            if !self.clan_activo(gi) {
                continue;
            }
            let ahora = self.clan_ahora();
            let lider = ucase(self.clan(gi)?.get_leader().trim());
            let nuevo = !self.bienes_ruta(gi).exists();
            let falta = self.bienes(gi)?.fichas.get(&lider).is_some_and(|f| ahora - f.visto > tope);
            // D-645: a alguien que juegue. Si faltaba también el que sigue, el mando iba y venía entre los dos.
            // D-665: antes, a uno del ejército del clan.
            let otro = if falta && self.name_index(&lider) <= 0 {
                let jugando = self.clan_jugando(gi)?;
                let b = self.bienes(gi)?;
                let otro = b.sucesor(&lider, |f| ahora - f.visto <= tope || jugando.contains(&ucase(&f.nombre)));
                self.clan_sucesor_alistado(gi, &lider)?.or(otro)
            } else {
                None
            };
            if let Some(otro) = otro {
                self.clan_nombrar_lider(gi, &otro)?;
                self.log_clanes(&format!("{}: {lider} pierde el mando por ausencia", self.guild_name(gi)));
                self.clan_cambio(gi)?;
            } else if nuevo {
                // Desde ahora se cuenta cuándo jugó cada uno.
                self.guardar_bienes(gi);
            }
        }
        Ok(())
    }

    // ---------------------------------------------------------------- la sede

    fn hay_sedes(&self) -> bool {
        let r = &self.data.reglas_clan;
        self.opts.clanes_con_roles && r.sede_mapa > 0 && self.mapa_valido(r.sede_mapa) && !self.en_battle()
    }

    /// De qué clan es la sede `map`.
    pub fn sede_de(&self, map: i16) -> Option<i16> {
        self.sociales.clanes.sedes.iter().find(|s| *s.1 == map).map(|s| *s.0)
    }

    /// El número de mapa que se le dice al cliente: las sedes son copias de un mapa que él ya tiene.
    pub fn mapa_para_cliente(&self, map: i16) -> i16 {
        if self.sede_de(map).is_some() { self.data.reglas_clan.sede_mapa } else { map }
    }

    /// El mapa de la sede de `gi`; lo arma si todavía no existe.
    fn sede_mapa(&mut self, gi: i16) -> VbResult<Option<i16>> {
        if let Some(&m) = self.sociales.clanes.sedes.get(&gi) {
            return Ok(Some(m));
        }
        if !self.hay_sedes() || self.sociales.clanes.sedes.len() >= MAX_SEDES || self.data.num_maps as usize != self.data.maps.len() {
            return Ok(None);
        }
        let base = self.data.reglas_clan.sede_mapa;
        let mut copia = self.data.maps[base as usize - 1].clone();
        copia.info.num_users = 0;
        copia.info.backup = 0;
        copia.info.pk = false;
        copia.info.name = format!("Sede de {}", self.guild_name(gi));
        // Los personajes y criaturas de la copia son otros.
        for y in 1..=100 {
            for x in 1..=100 {
                let t = copia.tiles.get_mut(x, y)?;
                (t.npc_index, t.user_index) = (0, 0);
            }
        }
        let npcs = copia.npc_spawns.clone();
        self.data.maps.push(copia);
        self.data.num_maps += 1;
        self.conn_groups.push(Vec::new());
        let map = self.data.num_maps;
        self.sociales.clanes.sedes.insert(gi, map);
        for n in npcs {
            self.crear_npc(n.npc_number, map, WorldPos { map, x: n.x, y: n.y })?;
        }
        Ok(Some(map))
    }

    fn clan_ir_a_la_sede(&mut self, ui: i16, gi: i16) -> VbResult<()> {
        if self.sede_de(self.users[ui as usize].pos.map).is_some() {
            return self.sede_salir(ui);
        }
        if !self.clan_con_maestre(ui) {
            return Ok(());
        }
        let Some(map) = self.sede_mapa(gi)? else {
            self.info(ui, "Las sedes de clan no están habilitadas.");
            return Ok(());
        };
        let ms = self.espera_combate_runa(ui);
        if ms > 0 {
            self.info(ui, &format!("Estás en combate: esperá {} segundos.", ms.div_ceil(1000)));
            return Ok(());
        }
        let r = &self.data.reglas_clan;
        let mut p = WorldPos::default();
        self.closest_legal_pos(WorldPos { map, x: r.sede_x, y: r.sede_y }, &mut p, false, true)?;
        if p.x == 0 {
            return Ok(());
        }
        self.users[ui as usize].volver_de_sede = self.users[ui as usize].pos;
        self.warp_user_char(ui, map, p.x, p.y, true)?;
        let nombre = self.users[ui as usize].name.clone();
        self.clan_avisar(gi, format!("{nombre} está en la sede del clan."));
        self.clan_refrescar(ui)
    }

    /// Sale de la sede hacia donde había entrado.
    pub fn sede_salir(&mut self, ui: i16) -> VbResult<()> {
        if self.sede_de(self.users[ui as usize].pos.map).is_none() {
            return Ok(());
        }
        let v = self.sede_vuelta(ui);
        let mut p = WorldPos::default();
        self.closest_legal_pos(v, &mut p, false, true)?;
        if p.x == 0 {
            p = self.ciudad_hogar(ui);
        }
        self.warp_user_char(ui, p.map, p.x, p.y, true)?;
        self.clan_refrescar(ui)
    }

    /// Dónde se guarda (y a dónde vuelve) el que está en una sede.
    pub fn sede_vuelta(&self, ui: i16) -> WorldPos {
        let v = self.users[ui as usize].volver_de_sede;
        if self.mapa_valido(v.map) && self.sede_de(v.map).is_none() { v } else { self.ciudad_hogar(ui) }
    }
}

fn escalon(tabla: &[(u8, i32)], n: u8) -> u8 {
    tabla.get(n as usize).or(tabla.last()).map_or(0, |e| e.0)
}

/// Lo que un clan nuevo muestra en la lista sin cargar nada más.
impl Clan {
    pub fn lleno(&self, cupo: u8) -> VbResult<bool> {
        Ok(self.cantidad_de_miembros()? >= cupo as i16)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boveda_junta_y_se_llena() {
        let mut b = Bienes::default();
        assert!(b.meter(5, 9_000, 2));
        assert!(b.meter(5, 1_000, 2));
        assert!(b.meter(5, 1, 2), "no entra en la pila: va a otro lugar");
        assert!(!b.meter(6, 1, 2));
        assert_eq!(b.boveda, [(5, 10_000), (5, 1)]);
        assert!(!b.vacia());
    }

    #[test]
    fn cuenta_para_el_tope() {
        assert_eq!((cuenta_como(50, 1), cuenta_como(50, 100), cuenta_como(50, 101)), (1, 1, 2));
        assert_eq!(cuenta_como(5_000_000, 3), 3);
    }

    #[test]
    fn sucesor_por_rol_y_antiguedad() {
        let mut b = Bienes::default();
        let mut f = |n: &str, rol, entro| b.fichas.insert(n.into(), Ficha { rol, entro, ..Default::default() });
        f("JEFE", rol::LIDER, 1);
        f("NUEVO", rol::OFICIAL, 9);
        f("VIEJO", rol::OFICIAL, 2);
        f("PRIMERO", rol::MIEMBRO, 0);
        assert_eq!(b.sucesor("Jefe", |_| true).as_deref(), Some("VIEJO"));
        b.fichas.retain(|n, _| n == "JEFE");
        assert_eq!(b.sucesor("JEFE", |_| true), None);
    }

    #[test]
    fn el_lider_siempre_puede_todo() {
        let mut b = Bienes::default();
        b.permisos[4] = (0, 0, 0);
        assert_eq!(b.permiso(rol::LIDER), PERMISOS_INICIALES[4]);
        assert_eq!(b.permiso(rol::NINGUNO), Permiso::default());
        let t = serde_json::to_string(&b).unwrap();
        assert_eq!(serde_json::from_str::<Bienes>(&t).unwrap(), b);
        assert_eq!(serde_json::from_str::<Bienes>("{}").unwrap(), Bienes::default());
    }
}

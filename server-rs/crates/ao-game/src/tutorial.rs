//! D-562: el tutorial guiado (`Dat/Tutorial.dat`). No existe en el VB6.
//!
//! Cada personaje nuevo ve de a un paso por vez: qué hacer, una huella en el piso hasta el lugar y un premio al
//! cumplirlo. Se puede omitir entero o de a un paso. Los primeros pasos son el tutorial; los demás, tareas que
//! aparecen solas al llegar a su nivel. Sólo lo ve el cliente nuevo ([`PaqueteExtra::Tutorial`]).
//!
//! Se revisa una vez por segundo: casi todo se nota mirando al personaje (dónde está, qué tiene puesto). Matar,
//! tomar una poción y guardar en la bóveda avisan con [`World::tutorial_hizo`].
//!
//! La huella la dibuja el cliente hasta la marca del mapa donde está; acá se busca el camino entre mapas,
//! caminando y sin cruzar agua. Se guarda en `[TUTORIAL]` del charfile; sin esa sección (los personajes de antes)
//! no hay tutorial, salvo que lo pidan con `/TUTORIAL`.

use crate::inv::Obj;
use crate::world::World;
use ao_data::consts::{npc_type, obj_type as ot};
use ao_data::maps::WorldPos;
use ao_data::tutorial::{Paso, Tipo};
use ao_protocol::extra::{fase_tutorial, VERSION_TUTORIAL};
use ao_protocol::PaqueteExtra;
use std::collections::{HashMap, VecDeque};
use vb6compat::ini::ProfileFile;
use vb6compat::VbResult;

const SEC: &str = "TUTORIAL";
/// `paso` de quien lo terminó o lo omitió.
const TERMINADO: u8 = u8::MAX;
/// Hasta dónde se busca un camino.
const MAX_MAPAS: usize = 140;
/// El que da misiones tiene que estar así de cerca, en mapas; si no, ese paso se saltea.
const MISION_CERCA: usize = 4;
/// Un comerciante detrás del mostrador se usa hasta esta distancia.
const ALCANCE: i32 = 3;
/// Cada cuánto se busca de nuevo la criatura más cercana, en milisegundos.
const BUSCAR_CADA: i32 = 3000;
/// Cada cuánto se busca de nuevo un camino que no había, en el mismo mapa.
const REINTENTAR: i32 = 30_000;

/// Lo que avisan las otras partes del juego.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hizo {
    Mato(i16),
    Pocion,
    Boveda,
    /// Sacó tantos de ese objeto trabajando.
    Junto(i16, i16),
}

/// Por dónde ir.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Ruta {
    /// Las salidas que hay que cruzar, en orden.
    salidas: Vec<WorldPos>,
    /// El lugar (o la salida al mapa buscado).
    fin: WorldPos,
    /// El personaje buscado y cuántos nacieron en su lugar de la lista (0 = no es un personaje).
    npc: i16,
    nacio: u32,
    cuando: i32,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct EstadoTutorial {
    /// 0 = falta que conteste la bienvenida; n = está en el paso n; [`TERMINADO`].
    pub paso: u8,
    pub hecho: i16,
    /// El último que cobró: repetirlo no paga de nuevo.
    pub cobrado: u8,
    /// La armadura que se le dijo que compre.
    pub obj: i16,
    ruta: Option<Ruta>,
    /// Para qué era la ruta: (paso, muerto, le falta la herramienta).
    ruta_para: (u8, bool, bool),
    /// Mapa y momento en que se buscó sin encontrar por dónde ir.
    sin_ruta: Option<(i16, i32)>,
    puertas: (i16, Vec<(u8, u8)>),
    aviso: String,
    enviado: Option<PaqueteExtra>,
}

/// Qué se busca.
enum Meta {
    Npcs(Vec<i16>),
    Mapas(Vec<i16>),
    Newbie,
    /// Un árbol donde se pueda talar.
    Arbol,
}

fn mapa_newbie(restringir: &str) -> bool {
    restringir.eq_ignore_ascii_case("NEWBIE")
}

/// 12345 → "12.345".
fn miles(n: i32) -> String {
    let s = n.to_string();
    let mut r = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            r.push('.');
        }
        r.push(c);
    }
    r
}

impl World {
    fn entiende_tutorial(&self, ui: i16) -> bool {
        let u = &self.users[ui as usize];
        self.opts.tutorial && !self.en_battle() && !self.data.tutorial.pasos.is_empty() && u.cliente_nuevo && u.cliente_nuevo_version >= VERSION_TUTORIAL
    }

    // ------------------------------------------------------------------ charfile

    /// Un personaje recién creado.
    pub(crate) fn tutorial_nuevo(&mut self, ui: i16) {
        let si = self.entiende_tutorial(ui);
        self.users[ui as usize].tutorial = si.then(EstadoTutorial::default);
    }

    pub(crate) fn tutorial_al_entrar(&mut self, ui: i16) {
        let f = ProfileFile::load(&self.paths.charfile(&self.users[ui as usize].name));
        let n = |k: &str| f.get(SEC, k).trim().parse::<i16>().unwrap_or(0);
        self.users[ui as usize].tutorial = f.has_section(SEC).then(|| EstadoTutorial {
            paso: n("Paso").clamp(0, TERMINADO as i16) as u8,
            hecho: n("Hecho"),
            cobrado: n("Cobrado").clamp(0, TERMINADO as i16) as u8,
            obj: n("Obj"),
            ..Default::default()
        });
    }

    pub(crate) fn guardar_tutorial(&self, ui: i16, path: &std::path::Path) {
        let Some(t) = &self.users[ui as usize].tutorial else { return };
        let mut f = ProfileFile::load(path);
        for (k, v) in [("Paso", t.paso as i16), ("Hecho", t.hecho), ("Cobrado", t.cobrado as i16), ("Obj", t.obj)] {
            f.set(SEC, k, Some(&v.to_string()));
        }
        if let Err(e) = f.save(path) {
            tracing::error!("No se pudo guardar el tutorial de {}: {e}", self.users[ui as usize].name);
        }
    }

    // ------------------------------------------------------------------ comandos

    /// `/TUTORIAL` y lo que contesta la ventana del cliente: `EMPEZAR`, `OMITIR` y `PASO` (saltear éste).
    pub(crate) fn comando_tutorial(&mut self, ui: i16, args: &str) -> VbResult<()> {
        if self.en_battle() {
            return Ok(());
        }
        if !self.entiende_tutorial(ui) {
            self.info(ui, "El tutorial es del cliente nuevo.");
            return Ok(());
        }
        let actual = self.users[ui as usize].tutorial.as_ref().map(|t| t.paso);
        match (args.trim().to_uppercase().as_str(), actual) {
            ("EMPEZAR", Some(0)) => self.tutorial_paso(ui, 1),
            ("OMITIR", Some(n)) if n != TERMINADO => {
                self.tutorial_paso(ui, TERMINADO);
                self.info(ui, "Omitiste el tutorial. Si lo querés de nuevo, escribí /TUTORIAL.");
            }
            ("PASO", Some(n)) if (1..TERMINADO).contains(&n) => {
                if let Some(t) = &mut self.users[ui as usize].tutorial {
                    t.cobrado = t.cobrado.max(n);
                }
                self.tutorial_paso(ui, n + 1);
            }
            ("", None | Some(TERMINADO)) => {
                if !self.es_newbie(ui) {
                    self.info(ui, "El tutorial es hasta el nivel 12. Lo que te conviene ahora está en el menú, Guía de clase.");
                    return Ok(());
                }
                self.users[ui as usize].tutorial.get_or_insert_with(Default::default);
                self.tutorial_paso(ui, 1);
            }
            ("", Some(_)) => {
                if let Some(t) = &mut self.users[ui as usize].tutorial {
                    t.enviado = None;
                }
            }
            _ => return Ok(()),
        }
        self.tutorial_segundo(ui)
    }

    fn tutorial_paso(&mut self, ui: i16, paso: u8) {
        let ultimo = self.data.tutorial.pasos.len();
        if let Some(t) = &mut self.users[ui as usize].tutorial {
            t.paso = if paso as usize > ultimo { TERMINADO } else { paso };
            t.hecho = 0;
            t.ruta = None;
        }
    }

    // ------------------------------------------------------------------ avance

    /// Algo que hizo el personaje cuenta para su paso.
    pub(crate) fn tutorial_hizo(&mut self, ui: i16, que: Hizo) {
        let Some(n) = self.users[ui as usize].tutorial.as_ref().map(|t| t.paso) else { return };
        let Some(p) = self.data.tutorial.pasos.get((n as usize).wrapping_sub(1)) else { return };
        let cuenta = p.nivel <= self.users[ui as usize].stats.elv
            && match que {
                Hizo::Mato(npc) => p.tipo == Tipo::Matar && (p.npcs.is_empty() || p.npcs.contains(&npc)),
                Hizo::Pocion => p.tipo == Tipo::Pocion,
                Hizo::Boveda => p.tipo == Tipo::Boveda,
                Hizo::Junto(o, _) => p.tipo == Tipo::Juntar && p.objeto == o,
            };
        let n = if let Hizo::Junto(_, n) = que { n } else { 1 };
        if let Some(t) = self.users[ui as usize].tutorial.as_mut().filter(|_| cuenta) {
            t.hecho = t.hecho.saturating_add(n);
        }
    }

    /// Una vez por segundo, por cada personaje conectado.
    pub(crate) fn tutorial_segundo(&mut self, ui: i16) -> VbResult<()> {
        let Some(n) = self.users[ui as usize].tutorial.as_ref().map(|t| t.paso) else { return Ok(()) };
        if !self.entiende_tutorial(ui) {
            return Ok(());
        }
        if n == 0 || n == TERMINADO {
            return self.tutorial_enviar(ui, if n == 0 { fase_tutorial::BIENVENIDA } else { fase_tutorial::NADA }, None);
        }
        // Lo que ya no corresponde (o ya tiene) se saltea.
        for _ in 0..self.data.tutorial.pasos.len() {
            let n = self.users[ui as usize].tutorial.as_ref().map_or(TERMINADO, |t| t.paso);
            let Some(p) = self.data.tutorial.pasos.get((n as usize).wrapping_sub(1)).cloned() else { break };
            if p.nivel > self.users[ui as usize].stats.elv {
                return self.tutorial_enviar(ui, fase_tutorial::NADA, None);
            }
            if self.tutorial_sobra(ui, &p)? {
                self.tutorial_paso(ui, n + 1);
                continue;
            }
            if self.users[ui as usize].flags.muerto == 0 && self.tutorial_cumplio(ui, &p) {
                return self.tutorial_cobrar(ui, n, &p);
            }
            return self.tutorial_enviar(ui, fase_tutorial::PASO, Some(&p));
        }
        self.tutorial_enviar(ui, fase_tutorial::NADA, None)
    }

    pub(crate) fn tutoriales_segundo(&mut self) {
        for ui in 1..=self.last_user {
            let u = &self.users[ui as usize];
            if u.flags.user_logged && u.tutorial.is_some() {
                if let Err(e) = self.tutorial_segundo(ui) {
                    tracing::error!("Error en el tutorial de {}: {e}", self.users[ui as usize].name);
                }
            }
        }
    }

    fn defensa_ropa(&self, oi: i16) -> i32 {
        self.obj(oi).map_or(0, |o| o.min_def as i32 + o.max_def as i32)
    }

    fn tutorial_obj(&self, ui: i16) -> i16 {
        self.users[ui as usize].tutorial.as_ref().map_or(0, |t| t.obj)
    }

    fn tutorial_sobra(&mut self, ui: i16, p: &Paso) -> VbResult<bool> {
        Ok(match p.tipo {
            Tipo::Comprar => {
                if self.tutorial_obj(ui) == 0 {
                    let oi = self.armadura_sugerida(ui);
                    if let Some(t) = &mut self.users[ui as usize].tutorial {
                        t.obj = oi;
                    }
                }
                self.tutorial_obj(ui) == 0
            }
            Tipo::Equipar => self.tutorial_obj(ui) == 0,
            Tipo::Mision => !self.tiene_mision(ui) && self.dan_mision(ui).is_empty(),
            Tipo::Newbie => !self.es_newbie(ui),
            Tipo::Pocion => self.users[ui as usize].tutorial.as_ref().is_some_and(|t| t.hecho == 0) && self.pocion_roja(ui) == 0,
            // El premio es la barca: al que ya tiene una no le hace falta.
            Tipo::Juntar => {
                let barca = |oi: i16| oi > 0 && self.obj(oi).is_ok_and(|o| o.obj_type == ot::OT_BARCOS);
                p.objs.iter().any(|o| barca(o.0)) && self.users[ui as usize].invent.object.iter().any(|s| barca(s.obj_index))
            }
            _ => false,
        })
    }

    fn tiene_mision(&self, ui: i16) -> bool {
        let q = &self.users[ui as usize].quests;
        !q.activas.is_empty() || !q.hechas.is_empty()
    }

    /// Los que le darían una misión ahora, en esta ciudad o en la suya.
    fn dan_mision(&self, ui: i16) -> Vec<i16> {
        if !self.opts.quests {
            return vec![];
        }
        let dan: Vec<_> = self.data.quests.todas().filter(|q| self.rechazo_quest(ui, q).is_none()).collect();
        let mapas = self.tutorial_mapas(ui);
        self.npcs_que(|n| mapas.contains(&n.pos.map) && dan.iter().any(|q| q.la_da(n.numero, n.pos.map)))
    }

    fn pocion_roja(&self, ui: i16) -> i16 {
        let inv = &self.users[ui as usize].invent;
        inv.object.iter().map(|s| s.obj_index).find(|&oi| oi > 0 && self.obj(oi).is_ok_and(|o| o.obj_type == ot::OT_POCIONES && o.tipo_pocion == 3)).unwrap_or(0)
    }

    fn tutorial_cumplio(&self, ui: i16, p: &Paso) -> bool {
        let u = &self.users[ui as usize];
        let Some(t) = &u.tutorial else { return false };
        let puesta = u.invent.armour_eqp_obj_index;
        let ya = puesta == t.obj || (puesta > 0 && self.defensa_ropa(puesta) >= self.defensa_ropa(t.obj));
        match p.tipo {
            Tipo::Comprar => ya || u.invent.object.iter().any(|s| s.obj_index == t.obj && s.amount > 0),
            Tipo::Equipar => ya,
            Tipo::Mision => self.tiene_mision(ui),
            Tipo::Newbie => self.map_info(u.pos.map).is_ok_and(|m| mapa_newbie(&m.restringir)),
            Tipo::Matar | Tipo::Juntar => t.hecho >= p.cantidad,
            Tipo::Pocion | Tipo::Boveda => t.hecho > 0,
            Tipo::Habilidades => u.stats.elv as i16 >= p.cantidad && u.stats.skill_pts <= 0,
            Tipo::Mapa => p.mapas.contains(&u.pos.map),
        }
    }

    fn tutorial_cobrar(&mut self, ui: i16, n: u8, p: &Paso) -> VbResult<()> {
        let cobra = self.users[ui as usize].tutorial.as_ref().is_some_and(|t| t.cobrado < n);
        let premio = self.tutorial_premio(p);
        let fin = n as usize == self.data.tutorial.basicos;
        self.tutorial_paso(ui, n + 1);
        if let Some(t) = &mut self.users[ui as usize].tutorial {
            t.cobrado = t.cobrado.max(n);
            t.aviso = if cobra && !premio.is_empty() { format!("¡Bien! Ganaste {premio}.") } else { "¡Bien!".into() };
        }
        if cobra {
            self.pagar_premio(ui, p.oro, p.exp, &p.objs)?;
            if !premio.is_empty() {
                self.info(ui, &format!("Tutorial, «{}»: ganaste {premio}.", p.titulo));
            }
        }
        if fin {
            return self.tutorial_enviar(ui, fase_tutorial::LISTO, None);
        }
        self.tutorial_segundo(ui)
    }

    fn tutorial_premio(&self, p: &Paso) -> String {
        let mut v = Vec::new();
        if p.exp > 0 {
            v.push(format!("{} de experiencia", miles(p.exp)));
        }
        if p.oro > 0 {
            v.push(format!("{} de oro", miles(p.oro)));
        }
        for &(o, c) in &p.objs {
            if let Ok(d) = self.obj(o) {
                v.push(format!("{c} {}", d.name.trim()));
            }
        }
        match v.pop() {
            Some(u) if !v.is_empty() => format!("{} y {u}", v.join(", ")),
            u => u.unwrap_or_default(),
        }
    }

    // ------------------------------------------------------------------ qué comprar

    /// El mapa donde está y el de su ciudad.
    fn tutorial_mapas(&self, ui: i16) -> Vec<i16> {
        let casa = self.hogar_valido(ui).and_then(|h| self.data.ciudades.get(h - 1)).map(|c| c.map);
        std::iter::once(self.users[ui as usize].pos.map).chain(casa).collect()
    }

    fn npcs_que(&self, cual: impl Fn(&crate::npc::Npc) -> bool) -> Vec<i16> {
        (1..=self.last_npc).filter(|&i| self.npcs.get(i as usize).is_some_and(|n| n.flags.npc_active && n.pos.map > 0 && cual(n))).collect()
    }

    fn vende(n: &crate::npc::Npc, oi: i16) -> bool {
        n.comercia == 1 && n.invent.object.iter().any(|s| s.obj_index == oi && s.amount > 0)
    }

    /// La mejor armadura que venden en su ciudad, puede usar ahora y sale menos de un tercio de su oro. 0 = ninguna.
    fn armadura_sugerida(&self, ui: i16) -> i16 {
        let mapas = self.tutorial_mapas(ui);
        let u = &self.users[ui as usize];
        let base = self.defensa_ropa(u.invent.armour_eqp_obj_index);
        let mut mejor = (base, 0, 0);
        for ni in self.npcs_que(|n| n.comercia == 1 && mapas.contains(&n.pos.map)) {
            for s in &self.npcs[ni as usize].invent.object {
                let oi = s.obj_index;
                let Ok(o) = self.obj(oi) else { continue };
                if s.amount <= 0 || o.obj_type != ot::OT_ARMADURA || o.sub_tipo != 0 || o.min_elv > u.stats.elv {
                    continue;
                }
                let def = self.defensa_ropa(oi);
                let precio = crate::comercio::precio_compra(o.valor, self.descuento_user(ui), 1).unwrap_or(i32::MAX);
                if (def, -precio) > (mejor.0, mejor.1)
                    && precio <= u.stats.gld / 3
                    && self.clase_puede_usar_item(ui, oi)
                    && self.sexo_puede_usar_item(ui, oi)
                    && self.check_raza_usa_ropa(ui, oi)
                    && self.faccion_puede_usar_item(ui, oi).unwrap_or(false)
                {
                    mejor = (def, -precio, oi);
                }
            }
        }
        mejor.2
    }

    /// En [`Tipo::Juntar`], ¿todavía no lleva la herramienta?
    fn falta_herramienta(&self, ui: i16, p: &Paso) -> bool {
        p.tipo == Tipo::Juntar && !self.users[ui as usize].invent.object.iter().any(|s| s.obj_index == p.herramienta && s.amount > 0)
    }

    // ------------------------------------------------------------------ camino

    /// ¿Se puede caminar por ahí? Las puertas sin llave cuentan como abiertas.
    fn tutorial_pasa(&self, m: i16, x: i16, y: i16) -> bool {
        let Ok(t) = self.tile(m, x, y) else { return false };
        if self.hay_agua(m, x, y) || (t.npc_index > 0 && self.npcs[t.npc_index as usize].hostile == 0) {
            return false;
        }
        t.blocked == 0 || self.puerta_sin_llave(m, x, y) || self.puerta_sin_llave(m, x + 1, y)
    }

    /// Una puerta cerrada, sin llave.
    fn puerta_sin_llave(&self, m: i16, x: i16, y: i16) -> bool {
        self.tile(m, x, y).is_ok_and(|t| {
            let oi = t.obj_info.obj_index;
            oi > 0 && self.obj(oi).is_ok_and(|o| o.obj_type == ot::OT_PUERTAS && o.cerrada == 1 && o.llave == 0)
        })
    }

    /// Un árbol pegado a esa baldosa, donde está permitido talar.
    fn arbol_al_lado(&self, p: WorldPos) -> Option<WorldPos> {
        if self.no_se_trabaja_en(p).unwrap_or(true) {
            return None;
        }
        [(0, -1), (1, 0), (0, 1), (-1, 0)].iter().map(|(dx, dy)| WorldPos { map: p.map, x: p.x + dx, y: p.y + dy }).find(|q| {
            self.tile(q.map, q.x, q.y).is_ok_and(|t| {
                let oi = t.obj_info.obj_index;
                t.tile_exit.map == 0 && oi > 0 && self.obj(oi).is_ok_and(|o| o.obj_type == ot::OT_ARBOLES)
            })
        })
    }

    /// Baldosas bloqueadas por una puerta que se abre: el cliente no las distingue de una pared.
    fn tutorial_puertas(&self, m: i16) -> Vec<(u8, u8)> {
        let mut v = Vec::new();
        for y in 1..=100i16 {
            for x in 1..=100i16 {
                if self.puerta_sin_llave(m, x, y) {
                    v.push((x as u8, y as u8));
                    v.push(((x - 1).max(1) as u8, y as u8));
                }
            }
        }
        v.truncate(200);
        v
    }

    /// El camino más corto caminando, contando los mapas que haya que cruzar.
    fn buscar_camino(&self, ui: i16, meta: &Meta) -> Option<Ruta> {
        let desde = self.users[ui as usize].pos;
        let newbie = self.es_newbie(ui);
        let mut metas: HashMap<i16, Vec<(i16, i16, i16)>> = HashMap::new();
        if let Meta::Npcs(v) = meta {
            for &ni in v {
                let p = self.npcs[ni as usize].pos;
                metas.entry(p.map).or_default().push((p.x, p.y, ni));
            }
            if v.is_empty() {
                return None;
            }
        }
        // Cada salida cruzada, con la anterior; en `vistos`, por cuál se llegó a cada baldosa (0 = ninguna).
        let mut cruces: Vec<(WorldPos, usize)> = vec![(desde, 0)];
        let mut vistos: HashMap<i16, Vec<u32>> = HashMap::new();
        let mut cola = VecDeque::from([(desde, 0usize)]);
        let i = |p: WorldPos| (p.y as usize - 1) * 100 + p.x as usize - 1;
        let dentro = |p: WorldPos| (1..=100).contains(&p.x) && (1..=100).contains(&p.y);
        if !dentro(desde) {
            return None;
        }
        vistos.insert(desde.map, vec![0; 10_000]);
        vistos.get_mut(&desde.map)?[i(desde)] = 1;
        let armar = |cruce: usize, cruces: &[(WorldPos, usize)], fin: WorldPos, npc: i16| {
            let mut salidas = Vec::new();
            let mut c = cruce;
            while c > 0 {
                salidas.push(cruces[c].0);
                c = cruces[c].1;
            }
            salidas.reverse();
            Ruta { salidas, fin, npc, nacio: if npc > 0 { self.npcs[npc as usize].nacio } else { 0 }, cuando: self.tactual() }
        };
        let mut mejor: Option<(i32, usize, WorldPos, i16)> = None;
        let mut sobra = 4000;
        while let Some((p, cruce)) = cola.pop_front() {
            if let Some(v) = metas.get(&p.map) {
                if let Some(&(x, y, ni)) = v.iter().min_by_key(|(x, y, _)| (x - p.x).abs().max((y - p.y).abs())) {
                    let d = (x - p.x).abs().max((y - p.y).abs()) as i32;
                    let fin = WorldPos { map: p.map, x, y };
                    if d <= 1 {
                        return Some(armar(cruce, &cruces, fin, ni));
                    }
                    if d <= ALCANCE && mejor.map_or(true, |m| d < m.0) {
                        mejor = Some((d, cruce, fin, ni));
                    }
                }
            }
            if matches!(meta, Meta::Arbol) {
                if let Some(fin) = self.arbol_al_lado(p) {
                    return Some(armar(cruce, &cruces, fin, 0));
                }
            }
            if mejor.is_some() {
                sobra -= 1;
                if sobra == 0 {
                    break;
                }
            }
            let salida = self.tile(p.map, p.x, p.y).map(|t| t.tile_exit).unwrap_or_default();
            if salida.map > 0 && p != desde {
                let Ok(info) = self.map_info(salida.map) else { continue };
                let r = info.restringir.trim();
                let es_newbie = mapa_newbie(r);
                let llega = match meta {
                    Meta::Mapas(v) => v.contains(&salida.map),
                    Meta::Newbie => es_newbie,
                    Meta::Npcs(_) | Meta::Arbol => false,
                };
                if llega {
                    return Some(armar(cruce, &cruces, p, 0));
                }
                // La misma regla que `do_tile_events`: hay mapas abiertos que dicen "0" o "Si".
                let abierto = if es_newbie { newbie } else { !["ARMADA", "CAOS", "FACCION"].iter().any(|k| r.eq_ignore_ascii_case(k)) };
                if !abierto || !dentro(salida) || (!vistos.contains_key(&salida.map) && vistos.len() >= MAX_MAPAS) {
                    continue;
                }
                let v = vistos.entry(salida.map).or_insert_with(|| vec![0; 10_000]);
                if v[i(salida)] == 0 {
                    cruces.push((p, cruce));
                    v[i(salida)] = 1;
                    cola.push_back((salida, cruces.len() - 1));
                }
                continue;
            }
            for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
                let q = WorldPos { map: p.map, x: p.x + dx, y: p.y + dy };
                if !dentro(q) || vistos.get(&q.map).map_or(true, |v| v[i(q)] != 0) || !self.tutorial_pasa(q.map, q.x, q.y) {
                    continue;
                }
                if let Some(v) = vistos.get_mut(&q.map) {
                    v[i(q)] = 1;
                }
                cola.push_back((q, cruce));
            }
        }
        mejor.map(|(_, c, fin, ni)| armar(c, &cruces, fin, ni))
    }

    /// Deja al día la ruta y devuelve (la marca en este mapa, el mapa final, el personaje buscado).
    fn tutorial_marca(&mut self, ui: i16, p: &Paso) -> Option<(WorldPos, i16, i16)> {
        let muerto = self.users[ui as usize].flags.muerto == 1;
        let aca = self.users[ui as usize].pos;
        let sin_herramienta = self.falta_herramienta(ui, p);
        let t = self.users[ui as usize].tutorial.as_ref()?;
        // Con puntos para repartir ya no hay que ir a cazar.
        if !muerto && (matches!(p.tipo, Tipo::Equipar | Tipo::Pocion) || p.tipo == Tipo::Habilidades && self.users[ui as usize].stats.elv as i16 >= p.cantidad) {
            return None;
        }
        let criaturas = !muerto && matches!(p.tipo, Tipo::Matar | Tipo::Habilidades);
        let sirve = t.ruta_para == (t.paso, muerto, sin_herramienta)
            && t.ruta.as_ref().is_some_and(|r| {
                let en_camino = r.fin.map == aca.map || r.salidas.iter().any(|s| s.map == aca.map);
                let sigue = r.npc == 0 || self.npcs.get(r.npc as usize).is_some_and(|n| n.flags.npc_active && n.nacio == r.nacio && n.pos.map == r.fin.map);
                en_camino && sigue && !(criaturas && r.fin.map == aca.map && self.tactual().wrapping_sub(r.cuando) > BUSCAR_CADA)
            });
        if !sirve {
            let para = (t.paso, muerto, sin_herramienta);
            let espera = if criaturas { BUSCAR_CADA } else { REINTENTAR };
            if t.ruta_para == para && t.sin_ruta.is_some_and(|(m, c)| m == aca.map && self.tactual().wrapping_sub(c) < espera) {
                return None;
            }
            let meta = if muerto {
                Meta::Npcs(self.npcs_que(|n| n.npc_type == npc_type::REVIVIDOR as i32 || n.npc_type == npc_type::RESUCITADOR_NEWBIE as i32))
            } else {
                match p.tipo {
                    Tipo::Comprar => {
                        let (oi, mapas) = (t.obj, self.tutorial_mapas(ui));
                        Meta::Npcs(self.npcs_que(|n| mapas.contains(&n.pos.map) && Self::vende(n, oi)))
                    }
                    Tipo::Juntar if !sin_herramienta => Meta::Arbol,
                    Tipo::Juntar => {
                        let mapas = self.tutorial_mapas(ui);
                        Meta::Npcs(self.npcs_que(|n| mapas.contains(&n.pos.map) && Self::vende(n, p.herramienta)))
                    }
                    Tipo::Mision => Meta::Npcs(self.dan_mision(ui)),
                    Tipo::Boveda => Meta::Npcs(self.npcs_que(|n| n.npc_type == npc_type::BANQUERO as i32)),
                    Tipo::Matar | Tipo::Habilidades => {
                        let v = self.npcs_que(|n| {
                            n.maestro_user == 0
                                && n.attackable == 1
                                && if p.npcs.is_empty() { n.hostile == 1 && n.pos.map == aca.map && n.give_exp > 0 } else { p.npcs.contains(&n.numero) }
                        });
                        // Las que lo matarían en dos golpes no se le marcan, si hay otras (los lobos a un nivel 1).
                        let vida = self.users[ui as usize].stats.max_hp as i32;
                        let puede: Vec<i16> = v.iter().copied().filter(|&n| self.npcs[n as usize].stats.max_hit as i32 * 3 <= vida).collect();
                        Meta::Npcs(if puede.is_empty() { v } else { puede })
                    }
                    Tipo::Newbie => Meta::Newbie,
                    Tipo::Mapa => Meta::Mapas(p.mapas.clone()),
                    Tipo::Equipar | Tipo::Pocion => return None,
                }
            };
            let r = self.buscar_camino(ui, &meta).filter(|r| p.tipo != Tipo::Mision || muerto || r.salidas.len() <= MISION_CERCA);
            let sin = r.is_none().then(|| (aca.map, self.tactual()));
            let t = self.users[ui as usize].tutorial.as_mut()?;
            (t.ruta, t.ruta_para, t.sin_ruta) = (r, para, sin);
        }
        let r = self.users[ui as usize].tutorial.as_ref()?.ruta.as_ref()?;
        let marca = match r.salidas.iter().find(|s| s.map == aca.map) {
            Some(s) if r.fin.map != aca.map => *s,
            _ if r.npc > 0 => self.npcs[r.npc as usize].pos,
            _ => r.fin,
        };
        Some((marca, r.fin.map, r.npc))
    }

    // ------------------------------------------------------------------ mandar

    fn tutorial_enviar(&mut self, ui: i16, fase: u8, p: Option<&Paso>) -> VbResult<()> {
        let mut g = ao_protocol::extra::GuiaTutorial { fase, ..Default::default() };
        let d = &self.data.tutorial;
        match fase {
            fase_tutorial::BIENVENIDA => g.texto = d.bienvenida.clone(),
            fase_tutorial::LISTO => g.texto = d.listo.clone(),
            _ => {}
        }
        if let Some(p) = p {
            let muerto = self.users[ui as usize].flags.muerto == 1;
            let marca = self.tutorial_marca(ui, p);
            let sin_herramienta = self.falta_herramienta(ui, p);
            let d = &self.data.tutorial;
            let u = &self.users[ui as usize];
            let Some(t) = &u.tutorial else { return Ok(()) };
            let npc = marca.map_or(0, |m| m.2);
            let cerca = marca.is_some_and(|(m, _, ni)| (ni > 0 || p.tipo == Tipo::Juntar) && m.map == u.pos.map && (m.x - u.pos.x).abs().max((m.y - u.pos.y).abs()) as i32 <= ALCANCE);
            let listo = p.tipo == Tipo::Habilidades && u.stats.elv as i16 >= p.cantidad;
            let texto = if muerto {
                &d.muerto
            } else if marca.is_none() && matches!(p.tipo, Tipo::Juntar | Tipo::Comprar | Tipo::Newbie | Tipo::Boveda | Tipo::Mapa) {
                &d.sin_camino
            } else if sin_herramienta {
                &p.sin_herramienta
            } else if (cerca || listo) && p.tipo != Tipo::Matar && !p.cerca.is_empty() && (listo || p.tipo != Tipo::Habilidades) {
                &p.cerca
            } else if !p.arco.is_empty() && self.obj(u.invent.weapon_eqp_obj_index).is_ok_and(|o| o.proyectil == 1) {
                &p.arco
            } else if !p.magia.is_empty() && u.stats.max_man > 0 {
                &p.magia
            } else {
                &p.texto
            };
            let objeto = self.obj(if p.tipo == Tipo::Juntar { p.herramienta } else { t.obj }).ok();
            let precio = objeto.map_or(0, |o| crate::comercio::precio_compra(o.valor, self.descuento_user(ui), 1).unwrap_or(o.valor));
            g.texto = texto
                .replace("{objeto}", objeto.map_or("la armadura", |o| o.name.trim()))
                .replace("{precio}", &miles(precio))
                .replace("{npc}", self.npcs.get(npc as usize).filter(|_| npc > 0).map_or("el vendedor", |n| n.name.trim()));
            g.titulo = if muerto { "Volvé a la vida".into() } else { p.titulo.clone() };
            g.numero = t.paso;
            g.total = if t.paso as usize <= d.basicos { d.basicos as u8 } else { 0 };
            if (p.tipo == Tipo::Matar || p.tipo == Tipo::Juntar && !sin_herramienta) && !muerto {
                (g.hecho, g.meta) = (t.hecho.min(p.cantidad), p.cantidad);
            }
            if t.cobrado < t.paso {
                g.premio = self.tutorial_premio(p);
            }
            g.obj = match p.tipo {
                _ if muerto => 0,
                Tipo::Comprar | Tipo::Equipar => t.obj,
                Tipo::Pocion => self.pocion_roja(ui),
                Tipo::Juntar if self.users[ui as usize].invent.weapon_eqp_obj_index != p.herramienta => p.herramienta,
                _ => 0,
            };
            if let Some((m, destino, npc)) = marca {
                (g.mapa, g.x, g.y, g.destino, g.criatura) = (m.map, m.x as u8, m.y as u8, destino, npc > 0 && m.map == destino);
                let aca = u.pos.map;
                if t.puertas.0 != aca {
                    let v = self.tutorial_puertas(aca);
                    if let Some(t) = &mut self.users[ui as usize].tutorial {
                        t.puertas = (aca, v);
                    }
                }
                g.puertas = self.users[ui as usize].tutorial.as_ref().map(|t| t.puertas.1.clone()).unwrap_or_default();
            }
        }
        let Some(t) = &mut self.users[ui as usize].tutorial else { return Ok(()) };
        // El aviso del premio va una vez, con lo que sigue.
        g.aviso = std::mem::take(&mut t.aviso);
        let con_aviso = !g.aviso.is_empty();
        let p = PaqueteExtra::Tutorial(Box::new(g));
        if t.enviado.as_ref() == Some(&p) || (t.enviado.is_none() && fase == fase_tutorial::NADA && !con_aviso) {
            return Ok(());
        }
        self.write_raw(ui, &p.bytes());
        // Sin el aviso: si no, el mismo paso se mandaría de nuevo.
        if let (PaqueteExtra::Tutorial(mut g), Some(t)) = (p, &mut self.users[ui as usize].tutorial) {
            g.aviso.clear();
            t.enviado = Some(PaqueteExtra::Tutorial(g));
        }
        Ok(())
    }

    /// Premio de un paso o de una misión.
    pub(crate) fn pagar_premio(&mut self, ui: i16, oro: i32, exp: i32, objs: &[(i16, i16)]) -> VbResult<()> {
        if oro > 0 {
            let u = &mut self.users[ui as usize];
            let total = u.stats.gld as i64 + oro as i64;
            if total > crate::consts::MAXORO as i64 {
                u.stats.banco = u.stats.banco.saturating_add(oro);
                self.info(ui, "El oro de la recompensa no te entraba encima: fue a tu banco.");
            } else {
                u.stats.gld = total as i32;
            }
            let gld = self.users[ui as usize].stats.gld;
            self.write(ui, &ao_protocol::ServerPacket::UpdateGold { gld });
        }
        for &(o, c) in objs {
            let ob = Obj { obj_index: o, amount: c };
            // D-646: el tutorial no vuelve a pagar un paso; lo que no entra queda a los pies.
            if self.obj(o).is_ok() && !self.meter_item_en_inventario(ui, ob) {
                let pos = self.users[ui as usize].pos;
                self.tirar_item_al_piso(pos, ob, true);
                self.info(ui, "La recompensa no te entraba en el inventario: quedó en el piso.");
            }
        }
        if exp > 0 {
            let tope_exp = self.max_exp();
            let st = &mut self.users[ui as usize].stats;
            st.exp = (st.exp + exp as f64).min(tope_exp);
            self.write_update_exp(ui)?;
            self.check_user_level(ui);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn puntos_de_mil() {
        assert_eq!([0, 999, 1000, 1_234_567].map(miles), ["0", "999", "1.000", "1.234.567"]);
    }
}

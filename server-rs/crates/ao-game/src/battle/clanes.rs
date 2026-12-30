//! Los clanes del battle (PLAN-BATTLEMAP, fase 5.3, D-522). No tienen nada que ver con los del Mundo:
//! un líder, algunos oficiales y miembros, en `Battle/clanes.json`. Lo que cada uno hace peleando suma
//! para el suyo con las mismas cuentas que para su bando (`bandos.rs`), y el que más suma en la
//! temporada les da un título. Los desafíos de clan contra clan están en `desafios.rs`.

use super::adornos::{igual, quitar_palabra};
use super::bandos::Aporte;
use super::desafios::Desafio;
use super::stats::Fechas;
use super::Battle;
use crate::send::font;
use crate::tcp::ascii_validos;
use crate::world::World;
use ao_data::battle::{TablaBandos, TablaClanes};
use ao_protocol::battle::{miles, rango_clan, FilaClan, MiembroClan};
use ao_protocol::extra::VERSION_BATTLE_CLAN;
use ao_protocol::{PaqueteExtra, ServerPacket};
use serde::{Deserialize, Serialize};

const ARCHIVO: &str = "Battle/clanes.json";
pub(super) const REGISTRO: &str = "Battle-Clanes.log";
/// Letras que lleva el nombre de un clan.
const LARGO: std::ops::RangeInclusive<usize> = 3..=20;
/// Cuántos pueden estar pidiendo entrar a la vez, y cuántos días se guarda cada pedido.
const PEDIDOS: usize = 10;
const PEDIDO_DIAS: i32 = 7;
/// Cuánto vale una invitación.
const INVITACION_MS: u32 = 10 * 60_000;
/// Clanes que se ven en la ventana y en la página del ranking.
const EN_LA_TABLA: usize = 50;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Miembro {
    /// Como lo escribió el jugador.
    pub nombre: String,
    /// [`rango_clan`].
    pub rango: u8,
    /// El día en que entró.
    pub desde: i32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Clan {
    pub id: u32,
    pub nombre: String,
    pub fundado: i32,
    /// Del que entró primero al último.
    pub miembros: Vec<Miembro>,
    /// Los que pidieron entrar, y qué día.
    pub pedidos: Vec<(String, i32)>,
    /// Lo que sumaron entre todos, también los que ya se fueron.
    pub puntos: Aporte,
    pub elo: i32,
    /// Desafíos ganados y perdidos en esa temporada: `(temporada, ganados, perdidos)`.
    pub desafios: (i32, i32, i32),
    /// Los títulos que ganó.
    pub logros: Vec<String>,
}

impl Clan {
    pub(super) fn miembro(&self, nombre: &str) -> Option<&Miembro> {
        self.miembros.iter().find(|m| m.nombre.eq_ignore_ascii_case(nombre))
    }

    fn miembro_mut(&mut self, nombre: &str) -> Option<&mut Miembro> {
        self.miembros.iter_mut().find(|m| m.nombre.eq_ignore_ascii_case(nombre))
    }

    pub(super) fn rango(&self, nombre: &str) -> u8 {
        self.miembro(nombre).map_or(rango_clan::NINGUNO, |m| m.rango)
    }

    fn oficiales(&self) -> usize {
        self.miembros.iter().filter(|m| m.rango == rango_clan::OFICIAL).count()
    }

    pub(super) fn de_la_temporada(&self, t: i32) -> (i32, i32) {
        if self.desafios.0 == t { (self.desafios.1, self.desafios.2) } else { (0, 0) }
    }

    /// El que manda si se va el líder: el oficial más antiguo o, si no hay, el miembro más antiguo.
    fn sucesor(&self, sirve: impl Fn(&Miembro) -> bool) -> Option<String> {
        let de = |r: u8| self.miembros.iter().find(|m| m.rango == r && sirve(m)).map(|m| m.nombre.clone());
        de(rango_clan::OFICIAL).or_else(|| de(rango_clan::MIEMBRO))
    }

    fn nombrar_lider(&mut self, nombre: &str) {
        for m in &mut self.miembros {
            if m.nombre.eq_ignore_ascii_case(nombre) {
                m.rango = rango_clan::LIDER;
            } else if m.rango == rango_clan::LIDER {
                m.rango = rango_clan::MIEMBRO;
            }
        }
    }
}

/// Todos los clanes. Lo que no se guarda se pierde al reiniciar: las invitaciones y los desafíos.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Clanes {
    pub lista: Vec<Clan>,
    pub ultimo: u32,
    /// Desafíos que contaron entre dos clanes: el menor, el mayor, el día y cuántos.
    pub cruces: Vec<(u32, u32, i32, i32)>,
    /// La última temporada que se cerró, para no achicar dos veces el Elo.
    pub temporada: i32,
    /// `(invitado en mayúsculas, clan, cuándo)`.
    #[serde(skip)]
    invitaciones: Vec<(String, u32, u32)>,
    #[serde(skip)]
    pub desafios: Vec<Desafio>,
    /// Sumó puntos y todavía no se guardó.
    #[serde(skip)]
    sucio: bool,
}

impl Clanes {
    pub(super) fn de(&self, nombre: &str) -> Option<&Clan> {
        self.lista.iter().find(|c| c.miembro(nombre).is_some())
    }

    pub(super) fn con(&self, id: u32) -> Option<&Clan> {
        self.lista.iter().find(|c| c.id == id)
    }

    pub(super) fn con_mut(&mut self, id: u32) -> Option<&mut Clan> {
        self.lista.iter_mut().find(|c| c.id == id)
    }

    pub(super) fn llamado(&self, nombre: &str) -> Option<&Clan> {
        self.lista.iter().find(|c| igual(&c.nombre, nombre.trim()))
    }

    fn borrar(&mut self, id: u32) {
        self.lista.retain(|c| c.id != id);
        self.invitaciones.retain(|i| i.1 != id);
        self.desafios.retain(|d| !d.clanes.contains(&id));
        self.cruces.retain(|c| c.0 != id && c.1 != id);
    }

    /// Ya no espera nada de nadie: entró a uno.
    fn olvidar_pedidos(&mut self, nombre: &str) {
        self.invitaciones.retain(|i| !i.0.eq_ignore_ascii_case(nombre));
        for c in &mut self.lista {
            c.pedidos.retain(|p| !p.0.eq_ignore_ascii_case(nombre));
        }
    }
}

/// `Err`: por qué ese nombre no sirve para un clan.
fn nombre_de_clan(n: &str) -> Result<(), String> {
    if !LARGO.contains(&n.chars().count()) || !n.is_ascii() || !ascii_validos(n) || n.contains("  ") || n.trim() != n {
        return Err(format!(
            "El nombre del clan lleva sólo letras sin acentos y espacios, de {} a {}.",
            LARGO.start(),
            LARGO.end()
        ));
    }
    Ok(())
}

/// Lo que se lee en la ventana.
fn reglas(t: &TablaClanes, b: &TablaBandos) -> Vec<String> {
    vec![
        format!(
            "Suman para tu clan: cada muerte que paga de uno de afuera, {}; ganar una arena, {}; una batalla por equipos, {}; un evento o un desafío, {}; y un torneo, {}. Hasta {} por día cada uno.",
            b.muerte, b.arenas, b.equipos, b.evento, b.torneo, b.tope_diario
        ),
        format!(
            "Los desafíos son de {} contra {} a {} contra {} y mueven el Elo de los clanes. Cuentan {} por día contra el mismo clan.",
            t.lado_minimo, t.lado_minimo, t.lado_maximo, t.lado_maximo, t.veces_por_dia
        ),
        format!(
            "El clan que más suma en la temporada les da un título a los que aportaron {} o más.",
            t.minimo_temporada
        ),
    ]
}

impl Battle {
    /// El clan de un personaje.
    pub(super) fn clan_de(&self, nombre: &str) -> Option<&Clan> {
        self.clanes.de(nombre)
    }

    /// 0 si no tiene.
    pub(crate) fn id_de_clan(&self, nombre: &str) -> u32 {
        self.clan_de(nombre).map_or(0, |c| c.id)
    }

    pub(super) fn nombre_de_clan(&self, id: u32) -> String {
        self.clanes.con(id).map_or(String::new(), |c| c.nombre.clone())
    }

    /// Hace cuántos días que no juega.
    fn dias_sin_jugar(&self, m: &Miembro, dia: i32) -> i32 {
        let ultimo = self.jugadores.get(&m.nombre.to_uppercase()).map_or(0, |j| j.registro.ultimo_dia());
        (dia - ultimo.max(m.desde)).max(0)
    }

    /// Los clanes, del que más sumó en la temporada al que menos. `conectado`: si un personaje lo está.
    pub fn tabla_de_clanes(&self, hoy: Fechas, conectado: impl Fn(&str) -> bool) -> Vec<FilaClan> {
        let corto = |n: i32| n.clamp(0, i16::MAX as i32) as i16;
        let mut v: Vec<FilaClan> = self
            .clanes
            .lista
            .iter()
            .map(|c| {
                let (g, p) = c.de_la_temporada(hoy.temporada);
                FilaClan {
                    nombre: c.nombre.clone(),
                    miembros: c.miembros.len().min(255) as u8,
                    conectados: c.miembros.iter().filter(|m| conectado(&m.nombre)).count().min(255) as u8,
                    semana: c.puntos.de_la_semana(hoy.semana),
                    temporada: c.puntos.de_la_temporada(hoy.temporada),
                    elo: c.elo,
                    ganados: corto(g),
                    perdidos: corto(p),
                }
            })
            .collect();
        v.sort_by(|a, b| b.temporada.cmp(&a.temporada).then(b.elo.cmp(&a.elo)).then_with(|| a.nombre.cmp(&b.nombre)));
        v.truncate(EN_LA_TABLA);
        v
    }

    /// El que más sumó en la temporada `t`, si alguno de los suyos llega al mínimo del título.
    pub(super) fn clan_de_la_temporada(&self, t: i32) -> Option<&Clan> {
        let v = self.clanes.lista.iter().filter(|c| c.miembros.iter().any(|m| self.se_lleva_el_titulo(&m.nombre, t)));
        v.max_by(|a, b| {
            let puntos = |c: &Clan| c.puntos.de_la_temporada(t);
            puntos(a).cmp(&puntos(b)).then(a.elo.cmp(&b.elo)).then_with(|| b.id.cmp(&a.id))
        })
    }

    /// ¿Aportó lo que hace falta en la temporada `t`?
    pub(super) fn se_lleva_el_titulo(&self, nombre: &str, t: i32) -> bool {
        let j = self.jugadores.get(&nombre.to_uppercase()).filter(|j| j.en_ranking());
        j.is_some_and(|j| j.clan_aporte.de_la_temporada(t) >= self.datos.clanes.minimo_temporada)
    }
}

impl World {
    // -------------------------------------------------------------- guardar

    pub(super) fn battle_leer_clanes(&mut self) {
        let p = self.paths.save(ARCHIVO);
        let leido = match std::fs::read(&p) {
            Ok(b) => serde_json::from_slice::<Clanes>(&b).map_err(|e| e.to_string()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Clanes::default()),
            Err(e) => Err(e.to_string()),
        };
        let clanes = leido.unwrap_or_else(|e| {
            // Que no se pise al guardar: se puede arreglar a mano.
            let roto = p.with_extension("roto.json");
            let guardado = std::fs::rename(&p, &roto);
            tracing::error!("Clanes del battle: {}: {e}. Se arranca sin clanes; el archivo quedó en {} ({guardado:?})", p.display(), roto.display());
            Clanes::default()
        });
        if let Some(b) = &mut self.battle {
            b.clanes = clanes;
        }
    }

    pub(super) fn battle_guardar_clanes(&mut self) {
        let p = self.paths.save(ARCHIVO);
        let Some(b) = &mut self.battle else { return };
        b.clanes.sucio = false;
        let guardar = || -> std::io::Result<()> {
            if let Some(d) = p.parent() {
                std::fs::create_dir_all(d)?;
            }
            let tmp = p.with_extension("tmp");
            std::fs::write(&tmp, serde_json::to_vec_pretty(&b.clanes)?)?;
            std::fs::rename(&tmp, &p)
        };
        if let Err(e) = guardar() {
            tracing::error!("No se pudo guardar {}: {e}", p.display());
        }
    }

    /// Con cada personaje que se guarda, si algún clan sumó algo.
    pub(super) fn battle_guardar_clanes_si_cambiaron(&mut self) {
        if self.battle.as_ref().is_some_and(|b| b.clanes.sucio) {
            self.battle_guardar_clanes();
        }
    }

    fn battle_registro_clanes(&self, que: &str) {
        self.append_log(REGISTRO, &[format!("{} {que}", self.fecha_hora())]);
    }

    // -------------------------------------------------------------- avisar

    /// Los conectados de un clan.
    pub(super) fn battle_del_clan(&self, id: u32) -> Vec<i16> {
        let Some(c) = self.battle.as_ref().and_then(|b| b.clanes.con(id)) else { return Vec::new() };
        let v = c.miembros.iter().map(|m| self.usuario_conectado(&m.nombre));
        v.filter(|ui| *ui > 0 && self.users[*ui as usize].flags.user_logged).collect()
    }

    /// Un aviso en la consola de los de un clan.
    pub(super) fn battle_al_clan(&mut self, id: u32, texto: &str) {
        for ui in self.battle_del_clan(id) {
            self.write_console_msg(1, ui, texto, font::GUILDMSG);
        }
    }

    /// Lo mismo, sólo al líder y a los oficiales.
    pub(super) fn battle_a_los_oficiales(&mut self, id: u32, texto: &str) {
        for ui in self.battle_del_clan(id) {
            let nombre = &self.users[ui as usize].name;
            let rango = self.battle.as_ref().and_then(|b| b.clanes.con(id)).map_or(0, |c| c.rango(nombre));
            if rango >= rango_clan::OFICIAL {
                self.write_console_msg(1, ui, texto, font::GUILDMSG);
            }
        }
    }

    /// La ventana y el nombre del clan, a todos los de un clan.
    fn battle_refrescar_clan(&mut self, id: u32) {
        for ui in self.battle_del_clan(id) {
            self.battle_avisar_adorno(ui);
        }
        self.battle_ventana_al_clan(id);
    }

    /// Cómo está el clan, a todos los suyos.
    pub(super) fn battle_ventana_al_clan(&mut self, id: u32) {
        for ui in self.battle_del_clan(id) {
            self.battle_mandar_clan(ui, false);
        }
    }

    /// Le cambió algo a uno que puede no estar.
    fn battle_refrescar_a(&mut self, nombre: &str) {
        let ui = self.usuario_conectado(nombre);
        if ui > 0 && self.users[ui as usize].flags.user_logged {
            self.battle_avisar_adorno(ui);
            self.battle_mandar_clan(ui, false);
        }
    }

    fn battle_decirle(&mut self, nombre: &str, texto: &str) {
        let ui = self.usuario_conectado(nombre);
        if ui > 0 && self.users[ui as usize].flags.user_logged {
            self.write_console_msg(1, ui, texto, font::GUILDMSG);
        }
    }

    /// Al que entra: si lo invitaron o hay algo para resolver en su clan.
    pub(super) fn battle_clan_al_entrar(&mut self, ui: i16) {
        let nombre = self.users[ui as usize].name.clone();
        let Some(c) = self.battle.as_ref().and_then(|b| b.clan_de(&nombre)) else { return };
        let (id, manda, piden) = (c.id, c.rango(&nombre) >= rango_clan::OFICIAL, c.pedidos.len());
        if manda && piden > 0 {
            let t = match piden {
                1 => "Uno pidió entrar a tu clan. Con /CLAN ves quién es.".to_string(),
                n => format!("{n} pidieron entrar a tu clan. Con /CLAN ves quiénes son."),
            };
            self.write_console_msg(1, ui, &t, font::GUILDMSG);
        }
        for i in self.battle_del_clan(id) {
            if i != ui {
                self.write_console_msg(1, i, &format!("{nombre}, de tu clan, entró al Battle."), font::GUILDMSG);
            }
        }
    }

    // -------------------------------------------------------------- puntos

    /// `clave` mató o les ganó a `rivales`: suma `n` para su clan si alguno es de afuera. Devuelve lo
    /// que se le cuenta ("3 puntos para tu clan"), o nada si no sumó.
    pub(super) fn battle_sumar_al_clan(&mut self, clave: &str, rivales: &[&str], n: i32) -> Option<String> {
        let hoy = self.battle_fechas();
        let b = self.battle.as_mut()?;
        let id = b.clan_de(clave)?.id;
        if rivales.iter().all(|r| b.clan_de(r).is_some_and(|c| c.id == id)) {
            return None;
        }
        let tope = b.datos.bandos.tope_diario;
        let j = b.jugadores.get_mut(clave).filter(|j| !j.congelado)?;
        let entro = j.clan_aporte.sumar(hoy, n, tope);
        if entro <= 0 {
            return None;
        }
        b.clanes.sucio = true;
        b.clanes.con_mut(id)?.puntos.sumar(hoy, entro, i32::MAX);
        Some(if entro == 1 { "1 punto para tu clan".into() } else { format!("{entro} puntos para tu clan") })
    }

    /// Terminó la semana: se cuenta cuál fue el mejor, y al líder que dejó de jugar lo reemplaza otro.
    pub(super) fn battle_cerrar_clanes(&mut self, semana: i32) {
        let dia = self.battle_dia();
        let Some(b) = &mut self.battle else { return };
        let puntos = |c: &Clan| c.puntos.de_la_semana(semana);
        let mejor = b.clanes.lista.iter().filter(|c| puntos(c) > 0).max_by(|x, y| puntos(x).cmp(&puntos(y)).then(y.id.cmp(&x.id)));
        let mejor = mejor.map(|c| format!("el clan de la semana es {}, con {} puntos", c.nombre, miles(puntos(c))));
        let limite = b.datos.clanes.lider_ausente_dias;
        let cambios: Vec<(u32, String, String)> = b
            .clanes
            .lista
            .iter()
            .filter_map(|c| {
                let lider = c.miembros.iter().find(|m| m.rango == rango_clan::LIDER)?;
                let otro = c.sucesor(|m| b.dias_sin_jugar(m, dia) < limite)?;
                (b.dias_sin_jugar(lider, dia) >= limite).then(|| (c.id, lider.nombre.clone(), otro))
            })
            .collect();
        for (id, _, otro) in &cambios {
            if let Some(c) = b.clanes.con_mut(*id) {
                c.nombrar_lider(otro);
            }
        }
        for c in &mut b.clanes.lista {
            c.pedidos.retain(|p| dia - p.1 < PEDIDO_DIAS);
        }
        b.clanes.cruces.retain(|c| c.2 >= dia);
        self.battle_guardar_clanes();
        if let Some(m) = mejor {
            self.battle_anunciar(&format!("{m}."));
            self.battle_registro_clanes(&format!("semana {semana}: {m}"));
        }
        for (id, antes, otro) in cambios {
            self.battle_al_clan(id, &format!("{antes} hace mucho que no juega: ahora el líder del clan es {otro}."));
            self.battle_registro_clanes(&format!("{}: {otro} reemplaza a {antes}, que no juega", self.battle_nombre_clan(id)));
            self.battle_refrescar_clan(id);
        }
    }

    /// Terminó la temporada `t`: el logro para el mejor, y todos arrancan más cerca unos de otros.
    pub(super) fn battle_clanes_temporada(&mut self, campeon: Option<u32>, t: i32) {
        let Some(b) = &mut self.battle else { return };
        if std::mem::replace(&mut b.clanes.temporada, t) >= t {
            return;
        }
        let inicial = b.datos.salas.elo_inicial;
        for c in &mut b.clanes.lista {
            c.elo = (c.elo + inicial) / 2;
            let logro = titulo_de_temporada(t);
            if Some(c.id) == campeon && !c.logros.contains(&logro) {
                c.logros.push(logro);
            }
        }
        self.battle_guardar_clanes();
    }

    fn battle_nombre_clan(&self, id: u32) -> String {
        self.battle.as_ref().map_or(String::new(), |b| b.nombre_de_clan(id))
    }

    // -------------------------------------------------------------- comandos

    /// `/CLAN ...`. Sin nada abre la ventana, y con `VER` la actualiza.
    pub(crate) fn battle_comando_clan(&mut self, ui: i16, args: &str) {
        let u = &self.users[ui as usize];
        if !u.cliente_nuevo || u.cliente_nuevo_version < VERSION_BATTLE_CLAN {
            let m = "Para usar los clanes cerrá el juego y volvé a abrirlo: se actualiza solo.";
            self.write_console_msg(1, ui, m, font::INFO);
            return;
        }
        let args = args.trim();
        let (que, resto) = args.split_once(char::is_whitespace).unwrap_or((args, ""));
        let resto = resto.trim();
        let r = match que.to_uppercase().as_str() {
            "" => return self.battle_mandar_clan(ui, true),
            "VER" => return self.battle_mandar_clan(ui, false),
            "FUNDAR" => self.battle_fundar_clan(ui, resto),
            "INVITAR" => self.battle_invitar(ui, resto),
            "ENTRAR" => self.battle_entrar_al_clan(ui, resto),
            "NOENTRAR" => self.battle_rechazar_invitacion(ui, resto),
            "ACEPTAR" => self.battle_resolver_pedido(ui, resto, true),
            "RECHAZAR" => self.battle_resolver_pedido(ui, resto, false),
            "SALIR" => self.battle_salir_del_clan(ui),
            "ECHAR" => self.battle_echar_del_clan(ui, resto),
            "OFICIAL" => self.battle_nombrar_oficial(ui, resto),
            "LIDER" | "LÍDER" => self.battle_ceder_clan(ui, resto),
            "DISOLVER" => self.battle_disolver_clan(ui, quitar_palabra(resto, "SI").is_some()),
            "DESAFIAR" => self.battle_desafiar(ui, resto),
            "DESAFIO" | "DESAFÍO" => self.battle_responder_desafio(ui, resto),
            "PELEAR" => self.battle_anotar_en_desafio(ui),
            "NOPELEAR" => self.battle_borrar_de_desafio(ui),
            _ => Err("No entendí. Con /CLAN se abre la ventana de clanes, y desde ahí se hace todo.".into()),
        };
        let (m, f) = match r {
            Ok(m) => (m, font::GUILDMSG),
            Err(m) => (m, font::INFO),
        };
        if !m.is_empty() {
            self.write_console_msg(1, ui, &m, f);
        }
        self.battle_mandar_clan(ui, false);
    }

    /// El clan de `ui`: cuál es y su rango. `Err` si no tiene o no llega a `minimo`.
    pub(super) fn battle_mi_clan(&self, ui: i16, minimo: u8) -> Result<(u32, u8), String> {
        let nombre = &self.users[ui as usize].name;
        let c = self.battle.as_ref().and_then(|b| b.clan_de(nombre)).ok_or("No estás en ningún clan.")?;
        match c.rango(nombre) {
            r if r >= minimo => Ok((c.id, r)),
            _ if minimo == rango_clan::LIDER => Err("Eso lo hace sólo el líder del clan.".into()),
            _ => Err("Eso lo hacen el líder y los oficiales del clan.".into()),
        }
    }

    /// Lo que no se puede hacer con un personaje que no es de ningún jugador.
    fn battle_sin_clan(&self, ui: i16) -> Result<(), String> {
        let nombre = &self.users[ui as usize].name;
        if self.es_gm(ui) {
            return Err("Los GMs no entran en clanes.".into());
        }
        if let Some(c) = self.battle.as_ref().and_then(|b| b.clan_de(nombre)) {
            return Err(format!("Ya sos de {}: primero tenés que salir.", c.nombre));
        }
        Ok(())
    }

    fn battle_fundar_clan(&mut self, ui: i16, nombre: &str) -> Result<String, String> {
        let hoy = self.battle_fechas();
        self.battle_sin_clan(ui)?;
        nombre_de_clan(nombre)?;
        let (quien, tengo) = (self.users[ui as usize].name.clone(), self.users[ui as usize].stats.gld);
        if self.users[ui as usize].flags.comerciando || self.battle_partida_de(ui).is_some() {
            return Err("Ahora no: primero terminá lo que estás haciendo.".into());
        }
        let Some(b) = &mut self.battle else { return Err(String::new()) };
        let precio = b.datos.clanes.precio;
        if b.clanes.llamado(nombre).is_some() {
            return Err("Ya hay un clan con ese nombre.".into());
        }
        if tengo < precio {
            return Err(format!("No te alcanzan las monedas: fundar un clan sale {} y tenés {}.", miles(precio), miles(tengo)));
        }
        b.clanes.olvidar_pedidos(&quien);
        b.clanes.ultimo += 1;
        let (id, elo) = (b.clanes.ultimo, b.datos.salas.elo_inicial);
        b.clanes.lista.push(Clan {
            id,
            nombre: nombre.to_string(),
            fundado: hoy.dia,
            miembros: vec![Miembro { nombre: quien.clone(), rango: rango_clan::LIDER, desde: hoy.dia }],
            elo,
            ..Default::default()
        });
        b.jugador(&quien).clan_aporte.vaciar();
        self.battle_guardar_clanes();
        self.battle_pagar(ui, precio, &format!("fundó el clan {nombre}"));
        self.battle_registro_clanes(&format!("{quien} fundó {nombre}"));
        self.battle_anunciar(&format!("{quien} fundó el clan {nombre}."));
        self.battle_avisar_adorno(ui);
        Ok(format!("Fundaste {nombre}. Desde la ventana de clanes podés invitar gente y desafiar a otros."))
    }

    fn battle_hay_lugar(&self, id: u32) -> Result<(), String> {
        let Some(b) = &self.battle else { return Err(String::new()) };
        let maximo = b.datos.clanes.miembros;
        if b.clanes.con(id).is_some_and(|c| c.miembros.len() >= maximo) {
            return Err(format!("El clan está completo: entran {maximo}."));
        }
        Ok(())
    }

    /// `/CLAN INVITAR nick`. Si ese ya había pedido entrar, entra.
    fn battle_invitar(&mut self, ui: i16, nick: &str) -> Result<String, String> {
        let (id, _) = self.battle_mi_clan(ui, rango_clan::OFICIAL)?;
        let nick = nick.replace('+', " ");
        if nick.is_empty() {
            return Err("Va así: /CLAN INVITAR nombre.".into());
        }
        if self.battle.as_ref().and_then(|b| b.clanes.con(id)).is_some_and(|c| c.pedidos.iter().any(|p| igual(&p.0, &nick))) {
            return self.battle_resolver_pedido(ui, &nick, true);
        }
        self.battle_hay_lugar(id)?;
        let otro = self.usuario_conectado(&nick);
        if otro <= 0 || !self.users[otro as usize].flags.user_logged {
            return Err(format!("{nick} no está conectado. Puede pedir entrar desde la ventana de clanes."));
        }
        let nick = self.users[otro as usize].name.clone();
        if self.es_gm(otro) {
            return Err("Los GMs no entran en clanes.".into());
        }
        if let Some(c) = self.battle.as_ref().and_then(|b| b.clan_de(&nick)) {
            return Err(if c.id == id { format!("{nick} ya es del clan.") } else { format!("{nick} ya tiene clan.") });
        }
        let ahora = self.get_tick_count();
        let quien = self.users[ui as usize].name.clone();
        let clan = self.battle_nombre_clan(id);
        let Some(b) = &mut self.battle else { return Err(String::new()) };
        let clave = nick.to_uppercase();
        b.clanes.invitaciones.retain(|i| ahora.wrapping_sub(i.2) < INVITACION_MS);
        if b.clanes.invitaciones.iter().any(|i| i.0 == clave && i.1 == id) {
            return Err(format!("{nick} ya tiene una invitación de tu clan."));
        }
        b.clanes.invitaciones.push((clave, id, ahora));
        self.write_console_msg(1, otro, &format!("{quien} te invita a su clan, {clan}. Con /CLAN ves la invitación; dura 10 minutos."), font::GUILDMSG);
        self.battle_mandar_clan(otro, false);
        Ok(format!("Invitaste a {nick}."))
    }

    /// `/CLAN ENTRAR nombre`: acepta la invitación de ese clan o, si no tiene, pide entrar.
    fn battle_entrar_al_clan(&mut self, ui: i16, clan: &str) -> Result<String, String> {
        self.battle_sin_clan(ui)?;
        let (ahora, dia) = (self.get_tick_count(), self.battle_dia());
        let quien = self.users[ui as usize].name.clone();
        let clave = quien.to_uppercase();
        let Some(b) = &mut self.battle else { return Err(String::new()) };
        let id = b.clanes.llamado(clan).map(|c| c.id).ok_or("No hay ningún clan con ese nombre.")?;
        let invitado = b.clanes.invitaciones.iter().any(|i| i.0 == clave && i.1 == id && ahora.wrapping_sub(i.2) < INVITACION_MS);
        self.battle_hay_lugar(id)?;
        if invitado {
            self.battle_sumar_miembro(id, &quien);
            return Ok(String::new());
        }
        let Some(b) = &mut self.battle else { return Err(String::new()) };
        // Se pide de a uno.
        b.clanes.lista.iter_mut().filter(|c| c.id != id).for_each(|c| c.pedidos.retain(|p| !igual(&p.0, &quien)));
        let Some(c) = b.clanes.con_mut(id) else { return Err(String::new()) };
        c.pedidos.retain(|p| dia - p.1 < PEDIDO_DIAS);
        if c.pedidos.iter().any(|p| igual(&p.0, &quien)) {
            return Err(format!("Ya le pediste entrar a {}: falta que te acepten.", c.nombre));
        }
        if c.pedidos.len() >= PEDIDOS {
            return Err(format!("{} ya tiene muchos pedidos sin contestar. Probá más tarde.", c.nombre));
        }
        c.pedidos.push((quien.clone(), dia));
        let clan = c.nombre.clone();
        self.battle_guardar_clanes();
        self.battle_a_los_oficiales(id, &format!("{quien} pide entrar al clan. Con /CLAN lo aceptás o no."));
        Ok(format!("Le pediste entrar a {clan}. Cuando te acepten, entrás aunque no estés conectado."))
    }

    fn battle_rechazar_invitacion(&mut self, ui: i16, clan: &str) -> Result<String, String> {
        let quien = self.users[ui as usize].name.clone();
        let Some(b) = &mut self.battle else { return Err(String::new()) };
        let c = b.clanes.llamado(clan).ok_or("No hay ningún clan con ese nombre.")?;
        let (id, nombre) = (c.id, c.nombre.clone());
        let antes = b.clanes.invitaciones.len();
        b.clanes.invitaciones.retain(|i| i.1 != id || !igual(&i.0, &quien));
        let invitado = antes != b.clanes.invitaciones.len();
        let Some(c) = b.clanes.con_mut(id) else { return Err(String::new()) };
        let pedidos = c.pedidos.len();
        c.pedidos.retain(|p| !igual(&p.0, &quien));
        if pedidos != c.pedidos.len() {
            self.battle_guardar_clanes();
            return Ok(format!("Ya no le pedís entrar a {nombre}."));
        }
        if !invitado {
            return Err(format!("No tenés ninguna invitación de {nombre}."));
        }
        self.battle_a_los_oficiales(id, &format!("{quien} no aceptó la invitación al clan."));
        Ok(format!("Rechazaste la invitación de {nombre}."))
    }

    /// `/CLAN ACEPTAR nick` y `/CLAN RECHAZAR nick`: el que pidió entrar puede no estar conectado.
    fn battle_resolver_pedido(&mut self, ui: i16, nick: &str, entra: bool) -> Result<String, String> {
        let (id, _) = self.battle_mi_clan(ui, rango_clan::OFICIAL)?;
        let nick = nick.replace('+', " ");
        let Some(b) = &mut self.battle else { return Err(String::new()) };
        let Some(c) = b.clanes.con_mut(id) else { return Err(String::new()) };
        let Some(quien) = c.pedidos.iter().find(|p| igual(&p.0, &nick)).map(|p| p.0.clone()) else {
            return Err(format!("{nick} no pidió entrar al clan."));
        };
        let clan = c.nombre.clone();
        if !entra {
            c.pedidos.retain(|p| p.0 != quien);
            self.battle_guardar_clanes();
            self.battle_decirle(&quien, &format!("{clan} no aceptó tu pedido para entrar."));
            self.battle_refrescar_a(&quien);
            return Ok(format!("Rechazaste a {quien}."));
        }
        // Mientras esperaba pudo entrar a otro, pero ahí se le borran los pedidos.
        self.battle_hay_lugar(id)?;
        self.battle_sumar_miembro(id, &quien);
        Ok(String::new())
    }

    /// Entró al clan, esté conectado o no.
    fn battle_sumar_miembro(&mut self, id: u32, nombre: &str) {
        let dia = self.battle_dia();
        let Some(b) = &mut self.battle else { return };
        b.clanes.olvidar_pedidos(nombre);
        let Some(c) = b.clanes.con_mut(id) else { return };
        c.miembros.push(Miembro { nombre: nombre.to_string(), rango: rango_clan::MIEMBRO, desde: dia });
        let clan = c.nombre.clone();
        // Lo que sumó para otro clan queda en el otro.
        b.jugador(nombre).clan_aporte.vaciar();
        self.battle_guardar_clanes();
        self.battle_guardar_de(nombre);
        self.battle_al_clan(id, &format!("{nombre} entró a {clan}."));
        self.battle_registro_clanes(&format!("{nombre} entró a {clan}"));
        self.battle_refrescar_clan(id);
    }

    /// `nombre` deja su clan. Si era el líder, sigue otro, y si no queda nadie, se termina el clan.
    fn battle_sacar_miembro(&mut self, nombre: &str) {
        let Some(b) = &mut self.battle else { return };
        let Some(id) = b.clan_de(nombre).map(|c| c.id) else { return };
        let clave = nombre.to_uppercase();
        for d in b.clanes.desafios.iter_mut() {
            d.anotados.iter_mut().for_each(|l| l.retain(|n| *n != clave));
        }
        let Some(c) = b.clanes.con_mut(id) else { return };
        let era_lider = c.rango(nombre) == rango_clan::LIDER;
        c.miembros.retain(|m| !m.nombre.eq_ignore_ascii_case(nombre));
        let sigue = if era_lider { c.sucesor(|_| true) } else { None };
        if let Some(n) = &sigue {
            c.nombrar_lider(n);
        }
        let (clan, vacio) = (c.nombre.clone(), c.miembros.is_empty());
        if vacio {
            b.clanes.borrar(id);
        }
        self.battle_guardar_clanes();
        self.battle_refrescar_a(nombre);
        if vacio {
            self.battle_registro_clanes(&format!("{nombre} salió de {clan}, que quedó vacío y se terminó"));
            return;
        }
        self.battle_registro_clanes(&format!("{nombre} salió de {clan}"));
        if let Some(n) = sigue {
            self.battle_al_clan(id, &format!("El nuevo líder del clan es {n}."));
            self.battle_registro_clanes(&format!("{clan}: {n} es el líder"));
        }
        self.battle_refrescar_clan(id);
    }

    /// Está jugando un desafío de clanes, y si se va lo deja a medias.
    fn battle_en_desafio(&self, nombre: &str) -> bool {
        let Some(b) = &self.battle else { return false };
        b.partidas.iter().any(|p| p.clanes.is_some() && p.miembro(&nombre.to_uppercase()).is_some_and(|m| !m.se_fue))
    }

    fn battle_salir_del_clan(&mut self, ui: i16) -> Result<String, String> {
        let (id, _) = self.battle_mi_clan(ui, rango_clan::MIEMBRO)?;
        let nombre = self.users[ui as usize].name.clone();
        if self.battle_en_desafio(&nombre) {
            return Err("Estás jugando un desafío de tu clan: esperá a que termine.".into());
        }
        let clan = self.battle_nombre_clan(id);
        self.battle_sacar_miembro(&nombre);
        self.battle_al_clan(id, &format!("{nombre} salió del clan."));
        Ok(format!("Saliste de {clan}."))
    }

    fn battle_echar_del_clan(&mut self, ui: i16, nick: &str) -> Result<String, String> {
        let (id, rango) = self.battle_mi_clan(ui, rango_clan::OFICIAL)?;
        let otro = self.battle_miembro(id, nick)?;
        let quien = self.users[ui as usize].name.clone();
        if igual(&otro.nombre, &quien) {
            return Err("Para irte vos, usá Salir.".into());
        }
        if otro.rango >= rango {
            return Err(format!("{} tiene tu mismo rango o más.", otro.nombre));
        }
        if self.battle_en_desafio(&otro.nombre) {
            return Err(format!("{} está jugando un desafío del clan: esperá a que termine.", otro.nombre));
        }
        let clan = self.battle_nombre_clan(id);
        self.battle_sacar_miembro(&otro.nombre);
        self.battle_decirle(&otro.nombre, &format!("{quien} te sacó de {clan}."));
        self.battle_al_clan(id, &format!("{quien} sacó del clan a {}.", otro.nombre));
        self.battle_registro_clanes(&format!("{quien} sacó de {clan} a {}", otro.nombre));
        Ok(String::new())
    }

    fn battle_miembro(&self, id: u32, nick: &str) -> Result<Miembro, String> {
        let nick = nick.replace('+', " ");
        let c = self.battle.as_ref().and_then(|b| b.clanes.con(id));
        c.and_then(|c| c.miembro(&nick)).cloned().ok_or_else(|| format!("{nick} no es de tu clan."))
    }

    /// `/CLAN OFICIAL nick`: lo nombra o, si ya era, deja de serlo.
    fn battle_nombrar_oficial(&mut self, ui: i16, nick: &str) -> Result<String, String> {
        let (id, _) = self.battle_mi_clan(ui, rango_clan::LIDER)?;
        let otro = self.battle_miembro(id, nick)?;
        let Some(b) = &mut self.battle else { return Err(String::new()) };
        let maximo = b.datos.clanes.oficiales;
        let Some(c) = b.clanes.con_mut(id) else { return Err(String::new()) };
        let (rango, que) = match otro.rango {
            rango_clan::LIDER => return Err("Sos el líder.".into()),
            rango_clan::OFICIAL => (rango_clan::MIEMBRO, "ya no es oficial del clan"),
            _ if c.oficiales() >= maximo => return Err(format!("El clan ya tiene {maximo} oficiales.")),
            _ => (rango_clan::OFICIAL, "es oficial del clan: puede invitar, aceptar, echar y desafiar"),
        };
        if let Some(m) = c.miembro_mut(&otro.nombre) {
            m.rango = rango;
        }
        self.battle_guardar_clanes();
        self.battle_al_clan(id, &format!("{} {que}.", otro.nombre));
        self.battle_registro_clanes(&format!("{}: {} {que}", self.battle_nombre_clan(id), otro.nombre));
        self.battle_refrescar_clan(id);
        Ok(String::new())
    }

    /// `/CLAN LIDER nick`: le deja el lugar y queda de oficial, si hay lugar.
    fn battle_ceder_clan(&mut self, ui: i16, nick: &str) -> Result<String, String> {
        let (id, _) = self.battle_mi_clan(ui, rango_clan::LIDER)?;
        let otro = self.battle_miembro(id, nick)?;
        let quien = self.users[ui as usize].name.clone();
        if igual(&otro.nombre, &quien) {
            return Err("Ya sos el líder.".into());
        }
        let Some(b) = &mut self.battle else { return Err(String::new()) };
        let maximo = b.datos.clanes.oficiales;
        let Some(c) = b.clanes.con_mut(id) else { return Err(String::new()) };
        c.nombrar_lider(&otro.nombre);
        if c.oficiales() < maximo {
            if let Some(m) = c.miembro_mut(&quien) {
                m.rango = rango_clan::OFICIAL;
            }
        }
        self.battle_guardar_clanes();
        self.battle_al_clan(id, &format!("{quien} le dejó el mando a {}: es el nuevo líder del clan.", otro.nombre));
        self.battle_registro_clanes(&format!("{}: {quien} le dejó el mando a {}", self.battle_nombre_clan(id), otro.nombre));
        self.battle_refrescar_clan(id);
        Ok(String::new())
    }

    fn battle_disolver_clan(&mut self, ui: i16, seguro: bool) -> Result<String, String> {
        let (id, _) = self.battle_mi_clan(ui, rango_clan::LIDER)?;
        let clan = self.battle_nombre_clan(id);
        if !seguro {
            return Err(format!("Esto termina {clan} para todos y no se puede deshacer. Si estás seguro: /CLAN DISOLVER SI."));
        }
        let quien = self.users[ui as usize].name.clone();
        self.battle_terminar_clan(id, &format!("{quien} terminó el clan {clan}."))?;
        Ok(String::new())
    }

    /// Se termina el clan `id`. `aviso` es lo que leen los que eran de él.
    fn battle_terminar_clan(&mut self, id: u32, aviso: &str) -> Result<(), String> {
        let Some(b) = &mut self.battle else { return Err(String::new()) };
        if b.partidas.iter().any(|p| p.clanes.as_ref().is_some_and(|c| c.iter().any(|x| x.0 == id))) {
            return Err("El clan está jugando un desafío: esperá a que termine.".into());
        }
        let d = b.clanes.desafios.iter().find(|d| d.clanes.contains(&id)).map(|d| d.clanes);
        let rival = d.map(|d| d[usize::from(d[0] == id)]);
        let suyos = self.battle_del_clan(id);
        self.battle_al_clan(id, aviso);
        self.battle_registro_clanes(aviso);
        if let Some(b) = &mut self.battle {
            b.clanes.borrar(id);
        }
        self.battle_guardar_clanes();
        if let Some(r) = rival {
            self.battle_al_clan(r, "El otro clan ya no existe: no hay desafío.");
            self.battle_ventana_al_clan(r);
        }
        for ui in suyos {
            self.battle_avisar_adorno(ui);
            self.battle_mandar_clan(ui, false);
        }
        Ok(())
    }

    /// El personaje ya no existe.
    pub(super) fn battle_clan_borrado(&mut self, nombre: &str) {
        self.battle_sacar_miembro(nombre);
        if let Some(b) = &mut self.battle {
            b.clanes.olvidar_pedidos(nombre);
        }
    }

    /// `viejo` ahora se llama `nuevo`.
    pub(super) fn battle_clan_renombrar(&mut self, viejo: &str, nuevo: &str) {
        let Some(b) = &mut self.battle else { return };
        let mut cambio = false;
        for c in &mut b.clanes.lista {
            let suyos = c.miembros.iter_mut().map(|m| &mut m.nombre).chain(c.pedidos.iter_mut().map(|p| &mut p.0));
            for n in suyos.filter(|n| n.eq_ignore_ascii_case(viejo)) {
                *n = nuevo.to_string();
                cambio = true;
            }
        }
        let (viejo, nuevo) = (viejo.to_uppercase(), nuevo.to_uppercase());
        let anotados = b.clanes.desafios.iter_mut().flat_map(|d| &mut d.anotados).flatten();
        for n in anotados.chain(b.clanes.invitaciones.iter_mut().map(|i| &mut i.0)).filter(|n| **n == viejo) {
            n.clone_from(&nuevo);
        }
        if cambio {
            self.battle_guardar_clanes();
        }
    }

    /// `/CMSG` y la tecla de hablarle al clan.
    pub(super) fn battle_hablar_al_clan(&mut self, ui: i16, chat: &str) {
        let Ok((id, _)) = self.battle_mi_clan(ui, rango_clan::MIEMBRO) else {
            self.write_console_msg(1, ui, "No estás en ningún clan.", font::INFO);
            return;
        };
        if chat.trim().is_empty() {
            return;
        }
        let p = ServerPacket::GuildChat { chat: format!("{}> {chat}", self.users[ui as usize].name) };
        for i in self.battle_del_clan(id) {
            self.write(i, &p);
        }
    }

    /// `/ONLINECLAN`.
    pub(super) fn battle_clan_conectados(&mut self, ui: i16) {
        let m = match self.battle_mi_clan(ui, rango_clan::MIEMBRO) {
            Ok((id, _)) => {
                let v: Vec<&str> = self.battle_del_clan(id).iter().map(|i| self.users[*i as usize].name.as_str()).collect();
                format!("Conectados de tu clan: {}.", v.join(", "))
            }
            Err(m) => m,
        };
        self.write_console_msg(1, ui, &m, font::GUILDMSG);
    }

    // -------------------------------------------------------------- la ventana

    pub(super) fn battle_mandar_clan(&mut self, ui: i16, abrir: bool) {
        let (hoy, ahora) = (self.battle_fechas(), self.get_tick_count());
        let nombre = self.users[ui as usize].name.clone();
        let conectado = |n: &str| {
            let i = self.usuario_conectado(n);
            i > 0 && self.users[i as usize].flags.user_logged
        };
        let Some(b) = &self.battle else { return };
        let t = &b.datos.clanes;
        let mio = b.clan_de(&nombre);
        let rango = mio.map_or(rango_clan::NINGUNO, |c| c.rango(&nombre));
        let miembro = |m: &Miembro| {
            let j = b.jugadores.get(&m.nombre.to_uppercase());
            MiembroClan {
                nombre: m.nombre.clone(),
                clase: j.map_or(0, |j| j.ficha.clase),
                rango: m.rango,
                conectado: conectado(&m.nombre),
                semana: j.map_or(0, |j| j.clan_aporte.de_la_semana(hoy.semana)),
                temporada: j.map_or(0, |j| j.clan_aporte.de_la_temporada(hoy.temporada)),
                dias: b.dias_sin_jugar(m, hoy.dia).min(i16::MAX as i32) as i16,
            }
        };
        let mut miembros: Vec<MiembroClan> = mio.map_or(Vec::new(), |c| c.miembros.iter().map(miembro).collect());
        miembros.sort_by(|a, b| b.rango.cmp(&a.rango).then(b.temporada.cmp(&a.temporada)));
        let invito = |i: &&(String, u32, u32)| igual(&i.0, &nombre) && ahora.wrapping_sub(i.2) < INVITACION_MS;
        let pedido = b.clanes.lista.iter().find(|c| c.pedidos.iter().any(|p| igual(&p.0, &nombre)));
        let p = PaqueteExtra::BattleClan {
            abrir,
            propio: mio.map_or(String::new(), |c| c.nombre.clone()),
            rango,
            logros: mio.map_or(Vec::new(), |c| c.logros.clone()),
            miembros,
            pedidos: mio
                .filter(|_| rango >= rango_clan::OFICIAL)
                .map_or(Vec::new(), |c| c.pedidos.iter().map(|p| p.0.clone()).collect()),
            invitaciones: b.clanes.invitaciones.iter().filter(invito).map(|i| b.nombre_de_clan(i.1)).collect(),
            pedido: pedido.map_or(String::new(), |c| c.nombre.clone()),
            desafio: mio.map_or_else(Default::default, |c| b.desafio_para(c.id, &nombre, ahora)),
            tabla: b.tabla_de_clanes(hoy, conectado),
            precio: t.precio,
            maximo: t.miembros.min(255) as u8,
            lados: [t.lado_minimo.min(255) as u8, t.lado_maximo.min(255) as u8],
            reglas: reglas(t, &b.datos.bandos),
        };
        self.battle_extra(ui, &p);
    }

    // -------------------------------------------------------------- GMs

    /// `/BATTLE CLAN nombre`, `/BATTLE CLAN NOMBRE viejo nuevo` y `/BATTLE CLAN DISOLVER nombre`. Los
    /// nombres van con `+` en lugar de espacios. `puede`: si su rango deja cambiar algo.
    pub(super) fn battle_gm_clan(&mut self, args: &[&str], puede: bool, gm: &str) -> String {
        const VA_ASI: &str =
            "Va así: /BATTLE CLAN Los+Halcones para verlo, /BATTLE CLAN NOMBRE Los+Halcones Nombre+Nuevo, o /BATTLE CLAN DISOLVER Los+Halcones.";
        let hoy = self.battle_fechas();
        let v: Vec<String> = args.iter().map(|x| x.replace('+', " ")).collect();
        let (que, clan) = match &v[..] {
            [n] => ("", n),
            [q, n, ..] => (q.as_str(), n),
            [] => return VA_ASI.into(),
        };
        let Some(b) = &mut self.battle else { return String::new() };
        let Some((id, clan)) = b.clanes.llamado(clan).map(|c| (c.id, c.nombre.clone())) else {
            return format!("No hay ningún clan que se llame {clan}. {VA_ASI}");
        };
        if !que.is_empty() && !puede {
            return "Para cambiar un clan hay que ser Dios.".into();
        }
        match (que.to_uppercase().as_str(), v.get(2)) {
            ("", _) => {
                let Some(c) = b.clanes.con(id) else { return String::new() };
                let (g, p) = c.de_la_temporada(hoy.temporada);
                let quienes: Vec<String> = c
                    .miembros
                    .iter()
                    .map(|m| match m.rango {
                        rango_clan::LIDER => format!("{} (líder)", m.nombre),
                        rango_clan::OFICIAL => format!("{} (oficial)", m.nombre),
                        _ => m.nombre.clone(),
                    })
                    .collect();
                format!(
                    "{clan}: fundado el {}, Elo {}, {} puntos en la temporada, {g} desafíos ganados y {p} perdidos. {} miembros: {}.",
                    super::temporada::fecha(c.fundado),
                    miles(c.elo),
                    miles(c.puntos.de_la_temporada(hoy.temporada)),
                    c.miembros.len(),
                    quienes.join(", ")
                )
            }
            ("NOMBRE", Some(nuevo)) => {
                if let Err(m) = nombre_de_clan(nuevo) {
                    return m;
                }
                if b.clanes.llamado(nuevo).is_some_and(|c| c.id != id) {
                    return "Ya hay un clan con ese nombre.".into();
                }
                if let Some(c) = b.clanes.con_mut(id) {
                    c.nombre.clone_from(nuevo);
                }
                self.battle_guardar_clanes();
                self.battle_log_gm(gm, &format!("le cambió el nombre al clan {clan}: {nuevo}"));
                self.battle_al_clan(id, &format!("Un GM le cambió el nombre al clan: ahora es {nuevo}."));
                self.battle_refrescar_clan(id);
                format!("{clan} ahora se llama {nuevo}.")
            }
            ("DISOLVER", _) => match self.battle_terminar_clan(id, &format!("Un GM terminó el clan {clan}.")) {
                Ok(()) => {
                    self.battle_log_gm(gm, &format!("terminó el clan {clan}"));
                    format!("Terminaste el clan {clan}.")
                }
                Err(m) => m,
            },
            _ => VA_ASI.into(),
        }
    }
}

/// El título del mejor clan de la temporada `t`, para el clan y para los suyos.
pub(super) fn titulo_de_temporada(t: i32) -> String {
    format!("Mejor clan T{t}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clan(id: u32, nombre: &str, quienes: &[(&str, u8)]) -> Clan {
        let miembros = quienes.iter().map(|(n, r)| Miembro { nombre: n.to_string(), rango: *r, desde: 0 }).collect();
        Clan { id, nombre: nombre.into(), miembros, ..Default::default() }
    }

    #[test]
    fn nombres() {
        for n in ["Los Halcones", "Abc", "Guardianes del Alba"] {
            assert!(nombre_de_clan(n).is_ok(), "{n}");
        }
        for n in ["", "Ab", "Los  Halcones", " Halcones", "Halcones ", "Ñandúes", "Clan <x>", "Halcones1", "Un nombre larguísimo de más"] {
            assert!(nombre_de_clan(n).is_err(), "{n}");
        }
    }

    #[test]
    fn sigue_otro() {
        use rango_clan::*;
        let mut c = clan(1, "Uno", &[("Ana", LIDER), ("Beto", MIEMBRO), ("Carla", OFICIAL), ("Dani", OFICIAL)]);
        assert_eq!(c.sucesor(|_| true).as_deref(), Some("Carla"), "el oficial más antiguo");
        assert_eq!(c.sucesor(|m| m.nombre != "Carla").as_deref(), Some("Dani"));
        assert_eq!(c.sucesor(|m| m.rango == MIEMBRO).as_deref(), Some("Beto"));
        c.nombrar_lider("DANI");
        assert_eq!(["Ana", "beto", "Carla", "Dani", "Otro"].map(|n| c.rango(n)), [MIEMBRO, MIEMBRO, OFICIAL, LIDER, NINGUNO]);
        assert_eq!(clan(2, "Dos", &[("Ana", LIDER)]).sucesor(|_| true), None);
    }

    #[test]
    fn se_guarda_sin_lo_de_paso() {
        let mut c = Clanes { lista: vec![clan(7, "Uno", &[("Ana", 3)]), clan(8, "Dos", &[("Beto", 3)])], ultimo: 8, ..Default::default() };
        c.lista[0].puntos.sumar(Fechas::del_dia(20_808, 1), 40, i32::MAX);
        c.lista[1].pedidos.push(("Carla".into(), 20_808));
        c.invitaciones.push(("CARLA".into(), 7, 1));
        c.cruces.push((7, 8, 20_808, 1));
        let leido: Clanes = serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
        assert_eq!((&leido.lista, leido.ultimo, &leido.cruces), (&c.lista, 8, &c.cruces));
        assert!(leido.invitaciones.is_empty());
        // Un archivo de una versión anterior, al que le falta algo.
        let viejo: Clanes = serde_json::from_str(r#"{"lista":[{"id":3,"nombre":"Tres"}]}"#).unwrap();
        assert_eq!((viejo.lista[0].id, viejo.lista[0].miembros.len()), (3, 0));
        assert_eq!(c.de("ana").map(|c| c.id), Some(7));
        assert_eq!((c.llamado("dos").map(|c| c.id), c.llamado("nada").map(|c| c.id)), (Some(8), None));
        c.olvidar_pedidos("Carla");
        assert!(c.invitaciones.is_empty() && c.lista[1].pedidos.is_empty());
        c.borrar(7);
        assert!(c.de("Ana").is_none() && c.cruces.is_empty());
    }
}

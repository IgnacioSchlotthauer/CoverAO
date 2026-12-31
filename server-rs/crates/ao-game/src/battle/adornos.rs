//! Lo que se ve del que peleó bien (PLAN-BATTLEMAP 4.5 y 5.5, D-516): títulos debajo del nombre y
//! color del nombre, ganados al terminar una temporada o comprados con monedas, y el cambio de
//! nombre. Nada de esto suma números en la pelea.

use super::ranking::sin_acentos;
use super::stats::{Dato, Fechas};
use super::Jugador;
use crate::send::{font, Datos, SendTarget};
use crate::tcp::ascii_validos;
use crate::world::World;
use ao_data::accounts::normalize_name;
use ao_data::battle::TablaAdornos;
use ao_protocol::battle::{articulo, aura, miles, Articulo};
use ao_protocol::extra::{VERSION_BATTLE_ADORNOS, VERSION_BATTLE_INSIGNIA};
use ao_protocol::PaqueteExtra;
use vb6compat::ini::ProfileFile;

/// El color de los premiados de la temporada anterior.
pub const CAMPEON: &str = "Campeón";
/// Letras del nombre de un personaje: lo mismo que deja escribir la pantalla de creación.
const LARGO_NOMBRE: usize = 20;

/// Lo que tiene un personaje y lo que lleva puesto.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Adornos {
    pub titulos: Vec<String>,
    /// El que se ve (vacío: ninguno).
    pub titulo: String,
    pub colores: Vec<String>,
    pub color: String,
    /// Temporada en la que puede usar el color de campeón.
    pub campeon: i32,
    /// En qué temporada puede llevar el aura de la anterior, y cuál es ([`aura`]) (D-520).
    pub aura_temporada: (i32, u8),
    /// En qué semana puede llevar la de la semana anterior.
    pub aura_semana: i32,
    /// La que eligió llevar, si todavía le vale.
    pub aura: Aura,
}

/// Cuál de las dos auras lleva.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Aura {
    #[default]
    Ninguna,
    Temporada,
    Semana,
}

/// Cómo se llama en la ventana.
fn nombre_aura(n: u8) -> &'static str {
    match n {
        aura::ORO => "Aura de oro",
        aura::PLATA => "Aura de plata",
        aura::BRONCE => "Aura de bronce",
        _ => "Aura de la semana",
    }
}

/// Su color en la ventana.
fn rgb_aura(n: u8) -> [u8; 3] {
    match n {
        aura::ORO => [255, 200, 60],
        aura::PLATA => [205, 215, 235],
        aura::BRONCE => [225, 140, 80],
        _ => [195, 130, 255],
    }
}

/// Igual sin importar mayúsculas ni acentos.
pub(super) fn igual(a: &str, b: &str) -> bool {
    let n = |s: &str| sin_acentos(&s.trim().to_uppercase());
    n(a) == n(b)
}

impl Adornos {
    /// Un título ganado; si no llevaba ninguno, se lo pone.
    pub fn premiar(&mut self, titulo: &str, campeon: Option<i32>) {
        if !self.titulos.iter().any(|t| t == titulo) {
            self.titulos.push(titulo.to_string());
        }
        if self.titulo.is_empty() {
            self.titulo = titulo.to_string();
        }
        if let Some(t) = campeon {
            self.campeon = t;
            if self.color.is_empty() {
                self.color = CAMPEON.to_string();
            }
        }
    }

    /// El aura por un puesto de la temporada anterior: queda la mejor. Si no llevaba ninguna, se la pone.
    pub fn premiar_aura(&mut self, puesto: u8, temporada: i32) {
        if puesto == 0 || (self.aura_temporada.0 == temporada && self.aura_temporada.1 <= puesto) {
            return;
        }
        (self.aura_temporada, self.aura) = ((temporada, puesto), Aura::Temporada);
    }

    /// La de la semana, para llevar en la semana `semana`.
    pub fn premiar_semana(&mut self, hoy: Fechas) {
        self.aura_semana = hoy.semana;
        if self.aura_puesta(hoy) == aura::NINGUNA {
            self.aura = Aura::Semana;
        }
    }

    /// Las que puede llevar ahora.
    fn auras(&self, hoy: Fechas) -> Vec<(Aura, u8)> {
        let t = (self.aura_temporada.0 == hoy.temporada && self.aura_temporada.1 > 0).then_some((Aura::Temporada, self.aura_temporada.1));
        let s = (self.aura_semana == hoy.semana).then_some((Aura::Semana, aura::SEMANA));
        t.into_iter().chain(s).collect()
    }

    /// La que se ve.
    pub fn aura_puesta(&self, hoy: Fechas) -> u8 {
        self.auras(hoy).iter().find(|a| a.0 == self.aura).map_or(aura::NINGUNA, |a| a.1)
    }

    /// Le saca lo que ganó en la temporada `t` (abuso).
    pub fn sin_temporada(&mut self, t: i32) {
        let fin = format!(" T{t}");
        self.titulos.retain(|x| !x.ends_with(&fin));
        if self.titulo.ends_with(&fin) {
            self.titulo.clear();
        }
        if self.aura_temporada.0 == t + 1 {
            self.aura_temporada = (0, 0);
            if self.aura == Aura::Temporada {
                self.aura = Aura::Ninguna;
            }
        }
        if self.campeon == t + 1 {
            self.campeon = 0;
            if self.color == CAMPEON {
                self.color.clear();
            }
        }
    }

    /// El color del nombre en esa temporada; todo 0 = el de siempre.
    pub fn rgb(&self, t: &TablaAdornos, temporada: i32) -> [u8; 3] {
        if self.color == CAMPEON {
            return if self.campeon == temporada { t.campeon } else { [0; 3] };
        }
        t.colores.iter().find(|c| c.nombre == self.color).map_or([0; 3], |c| c.rgb)
    }

    pub fn leer(f: &ProfileFile, sec: &str) -> Self {
        let lista = |k: &str| -> Vec<String> {
            f.get(sec, k).split('|').map(str::trim).filter(|x| !x.is_empty()).map(str::to_string).collect()
        };
        let n = |k: &str| -> i32 { f.get(sec, k).trim().parse().unwrap_or(0) };
        Self {
            titulos: lista("Titulos"),
            titulo: f.get(sec, "Titulo").trim().to_string(),
            colores: lista("Colores"),
            color: f.get(sec, "Color").trim().to_string(),
            campeon: f.get(sec, "Campeon").trim().parse().unwrap_or(0),
            aura_temporada: (n("AuraTemporada"), n("AuraPuesto").clamp(0, 3) as u8),
            aura_semana: n("AuraSemana"),
            aura: match n("Aura") {
                1 => Aura::Temporada,
                2 => Aura::Semana,
                _ => Aura::Ninguna,
            },
        }
    }

    pub fn escribir(&self, f: &mut ProfileFile, sec: &str) {
        for (k, v) in [
            ("Titulos", self.titulos.join("|")),
            ("Titulo", self.titulo.clone()),
            ("Colores", self.colores.join("|")),
            ("Color", self.color.clone()),
            ("Campeon", self.campeon.to_string()),
            ("AuraTemporada", self.aura_temporada.0.to_string()),
            ("AuraPuesto", self.aura_temporada.1.to_string()),
            ("AuraSemana", self.aura_semana.to_string()),
            ("Aura", (self.aura as i32).to_string()),
        ] {
            f.set(sec, k, Some(&v));
        }
    }

    /// Todo lo que hay para ponerse: primero lo ganado, después lo que se vende.
    fn vitrina(&self, t: &TablaAdornos, hoy: Fechas) -> Vec<Articulo> {
        let temporada = hoy.temporada;
        let estado = |tiene: bool, puesto: bool| match (tiene, puesto) {
            (true, true) => articulo::PUESTO,
            (true, false) => articulo::PROPIO,
            _ => articulo::EN_VENTA,
        };
        let mut v = Vec::new();
        for n in &self.titulos {
            let precio = t.titulos.iter().find(|x| x.0 == *n).map_or(0, |x| x.1);
            let estado = estado(true, *n == self.titulo);
            v.push(Articulo { tipo: articulo::TITULO, nombre: n.clone(), precio, estado, rgb: [0; 3] });
        }
        for (n, precio) in t.titulos.iter().filter(|x| !self.titulos.contains(&x.0)) {
            v.push(Articulo { tipo: articulo::TITULO, nombre: n.clone(), precio: *precio, estado: articulo::EN_VENTA, rgb: [0; 3] });
        }
        for (cual, n) in self.auras(hoy) {
            let estado = estado(true, cual == self.aura);
            v.push(Articulo { tipo: articulo::AURA, nombre: nombre_aura(n).into(), precio: 0, estado, rgb: rgb_aura(n) });
        }
        if self.campeon == temporada {
            let estado = estado(true, self.color == CAMPEON);
            v.push(Articulo { tipo: articulo::COLOR, nombre: CAMPEON.into(), precio: 0, estado, rgb: t.campeon });
        }
        for c in &t.colores {
            let estado = estado(self.colores.contains(&c.nombre), c.nombre == self.color);
            v.push(Articulo { tipo: articulo::COLOR, nombre: c.nombre.clone(), precio: c.precio, estado, rgb: c.rgb });
        }
        v
    }

    fn poner(&mut self, tipo: u8, nombre: &str) {
        *(if tipo == articulo::TITULO { &mut self.titulo } else { &mut self.color }) = nombre.to_string();
    }
}

impl Jugador {
    /// Otro personaje cambió de nombre: lo que se recuerda de él sigue siendo de él.
    fn renombrar(&mut self, viejo: &str, nuevo: &str) {
        let otros = self.danos.iter_mut().map(|d| &mut d.quien);
        let otros = otros.chain(self.ayudas.iter_mut().map(|a| &mut a.0)).chain(self.victimas.iter_mut().map(|v| &mut v.quien));
        let otros = otros.chain(self.marcados.iter_mut().map(|m| &mut m.0)).chain(self.rivales.iter_mut().map(|r| &mut r.0));
        let otros = otros.chain(self.mato.as_mut()).chain(self.ultimo_asesino.as_mut().map(|u| &mut u.0));
        for n in otros.chain(std::iter::once(&mut self.hirio)).filter(|n| *n == viejo) {
            *n = nuevo.to_string();
        }
    }
}

impl World {
    fn battle_adornos(&self, ui: i16) -> Option<&Adornos> {
        let b = self.battle.as_ref()?;
        b.jugadores.get(&self.users[ui as usize].name.to_uppercase()).map(|j| &j.adornos)
    }

    /// Lo que va entre `<>` debajo del nombre: el clan o, en el battle, el título.
    pub(crate) fn etiqueta(&self, ui: i16) -> String {
        if self.en_battle() {
            return self.battle_adornos(ui).map_or(String::new(), |a| a.titulo.clone());
        }
        self.guild_name(self.users[ui as usize].guild_index)
    }

    fn battle_paquete_adorno(&self, ui: i16) -> PaqueteExtra {
        let temporada = self.battle.as_ref().map_or(0, |b| b.temporada.numero);
        let rgb = self.battle.as_ref().zip(self.battle_adornos(ui)).map_or([0; 3], |(b, a)| a.rgb(&b.datos.adornos, temporada));
        let bandera = self.battle_lleva_bandera(ui);
        PaqueteExtra::BattleAdorno { char_index: self.users[ui as usize].ch.char_index, rgb, bandera }
    }

    fn battle_paquete_insignia(&self, ui: i16) -> PaqueteExtra {
        let aura = self.battle_adornos(ui).map_or(aura::NINGUNA, |a| a.aura_puesta(self.battle_fechas()));
        let clave = self.users[ui as usize].name.to_uppercase();
        let bando = self.battle.as_ref().and_then(|b| b.bando_de(&clave)).map_or(0, |e| e as u8 + 1);
        let clan = self.battle.as_ref().and_then(|b| b.clan_de(&clave)).map_or(String::new(), |c| c.nombre.clone());
        PaqueteExtra::BattleInsignia { char_index: self.users[ui as usize].ch.char_index, aura, bando, clan }
    }

    /// A `para`, que acaba de recibir el `CharacterCreate` de `ui`: su color, si tiene.
    pub(crate) fn battle_write_adorno(&mut self, para: i16, ui: i16) {
        if !self.en_battle() {
            return;
        }
        let p = self.battle_paquete_adorno(ui);
        if !matches!(p, PaqueteExtra::BattleAdorno { rgb: [0, 0, 0], bandera: 0, .. }) {
            self.battle_extra(para, &p);
        }
        let p = self.battle_paquete_insignia(ui);
        if !matches!(&p, PaqueteExtra::BattleInsignia { aura: aura::NINGUNA, bando: 0, clan, .. } if clan.is_empty()) {
            self.battle_extra(para, &p);
        }
    }

    /// Cambió algo de `ui`: a los que lo ven, el título y el color.
    pub(super) fn battle_avisar_adorno(&mut self, ui: i16) {
        if self.users[ui as usize].ch.char_index == 0 {
            return;
        }
        if let Err(e) = self.refresh_char_status(ui) {
            tracing::error!("battle_avisar_adorno: {e}");
        }
        let b = self.battle_paquete_adorno(ui).bytes();
        self.send_datos(SendTarget::ToPCArea, ui, Datos::PorVersion { version: VERSION_BATTLE_ADORNOS, nuevo: &b, viejo: &[] });
        let b = self.battle_paquete_insignia(ui).bytes();
        self.send_datos(SendTarget::ToPCArea, ui, Datos::PorVersion { version: VERSION_BATTLE_INSIGNIA, nuevo: &b, viejo: &[] });
    }

    /// `/TITULOS [VER | COMPRAR TITULO x | COMPRAR COLOR x]`: sin nada, abre la ventana.
    pub(crate) fn battle_comando_titulos(&mut self, ui: i16, args: &str) {
        let args = args.trim();
        if let Some(r) = quitar_palabra(args, "COMPRAR") {
            let r = if let Some(n) = quitar_palabra(r, "TITULO") {
                self.battle_comprar_adorno(ui, articulo::TITULO, n)
            } else if let Some(n) = quitar_palabra(r, "COLOR") {
                self.battle_comprar_adorno(ui, articulo::COLOR, n)
            } else {
                Err("Va así: /TITULOS COMPRAR TITULO nombre, o /TITULOS COMPRAR COLOR nombre.".to_string())
            };
            self.battle_contestar_adorno(ui, r);
            return;
        }
        if self.users[ui as usize].cliente_nuevo_version < VERSION_BATTLE_ADORNOS {
            let m = "Para ver los títulos cerrá el juego y volvé a abrirlo: se actualiza solo.";
            self.write_console_msg(1, ui, m, font::INFO);
            return;
        }
        self.battle_mandar_vitrina(ui, args.is_empty());
    }

    /// `/TITULO x` y `/COLOR x`: se pone uno que ya tiene, o `NADA`.
    pub(crate) fn battle_comando_adorno(&mut self, ui: i16, tipo: u8, nombre: &str) {
        let r = self.battle_poner_adorno(ui, tipo, nombre.trim());
        self.battle_contestar_adorno(ui, r);
    }

    fn battle_contestar_adorno(&mut self, ui: i16, r: Result<String, String>) {
        let bien = r.is_ok();
        let (Ok(m) | Err(m)) = r;
        self.write_console_msg(1, ui, &m, if bien { font::GUILD } else { font::INFO });
        if bien {
            self.battle_avisar_adorno(ui);
        }
        self.battle_mandar_vitrina(ui, false);
    }

    fn battle_mandar_vitrina(&mut self, ui: i16, abrir: bool) {
        let Some(b) = &self.battle else { return };
        let vacio = Adornos::default();
        let mut articulos = self.battle_adornos(ui).unwrap_or(&vacio).vitrina(&b.datos.adornos, self.battle_fechas());
        if self.users[ui as usize].cliente_nuevo_version < VERSION_BATTLE_INSIGNIA {
            articulos.retain(|a| a.tipo != articulo::AURA);
        }
        let p = PaqueteExtra::BattleVitrina {
            abrir,
            nombre: self.users[ui as usize].name.clone(),
            cambio_nombre: b.datos.adornos.cambio_nombre,
            temporada: self.battle_temporada_texto(),
            articulos,
        };
        self.battle_extra(ui, &p);
    }

    /// `/AURA oro`, `/AURA semana` o `/AURA nada`; también con el nombre entero.
    pub(crate) fn battle_comando_aura(&mut self, ui: i16, nombre: &str) {
        let hoy = self.battle_fechas();
        let nombre = nombre.trim();
        let Some(j) = self.battle_jugador(ui) else { return };
        let r = if nombre.is_empty() || igual(nombre, "NADA") {
            j.adornos.aura = Aura::Ninguna;
            Ok("Te sacaste el aura.".to_string())
        } else {
            let es = |n: u8| nombre_aura(n).rsplit(' ').next().is_some_and(|x| igual(x, nombre)) || igual(nombre_aura(n), nombre);
            match j.adornos.auras(hoy).into_iter().find(|a| es(a.1)) {
                Some((cual, n)) => {
                    j.adornos.aura = cual;
                    Ok(format!("Llevás el {}.", nombre_aura(n).to_lowercase()))
                }
                None => Err("No tenés esa aura. Las ganan los tres primeros de cada temporada y los tres que más matan en la semana.".into()),
            }
        };
        self.battle_contestar_adorno(ui, r);
    }

    fn battle_poner_adorno(&mut self, ui: i16, tipo: u8, nombre: &str) -> Result<String, String> {
        let que = if tipo == articulo::TITULO { "título" } else { "color" };
        let temporada = self.battle.as_ref().map_or(0, |b| b.temporada.numero);
        let Some(j) = self.battle_jugador(ui) else { return Err(String::new()) };
        if nombre.is_empty() || igual(nombre, "NADA") {
            j.adornos.poner(tipo, "");
            return Ok(format!("Te sacaste el {que}."));
        }
        let a = &mut j.adornos;
        let tiene = if tipo == articulo::TITULO { &a.titulos } else { &a.colores };
        let campeon = tipo == articulo::COLOR && a.campeon == temporada && igual(nombre, CAMPEON);
        let elegido = tiene.iter().find(|t| igual(t, nombre)).cloned().or(campeon.then(|| CAMPEON.to_string()));
        let Some(n) = elegido else {
            return Err(format!("No tenés ese {que}. Con /TITULOS ves los tuyos y los que se compran."));
        };
        a.poner(tipo, &n);
        Ok(if tipo == articulo::TITULO { format!("Ahora sos <{n}>.") } else { format!("Tu nombre se ve en {n}.") })
    }

    fn battle_comprar_adorno(&mut self, ui: i16, tipo: u8, nombre: &str) -> Result<String, String> {
        let Some(b) = &self.battle else { return Err(String::new()) };
        let datos = b.datos.clone();
        let t = &datos.adornos;
        let hay = if tipo == articulo::TITULO {
            t.titulos.iter().find(|x| igual(&x.0, nombre)).cloned()
        } else {
            t.colores.iter().find(|c| igual(&c.nombre, nombre)).map(|c| (c.nombre.clone(), c.precio))
        };
        let Some((n, precio)) = hay else { return Err("Eso no está a la venta.".into()) };
        let tengo = self.users[ui as usize].stats.gld;
        let Some(j) = self.battle_jugador(ui) else { return Err(String::new()) };
        let mios = if tipo == articulo::TITULO { &mut j.adornos.titulos } else { &mut j.adornos.colores };
        if mios.contains(&n) {
            return Err("Ya lo tenés: elegilo en /TITULOS para ponértelo.".into());
        }
        if tengo < precio {
            return Err(format!("No te alcanzan las monedas: sale {} y tenés {}.", miles(precio), miles(tengo)));
        }
        mios.push(n.clone());
        j.adornos.poner(tipo, &n);
        let que = if tipo == articulo::TITULO { "el título" } else { "el color" };
        self.battle_pagar(ui, precio, &format!("compró {que} {n}"));
        Ok(format!("Compraste {que} {n} por {} monedas. Ya lo tenés puesto.", miles(precio)))
    }

    /// Un gasto que no es de la tienda: monedas, estadística, barra y personaje guardado.
    pub(super) fn battle_pagar(&mut self, ui: i16, precio: i32, motivo: &str) {
        self.battle_mover_monedas(ui, -precio, motivo);
        self.battle_contar(ui, Dato::Gastadas, precio as i64);
        self.battle_mandar_barra(ui);
        self.battle_guardar_personaje(ui);
    }

    /// `SaveUser` sin volver a anotarlo en su cuenta.
    pub(super) fn battle_guardar_personaje(&mut self, ui: i16) {
        let nombre = self.users[ui as usize].name.clone();
        self.save_user(ui, &nombre.to_uppercase(), "", &nombre);
    }

    /// `/CAMBIARNOMBRE nuevo`.
    pub(crate) fn battle_comando_nombre(&mut self, ui: i16, nuevo: &str) {
        let viejo = self.users[ui as usize].name.clone();
        let r = self.battle_cambiar_nombre(ui, nuevo.trim());
        match r {
            Ok(precio) => {
                let nuevo = self.users[ui as usize].name.clone();
                self.append_log("Battle-Nombres.log", &[format!("{} {viejo} ahora se llama {nuevo} ({precio} monedas)", self.fecha_hora())]);
                self.write_console_msg(1, ui, &format!("Listo: ahora te llamás {nuevo}. Salió {} monedas.", miles(precio)), font::GUILD);
                self.battle_anunciar(&format!("{viejo} ahora se llama {nuevo}."));
                self.battle_avisar_adorno(ui);
                self.battle_mandar_vitrina(ui, false);
            }
            Err(m) => self.write_console_msg(1, ui, &m, font::INFO),
        }
    }

    fn battle_cambiar_nombre(&mut self, ui: i16, nuevo: &str) -> Result<i32, String> {
        let Some(b) = &self.battle else { return Err(String::new()) };
        let precio = b.datos.adornos.cambio_nombre;
        let u = &self.users[ui as usize];
        let (viejo, cuenta, tengo) = (u.name.clone(), normalize_name(&u.account), u.stats.gld);
        let (k_viejo, k_nuevo) = (viejo.to_uppercase(), nuevo.to_uppercase());
        let en_cola = b.colas.anotados.iter().any(|e| e.quienes.contains(&k_viejo));
        let ocupado = u.flags.comerciando || u.counters.saliendo || u.counters.pena > 0 || u.flags.muerto == 1;
        if nuevo.is_empty() {
            return Err(format!("Va así: /CAMBIARNOMBRE nombre nuevo. Sale {} monedas.", miles(precio)));
        }
        if self.es_gm(ui) {
            return Err("Los permisos del staff van por nombre: un GM no puede cambiárselo.".into());
        }
        if nuevo.len() > LARGO_NOMBRE || !ascii_validos(nuevo) || crate::tcp::nombre_mal_armado(nuevo) {
            return Err(format!("El nombre lleva sólo letras sin acentos y espacios, hasta {LARGO_NOMBRE}."));
        }
        if k_viejo == k_nuevo {
            return Err("Ya te llamás así.".into());
        }
        if self.battle_pos_base().map_or(true, |p| p.map != self.users[ui as usize].pos.map) || ocupado || en_cola {
            return Err("El nombre se cambia en la base, sin estar en una cola ni comerciando.".into());
        }
        if self.battle_anotado_en_torneo(ui) {
            return Err("El nombre se cambia cuando termine el torneo.".into());
        }
        if self.battle_en_partida_sin_terminar(&viejo) {
            return Err("El nombre se cambia cuando termine la partida que dejaste.".into());
        }
        if self.paths.charfile(nuevo).exists() {
            return Err("Ya existe un personaje con ese nombre.".into());
        }
        if let Some(m) = self.battle_nombre_rechazado(nuevo, &cuenta) {
            return Err(m.into());
        }
        if tengo < precio {
            return Err(format!("No te alcanzan las monedas: sale {} y tenés {}.", miles(precio), miles(tengo)));
        }
        // Primero los archivos: si algo falla, no se cobró nada y todo sigue como estaba.
        self.battle_guardar_personaje(ui);
        let (de, a) = (self.paths.charfile(&k_viejo), self.paths.charfile(&k_nuevo));
        let falla = |e: std::io::Error| {
            tracing::error!("Cambio de nombre de {viejo} a {nuevo}: {e}");
            "No se pudo cambiar el nombre. Probá más tarde.".to_string()
        };
        std::fs::rename(&de, &a).map_err(falla)?;
        let p_cuenta = self.paths.account(&cuenta);
        let mut f = ProfileFile::load(&p_cuenta);
        let n: i32 = f.get("PJS", "NumPjs").trim().parse().unwrap_or(0);
        let suyo = (1..=n).map(|i| format!("PJ{i}")).find(|k| f.get("PJS", k).trim().to_uppercase() == k_viejo);
        let anotado = match &suyo {
            Some(k) => {
                f.set("PJS", k, Some(nuevo));
                f.save(&p_cuenta)
            }
            None => Err(std::io::Error::other("no está en su cuenta")),
        };
        if let Err(e) = anotado {
            let _ = std::fs::rename(&a, &de);
            return Err(falla(e));
        }
        self.users[ui as usize].name = nuevo.to_string();
        if let Some(b) = &mut self.battle {
            if let Some(mut j) = b.jugadores.remove(&k_viejo) {
                j.ficha.nombre = nuevo.to_string();
                b.jugadores.insert(k_nuevo.clone(), j);
            }
            for j in b.jugadores.values_mut() {
                j.renombrar(&k_viejo, &k_nuevo);
            }
        }
        self.battle_clan_renombrar(&viejo, nuevo);
        self.amigos_renombrar(&viejo, nuevo);
        self.mutes_renombrar(&viejo, nuevo);
        self.battle_corregir_fotos(|f| f.renombrar(&viejo, nuevo));
        self.battle_pagar(ui, precio, &format!("cambió su nombre (antes {viejo})"));
        Ok(precio)
    }
}

/// Lo que sigue a `palabra` si `s` empieza con ella (sin mirar mayúsculas ni acentos).
pub(super) fn quitar_palabra<'a>(s: &'a str, palabra: &str) -> Option<&'a str> {
    let (p, resto) = s.split_once(' ').unwrap_or((s, ""));
    igual(p, palabra).then(|| resto.trim())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::Victima;

    #[test]
    fn premiar_y_guardar() {
        let mut a = Adornos::default();
        a.premiar("Campeón 1v1 T1", Some(2));
        a.premiar("Mejor Mago T1", None);
        a.premiar("Campeón 1v1 T1", Some(2));
        assert_eq!((a.titulos.len(), a.titulo.as_str(), a.color.as_str()), (2, "Campeón 1v1 T1", CAMPEON));
        let mut f = ProfileFile::parse("");
        a.escribir(&mut f, "BATTLE");
        assert_eq!(Adornos::leer(&f, "BATTLE"), a);
        assert_eq!(Adornos::leer(&ProfileFile::parse(""), "BATTLE"), Adornos::default());
    }

    #[test]
    fn el_color_de_campeon_dura_una_temporada() {
        let t = TablaAdornos {
            titulos: vec![("Verdugo".into(), 500)],
            colores: vec![ao_data::battle::ColorNombre { nombre: "Celeste".into(), rgb: [1, 2, 3], precio: 10 }],
            campeon: [9, 9, 9],
            cambio_nombre: 1,
        };
        let mut a = Adornos::default();
        assert_eq!(a.rgb(&t, 1), [0; 3]);
        a.premiar("X T1", Some(2));
        assert_eq!((a.rgb(&t, 2), a.rgb(&t, 3)), ([9; 3], [0; 3]));
        let en = |temporada, semana| Fechas { temporada, semana, dia: 0 };
        let v = a.vitrina(&t, en(2, 9));
        let ve: Vec<_> = v.iter().map(|x| (x.nombre.as_str(), x.estado)).collect();
        use articulo::*;
        assert_eq!(ve, [("X T1", PUESTO), ("Verdugo", EN_VENTA), (CAMPEON, PUESTO), ("Celeste", EN_VENTA)]);
        assert_eq!(a.vitrina(&t, en(3, 9)).len(), 3, "ya no se lo puede poner");
        let mut b = a.clone();
        b.sin_temporada(1);
        assert_eq!(b, Adornos::default(), "le borraron la temporada en la que ganó");
        b = a.clone();
        b.sin_temporada(2);
        assert_eq!(b, a);
        a.poner(COLOR, "Celeste");
        assert_eq!(a.rgb(&t, 3), [1, 2, 3]);
    }

    #[test]
    fn auras_que_vencen() {
        let en = |temporada, semana| Fechas { temporada, semana, dia: 0 };
        let mut a = Adornos::default();
        a.premiar_aura(3, 2);
        a.premiar_aura(1, 2);
        a.premiar_aura(2, 2);
        a.premiar_aura(0, 2);
        assert_eq!((a.aura_puesta(en(2, 50)), a.aura_puesta(en(3, 50))), (aura::ORO, aura::NINGUNA), "la mejor, y una temporada");
        a.premiar_semana(en(2, 50));
        assert_eq!(a.aura_puesta(en(2, 50)), aura::ORO, "la de la semana no pisa a la que lleva");
        assert_eq!(a.auras(en(2, 50)).len(), 2);
        a.aura = Aura::Semana;
        assert_eq!((a.aura_puesta(en(2, 50)), a.aura_puesta(en(2, 51))), (aura::SEMANA, aura::NINGUNA));
        let mut f = ProfileFile::parse("");
        a.escribir(&mut f, "BATTLE");
        assert_eq!(Adornos::leer(&f, "BATTLE"), a);
        // Ya no le vale la que llevaba: con otra nueva, se la pone.
        a.premiar_semana(en(2, 60));
        assert_eq!(a.aura_puesta(en(2, 60)), aura::SEMANA);
        a.aura = Aura::Temporada;
        a.sin_temporada(1);
        assert_eq!((a.aura, a.aura_temporada), (Aura::Ninguna, (0, 0)));
    }

    #[test]
    fn palabras() {
        assert_eq!(quitar_palabra("Comprar título Cazador de cabezas", "COMPRAR"), Some("título Cazador de cabezas"));
        assert_eq!(quitar_palabra("título Cazador", "TITULO"), Some("Cazador"));
        assert_eq!((quitar_palabra("ver", "COMPRAR"), quitar_palabra("COLOR", "COLOR")), (None, Some("")));
    }

    #[test]
    fn el_que_cambia_de_nombre_sigue_siendo_el_mismo() {
        let mut j = Jugador { hirio: "ANA".into(), marcados: vec![("ANA".into(), 3), ("BETO".into(), 3)], ..Default::default() };
        j.victimas.push(Victima { quien: "ANA".into(), cuando: 1, asistencia: false, floja: false });
        j.renombrar("ANA", "ANITA");
        assert_eq!((j.hirio.as_str(), j.victimas[0].quien.as_str()), ("ANITA", "ANITA"));
        assert_eq!(j.marcados, [("ANITA".into(), 3), ("BETO".into(), 3)]);
    }
}

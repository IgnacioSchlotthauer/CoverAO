//! Temporadas (PLAN-BATTLEMAP 5.4 y 5.5, D-515): duran `[TEMPORADA] Semanas`, terminan solas un
//! lunes a la hora de reinicio y dejan una foto de las tablas en `Battle/temporadas/T<n>.json`. Los
//! mejores se llevan un título para siempre (`adornos.rs`); el equipo, las monedas y los totales no
//! se tocan.

use super::ranking::{nombre_clase, Foto};
use super::stats::Fechas;
use super::Battle;
use crate::send::font;
use crate::world::World;
use ao_data::battle::CLASES;
use ao_protocol::battle::{miles, Periodo, Tabla, BANDOS};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use vb6compat::ini::ProfileFile;
use vb6compat::time::VbDateTime;

/// La temporada en curso (`[TEMPORADA]` de `Battle/Estado.dat`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Temporada {
    pub numero: i32,
    /// Día del battle en el que empezó.
    pub desde: i32,
}

impl Default for Temporada {
    fn default() -> Self {
        Self { numero: 1, desde: 0 }
    }
}

impl Temporada {
    /// Primer día de la siguiente: el lunes en el que se cumplen `semanas` enteras. Si no empezó un
    /// lunes, los días sueltos del principio van de más.
    pub fn fin(self, semanas: i32) -> i32 {
        (self.desde + 3 + 6).div_euclid(7) * 7 - 3 + semanas * 7
    }
}

/// Alguien que se llevó un título al terminar una temporada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Premio {
    pub nombre: String,
    pub titulo: String,
    /// Con qué números: "Elo 1.812", "340 muertes".
    pub con: String,
    /// También se lleva el color de campeón por la temporada siguiente.
    pub color: bool,
    /// 1, 2 o 3: también el aura de oro, plata o bronce (D-520). 0: no.
    #[serde(default)]
    pub puesto: u8,
}

/// Los títulos de los tres primeros de una tabla.
fn titulos(t: Tabla) -> [&'static str; 3] {
    match t {
        Tabla::Elo1 => ["Campeón 1v1", "Subcampeón 1v1", "Tercero 1v1"],
        Tabla::Elo2 => ["Campeón 2v2", "Subcampeón 2v2", "Tercero 2v2"],
        _ => ["Gran verdugo", "Segundo verdugo", "Tercer verdugo"],
    }
}

/// Quiénes ganaron algo en la temporada de `hoy`.
pub fn premios(b: &Battle, hoy: Fechas) -> Vec<Premio> {
    let mut v = Vec::new();
    let minimo = b.datos.temporada_minimo;
    for t in [Tabla::Muertes, Tabla::Elo1, Tabla::Elo2] {
        let tabla = b.tabla(hoy, t, Periodo::Temporada, 0);
        let entran = tabla.into_iter().filter(|f| t != Tabla::Muertes || f.valor >= minimo);
        for ((f, titulo), puesto) in entran.zip(titulos(t)).zip(1..) {
            let n = miles(f.valor);
            let con = if t == Tabla::Muertes { format!("{n} muertes") } else { format!("Elo {n}") };
            v.push(Premio { nombre: f.nombre, titulo: format!("{titulo} T{}", hoy.temporada), con, color: true, puesto });
        }
    }
    for (c, _) in CLASES {
        let mejor = b.tabla(hoy, Tabla::Muertes, Periodo::Temporada, c).into_iter().next().filter(|f| f.valor >= minimo);
        if let Some(f) = mejor {
            v.push(Premio {
                nombre: f.nombre,
                titulo: format!("Mejor {} T{}", nombre_clase(c), hoy.temporada),
                con: format!("{} muertes", miles(f.valor)),
                color: false,
                puesto: 0,
            });
        }
    }
    v
}

/// "22/02/2027" de un día del battle.
pub fn fecha(dia: i32) -> String {
    let d = VbDateTime::from_unix(dia as i64 * 86_400, 0);
    format!("{:02}/{:02}/{}", d.day, d.month, d.year)
}

impl World {
    pub(super) fn battle_leer_temporada(&mut self) {
        let f = ProfileFile::load(&self.paths.save("Battle/Estado.dat"));
        let n = |k: &str| f.get("TEMPORADA", k).trim().parse::<i32>().ok();
        let guardada = n("Numero").zip(n("Desde")).filter(|t| t.0 > 0);
        let t = match guardada {
            Some((numero, desde)) => Temporada { numero, desde },
            // La primera vez: la 1, desde hoy.
            None => Temporada { numero: 1, desde: self.battle_dia() },
        };
        self.battle_poner_temporada(t, guardada.is_none());
        let pasadas = (1..t.numero).filter_map(|n| self.battle_leer_foto(n)).map(Arc::new).collect();
        if let Some(b) = &mut self.battle {
            b.pasadas = pasadas;
        }
    }

    /// Cambia las fotos de las temporadas que terminaron (un nombre nuevo, un tramposo) y guarda las
    /// que cambiaron: `cambio` dice si tocó algo.
    pub(super) fn battle_corregir_fotos(&mut self, cambio: impl Fn(&mut Foto) -> bool) {
        let Some(b) = &mut self.battle else { return };
        for f in &mut b.pasadas {
            let mut nueva = Foto::clone(f);
            if !cambio(&mut nueva) {
                continue;
            }
            let p = self.paths.save(&format!("Battle/temporadas/T{}.json", nueva.temporada));
            if let Err(e) = guardar_foto(&p, &nueva) {
                tracing::error!("No se pudo guardar {}: {e}", p.display());
            }
            *f = Arc::new(nueva);
        }
    }

    fn battle_leer_foto(&self, n: i32) -> Option<Foto> {
        let p = self.paths.save(&format!("Battle/temporadas/T{n}.json"));
        let r = std::fs::read(&p).map_err(|e| e.to_string());
        match r.and_then(|b| serde_json::from_slice(&b).map_err(|e| e.to_string())) {
            Ok(f) => Some(f),
            Err(e) => {
                tracing::warn!("Foto de la temporada {n}: {}: {e}", p.display());
                None
            }
        }
    }

    fn battle_poner_temporada(&mut self, t: Temporada, guardar: bool) {
        if let Some(b) = &mut self.battle {
            b.temporada = t;
        }
        if guardar {
            self.battle_guardar_estado("TEMPORADA", &[("Numero", t.numero), ("Desde", t.desde)]);
        }
    }

    /// Cambia algo de `Battle/Estado.dat`.
    pub(super) fn battle_guardar_estado(&self, seccion: &str, claves: &[(&str, i32)]) {
        let p = self.paths.save("Battle/Estado.dat");
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let mut f = ProfileFile::load(&p);
        for (k, v) in claves {
            f.set(seccion, k, Some(&v.to_string()));
        }
        if let Err(e) = f.save(&p) {
            tracing::error!("No se pudo guardar {}: {e}", p.display());
        }
    }

    /// Cada segundo: si ya pasó su último día, se cierra. Se mira al empezar cada minuto, así un
    /// error (el disco lleno) no llena el registro.
    pub(super) fn battle_temporada_segundo(&mut self) {
        let Some(b) = &self.battle else { return };
        if (self.clock)().second == 0 && self.battle_dia() >= b.temporada.fin(b.datos.temporada_semanas) {
            if let Err(e) = self.battle_cerrar_temporada() {
                tracing::error!("No se pudo cerrar la temporada del battle: {e}");
            }
        }
    }

    /// Termina la temporada en curso y empieza la siguiente. El orden importa: la foto y los
    /// personajes van antes que el número nuevo, así, si el proceso se corta en el medio, al arrancar
    /// se cierra otra vez con los mismos números (que siguen en `[BATTLE_T<n>]`) y da lo mismo.
    pub(super) fn battle_cerrar_temporada(&mut self) -> Result<Vec<Premio>, String> {
        let hoy = self.battle_fechas();
        // Con lo último de los que están conectados.
        for ui in 1..=self.last_user {
            if self.users[ui as usize].flags.user_logged {
                self.battle_actualizar_ficha(ui);
            }
        }
        let ahora = self.battle_ahora();
        let Some(b) = &mut self.battle else { return Ok(Vec::new()) };
        let ganaron = premios(b, hoy);
        // Los del bando que ganó más semanas (D-521).
        let bando = b.bando_de_la_temporada(hoy.temporada);
        let del_bando = bando.map(|e| format!("Héroe del {} T{}", BANDOS[e], hoy.temporada));
        let semanas = b.guerra.ganadas(hoy.temporada);
        let minimo_bando = b.datos.bandos.minimo_temporada;
        // Los del clan que más sumó (D-522).
        let clan = b.clan_de_la_temporada(hoy.temporada);
        let del_clan = clan.map(|c| (c.id, c.nombre.clone(), c.puntos.de_la_temporada(hoy.temporada)));
        let suyos = clan.iter().flat_map(|c| &c.miembros).filter(|m| b.se_lleva_el_titulo(&m.nombre, hoy.temporada));
        let suyos: Vec<String> = suyos.map(|m| m.nombre.to_uppercase()).collect();
        let mut foto = b.foto_de(hoy, &[Periodo::Temporada]);
        foto.premios.clone_from(&ganaron);
        (foto.desde, foto.hasta) = (fecha(b.temporada.desde), fecha(hoy.dia));
        let archivo = self.paths.save(&format!("Battle/temporadas/T{}.json", hoy.temporada));
        guardar_foto(&archivo, &foto).map_err(|e| format!("{}: {e}", archivo.display()))?;

        let nueva = Temporada { numero: hoy.temporada + 1, desde: hoy.dia };
        let siguiente = Fechas { temporada: nueva.numero, ..hoy };
        let inicial = b.datos.salas.elo_inicial;
        for (clave, j) in &mut b.jugadores {
            if !j.cargado {
                continue;
            }
            let path = self.paths.charfile(clave);
            if !path.is_file() {
                continue;
            }
            let mut f = ProfileFile::load(&path);
            // Primero la que termina, con lo que todavía no se había guardado.
            j.escribir(&mut f, ahora);
            j.registro.nueva_temporada(siguiente, inicial);
            for p in ganaron.iter().filter(|p| p.nombre.eq_ignore_ascii_case(&j.ficha.nombre)) {
                j.adornos.premiar(&p.titulo, p.color.then_some(nueva.numero));
                j.adornos.premiar_aura(p.puesto, nueva.numero);
            }
            let suyo = j.bando.de(hoy.temporada) as usize;
            let aporto = suyo > 0 && j.bando.aporte.de_la_temporada(hoy.temporada) >= minimo_bando;
            if let Some(t) = del_bando.as_ref().filter(|_| aporto && Some(suyo - 1) == bando && j.en_ranking()) {
                j.adornos.premiar(t, None);
            }
            if suyos.contains(clave) {
                j.adornos.premiar(&super::clanes::titulo_de_temporada(hoy.temporada), None);
            }
            j.escribir(&mut f, ahora);
            f.save(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        }
        b.pasadas.push(Arc::new(foto));
        // Las partidas en juego terminan con el Elo de la temporada nueva.
        for p in &mut b.partidas {
            for m in &mut p.miembros {
                m.jugadas = 0;
                m.elo = b.jugadores.get(&m.clave).map_or(0, |j| j.registro.elo(siguiente, p.modo));
                if m.elo == 0 {
                    m.elo = inicial;
                }
            }
        }
        self.battle_clanes_temporada(del_clan.as_ref().map(|c| c.0), hoy.temporada);
        self.battle_poner_temporada(nueva, true);
        let resumen: Vec<String> = ganaron.iter().map(|p| format!("{} {} ({})", p.titulo, p.nombre, p.con)).collect();
        let l = format!("{} terminó la temporada {}: {}", self.fecha_hora(), hoy.temporada, resumen.join("; "));
        self.append_log("Battle-Temporadas.log", &[l]);

        let t = |titulo: &str| {
            let n = format!("{titulo} T{}", hoy.temporada);
            ganaron.iter().find(|p| p.titulo == n).map(|p| format!("{n}, {} ({})", p.nombre, p.con))
        };
        let campeones: Vec<String> = [Tabla::Muertes, Tabla::Elo1, Tabla::Elo2].iter().filter_map(|x| t(titulos(*x)[0])).collect();
        self.battle_anunciar(&format!("terminó la temporada {} y empezó la {}.", hoy.temporada, nueva.numero));
        if !campeones.is_empty() {
            self.battle_anunciar(&format!("{}.", campeones.join(". ")));
        }
        if let Some(e) = bando {
            self.battle_anunciar(&format!(
                "{} ganó la guerra de bandos de la temporada, {} a {}: sus héroes ya tienen el título. Se elige bando de nuevo con /BANDO.",
                super::bandos::el_bando(e),
                match semanas[e] {
                    1 => "1 semana".to_string(),
                    n => format!("{n} semanas"),
                },
                semanas[1 - e]
            ));
        }
        if let Some((_, n, puntos)) = del_clan {
            self.battle_anunciar(&format!("el mejor clan de la temporada fue {n}, con {} puntos: los que aportaron ya tienen el título.", miles(puntos)));
        }
        for ui in 1..=self.last_user {
            if !self.users[ui as usize].flags.user_logged {
                continue;
            }
            let nombre = self.users[ui as usize].name.clone();
            let mios: Vec<&str> =
                ganaron.iter().filter(|p| p.nombre.eq_ignore_ascii_case(&nombre)).map(|p| p.titulo.as_str()).collect();
            if !mios.is_empty() {
                let m = format!("¡Ganaste {}! Con /TITULOS elegís cuál se ve debajo de tu nombre.", mios.join(", "));
                self.write_console_msg(1, ui, &m, font::GUILD);
            }
            self.battle_avisar_adorno(ui);
        }
        Ok(ganaron)
    }

    /// Lo que se cuenta de la temporada en curso y de cómo terminó la anterior.
    pub(super) fn battle_temporada_texto(&self) -> Vec<String> {
        let Some(b) = &self.battle else { return Vec::new() };
        let fin = b.temporada.fin(b.datos.temporada_semanas);
        let faltan = fin - self.battle_dia();
        let cuando = match faltan {
            1 => "mañana".to_string(),
            n if n < 14 => format!("en {n} días"),
            n => format!("en {} semanas", n / 7),
        };
        let mut v = vec![format!(
            "Temporada {}: empezó el {} y termina {cuando}, el lunes {} a las {}.",
            b.temporada.numero,
            fecha(b.temporada.desde),
            fecha(fin),
            b.datos.abuso.hora_reinicio
        )];
        v.push(format!(
            "Se llevan un título los tres primeros en muertes (con {} o más) y en el Elo de cada arena, y el mejor de cada clase. Los tres primeros llevan además un aura durante la temporada siguiente. Al terminar no se pierde el personaje, ni el equipo, ni las monedas.",
            b.datos.temporada_minimo
        ));
        if let Some(f) = b.pasadas.last() {
            let p: Vec<String> = f.premios.iter().filter(|p| p.color).map(|p| format!("{}: {}", p.titulo, p.nombre)).collect();
            let p = if p.is_empty() { "no hubo premios".to_string() } else { p.join(". ") };
            v.push(format!("La temporada {} terminó el {}. {p}.", f.temporada, f.hasta));
        }
        v
    }

    /// `/TEMPORADA`.
    pub(crate) fn battle_comando_temporada(&mut self, ui: i16) {
        for l in self.battle_temporada_texto() {
            self.write_console_msg(1, ui, &l, font::GUILD);
        }
    }
}

fn guardar_foto(p: &std::path::Path, f: &Foto) -> std::io::Result<()> {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = p.with_extension("tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(f)?)?;
    std::fs::rename(&tmp, p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn termina_un_lunes() {
        // 21/12/2026 es lunes: 20.808 días desde 1970.
        let fin = |desde| Temporada { numero: 1, desde }.fin(8);
        assert_eq!(fin(20_808), 20_808 + 56, "empezó un lunes: ocho semanas justas");
        assert_eq!(fin(20_809), 20_815 + 56, "un martes: hasta el lunes siguiente va de más");
        assert_eq!(fin(20_814), 20_815 + 56);
        assert_eq!((fecha(20_808), fecha(fin(20_808))), ("21/12/2026".into(), "15/02/2027".into()));
    }
}

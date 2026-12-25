//! D-493: página pública del ranking del battle (`/ranking`) y los mismos datos en JSON
//! (`/ranking.json`), servidas por el HTTP del puerto del battle (ver [`crate::http`]).
//!
//! No llevan token: muestran sólo nombre de personaje, clase, raza y números. El juego arma una
//! [`Foto`] una vez por minuto con eso solo (nunca pasan por acá cuentas, conexiones ni monedas
//! guardadas) y las tablas se ordenan al pedirlas, una vez por foto. Cada respuesta tiene un tope
//! de [`FILAS`] filas y cada IP, uno de [`PEDIDOS`] pedidos por [`VENTANA`].

use ao_data::consts::LISTA_CLASES;
use ao_game::battle::ranking::{interpretar, nombre_clase, nombre_raza, ClanEnFoto, Foto};
use ao_game::battle::temporada::Premio;
use ao_protocol::battle::{centesimas, miles, FilaRanking, Periodo, Tabla};
use serde::Serialize;
use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Filas por tabla.
pub const FILAS: usize = 50;
/// Cada cuánto se renueva la foto.
const CADA: Duration = Duration::from_secs(60);
/// Pedidos por IP en cada ventana.
pub const PEDIDOS: u32 = 60;
const VENTANA: Duration = Duration::from_secs(60);
/// IPs que se recuerdan a la vez para contar los pedidos.
const MAX_IPS: usize = 20_000;

type Clave = (Tabla, Periodo, u8);

/// Una foto con las tablas que ya se pidieron.
struct Publicada {
    foto: Arc<Foto>,
    generado_unix: i64,
    tablas: Mutex<HashMap<Clave, Arc<Vec<FilaRanking>>>>,
}

impl Publicada {
    fn tabla(&self, k: Clave) -> Arc<Vec<FilaRanking>> {
        let Ok(mut t) = self.tablas.lock() else { return Arc::default() };
        t.entry(k)
            .or_insert_with(|| {
                let mut v = self.foto.tabla(k.0, k.1, k.2);
                v.truncate(FILAS);
                Arc::new(v)
            })
            .clone()
    }
}

impl From<Arc<Foto>> for Publicada {
    fn from(foto: Arc<Foto>) -> Self {
        Self { foto, generado_unix: chrono::Utc::now().timestamp(), tablas: Mutex::default() }
    }
}

/// Lo que se le pide a la página.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pedido {
    tabla: Tabla,
    periodo: Periodo,
    clase: u8,
    /// Una temporada que ya terminó (0: la de ahora).
    pasada: i32,
}

/// Lo que hay para contestar un [`Pedido`].
struct Datos {
    foto: Arc<Foto>,
    generado_unix: i64,
    filas: Arc<Vec<FilaRanking>>,
    /// Números de las temporadas que terminaron.
    pasadas: Vec<i32>,
}

/// Estado compartido entre el loop de juego (publica) y el HTTP (lee).
pub struct Pagina {
    juego: String,
    publicada: Mutex<Option<Arc<Publicada>>>,
    /// Las de las temporadas que terminaron (D-515).
    pasadas: Mutex<Vec<Arc<Publicada>>>,
    ultima: Mutex<Option<Instant>>,
    ritmo: Mutex<HashMap<IpAddr, (Instant, u32)>>,
}

/// Lo que devuelve `/ranking.json`.
#[derive(Debug, Serialize)]
struct Json {
    juego: String,
    temporada: i32,
    generado_unix: i64,
    tabla: String,
    periodo: String,
    clase: Option<&'static str>,
    /// Muertes que hacen falta para entrar (sólo en la de K/D).
    minimo_muertes: Option<i32>,
    /// Partidas de la temporada que hacen falta para entrar (sólo en las de Elo).
    minimo_partidas: Option<i32>,
    /// Los títulos que se dieron (sólo en una temporada que terminó).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    premios: Vec<Premio>,
    filas: Vec<Fila>,
    /// Los clanes de la temporada (D-522).
    clanes: Vec<ClanEnFoto>,
}

#[derive(Debug, Serialize)]
struct Fila {
    puesto: u16,
    nombre: String,
    clase: &'static str,
    raza: &'static str,
    poder_equipo: f64,
    valor: f64,
    #[serde(flatten)]
    numeros: Cifras,
}

/// Lo que acompaña a cada uno, según de qué sea la tabla.
#[derive(Debug, Serialize)]
#[serde(untagged)]
enum Cifras {
    Muertes { muertes: i32, recibidas: i32, asistencias: i32, kd: f64 },
    Partidas { ganadas: i32, perdidas: i32, jugadas: i32 },
}

impl Pagina {
    pub fn new(juego: &str) -> Arc<Self> {
        Arc::new(Self {
            juego: juego.to_string(),
            publicada: Mutex::default(),
            pasadas: Mutex::default(),
            ultima: Mutex::default(),
            ritmo: Mutex::default(),
        })
    }

    /// ¿Toca renovar la foto? (Lo pregunta el juego una vez por segundo.)
    pub fn toca(&self) -> bool {
        let Ok(mut u) = self.ultima.lock() else { return false };
        let toca = u.map_or(true, |t| t.elapsed() >= CADA);
        if toca {
            *u = Some(Instant::now());
        }
        toca
    }

    pub fn publicar(&self, foto: Foto, pasadas: &[Arc<Foto>]) {
        if let Ok(mut g) = self.publicada.lock() {
            *g = Some(Arc::new(Arc::new(foto).into()));
        }
        if let Ok(mut g) = self.pasadas.lock() {
            // Casi nunca cambian: las que siguen igual conservan sus tablas ya armadas.
            if g.len() != pasadas.len() || g.iter().zip(pasadas).any(|(a, b)| !Arc::ptr_eq(&a.foto, b)) {
                *g = pasadas.iter().map(|f| Arc::new(f.clone().into())).collect();
            }
        }
    }

    /// Cuenta un pedido de `ip`; `false` si ya hizo demasiados en la ventana.
    pub fn permitir(&self, ip: IpAddr) -> bool {
        self.permitir_en(ip, Instant::now())
    }

    fn permitir_en(&self, ip: IpAddr, ahora: Instant) -> bool {
        let Ok(mut r) = self.ritmo.lock() else { return false };
        if r.len() >= MAX_IPS {
            r.retain(|_, (t, _)| ahora.duration_since(*t) < VENTANA);
            if r.len() >= MAX_IPS && !r.contains_key(&ip) {
                return false;
            }
        }
        let e = r.entry(ip).or_insert((ahora, 0));
        if ahora.duration_since(e.0) >= VENTANA {
            *e = (ahora, 0);
        }
        e.1 += 1;
        e.1 <= PEDIDOS
    }

    /// `que`: tabla, período y clase; `temporada`: el número de una que terminó, o vacío. Lo que no se
    /// entiende o no hay cae en lo de siempre.
    pub fn pedido(&self, que: &str, temporada: &str) -> Pedido {
        let (tabla, mut periodo, clase) = interpretar(que);
        let n = temporada.trim().parse().unwrap_or(0);
        let hay = self.pasadas.lock().is_ok_and(|g| g.iter().any(|p| p.foto.temporada == n));
        let pasada = if hay { n } else { 0 };
        // De las que terminaron queda sólo la temporada; las monedas son de cada semana.
        let tabla = if hay && !tabla.periodos().contains(&Periodo::Temporada) { Tabla::Muertes } else { tabla };
        if hay {
            periodo = Periodo::Temporada;
        }
        Pedido { tabla, periodo, clase, pasada }
    }

    fn datos(&self, q: Pedido) -> Datos {
        let pasadas = self.pasadas.lock().map(|g| g.clone()).unwrap_or_default();
        let p = if q.pasada > 0 {
            pasadas.iter().find(|p| p.foto.temporada == q.pasada).cloned()
        } else {
            self.publicada.lock().ok().and_then(|g| g.clone())
        };
        let pasadas = pasadas.iter().map(|p| p.foto.temporada).collect();
        match p {
            Some(p) => Datos {
                foto: p.foto.clone(),
                generado_unix: p.generado_unix,
                filas: p.tabla((q.tabla, q.periodo, q.clase)),
                pasadas,
            },
            None => Datos { foto: Arc::default(), generado_unix: 0, filas: Arc::default(), pasadas },
        }
    }

    pub fn json(&self, q: Pedido) -> Vec<u8> {
        let Pedido { tabla: t, periodo: p, clase, .. } = q;
        let Datos { foto, generado_unix, filas, .. } = self.datos(q);
        let (temporada, minimo) = (foto.temporada, foto.minimos.de(t));
        let filas = filas
            .iter()
            .map(|f| Fila {
                puesto: f.puesto,
                nombre: f.nombre.clone(),
                clase: nombre_clase(f.clase),
                raza: nombre_raza(f.raza),
                poder_equipo: f.pe as f64 / 100.0,
                valor: if t == Tabla::Kd { f.valor as f64 / 100.0 } else { f.valor as f64 },
                numeros: if t.de_partidas() {
                    Cifras::Partidas { ganadas: f.muertes, perdidas: f.recibidas, jugadas: f.asistencias }
                } else {
                    Cifras::Muertes {
                        muertes: f.muertes,
                        recibidas: f.recibidas,
                        asistencias: f.asistencias,
                        kd: f.kd() as f64 / 100.0,
                    }
                },
            })
            .collect();
        let j = Json {
            juego: self.juego.clone(),
            temporada,
            generado_unix,
            tabla: t.clave().to_lowercase(),
            periodo: p.clave().to_lowercase(),
            clase: (clase != 0).then(|| nombre_clase(clase)),
            minimo_muertes: (t == Tabla::Kd).then_some(minimo),
            minimo_partidas: t.modo_elo().is_some().then_some(minimo),
            premios: foto.premios.clone(),
            filas,
            clanes: foto.clanes.clone(),
        };
        serde_json::to_vec(&j).unwrap_or_else(|_| b"{}".to_vec())
    }

    /// La página entera, sin JavaScript: las solapas son enlaces.
    pub fn html(&self, q: Pedido) -> String {
        let Pedido { tabla: t, periodo: p, clase, pasada } = q;
        let Datos { foto, generado_unix: generado, filas, pasadas } = self.datos(q);
        let minimo = foto.minimos.de(t);
        let juego = escapar(&self.juego);
        let enlace_a = |t: Tabla, p: Periodo, c: u8, temporada: i32, texto: &str, elegida: bool| {
            let mut href = format!("/ranking?tabla={}&amp;periodo={}", t.clave().to_lowercase(), p.clave().to_lowercase());
            if temporada > 0 {
                href.push_str(&format!("&amp;temporada={temporada}"));
            }
            if c != 0 {
                href.push_str(&format!("&amp;clase={c}"));
            }
            let marca = if elegida { " aria-current=\"page\"" } else { "" };
            format!("<a href=\"{href}\"{marca}>{}</a>", escapar(texto))
        };
        let enlace = |t: Tabla, p: Periodo, c: u8, texto: &str, elegida: bool| enlace_a(t, p, c, pasada, texto, elegida);
        let tablas: String = Tabla::TODAS
            .into_iter()
            .filter(|x| pasada == 0 || x.periodos().contains(&Periodo::Temporada))
            .map(|x| {
                let q = if x.periodos().contains(&p) { p } else { x.periodos()[0] };
                enlace(x, q, if x.por_clase() { clase } else { 0 }, x.nombre(), x == t)
            })
            .collect();
        let periodos: String = if pasada > 0 {
            String::new()
        } else {
            let e: String = t.periodos().iter().map(|x| enlace(t, *x, clase, x.nombre(), *x == p)).collect();
            format!("<nav aria-label=\"Período\">{e}</nav>")
        };
        let temporadas = if pasadas.is_empty() {
            String::new()
        } else {
            let una = |n: i32, texto: &str| {
                let x = if t.periodos().contains(&Periodo::Temporada) { t } else { Tabla::Muertes };
                enlace_a(x, Periodo::Temporada, clase, n, texto, n == pasada)
            };
            // La de ahora y las últimas.
            let e: String = pasadas.iter().rev().take(20).map(|n| una(*n, &format!("Temporada {n}"))).collect();
            format!("<nav class=\"clases\" aria-label=\"Temporada\">{}{e}</nav>", una(0, "Temporada de ahora"))
        };
        let premios = if foto.premios.is_empty() {
            String::new()
        } else {
            let uno = |p: &Premio| format!("<li><b>{}</b> {} <span>({})</span></li>", escapar(&p.titulo), escapar(&p.nombre), escapar(&p.con));
            format!("<section class=\"premios\"><h2>Títulos de la temporada</h2><ul>{}</ul></section>", foto.premios.iter().map(uno).collect::<String>())
        };
        // D-522: abajo de todo, los clanes de esa temporada.
        let clanes = if foto.clanes.is_empty() {
            String::new()
        } else {
            let uno = |(i, c): (usize, &ClanEnFoto)| {
                format!(
                    "<tr{}><td class=\"n\">{}</td><th class=\"c\" scope=\"row\">{}</th><td class=\"n o\">{}</td><td class=\"n v\">{}</td><td class=\"n\">{}</td><td class=\"n\">{} y {}</td></tr>\n",
                    if i < 3 { format!(" class=\"p{}\"", i + 1) } else { String::new() },
                    i + 1,
                    escapar(&c.nombre),
                    c.miembros,
                    miles(c.temporada),
                    miles(c.elo),
                    c.ganados,
                    c.perdidos,
                )
            };
            format!(
                "<section class=\"premios\"><h2>Clanes de la temporada</h2><div class=\"caja\"><table><thead><tr><th class=\"n\">#</th><th>Clan</th><th class=\"n o\">Miembros</th><th class=\"n\">Puntos</th><th class=\"n\">Elo</th><th class=\"n\" title=\"Ganados y perdidos contra otros clanes\">Desafíos</th></tr></thead>\n<tbody>\n{}</tbody></table></div></section>",
                foto.clanes.iter().enumerate().map(uno).collect::<String>()
            )
        };
        let clases = if t.por_clase() {
            let mut v: Vec<(u8, &str)> = (1..=LISTA_CLASES.len() as u8)
                .filter(|c| ao_data::battle::clave_clase(*c as i32).is_some())
                .map(|c| (c, nombre_clase(c)))
                .collect();
            v.sort_by_key(|x| x.1);
            v.insert(0, (0, "Todas"));
            let e: String = v.iter().map(|(c, n)| enlace(t, p, *c, n, *c == clase)).collect();
            format!("<nav class=\"clases\" aria-label=\"Clase\">{e}</nav>")
        } else {
            String::new()
        };
        let columnas = t.columnas();
        // La que ordena va resaltada; las asistencias y las jugadas se esconden en pantallas angostas.
        let clase_css = |c: &str| match c {
            c if c == t.columna() => "n v",
            "Asist." | "Jugó" => "n o",
            _ => "n",
        };
        let mut cuerpo = String::new();
        for f in filas.iter() {
            let medalla = if f.puesto <= 3 { format!(" class=\"p{}\"", f.puesto) } else { String::new() };
            cuerpo.push_str(&format!(
                "<tr{medalla}><td class=\"n\">{}</td><th scope=\"row\">{}</th><td>{}</td><td class=\"o\">{}</td><td class=\"n o\">{}</td>{}</tr>\n",
                f.puesto,
                escapar(&f.nombre),
                nombre_clase(f.clase),
                nombre_raza(f.raza),
                centesimas(f.pe as i32),
                columnas.iter().map(|c| format!("<td class=\"{}\">{}</td>", clase_css(c), t.celda(f, c))).collect::<String>(),
            ));
        }
        let tabla = if filas.is_empty() {
            "<p class=\"vacia\">Todavía no hay nadie en esta tabla.</p>".to_string()
        } else {
            format!(
                "<div class=\"caja\"><table><thead><tr><th class=\"n\">#</th><th>Personaje</th><th>Clase</th><th class=\"o\">Raza</th><th class=\"n o\" title=\"Poder de equipo: de 0 (de tienda) a 4 (Sacro IV completo)\">Equipo</th>{}</tr></thead>\n<tbody>\n{cuerpo}</tbody></table></div>",
                columnas.iter().map(|c| format!("<th class=\"{}\">{c}</th>", clase_css(c).replace(" v", ""))).collect::<String>(),
            )
        };
        let hora = chrono::DateTime::from_timestamp(generado, 0)
            .filter(|_| generado > 0)
            .map(|h| h.with_timezone(&chrono::Local).format("%d/%m/%Y %H:%M").to_string())
            .unwrap_or_else(|| "recién arranca".into());
        let nota = match t {
            Tabla::Kd => format!(" Para entrar hacen falta {minimo} muertes en el período."),
            Tabla::Elo1 | Tabla::Elo2 => format!(" Para entrar hacen falta {minimo} partidas en la temporada."),
            Tabla::Curacion => " Cuenta la vida que se les cura a otros en la pelea.".to_string(),
            _ => String::new(),
        };
        let temporada = if pasada > 0 {
            format!("Temporada {pasada}, del {} al {}", escapar(&foto.desde), escapar(&foto.hasta))
        } else {
            format!("Temporada {}", foto.temporada)
        };
        let pie = if pasada > 0 {
            "Así terminó la temporada.".to_string()
        } else {
            format!("Actualizado: {hora} (hora del servidor). Se renueva cada minuto. El día cambia a las 6 y la semana, el lunes a esa hora.")
        };
        PAGINA
            .replace("{juego}", &juego)
            .replace("{temporada}", &temporada)
            .replace("{temporadas}", &temporadas)
            .replace("{tablas}", &tablas)
            .replace("{periodos}", &periodos)
            .replace("{clases}", &clases)
            .replace("{pie}", &pie)
            .replace("{nota}", &nota)
            // Al final: lo que trae nombres de jugadores (sólo letras y espacios) no se vuelve a recorrer.
            .replace("{premios}", &premios)
            .replace("{clanes}", &clanes)
            .replace("{tabla}", &tabla)
    }
}

/// Texto que va adentro del HTML.
pub fn escapar(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&#39;"),
            c if c.is_control() => {}
            c => o.push(c),
        }
    }
    o
}

const PAGINA: &str = r#"<!DOCTYPE html>
<html lang="es"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Ranking del Battle — {juego}</title>
<style>
:root{color-scheme:dark}
*{box-sizing:border-box}
body{margin:0;background:#15110c;color:#e9e0cc;font:16px/1.45 Georgia,"Times New Roman",serif}
main{max-width:900px;margin:0 auto;padding:28px 16px 40px}
h1{margin:0;font-size:30px;color:#f2cc7a;font-weight:600}
.sub{margin:4px 0 20px;color:#b9ab8d}
nav{display:flex;flex-wrap:wrap;gap:6px;margin:0 0 10px}
nav a{padding:6px 12px;border:1px solid #6b5327;border-radius:2px;color:#e9e0cc;text-decoration:none;background:#221a11}
nav a:hover,nav a:focus-visible{border-color:#f2cc7a}
nav a[aria-current]{background:#6b4d18;color:#fff3d6;border-color:#f2cc7a}
nav.clases a{padding:3px 9px;font-size:14px}
.caja{overflow-x:auto;border:1px solid #6b5327;margin-top:16px}
table{width:100%;border-collapse:collapse;font-variant-numeric:tabular-nums}
th,td{padding:7px 10px;text-align:left;white-space:nowrap;font-weight:400}
thead th{color:#f2cc7a;border-bottom:1px solid #6b5327;background:#1d160e}
tbody tr:nth-child(even){background:#1b150e}
tbody th{color:#fff3d6}
.n{text-align:right}
.v{color:#f2cc7a;font-weight:600}
.p1 td:first-child{color:#ffd750;font-weight:700}
.p2 td:first-child{color:#d7dce6;font-weight:700}
.p3 td:first-child{color:#e1965a;font-weight:700}
.vacia{padding:36px 16px;text-align:center;border:1px solid #6b5327;color:#b9ab8d}
@media(max-width:640px){.o{display:none}th,td{padding:7px 6px}tbody th{white-space:normal}h1{font-size:26px}}
.premios{margin-top:22px}
.premios h2{margin:0 0 6px;font-size:20px;color:#f2cc7a;font-weight:600}
.premios ul{margin:0;padding:0;list-style:none;columns:2 300px}
.premios li{padding:3px 0;break-inside:avoid}
.premios b{color:#fff3d6;font-weight:600}
.premios span{color:#b9ab8d}
footer{margin-top:16px;color:#b9ab8d;font-size:14px}
</style></head>
<body><main>
<h1>Ranking del Battle</h1>
<p class="sub">{juego} · {temporada}</p>
{temporadas}
<nav aria-label="Tabla">{tablas}</nav>
{periodos}
{clases}
{tabla}
{premios}
{clanes}
<footer>{pie}{nota}</footer>
</main></body></html>
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapa() {
        assert_eq!(escapar("<b>\"O'Neil\" & Co</b>\r\n"), "&lt;b&gt;&quot;O&#39;Neil&quot; &amp; Co&lt;/b&gt;");
        assert_eq!(escapar("Ñandú Veloz"), "Ñandú Veloz");
    }

    #[test]
    fn ritmo() {
        let p = Pagina::new("Juego");
        let (a, b): (IpAddr, IpAddr) = ("1.1.1.1".parse().unwrap(), "1.1.1.2".parse().unwrap());
        let t = Instant::now();
        assert!((0..PEDIDOS).all(|_| p.permitir_en(a, t)));
        assert!(!p.permitir_en(a, t));
        assert!(p.permitir_en(b, t), "cada IP cuenta aparte");
        assert!(p.permitir_en(a, t + VENTANA), "pasado el minuto, de nuevo");
        assert!(p.toca() && !p.toca(), "la foto es una por minuto");
    }

    #[test]
    fn sin_foto_todavia() {
        let p = Pagina::new("Juego <1>");
        let h = p.html(p.pedido("kd mago <script>", "7<script>"));
        assert!(h.contains("Juego &lt;1&gt;") && h.contains("Todavía no hay nadie") && !h.contains("<script"));
        assert!(!h.contains('{') || !h.contains("{tabla}"));
        let j: serde_json::Value = serde_json::from_slice(&p.json(p.pedido("kd mago", ""))).unwrap();
        assert_eq!((j["tabla"].as_str(), j["clase"].as_str()), (Some("kd"), Some("Mago")));
    }
}

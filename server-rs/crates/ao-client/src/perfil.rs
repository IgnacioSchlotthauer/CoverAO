//! C-206: medición del cuadro del juego por partes (sólo para desarrollo).
//!
//! Cada parte del dibujo suma lo que tardó (CPU, armando el dibujo: la placa de video dibuja
//! después, en `next_frame`) en un contador atómico; cuesta un `Instant::now()` por parte y por
//! cuadro, así que queda siempre puesto.
//!
//! Con la variable de entorno `COVERAO_BENCH_MUNDO=mapa` el cliente no se conecta: entra con un
//! personaje de mentira a ese mapa (en `COVERAO_BENCH_POS=x,y`, 50,50 si no está), llena la
//! vista de personajes con nombre y clan (`COVERAO_BENCH_PJS=n`, 60 si no está) que caminan y
//! hablan, mide `COVERAO_BENCH_CUADROS` cuadros (600) e imprime cuánto tardó cada parte y las
//! llamadas de dibujo. Con `COVERAO_BENCH_CAPTURA=ruta.png` guarda una captura del cuadro 60
//! (para comparar antes y después: el azar arranca siempre con la misma semilla y cada cuadro
//! cuenta 16 ms). `COVERAO_BENCH_CAPTURA_CUADROS=90,92,94` elige qué cuadros se guardan (con
//! más de uno, `ruta-090.png`, `ruta-092.png`...) y `COVERAO_BENCH_NUMEROS` hace que algunos,
//! además de hablar, muestren números de daño (C-210, para ver los textos animados).
//! Se usa como la de las ventanas: `xvfb-run -s "-screen 0 1280x800x24" coverao`.
//! Con `COVERAO_SIN_ATLAS` los gráficos se cargan como antes, una textura por archivo (para
//! comparar las llamadas de dibujo, o por si alguna placa de video tuviera problemas con el
//! atlas).

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use ao_protocol::ServerPacket as S;
use macroquad::prelude::*;

use crate::app::App;

/// Partes del cuadro que se miden.
#[derive(Clone, Copy)]
pub enum Fase {
    /// Capas 1 y 2 (el piso).
    Piso,
    /// Objetos, capa 3 y personajes (fila por fila).
    Personajes,
    /// Partículas del mapa.
    Particulas,
    /// Techos (capa 4).
    Techos,
    /// El propio personaje tapado y la lluvia.
    Silueta,
    /// Nombres y diálogos (texto nítido encima del mundo).
    Textos,
    /// Todo `dibujar_mundo` (incluye lo anterior y pasar el lienzo a la pantalla).
    Mundo,
    /// La interfaz alrededor (HUD, consola, inventario, minimapa).
    Interfaz,
}

const N: usize = 8;
const NOMBRES: [&str; N] = [
    "piso (capas 1-2)",
    "objetos+capa3+pjs",
    "partículas mapa",
    "techos",
    "silueta+lluvia",
    "nombres/diálogos",
    "mundo (total)",
    "interfaz",
];

static NS: [AtomicU64; N] = [const { AtomicU64::new(0) }; N];

/// Suma lo que tardó una parte desde `desde`.
#[inline]
pub fn sumar(f: Fase, desde: Instant) {
    NS[f as usize].fetch_add(desde.elapsed().as_nanos() as u64, Ordering::Relaxed);
}

fn leer() -> [u64; N] {
    std::array::from_fn(|i| NS[i].load(Ordering::Relaxed))
}

fn env_num(n: &str, def: usize) -> usize {
    std::env::var(n)
        .ok()
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(def)
}

/// Un cuadro medido, aparte para perfilar sólo estos con callgrind
/// (`--toggle-collect=*cuadro_medido*`).
#[inline(never)]
fn cuadro_medido(app: &mut App) {
    crate::cuadro(app, 16.0);
}

/// Corre la prueba del mundo y termina (ver el comentario del módulo).
pub async fn correr(app: &mut App, mapa: i16) {
    macroquad::rand::srand(1);
    let cuadros = env_num("COVERAO_BENCH_CUADROS", 600);
    let n_pjs = env_num("COVERAO_BENCH_PJS", 60);
    let (ux, uy) = std::env::var("COVERAO_BENCH_POS")
        .ok()
        .and_then(|v| {
            v.split_once(',')
                .and_then(|(a, b)| Some((a.trim().parse().ok()?, b.trim().parse().ok()?)))
        })
        .unwrap_or((50u8, 50u8));
    app.mostrar_fps = false;
    app.cfg.juego.consejos = false;
    app.cfg.juego.nombre_mapa = false;
    app.paquete(S::Logged);
    app.paquete(S::ChangeMap {
        map: mapa,
        version: 0,
        map_name: String::new(),
    });
    let pj = |ci: i16,
              body: i16,
              head: i16,
              x: u8,
              y: u8,
              weapon: i16,
              shield: i16,
              helmet: i16,
              name: String| S::CharacterCreate {
        char_index: ci,
        body,
        head,
        heading: 3,
        x,
        y,
        weapon,
        shield,
        helmet,
        fx: 0,
        fx_loops: 0,
        name,
        criminal: (ci % 3 == 0) as u8,
        privileges: 0,
    };
    app.paquete(pj(
        1,
        1,
        1,
        ux,
        uy,
        2,
        2,
        2,
        "Prueba <Los de Prueba>".into(),
    ));
    app.paquete(S::UserCharIndexInServer { char_index: 1 });
    app.paquete(S::UpdateUserStats {
        max_hp: 300,
        min_hp: 200,
        max_man: 500,
        min_man: 250,
        max_sta: 200,
        min_sta: 100,
        gld: 1000,
        elv: 30,
        elu: 100_000,
        exp: 50_000,
    });
    // Cuerpos y cabezas que existen (los primeros con gráfico de caminar).
    let cuerpos: Vec<i16> = (1..app.r.cuerpos.len().min(400))
        .filter(|&i| app.r.cuerpos[i].caminar[2] != 0)
        .map(|i| i as i16)
        .take(40)
        .collect();
    let cabezas: Vec<i16> = (1..app.r.cabezas.len().min(200))
        .filter(|&i| app.r.cabezas[i][2] != 0)
        .map(|i| i as i16)
        .take(30)
        .collect();
    let mut libres = Vec::new();
    for y in (uy as i32 - 6)..=(uy as i32 + 6) {
        for x in (ux as i32 - 8)..=(ux as i32 + 8) {
            if (x + y) % 2 == 0
                && (x, y) != (ux as i32, uy as i32)
                && app.mundo.posicion_legal(x, y, false, false)
            {
                libres.push((x as u8, y as u8));
            }
        }
    }
    let mut pjs: Vec<(i16, u8, u8)> = Vec::new();
    for (k, &(x, y)) in libres.iter().take(n_pjs).enumerate() {
        let ci = 2 + k as i16;
        let body = cuerpos.get(k % cuerpos.len().max(1)).copied().unwrap_or(1);
        let head = cabezas.get(k % cabezas.len().max(1)).copied().unwrap_or(1);
        let name = if k % 2 == 0 {
            format!("Personaje {k} <Clan {}>", k % 5)
        } else {
            format!("Ciudadano {k}")
        };
        app.paquete(pj(
            ci,
            body,
            head,
            x,
            y,
            (k % 4) as i16,
            (k % 3) as i16,
            (k % 2) as i16,
            name,
        ));
        pjs.push((ci, x, y));
    }
    crate::registro::info(&format!(
        "bench mundo: mapa {mapa} en {ux},{uy}, {} personajes",
        pjs.len()
    ));
    for _ in 0..120 {
        crate::cuadro(app, 16.0);
        next_frame().await;
    }
    let antes = leer();
    let (mut total, mut cpu, mut peor) = (0.0f64, 0.0f64, 0.0f64);
    let captura = std::env::var("COVERAO_BENCH_CAPTURA").ok();
    let cuadros_captura: Vec<usize> = std::env::var("COVERAO_BENCH_CAPTURA_CUADROS")
        .ok()
        .map(|v| v.split(',').filter_map(|n| n.trim().parse().ok()).collect())
        .filter(|v: &Vec<usize>| !v.is_empty())
        .unwrap_or_else(|| vec![60]);
    let numeros = std::env::var_os("COVERAO_BENCH_NUMEROS").is_some();
    for f in 0..cuadros {
        // Un tercio camina de ida y vuelta y algunos hablan.
        if f % 24 == 0 {
            let ida = (f / 24) % 2 == 0;
            for &(ci, x, y) in pjs.iter().filter(|p| p.0 % 3 == 0) {
                let nx = if ida { x.saturating_add(1) } else { x };
                if app.mundo.posicion_legal(nx as i32, y as i32, false, false) || !ida {
                    app.paquete(S::CharacterMove {
                        char_index: ci,
                        x: nx,
                        y,
                    });
                }
            }
        }
        if f % 90 == 0 {
            for &(ci, _, _) in pjs.iter().filter(|p| p.0 % 7 == (f / 90) as i16 % 7) {
                app.paquete(S::ChatOverHead {
                    chat: "¡Hola! Vendo pociones rojas baratas en la plaza".into(),
                    char_index: ci,
                    red: 255,
                    green: 255,
                    blue: 255,
                });
            }
            if numeros {
                for &(ci, _, _) in pjs.iter().filter(|p| p.0 % 7 == (f / 90 + 3) as i16 % 7) {
                    app.paquete(S::ChatOverHead {
                        chat: format!("{}", 10 + ci * 7 % 140),
                        char_index: ci,
                        red: 255,
                        green: 0,
                        blue: 0,
                    });
                }
            }
        }
        let t0 = get_time();
        cuadro_medido(app);
        let c = get_time() - t0;
        if cuadros_captura.contains(&f) {
            if let Some(ruta) = &captura {
                if cuadros_captura.len() > 1 {
                    let base = ruta.strip_suffix(".png").unwrap_or(ruta);
                    get_screen_data().export_png(&format!("{base}-{f:03}.png"));
                } else {
                    get_screen_data().export_png(ruta);
                }
                next_frame().await;
                continue;
            }
        }
        if f == cuadros / 2 {
            macroquad::telemetry::capture_frame();
        }
        next_frame().await;
        let t = get_time() - t0;
        total += t;
        cpu += c;
        peor = peor.max(t);
    }
    let llamadas = macroquad::telemetry::drawcalls().len();
    let despues = leer();
    let n = cuadros.max(1) as f64;
    let mut t = format!(
        "Prueba del mundo (mapa {mapa}, {}x{}, {} personajes, {cuadros} cuadros, interfaz {}):\n  ms/cuadro {:.3} (peor {:.2}), cpu {:.3}, llamadas de dibujo {llamadas}, fps {:.0}\n",
        screen_width(),
        screen_height(),
        pjs.len(),
        app.cfg.juego.interfaz,
        total / n * 1000.0,
        peor * 1000.0,
        cpu / n * 1000.0,
        n / total.max(1e-9),
    );
    for i in 0..N {
        t += &format!(
            "  {:<20} {:>8.3} ms\n",
            NOMBRES[i],
            (despues[i] - antes[i]) as f64 / 1e6 / n
        );
    }
    println!("{t}");
    crate::registro::info(&t);
}

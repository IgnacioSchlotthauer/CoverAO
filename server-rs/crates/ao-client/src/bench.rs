//! D-418: prueba de rendimiento de las ventanas (sólo para desarrollo).
//!
//! Con la variable de entorno `COVERAO_BENCH_VENTANAS` el cliente no se conecta: arma un
//! personaje de mentira en el mapa 1 (con paquetes del servidor inventados), abre cada ventana
//! por turno y mide cuánto tarda cada cuadro, cuántas texturas crea y cuántas imágenes reescala
//! (al abrirla y con la ventana abierta). Escribe una tabla en la salida estándar y en
//! `coverao.log`. Con `COVERAO_BENCH_CUADROS=n` se cambia la cantidad de cuadros medidos y con
//! `COVERAO_BENCH_SOLO=texto` se miden sólo las ventanas cuyo nombre lo contiene;
//! `COVERAO_BENCH_VUELTAS=n` (2 por defecto) repite todo (la primera vuelta mide además lo que
//! cuesta abrir cada ventana por primera vez).
//!
//! Se usa así (Linux, sin pantalla): `xvfb-run -s "-screen 0 1280x800x24" coverao` con
//! `carpeta_recursos` apuntando a `Cliente/` en `coverao.toml`.

use std::sync::atomic::Ordering;

use ao_protocol::ServerPacket as S;
use macroquad::prelude::*;

use crate::app::{AlConfirmar, App, Pantalla};

/// Lo medido de una ventana.
struct Medida {
    nombre: &'static str,
    /// Cuadros al abrirla (los primeros [`CUADROS_APERTURA`]): el más lento, en ms.
    apertura_max_ms: f64,
    /// Texturas creadas y reescalados al abrirla.
    apertura_texturas: u64,
    apertura_reescalados: u64,
    /// Tamaños de letra rasterizados al abrirla.
    apertura_letras: u64,
    /// Con la ventana abierta: ms promedio por cuadro (todo y sólo el código del juego).
    cuadro_ms: f64,
    cpu_ms: f64,
    /// Texturas creadas y reescalados por cuadro con la ventana abierta.
    texturas_por_cuadro: f64,
    reescalados_por_cuadro: f64,
    /// ms de CPU por cuadro armando las ventanas (`App::ventanas`).
    ventanas_ms: f64,
    /// Llamadas de dibujo de un cuadro (telemetría de macroquad).
    llamadas: usize,
}

const CUADROS_APERTURA: usize = 10;

/// Nanosegundos que tardó en armarse el dibujo de las ventanas (`App::ventanas`, sólo CPU: la
/// placa de video dibuja después) desde que arrancó el cliente.
static NS_VENTANAS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Suma lo que tardó un cuadro de [`App::ventanas`] (lo llama `pantalla_juego`; es una suma
/// atómica, no cuesta nada fuera de la prueba).
pub fn sumar_ventanas(d: std::time::Duration) {
    NS_VENTANAS.fetch_add(d.as_nanos() as u64, Ordering::Relaxed);
}

fn contadores(app: &App) -> (u64, u64, u64) {
    (
        crate::recursos::TEXTURAS_CREADAS.load(Ordering::Relaxed),
        crate::reescalar::REESCALADOS.load(Ordering::Relaxed),
        app.ui.preparaciones_letras(),
    )
}

async fn un_cuadro(app: &mut App) -> (f64, f64) {
    let t0 = get_time();
    crate::cuadro(app, 16.0);
    let cpu = get_time() - t0;
    next_frame().await;
    ((get_time() - t0) * 1000.0, cpu * 1000.0)
}

/// Uno de los primeros cuadros con la ventana abierta, en una función aparte para perfilar sólo
/// lo que cuesta abrirla (`--toggle-collect=*cuadro_apertura*`).
#[inline(never)]
fn cuadro_apertura(app: &mut App) {
    crate::cuadro(app, 16.0);
}

/// Como [`un_cuadro`], en una función aparte para perfilar sólo los cuadros medidos
/// (`valgrind --tool=callgrind --toggle-collect=*cuadro_medido*`).
#[inline(never)]
fn cuadro_medido(app: &mut App) -> f64 {
    let t0 = get_time();
    crate::cuadro(app, 16.0);
    get_time() - t0
}

async fn medir(app: &mut App, nombre: &'static str, cuadros: usize) -> Medida {
    let (t0, r0, l0) = contadores(app);
    let mut apertura_max_ms: f64 = 0.0;
    for _ in 0..CUADROS_APERTURA {
        let t0 = get_time();
        cuadro_apertura(app);
        next_frame().await;
        apertura_max_ms = apertura_max_ms.max((get_time() - t0) * 1000.0);
    }
    let (t1, r1, l1) = contadores(app);
    let (mut total, mut cpu) = (0.0, 0.0);
    let v0 = NS_VENTANAS.load(Ordering::Relaxed);
    for _ in 0..cuadros {
        let t0 = get_time();
        cpu += cuadro_medido(app) * 1000.0;
        next_frame().await;
        total += (get_time() - t0) * 1000.0;
    }
    let (t2, r2, _) = contadores(app);
    let ventanas_ns = NS_VENTANAS.load(Ordering::Relaxed) - v0;
    macroquad::telemetry::capture_frame();
    un_cuadro(app).await;
    un_cuadro(app).await;
    let llamadas = macroquad::telemetry::drawcalls().len();
    let n = cuadros.max(1) as f64;
    Medida {
        nombre,
        apertura_max_ms,
        apertura_texturas: t1 - t0,
        apertura_reescalados: r1 - r0,
        apertura_letras: l1 - l0,
        cuadro_ms: total / n,
        cpu_ms: cpu / n,
        texturas_por_cuadro: (t2 - t1) as f64 / n,
        reescalados_por_cuadro: (r2 - r1) as f64 / n,
        ventanas_ms: ventanas_ns as f64 / 1e6 / n,
        llamadas,
    }
}

fn cerrar_todo(app: &mut App) {
    let fam = std::mem::take(&mut app.v.tipos_familiar);
    app.v = Default::default();
    app.v.tipos_familiar = fam;
    app.mensajes.clear();
    app.pantalla = Pantalla::Juego;
}

/// Personaje de mentira en el mapa 1 con inventario, bóveda y tienda llenos.
fn entrar(app: &mut App) {
    app.paquete(S::Logged);
    app.paquete(S::ChangeMap { map: 1, version: 0, map_name: "Prueba".into() });
    app.paquete(S::CharacterCreate {
        char_index: 1,
        body: 1,
        head: 1,
        heading: 3,
        x: 50,
        y: 50,
        weapon: 2,
        shield: 2,
        helmet: 2,
        fx: 0,
        fx_loops: 0,
        name: "Prueba".into(),
        criminal: 0,
        privileges: 1,
    });
    app.paquete(S::UserCharIndexInServer { char_index: 1 });
    app.paquete(S::UpdateUserStats {
        max_hp: 300,
        min_hp: 200,
        max_man: 500,
        min_man: 250,
        max_sta: 200,
        min_sta: 100,
        gld: 123_456,
        elv: 30,
        elu: 100_000,
        exp: 50_000,
    });
    let grh = |i: i16| 500 + i * 7;
    for i in 1..=20u8 {
        app.paquete(S::ChangeInventorySlot {
            slot: i,
            obj_index: i as i16,
            name: format!("Objeto de prueba {i}"),
            amount: 10 * i as i16,
            equipped: i == 2,
            grh_index: grh(i as i16),
            obj_type: 2,
            max_hit: 10,
            min_hit: 5,
            def: 3,
            sale_price: 100.0,
            can_use: 1,
        });
        app.paquete(S::ChangeBankSlot {
            slot: i,
            obj_index: 100 + i as i16,
            name: format!("Guardado {i}"),
            amount: i as i16,
            grh_index: grh(30 + i as i16),
            obj_type: 3,
            max_hit: 0,
            min_hit: 0,
            def: 7,
            valor: 50,
        });
        app.paquete(S::ChangeNPCInventorySlot {
            slot: i,
            name: format!("En venta {i}"),
            amount: 100,
            price: 250.0 * i as f32,
            grh_index: grh(60 + i as i16),
            obj_index: 200 + i as i16,
            obj_type: 2,
            max_hit: 20,
            min_hit: 10,
            def: 0,
        });
    }
}

/// Corre la prueba y termina.
pub async fn correr(app: &mut App) {
    let cuadros = std::env::var("COVERAO_BENCH_CUADROS").ok().and_then(|v| v.parse().ok()).unwrap_or(300usize);
    app.mostrar_fps = false;
    app.cfg.juego.consejos = false;
    entrar(app);
    // Que cargue lo del mapa y la interfaz antes de medir (y, desde D-418, que se precalienten
    // las letras: unos 40 cuadros).
    for _ in 0..120 {
        un_cuadro(app).await;
    }
    type Abrir = fn(&mut App);
    let casos: Vec<(&'static str, Abrir)> = vec![
        ("(juego, sin ventanas)", |_| {}),
        ("Comercio (tienda)", |a| a.paquete(S::CommerceInit)),
        ("Bóveda (banco)", |a| a.paquete(S::BankInit)),
        ("Herrería", |a| a.paquete(S::ShowBlacksmithForm)),
        ("Carpintería", |a| a.paquete(S::ShowCarpenterForm)),
        ("Estadísticas / skills", |a| a.v.estadisticas = true),
        ("Opciones", |a| a.abrir_opciones()),
        ("Mapa del mundo", |a| a.v.mapa = true),
        ("Mapa del lugar", |a| a.v.mapa_local = true),
        ("Amigos", |a| a.abrir_amigos()),
        ("Familiar", |a| a.abrir_familiar()),
        ("Panel GM", |a| a.abrir_panel_gm()),
        ("Aviso (panel oscuro)", |a| a.mensaje("Mensaje de prueba del servidor para medir el panel oscuro.")),
        ("Confirmar (panel oscuro)", |a| {
            a.v.confirmar = Some(("¿Seguro que querés hacer esto? No se puede deshacer.".into(), AlConfirmar::Extra("NADA".into())))
        }),
        ("Pantalla conectar", |a| a.pantalla = Pantalla::Conectar),
        ("Pantalla crear cuenta", |a| a.pantalla = Pantalla::CrearCuenta),
        ("Pantalla cuenta", |a| a.pantalla = Pantalla::Cuenta),
        ("Pantalla crear personaje", |a| a.pantalla = Pantalla::CrearPj),
    ];
    let solo = std::env::var("COVERAO_BENCH_SOLO").unwrap_or_default().to_lowercase();
    // Dos vueltas: la primera vez que se abre cada ventana (decodificar, reescalar, letras
    // nuevas) y la segunda (todo ya hecho).
    let vueltas = std::env::var("COVERAO_BENCH_VUELTAS").ok().and_then(|v| v.parse().ok()).unwrap_or(2u32);
    for vuelta in 1..=vueltas {
        let mut out: Vec<Medida> = Vec::new();
        for (nombre, abrir) in &casos {
            if !solo.is_empty() && !nombre.to_lowercase().contains(&solo) {
                continue;
            }
            cerrar_todo(app);
            abrir(app);
            // El mapa del mundo se arma en otro hilo: se espera a que esté (como mucho 20 s).
            if *nombre == "Mapa del mundo" {
                let fin = get_time() + 20.0;
                while get_time() < fin && !matches!(app.mapa_mundo, crate::mapa_mundo::Estado::Listo(_)) {
                    un_cuadro(app).await;
                }
            }
            out.push(medir(app, nombre, cuadros).await);
        }
        imprimir(app, &out, cuadros, vuelta);
    }
}

fn imprimir(app: &App, out: &[Medida], cuadros: usize, vuelta: u32) {
    let mut t = format!(
        "Prueba de ventanas, vuelta {vuelta} ({}x{}, {} cuadros, interfaz {}{}):\n{:<28} {:>10} {:>8} {:>8} {:>8} {:>9} {:>8} {:>10} {:>10} {:>10} {:>8}\n",
        screen_width(),
        screen_height(),
        cuadros,
        app.cfg.juego.interfaz,
        if app.cfg.clasica() && app.cfg.video.clasica_mejorada { " mejorada" } else { "" },
        "ventana",
        "abrir máx",
        "tex abr",
        "reesc ab",
        "letr ab",
        "ms/cuadro",
        "cpu ms",
        "tex/cuadro",
        "reesc/cdr",
        "ventanas",
        "llamadas",
    );
    for m in out {
        t += &format!(
            "{:<28} {:>10.2} {:>8} {:>8} {:>8} {:>9.3} {:>8.3} {:>10.3} {:>10.3} {:>10.3} {:>8}\n",
            m.nombre,
            m.apertura_max_ms,
            m.apertura_texturas,
            m.apertura_reescalados,
            m.apertura_letras,
            m.cuadro_ms,
            m.cpu_ms,
            m.texturas_por_cuadro,
            m.reescalados_por_cuadro,
            m.ventanas_ms,
            m.llamadas,
        );
    }
    println!("{t}");
    crate::registro::info(&t);
}

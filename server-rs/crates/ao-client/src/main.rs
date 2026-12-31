//! Cliente nuevo de CoverAO (Rust + macroquad).
//!
//! Ver `ESTADO.md` (qué funciona) y `server-rs/deploy/CLIENTE-NUEVO.md` (guía para jugadores).

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod andar;
mod actualizar;
mod amigos;
mod app;
mod arrastre;
mod atajos;
mod bandos;
mod brillos;
mod efectos;
mod conjuros;
mod clan_mundo;
mod voz;
mod clanes;
mod battle;
mod bench;
mod cantidad_rapida;
mod caras;
mod foto;
mod clasica;
mod clasica_ventanas;
mod codigo;
mod cofre;
mod comandos;
mod compras;
mod config;
mod continuo;
mod cuenta;
mod cursores;
mod datos_juego;
mod desplegable;
mod equipo;
mod fabricar;
mod familiar;
mod foro;
mod gm;
mod gm_battle;
mod gm_mod;
mod grilla;
mod grupo;
mod guia_battle;
mod guia_clase;
mod habilidades;
mod primeros_pasos;
mod hud;
mod info_objetos;
mod juego;
mod lanzador;
mod mapa_dungeons;
mod mapa_mundo;
mod mensajes;
mod mercader;
mod montado;
mod mundo;
mod musica;
mod nombres;
mod novedades;
mod navegar;
mod nivel;
mod oficios;
mod objetivos;
mod oscuro;
mod pantalla;
mod pantallas;
mod particulas;
mod peligro;
mod perfil;
mod personaje;
mod quests;
mod partidas;
mod ranking;
mod titulos;
mod torneo;
mod tutorial;
mod recomendadas;
mod recursos;
mod red;
mod raton;
mod reescalar;
mod registro;
mod sello;
mod sonda;
mod sonido;
mod subasta;
mod tienda;
mod taller;
mod teclas;
mod ui;
mod ventanas;
mod viaje_directo;
mod zonas;

use macroquad::prelude::*;

use app::{App, Pantalla};
use config::Config;
use ui::r;

fn ruta_config() -> std::path::PathBuf {
    config::carpeta_exe().join(config::ARCHIVO)
}

fn conf() -> Conf {
    let (cfg, _) = Config::leer(&ruta_config());
    Conf {
        window_title: app::NOMBRE_JUEGO.to_string(),
        window_width: cfg.video.ancho.clamp(640, 7680) as i32,
        window_height: cfg.video.alto.clamp(480, 4320) as i32,
        window_resizable: true,
        fullscreen: cfg.modo_pantalla().completa_al_crear(),
        // Nítido en pantallas con escala (125 %, 150 %...): se dibuja a la resolución real.
        high_dpi: true,
        sample_count: 1,
        icon: Some(miniquad::conf::Icon {
            small: *include_bytes!("../assets/icono-16.rgba"),
            medium: *include_bytes!("../assets/icono-32.rgba"),
            big: *include_bytes!("../assets/icono-64.rgba"),
        }),
        platform: miniquad::conf::Platform {
            swap_interval: Some(if cfg.video.vsync { 1 } else { 0 }),
            ..Default::default()
        },
    }
}

/// Pantalla de error cuando no se pueden cargar los recursos.
async fn pantalla_error(msg: String) {
    loop {
        clear_background(Color::from_rgba(20, 16, 12, 255));
        let lineas: Vec<&str> = msg.lines().collect();
        for (i, l) in lineas.iter().enumerate() {
            draw_text(l, 20.0, 40.0 + i as f32 * 24.0, 22.0, WHITE);
        }
        draw_text(
            "Apretá Escape para salir.",
            20.0,
            60.0 + lineas.len() as f32 * 24.0,
            22.0,
            GRAY,
        );
        if is_key_pressed(KeyCode::Escape) || is_quit_requested() {
            return;
        }
        next_frame().await;
    }
}

#[macroquad::main(conf)]
async fn main() {
    let carpeta = config::carpeta_exe();
    registro::iniciar(&carpeta);
    registro::info(&format!(
        "{} {} iniciando",
        app::NOMBRE_JUEGO,
        env!("CARGO_PKG_VERSION")
    ));
    // Sin semilla `macroquad::rand` da siempre la misma secuencia: el consejo del día era
    // siempre el primero (C-072).
    macroquad::rand::srand(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(1),
    );
    let ruta_cfg = ruta_config();
    let (cfg, aviso) = Config::leer(&ruta_cfg);
    if let Some(a) = &aviso {
        registro::error(a);
    }
    if !ruta_cfg.exists() {
        if let Err(e) = cfg.guardar(&ruta_cfg) {
            registro::error(&format!("no se pudo crear {}: {e}", ruta_cfg.display()));
        }
    }

    next_frame().await;
    pantalla::acomodar_al_abrir(&cfg);

    // Actualizaciones (antes de abrir cualquier recurso: en Windows un archivo abierto no se
    // puede reemplazar).
    let mut cfg = cfg;
    let lanzador = actualizar::al_iniciar(&mut cfg).await;

    let Some(dir) = recursos::buscar_carpeta(&cfg.juego.carpeta_recursos) else {
        let m = format!(
            "No se encontraron los archivos del juego (carpetas Graficos, Init, Recursos).\n\
             Poné LegionAO.exe en la carpeta del cliente, o indicá la carpeta en\n{}\n\
             con la opción carpeta_recursos de la sección [juego].",
            ruta_cfg.display()
        );
        registro::error(&m);
        pantalla_error(m).await;
        return;
    };
    registro::info(&format!("recursos en {}", dir.display()));
    let rec = match recursos::Recursos::cargar(&dir) {
        Ok(r) => r,
        Err(e) => {
            registro::error(&e);
            pantalla_error(format!(
                "No se pudieron cargar los recursos del juego:\n{e}"
            ))
            .await;
            return;
        }
    };
    let mut app = App::new(cfg, ruta_cfg, rec);
    // D-418: prueba de rendimiento de las ventanas (sólo para desarrollo).
    if std::env::var_os("COVERAO_BENCH_VENTANAS").is_some() {
        bench::correr(&mut app).await;
        return;
    }
    // C-206: prueba de rendimiento del mundo (sólo para desarrollo).
    if let Some(m) = std::env::var("COVERAO_BENCH_MUNDO")
        .ok()
        .and_then(|v| v.trim().parse().ok())
    {
        perfil::correr(&mut app, m).await;
        return;
    }
    let demo = std::env::var_os("COVERAO_DEMO").is_some();
    if demo {
        bench::demo_entrar(&mut app);
    }
    if let Some(a) = aviso {
        app.mensaje(a);
    }
    if let Some(a) = lanzador.aviso {
        app.mensaje(a);
    }
    if lanzador.crear_cuenta {
        app.ir_a_crear_cuenta();
    }
    prevent_quit();
    app.ultimo_cuadro = get_time();
    let mut fps_t = get_time();
    let mut fps_n = 0u32;

    loop {
        let inicio = get_time();
        // Milisegundos desde el cuadro anterior (acotado: al minimizar o arrastrar la ventana
        // no hay cuadros y no queremos un salto enorme).
        let ms = ((inicio - app.ultimo_cuadro) * 1000.0).clamp(0.0, 100.0) as f32;
        app.ultimo_cuadro = inicio;
        fps_n += 1;
        if inicio - fps_t >= 0.5 {
            app.fps_suave = fps_n as f32 / (inicio - fps_t) as f32;
            fps_t = inicio;
            fps_n = 0;
        }

        cuadro(&mut app, ms);
        if demo {
            bench::demo_cuadro(&mut app);
        }

        if is_quit_requested() {
            app.salir_app = true;
        }
        if app.salir_app {
            if app.logged {
                app.enviar(ao_protocol::ClientPacket::Quit);
            }
            app.guardar_config();
            app.desconectar();
            registro::info("cerrando");
            break;
        }

        next_frame().await;

        // Tope de FPS (si no hay VSync o se quiere menos).
        frenar(inicio, app.cfg.video.fps_maximo);
    }
}

/// Espera lo que falte para que el cuadro que empezó en `inicio` no pase de `tope` por segundo (0: sin tope).
pub(crate) fn frenar(inicio: f64, tope: u32) {
    let falta = 1.0 / tope.max(1) as f64 - (get_time() - inicio);
    if tope > 0 && falta > 0.0 {
        std::thread::sleep(std::time::Duration::from_secs_f64(falta));
    }
}

/// Un cuadro del juego (entrada, red y dibujo), sin `next_frame`. Lo usa también la prueba de
/// rendimiento de las ventanas (`bench.rs`).
pub(crate) fn cuadro(app: &mut App, ms: f32) {
    app.ui.comenzar();
    // D-418: de a un tamaño de letra por cuadro, para que abrir una ventana no trabe.
    app.ui.precalentar_letras();
    if app.ui.madera.is_none() {
        app.ui.madera = app.r.incrustada("panel-madera");
    }
    app.preparar_estilo();
    app.precargar_imagenes();
    app.atender_pantalla();
    teclas_de_ventana(app);
    app.procesar_red();
    app.sello_revisar();

    // Con un aviso o "Conectando..." encima, la pantalla de abajo no recibe la entrada.
    // C-283: las Opciones también se abren antes de entrar.
    let opciones_afuera = app.pantalla != Pantalla::Juego && app.v.opciones.is_some();
    let tapada = app
        .ui
        .tomar_entrada(opciones_afuera || !app.mensajes.is_empty() || app.conectando || app.sello.preguntando() || app.codigo.abierto() || app.tutorial.abierto());
    match app.pantalla {
        Pantalla::Conectar => app.pantalla_conectar(),
        Pantalla::CrearCuenta => app.pantalla_crear_cuenta(),
        Pantalla::Recuperar => app.pantalla_recuperar(),
        Pantalla::Cuenta => {
            // D-207: con la confirmación de borrar abierta, la cuenta no recibe la entrada.
            let t = app.ui.tomar_entrada(app.borrar_pj.is_some());
            app.pantalla_cuenta();
            app.ui.devolver_entrada(t);
            app.dialogo_borrar_pj();
        }
        Pantalla::CrearPj => app.pantalla_crear_pj(),
        Pantalla::Juego => {
            // Con una ventana que toma el teclado (al empezar el cuadro) F4, F5 y M tampoco
            // llegan al juego (C-160).
            let tomado = app.v.alguna_modal() || !app.mensajes.is_empty() || app.tutorial.abierto();
            app.mundo.adelantar_graficos(&mut app.r);
            app.pantalla_juego(ms);
            if !tomado {
                app.teclas_globales();
            }
        }
    }
    if app.pantalla != Pantalla::Juego && app.mostrar_fps {
        app.ui.texto(
            &format!("FPS: {:.0}", app.fps_suave),
            4.0,
            586.0,
            11.0,
            WHITE,
        );
    }
    app.ui.devolver_entrada(tapada);
    if opciones_afuera {
        app.con_windows(App::v_opciones);
    }
    dibujar_conectando(app);
    if app.mensajes.is_empty() {
        app.dialogo_tutorial();
        app.dialogo_codigo();
        app.dialogo_sello();
    }
    dibujar_mensajes(app);
    app.cuidar_prueba_de_voz();
    app.ui.terminar();
    app.dibujar_cursor();
    app.sonidos_ambiente();
    app.son.atender();
}

/// Alt+Enter / F11 (pantalla completa) y F12 (captura, como el viejo).
fn teclas_de_ventana(app: &mut App) {
    let alt = is_key_down(KeyCode::LeftAlt) || is_key_down(KeyCode::RightAlt);
    // Las F con un macro asignado son del macro (F1..F11).
    let libre =
        |app: &App, n: &str| teclas::nombre_a_tecla(n).filter(|k| app.macro_en(*k).is_none());
    let f11 = libre(app, &app.cfg.teclas.pantalla_completa)
        .map(is_key_pressed)
        .unwrap_or(false)
        && app.ui.foco.is_none();
    if (alt && app.ui.enter) || f11 {
        app.ui.enter = false;
        app.cfg.video.pantalla_completa = !app.cfg.video.pantalla_completa;
        let modo = app.cfg.modo_pantalla();
        app.poner_modo_pantalla(modo);
        app.guardar_config();
    }
    let captura = libre(app, &app.cfg.teclas.captura)
        .map(is_key_pressed)
        .unwrap_or(false);
    if captura && app.ui.foco.is_none() {
        let dir = config::carpeta_exe().join("Capturas");
        let _ = std::fs::create_dir_all(&dir);
        let nombre = chrono::Local::now()
            .format("captura-%Y%m%d-%H%M%S.png")
            .to_string();
        let ruta = dir.join(nombre);
        get_screen_data().export_png(&ruta.to_string_lossy());
        if app.pantalla == Pantalla::Juego {
            app.aviso(format!("Captura guardada en {}", ruta.display()));
        }
    }
}

fn dibujar_conectando(app: &mut App) {
    if !app.conectando {
        return;
    }
    app.ui.rect(
        r(0.0, 0.0, ui::ANCHO, ui::ALTO),
        Color::new(0.0, 0.0, 0.0, 0.45),
    );
    let puntos = ".".repeat(((get_time() * 3.0) as usize) % 4);
    // C-195: el panel oscuro (antes `info.jpg`, el pergamino amarillo de `frmMensaje`, que el
    // dueño del juego encontró fuera de tono). Los puntos van rellenos con espacios para que el
    // texto no baile.
    let texto = format!(
        "Conectando con el servidor{}",
        puntos.clone() + &" ".repeat(3 - puntos.len())
    );
    if app
        .dialogo_oscuro(Some(app::NOMBRE_JUEGO), &texto, &["Cancelar"])
        .is_some()
    {
        app.desconectar();
    }
    app.ui.click_usado = true;
}

/// Mensajes del servidor o del cliente (`MsgBox`), uno por vez, con el panel oscuro (C-195;
/// antes `info.jpg` de `frmMensaje`).
fn dibujar_mensajes(app: &mut App) {
    let Some(m) = app.mensajes.front().cloned() else {
        return;
    };
    app.ui.rect(
        r(0.0, 0.0, ui::ANCHO, ui::ALTO),
        Color::new(0.0, 0.0, 0.0, 0.45),
    );
    let ok = app.dialogo_oscuro(None, &m, &["Aceptar"]).is_some();
    if ok || app.ui.enter || app.ui.escape {
        app.mensajes.pop_front();
        app.ui.enter = false;
        app.ui.escape = false;
    }
    app.ui.click_usado = true;
}

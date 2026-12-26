//! Actualización automática al abrir el juego (crate `ao-update`).
//!
//! Corre antes de cargar los recursos. Sólo se intenta si:
//! - el ejecutable trae la clave pública de firma (los builds del pipeline la traen; uno local
//!   no, y entonces no se busca nada),
//! - `[juego] actualizar_al_iniciar` está activado, y
//! - los recursos son los de la carpeta del ejecutable (si `carpeta_recursos` apunta a otro
//!   lado, por ejemplo al desarrollar, no se toca nada).
//!
//! Nunca impide jugar: si el servidor no responde o algo falla, se sigue con lo que hay.

use macroquad::prelude::*;

use crate::config::{self, Config};
use crate::registro;

/// Busca e instala actualizaciones mostrando el progreso. Devuelve un aviso para mostrarle al
/// jugador cuando hubo algo que contar (versión nueva instalada o un fallo).
pub async fn al_iniciar(cfg: &Config) -> Option<String> {
    if !cfg.juego.actualizar_al_iniciar {
        return None;
    }
    let exe_dir = config::carpeta_exe();
    let otra = cfg.juego.carpeta_recursos.trim();
    if !otra.is_empty() {
        let misma = std::fs::canonicalize(otra).ok() == std::fs::canonicalize(&exe_dir).ok();
        if !misma {
            registro::info("actualizaciones: los recursos están en otra carpeta; no se buscan");
            return None;
        }
    }
    let mut opc = match ao_update::Opciones::para_este_ejecutable(cfg.direccion_mundo()) {
        Ok(o) => o,
        Err(e) => {
            registro::error(&format!("actualizaciones: {e}"));
            return None;
        }
    };
    if opc.clave_publica.is_none() {
        registro::info("actualizaciones: ejecutable sin clave de firma; no se buscan");
        return None;
    }
    opc.timeout = std::time::Duration::from_secs(5);
    let tarea = ao_update::Tarea::iniciar(opc);
    let fuente = load_ttf_font_from_bytes(include_bytes!("../assets/DejaVuSans.ttf")).ok();
    let resultado = loop {
        if let Some(r) = tarea.resultado() {
            break r;
        }
        let p = tarea.progreso();
        dibujar(&p, fuente.as_ref());
        next_frame().await;
    };
    registro::info(&format!("actualizaciones: {}", resultado.mensaje()));
    match resultado {
        ao_update::Resultado::Actualizado {
            reiniciar: true, ..
        } => {
            // Se reemplazó el ejecutable: abrir el nuevo y cerrar éste.
            match std::env::current_exe().and_then(|exe| ao_update::reiniciar(&exe)) {
                Ok(()) => std::process::exit(0),
                Err(e) => Some(format!(
                    "Se instaló una versión nueva pero no se pudo reiniciar el juego ({e}). \
                     Cerralo y volvé a abrirlo."
                )),
            }
        }
        r @ ao_update::Resultado::Actualizado { .. } => Some(r.mensaje()),
        r @ ao_update::Resultado::Fallo(_) => Some(r.mensaje()),
        // Sin servidor: el aviso de conexión aparece al intentar entrar; no repetirlo.
        _ => None,
    }
}

fn dibujar(p: &ao_update::Progreso, fuente: Option<&Font>) {
    clear_background(Color::from_rgba(12, 10, 8, 255));
    let (w, h) = (screen_width(), screen_height());
    let texto = |s: &str, x: f32, y: f32, tam: u16, c: Color| {
        draw_text_ex(
            s,
            x,
            y,
            TextParams {
                font: fuente,
                font_size: tam,
                color: c,
                ..Default::default()
            },
        );
    };
    let ancho = (w * 0.6).clamp(240.0, 700.0);
    let x = (w - ancho) / 2.0;
    let y = h / 2.0;
    texto(p.fase.texto(), x, y - 20.0, 22, WHITE);
    draw_rectangle(x, y, ancho, 18.0, Color::from_rgba(40, 34, 26, 255));
    draw_rectangle(
        x,
        y,
        ancho * p.fraccion(),
        18.0,
        Color::from_rgba(200, 170, 40, 255),
    );
    draw_rectangle_lines(x, y, ancho, 18.0, 1.0, Color::from_rgba(120, 100, 70, 255));
    if p.bytes_total > 0 {
        let mb = |b: u64| b as f64 / 1_048_576.0;
        let t = format!("{:.1} / {:.1} MB", mb(p.bytes_hechos), mb(p.bytes_total));
        texto(&t, x, y + 42.0, 16, GRAY);
    }
}

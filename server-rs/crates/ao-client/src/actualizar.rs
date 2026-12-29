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
use crate::novedades::{self, Dia, Lista};
use crate::registro;
use crate::ui::{self, r, Ui};

/// Con este argumento se revisan todos los archivos al abrir (el botón Reparar del inicio, C-283).
const REPARAR: &str = "--reparar";

/// Los recursos son los de la carpeta del programa: los únicos que se actualizan.
fn carpeta_propia(cfg: &Config) -> bool {
    let otra = cfg.juego.carpeta_recursos.trim();
    otra.is_empty() || std::fs::canonicalize(otra).ok() == std::fs::canonicalize(config::carpeta_exe()).ok()
}

/// ¿Sirve de algo el botón Reparar?
pub fn puede_reparar(cfg: &Config) -> bool {
    ao_update::clave_publica_embebida().is_some() && carpeta_propia(cfg)
}

/// Cierra el juego y lo vuelve a abrir revisando los archivos. Sólo vuelve si no se pudo.
pub fn reparar() -> std::io::Result<()> {
    let exe = std::env::current_exe()?;
    let mut args: Vec<_> = std::env::args_os().skip(1).filter(|a| a != REPARAR).collect();
    args.push(REPARAR.into());
    std::process::Command::new(exe).args(args).spawn()?;
    std::process::exit(0)
}

/// Busca e instala actualizaciones mostrando el progreso. Devuelve un aviso para mostrarle al
/// jugador cuando hubo algo que contar (versión nueva instalada o un fallo).
pub async fn al_iniciar(cfg: &Config) -> Option<String> {
    let reparar = std::env::args_os().any(|a| a == REPARAR);
    if !cfg.juego.actualizar_al_iniciar && !reparar {
        return None;
    }
    if !carpeta_propia(cfg) {
        registro::info("actualizaciones: los recursos están en otra carpeta; no se buscan");
        return None;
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
    opc.reparar = reparar;
    // Las novedades se bajan primero, para leerlas mientras llega lo demás.
    opc.primero = Some(novedades::ARCHIVO.to_string());
    let mut p = Pantalla::nueva(novedades::de_la_carpeta(&opc.dir));
    let tarea = ao_update::Tarea::iniciar(opc);
    let resultado = loop {
        if let Some(r) = tarea.resultado() {
            break r;
        }
        p.dibujar(&tarea.progreso());
        next_frame().await;
    };
    registro::info(&format!("actualizaciones: {}", resultado.mensaje()));
    use ao_update::Resultado as Res;
    match resultado {
        Res::Actualizado { reiniciar: true, .. } | Res::Reparado { reiniciar: true, .. } => {
            // Se reemplazó el ejecutable: abrir el nuevo y cerrar éste.
            match std::env::current_exe().and_then(|exe| ao_update::reiniciar(&exe)) {
                Ok(()) => std::process::exit(0),
                Err(e) => Some(format!(
                    "Se instaló una versión nueva pero no se pudo reiniciar el juego ({e}). \
                     Cerralo y volvé a abrirlo."
                )),
            }
        }
        r @ (Res::Actualizado { .. } | Res::Reparado { .. } | Res::Fallo(_)) => Some(r.mensaje()),
        r if reparar => Some(r.mensaje()),
        // Sin servidor: el aviso de conexión aparece al intentar entrar; no repetirlo.
        _ => None,
    }
}

/// La pantalla de actualización: el fondo de carga del juego, lo que trae el parche y la barra.
struct Pantalla {
    ui: Option<Ui>,
    fondo: Option<Texture2D>,
    /// Las novedades que ya tenía el jugador.
    viejas: Vec<Dia>,
    /// Las que trae el parche y no vio.
    nuevas: Option<Vec<Dia>>,
    lista: Lista,
}

impl Pantalla {
    fn nueva(viejas: Vec<Dia>) -> Self {
        let letra = |b: &[u8]| load_ttf_font_from_bytes(b).ok();
        let ui = letra(include_bytes!("../assets/DejaVuSans.ttf"))
            .zip(letra(include_bytes!("../assets/DejaVuSans-Bold.ttf")))
            .map(|(f, n)| Ui::new(f, n));
        Self { ui, fondo: crate::recursos::textura_incrustada("cargando"), viejas, nuevas: None, lista: Lista::default() }
    }

    fn dibujar(&mut self, p: &ao_update::Progreso) {
        clear_background(BLACK);
        let Some(ui) = &mut self.ui else { return };
        ui.comenzar();
        if let Some(t) = &self.fondo {
            ui.imagen(t, r(0.0, 0.0, ui::ANCHO, ui::ALTO), WHITE);
        }
        if let (None, Some(a)) = (&self.nuevas, &p.adelanto) {
            let t = std::fs::read_to_string(a).unwrap_or_default();
            self.nuevas = Some(novedades::sin_ver(novedades::leer(&t), &self.viejas));
        }
        if let Some(dias) = self.nuevas.as_ref().filter(|d| !d.is_empty()) {
            let a = r(100.0, 168.0, 600.0, 316.0);
            ui.rect(a, Color::new(0.0, 0.0, 0.0, 0.72));
            ui.borde(a, Color::new(0.75, 0.65, 0.45, 0.55));
            ui.texto_centrado("Lo nuevo en esta actualización", 400.0, a.y + 8.0, 15.0, ui::M_TITULO);
            self.lista.dibujar(ui, dias, r(a.x + 6.0, a.y + 32.0, a.w - 12.0, a.h - 38.0), &|_| None);
        }
        let (arriba, abajo) = textos(p);
        let arriba = ui.acortar(&arriba, 480.0, 13.0);
        ui.texto_contorno(&arriba, 146.0, 508.0, 13.0, ui::M_TEXTO, true);
        // El hueco tallado del fondo.
        let b = r(143.0, 532.0, 514.0, 48.0);
        ui.rect(b, Color::new(0.0, 0.0, 0.0, 0.45));
        let f = p.fraccion().clamp(0.0, 1.0);
        ui.rect_degradado(r(b.x, b.y, b.w * f, b.h), Color::new(0.80, 0.62, 0.22, 0.95), Color::new(0.42, 0.28, 0.07, 0.95));
        ui.texto_caja(&abajo, b, ui::Alin::Centro, 14.0, WHITE, true, ui::Trazo::Contorno);
        ui.terminar();
    }
}

/// Lo que se dice arriba de la barra y adentro.
fn textos(p: &ao_update::Progreso) -> (String, String) {
    let mb = |b: u64| b as f64 / 1_048_576.0;
    let arriba = if p.archivos_total == 0 || p.archivo.is_empty() {
        p.fase.texto().to_string()
    } else {
        let n = (p.archivos_hechos + 1).min(p.archivos_total);
        format!("{} Archivo {n} de {}: {}", p.fase.texto(), p.archivos_total, p.archivo)
    };
    let abajo = if p.bytes_total == 0 {
        String::new()
    } else {
        format!("{:.0} %  ·  {:.1} de {:.1} MB", (p.fraccion() * 100.0).floor(), mb(p.bytes_hechos), mb(p.bytes_total))
    };
    (arriba, abajo)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_barra_dice_que_archivo_baja() {
        let mut p = ao_update::Progreso { fase: ao_update::Fase::Descargando, ..Default::default() };
        assert_eq!(textos(&p), (p.fase.texto().to_string(), String::new()));
        p.archivo = "Graficos/12.bmp".into();
        (p.archivos_hechos, p.archivos_total) = (3, 146);
        (p.bytes_hechos, p.bytes_total) = (1_048_576, 4 * 1_048_576);
        let (a, b) = textos(&p);
        assert!(a.ends_with("Archivo 4 de 146: Graficos/12.bmp"), "{a}");
        assert_eq!(b, "25 %  ·  1.0 de 4.0 MB");
        p.archivos_hechos = 146;
        assert!(textos(&p).0.contains("146 de 146"));
    }
}

//! Ventanas del cliente viejo que faltaban: `frmForo` (leer y publicar), `frmCorreo`,
//! `frmMessageTxt` (mensajes predefinidos) y `frmtip` (consejo al entrar).

use ao_protocol::ClientPacket as C;
use macroquad::prelude::*;

use crate::app::*;
use crate::clasica_ventanas::{centrado, sub, FILA};
use crate::ui::{self, r, OpcCampo};

/// `Left$(MiMensaje(1).Text, 450)` de `frmForo`.
pub const MAX_MENSAJE_FORO: usize = 450;
pub const MAX_TITULO_FORO: usize = 35;
/// Cantidad de mensajes predefinidos (`frmMessageTxt`).
pub const MAX_MENSAJES_RAPIDOS: usize = 10;

/// Título y texto listos para `ForumPost`, o por qué no se puede publicar.
pub fn preparar_mensaje_foro(titulo: &str, texto: &str) -> Result<(String, String), &'static str> {
    let titulo = titulo.trim();
    let texto = texto.trim();
    if titulo.is_empty() {
        return Err("Escribí un título para el mensaje.");
    }
    if texto.is_empty() {
        return Err("Escribí el mensaje.");
    }
    // El servidor guarda el mensaje en un archivo de texto: los renglones van con `\r\n`.
    let cuerpo: String = texto.chars().take(MAX_MENSAJE_FORO).collect::<String>().replace('\n', "\r\n");
    Ok((titulo.chars().take(MAX_TITULO_FORO).collect(), cuerpo))
}

/// Consejos de `frmtip`.
pub const CONSEJOS: [&str; 16] = [
    "Con F1 a F11 tenés macros: hacé clic derecho en un cuadro de abajo para asignarle un comando, un hechizo o un objeto.",
    "Arrastrá objetos y hechizos a la barra de atajos y usalos con las teclas 1 a 0.",
    "El seguro (tecla * del teclado numérico) evita que ataques por error a un ciudadano de tu bando.",
    "Si morís, buscá un sacerdote o usá la runa: te lleva al sacerdote de tu ciudad de hogar.",
    "Escribí /HOGAR frente a un sacerdote para que esa ciudad sea tu hogar.",
    "Las ciudades de tu facción son zona segura para vos; en las enemigas los guardias te atacan.",
    "Guardá lo que no uses en la bóveda del banquero: al morir se cae lo que llevás encima.",
    "Con /MEDITAR (F6) recuperás maná. Comer y beber te devuelve la energía.",
    "Para trabajar equipá la herramienta, apretá U y hacé clic en el árbol, el yacimiento o el agua. F8 repite solo.",
    "Alt+Mayús+1 a Alt+Mayús+0 dicen tus mensajes predefinidos (escribí /MENSAJES para cambiarlos).",
    "Con /CREARPARTY formás un grupo: la experiencia se reparte entre los que están cerca y tus compañeros se ven en verde en el minimapa.",
    "El mapa del mundo (botón del menú) muestra dónde estás, las ciudades de cada facción y las criaturas de cada zona.",
    "Los objetos que no podés usar por tu clase o raza se ven en rojo en el inventario.",
    "Escribí \\nombre y el mensaje para hablarle en privado a alguien que tengas a la vista.",
    "En Opciones (F5) → Video podés jugar en pantalla completa sin bordes para compartir pantalla sin que se congele.",
    "Si te perdés, /GM le pide ayuda a un Game Master y /DENUNCIAR avisa de un problema.",
];

impl App {
    // ------------------------------------------------------------------ frmForo

    /// `ShowForumForm`: abre el foro con los mensajes que llegaron en `AddForumMsg`.
    pub fn abrir_foro(&mut self) {
        let mensajes = std::mem::take(&mut self.v.foro);
        self.v.foro_v = Some(VForo { mensajes, ..Default::default() });
    }

    /// `frmForo` (410×457): la lista de títulos; un clic abre el mensaje; *Dejar Mensaje* pasa
    /// a redactar y, con título y texto, manda `ForumPost`.
    pub fn v_foro(&mut self) {
        let Some(mut v) = self.v.foro_v.take() else { return };
        let a = centrado(410.0, 457.0);
        if self.ventana(a, "Foro") || self.ui.escape {
            self.ui.escape = false;
            self.ui.foco = None;
            return;
        }
        let caja = sub(a, 22.0, 19.0, 362.0, 368.0);
        match v.modo {
            2 => {
                self.ui.texto_ex("Título", a.x + 22.0, a.y + 3.0, 11.0, BLACK, true);
                self.ui.campo("foro.titulo", sub(a, 22.0, 19.0, 360.0, 23.0), &mut v.titulo, OpcCampo { clave: false, max: MAX_TITULO_FORO, solo_numeros: false });
                self.ui.texto("Mensaje", a.x + 22.0, a.y + 51.0, 11.0, BLACK);
                self.ui.campo_multilinea("foro.texto", sub(a, 22.0, 67.0, 360.0, 320.0), &mut v.texto, MAX_MENSAJE_FORO);
                let n = v.texto.chars().count();
                let t = format!("{n} / {MAX_MENSAJE_FORO}");
                let w = self.ui.ancho_texto(&t, 10.0);
                self.ui.texto(&t, a.x + 382.0 - w, a.y + 391.0, 10.0, ui::C_GRIS);
            }
            1 => {
                let (titulo, texto) = v.sel.and_then(|i| v.mensajes.get(i).cloned()).unwrap_or_default();
                let mut filas = vec![titulo, String::new()];
                for l in texto.split('\n') {
                    let l = l.trim_end_matches('\r');
                    if l.is_empty() {
                        filas.push(String::new());
                    } else {
                        filas.extend(self.ui.envolver(l, caja.w - 26.0, 11.0));
                    }
                }
                self.ui.lista(caja, &filas, None, &mut v.scroll_texto, FILA);
            }
            _ => {
                let titulos: Vec<String> = v.mensajes.iter().map(|(t, _)| t.clone()).collect();
                if let Some((i, _)) = self.ui.lista(caja, &titulos, v.sel, &mut v.scroll, FILA) {
                    // `List_Click`: muestra el mensaje.
                    v.sel = Some(i);
                    v.modo = 1;
                    v.scroll_texto = 0;
                }
                if titulos.is_empty() {
                    self.ui.texto_centrado("No hay mensajes en este foro.", caja.x + caja.w / 2.0, caja.y + 12.0, 11.0, ui::C_GRIS);
                }
            }
        }
        let y = 422.0;
        // `Command1`: la primera vez abre la redacción; con el mensaje escrito lo publica.
        let listo = v.modo != 2 || (!v.titulo.trim().is_empty() && !v.texto.trim().is_empty());
        if self.ui.boton_ex(sub(a, 23.0, y, 104.0, 25.0), "Dejar Mensaje", listo) {
            if v.modo != 2 {
                v.modo = 2;
                self.ui.foco = Some(ui::id("foro.titulo"));
            } else {
                match preparar_mensaje_foro(&v.titulo, &v.texto) {
                    Ok((title, msg)) => {
                        self.enviar(C::ForumPost { title: title.clone(), msg });
                        v.mensajes.push((title, std::mem::take(&mut v.texto)));
                        v.titulo.clear();
                        v.modo = 0;
                        v.sel = None;
                        self.ui.foco = None;
                    }
                    Err(e) => self.mensaje(e),
                }
            }
        }
        if self.ui.boton(sub(a, 147.0, y, 104.0, 25.0), "Lista de mensajes") {
            v.modo = 0;
            self.ui.foco = None;
        }
        if self.ui.boton(sub(a, 280.0, y, 104.0, 25.0), "Cerrar") {
            self.ui.foco = None;
            return;
        }
        self.v.foro_v = Some(v);
    }

    // ------------------------------------------------------------------ frmCorreo

    /// `frmCorreo` (480×460). En el cliente viejo esta ventana no mandaba ningún paquete y el
    /// servidor (VB6 y Rust) sólo tiene `ShowCorreo`: no hay forma de enviar, listar, borrar ni
    /// retirar. Queda la ventana igual a la vieja, con el borrador armado, para cuando el
    /// servidor tenga el correo de CoverAO V0.9 (`EnviarCorreo` / `CorreoList`).
    pub fn v_correo(&mut self) {
        let Some(mut v) = self.v.correo.take() else { return };
        let a = centrado(480.0, 460.0);
        if self.ventana(a, "Correo") || self.ui.escape {
            self.ui.escape = false;
            self.ui.foco = None;
            return;
        }
        // Mensajes recibidos.
        let f = sub(a, 8.0, 0.0, 465.0, 209.0);
        self.ui.marco(f, "Mensaje");
        self.ui.lista(sub(f, 16.0, 16.0, 145.0, 186.0), &[], None, &mut v.scroll_msg, FILA);
        let texto = sub(f, 168.0, 16.0, 281.0, 95.0);
        self.ui.lista(texto, &[], None, &mut 0, FILA);
        let nota = "No tenés mensajes. El servidor todavía no tiene el correo: los buzones no entregan ni reciben nada.";
        for (i, l) in self.ui.envolver(nota, texto.w - 14.0, 11.0).iter().enumerate().take(6) {
            self.ui.texto(l, texto.x + 6.0, texto.y + 6.0 + i as f32 * 14.0, 11.0, ui::C_GRIS);
        }
        self.ui.boton_ex(sub(f, 336.0, 128.0, 113.0, 33.0), "Borrar", false);
        self.ui.boton_ex(sub(f, 336.0, 168.0, 113.0, 33.0), "Guardar Item", false);
        // Enviar.
        let f = sub(a, 8.0, 216.0, 465.0, 241.0);
        self.ui.marco(f, "Enviar Mensaje");
        self.ui.texto("Para:", f.x + 8.0, f.y + 24.0, 11.0, BLACK);
        self.ui.campo("correo.para", sub(f, 8.0, 40.0, 129.0, 19.0), &mut v.para, OpcCampo { clave: false, max: 30, solo_numeros: false });
        self.ui.texto("Mensaje:", f.x + 8.0, f.y + 64.0, 11.0, BLACK);
        self.ui.campo_multilinea("correo.mensaje", sub(f, 8.0, 80.0, 129.0, 145.0), &mut v.mensaje, 300);
        self.ui.texto("Adjuntar Item", f.x + 160.0, f.y + 18.0, 11.0, BLACK);
        let inv: Vec<String> = self.inv.iter().map(|i| if i.vacio() { String::new() } else { i.nombre.clone() }).collect();
        if let Some((i, _)) = self.ui.lista(sub(f, 144.0, 40.0, 161.0, 186.0), &inv, v.sel_inv, &mut v.scroll_inv, FILA) {
            v.sel_inv = if v.sel_inv == Some(i) || self.inv[i].vacio() { None } else { Some(i) };
        }
        let pic = sub(f, 320.0, 40.0, 41.0, 41.0);
        self.ui.rect(pic, BLACK);
        self.ui.borde3d(pic, false);
        let elegido = v.sel_inv.and_then(|i| self.inv.get(i).cloned()).filter(|i| !i.vacio());
        if let Some(it) = &elegido {
            self.grh_ui(it.grh as i32, pic.x + 4.0, pic.y + 4.0, 32.0, 32.0, WHITE);
        }
        self.ui.texto("Cantidad:", f.x + 320.0, f.y + 96.0, 11.0, BLACK);
        self.ui.campo("correo.cantidad", sub(f, 320.0, 120.0, 129.0, 19.0), &mut v.cantidad, OpcCampo { clave: false, max: 5, solo_numeros: true });
        if let (Some(it), Ok(n)) = (&elegido, v.cantidad.trim().parse::<i32>()) {
            if n > it.cantidad {
                v.cantidad = it.cantidad.to_string();
            }
        }
        if self.ui.boton(sub(f, 328.0, 152.0, 105.0, 33.0), "Limpiar") {
            v = VCorreo::default();
            self.ui.foco = None;
        }
        if self.ui.boton(sub(f, 328.0, 192.0, 105.0, 33.0), "Enviar") {
            self.mensaje("El correo todavía no funciona: el servidor no tiene con qué recibir el mensaje. Tu borrador queda en la ventana.");
        }
        self.v.correo = Some(v);
    }

    // ------------------------------------------------------------------ frmMessageTxt

    /// Los 10 mensajes predefinidos, completando con vacíos.
    pub fn mensajes_rapidos(&self) -> Vec<String> {
        let mut m = self.cfg.juego.mensajes.clone();
        m.resize(MAX_MENSAJES_RAPIDOS, String::new());
        m
    }

    /// `frmMessageTxt` (306×297): diez campos, *Guardar* y *Cancelar*.
    pub fn v_mensajes_rapidos(&mut self) {
        let Some(mut m) = self.v.mensajes_rapidos.take() else { return };
        let a = centrado(306.0, 311.0);
        if self.ventana(a, "Mensajes Predefinidos") || self.ui.escape {
            self.ui.escape = false;
            self.ui.foco = None;
            return;
        }
        m.resize(MAX_MENSAJES_RAPIDOS, String::new());
        for (i, t) in m.iter_mut().enumerate() {
            let y = 14.0 + i as f32 * 24.0;
            self.ui.texto(&format!("Mensaje {}:", i + 1), a.x + 8.0, a.y + y + 3.0, 11.0, BLACK);
            self.ui.campo(&format!("mensaje.{i}"), sub(a, 72.0, y, 227.0, 19.0), t, OpcCampo { clave: false, max: 120, solo_numeros: false });
        }
        self.ui.texto_centrado("Alt+Mayús+1 ... Alt+Mayús+0 dicen cada mensaje.", a.x + a.w / 2.0, a.y + 256.0, 10.0, ui::C_GRIS);
        if self.ui.boton(sub(a, 8.0, 274.0, 137.0, 30.0), "Guardar") {
            while m.last().is_some_and(|t| t.trim().is_empty()) {
                m.pop();
            }
            self.cfg.juego.mensajes = m;
            self.guardar_config();
            self.ui.foco = None;
            return;
        }
        if self.ui.boton(sub(a, 163.0, 274.0, 137.0, 30.0), "Cancelar") {
            self.ui.foco = None;
            return;
        }
        self.v.mensajes_rapidos = Some(m);
    }

    /// Alt+Mayús+1 ... Alt+Mayús+0 (Alt+número solo lanza el hechizo de esa posición): dice el mensaje predefinido (pasa por [`App::comando`], así que también
    /// puede ser un comando o empezar con `;` o `-`).
    pub fn atender_mensajes_rapidos(&mut self) {
        let alt = is_key_down(KeyCode::LeftAlt) || is_key_down(KeyCode::RightAlt);
        let mayus = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
        if !(alt && mayus) {
            return;
        }
        let Some(i) = crate::atajos::TECLAS.iter().position(|k| is_key_pressed(*k)) else { return };
        let Some(t) = self.cfg.juego.mensajes.get(i).map(|t| t.trim().to_string()).filter(|t| !t.is_empty()) else {
            self.aviso(format!("El mensaje {} está vacío. Escribí /MENSAJES para definirlo.", i + 1));
            return;
        };
        self.comando(&t);
    }

    // ------------------------------------------------------------------ frmtip

    /// Al entrar al juego: elige un consejo (si están activados y todavía no se mostró).
    pub fn dar_consejo(&mut self) {
        if !self.cfg.juego.consejos || self.ya_dio_consejo {
            return;
        }
        self.ya_dio_consejo = true;
        self.v.consejo = Some(macroquad::rand::gen_range(0, CONSEJOS.len()));
    }

    /// `frmtip` (312×131): el consejo, *Aceptar* y "Mostrar próxima vez".
    pub fn v_consejo(&mut self) {
        let Some(i) = self.v.consejo else { return };
        let a = centrado(312.0, 131.0);
        if self.ventana(a, "Consejo") {
            self.v.consejo = None;
            return;
        }
        let texto = CONSEJOS[i % CONSEJOS.len()];
        for (k, l) in self.ui.envolver(texto, 287.0, 12.0).iter().enumerate().take(5) {
            self.ui.texto_ex(l, a.x + 10.0, a.y + 8.0 + k as f32 * 16.0, 12.0, BLACK, true);
        }
        let mut mostrar = self.cfg.juego.consejos;
        if self.ui.casilla(a.x + 136.0, a.y + 109.0, "Mostrar próxima vez", &mut mostrar) {
            self.cfg.juego.consejos = mostrar;
            self.guardar_config();
        }
        if self.ui.boton(r(a.x + 8.0, a.y + 105.0, 79.0, 20.0), "Aceptar") {
            self.v.consejo = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mensaje_del_foro() {
        assert!(preparar_mensaje_foro("", "hola").is_err());
        assert!(preparar_mensaje_foro("Venta", "   ").is_err());
        let (t, m) = preparar_mensaje_foro("  Venta de espadas ", "Vendo.\nPrecio a convenir.").unwrap();
        assert_eq!(t, "Venta de espadas");
        assert_eq!(m, "Vendo.\r\nPrecio a convenir.");
        let largo = "ñ".repeat(600);
        let (t, m) = preparar_mensaje_foro(&largo, &largo).unwrap();
        assert_eq!(t.chars().count(), MAX_TITULO_FORO);
        assert_eq!(m.chars().count(), MAX_MENSAJE_FORO);
    }

    #[test]
    fn consejos_cortos() {
        // Tienen que entrar en las cinco líneas de `frmtip`.
        assert!(CONSEJOS.iter().all(|c| !c.is_empty() && c.chars().count() <= 170));
    }
}

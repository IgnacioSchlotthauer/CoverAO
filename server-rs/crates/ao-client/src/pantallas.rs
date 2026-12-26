//! Pantallas antes de entrar al juego: conectar, crear cuenta, cuenta (lista de personajes)
//! y crear personaje. Usan los fondos del cliente viejo (`Interfaces/*.jpg`, 800×600) con los
//! controles en las mismas posiciones que los formularios VB6.

use ao_protocol::ClientPacket;
use macroquad::prelude::*;

use crate::app::*;
use crate::ui::{self, r, OpcCampo, R};

/// Rangos de cabezas (hombre, mujer) por raza (`DameOpciones`).
const CABEZAS: [((i16, i16), (i16, i16)); 6] = [
    ((1, 30), (70, 80)),
    ((101, 121), (170, 189)),
    ((202, 212), (270, 278)),
    ((401, 409), (470, 481)),
    ((301, 315), (370, 373)),
    ((501, 514), (570, 573)),
];

/// Modificadores de raza de fábrica (fuerza, agilidad, inteligencia, carisma, constitución), los
/// de `Servidor/Dat/Balance.dat [MODRAZA]`, en el orden de [`RAZAS`]. Se usan sólo si
/// `Init/coverao-datos.json` no los trae (ver [`mod_raza`]).
pub const MOD_RAZA: [[i32; 5]; 6] = [
    [2, 1, 1, 0, 2],
    [0, 3, 3, 2, 0],
    [1, 0, 2, -1, 1],
    [-5, 2, 4, 0, -1],
    [3, -1, -7, -1, 4],
    [5, -2, -6, -4, 3],
];

/// Modificadores de la raza `raza` (índice de [`RAZAS`]) que suma el servidor al crear el
/// personaje: los de `Balance.dat` que vienen en los datos del juego (se publican con cada
/// parche, así reflejan lo que se edite en el servidor) o, si no están, los de fábrica.
pub fn mod_raza(datos: Option<&crate::datos_juego::DatosJuego>, raza: usize) -> [i32; 5] {
    let raza = raza.min(RAZAS.len() - 1);
    datos
        .and_then(|d| d.mod_raza(RAZAS[raza]))
        .unwrap_or(MOD_RAZA[raza])
}

/// Retratos de `Interfaces/` de los familiares que puede elegir cada clase (los de
/// `familiares::tipos_de_clase` del servidor, D-351, con las imágenes de `ListaFamiliares` de
/// `frmCrearPersonaje`). Vacío: la clase no tiene familiar.
pub fn familiares_de_clase(clase: &str) -> &'static [&'static str] {
    match clase {
        "Mago" => &["elefuego", "eleagua", "eletierra", "ely", "fatuo"],
        "Clérigo" | "Bardo" | "Nigromante" => &["elefuego", "eleagua", "eletierra", "ely"],
        "Druida" => &[
            "oso",
            "lobo",
            "ent",
            "tigre",
            "elefuego",
            "eleagua",
            "eletierra",
            "ely",
        ],
        "Cazador" => &["lobo", "tigre", "oso", "ent"],
        _ => &[],
    }
}

/// Una criatura que se puede elegir de familiar: el retrato de `Interfaces/`, la plantilla de
/// `NPCs.dat` que entiende el servidor (`familiares::NPC_*`), el nombre y la descripción de la
/// pantalla de Expansiones (`familiares::descripcion_tipo`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Criatura {
    pub retrato: &'static str,
    pub npc: i16,
    pub nombre: &'static str,
    pub descripcion: &'static str,
}

pub const CRIATURAS: [Criatura; 9] = [
    Criatura {
        retrato: "elefuego",
        npc: 128,
        nombre: "Elemental de fuego",
        descripcion: "Hecho de puro fuego, lanzará tormentas sobre tus contrincantes.",
    },
    Criatura {
        retrato: "eleagua",
        npc: 127,
        nombre: "Elemental de agua",
        descripcion: "Con su cuerpo acuoso paralizará a tus enemigos.",
    },
    Criatura {
        retrato: "eletierra",
        npc: 129,
        nombre: "Elemental de tierra",
        descripcion: "Sus fuertes brazos inmovilizarán cualquier criatura viviente.",
    },
    Criatura {
        retrato: "ely",
        npc: 132,
        nombre: "Ely",
        descripcion: "Te protegerá constantemente con sus conjuros defensivos.",
    },
    Criatura {
        retrato: "fatuo",
        npc: 126,
        nombre: "Fuego fatuo",
        descripcion: "Débil pero con gran poder mágico, siempre estará a tu lado.",
    },
    Criatura {
        retrato: "tigre",
        npc: 130,
        nombre: "Tigre",
        descripcion: "Poseen grandes y filosas garras para atacar a tus oponentes.",
    },
    Criatura {
        retrato: "lobo",
        npc: 133,
        nombre: "Lobo",
        descripcion: "Astutos y arrogantes, su mordedura causa estragos en sus víctimas.",
    },
    Criatura {
        retrato: "oso",
        npc: 131,
        nombre: "Oso pardo",
        descripcion: "Se caracterizan por ser territoriales y muy resistentes.",
    },
    Criatura {
        retrato: "ent",
        npc: 145,
        nombre: "Ent",
        descripcion: "¡Esta robusta criatura te defenderá cual muro de piedra!",
    },
];

/// La criatura del retrato `retrato`.
pub fn criatura(retrato: &str) -> Option<&'static Criatura> {
    CRIATURAS.iter().find(|c| c.retrato == retrato)
}

/// Largo máximo del nombre del familiar (`familiares::MAX_NOMBRE` del servidor).
pub const MAX_NOMBRE_FAMILIAR: usize = 20;

/// Nombre aceptable para el familiar, como lo valida el servidor (`familiares::nombre_valido` y
/// distinto del personaje): letras sin acentos y espacios, hasta 20.
pub fn nombre_familiar_valido(n: &str, personaje: &str) -> bool {
    let n = n.split_whitespace().collect::<Vec<_>>().join(" ");
    !n.is_empty()
        && n.chars().count() <= MAX_NOMBRE_FAMILIAR
        && n.chars().all(|c| c.is_ascii_alphabetic() || c == ' ')
        && !n.eq_ignore_ascii_case(personaje.trim())
}

pub const PREGUNTAS: [&str; 4] = [
    "¿Lugar de Nacimiento?",
    "¿Nombre de Mascota?",
    "¿Pelicula Favorita?",
    "¿Nombre del Padre/Madre?",
];

pub const PUNTOS_SKILLS: u8 = 10;
pub const PUNTOS_ATRIBUTOS: u8 = 40;

/// Lo mismo que valida el servidor al crear (D-079): cada atributo entre 6 y 18 y la suma no
/// más de 70 (5 × 6 + [`PUNTOS_ATRIBUTOS`]).
pub fn atributos_validos(a: &[u8; 5]) -> bool {
    a.iter().all(|v| (6..=18).contains(v))
        && a.iter().map(|&v| v as u32).sum::<u32>() <= 5 * 6 + PUNTOS_ATRIBUTOS as u32
}

#[derive(Clone, Debug)]
pub struct CrearPj {
    pub nombre: String,
    pub raza: usize,
    pub genero: usize,
    pub clase: usize,
    pub cabeza: i16,
    pub atributos: [u8; 5],
    pub skills: [u8; NUM_SKILLS],
    /// Índice en `HOGARES`.
    pub hogar: usize,
    /// C-195: el familiar elegido (índice en [`familiares_de_clase`]); `None`: se elige en el
    /// juego con /FAMILIAR.
    pub familiar: Option<usize>,
    /// Nombre del familiar (vacío: el de la criatura; se pone en el juego).
    pub nombre_familiar: String,
}

/// Ciudades de hogar que se pueden elegir al crear el personaje: (sección de Ciudades.Dat,
/// desde 1; nombre; bando con el que nace; color del nick). El servidor da la alineación por
/// la facción de la ciudad (D-094/D-106): Nix → ciudadano, Illiandor → republicano,
/// Rinkel (neutral) → renegado.
type Hogar = (u8, &'static str, &'static str, (u8, u8, u8));
pub const HOGARES: [Hogar; 3] = [
    (1, "Nix", "Sagrada Orden · Ciudadano", (110, 165, 255)),
    (7, "Illiandor", "Milicia · Republicano", (255, 155, 50)),
    (8, "Rinkel", "Neutral · Renegado", (175, 175, 175)),
];

impl Default for CrearPj {
    fn default() -> Self {
        CrearPj {
            nombre: String::new(),
            raza: 0,
            genero: 0,
            clase: 2,
            cabeza: 1,
            atributos: [6; 5],
            skills: [0; NUM_SKILLS],
            hogar: 0,
            familiar: None,
            nombre_familiar: String::new(),
        }
    }
}

impl CrearPj {
    pub fn rango_cabezas(&self) -> (i16, i16) {
        let r = CABEZAS[self.raza.min(5)];
        if self.genero == 0 {
            r.0
        } else {
            r.1
        }
    }
    pub fn puntos_atributos(&self) -> i32 {
        PUNTOS_ATRIBUTOS as i32 - self.atributos.iter().map(|&a| a as i32 - 6).sum::<i32>()
    }
    pub fn puntos_skills(&self) -> i32 {
        PUNTOS_SKILLS as i32 - self.skills.iter().map(|&s| s as i32).sum::<i32>()
    }
    /// Las criaturas que puede elegir la clase elegida.
    pub fn criaturas(&self) -> Vec<&'static Criatura> {
        familiares_de_clase(CLASES[self.clase.min(CLASES.len() - 1)])
            .iter()
            .filter_map(|r| criatura(r))
            .collect()
    }

    /// Flechas del familiar: recorren "elegir en el juego" y las criaturas de la clase.
    pub fn mover_familiar(&mut self, d: i32) {
        let n = self.criaturas().len() as i32;
        if n == 0 {
            self.familiar = None;
            return;
        }
        let actual = self.familiar.map(|i| (i as i32 + 1).min(n)).unwrap_or(0);
        let nuevo = (actual + d).rem_euclid(n + 1);
        self.familiar = if nuevo == 0 {
            None
        } else {
            Some(nuevo as usize - 1)
        };
    }

    /// Al cambiar de clase la elección del familiar se borra (cada clase tiene sus criaturas).
    pub fn cambiar_clase(&mut self, d: i32) {
        let nueva = ((self.clase as i32 + d).rem_euclid(CLASES.len() as i32)) as usize;
        if nueva != self.clase {
            self.clase = nueva;
            self.familiar = None;
        }
    }

    /// La criatura elegida, si la clase tiene familiar.
    pub fn criatura_elegida(&self) -> Option<&'static Criatura> {
        self.familiar.and_then(|i| self.criaturas().get(i).copied())
    }

    /// Lo que se manda al servidor en `FamiliarInicial`: la plantilla y el nombre (vacío si no
    /// escribió uno válido: se pone en el juego). `None` si no eligió.
    pub fn familiar_a_enviar(&self) -> Option<(i16, String)> {
        let c = self.criatura_elegida()?;
        let n = self
            .nombre_familiar
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let n = if nombre_familiar_valido(&n, &self.nombre) {
            n
        } else {
            String::new()
        };
        Some((c.npc, n))
    }

    /// Error del nombre del familiar escrito (vacío está bien: se pone en el juego).
    pub fn error_nombre_familiar(&self) -> Option<&'static str> {
        if self.criatura_elegida().is_none()
            || self.nombre_familiar.trim().is_empty()
            || nombre_familiar_valido(&self.nombre_familiar, &self.nombre)
        {
            return None;
        }
        Some("Nombre del familiar inválido: sólo letras (sin acentos ni ñ) y espacios, hasta 20, y distinto del personaje.")
    }

    pub fn ajustar_cabeza(&mut self) {
        let (a, b) = self.rango_cabezas();
        if self.cabeza < a || self.cabeza > b {
            self.cabeza = a;
        }
    }
}

/// Nombre válido (como `AsciiValidos` del servidor: letras sin acentos y espacios).
pub fn nombre_valido(n: &str) -> bool {
    !n.trim().is_empty() && n.chars().all(|c| c == ' ' || c.is_ascii_alphabetic())
}

impl App {
    /// Zona clickeable invisible sobre un fondo (resalta al pasar el mouse).
    pub fn zona(&mut self, a: R) -> bool {
        let dentro = a.contiene(self.ui.mouse) && !self.ui.click_usado;
        if dentro {
            self.ui.rect(a, Color::new(1.0, 0.85, 0.5, 0.12));
            self.ui.borde(a, Color::new(1.0, 0.85, 0.5, 0.5));
        }
        if dentro && self.ui.click {
            self.ui.click_usado = true;
            self.son.wav_nombre("click", 0);
            return true;
        }
        false
    }

    /// Dibuja un gráfico en coordenadas de la interfaz (800×600), escalado.
    pub fn grh_ui(&mut self, grh: i32, x: f32, y: f32, w: f32, h: f32, color: Color) {
        let (sx, sy, s) = (self.ui.x(x), self.ui.y(y), self.ui.escala);
        self.r
            .dibujar_grh_escalado(grh, 0, sx, sy, w * s, h * s, color, 0.0);
    }

    /// Gráfico con su tamaño natural, apoyado abajo y centrado sobre la baldosa (`tx`, `ty`)
    /// (como `Draw_Grh` con centrado).
    fn grh_ui_centrado(&mut self, grh: i32, tx: f32, ty: f32) {
        if grh <= 0 {
            return;
        }
        let (w, h) = self.r.tamano(grh);
        if w <= 0.0 {
            return;
        }
        let x = if w == 32.0 {
            tx
        } else {
            tx - (w / 32.0 * 16.0).floor() + 16.0
        };
        let y = if h == 32.0 { ty } else { ty - h + 32.0 };
        self.grh_ui(grh, x, y, w, h, WHITE);
    }

    /// Personaje de frente (cuerpo, cabeza y casco) con la baldosa en (`tx`, `ty`).
    pub fn dibujar_pj_ui(&mut self, cuerpo: i16, cabeza: i16, casco: i16, tx: f32, ty: f32) {
        let (g_cuerpo, hx, hy) = match self.r.cuerpos.get(cuerpo.max(0) as usize) {
            Some(c) => (c.caminar[2] as i32, c.cabeza_x as f32, c.cabeza_y as f32),
            None => (0, 0.0, 0.0),
        };
        let g_cuerpo = self
            .r
            .graficos
            .get(g_cuerpo)
            .and_then(|g| g.frames.first().copied())
            .map(|f| f as i32)
            .unwrap_or(g_cuerpo);
        self.grh_ui_centrado(g_cuerpo, tx, ty);
        // Un personaje que salió navegando se guarda con el cuerpo del barco: sin cabeza ni
        // casco encima (`DrawPJ` de V0.9).
        if crate::mundo::es_cuerpo_barco(cuerpo) {
            return;
        }
        if let Some(c) = self.r.cabezas.get(cabeza.max(0) as usize) {
            let g = c[2] as i32;
            self.grh_ui_centrado(g, tx + hx, ty + hy);
        }
        if casco > 2 {
            if let Some(c) = self.r.cascos.get(casco as usize) {
                let g = c[2] as i32;
                self.grh_ui_centrado(g, tx + hx, ty + hy);
            }
        }
    }

    /// Una criatura como se ve en el juego parada mirando al sur (cuerpo y cabeza, primer
    /// cuadro, centrados sobre la baldosa como `Char_Render`), achicada si no entra en `caja` y
    /// agrandada (hasta ×3) si es chica, recortada a `recorte`. `false` si
    /// no tiene gráfico.
    pub fn dibujar_criatura_en(&mut self, cuerpo: i32, cabeza: i32, caja: R, recorte: R) -> bool {
        const SUR: usize = 2;
        let c = self
            .r
            .cuerpos
            .get(cuerpo.max(0) as usize)
            .cloned()
            .unwrap_or_default();
        let g_cabeza = self
            .r
            .cabezas
            .get(cabeza.max(0) as usize)
            .map(|h| h[SUR] as i32)
            .unwrap_or(0);
        // (gráfico, x, y, ancho, alto) con la baldosa en (0, 0).
        let mut partes: Vec<(i32, f32, f32, f32, f32)> = Vec::new();
        for (g, dx, dy) in [
            (c.caminar[SUR] as i32, 0.0, 0.0),
            (g_cabeza, c.cabeza_x as f32, c.cabeza_y as f32),
        ] {
            if g <= 0 {
                continue;
            }
            let Some(anim) = self.r.graficos.get(g) else {
                continue;
            };
            let (tw, th) = (anim.tile_ancho(), anim.tile_alto());
            let Some(f) = self.r.graficos.cuadro(g, 0) else {
                continue;
            };
            let (w, h) = (f.ancho as f32, f.alto as f32);
            if w <= 0.0 || h <= 0.0 {
                continue;
            }
            let x = if tw != 1.0 {
                -(tw * 16.0).floor() + 16.0
            } else {
                0.0
            };
            let y = if th != 1.0 {
                -(th * 32.0).floor() + 32.0
            } else {
                0.0
            };
            partes.push((g, x + dx, y + dy, w, h));
        }
        if partes.is_empty() {
            return false;
        }
        let x0 = partes.iter().map(|p| p.1).fold(f32::MAX, f32::min);
        let y0 = partes.iter().map(|p| p.2).fold(f32::MAX, f32::min);
        let x1 = partes.iter().map(|p| p.1 + p.3).fold(f32::MIN, f32::max);
        let y1 = partes.iter().map(|p| p.2 + p.4).fold(f32::MIN, f32::max);
        let (bw, bh) = (x1 - x0, y1 - y0);
        // Los cuadros traen margen transparente: de ×2 para arriba se agranda de a enteros (se ve
        // nítido); entre ×1 y ×2 se usa lo que entra para que no quede chica.
        let mut s = ((caja.w - 4.0) / bw).min((caja.h - 4.0) / bh).min(3.0);
        if s >= 2.0 {
            s = s.floor();
        }
        let ox = (caja.x + (caja.w - bw * s) / 2.0).round();
        let oy = (caja.y + (caja.h - bh * s) / 2.0).round();
        self.ui.recortar(Some(recorte));
        for (g, x, y, w, h) in partes {
            self.grh_ui(g, ox + (x - x0) * s, oy + (y - y0) * s, w * s, h * s, WHITE);
        }
        self.ui.recortar(None);
        true
    }

    pub(crate) fn fondo(&mut self, nombre: &str) {
        clear_background(BLACK);
        if !self.imagen_interfaz(nombre, r(0.0, 0.0, ui::ANCHO, ui::ALTO)) {
            self.ui.rect(r(0.0, 0.0, ui::ANCHO, ui::ALTO), ui::C_FONDO2);
        }
    }

    // ------------------------------------------------------------------ Conectar

    /// Botón dibujado en el fondo (como los `Image` del `frmConnect` viejo): con el mouse
    /// encima se pone la imagen `over` (o `down` apretado) y un brillo dorado.
    fn boton_arte(&mut self, a: R, over: &str, down: &str) -> bool {
        let encima = a.contiene(self.ui.mouse) && !self.ui.click_usado;
        if encima {
            let img = if self.ui.boton_abajo { down } else { over };
            if !self.imagen_interfaz(img, a) {
                self.ui.rect(a, Color::new(1.0, 0.85, 0.5, 0.10));
            }
            brillo_dorado(&self.ui, a);
        }
        if encima && self.ui.click {
            self.ui.click_usado = true;
            self.son.wav_nombre("click", 0);
            return true;
        }
        false
    }

    /// Campo de texto sobre una de las cajas negras del fondo: sin fondo propio, letras claras
    /// y un borde dorado cuando tiene el foco.
    fn campo_tallado(
        &mut self,
        id: &str,
        caja: R,
        ancho_texto: f32,
        valor: &mut String,
        o: OpcCampo,
    ) -> bool {
        let con_foco = self.ui.foco == Some(ui::id(id));
        if con_foco {
            brillo_dorado(&self.ui, caja);
        } else if caja.contiene(self.ui.mouse) {
            self.ui.borde(caja, Color::new(0.85, 0.75, 0.55, 0.35));
        }
        self.ui.campo_colores = Some((
            Color::new(0.0, 0.0, 0.0, 0.0),
            Color::new(0.96, 0.92, 0.82, 1.0),
        ));
        let a = r(
            caja.x + 3.0,
            caja.y + (caja.h - 18.0) / 2.0,
            ancho_texto - 6.0,
            18.0,
        );
        self.ui.campo(id, a, valor, o)
    }

    /// Pasa el aviso pendiente al panel (si no, `dibujar_mensajes` lo mostraría en una
    /// ventana suelta).
    pub(crate) fn tomar_avisos(&mut self) {
        if let Some(m) = self.mensajes.pop_front() {
            self.aviso_login = Some(m);
            self.ui.enter = false;
        }
    }

    pub fn pantalla_conectar(&mut self) {
        self.fondo("conectar.jpg");
        if !self.musica_menu {
            // `frmConnect` tocaba 7.mid; acá, la pista de inicio de `Musica/pistas.txt`.
            self.musica_menu = true;
            self.son.musica_inicio();
        }
        // Los avisos se muestran dentro del panel, no en una ventana suelta.
        self.tomar_avisos();
        let mut cuenta = std::mem::take(&mut self.cuenta);
        let mut clave = std::mem::take(&mut self.clave);
        if self.ui.foco.is_none() {
            self.ui.foco = Some(ui::id(if cuenta.is_empty() {
                "con.cuenta"
            } else {
                "con.clave"
            }));
        }
        let antes = (cuenta.len(), clave.len());
        let mut entrar = self.campo_tallado(
            "con.cuenta",
            r(148.0, 140.0, 284.0, 22.0),
            284.0,
            &mut cuenta,
            OpcCampo {
                clave: false,
                max: 30,
                solo_numeros: false,
            },
        );
        let caja_clave = r(148.0, 197.0, 159.0, 22.0);
        entrar |= self.campo_tallado(
            "con.clave",
            caja_clave,
            136.0,
            &mut clave,
            OpcCampo {
                clave: !self.ver_clave,
                max: 30,
                solo_numeros: false,
            },
        );
        if (cuenta.len(), clave.len()) != antes {
            self.aviso_login = None;
        }
        self.cuenta = cuenta;
        self.clave = clave;
        // Ojo para mostrar u ocultar la contraseña.
        let ojo_r = r(
            caja_clave.x + caja_clave.w - 22.0,
            caja_clave.y + 2.0,
            20.0,
            18.0,
        );
        let encima = ojo_r.contiene(self.ui.mouse);
        ojo(&self.ui, ojo_r, self.ver_clave, encima);
        self.ui.ayuda_si(
            ojo_r,
            if self.ver_clave {
                "Ocultar la contraseña"
            } else {
                "Mostrar la contraseña"
            },
        );
        if encima && self.ui.click && !self.ui.click_usado {
            self.ui.click_usado = true;
            self.ver_clave = !self.ver_clave;
        }

        // Recordar cuenta: la cruz roja del fondo se tapa con una casilla tallada.
        let casilla = r(147.0, 229.0, 15.0, 14.0);
        self.ui.rect(casilla, Color::new(0.03, 0.03, 0.03, 1.0));
        self.ui.borde(casilla, Color::new(0.55, 0.50, 0.42, 0.9));
        self.ui.borde(
            r(
                casilla.x + 1.0,
                casilla.y + 1.0,
                casilla.w - 2.0,
                casilla.h - 2.0,
            ),
            Color::new(0.0, 0.0, 0.0, 1.0),
        );
        if self.recordar {
            let (x, y) = (self.ui.x(casilla.x), self.ui.y(casilla.y));
            let s = self.ui.escala;
            let g = (2.0 * s).max(2.0);
            let oro = Color::new(1.0, 0.82, 0.35, 1.0);
            draw_line(x + 3.0 * s, y + 7.0 * s, x + 6.5 * s, y + 11.0 * s, g, oro);
            draw_line(x + 6.5 * s, y + 11.0 * s, x + 12.5 * s, y + 3.0 * s, g, oro);
        }
        let zona_rec = r(145.0, 226.0, 136.0, 19.0);
        if zona_rec.contiene(self.ui.mouse) {
            self.ui.borde(casilla, Color::new(1.0, 0.85, 0.5, 0.9));
            self.ui.ayuda_si(zona_rec, "Guardar el nombre de la cuenta en esta computadora (la contraseña nunca se guarda)");
            if self.ui.click && !self.ui.click_usado {
                self.ui.click_usado = true;
                self.recordar = !self.recordar;
                self.son.wav_nombre("click", 0);
            }
        }

        // Los tres botones del fondo, con sus imágenes de `Interfaces/`.
        if self.boton_arte(
            r(318.0, 180.0, 117.0, 41.0),
            "btnconectarmouse.jpg",
            "btnconectarapretado.jpg",
        ) || entrar
        {
            self.aviso_login = None;
            self.intentar_entrar_cuenta();
        }
        if self.boton_arte(
            r(150.0, 248.0, 140.0, 45.0),
            "btncuentamouse.jpg",
            "btncuentaapretado.jpg",
        ) {
            self.aviso_login = None;
            self.nueva_cuenta = Default::default();
            self.nueva_cuenta[0] = self.cuenta.clone();
            self.pantalla = Pantalla::CrearCuenta;
            self.ui.foco = Some(ui::id("nc.0"));
        }
        if self.boton_arte(
            r(297.0, 248.0, 138.0, 45.0),
            "btnpassmouse.jpg",
            "btnpassapretado.jpg",
        ) {
            // D-208: con la respuesta secreta (`cuenta.rs`).
            self.aviso_login = None;
            self.recuperar = Default::default();
            self.recuperar[0] = self.cuenta.trim().to_string();
            self.pantalla = Pantalla::Recuperar;
            self.ui.foco = Some(ui::id(if self.recuperar[0].is_empty() {
                "rec.0"
            } else {
                "rec.1"
            }));
        }

        self.panel_servidor();
        self.panel_noticias();

        if self.boton_arte(r(774.0, 4.0, 22.0, 20.0), "", "") {
            self.salir_app = true;
        }
        if self.ui.escape {
            self.ui.escape = false;
            if self.aviso_login.take().is_none() {
                self.salir_app = true;
            }
        }
        self.tomar_avisos();
    }

    /// La caja "Servidor" del fondo (donde el viejo tenía la lista de servidores): estado,
    /// ping, dirección y puerto.
    fn panel_servidor(&mut self) {
        let a = r(446.0, 140.0, 204.0, 147.0);
        let dir = self.cfg.direccion();
        // El ícono de actualizar del fondo (arriba a la derecha) vuelve a comprobar.
        let refrescar = r(627.0, 110.0, 26.0, 26.0);
        let forzar = self.boton_arte(refrescar, "", "");
        self.ui.ayuda_si(refrescar, "Comprobar el servidor ahora");
        self.sonda.atender(&dir, get_time(), forzar);
        let x = a.x + 10.0;
        self.selector_de_servidor(r(a.x, a.y + 5.0, a.w, 21.0));
        let (punto, texto) = match &self.sonda.estado {
            Some(crate::sonda::Estado::EnLinea(ms)) => (
                Color::new(0.35, 0.95, 0.35, 1.0),
                format!("En línea · {ms} ms"),
            ),
            Some(crate::sonda::Estado::SinRespuesta) => (
                Color::new(0.95, 0.25, 0.20, 1.0),
                "Sin respuesta".to_string(),
            ),
            _ => (
                Color::new(0.95, 0.80, 0.30, 1.0),
                "Comprobando…".to_string(),
            ),
        };
        let tw = self.ui.ancho_texto_ex(&texto, 12.0, true);
        let tx = a.x + (a.w - tw - 14.0) / 2.0;
        self.ui.rect(
            r(tx - 1.0, a.y + 33.0, 10.0, 10.0),
            Color::new(0.0, 0.0, 0.0, 1.0),
        );
        self.ui.rect(r(tx, a.y + 34.0, 8.0, 8.0), punto);
        self.ui
            .texto_ex(&texto, tx + 14.0, a.y + 31.0, 12.0, ui::M_TEXTO, true);
        self.ui.rect(
            r(a.x + 8.0, a.y + 52.0, a.w - 16.0, 1.0),
            Color::new(0.75, 0.65, 0.45, 0.35),
        );

        let mut ip = self.cfg.servidor.ip.clone();
        let mut puerto = self.cfg.servidor.puerto_elegido().to_string();
        self.ui
            .texto("Dirección", x, a.y + 59.0, 11.0, ui::M_APAGADO);
        let caja_ip = r(x, a.y + 73.0, a.w - 20.0, 20.0);
        self.ui.rect(caja_ip, Color::new(0.08, 0.08, 0.08, 1.0));
        self.ui.borde(caja_ip, Color::new(0.35, 0.33, 0.30, 1.0));
        self.campo_tallado(
            "con.ip",
            caja_ip,
            caja_ip.w,
            &mut ip,
            OpcCampo {
                clave: false,
                max: 60,
                solo_numeros: false,
            },
        );
        self.ui.texto("Puerto", x, a.y + 98.0, 11.0, ui::M_APAGADO);
        let caja_p = r(x, a.y + 112.0, 64.0, 20.0);
        self.ui.rect(caja_p, Color::new(0.08, 0.08, 0.08, 1.0));
        self.ui.borde(caja_p, Color::new(0.35, 0.33, 0.30, 1.0));
        self.campo_tallado(
            "con.puerto",
            caja_p,
            caja_p.w,
            &mut puerto,
            OpcCampo {
                clave: false,
                max: 5,
                solo_numeros: true,
            },
        );
        if ip != self.cfg.servidor.ip {
            self.cfg.servidor.ip = ip.trim().to_string();
        }
        if let Ok(p) = puerto.parse::<u16>() {
            *self.cfg.servidor.puerto_elegido() = p;
        }
        // "Por defecto" como un vínculo.
        let t = "Por defecto";
        let w = self.ui.ancho_texto(t, 11.0);
        let l = r(a.x + a.w - 10.0 - w, a.y + 115.0, w, 14.0);
        let encima = l.contiene(self.ui.mouse);
        let col = if encima {
            ui::M_TITULO
        } else {
            Color::new(0.85, 0.72, 0.45, 1.0)
        };
        self.ui.texto(t, l.x, l.y, 11.0, col);
        self.ui.rect(r(l.x, l.y + 13.0, w, 1.0), col);
        self.ui
            .ayuda_si(l, &format!("Volver al servidor oficial de {NOMBRE_JUEGO}"));
        if encima && self.ui.click && !self.ui.click_usado {
            self.ui.click_usado = true;
            self.cfg.servidor = crate::config::Servidor {
                battle: self.cfg.servidor.battle,
                ..Default::default()
            };
        }
    }

    /// La caja "Noticias" del fondo: el aviso (si hay), ayuda y la versión.
    fn panel_noticias(&mut self) {
        let n = r(150.0, 350.0, 498.0, 198.0);
        let mut y = n.y + 8.0;
        if let Some(m) = self.aviso_login.clone() {
            // Los avisos de que algo salió bien (la cuenta creada) en verde, no como un error.
            let exito = m.contains("con exito") || m.contains("con éxito");
            let m = if exito {
                format!(
                    "{} Ya podés conectarte.",
                    m.replace("con exito", "con éxito")
                )
            } else {
                m
            };
            let lineas = self.ui.envolver(&m, n.w - 52.0, 13.0);
            let h = 12.0 + lineas.len() as f32 * 17.0;
            let caja = r(n.x + 6.0, y, n.w - 12.0, h);
            if exito {
                self.ui.rect(caja, Color::new(0.05, 0.25, 0.08, 0.85));
                self.ui.borde(caja, Color::new(0.45, 0.85, 0.40, 0.9));
            } else {
                self.ui.rect(caja, Color::new(0.35, 0.06, 0.04, 0.85));
                self.ui.borde(caja, Color::new(0.95, 0.45, 0.30, 0.9));
            }
            for (i, l) in lineas.iter().enumerate() {
                self.ui.texto_ex(
                    l,
                    caja.x + 10.0,
                    caja.y + 6.0 + i as f32 * 17.0,
                    13.0,
                    Color::new(1.0, 0.92, 0.85, 1.0),
                    true,
                );
            }
            let x = r(caja.x + caja.w - 22.0, caja.y + 4.0, 16.0, 16.0);
            let encima = x.contiene(self.ui.mouse);
            self.ui.texto_centrado(
                "×",
                x.x + 8.0,
                x.y - 1.0,
                15.0,
                if encima {
                    WHITE
                } else {
                    Color::new(1.0, 0.7, 0.6, 1.0)
                },
            );
            if encima && self.ui.click && !self.ui.click_usado {
                self.ui.click_usado = true;
                self.aviso_login = None;
            }
            y += h + 8.0;
        }
        self.ui.texto_ex(
            &format!("Bienvenido a {NOMBRE_JUEGO}"),
            n.x + 10.0,
            y,
            14.0,
            ui::M_TITULO,
            true,
        );
        y += 22.0;
        let del_mundo = [
            "Si no tenés cuenta, tocá \"¿No tenés una cuenta?\" y creala.",
            "Con la cuenta podés tener hasta 10 personajes.",
            "Flechas para caminar, Control para atacar, Enter para hablar.",
            "F1 a F11: macros · 1 a 0: barra de atajos · F5: opciones.",
            "Alt+Enter: pantalla completa.",
        ];
        let lineas: &[&str] = if self.cfg.servidor.battle { &crate::battle::NOTICIAS } else { &del_mundo };
        for l in lineas {
            if y > n.y + n.h - 52.0 {
                break;
            }
            self.ui.texto_ex(
                "•",
                n.x + 12.0,
                y,
                13.0,
                Color::new(0.85, 0.70, 0.40, 1.0),
                true,
            );
            self.ui.texto(l, n.x + 24.0, y, 13.0, ui::M_TEXTO);
            y += 18.0;
        }
        // Enlaces (los botones "Sitio", "Foro" y "Manual" del `frmLauncher`): los que estén
        // configurados en `[juego]`.
        let enlaces = [
            ("Sitio web", self.cfg.juego.web.clone()),
            ("Foro", self.cfg.juego.foro.clone()),
            ("Manual", self.cfg.juego.manual.clone()),
        ];
        let mut x = n.x + 10.0;
        let ye = n.y + n.h - 37.0;
        for (t, url) in enlaces
            .iter()
            .filter(|(_, u)| crate::pantalla::url_valida(u))
        {
            let w = self.ui.ancho_texto(t, 12.0);
            let l = r(x, ye, w, 15.0);
            let encima = l.contiene(self.ui.mouse);
            let col = if encima {
                ui::M_TITULO
            } else {
                Color::new(0.85, 0.72, 0.45, 1.0)
            };
            self.ui.texto(t, l.x, l.y, 12.0, col);
            self.ui.rect(r(l.x, l.y + 14.0, w, 1.0), col);
            self.ui.ayuda_si(l, &format!("Abrir {url} en el navegador"));
            if encima && self.ui.click && !self.ui.click_usado {
                self.ui.click_usado = true;
                if let Err(e) = crate::pantalla::abrir_url(url) {
                    self.aviso_login = Some(format!(
                        "No se pudo abrir el navegador ({e}). La dirección es {url}"
                    ));
                }
            }
            x += w + 18.0;
        }
        // Versión del programa y del parche instalado por el actualizador (para saber si un
        // jugador está al día).
        if self.parche.is_none() {
            self.parche = Some(crate::pantalla::leer_parche(&crate::config::carpeta_exe()));
        }
        let parche = self.parche.clone().unwrap_or_default();
        let v = format!(
            concat!("Cliente v", env!("CARGO_PKG_VERSION"), " · {}"),
            parche.texto
        );
        let yv = n.y + n.h - 18.0;
        let wv = self.ui.ancho_texto(&v, 11.0);
        self.ui
            .texto(&v, n.x + 10.0, yv, 11.0, Color::new(0.80, 0.76, 0.66, 1.0));
        self.ui
            .ayuda_si(r(n.x + 10.0, yv - 2.0, wv, 15.0), &parche.ayuda);
        let t = "Tab: cambiar de campo · Enter: conectar";
        let w = self.ui.ancho_texto(t, 11.0);
        if n.x + 10.0 + wv + 16.0 < n.x + n.w - w - 10.0 {
            self.ui
                .texto(t, n.x + n.w - w - 10.0, yv, 11.0, ui::M_APAGADO);
        }
    }

    fn intentar_entrar_cuenta(&mut self) {
        if self.conectando {
            return;
        }
        if self.cuenta.trim().is_empty() || self.clave.is_empty() {
            self.mensaje("Escribí el nombre de la cuenta y la contraseña.");
            return;
        }
        self.cuenta = self.cuenta.trim().to_string();
        self.guardar_config();
        self.conectar(AlConectar::EntrarCuenta);
    }

    // ------------------------------------------------------------------ Crear cuenta

    /// Crear cuenta con el panel oscuro (C-195) sobre `conectar.jpg`. Antes (C-194) era el
    /// pergamino de `frmCrearCuenta.frx`, que el dueño del juego encontró muy claro al lado del
    /// resto; antes de eso, una ventana medieval.
    pub fn pantalla_crear_cuenta(&mut self) {
        self.fondo("conectar.jpg");
        // La cruz roja de "Recordar cuenta" del fondo se tapa igual que en la pantalla de
        // conectar (si no, asomaba detrás de la ventana como si estuviera marcada).
        self.ui.rect(
            r(147.0, 229.0, 15.0, 14.0),
            Color::new(0.03, 0.03, 0.03, 1.0),
        );
        self.ui.rect(
            r(0.0, 0.0, ui::ANCHO, ui::ALTO),
            Color::new(0.0, 0.0, 0.0, 0.55),
        );
        self.tomar_avisos();
        let a = r(160.0, 112.0, 480.0, 430.0);
        let (cerrar, y0) = self.ventana_oscura(a, "Crear cuenta");
        let x = a.x + 30.0;
        let w = a.w - 60.0;
        let nota = format!("Una cuenta de {} guarda hasta 10 personajes.", NOMBRE_JUEGO);
        self.ui.texto_caja(
            &nota,
            r(x, y0 + 2.0, w, 15.0),
            ui::Alin::Centro,
            12.0,
            crate::oscuro::O_APAGADO,
            false,
            ui::Trazo::Sombra,
        );
        let etiquetas = [
            "Nombre de la cuenta",
            "Contraseña",
            "Repetir contraseña",
            "Correo electrónico",
            "Pregunta secreta",
            "Respuesta secreta",
        ];
        let mut enter = false;
        let col_campo = x + 160.0;
        let w_campo = w - 160.0;
        for (fila, et) in etiquetas.iter().enumerate() {
            let y = y0 + 28.0 + fila as f32 * 38.0;
            self.etiqueta_oscura(et, x, y + 5.0);
            let campo = r(col_campo, y, w_campo, 24.0);
            if fila == 4 {
                self.ui.rect(campo, Color::new(0.0, 0.0, 0.0, 0.72));
                self.ui.bisel(campo, false);
                self.ui.texto_caja(
                    PREGUNTAS[self.pregunta],
                    r(campo.x + 26.0, campo.y, campo.w - 52.0, campo.h),
                    ui::Alin::Centro,
                    12.0,
                    crate::oscuro::O_TEXTO,
                    false,
                    ui::Trazo::Sombra,
                );
                if self.ui.boton(r(campo.x, campo.y, 24.0, 24.0), "<") {
                    self.pregunta = (self.pregunta + PREGUNTAS.len() - 1) % PREGUNTAS.len();
                }
                if self
                    .ui
                    .boton(r(campo.x + campo.w - 24.0, campo.y, 24.0, 24.0), ">")
                {
                    self.pregunta = (self.pregunta + 1) % PREGUNTAS.len();
                }
                continue;
            }
            let i = if fila == 5 { 4 } else { fila };
            let mut v = std::mem::take(&mut self.nueva_cuenta[i]);
            let antes = v.len();
            enter |= self.ui.campo(
                &format!("nc.{i}"),
                campo,
                &mut v,
                OpcCampo {
                    clave: i == 1 || i == 2,
                    max: 40,
                    solo_numeros: false,
                },
            );
            if v.len() != antes {
                self.aviso_login = None;
            }
            self.nueva_cuenta[i] = v;
        }
        // Avisos debajo de los campos.
        let caja = r(x, y0 + 28.0 + 6.0 * 38.0 + 4.0, w, 32.0);
        if let Some(m) = self.aviso_login.clone() {
            self.aviso_oscuro(&m, caja, 0);
        } else {
            let nota = match (
                self.nueva_cuenta[4].chars().count(),
                self.nueva_cuenta[1] == self.nueva_cuenta[2],
            ) {
                (_, false) if !self.nueva_cuenta[2].is_empty() => {
                    Some("Las contraseñas no coinciden.")
                }
                (n, _) if n > 0 && n < 11 => {
                    Some("La respuesta secreta debe tener al menos 11 letras.")
                }
                _ => None,
            };
            match nota {
                Some(n) => {
                    self.aviso_oscuro(n, caja, 0);
                }
                None => self.ui.texto_caja(
                    "Tab: siguiente campo · Enter: crear la cuenta",
                    caja,
                    ui::Alin::Centro,
                    12.0,
                    crate::oscuro::O_APAGADO,
                    false,
                    ui::Trazo::Sombra,
                ),
            }
        }
        let yb = a.y + a.h - 52.0;
        let volver = self.ui.boton(r(x, yb, 150.0, 30.0), "Volver");
        let crear = self
            .ui
            .boton(r(x + w - 170.0, yb, 170.0, 30.0), "Crear cuenta");
        self.fin_oscuro();
        if volver || cerrar || self.ui.escape {
            self.ui.escape = false;
            self.aviso_login = None;
            self.pantalla = Pantalla::Conectar;
            return;
        }
        if crear || enter {
            self.aviso_login = None;
            self.crear_cuenta();
        }
        self.tomar_avisos();
    }

    fn crear_cuenta(&mut self) {
        let [nombre, clave, clave2, mail, resp] = self.nueva_cuenta.clone();
        let nombre = nombre.trim().to_string();
        if nombre.is_empty() || !nombre_valido(&nombre) {
            self.mensaje(
                "Nombre de cuenta inválido. Usá solo letras (sin acentos ni ñ) y espacios.",
            );
            return;
        }
        if clave.is_empty() {
            self.mensaje("Escribí una contraseña.");
            return;
        }
        if clave != clave2 {
            self.mensaje("Las contraseñas no coinciden.");
            return;
        }
        if resp.chars().count() < 11 {
            self.mensaje("Respuesta secreta muy corta: tiene que tener al menos 11 letras.");
            return;
        }
        self.cuenta = nombre;
        self.clave = clave;
        self.conectar(AlConectar::CrearCuenta {
            mail,
            pregunta: self.pregunta as u8,
            respuesta: resp,
        });
    }

    // ------------------------------------------------------------------ Cuenta

    pub fn pantalla_cuenta(&mut self) {
        self.fondo("cuenta.jpg");
        let cuenta = self.cuenta.clone();
        self.ui
            .texto_ex(&cuenta, 156.0, 163.0, 16.0, ui::C_TITULO, true);
        let mut conectar = false;
        for i in 0..10 {
            let (cx, cy) = (
                150.0 + (i % 5) as f32 * 100.0,
                if i < 5 { 234.0 } else { 354.0 },
            );
            let caja = r(cx, cy, 97.0, 117.0);
            let pj = self.pjs.get(i).filter(|p| !p.nombre.is_empty()).cloned();
            if self.pj_sel == Some(i) {
                self.ui.rect(caja, Color::new(1.0, 0.85, 0.5, 0.08));
                brillo_dorado(&self.ui, caja);
            } else if pj.is_some() && caja.contiene(self.ui.mouse) {
                self.ui.borde(caja, Color::new(1.0, 0.85, 0.5, 0.45));
            }
            if let Some(pj) = &pj {
                // El color de su facción, el mismo que el nombre en el juego.
                let col = crate::mundo::color_faccion(pj.color).unwrap_or(ui::C_TEXTO);
                let mut n = pj.nombre.clone();
                while self.ui.ancho_texto(&n, 12.0) > 91.0 && !n.is_empty() {
                    n.pop();
                }
                self.ui.texto_centrado(&n, cx + 48.0, cy + 6.0, 12.0, col);
                self.dibujar_pj_ui(pj.cuerpo, pj.cabeza, pj.casco as i16, cx + 32.0, cy + 60.0);
            }
            if caja.contiene(self.ui.mouse) && self.ui.click && !self.ui.click_usado {
                self.ui.click_usado = true;
                if pj.is_some() {
                    if self.pj_sel == Some(i) && self.ui.doble_click {
                        conectar = true;
                    }
                    self.pj_sel = Some(i);
                } else {
                    self.pj_sel = None;
                }
            }
        }
        if let Some(pj) = self.pj_sel.and_then(|i| self.pjs.get(i)).cloned() {
            self.ui.texto(
                &format!("Nivel: {}", pj.nivel),
                412.0,
                508.0,
                11.0,
                ui::C_TEXTO,
            );
            self.ui.texto(
                &format!("Ubicación: mapa {}", pj.mapa),
                412.0,
                520.0,
                11.0,
                ui::C_TEXTO,
            );
            self.ui.texto(
                &format!("Clase: {}", nombre_clase(pj.clase)),
                412.0,
                532.0,
                11.0,
                ui::C_TEXTO,
            );
        }
        if self.boton_arte(
            r(147.0, 505.0, 117.0, 41.0),
            "acccreover.jpg",
            "acccredown.jpg",
        ) {
            let cant = self.pjs.iter().filter(|p| !p.nombre.is_empty()).count();
            if cant >= 10 {
                self.mensaje("Ya tenés 10 personajes en esta cuenta.");
            } else {
                self.crear = CrearPj::default();
                self.crear.ajustar_cabeza();
                self.pantalla = Pantalla::CrearPj;
                self.ui.foco = Some(ui::id("pj.nombre"));
            }
        }
        if self.boton_arte(
            r(275.0, 505.0, 117.0, 41.0),
            "accborrarover.jpg",
            "accborrardown.jpg",
        ) {
            // D-207: pide el nombre y la contraseña de la cuenta (`cuenta.rs`).
            match self
                .pj_sel
                .and_then(|i| self.pjs.get(i))
                .filter(|p| !p.nombre.is_empty())
            {
                Some(_) => {
                    self.borrar_pj = Some(Default::default());
                    self.ui.foco = Some(ui::id("borrar.0"));
                }
                None => self.mensaje("Elegí el personaje que querés borrar."),
            }
        }
        if self.battle.activo {
            if self.cuenta_battle() {
                return;
            }
        } else if self.boton_arte(
            r(410.0, 139.0, 117.0, 41.0),
            "acccambiarover.jpg",
            "acccambiardown.jpg",
        ) {
            // El servidor sólo atiende `ChangePassword` con un personaje en juego.
            self.mensaje("Entrá al juego con un personaje y cambiala en Opciones → Cuenta (F5).");
        }
        if self.boton_arte(
            r(533.0, 136.0, 117.0, 41.0),
            "accsaover.jpg",
            "accsaldown.jpg",
        ) || (self.ui.escape && self.mensajes.is_empty())
        {
            self.desconectar();
            // La contraseña no queda escrita en la pantalla de entrada (el cliente nunca la
            // recuerda: "Recordar" guarda sólo el nombre de la cuenta).
            self.volver_al_login();
            return;
        }
        if self.boton_arte(
            r(533.0, 505.0, 117.0, 41.0),
            "accconover.jpg",
            "acccondown.jpg",
        ) || (self.ui.enter && self.mensajes.is_empty())
        {
            conectar = true;
        }
        if conectar {
            match self
                .pj_sel
                .and_then(|i| self.pjs.get(i))
                .filter(|p| !p.nombre.is_empty())
                .cloned()
            {
                Some(pj) => {
                    if self.red.as_ref().map(|r| r.conectado).unwrap_or(false) {
                        self.consola.clear();
                        self.enviar(ClientPacket::LoginExistingChar {
                            user_name: pj.nombre,
                            cuenta: self.cuenta.clone(),
                        });
                    } else {
                        self.conectar(AlConectar::EntrarCuenta);
                        self.mensaje(
                            "Se perdió la conexión; se volvió a conectar. Probá de nuevo.",
                        );
                    }
                }
                None => self.mensaje("Elegí un personaje."),
            }
        }
    }

    // ------------------------------------------------------------------ Crear personaje

    fn selector(&mut self, a: R, texto: &str) -> i32 {
        self.ui.rect(a, Color::new(0.0, 0.0, 0.0, 0.7));
        self.ui.borde(a, ui::C_BORDE_OSCURO);
        self.ui.texto_centrado(
            texto,
            a.x + a.w / 2.0,
            a.y + (a.h - 13.0) / 2.0,
            13.0,
            ui::C_TEXTO,
        );
        let mut d = 0;
        if self.ui.boton(r(a.x, a.y, 18.0, a.h), "<") {
            d = -1;
        }
        if self.ui.boton(r(a.x + a.w - 18.0, a.y, 18.0, a.h), ">") {
            d = 1;
        }
        d
    }

    pub fn pantalla_crear_pj(&mut self) {
        // Selectores y campos con el estilo medieval, como las demás pantallas del menú.
        let antes = (self.ui.windows, self.ui.medieval);
        self.ui.windows = false;
        self.ui.medieval = true;
        self.crear_pj_medieval();
        (self.ui.windows, self.ui.medieval) = antes;
    }

    fn crear_pj_medieval(&mut self) {
        self.fondo("creapj.jpg");
        let mut c = std::mem::take(&mut self.crear);
        let mut nombre = std::mem::take(&mut c.nombre);
        let enter = self.ui.campo(
            "pj.nombre",
            r(142.0, 72.0, 386.0, 28.0),
            &mut nombre,
            OpcCampo {
                clave: false,
                max: 30,
                solo_numeros: false,
            },
        );
        c.nombre = nombre;

        let battle = self.battle.activo;
        let d = self.selector(r(58.0, 166.0, 137.0, 21.0), CLASES[c.clase]);
        c.cambiar_clase(d);
        while battle && !crate::battle::clase_de_pelea(c.clase) {
            c.cambiar_clase(if d < 0 { -1 } else { 1 });
        }
        let d = self.selector(
            r(58.0, 210.0, 137.0, 21.0),
            if c.genero == 0 { "Hombre" } else { "Mujer" },
        );
        if d != 0 {
            c.genero = 1 - c.genero;
            c.ajustar_cabeza();
        }
        let d = self.selector(r(58.0, 254.0, 137.0, 21.0), RAZAS[c.raza]);
        if d != 0 {
            c.raza = ((c.raza as i32 + d).rem_euclid(6)) as usize;
            c.ajustar_cabeza();
        }
        // Cabeza.
        let (h0, h1) = c.rango_cabezas();
        if self.zona(r(88.0, 296.0, 26.0, 40.0)) {
            c.cabeza = if c.cabeza <= h0 { h1 } else { c.cabeza - 1 };
        }
        if self.zona(r(144.0, 296.0, 26.0, 40.0)) {
            c.cabeza = if c.cabeza >= h1 { h0 } else { c.cabeza + 1 };
        }
        self.ui.rect(r(113.0, 303.0, 25.0, 25.0), BLACK);
        if let Some(cab) = self.r.cabezas.get(c.cabeza.max(0) as usize) {
            let g = cab[2] as i32;
            let (w, h) = self.r.tamano(g);
            self.grh_ui(g, 125.5 - w / 2.0, 315.5 - h / 2.0 - 4.0, w, h, WHITE);
        }
        // Atributos.
        if battle {
            // Fijos: 18 en todo, más lo de la raza.
            c.atributos = [18; 5];
            c.skills = [0; NUM_SKILLS];
        }
        let libres = if battle { 0 } else { c.puntos_atributos() };
        let datos = self.datos_juego();
        let mods = mod_raza(datos.as_deref(), c.raza);
        for i in 0..5 {
            let y = [380.0, 404.0, 428.0, 452.0, 476.0][i];
            let m = mods[i];
            if m != 0 {
                let col = if m > 0 {
                    Color::from_rgba(120, 255, 120, 255)
                } else {
                    Color::from_rgba(255, 120, 120, 255)
                };
                self.ui.texto(&format!("{m:+}"), 140.0, y, 12.0, col);
            }
            self.ui
                .texto_ex(&c.atributos[i].to_string(), 162.0, y, 12.0, WHITE, true);
            if self.zona(r(181.0, y - 4.0, 13.0, 9.0)) && c.atributos[i] < 18 && libres > 0 {
                c.atributos[i] += 1;
            }
            if self.zona(r(181.0, y + 6.0, 13.0, 9.0)) && c.atributos[i] > 6 && !battle {
                c.atributos[i] -= 1;
            }
        }
        self.ui.texto_ex(
            &c.puntos_atributos().to_string(),
            168.0,
            500.0,
            13.0,
            ui::C_TITULO,
            true,
        );
        // Skills.
        let libres = if battle { 0 } else { c.puntos_skills() };
        for i in 0..NUM_SKILLS {
            let (x, fila) = if i < 14 { (354.0, i) } else { (491.0, i - 14) };
            let y = [
                156.0, 180.0, 206.0, 230.0, 256.0, 280.0, 306.0, 330.0, 356.0, 380.0, 406.0, 430.0,
                456.0, 480.0,
            ][fila];
            self.ui
                .texto_ex(&c.skills[i].to_string(), x, y, 12.0, WHITE, true);
            if self.zona(r(x + 17.0, y - 4.0, 13.0, 9.0)) && libres > 0 {
                c.skills[i] += 1;
            }
            if self.zona(r(x + 17.0, y + 6.0, 13.0, 9.0)) && c.skills[i] > 0 && !battle {
                c.skills[i] -= 1;
            }
        }
        self.ui.texto_ex(
            &c.puntos_skills().to_string(),
            452.0,
            484.0,
            13.0,
            ui::C_TITULO,
            true,
        );
        // Hogar. El bando ("Sagrada Orden · Ciudadano") va arriba de la vista previa: debajo del
        // selector no había lugar y pisaba el borde de la caja (C-195).
        let (_, ciudad, mut bando, (mut cr, mut cg, mut cb)) = HOGARES[c.hogar.min(HOGARES.len() - 1)];
        if battle {
            self.creacion_battle();
            bando = "Personaje de batalla";
            (cr, cg, cb) = (242, 204, 122);
        } else {
            let d = self.selector(r(568.0, 240.0, 188.0, 19.0), ciudad);
            c.hogar = ((c.hogar as i32 + d).rem_euclid(HOGARES.len() as i32)) as usize;
        }
        // "Mascota o familiar" (C-195): los controles del `frmCrearPersonaje` dibujados en el
        // fondo (`txtNombreMascota`, la lista de clases de mascota y `picFamiliar`) sirven para
        // elegir la criatura y su nombre, que se mandan al crear (`FamiliarInicial`). Las clases
        // sin familiar muestran `mascotanodisp.jpg` (`imgNoDisp`).
        if !battle {
            self.caja_familiar(&mut c);
        }
        // Vista previa.
        let caja = r(565.0, 284.0, 189.0, 238.0);
        self.ui.rect(caja, Color::new(0.0, 0.0, 0.0, 0.4));
        self.ui.texto_caja(
            bando,
            r(caja.x, caja.y + 7.0, caja.w, 16.0),
            ui::Alin::Centro,
            12.0,
            Color::from_rgba(cr, cg, cb, 255),
            true,
            ui::Trazo::Sombra,
        );
        self.ui
            .separador_oscuro(caja.x + caja.w / 2.0, caja.y + 28.0, caja.w - 30.0);
        let cuerpo = cuerpo_inicial(c.raza, c.genero);
        self.dibujar_pj_ui(
            cuerpo,
            c.cabeza,
            0,
            caja.x + caja.w / 2.0 - 16.0,
            caja.y + caja.h / 2.0,
        );
        self.ui.texto_centrado(
            &format!("{} {}", RAZAS[c.raza], CLASES[c.clase]),
            caja.x + caja.w / 2.0,
            caja.y + caja.h - 38.0,
            13.0,
            ui::C_TEXTO,
        );
        if let Some(cr) = c.criatura_elegida() {
            let n = c
                .nombre_familiar
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            let t = if n.is_empty() {
                format!("con su {}", cr.nombre.to_lowercase())
            } else {
                format!("con {n} ({})", cr.nombre.to_lowercase())
            };
            let t = self.ui.acortar(&t, caja.w - 12.0, 11.0);
            self.ui.texto_caja(
                &t,
                r(caja.x, caja.y + caja.h - 21.0, caja.w, 14.0),
                ui::Alin::Centro,
                11.0,
                crate::oscuro::O_TITULO,
                false,
                ui::Trazo::Sombra,
            );
        }
        // Ayuda.
        self.ui.texto(
            if battle {
                "Elegí nombre, clase, raza, género y cabeza: el resto es igual para todos."
            } else {
                "Repartí 10 puntos de skills y 40 de atributos (máximo 18 cada uno)."
            },
            180.0,
            556.0,
            12.0,
            ui::C_TEXTO,
        );

        self.crear = c;
        if self.boton_arte(
            r(43.0, 544.0, 117.0, 41.0),
            "volverover.jpg",
            "volverdown.jpg",
        ) || (self.ui.escape && self.mensajes.is_empty())
        {
            self.pantalla = Pantalla::Cuenta;
            return;
        }
        if self.boton_arte(
            r(640.0, 544.0, 117.0, 41.0),
            "crearover.jpg",
            "creardown.jpg",
        ) || enter
        {
            self.crear_personaje();
        }
    }

    /// La caja "Mascota o familiar" de `creapj.jpg` (C-195): el nombre en el campo de arriba,
    /// la criatura con flechas en el combo, su descripción en la lista y el retrato a la
    /// derecha. Con "En el juego" no manda nada (se elige con /FAMILIAR, como hasta ahora).
    fn caja_familiar(&mut self, c: &mut CrearPj) {
        let criaturas = c.criaturas();
        if criaturas.is_empty() {
            self.ui.rect(
                r(561.0, 60.0, 200.0, 132.0),
                Color::new(0.02, 0.02, 0.02, 1.0),
            );
            if !self.imagen_interfaz("mascotanodisp.jpg", r(562.0, 57.0, 198.0, 137.0)) {
                self.ui
                    .texto_centrado("No disponible", 661.0, 110.0, 13.0, ui::C_GRIS);
            }
            return;
        }
        let elegida = c.criatura_elegida();
        // Nombre (`txtNombreMascota`): sobre el campo dibujado.
        let campo = r(621.0, 64.0, 140.0, 21.0);
        if elegida.is_some() {
            let mut n = std::mem::take(&mut c.nombre_familiar);
            self.ui.campo(
                "pj.familiar",
                campo,
                &mut n,
                OpcCampo {
                    clave: false,
                    max: MAX_NOMBRE_FAMILIAR,
                    solo_numeros: false,
                },
            );
            c.nombre_familiar = n;
            if c.nombre_familiar.is_empty() && self.ui.foco != Some(ui::id("pj.familiar")) {
                self.ui.texto_caja(
                    "Escribí su nombre",
                    r(campo.x + 4.0, campo.y, campo.w - 6.0, campo.h),
                    ui::Alin::Izq,
                    11.0,
                    crate::oscuro::O_APAGADO,
                    false,
                    ui::Trazo::Plano,
                );
            }
            if c.error_nombre_familiar().is_some() {
                self.ui.borde(campo, Color::new(0.95, 0.35, 0.25, 0.9));
            }
        } else {
            self.ui.rect(campo, Color::new(0.0, 0.0, 0.0, 0.55));
            self.ui.bisel(campo, false);
            self.ui.texto_caja(
                "—",
                campo,
                ui::Alin::Centro,
                11.0,
                crate::oscuro::O_APAGADO,
                false,
                ui::Trazo::Plano,
            );
            if self.ui.foco == Some(ui::id("pj.familiar")) {
                self.ui.foco = None;
            }
        }
        // La criatura (el combo de "Clase" del fondo).
        let combo = r(566.0, 123.0, 117.0, 18.0);
        self.ui.rect(combo, Color::new(0.0, 0.0, 0.0, 0.7));
        let nombre = elegida.map(|x| x.nombre).unwrap_or("En el juego");
        let col = if elegida.is_some() {
            crate::oscuro::O_TITULO
        } else {
            crate::oscuro::O_APAGADO
        };
        let t = self.ui.acortar(nombre, combo.w - 30.0, 11.0);
        self.ui.texto_caja(
            &t,
            r(combo.x + 14.0, combo.y, combo.w - 28.0, combo.h),
            ui::Alin::Centro,
            11.0,
            col,
            elegida.is_some(),
            ui::Trazo::Sombra,
        );
        let mut d = 0;
        if self.ui.boton(r(combo.x, combo.y, 14.0, combo.h), "<") {
            d = -1;
        }
        if self
            .ui
            .boton(r(combo.x + combo.w - 14.0, combo.y, 14.0, combo.h), ">")
        {
            d = 1;
        }
        // Clic en el retrato: la siguiente.
        let marco = r(689.0, 103.0, 65.0, 86.0);
        if self.zona(marco) {
            d = 1;
        }
        if d != 0 {
            c.mover_familiar(d);
        }
        let elegida = c.criatura_elegida();
        // Descripción (la lista de abajo del combo).
        let lista = r(566.0, 150.0, 117.0, 38.0);
        self.ui.rect(lista, Color::new(0.0, 0.0, 0.0, 0.55));
        let (texto, col) = match elegida {
            Some(x) => (x.descripcion.to_string(), ui::M_TEXTO),
            None => (
                format!(
                    "{} criaturas: elegila acá o después con /FAMILIAR.",
                    criaturas.len()
                ),
                crate::oscuro::O_APAGADO,
            ),
        };
        let lineas = self.ui.envolver(&texto, lista.w - 6.0, 10.0);
        let n = lineas.len().min(3);
        let y0 = lista.y + ((lista.h - n as f32 * 12.0) / 2.0).max(0.0).floor();
        for (i, l) in lineas.iter().take(3).enumerate() {
            self.ui.texto_caja(
                l,
                r(lista.x + 3.0, y0 + i as f32 * 12.0, lista.w - 6.0, 12.0),
                ui::Alin::Centro,
                10.0,
                col,
                false,
                ui::Trazo::Sombra,
            );
        }
        // Retrato (`picFamiliar`): el elegido o, sin elegir, los de la clase rotando, apagados.
        let retrato = r(marco.x + 3.5, marco.y + 2.5, 58.0, 81.0);
        match elegida {
            Some(x) => {
                self.imagen_interfaz(&format!("{}.jpg", x.retrato), retrato);
                self.ui.borde(retrato, crate::oscuro::O_DORADO);
            }
            None => {
                let k = (get_time() / 1.6) as usize % criaturas.len();
                self.imagen_interfaz(&format!("{}.jpg", criaturas[k].retrato), retrato);
                self.ui.rect(retrato, Color::new(0.0, 0.0, 0.0, 0.55));
                self.ui.texto_caja(
                    "?",
                    retrato,
                    ui::Alin::Centro,
                    22.0,
                    crate::oscuro::O_TITULO,
                    true,
                    ui::Trazo::Sombra,
                );
                self.ui.borde(retrato, Color::new(0.45, 0.45, 0.48, 0.8));
            }
        }
        if let Some(i) = c.familiar {
            let t = format!("{}/{}", i + 1, criaturas.len());
            self.ui.texto_caja(
                &t,
                r(marco.x, marco.y + marco.h - 12.0, marco.w - 5.0, 11.0),
                ui::Alin::Der,
                9.0,
                crate::oscuro::O_TEXTO,
                true,
                ui::Trazo::Contorno,
            );
        }
    }

    fn crear_personaje(&mut self) {
        let c = self.crear.clone();
        let nombre = c.nombre.trim_end().to_string();
        if nombre != c.nombre {
            self.crear.nombre = nombre.clone();
            self.mensaje("Nombre invalido, se han removido los espacios al final del nombre");
            return;
        }
        if !nombre_valido(&nombre) {
            self.mensaje("Nombre inválido: usá sólo letras (sin acentos ni ñ) y espacios.");
            return;
        }
        // C-221: en el battle no se reparte nada, los números los pone el servidor.
        let battle = self.battle.activo;
        if c.puntos_skills() > 0 && !battle {
            self.mensaje(format!(
                "Te quedan {} puntos de skills por repartir: usá las flechitas al lado de cada skill.",
                c.puntos_skills()
            ));
            return;
        }
        // El VB6 dejaba crear el personaje con los 40 puntos de atributos sin repartir (todo en
        // 6), y un jugador nuevo que no veía las flechitas quedaba con un personaje inservible.
        if c.puntos_atributos() > 0 {
            self.mensaje(format!(
                "Te quedan {} puntos de atributos por repartir: usá las flechitas al lado de cada atributo.",
                c.puntos_atributos()
            ));
            return;
        }
        if !atributos_validos(&c.atributos) && !battle {
            self.mensaje("Atributos inválidos: cada uno va de 6 a 18 y se reparten 40 puntos.");
            return;
        }
        if let Some(e) = c.error_nombre_familiar() {
            self.mensaje(e);
            return;
        }
        if !self.red.as_ref().map(|r| r.conectado).unwrap_or(false) {
            self.mensaje("Error: Se ha perdido la conexion con el server.");
            self.conectar(AlConectar::EntrarCuenta);
            return;
        }
        let a = c.atributos;
        self.recien_creado = true;
        self.ya_dio_consejo = false;
        self.consola.clear();
        // C-195: el familiar elegido va justo antes (el servidor lo guarda al crear).
        if let Some((tipo, nombre)) = c.familiar_a_enviar().filter(|_| !battle) {
            self.enviar_extra(ao_protocol::PaqueteExtraCliente::FamiliarInicial { tipo, nombre });
        }
        self.enviar(ClientPacket::LoginNewChar {
            user_name: nombre,
            account: self.cuenta.clone(),
            race: c.raza as u8 + 1,
            gender: c.genero as u8 + 1,
            class: c.clase as u8 + 1,
            skills: c.skills,
            homeland: HOGARES[c.hogar.min(HOGARES.len() - 1)].0,
            fuerza: a[0],
            agilidad: a[1],
            inteligencia: a[2],
            carisma: a[3],
            constitucion: a[4],
            cabeza: c.cabeza,
        });
    }
}

/// Cuerpo inicial (desnudo) según raza y género (`DarCuerpoYCabeza` del servidor).
pub fn cuerpo_inicial(raza: usize, genero: usize) -> i16 {
    match (genero, raza) {
        (0, 0) | (1, 0) => 1,
        (0, 1) | (1, 1) => 2,
        (0, 2) | (1, 2) => 3,
        (0, 4) | (0, 3) => 52,
        (0, 5) => 248,
        (1, 3) | (1, 4) => 138,
        (1, 5) => 111,
        _ => 1,
    }
}

/// Brillo dorado alrededor de un botón o campo (dos bordes, uno difuso).
fn brillo_dorado(u: &ui::Ui, a: R) {
    u.borde(
        r(a.x - 2.0, a.y - 2.0, a.w + 4.0, a.h + 4.0),
        Color::new(1.0, 0.80, 0.35, 0.25),
    );
    u.borde(
        r(a.x - 1.0, a.y - 1.0, a.w + 2.0, a.h + 2.0),
        Color::new(1.0, 0.85, 0.45, 0.55),
    );
    u.borde(a, Color::new(1.0, 0.90, 0.60, 0.85));
}

/// Ojo para mostrar u ocultar la contraseña (tachado si está oculta).
fn ojo(u: &ui::Ui, a: R, abierto: bool, encima: bool) {
    let s = u.escala;
    let (cx, cy) = (u.x(a.x + a.w / 2.0), u.y(a.y + a.h / 2.0));
    let c = if encima {
        Color::new(1.0, 0.88, 0.55, 1.0)
    } else {
        Color::new(0.75, 0.68, 0.55, 1.0)
    };
    let g = (1.3 * s).max(1.2);
    // Párpados: dos arcos hechos con tramos.
    let (w, h) = (7.5 * s, 4.5 * s);
    let n = 10;
    for lado in [-1.0f32, 1.0] {
        for i in 0..n {
            let t0 = -1.0 + 2.0 * i as f32 / n as f32;
            let t1 = -1.0 + 2.0 * (i + 1) as f32 / n as f32;
            let y0 = lado * h * (1.0 - t0 * t0);
            let y1 = lado * h * (1.0 - t1 * t1);
            draw_line(cx + t0 * w, cy + y0, cx + t1 * w, cy + y1, g, c);
        }
    }
    draw_circle(cx, cy, 2.2 * s, c);
    if !abierto {
        draw_line(
            cx - 7.0 * s,
            cy + 5.0 * s,
            cx + 7.0 * s,
            cy - 5.0 * s,
            g + 1.5,
            Color::new(0.0, 0.0, 0.0, 1.0),
        );
        draw_line(cx - 7.0 * s, cy + 5.0 * s, cx + 7.0 * s, cy - 5.0 * s, g, c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Las clases con familiar son las del servidor (D-351) y cada retrato existe en
    /// `Interfaces/` del cliente viejo.
    #[test]
    fn retratos_de_familiares() {
        let con: Vec<&str> = CLASES
            .iter()
            .copied()
            .filter(|c| !familiares_de_clase(c).is_empty())
            .collect();
        assert_eq!(
            con,
            [
                "Clérigo",
                "Mago",
                "Bardo",
                "Druida",
                "Cazador",
                "Nigromante"
            ]
        );
        assert_eq!(familiares_de_clase("Mago").len(), 5);
        assert_eq!(familiares_de_clase("Druida").len(), 8);
        let dir =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../Cliente/Interfaces");
        if dir.is_dir() {
            for c in CLASES {
                for f in familiares_de_clase(c) {
                    assert!(dir.join(format!("{f}.jpg")).is_file(), "{f}");
                }
            }
            assert!(dir.join("mascotanodisp.jpg").is_file());
        }
    }

    /// C-195: las criaturas del cliente son las del servidor (plantillas, nombres y
    /// descripciones de `familiares.rs`).
    #[test]
    fn criaturas_iguales_al_servidor() {
        let fuente =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ao-game/src/familiares.rs");
        let Ok(t) = std::fs::read_to_string(&fuente) else {
            return;
        };
        for c in CRIATURAS {
            assert!(
                t.contains(&format!("= {};", c.npc)),
                "{}: {}",
                c.retrato,
                c.npc
            );
            assert!(
                t.contains(&format!("=> \"{}\",", c.descripcion)),
                "{}",
                c.retrato
            );
        }
        for clase in CLASES {
            for r in familiares_de_clase(clase) {
                assert!(criatura(r).is_some(), "{r}");
            }
        }
    }

    /// C-195: el selector del familiar en crear personaje.
    #[test]
    fn selector_de_familiar() {
        let mut c = CrearPj {
            clase: 1,
            nombre: "Merlin".into(),
            ..Default::default()
        };
        assert_eq!(CLASES[c.clase], "Mago");
        assert_eq!(c.criaturas().len(), 5);
        // Sin elegir: no se manda nada (se elige en el juego).
        assert_eq!((c.familiar, c.familiar_a_enviar()), (None, None));
        // Las flechas recorren "en el juego" y las cinco, en los dos sentidos.
        c.mover_familiar(1);
        assert_eq!(
            c.criatura_elegida().map(|x| x.nombre),
            Some("Elemental de fuego")
        );
        assert_eq!(c.familiar_a_enviar(), Some((128, String::new())));
        c.mover_familiar(-1);
        assert_eq!(c.familiar, None);
        c.mover_familiar(-1);
        assert_eq!(c.criatura_elegida().map(|x| x.retrato), Some("fatuo"));
        c.mover_familiar(1);
        assert_eq!(c.familiar, None);
        for _ in 0..4 {
            c.mover_familiar(1);
        }
        assert_eq!(
            c.criatura_elegida().map(|x| (x.npc, x.nombre)),
            Some((132, "Ely"))
        );
        // El nombre va limpio; uno inválido no se manda (y avisa antes de crear).
        c.nombre_familiar = "  Luz   del Alba ".into();
        assert_eq!(c.error_nombre_familiar(), None);
        assert_eq!(c.familiar_a_enviar(), Some((132, "Luz del Alba".into())));
        for malo in ["R2D2", "Ñandú", "merlin", "Un nombre larguisimo de mas"] {
            c.nombre_familiar = malo.into();
            assert!(c.error_nombre_familiar().is_some(), "{malo}");
            assert_eq!(c.familiar_a_enviar(), Some((132, String::new())), "{malo}");
        }
        c.nombre_familiar.clear();
        assert_eq!(c.error_nombre_familiar(), None);
        // Cambiar de clase borra la elección; una clase sin familiar no tiene qué elegir.
        c.cambiar_clase(1);
        assert_eq!(CLASES[c.clase], "Guerrero");
        assert_eq!((c.familiar, c.familiar_a_enviar()), (None, None));
        c.mover_familiar(1);
        assert_eq!(c.familiar, None);
        // El cazador elige entre sus bestias.
        let mut c = CrearPj {
            clase: CLASES.iter().position(|x| *x == "Cazador").unwrap(),
            ..Default::default()
        };
        c.mover_familiar(1);
        assert_eq!(c.familiar_a_enviar(), Some((133, String::new())));
        // Mismo cambio de clase (d = 0): la elección queda.
        c.cambiar_clase(0);
        assert_eq!(c.familiar, Some(0));
    }

    #[test]
    fn puntos() {
        let mut c = CrearPj::default();
        assert_eq!(c.puntos_atributos(), 40);
        assert!(atributos_validos(&c.atributos));
        assert!(atributos_validos(&[18, 18, 6, 6, 6]));
        assert!(!atributos_validos(&[18, 18, 18, 18, 6]));
        assert!(!atributos_validos(&[5, 6, 6, 6, 6]));
        assert!(!atributos_validos(&[19, 6, 6, 6, 6]));
        assert_eq!(c.puntos_skills(), 10);
        c.atributos[0] = 18;
        c.skills[3] = 4;
        assert_eq!(c.puntos_atributos(), 28);
        assert_eq!(c.puntos_skills(), 6);
        c.genero = 1;
        c.raza = 5;
        c.ajustar_cabeza();
        assert_eq!(c.cabeza, 570);
    }

    #[test]
    fn modificadores_de_raza() {
        // Sin datos del juego: los de fábrica (Balance.dat del servidor).
        assert_eq!(mod_raza(None, 0), [2, 1, 1, 0, 2]);
        assert_eq!(mod_raza(None, 4), [3, -1, -7, -1, 4]);
        // Con datos: los que vienen (p. ej. un Balance.dat editado).
        let d = crate::datos_juego::DatosJuego::desde_json(
            r#"{"razas":[{"nombre":"Enano","modificadores":[4,0,-5,0,5]}]}"#,
        )
        .unwrap();
        assert_eq!(mod_raza(Some(&d), 4), [4, 0, -5, 0, 5]);
        // Una raza que no vino usa la de fábrica.
        assert_eq!(mod_raza(Some(&d), 5), [5, -2, -6, -4, 3]);
    }

    /// Los de fábrica tienen que ser los de `Servidor/Dat/Balance.dat`.
    #[test]
    fn modificadores_de_fabrica_iguales_a_balance() {
        let ruta = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../Servidor/Dat/Balance.dat");
        let Ok(texto) = std::fs::read_to_string(&ruta) else {
            return;
        };
        for (i, raza) in RAZAS.iter().enumerate() {
            for (j, atr) in [
                "Fuerza",
                "Agilidad",
                "Inteligencia",
                "Carisma",
                "Constitucion",
            ]
            .iter()
            .enumerate()
            {
                let clave = format!("{raza}{atr}=");
                let v: i32 = texto
                    .lines()
                    .find_map(|l| l.trim().strip_prefix(&clave))
                    .map(|v| v.trim().trim_start_matches('+').parse().unwrap())
                    .unwrap();
                assert_eq!(MOD_RAZA[i][j], v, "{raza} {atr}");
            }
        }
    }

    #[test]
    fn nombres() {
        assert!(nombre_valido("Juan Perez"));
        assert!(!nombre_valido("Juan_1"));
        assert!(!nombre_valido("  "));
    }
}

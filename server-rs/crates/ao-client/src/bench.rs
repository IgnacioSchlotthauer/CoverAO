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
    app.paquete(S::ChangeMap {
        map: 1,
        version: 0,
        map_name: "Prueba".into(),
    });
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

/// Modo de demostración (sólo para desarrollo, C-198): con `COVERAO_DEMO` el cliente entra con
/// el personaje de mentira de [`correr`] y sigue andando normalmente (para manejarlo con el
/// mouse, p. ej. con `xdotool` bajo `xvfb-run`, y sacar capturas). Si además está
/// `COVERAO_DEMO_ORDENES=archivo`, cada medio segundo lee ese archivo, hace lo que dice cada
/// renglón (`tienda`, `boveda`, `est`, `cerrar`, `skills n`, `guia clase raza nivel`, `captura
/// ruta.png`) y lo vacía.
pub fn demo_entrar(app: &mut App) {
    app.mostrar_fps = false;
    app.cfg.juego.consejos = false;
    entrar(app);
    app.user.skill_pts = 25;
}

/// Ver [`demo_entrar`]. Se llama una vez por cuadro, después de dibujar.
pub fn demo_cuadro(app: &mut App) {
    thread_local! {
        static ULTIMA: std::cell::Cell<f64> = const { std::cell::Cell::new(0.0) };
    }
    let Some(ruta) = std::env::var_os("COVERAO_DEMO_ORDENES") else {
        return;
    };
    let t = get_time();
    if t - ULTIMA.get() < 0.5 {
        return;
    }
    ULTIMA.set(t);
    let Ok(texto) = std::fs::read_to_string(&ruta) else {
        return;
    };
    if texto.trim().is_empty() {
        return;
    }
    let _ = std::fs::write(&ruta, "");
    for l in texto.lines() {
        let (orden, arg) = l.trim().split_once(' ').unwrap_or((l.trim(), ""));
        match orden {
            "tienda" => app.paquete(S::CommerceInit),
            // D-438: la ventana del pirata del puerto con un pasaje elegido.
            "pirata" => demo_pirata(app),
            "boveda" => app.paquete(S::BankInit),
            // D-439: inventario 6×6 con las ranuras de equipo llenas.
            "inv6" => demo_inventario_6x6(app),
            // P-03: la cantidad de la bóveda en 1000 (el botón rápido).
            "cant" => {
                if let Some(v) = app.v.banco.as_mut() {
                    v.cantidad = arg.to_string();
                }
            }
            // `herrero [ELEGIDO]`, `carpintero [ELEGIDO]`: con cosas para fabricar.
            "herrero" => {
                app.probar_ventana("HERRERO");
                if let Some(v) = app.v.herrero.as_mut() {
                    v.paneles.sel = arg.trim().parse().ok();
                }
            }
            "carpintero" => {
                app.probar_ventana("CARPINTERO");
                if let Some(v) = app.v.carpintero.as_mut() {
                    v.paneles.sel = arg.trim().parse().ok();
                }
            }
            "comercio" => app.paquete(S::UserCommerceInit),
            // `est [CLASE RAZA]` (desde 1).
            "est" => {
                app.v.estadisticas = true;
                let n: Vec<u8> = arg.split_whitespace().filter_map(|x| x.parse().ok()).collect();
                if let [clase, raza] = n[..] {
                    (app.user.mini.clase, app.user.mini.raza) = (clase, raza);
                    app.user.atributos = [18, 21, 21, 8, 18];
                    app.user.skills = std::array::from_fn(|i| ((i * 37) % 60) as u8);
                }
            }
            // P-134: `mapa PESTAÑA [ELEGIDO [DESPLAZAMIENTO [CRIATURA]]]` (números; elegido 0 = ninguno).
            "mapa" => {
                let n: Vec<i32> = arg.split_whitespace().filter_map(|x| x.parse().ok()).collect();
                let de = |i: usize| n.get(i).copied().unwrap_or(0);
                app.v.mapa = true;
                app.v.mapa_capa = de(0) as u8;
                if let crate::mapa_mundo::Estado::Listo(v) = &mut app.mapa_mundo {
                    v.elegido = i16::try_from(de(1)).ok().filter(|m| *m > 0);
                    v.npc_abierto = Some(de(3)).filter(|c| *c > 0);
                    v.centrar = n.len() < 3;
                    v.lista_scroll = de(2) as f32;
                }
            }
            // P-128: `crearpj CLASE RAZA [1 = de batalla] [CARA]` (posiciones en las listas): la pantalla de crear personaje.
            "crearpj" => {
                let n: Vec<usize> = arg.split_whitespace().filter_map(|x| x.parse().ok()).collect();
                app.pantalla = crate::app::Pantalla::CrearPj;
                app.crear.clase = n.first().copied().unwrap_or(0).min(crate::app::CLASES.len() - 1);
                app.crear.raza = n.get(1).copied().unwrap_or(0).min(5);
                app.crear.nombre = "Prysthel".into();
                app.battle.activo = n.get(2) == Some(&1);
                app.crear.ajustar_cabeza();
                app.caras = crate::tienda::Caras { horas: 0, premium: 250, tienda: 400 };
                if let Some(c) = n.get(3).and_then(|&k| app.crear.cabezas().get(k).copied()) {
                    app.crear.cabeza = c;
                }
            }
            // `solapader N`: el panel de la derecha (0 inventario, 1 conjuros, 2 menú).
            "solapader" => app.pestana_inv = arg.parse().unwrap_or(0),
            // `cuenta N`: la pantalla de la cuenta con N personajes.
            "cuenta" => {
                let n = arg.parse().unwrap_or(3);
                app.pjs = (1..=n)
                    .map(|i| crate::app::Pj { nombre: format!("Prysthel {i}"), cabeza: i, cara: 0, cuerpo: 1, casco: 2, arma: 2, escudo: 2, nivel: 20, mapa: 34, clase: 1, color: 1 })
                    .collect();
                app.pantalla = Pantalla::Cuenta;
            }
            // `lugar MAPA X Y`: como si el personaje estuviera ahí (para el mapa del mundo).
            "lugar" => {
                let n: Vec<i16> = arg.split_whitespace().filter_map(|x| x.parse().ok()).collect();
                if let [m, x, y] = n[..] {
                    (app.mundo.mapa, app.mundo.user_x, app.mundo.user_y) = (m, x as i32, y as i32);
                }
            }
            // C-199: `guia CLASE RAZA NIVEL` (números) abre la guía de esa clase.
            "guia" => demo_guia(app, arg),
            // C-224: `ranking TABLA` abre el ranking del battle con números de mentira.
            "ranking" => crate::ranking::demo(app, arg),
            // C-228: `cola ESTADO` y `marcador MODO FASE` (números), con datos de mentira.
            "cola" => crate::partidas::demo_cola(app, arg),
            "marcador" => crate::partidas::demo_marcador(app, arg),
            // C-260: `arena RIVALES`: el panel del Coliseo.
            "arena" => {
                (app.battle.activo, app.battle.arena) = (true, arg.parse().ok());
            }
            // C-230: `objetivo colina DUEÑO` u `objetivo bandera`, alrededor del personaje.
            "objetivo" => crate::objetivos::demo(app, arg),
            "titulos" => crate::titulos::demo(app),
            "tutorial" => crate::tutorial::demo(app, arg),
            "torneo" => crate::torneo::demo(app, arg),
            "bandos" => crate::bandos::demo(app, arg),
            "clanes" => crate::clanes::demo(app, arg),
            "grupo" => crate::grupo::demo(app, arg),
            "clanm" => crate::clan_mundo::demo(app, arg),
            // D-520: cuatro soldados, cada uno con un aura de los mejores del battle.
            "auras" => {
                demo_insignias(app, 0);
                for (ci, n) in (900..903).chain([app.mundo.user_char]).zip(1..) {
                    if let Some(p) = app.mundo.personajes.get_mut(&ci) {
                        p.aura_battle = n;
                    }
                }
            }
            // D-591: cada fila, los cinco niveles de efecto: espadas, báculos, arcos y dagas.
            "brillos" => demo_brillos(app),
            // C-309: `escena ARCHIVO`: los dibujos de las tarjetas del lanzador (ver `demo_escena`).
            "escena" => demo_escena(app, arg),
            // C-286: `conjuros 6,101` repite esos hechizos (hasta ocho) cada dos segundos, de a pares de personajes.
            "conjuros" => demo_conjuros(app, arg),
            // D-627: `habilidad [167,156,...]`: la activa, las esperas y dos rivales con la defensa cambiada.
            "habilidad" => crate::habilidades::demo(app, arg),
            "cerrar" => cerrar_todo(app),
            "skills" => app.user.skill_pts = arg.parse().unwrap_or(10),
            // P-17: `gmmod SOLAPA [texto]` abre el panel de /MOD (ver `gm_mod::demo`).
            "gmmod" => crate::gm_mod::demo(app, arg),
            // D-445: `subasta SOLAPA` abre la casa de subastas con lotes de mentira.
            "subasta" => crate::subasta::demo(app, arg),
            "compras" => crate::compras::demo(app, arg),
            // C-248: `premium SOLAPA [PRODUCTO [COLOR [comprar]]]`, la tienda por créditos. C-316: `premium cofre [QUÉ...]`.
            "premium" => crate::tienda::demo(app, arg),
            // D-553: `cara [ventana|vacia|retrato]`.
            "cara" => crate::caras::demo(app, arg),
            "foto" => crate::foto::demo(app, arg),
            // `beneficios PERSONAJES BOVEDA ATAJOS`.
            "beneficios" => {
                let n: Vec<u8> = arg.split_whitespace().filter_map(|x| x.parse().ok()).collect();
                if let [personajes, boveda, atajos] = n[..] {
                    app.recibir_beneficios(crate::tienda::Beneficios { personajes, boveda, atajos });
                }
            }
            // `consola`: mensajes de una pelea con charla en el medio (P-90, P-91); con `todo`
            // se muestran también los tipos apagados de fábrica.
            "consola" => demo_consola(app, arg == "todo"),
            // `solapa todo|chat|combate|global`.
            "solapa" => app.cfg.consola.solapa = arg.to_string(),
            // `opciones N`: Opciones en la solapa N (desde 0).
            "opciones" => {
                app.abrir_opciones();
                if let Some(o) = app.v.opciones.as_mut() {
                    o.pestana = arg.parse().unwrap_or(0);
                }
            }
            // P-100: `musica MAPA NÚMERO`, como al entrar a un mapa; `remo`: un paso en la barca.
            "musica" => {
                let (m, n) = arg.split_once(' ').unwrap_or((arg, "0"));
                app.son.mapa_nuevo(m.parse().unwrap_or(0));
                app.son.pedir_musica(n.parse().unwrap_or(0));
            }
            "remo" => app.son.wav(50, 0),
            "bajar" => app.son.dejar_de_navegar(),
            // D-465: `insignias NIVEL`: un soldado de cada ejército con el aura de los rangos altos.
            "insignias" => demo_insignias(app, arg.parse().unwrap_or(1)),
            "captura" => {
                get_screen_data().export_png(arg);
            }
            _ => {}
        }
    }
}

/// `insignias`: ver [`demo_cuadro`].
fn demo_insignias(app: &mut App, nivel: u8) {
    let (x, y) = (app.mundo.user_x, app.mundo.user_y);
    // Con el equipo de facción puesto: arma, escudo y casco de cada ejército.
    for (i, (ejercito, privilegios, nombre, body, (weapon, shield, helmet))) in [
        (1u8, 6u8, "Legionario", 169, (49, 50, 54)),
        (2, 4, "Mariscal", 497, (57, 54, 58)),
        (3, 3, "Avatar", 322, (53, 52, 56)),
    ]
    .into_iter()
    .enumerate()
    {
        let ci = 900 + i as i16;
        app.paquete(S::CharacterCreate {
            char_index: ci,
            body,
            head: 1,
            heading: 3,
            x: (x - 3 + 3 * i as i32) as u8,
            y: (y + 2) as u8,
            weapon,
            shield,
            helmet,
            fx: 0,
            fx_loops: 0,
            name: nombre.into(),
            criminal: 0,
            privileges: privilegios,
        });
        app.paquete_extra(ao_protocol::PaqueteExtra::InsigniaFaccion { char_index: ci, ejercito, nivel });
    }
}

fn demo_brillos(app: &mut App) {
    let (x, y) = (app.mundo.user_x, app.mundo.user_y);
    let armas = [
        [(4, "1,20152,B8C8E0"), (32, "2,16134,2FA8FF"), (41, "3,20128,FFE08A"), (26, "4,20185,FF0000"), (61, "5,20146,8FB4FF")],
        [(37, "1,20153,5CD65C"), (59, "2,20152,FF8C14"), (39, "3,20147,FF5A1E"), (34, "4,16134,2FA8FF"), (46, "5,20133,9A3CFF")],
        [(7, "1,20152,B8C8E0"), (40, "2,20147,FF5A1E"), (43, "3,20128,FFE08A"), (35, "4,16134,2FA8FF"), (63, "5,20146,8FB4FF")],
        [(8, "1,20152,B8C8E0"), (8, "2,20147,FF5A1E"), (44, "3,20128,FFE08A"), (25, "4,20152,FF0000"), (64, "5,20146,8FB4FF")],
    ];
    for (f, fila) in armas.into_iter().enumerate() {
        for (c, (weapon, brillo)) in fila.into_iter().enumerate() {
            let ci = 910 + (f * 5 + c) as i16;
            app.paquete(S::CharacterCreate {
                char_index: ci,
                body: if f == 3 { 416 } else { 169 },
                head: 1,
                heading: 3,
                x: (x - 6 + 3 * c as i32) as u8,
                y: (y - 4 + 3 * f as i32) as u8,
                weapon,
                shield: 2,
                helmet: 2,
                fx: 0,
                fx_loops: 0,
                name: String::new(),
                criminal: 0,
                privileges: 0,
            });
            let brillo = ao_protocol::brillo::Brillo::desde_texto(brillo);
            app.paquete_extra(ao_protocol::PaqueteExtra::Brillo { char_index: ci, brillo });
            // Abajo, con el colgante además (D-604); la última fila, montados.
            if f >= 2 {
                let rgb = [[0xFF, 0x46, 0x46], [0x4C, 0x8C, 0xFF], [0xFF, 0xC2, 0x2E], [0x5C, 0xD6, 0x5C], [0xC0, 0x60, 0xFF]][c];
                let brillo = ao_protocol::brillo::Brillo { nivel: c as u8 + 1, figura: 20152, rgb };
                app.paquete_extra(ao_protocol::PaqueteExtra::BrilloColgante { char_index: ci, brillo });
            }
        }
    }
}

/// `escena`: arma lo que dice el archivo, un renglón por cosa, y lo deja sin nombres ni ventanas:
/// `mapa N X Y`; `pj X Y RUMBO CUERPO CABEZA CASCO ARMA ESCUDO [BRILLO [ROPA]]` (el primero es el del jugador; `ROPA`, si va montado);
/// `obj X Y GRH`; `conjuro HECHIZO DESDE HACIA` (personajes, desde 1).
fn demo_escena(app: &mut App, archivo: &str) {
    let texto = std::fs::read_to_string(archivo).unwrap_or_default();
    cerrar_todo(app);
    app.cfg.juego.nombres = false;
    let mut n = 0i16;
    for l in texto.lines() {
        let p: Vec<&str> = l.split_whitespace().collect();
        let v = |i: usize| p.get(i).and_then(|x| x.parse::<i16>().ok()).unwrap_or(0);
        match p.first().copied() {
            Some("mapa") => app.paquete(S::ChangeMap { map: v(1), version: 0, map_name: String::new() }),
            Some("pj") => {
                n += 1;
                let ci = 800 + n;
                app.paquete(S::CharacterCreate {
                    char_index: ci,
                    body: v(4),
                    head: v(5),
                    heading: v(3) as u8,
                    x: v(1) as u8,
                    y: v(2) as u8,
                    weapon: v(7),
                    shield: v(8),
                    helmet: v(6),
                    fx: 0,
                    fx_loops: 0,
                    name: String::new(),
                    criminal: 0,
                    privileges: 0,
                });
                if n == 1 {
                    app.paquete(S::UserCharIndexInServer { char_index: ci });
                }
                if let Some(b) = p.get(9) {
                    let brillo = ao_protocol::brillo::Brillo::desde_texto(b);
                    app.paquete_extra(ao_protocol::PaqueteExtra::Brillo { char_index: ci, brillo });
                }
                if v(10) > 0 {
                    app.paquete_extra(ao_protocol::PaqueteExtra::Jinete { char_index: ci, ropa: v(10), aspecto: 0 });
                }
            }
            Some("obj") => app.paquete(S::ObjectCreate { x: v(1) as u8, y: v(2) as u8, grh_index: v(3), name: String::new() }),
            Some("conjuro") => {
                app.mundo.conjurar(&app.r, &crate::conjuros::Aviso { hechizo: v(1), desde: 800 + v(2), hacia: 800 + v(3), vueltas: 0 }, 0, 0);
            }
            _ => {}
        }
    }
}

/// `conjuros`: ver [`demo_cuadro`].
fn demo_conjuros(app: &mut App, arg: &str) {
    let lista: Vec<i16> = arg.split(',').filter_map(|n| n.trim().parse().ok()).take(8).collect();
    let (ux, uy) = (app.mundo.user_x, app.mundo.user_y);
    for (k, &hechizo) in lista.iter().enumerate() {
        let (x, y) = (ux - 7 + k as i32 % 2 * 8, uy - 5 + k as i32 / 2 * 3);
        let (desde, hacia) = (900 + k as i16 * 2, 901 + k as i16 * 2);
        if !app.mundo.personajes.contains_key(&hacia) {
            for (ci, dx, rumbo) in [(desde, 0, 2), (hacia, 5, 4)] {
                let mut p = app.mundo.personajes.get(&app.mundo.user_char).cloned().unwrap_or_default();
                (p.x, p.y, p.rumbo) = (x + dx, y, rumbo);
                p.nombre = if ci == hacia { hechizo.to_string() } else { String::new() };
                p.dialogo = None;
                app.mundo.personajes.insert(ci, p);
                if let Some(b) = app.mundo.bm(x + dx, y) {
                    b.personaje = ci;
                }
            }
        }
        if let Some(p) = app.mundo.personajes.get_mut(&hacia) {
            p.nombre = hechizo.to_string();
        }
        app.mundo.conjurar(&app.r, &crate::conjuros::Aviso { hechizo, desde, hacia, vueltas: 0 }, 0, 0);
    }
}

/// `consola`: ver [`demo_cuadro`].
fn demo_consola(app: &mut App, todo: bool) {
    use crate::app::Canal;
    let c = &mut app.cfg.consola;
    (c.fallos, c.palabras_magicas, c.servidor) = (todo, todo, todo);
    app.consola.clear();
    for _ in 0..3 {
        app.paquete(S::NPCSwing);
        app.paquete(S::UserHitNPC { damage: 87 });
        app.paquete(S::UserSwing);
    }
    app.consola("[Prysthel]¿Vamos al dungeon?", WHITE, false, false, Canal::Chat);
    app.paquete(S::UserHitNPC { damage: 112 });
    app.paquete(S::NPCSwing);
    for _ in 0..4 {
        app.consola_fuente("Estás demasiado lejos.", 3, Canal::Chat);
    }
    app.consola_fuente("Has ganado 1500 puntos de experiencia.", 2, Canal::Combate);
    app.consola("[Global] Legolas: vendo escudo", GREEN, false, false, Canal::Global);
    app.consola_fuente("Servidor> Iniciando WorldSave", 6, Canal::Chat);
}

/// `pirata`: la tienda con los pasajes de un pirata del puerto y el primero elegido (para ver
/// "Viajar ya", D-438).
fn demo_pirata(app: &mut App) {
    let pases = [
        ("Pase: Nix a Rinkel", 597i16, 1200.0f32),
        ("Pase: Nix a Banderbill", 598, 1500.0),
        ("Pase: Nix a Ullathorpe", 599, 900.0),
        ("Pase: Nix a Nueva Esperanza", 600, 2500.0),
        ("Pase: Nix a Arghal", 601, 1800.0),
        ("Pase: Nix a Lindos", 602, 2100.0),
        ("Pase: Nix a Tiama", 603, 1600.0),
        ("Pase: Nix a Suramei", 604, 3200.0),
    ];
    for i in 1..=20u8 {
        let (name, obj_index, price) = pases
            .get(i as usize - 1)
            .map(|(n, o, p)| (n.to_string(), *o, *p))
            .unwrap_or_default();
        let amount = if obj_index > 0 { 100 } else { 0 };
        let obj_type = if obj_index > 0 {
            crate::viaje_directo::OT_PASAJES
        } else {
            0
        };
        let grh_index = if obj_index > 0 { 910 } else { 0 };
        app.paquete(S::ChangeNPCInventorySlot {
            slot: i,
            name,
            amount,
            price,
            grh_index,
            obj_index,
            obj_type,
            max_hit: 0,
            min_hit: 0,
            def: 0,
        });
    }
    app.paquete(S::CommerceInit);
    if let Some(v) = app.v.comercio.as_mut() {
        v.sel_npc = Some(0);
    }
}

/// `inv6`: el inventario de 36 casillas y las ranuras de equipo como las manda el servidor
/// (D-439), con objetos de verdad de `obj.dat`.
fn demo_inventario_6x6(app: &mut App) {
    app.disposicion_inventario(36, true, 44);
    app.inv = vec![crate::app::Item::default(); 36];
    // (casilla, objeto, nombre, grh, tipo, cantidad, equipado)
    let objs: [(u8, i16, &str, i16, u8, i16, bool); 23] = [
        (1, 38, "Poción Roja", 542, 11, 250, false),
        (2, 37, "Poción Azul", 541, 11, 180, false),
        (3, 1, "Manzana Roja", 506, 1, 40, false),
        (4, 480, "Flecha", 752, 32, 500, false),
        (5, 386, "Lingote de Hierro", 724, 29, 120, false),
        (6, 387, "Lingote de Plata", 725, 29, 35, false),
        (7, 388, "Lingote de Oro", 723, 29, 12, false),
        (8, 127, "Hacha de Leñador", 565, 2, 1, false),
        (9, 164, "Espada Corta", 588, 2, 1, false),
        (10, 976, "Anillo del Carisma (+10)", 879, 18, 1, true),
        (11, 40, "Atlas Argentum", 538, 12, 1, false),
        (12, 661, "Casco Dorado", 883, 3, 1, false),
        (13, 654, "Escudo del Caballero", 1035, 3, 1, false),
        (14, 902, "Trozo de Pergamino", 910, 12, 3, false),
        (26, 129, "Hacha de Dos Filos", 566, 2, 1, false),
        (31, 1342, "Montura (Altos)", 30094, 44, 1, false),
        (36, 38, "Poción Roja", 542, 11, 1000, false),
        (37, 2, "Espada Larga", 504, 2, 1, true),
        (38, 195, "Armadura de Placas Completa", 605, 3, 1, true),
        (39, 132, "Casco de Campeón", 559, 3, 1, true),
        (40, 652, "Escudo Legendario", 5203, 3, 1, true),
        (41, 474, "Barca", 749, 31, 1, false),
        (43, 606, "Runa De teletrasportacion", 707, 38, 1, false),
    ];
    for (slot, obj_index, name, grh_index, obj_type, amount, equipped) in objs {
        app.paquete(S::ChangeInventorySlot {
            slot,
            obj_index,
            name: name.to_string(),
            amount,
            equipped,
            grh_index,
            obj_type,
            max_hit: 0,
            min_hit: 0,
            def: 0,
            sale_price: 100.0,
            can_use: 1,
        });
    }
    app.pestana_inv = 0;
}

/// `guia CLASE RAZA NIVEL`: el personaje de mentira pasa a ser de esa clase, raza y nivel, con
/// la ropa que le toca equipada y el primer hechizo de la guía aprendido (para ver las marcas),
/// y se abre la guía.
fn demo_guia(app: &mut App, arg: &str) {
    let n: Vec<u8> = arg
        .split_whitespace()
        .filter_map(|x| x.parse().ok())
        .collect();
    app.user.mini.clase = n.first().copied().unwrap_or(2);
    app.user.mini.raza = n.get(1).copied().unwrap_or(1);
    app.user.nivel = n.get(2).copied().unwrap_or(30);
    app.v.guia = None;
    app.abrir_guia();
    let datos = crate::guia_clase::GuiaDatos::cargar(&app.r.dir)
        .or_else(|| crate::guia_clase::GuiaDatos::cargar(&crate::config::carpeta_exe()));
    let Some(g) = datos else { return };
    let Some(c) = g.clase(app.user.mini.clase) else {
        return;
    };
    let nivel = &c.niveles[(app.user.nivel.clamp(1, 50) - 1) as usize];
    let bajos = crate::guia_clase::raza_baja(app.user.mini.raza);
    let ropa = if bajos { "Cuerpo (bajos)" } else { "Cuerpo" };
    if let (Some(o), Some(it)) = (
        nivel
            .equipo
            .get(ropa)
            .and_then(|o| g.objetos.get(o).map(|x| (*o, x))),
        app.inv.get_mut(0),
    ) {
        it.obj = o.0 as i16;
        it.nombre = o.1.nombre.clone();
        it.grh = o.1.grh as i16;
        it.equipado = true;
    }
    if let Some(h) = c.niveles.iter().flat_map(|n| n.hechizos.iter()).next() {
        app.hechizos[0] = (
            h.hechizo as i16,
            g.hechizos
                .get(&h.hechizo)
                .map(|x| x.nombre.clone())
                .unwrap_or_default(),
        );
    }
}

/// Corre la prueba y termina.
pub async fn correr(app: &mut App) {
    let cuadros = std::env::var("COVERAO_BENCH_CUADROS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(300usize);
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
        ("Aviso (panel oscuro)", |a| {
            a.mensaje("Mensaje de prueba del servidor para medir el panel oscuro.")
        }),
        ("Confirmar (panel oscuro)", |a| {
            a.v.confirmar = Some((
                "¿Seguro que querés hacer esto? No se puede deshacer.".into(),
                AlConfirmar::Extra("NADA".into()),
            ))
        }),
        ("Pantalla conectar", |a| a.pantalla = Pantalla::Conectar),
        ("Pantalla crear cuenta", |a| {
            a.pantalla = Pantalla::CrearCuenta
        }),
        ("Pantalla cuenta", |a| a.pantalla = Pantalla::Cuenta),
        ("Pantalla crear personaje", |a| {
            a.pantalla = Pantalla::CrearPj
        }),
    ];
    let solo = std::env::var("COVERAO_BENCH_SOLO")
        .unwrap_or_default()
        .to_lowercase();
    // Dos vueltas: la primera vez que se abre cada ventana (decodificar, reescalar, letras
    // nuevas) y la segunda (todo ya hecho).
    let vueltas = std::env::var("COVERAO_BENCH_VUELTAS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(2u32);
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
                while get_time() < fin
                    && !matches!(app.mapa_mundo, crate::mapa_mundo::Estado::Listo(_))
                {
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

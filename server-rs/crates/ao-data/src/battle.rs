//! `Dat/Battle.dat` (D-480..D-482): mapas, base, coliseo, monedas, kit, hechizos, precios y NPCs
//! del modo Battlemap. No existe en el VB6. Sólo lo lee el servidor con `[battle] activo = true`:
//! el mundo no lo abre nunca.
//!
//! El archivo es Windows-1252 con secciones `[X]`, claves `K=V` y comentarios que empiezan con
//! `'`. Los bloques de kit, hechizos, precios y tiendas los escribe `tools/battle_datos.py`.

use crate::consts::{class, race, trigger, LISTA_CLASES};
use crate::maps::{NpcSpawn, ObjSlot};
use crate::misc::MotdLine;
use crate::objs::ObjDb;
use crate::paths::DataPaths;
use crate::world::GameData;
use ao_protocol::battle::Modo;
use std::collections::BTreeMap;
use vb6compat::encoding::decode_text_file;
use vb6compat::ini::IniReader;

/// Qué hace un NPC de la base al hacerle doble clic (`TipoBattle`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoNpcBattle {
    /// Tienda de equipo por monedas.
    Intendente,
    /// Repone pociones y flechas gratis.
    Boticario,
    /// Lleva al Coliseo.
    Guia,
    /// Lleva al Coliseo de novatos (D-494).
    GuiaNovatos,
    /// Muestra el ranking (D-492).
    Cronista,
    /// Abre las colas (D-510).
    MaestroArenas,
    /// Títulos, colores y cambio de nombre (D-516).
    Heraldo,
}

/// Un mapa de pelea siempre abierto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arena {
    pub mapa: i16,
    pub nombre: String,
    /// Cómo figura en `Battle-Muertes.csv`.
    pub modo: &'static str,
    /// Puntos de aparición.
    pub puntos: Vec<(i16, i16)>,
    /// Poder de equipo máximo para estar ahí, en centésimas.
    pub poder_maximo: Option<i32>,
}

/// Dónde se juega una partida de un modo con cola (D-510): los puntos de aparición de cada equipo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lugar {
    pub mapa: i16,
    pub nombre: String,
    pub puntos: [Vec<(i16, i16)>; 2],
}

/// `[ARENAS]`: la cola, las rondas y el Elo de las arenas 1 contra 1 y 2 contra 2 (D-510).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TablaArenas {
    pub elo_inicial: i32,
    /// Cuánto puede mover una partida, y cuánto en las primeras `partidas_nuevo`.
    pub k: i32,
    pub k_nuevo: i32,
    pub partidas_nuevo: i32,
    /// Diferencia de Elo que acepta la cola: `rango`, más `rango_paso` cada `rango_cada_seg` de
    /// espera, hasta `rango_max`. Pasados `cualquiera_seg`, con cualquiera (y mueve la mitad).
    pub rango: i32,
    pub rango_paso: i32,
    pub rango_cada_seg: i32,
    pub rango_max: i32,
    pub cualquiera_seg: i32,
    /// Con más diferencia de poder de equipo que esta (centésimas) hay que esperar `poder_seg`.
    pub poder_cerca: i32,
    pub poder_seg: i32,
    /// Partidas por día contra el mismo rival que cuentan para el Elo y las monedas.
    pub mismo_rival_dia: i32,
    pub rondas_para_ganar: i32,
    /// Contando las que terminan empatadas.
    pub max_rondas: i32,
    pub ronda_seg: i32,
    /// Lo que tiene que durar una partida para pagar.
    pub minimo_seg: i32,
    pub ganar: i32,
    pub perder: i32,
    /// Partidas para entrar en el ranking.
    pub minimo_ranking: i32,
    /// Las salas de 1 contra 1 y de 2 contra 2.
    pub salas: [Vec<Lugar>; 2],
}

/// `[EQUIPOS]`: las batallas de 4 contra 4 a 8 contra 8 (D-510).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TablaEquipos {
    /// Jugadores en total para que empiece y los que entran.
    pub minimo: i32,
    pub maximo: i32,
    /// Con el mínimo ya anotado se espera esto por si llegan más.
    pub espera_seg: i32,
    /// Muertes con las que se gana, y cuánto dura como mucho.
    pub meta: i32,
    pub duracion_seg: i32,
    pub fantasma_seg: i32,
    pub ganar: i32,
    pub empatar: i32,
    pub perder: i32,
    /// % de la partida que hay que estar para cobrar.
    pub presencia_pct: i32,
    pub minimo_seg: i32,
    pub lugares: Vec<Lugar>,
}

/// Lo propio de `[BANDERA]` (D-517), además de su [`TablaEquipos`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TablaBandera {
    /// Por lugar: dónde está el estandarte azul y dónde el rojo.
    pub bases: Vec<[(i16, i16); 2]>,
    /// El objeto de cada estandarte, y el que queda cuando se lo llevaron.
    pub objs: [i16; 2],
    pub vacio: i16,
    /// Monedas por llevar la del rival a la base propia y por recuperar la propia.
    pub capturar: i32,
    pub devolver: i32,
    /// Segundos tirada antes de volver sola a su base.
    pub vuelve_seg: i32,
}

/// Lo propio de `[COLINA]` (D-517), además de su [`TablaEquipos`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TablaColina {
    /// Por lugar: la esquina de arriba a la izquierda y la de abajo a la derecha.
    pub zonas: Vec<[(i16, i16); 2]>,
    /// Segundos con la zona para sumar un punto.
    pub punto_seg: i32,
    /// Segundos adentro para ganar una moneda.
    pub moneda_seg: i32,
}

/// `[EVENTOS]`: cuándo se juegan la bandera y la colina (D-517).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TablaEventos {
    /// Horas del día, en orden.
    pub horas: Vec<i32>,
    pub rotacion: Vec<Modo>,
    pub anotarse_min: i32,
    /// Minutos antes de empezar en los que se avisa de nuevo.
    pub avisos: Vec<i32>,
    pub espera_min: i32,
    pub gm_min: i32,
}

/// Lo más que entra en un torneo.
pub const MAX_CUPOS_TORNEO: i32 = 32;

/// `[TORNEO]` (D-519).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TablaTorneo {
    /// A qué horas se juega.
    pub horas: Vec<i32>,
    pub anotarse_min: i32,
    /// Minutos antes en los que se vuelve a avisar.
    pub avisos: Vec<i32>,
    pub minimo: i32,
    pub cupos: i32,
    pub inscripcion: i32,
    /// Lo que no va al campeón.
    pub casa_pct: i32,
    pub entre_rondas_seg: i32,
    pub espera_seg: i32,
    pub gm_min: i32,
}

/// `[BANDOS]`: la guerra de bandos (D-521).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TablaBandos {
    /// Puntos por cada muerte que paga y por ganar cada cosa.
    pub muerte: i32,
    pub arenas: i32,
    pub equipos: i32,
    pub evento: i32,
    pub torneo: i32,
    /// Lo que puede sumar cada uno por día.
    pub tope_diario: i32,
    /// Aporte de la semana para cobrar, y cuánto cobra el que ganó o empató.
    pub minimo: i32,
    pub premio: i32,
    pub empate: i32,
    /// Aporte de la temporada para el título.
    pub minimo_temporada: i32,
    /// Lo que sale cambiarse.
    pub cambio: i32,
    /// Cuántos más que el otro puede tener uno para seguir recibiendo gente.
    pub ventaja: i32,
    /// La batalla de bandos: día (1 = lunes), hora, jugadores en total para que empiece y puntos.
    pub dia: i32,
    pub hora: i32,
    pub jugadores: i32,
    pub batalla: i32,
}

/// `[CLANES]`: los clanes del battle (D-522).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TablaClanes {
    /// Lo que sale fundar uno.
    pub precio: i32,
    /// Cuántos entran, contando a todos, y cuántos pueden ser oficiales.
    pub miembros: usize,
    pub oficiales: usize,
    /// Aporte de la temporada para el título del mejor clan.
    pub minimo_temporada: i32,
    /// Desafíos: de cuántos por lado y a cuántas muertes por cada uno.
    pub lado_minimo: usize,
    pub lado_maximo: usize,
    pub muertes_por_jugador: i32,
    /// Minutos para aceptarlo, y otra vez para anotarse.
    pub espera_min: i32,
    /// Los que cuentan por día entre los mismos dos clanes.
    pub veces_por_dia: i32,
    pub k: i32,
    /// Días sin jugar del líder para que el puesto pase a otro.
    pub lider_ausente_dias: i32,
}

/// `[COLAS]`: lo que es igual para todos los modos (D-510).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TablaColas {
    /// Cuenta regresiva de cada ronda y cuánto se ve el resultado antes de volver a la base.
    pub cuenta_seg: i32,
    pub fin_seg: i32,
    /// Minutos sin poder anotarse para el que abandona una batalla por equipos.
    pub pena_min: i32,
    /// Minutos sin hacer nada en la cola antes de sacarlo.
    pub ausente_min: i32,
    /// La primera victoria del día en cada modo.
    pub primera_victoria: i32,
}

/// `[MONEDAS]`: cuánto paga cada muerte (PLAN-BATTLEMAP 4.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TablaMonedas {
    pub base: i32,
    pub asistencia: i32,
    /// % del daño recibido por la víctima para cobrar asistencia.
    pub asistencia_dano_pct: i32,
    /// Segundos hacia atrás que cuentan para el daño de la asistencia.
    pub asistencia_seg: i32,
    /// Segundos hacia atrás que cuentan para el que curó o sacó la parálisis al que mató.
    pub ayuda_seg: i32,
    pub primera_sangre: i32,
    /// `(racha, monedas)`, de menor a mayor.
    pub rachas: Vec<(i32, i32)>,
    pub cortar_racha_desde: i32,
    pub cortar_racha_por_muerte: i32,
    pub cortar_racha_tope: i32,
    /// Muertes seguidas desde las que la cabeza tiene precio.
    pub cabeza_desde: i32,
    pub venganza: i32,
    pub venganza_min: i32,
    /// Por cada punto de poder de equipo que la víctima tenga de más: `+pct %` con tope.
    pub equipo_mas_pct: i32,
    pub equipo_mas_tope: i32,
    /// Por cada punto que tenga de menos: `-pct %`, hasta quedar en `equipo_menos_tope %`.
    pub equipo_menos_pct: i32,
    pub equipo_menos_tope: i32,
    pub recien_aparecido_seg: i32,
    pub recien_aparecido_pct: i32,
}

/// `[ABUSO]`: rendimientos decrecientes y tope diario (PLAN-BATTLEMAP 4.4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TablaAbuso {
    pub misma_victima_min: i32,
    /// % de la 1.ª, 2.ª, 3.ª... muerte de la misma víctima; después de la última, la última.
    pub misma_victima_pct: Vec<i32>,
    pub tope_diario: i32,
    pub tope_diario_pct: i32,
    /// Hora (0..23) en la que empieza el día del battle.
    pub hora_reinicio: i32,
    /// Segundos sin moverse ni atacar para que matarlo no pague.
    pub pasiva_seg: i32,
    /// Matar a uno que no peleó ni se curó en toda la vida tampoco paga.
    pub pasiva_sin_pelea: bool,
    /// Más de estas muertes entre dos, por turnos y casi sin defenderse, en `intercambio_min`.
    pub intercambio_muertes: i32,
    pub intercambio_min: i32,
    /// % de la vida del que mata: si el que muere le sacó menos, casi no se defendió.
    pub intercambio_dano_pct: i32,
    /// Minutos de juego en los que un personaje es nuevo, y qué % paga matarlo.
    pub nuevo_min: i32,
    pub nuevo_pct: i32,
    /// Segundos sin hacer nada en un mapa de pelea para volver a la base (0 = nunca).
    pub ausente_seg: i32,
    /// `/DENUNCIAR` por jugador.
    pub denuncias_por_hora: i32,
}

/// `[TITULOS]` y `[COLORES]`: lo que se compra para el nombre (D-516).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TablaAdornos {
    /// `(título, monedas)`.
    pub titulos: Vec<(String, i32)>,
    pub colores: Vec<ColorNombre>,
    /// El de los premiados de la temporada anterior.
    pub campeon: [u8; 3],
    pub cambio_nombre: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColorNombre {
    pub nombre: String,
    pub rgb: [u8; 3],
    pub precio: i32,
}

/// Contenido de `Battle.dat`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BattleDat {
    /// Lo que contesta `/AYUDA`, en vez de `Help.dat`.
    pub ayuda: Vec<String>,
    pub base_mapa: i16,
    pub base_nombre: String,
    /// Dónde se aparece en la base.
    pub base_x: i16,
    pub base_y: i16,
    /// `(número de NPC, x, y)` de la base.
    pub base_npcs: Vec<(i16, i16, i16)>,
    pub coliseo: Arena,
    /// El Coliseo de los que recién empiezan (D-494).
    pub novatos: Arena,
    pub colas: TablaColas,
    pub salas: TablaArenas,
    pub equipos: TablaEquipos,
    pub bandera: TablaEquipos,
    pub colina: TablaEquipos,
    pub estandartes: TablaBandera,
    pub zona: TablaColina,
    pub eventos: TablaEventos,
    pub torneo: TablaTorneo,
    /// Muertes que hacen falta para el aura de la semana (D-520).
    pub aura_semana: i32,
    pub bandos: TablaBandos,
    pub clanes: TablaClanes,
    pub proteccion_seg: i32,
    pub fantasma_seg: i32,
    pub monedas: TablaMonedas,
    pub abuso: TablaAbuso,
    /// Cuánto dura una temporada (D-515).
    pub temporada_semanas: i32,
    /// Muertes de la temporada para los premios que son por muertes.
    pub temporada_minimo: i32,
    pub adornos: TablaAdornos,
    /// Por clase, en % (D-518): daño que hace, defensa y vida que cura. Sólo los que no están en 100.
    pub balance: Vec<(u8, [i32; 3])>,
    /// Cuántos personajes se ven de cada tabla del ranking.
    pub filas_ranking: usize,
    /// Muertes en el período para entrar en la tabla de K/D.
    pub minimo_kd: i32,
    /// Nivel mínimo del objeto desde el que un fabricado es de escalón 1, 2, 3 y 4.
    pub escalones: [i32; 4],
    /// `[RITMO]`: milisegundos entre dos golpes, dos hechizos y dos flechas, sin contar la velocidad
    /// de la clase (D-570). El mundo usa los de `Server.ini`.
    pub ritmo: [i32; 3],
    /// `(objeto, tope)` que repone el boticario.
    pub pociones: Vec<(i16, i16)>,
    /// `(objeto, tope)` para el que lleva un arma de proyectiles con munición.
    pub flecha: Option<(i16, i16)>,
    /// % del precio que paga el intendente por una pieza.
    pub recompra_pct: i32,
    /// Precio en monedas de cada pieza vendible.
    pub precios: BTreeMap<i16, i32>,
    /// Lo que se lee al entrar, en vez de `Motd.ini`.
    pub bienvenida: Vec<MotdLine>,
    kit: BTreeMap<String, Vec<i16>>,
    hechizos: BTreeMap<String, Vec<i16>>,
    tipos_npc: BTreeMap<i16, TipoNpcBattle>,
    /// Las secciones `[NPCn]` tal cual, para sumarlas a `NPCs.dat`.
    npcs_texto: String,
}

/// Clases de combate y su clave en `[KIT]` y `[HECHIZOS]`. Las trabajadoras no entran al battle.
pub const CLASES: [(u8, &str); 12] = [
    (class::MAGO, "MAGO"),
    (class::CLERIGO, "CLERIGO"),
    (class::BARDO, "BARDO"),
    (class::DRUIDA, "DRUIDA"),
    (class::NIGROMANTE, "NIGROMANTE"),
    (class::ASESINO, "ASESINO"),
    (class::LADRON, "LADRON"),
    (class::GUERRERO, "GUERRERO"),
    (class::PALADIN, "PALADIN"),
    (class::GLADIADOR, "GLADIADOR"),
    (class::CAZADOR, "CAZADOR"),
    (class::MERCENARIO, "MERCENARIO"),
];

/// Clave de la clase, o `None` si no puede entrar al battle.
pub fn clave_clase(clase: i32) -> Option<&'static str> {
    CLASES.iter().find(|(c, _)| *c as i32 == clase).map(|(_, k)| *k)
}

/// Una sección con sus claves (en mayúsculas) en el orden del archivo.
type Seccion = (String, Vec<(String, String)>);

fn secciones(texto: &str) -> Vec<Seccion> {
    let mut v: Vec<Seccion> = Vec::new();
    for l in texto.lines() {
        let l = l.trim();
        if l.is_empty() || l.starts_with('\'') {
            continue;
        }
        if let Some(n) = l.strip_prefix('[').and_then(|r| r.split(']').next()) {
            v.push((n.trim().to_uppercase(), Vec::new()));
        } else if let (Some((k, val)), Some(s)) = (l.split_once('='), v.last_mut()) {
            s.1.push((k.trim().to_uppercase(), val.trim().to_string()));
        }
    }
    v
}

struct Lector<'a>(&'a [Seccion]);

impl Lector<'_> {
    fn sec(&self, s: &str) -> Result<&[(String, String)], String> {
        self.0.iter().find(|x| x.0 == s).map(|x| x.1.as_slice()).ok_or_else(|| format!("falta [{s}]"))
    }
    fn txt(&self, s: &str, k: &str) -> Result<&str, String> {
        self.sec(s)?
            .iter()
            .find(|x| x.0 == k.to_uppercase())
            .map(|x| x.1.as_str())
            .ok_or_else(|| format!("[{s}] falta {k}"))
    }
    fn num<T: std::str::FromStr>(&self, s: &str, k: &str) -> Result<T, String> {
        let t = self.txt(s, k)?;
        t.parse().map_err(|_| format!("[{s}] {k}={t}: no es un número"))
    }
    fn lista<T: std::str::FromStr>(&self, s: &str, k: &str) -> Result<Vec<T>, String> {
        numeros(self.txt(s, k)?).ok_or_else(|| format!("[{s}] {k}: lista inválida"))
    }
    fn xy(&self, s: &str, k: &str) -> Result<Vec<i16>, String> {
        let t = self.txt(s, k)?;
        t.split('-')
            .map(|p| p.trim().parse().ok())
            .collect::<Option<Vec<i16>>>()
            .ok_or_else(|| format!("[{s}] {k}={t}: se espera n-n"))
    }
}

fn numeros<T: std::str::FromStr>(t: &str) -> Option<Vec<T>> {
    t.split(',').map(|p| p.trim().parse().ok()).collect()
}

/// "17-22,17-45": puntos de un mapa.
fn puntos(l: &Lector, s: &str, k: &str) -> Result<Vec<(i16, i16)>, String> {
    let malo = || format!("[{s}] {k}: se espera x-y,x-y,...");
    let v: Option<Vec<(i16, i16)>> = l
        .txt(s, k)?
        .split(',')
        .map(|p| {
            let (x, y) = p.split_once('-')?;
            Some((x.trim().parse().ok()?, y.trim().parse().ok()?))
        })
        .collect();
    v.filter(|v| !v.is_empty()).ok_or_else(malo)
}

fn leer_arenas(l: &Lector) -> Result<TablaArenas, String> {
    let n = |k: &str| l.num::<i32>("ARENAS", k);
    // Las salas de un mapa son todas iguales: el centro de cada una y a qué distancia, a cada lado,
    // aparecen los rivales.
    let lados: i16 = l.num("ARENAS", "Distancia")?;
    let salas = |modo: &str, alto: &[i16]| -> Result<Vec<Lugar>, String> {
        let mapa: i16 = l.num("ARENAS", &format!("Mapa{modo}"))?;
        let nombre = l.txt("ARENAS", &format!("Nombre{modo}"))?;
        let centros = puntos(l, "ARENAS", &format!("Centros{modo}"))?;
        let lugar = |(i, (x, y)): (usize, (i16, i16))| Lugar {
            mapa,
            nombre: format!("{nombre} {}", i + 1),
            puntos: [-lados, lados].map(|d| alto.iter().map(|a| (x + d, y + a)).collect()),
        };
        Ok(centros.into_iter().enumerate().map(lugar).collect())
    };
    Ok(TablaArenas {
        elo_inicial: n("EloInicial")?,
        k: n("K")?,
        k_nuevo: n("KNuevo")?,
        partidas_nuevo: n("PartidasNuevo")?,
        rango: n("Rango")?,
        rango_paso: n("RangoPaso")?,
        rango_cada_seg: n("RangoCadaSeg")?.max(1),
        rango_max: n("RangoMax")?,
        cualquiera_seg: n("CualquieraSeg")?,
        poder_cerca: n("PoderCerca")?,
        poder_seg: n("PoderSeg")?,
        mismo_rival_dia: n("MismoRivalDia")?,
        rondas_para_ganar: n("RondasParaGanar")?.max(1),
        max_rondas: n("MaxRondas")?.max(1),
        ronda_seg: n("RondaSeg")?,
        minimo_seg: n("MinimoSeg")?,
        ganar: n("Ganar")?,
        perder: n("Perder")?,
        minimo_ranking: n("MinimoRanking")?,
        salas: [salas("1", &[0])?, salas("2", &[-2, 2])?],
    })
}

/// `sec`: `EQUIPOS`, `BANDERA` o `COLINA`.
fn leer_equipos(l: &Lector, sec: &'static str) -> Result<TablaEquipos, String> {
    let n = |k: &str| l.num::<i32>(sec, k);
    let (minimo, maximo) = (n("Minimo")?, n("Maximo")?);
    if minimo < 2 || maximo < minimo || minimo % 2 != 0 || maximo % 2 != 0 {
        return Err(format!("[{sec}] Minimo y Maximo: pares, de 2 en adelante y en orden"));
    }
    let lugares = (1..=l.num::<usize>(sec, "NumMapas")?)
        .map(|i| {
            let lugar = Lugar {
                mapa: l.num(sec, &format!("Mapa{i}"))?,
                nombre: l.txt(sec, &format!("Nombre{i}"))?.to_string(),
                puntos: [puntos(l, sec, &format!("Azul{i}"))?, puntos(l, sec, &format!("Rojo{i}"))?],
            };
            if lugar.puntos.iter().any(|p| (p.len() as i32) < maximo / 2) {
                return Err(format!("[{sec}] el mapa {i} necesita {} puntos por equipo", maximo / 2));
            }
            Ok(lugar)
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok(TablaEquipos {
        minimo,
        maximo,
        espera_seg: n("EsperaSeg")?,
        meta: n("Meta")?,
        duracion_seg: n("DuracionSeg")?,
        fantasma_seg: n("FantasmaSeg")?,
        ganar: n("Ganar")?,
        empatar: n("Empatar")?,
        perder: n("Perder")?,
        presencia_pct: n("PresenciaPct")?,
        minimo_seg: n("MinimoSeg")?,
        lugares,
    })
}

fn leer_estandartes(l: &Lector, lugares: usize) -> Result<TablaBandera, String> {
    let n = |k: &str| l.num::<i32>("BANDERA", k);
    let uno = |k: String| -> Result<(i16, i16), String> {
        puntos(l, "BANDERA", &k)?.first().copied().ok_or_else(|| format!("[BANDERA] {k}: se espera x-y"))
    };
    Ok(TablaBandera {
        bases: (1..=lugares)
            .map(|i| Ok([uno(format!("BaseAzul{i}"))?, uno(format!("BaseRoja{i}"))?]))
            .collect::<Result<_, String>>()?,
        objs: [l.num("BANDERA", "ObjAzul")?, l.num("BANDERA", "ObjRojo")?],
        vacio: l.num("BANDERA", "ObjVacio")?,
        capturar: n("Capturar")?,
        devolver: n("Devolver")?,
        vuelve_seg: n("VuelveSeg")?,
    })
}

fn leer_colina(l: &Lector, lugares: usize) -> Result<TablaColina, String> {
    let zona = |i: usize| -> Result<[(i16, i16); 2], String> {
        let v = puntos(l, "COLINA", &format!("Zona{i}"))?;
        match v[..] {
            [a, b] if a.0 <= b.0 && a.1 <= b.1 => Ok([a, b]),
            _ => Err(format!("[COLINA] Zona{i}: se esperan dos esquinas, x-y,x-y, y la primera es la de arriba a la izquierda")),
        }
    };
    Ok(TablaColina {
        zonas: (1..=lugares).map(zona).collect::<Result<_, String>>()?,
        punto_seg: l.num::<i32>("COLINA", "PuntoSeg")?.max(1),
        moneda_seg: l.num::<i32>("COLINA", "MonedaSeg")?.max(1),
    })
}

/// "19,22", que puede estar vacía.
fn lista_o_nada(l: &Lector, s: &str, k: &str) -> Result<Vec<i32>, String> {
    let t = l.txt(s, k)?;
    let v = t.split(',').map(str::trim).filter(|x| !x.is_empty()).map(|x| x.parse().ok()).collect::<Option<Vec<i32>>>();
    v.ok_or_else(|| format!("[{s}] {k}={t}: se esperan números separados por comas"))
}

/// A qué horas del día es algo.
fn leer_horas(l: &Lector, s: &str) -> Result<Vec<i32>, String> {
    let mut horas = lista_o_nada(l, s, "Horas")?;
    horas.sort_unstable();
    if horas.iter().any(|h| !(0..24).contains(h)) {
        return Err(format!("[{s}] Horas: de 0 a 23"));
    }
    Ok(horas)
}

fn leer_torneo(l: &Lector) -> Result<TablaTorneo, String> {
    let n = |k: &str| l.num::<i32>("TORNEO", k);
    let (minimo, cupos) = (n("Minimo")?, n("Cupos")?);
    if minimo < 2 || cupos < minimo || cupos > MAX_CUPOS_TORNEO {
        return Err(format!("[TORNEO] Minimo y Cupos: de 2 a {MAX_CUPOS_TORNEO} y en orden"));
    }
    Ok(TablaTorneo {
        horas: leer_horas(l, "TORNEO")?,
        anotarse_min: n("AnotarseMin")?.max(1),
        avisos: lista_o_nada(l, "TORNEO", "Avisos")?,
        minimo,
        cupos,
        inscripcion: n("Inscripcion")?.max(0),
        casa_pct: n("CasaPct")?.clamp(0, 100),
        entre_rondas_seg: n("EntreRondasSeg")?.max(0),
        espera_seg: n("EsperaSeg")?.max(0),
        gm_min: n("GmMin")?.max(0),
    })
}

fn leer_bandos(l: &Lector) -> Result<TablaBandos, String> {
    let n = |k: &str| l.num::<i32>("BANDOS", k).map(|n| n.max(0));
    let t = TablaBandos {
        muerte: n("Muerte")?,
        arenas: n("Arenas")?,
        equipos: n("Equipos")?,
        evento: n("Evento")?,
        torneo: n("Torneo")?,
        tope_diario: n("TopeDiario")?,
        minimo: n("Minimo")?.max(1),
        premio: n("Premio")?,
        empate: n("Empate")?,
        minimo_temporada: n("MinimoTemporada")?.max(1),
        cambio: n("Cambio")?,
        ventaja: n("Ventaja")?.max(1),
        dia: n("Dia")?,
        hora: n("Hora")?,
        jugadores: n("Jugadores")?,
        batalla: n("Batalla")?,
    };
    if !(1..=7).contains(&t.dia) || t.hora > 23 || t.jugadores < 2 || t.jugadores % 2 != 0 {
        return Err("[BANDOS] Dia: de 1 a 7; Hora: de 0 a 23; Jugadores: de a dos".into());
    }
    Ok(t)
}

fn leer_clanes(l: &Lector) -> Result<TablaClanes, String> {
    let n = |k: &str| l.num::<i32>("CLANES", k).map(|n| n.max(0));
    let t = TablaClanes {
        precio: n("Precio")?,
        miembros: n("Miembros")? as usize,
        oficiales: n("Oficiales")? as usize,
        minimo_temporada: n("MinimoTemporada")?.max(1),
        lado_minimo: n("LadoMinimo")? as usize,
        lado_maximo: n("LadoMaximo")? as usize,
        muertes_por_jugador: n("MuertesPorJugador")?.max(1),
        espera_min: n("EsperaMin")?.max(1),
        veces_por_dia: n("VecesPorDia")?,
        k: n("K")?,
        lider_ausente_dias: n("LiderAusenteDias")?.max(1),
    };
    if !(2..=100).contains(&t.miembros) {
        return Err("[CLANES] Miembros: de 2 a 100".into());
    }
    if t.lado_minimo < 1 || t.lado_maximo < t.lado_minimo || t.lado_maximo > t.miembros {
        return Err("[CLANES] LadoMinimo y LadoMaximo: desde 1, en orden y sin pasar de Miembros".into());
    }
    Ok(t)
}

fn leer_eventos(l: &Lector) -> Result<TablaEventos, String> {
    let n = |k: &str| l.num::<i32>("EVENTOS", k);
    let horas = leer_horas(l, "EVENTOS")?;
    let t = l.txt("EVENTOS", "Rotacion")?;
    let modo = |x: &str| Modo::TODOS.into_iter().find(|m| m.de_equipos() && m.clave() == x.trim().to_uppercase());
    let rotacion = t.split(',').map(modo).collect::<Option<Vec<Modo>>>();
    Ok(TablaEventos {
        horas,
        rotacion: rotacion.ok_or_else(|| format!("[EVENTOS] Rotacion={t}: van BANDERA, COLINA o EQUIPOS"))?,
        anotarse_min: n("AnotarseMin")?.max(1),
        avisos: lista_o_nada(l, "EVENTOS", "Avisos")?,
        espera_min: n("EsperaMin")?.max(0),
        gm_min: n("GmMin")?.max(0),
    })
}

/// "120-200-255".
fn rgb(t: &str) -> Option<[u8; 3]> {
    let v: Vec<u8> = t.split('-').map(|p| p.trim().parse().ok()).collect::<Option<_>>()?;
    v.try_into().ok()
}

fn leer_adornos(l: &Lector) -> Result<TablaAdornos, String> {
    let mut titulos = Vec::new();
    for (k, v) in l.sec("TITULOS")? {
        let t = v.rsplit_once(',').and_then(|(t, p)| Some((t.trim().to_string(), p.trim().parse().ok()?)));
        // `<` y `|` separan: el nombre del título y la lista guardada.
        let t = t.filter(|t: &(String, i32)| !t.0.is_empty() && !t.0.contains(['<', '>', '|']) && t.1 > 0);
        titulos.push(t.ok_or_else(|| format!("[TITULOS] {k}={v}: se espera título,monedas"))?);
    }
    let mut colores = Vec::new();
    for (k, v) in l.sec("COLORES")?.iter().filter(|x| !["CAMPEON", "CAMBIONOMBRE"].contains(&x.0.as_str())) {
        let p: Vec<&str> = v.split(',').map(str::trim).collect();
        let c = match p[..] {
            [n, c, m] if !n.is_empty() && !n.contains('|') => rgb(c).zip(m.parse().ok()).map(|(rgb, precio)| ColorNombre {
                nombre: n.to_string(),
                rgb,
                precio,
            }),
            _ => None,
        };
        colores.push(c.ok_or_else(|| format!("[COLORES] {k}={v}: se espera color,rojo-verde-azul,monedas"))?);
    }
    let c = l.txt("COLORES", "Campeon")?;
    Ok(TablaAdornos {
        titulos,
        colores,
        campeon: rgb(c).ok_or_else(|| format!("[COLORES] Campeon={c}: se espera rojo-verde-azul"))?,
        cambio_nombre: l.num("COLORES", "CambioNombre")?,
    })
}

/// `[BALANCE] Mago=100,100,100`: daño, defensa y curación. Las clases van como en `Balance.dat`.
fn leer_balance(l: &Lector) -> Result<Vec<(u8, [i32; 3])>, String> {
    let mut b = Vec::new();
    for (k, v) in l.sec("BALANCE")? {
        let clase = LISTA_CLASES.iter().position(|c| c.eq_ignore_ascii_case(k)).map(|i| i as u8 + 1);
        let n: Option<Vec<i32>> = v.split(',').map(|x| x.trim().parse().ok().filter(|n| (50..=200).contains(n))).collect();
        match (clase, n.as_deref()) {
            (Some(_), Some([100, 100, 100])) => {}
            (Some(c), Some(&[dano, defensa, cura])) => b.push((c, [dano, defensa, cura])),
            _ => return Err(format!("[BALANCE] {k}={v}: se espera Clase=daño,defensa,curación, entre 50 y 200")),
        }
    }
    Ok(b)
}

impl BattleDat {
    /// Los % de la clase: daño, defensa y curación.
    pub fn balance_de(&self, clase: u8) -> [i32; 3] {
        self.balance.iter().find(|x| x.0 == clase).map_or([100; 3], |x| x.1)
    }

    /// Lee `Dat/Battle.dat` de los datos del servidor.
    pub fn load(paths: &DataPaths) -> Result<Self, String> {
        let p = paths.data("Dat/Battle.dat");
        let b = std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        Self::parse(&decode_text_file(&b)).map_err(|e| format!("{}: {e}", p.display()))
    }

    /// Interpreta el texto de `Battle.dat`. Un dato que falta o no es un número es un error: el
    /// battle no arranca con la configuración a medias.
    pub fn parse(texto: &str) -> Result<Self, String> {
        let secs = secciones(texto);
        let l = Lector(&secs);
        let base_npcs = (1..=l.num::<usize>("BASE", "NumNpcs")?)
            .map(|i| match l.xy("BASE", &format!("Npc{i}"))?.as_slice() {
                [n, x, y] => Ok((*n, *x, *y)),
                _ => Err(format!("[BASE] Npc{i}: se espera npc-x-y")),
            })
            .collect::<Result<Vec<_>, String>>()?;
        let arena = |clave: &str, modo: &'static str| -> Result<Arena, String> {
            let s = modo.to_uppercase();
            let puntos = (1..=l.num::<usize>(&s, "NumPuntos")?)
                .map(|i| match l.xy(&s, &format!("P{i}"))?.as_slice() {
                    [x, y] => Ok((*x, *y)),
                    _ => Err(format!("[{s}] P{i}: se espera x-y")),
                })
                .collect::<Result<Vec<_>, String>>()?;
            if puntos.is_empty() {
                return Err(format!("[{s}] no tiene puntos de aparición"));
            }
            Ok(Arena {
                mapa: l.num("MAPAS", clave)?,
                nombre: l.txt("MAPAS", &format!("{clave}Nombre"))?.to_string(),
                modo,
                puntos,
                poder_maximo: None,
            })
        };
        let coliseo = arena("Coliseo", "coliseo")?;
        let novatos = Arena { poder_maximo: Some(l.num("NOVATOS", "PoderMaximo")?), ..arena("Novatos", "novatos")? };
        let colas = TablaColas {
            cuenta_seg: l.num("COLAS", "CuentaSeg")?,
            fin_seg: l.num("COLAS", "FinSeg")?,
            pena_min: l.num("COLAS", "PenaMin")?,
            ausente_min: l.num("COLAS", "AusenteMin")?,
            primera_victoria: l.num("COLAS", "PrimeraVictoria")?,
        };
        let (salas, equipos) = (leer_arenas(&l)?, leer_equipos(&l, "EQUIPOS")?);
        let (bandera, colina) = (leer_equipos(&l, "BANDERA")?, leer_equipos(&l, "COLINA")?);
        let mut rachas = l
            .txt("MONEDAS", "Rachas")?
            .split(',')
            .map(|p| {
                let (a, b) = p.split_once(':')?;
                Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
            })
            .collect::<Option<Vec<(i32, i32)>>>()
            .ok_or("[MONEDAS] Rachas: se espera racha:monedas,...")?;
        rachas.sort_unstable();
        let m = |k: &str| l.num::<i32>("MONEDAS", k);
        let monedas = TablaMonedas {
            base: m("Base")?,
            asistencia: m("Asistencia")?,
            asistencia_dano_pct: m("AsistenciaDanioPct")?,
            asistencia_seg: m("AsistenciaSeg")?,
            ayuda_seg: m("AyudaSeg")?,
            primera_sangre: m("PrimeraSangre")?,
            rachas,
            cortar_racha_desde: m("CortarRachaDesde")?,
            cortar_racha_por_muerte: m("CortarRachaPorMuerte")?,
            cortar_racha_tope: m("CortarRachaTope")?,
            cabeza_desde: m("CabezaDesde")?,
            venganza: m("Venganza")?,
            venganza_min: m("VenganzaMin")?,
            equipo_mas_pct: m("EquipoMasPct")?,
            equipo_mas_tope: m("EquipoMasTope")?,
            equipo_menos_pct: m("EquipoMenosPct")?,
            equipo_menos_tope: m("EquipoMenosTope")?,
            recien_aparecido_seg: m("RecienAparecidoSeg")?,
            recien_aparecido_pct: m("RecienAparecidoPct")?,
        };
        let abuso = TablaAbuso {
            misma_victima_min: l.num("ABUSO", "MismaVictimaMin")?,
            misma_victima_pct: l.lista("ABUSO", "MismaVictimaPct")?,
            tope_diario: l.num("ABUSO", "TopeDiario")?,
            tope_diario_pct: l.num("ABUSO", "TopeDiarioPct")?,
            hora_reinicio: l.num("ABUSO", "HoraReinicio")?,
            pasiva_seg: l.num("ABUSO", "PasivaSeg")?,
            pasiva_sin_pelea: l.num::<i32>("ABUSO", "PasivaSinPelea")? != 0,
            intercambio_muertes: l.num("ABUSO", "IntercambioMuertes")?,
            intercambio_min: l.num("ABUSO", "IntercambioMin")?,
            intercambio_dano_pct: l.num("ABUSO", "IntercambioDanoPct")?,
            nuevo_min: l.num("ABUSO", "NuevoMin")?,
            nuevo_pct: l.num("ABUSO", "NuevoPct")?,
            ausente_seg: l.num("ABUSO", "AusenteSeg")?,
            denuncias_por_hora: l.num("ABUSO", "DenunciasPorHora")?,
        };
        let mut escalones = [0; 4];
        for (i, e) in escalones.iter_mut().enumerate() {
            *e = l.num("ESCALONES", &format!("Escalon{}", i + 1))?;
        }
        let mut pociones = Vec::new();
        let mut flecha = None;
        for (k, v) in l.sec("POCIONES")? {
            if k == "FLECHA" {
                match l.xy("POCIONES", k)?.as_slice() {
                    [o, t] => flecha = Some((*o, *t)),
                    _ => return Err("[POCIONES] Flecha: se espera objeto-tope".into()),
                }
            } else {
                let par = k.parse().ok().zip(v.parse().ok());
                pociones.push(par.ok_or_else(|| format!("[POCIONES] {k}={v}: se espera objeto=tope"))?);
            }
        }
        let mut precios = BTreeMap::new();
        for (k, v) in l.sec("PRECIOS")?.iter().filter(|x| x.0 != "RECOMPRA") {
            let par: Option<(i16, i32)> = k.parse().ok().zip(v.parse().ok());
            let (o, p) = par.filter(|p| p.1 > 0).ok_or_else(|| format!("[PRECIOS] {k}={v}: se espera objeto=monedas"))?;
            precios.insert(o, p);
        }
        let listas = |s: &str| -> Result<BTreeMap<String, Vec<i16>>, String> {
            l.sec(s)?
                .iter()
                .map(|(k, v)| Ok((k.clone(), numeros(v).ok_or_else(|| format!("[{s}] {k}: lista inválida"))?)))
                .collect()
        };
        let mut tipos_npc = BTreeMap::new();
        let mut npcs_texto = String::new();
        for (s, claves) in &secs {
            let Some(n) = s.strip_prefix("NPC").and_then(|n| n.parse::<i16>().ok()) else { continue };
            npcs_texto.push_str(&format!("[{s}]\n"));
            for (k, v) in claves {
                if k == "TIPOBATTLE" {
                    let t = match v.as_str() {
                        "1" => TipoNpcBattle::Intendente,
                        "2" => TipoNpcBattle::Boticario,
                        "3" => TipoNpcBattle::Guia,
                        "4" => TipoNpcBattle::Cronista,
                        "5" => TipoNpcBattle::GuiaNovatos,
                        "6" => TipoNpcBattle::MaestroArenas,
                        "7" => TipoNpcBattle::Heraldo,
                        _ => return Err(format!("[{s}] TipoBattle={v} no existe")),
                    };
                    tipos_npc.insert(n, t);
                } else {
                    npcs_texto.push_str(&format!("{k}={v}\n"));
                }
            }
        }
        let d = Self {
            bienvenida: l
                .sec("BIENVENIDA")?
                .iter()
                .map(|(_, v)| MotdLine { texto: v.clone(), formato: String::new() })
                .collect(),
            ayuda: l.sec("AYUDA")?.iter().map(|(_, v)| v.clone()).collect(),
            base_mapa: l.num("MAPAS", "Base")?,
            base_nombre: l.txt("MAPAS", "BaseNombre")?.to_string(),
            base_x: l.num("BASE", "X")?,
            base_y: l.num("BASE", "Y")?,
            base_npcs,
            coliseo,
            novatos,
            colas,
            salas,
            equipos,
            estandartes: leer_estandartes(&l, bandera.lugares.len())?,
            zona: leer_colina(&l, colina.lugares.len())?,
            bandera,
            colina,
            eventos: leer_eventos(&l)?,
            torneo: leer_torneo(&l)?,
            aura_semana: l.num::<i32>("AURAS", "MinimoSemana")?.max(1),
            bandos: leer_bandos(&l)?,
            clanes: leer_clanes(&l)?,
            proteccion_seg: l.num("COLISEO", "ProteccionSeg")?,
            fantasma_seg: l.num("COLISEO", "FantasmaSeg")?,
            monedas,
            abuso,
            temporada_semanas: l.num::<i32>("TEMPORADA", "Semanas")?.max(1),
            temporada_minimo: l.num("TEMPORADA", "MinimoMuertes")?,
            adornos: leer_adornos(&l)?,
            balance: leer_balance(&l)?,
            filas_ranking: l.num("RANKING", "Filas")?,
            minimo_kd: l.num("RANKING", "MinimoKD")?,
            escalones,
            ritmo: {
                let ms = |k| match l.num("RITMO", k)? {
                    n if (500..=3000).contains(&n) => Ok(n),
                    n => Err(format!("[RITMO] {k}={n}: se esperan entre 500 y 3000 milisegundos")),
                };
                [ms("Golpe")?, ms("Hechizo")?, ms("Flechas")?]
            },
            pociones,
            flecha,
            recompra_pct: l.num("PRECIOS", "Recompra")?,
            precios,
            kit: listas("KIT")?,
            hechizos: listas("HECHIZOS")?,
            tipos_npc,
            npcs_texto,
        };
        for (_, clave) in CLASES {
            if !d.kit.get(clave).is_some_and(|k| !k.is_empty()) {
                return Err(format!("[KIT] falta {clave}"));
            }
        }
        Ok(d)
    }

    /// Equipo inicial de la clase (los enanos y gnomos usan la lista `_BAJOS` si existe).
    pub fn kit(&self, clase: i32, raza: i32) -> &[i16] {
        let Some(k) = clave_clase(clase) else { return &[] };
        let bajo = raza == race::ENANO as i32 || raza == race::GNOMO as i32;
        bajo.then(|| self.kit.get(&format!("{k}_BAJOS")))
            .flatten()
            .or_else(|| self.kit.get(k))
            .map_or(&[], Vec::as_slice)
    }

    /// Hechizos con los que nace la clase; las que no usan maná, sus habilidades (D-627).
    pub fn hechizos(&self, clase: i32) -> &[i16] {
        clave_clase(clase).and_then(|k| self.hechizos.get(k)).map_or(&[], Vec::as_slice)
    }

    /// Qué hace el NPC número `numero` (`None`: un NPC común, como el banquero).
    pub fn tipo_npc(&self, numero: i16) -> Option<TipoNpcBattle> {
        self.tipos_npc.get(&numero).copied()
    }

    /// Los mapas de pelea que están siempre abiertos.
    pub fn arenas(&self) -> [&Arena; 2] {
        [&self.coliseo, &self.novatos]
    }

    /// La arena que es el mapa `mapa`.
    pub fn arena(&self, mapa: i16) -> Option<&Arena> {
        self.arenas().into_iter().find(|a| a.mapa == mapa)
    }

    /// Dónde se puede jugar cada modo con cola.
    pub fn lugares(&self, m: Modo) -> &[Lugar] {
        match m {
            Modo::Uno => &self.salas.salas[0],
            Modo::Dos => &self.salas.salas[1],
            Modo::Equipos | Modo::Bandera | Modo::Colina => &self.tabla(m).lugares,
        }
    }

    /// Jugadores, duración y premios de un modo de equipos (los de las arenas están en `salas`).
    pub fn tabla(&self, m: Modo) -> &TablaEquipos {
        match m {
            Modo::Bandera => &self.bandera,
            Modo::Colina => &self.colina,
            _ => &self.equipos,
        }
    }

    /// El modo que se juega en el mapa, si es de uno con cola. Los de equipos pueden compartirlo: el
    /// primero.
    pub fn modo_del_mapa(&self, mapa: i16) -> Option<Modo> {
        Modo::TODOS.into_iter().find(|m| self.lugares(*m).iter().any(|l| l.mapa == mapa))
    }

    /// Precio de una pieza en monedas.
    pub fn precio(&self, obj: i16) -> Option<i32> {
        self.precios.get(&obj).copied()
    }

    /// Lo que paga el intendente por una pieza (`None`: no la compra).
    pub fn recompra(&self, obj: i16) -> Option<i32> {
        self.precio(obj).map(|p| (p as i64 * self.recompra_pct as i64 / 100) as i32)
    }

    /// Suma los NPCs de `Battle.dat` a los de `NPCs.dat`.
    pub fn npcs(&self, paths: &DataPaths) -> std::io::Result<IniReader> {
        let b = std::fs::read(paths.data("Dat/NPCs.dat"))?;
        Ok(IniReader::parse(&format!("{}\n{}", decode_text_file(&b), self.npcs_texto)))
    }

    /// El valor de cada objeto es su precio en monedas (0: el intendente no lo compra).
    pub fn poner_precios(&self, objs: &mut ObjDb) {
        for (i, o) in objs.objs.iter_mut().enumerate() {
            o.valor = self.precio(i as i16 + 1).unwrap_or(0);
        }
    }

    /// Deja los datos del juego listos para el battle, antes de crear el mundo: ninguna criatura
    /// ni salida en los mapas, los precios en monedas y los NPCs de la base disponibles. Los
    /// archivos no se tocan: sólo cambia lo cargado por este proceso.
    pub fn preparar(&self, paths: &DataPaths, data: &mut GameData) -> Result<(), String> {
        let num = data.maps.len();
        // (mapa, nombre, se pelea, se puede resucitar)
        let mut mapas: Vec<(i16, String, bool, bool)> = vec![(self.base_mapa, self.base_nombre.clone(), false, false)];
        mapas.extend(self.arenas().map(|a| (a.mapa, a.nombre.clone(), true, false)));
        for m in [Modo::Uno, Modo::Dos] {
            let mut del_modo: Vec<&Lugar> = self.lugares(m).iter().collect();
            del_modo.dedup_by_key(|l| l.mapa);
            mapas.extend(del_modo.into_iter().map(|l| (l.mapa, m.nombre().to_string(), true, false)));
        }
        // Los de equipos pueden compartir mapa: nunca se juegan dos a la vez en el mismo.
        // D10: resucitar en el lugar, sólo acá.
        let mut de_equipos: Vec<&Lugar> = Modo::DE_EQUIPOS.into_iter().flat_map(|m| self.lugares(m)).collect();
        de_equipos.sort_by_key(|l| l.mapa);
        de_equipos.dedup_by_key(|l| l.mapa);
        mapas.extend(de_equipos.into_iter().map(|l| (l.mapa, l.nombre.clone(), true, true)));
        let mut distintos: Vec<i16> = mapas.iter().map(|m| m.0).collect();
        distintos.sort_unstable();
        distintos.dedup();
        if distintos.len() != mapas.len() {
            return Err("un mapa de Battle.dat está en dos modos: cada uno va en el suyo".into());
        }
        for m in distintos {
            if m < 1 || m as usize > num || !data.maps[m as usize - 1].exists {
                return Err(format!("el mapa {m} de Battle.dat no existe"));
            }
        }
        data.npcs_dat = Some(self.npcs(paths).map_err(|e| format!("NPCs.dat: {e}"))?);
        self.poner_precios(&mut data.objs);
        // Si un GM cambió el mensaje en el battle quedó en su carpeta de guardado: vale ese.
        if !paths.save("Dat/Motd.ini").is_file() {
            data.motd = self.bienvenida.clone();
        }
        for m in data.maps.iter_mut() {
            m.npc_spawns.clear();
        }
        for (mapa, nombre, pelea, resucitar) in mapas {
            let m = &mut data.maps[mapa as usize - 1];
            m.info.name = nombre;
            m.info.pk = pelea;
            m.info.seguro = 0;
            m.info.magia_sin_efecto = 0;
            m.info.invi_sin_efecto = 0;
            // D10: en el Coliseo y las arenas no se resucita en el lugar; en la base no hay muertos.
            m.info.resu_sin_efecto = i32::from(!resucitar) as _;
            m.info.restringir = "No".into();
            m.info.terreno = "BOSQUE".into();
            m.info.zona = "CAMPO".into();
            m.info.backup = 0;
            for y in 1..=100 {
                for x in 1..=100 {
                    let t = m.tiles.at_mut(x, y);
                    t.tile_exit = Default::default();
                    // Ni zonas seguras ni arenas sueltas dentro del Coliseo.
                    if pelea && [trigger::ZONASEGURA as i32, trigger::ZONAPELEA as i32].contains(&t.trigger) {
                        t.trigger = 0;
                    }
                }
            }
        }
        let lugares = Modo::TODOS.into_iter().flat_map(|m| self.lugares(m)).flat_map(|l| l.puntos.iter().flatten());
        let objetivos = self.estandartes.bases.iter().chain(&self.zona.zonas).flatten();
        let puntos = self.arenas().into_iter().flat_map(|a| &a.puntos).chain(lugares).chain(objetivos);
        for (x, y) in puntos.chain([&(self.base_x, self.base_y)]) {
            if !(1..=100).contains(x) || !(1..=100).contains(y) {
                return Err(format!("punto de aparición {x}-{y} fuera del mapa"));
            }
        }
        // Cada bandera en su lugar, aunque el mapa traiga otro estandarte.
        for (l, bases) in self.bandera.lugares.iter().zip(&self.estandartes.bases) {
            for ((x, y), obj_index) in bases.iter().zip(self.estandartes.objs) {
                data.maps[l.mapa as usize - 1].tiles.at_mut(*x, *y).obj_info = ObjSlot { obj_index, amount: 1 };
            }
        }
        // Los NPCs de la base salen como los de cualquier mapa (`World::spawn_map_npcs`).
        data.maps[self.base_mapa as usize - 1].npc_spawns =
            self.base_npcs.iter().map(|&(npc_number, x, y)| NpcSpawn { x, y, npc_number }).collect();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texto() -> String {
        decode_text_file(include_bytes!("../../../../datos-editados/Dat/Battle.dat"))
    }

    #[test]
    fn battle_dat_del_repo() {
        let d = BattleDat::parse(&texto()).unwrap();
        assert_eq!((d.base_mapa, d.coliseo.mapa, d.novatos.mapa), (851, 118, 290));
        assert_eq!((d.coliseo.puntos.len(), d.novatos.puntos.len()), (16, 12));
        assert_eq!((d.coliseo.poder_maximo, d.novatos.poder_maximo), (None, Some(150)));
        assert_eq!(d.arena(290).map(|a| a.modo), Some("novatos"));
        assert_eq!(d.arena(1), None);
        assert_eq!(d.monedas.rachas, vec![(3, 5), (5, 10), (10, 20), (15, 30), (20, 50)]);
        assert_eq!(d.abuso.misma_victima_pct, vec![100, 50, 25, 0]);
        assert_eq!((d.temporada_semanas, d.temporada_minimo), (8, 50));
        assert_eq!(d.adornos.titulos[0], ("Verdugo".to_string(), 500));
        assert_eq!((d.adornos.colores.len(), d.adornos.campeon, d.adornos.cambio_nombre), (5, [255, 205, 60], 3000));
        assert_eq!(d.escalones, [30, 37, 43, 50]);
        assert_eq!(d.flecha, Some((1082, 1000)));
        assert!(d.pociones.contains(&(38, 1000)));
        assert_eq!(d.recompra_pct, 25);
        assert_eq!(d.base_npcs.len(), 12);
        assert_eq!((d.filas_ranking, d.minimo_kd), (20, 50));
        assert_eq!(d.ritmo, [1100, 1050, 1050]);
        use TipoNpcBattle as T;
        for t in [T::Intendente, T::Boticario, T::Guia, T::GuiaNovatos, T::Cronista, T::MaestroArenas, T::Heraldo] {
            assert!(d.base_npcs.iter().any(|n| d.tipo_npc(n.0) == Some(t)), "{t:?}");
        }
        let mapas = |m| d.lugares(m).iter().map(|l| l.mapa).collect::<Vec<_>>();
        assert_eq!((mapas(Modo::Uno), mapas(Modo::Dos), mapas(Modo::Equipos)), (vec![842; 9], vec![843; 9], vec![848]));
        assert_eq!((mapas(Modo::Bandera), mapas(Modo::Colina)), (vec![848], vec![245]));
        assert_eq!((d.bandera.meta, d.bandera.minimo, d.colina.meta, d.colina.maximo), (3, 10, 120, 20));
        assert_eq!((&d.estandartes.bases, d.estandartes.objs, d.estandartes.vacio), (&vec![[(12, 14), (89, 78)]], [1491, 1492], 1494));
        assert_eq!((&d.zona.zonas, d.zona.punto_seg), (&vec![[(45, 44), (53, 51)]], 5));
        assert_eq!((&d.eventos.horas, &d.eventos.rotacion), (&vec![19, 22], &vec![Modo::Bandera, Modo::Colina]));
        assert_eq!(d.aura_semana, 20);
        let t = &d.bandos;
        assert_eq!([t.muerte, t.arenas, t.equipos, t.evento, t.torneo, t.batalla], [1, 3, 5, 8, 15, 100]);
        assert_eq!([t.tope_diario, t.minimo, t.premio, t.empate, t.minimo_temporada, t.cambio, t.ventaja], [60, 20, 200, 100, 60, 1000, 3]);
        assert!(t.jugadores <= d.equipos.maximo && !d.eventos.horas.contains(&t.hora) && !d.torneo.horas.contains(&t.hora));
        let t = &d.torneo;
        assert_eq!((&t.horas, t.minimo, t.cupos, t.inscripcion, t.casa_pct), (&vec![20], 4, 16, 100, 10));
        assert_eq!((d.modo_del_mapa(843), d.modo_del_mapa(118)), (Some(Modo::Dos), None));
        let l = &d.lugares(Modo::Uno)[1];
        assert_eq!((l.nombre.as_str(), &l.puntos), ("Arena 2", &[vec![(44, 21)], vec![(56, 21)]]));
        assert_eq!(d.lugares(Modo::Dos)[0].puntos, [vec![(15, 19), (15, 23)], vec![(27, 19), (27, 23)]]);
        assert_eq!((d.salas.rondas_para_ganar, d.equipos.meta, d.colas.pena_min), (2, 50, 15));
        let dat = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../datos-editados/Dat/Hechizos.dat");
        let hz = crate::spells::load_spells_from(&vb6compat::ini::IniReader::load(&dat).unwrap());
        for (c, k) in CLASES {
            assert!(!d.kit(c as i32, race::HUMANO as i32).is_empty(), "{k}");
            assert_ne!(d.kit(c as i32, race::ENANO as i32), d.kit(c as i32, race::ORCO as i32), "{k}");
            // D-627: sin maná, sólo la de soltarse y las tres propias; el Paladín y el Asesino, las tres además de los hechizos.
            let (sin_mana, propias) = match k {
                "LADRON" | "GUERRERO" | "GLADIADOR" | "CAZADOR" | "MERCENARIO" => (true, 4),
                "PALADIN" | "ASESINO" => (false, 3),
                _ => (false, 0),
            };
            let h = d.hechizos(c as i32);
            let habilidades = h.iter().filter(|&&x| hz.get(x as i32).unwrap().es_habilidad()).count();
            assert_eq!((habilidades, habilidades == h.len()), (propias, sin_mana), "{k}");
            // El libro tiene 35 lugares: para que entren, al Paladín se le va un ataque y no el Resucitar.
            assert!(h.len() <= 35 && (k != "PALADIN" || h.contains(&11)), "{k}: {h:?}");
        }
        // Las trabajadoras no entran.
        assert_eq!(clave_clase(class::HERRERO as i32), None);
        assert!(d.kit(class::HERRERO as i32, 1).is_empty());
        let (o, p) = d.precios.iter().next().unwrap();
        assert_eq!(d.recompra(*o), Some(p / 4));
        assert_eq!(d.recompra(38), None);
    }

    #[test]
    fn errores_claros() {
        assert!(BattleDat::parse("").unwrap_err().contains("falta ["));
        let t = texto();
        for (bien, mal, error) in [
            ("Golpe=1100", "Golpe=100", "[RITMO] Golpe=100: se esperan entre 500 y 3000 milisegundos"),
            ("TopeDiario=1500", "TopeDiario=mucho", "[ABUSO] TopeDiario=mucho: no es un número"),
            ("Centros1=21-21,", "Centros1=21,", "[ARENAS] Centros1: se espera x-y,x-y,..."),
            ("Minimo=8\n", "Minimo=7\n", "[EQUIPOS] Minimo y Maximo: pares, de 2 en adelante y en orden"),
            ("Azul1=11-12,", "Azul1=", "[EQUIPOS] el mapa 1 necesita 8 puntos por equipo"),
            ("Minimo=10\n", "Minimo=9\n", "[BANDERA] Minimo y Maximo: pares, de 2 en adelante y en orden"),
            ("Horas=19,22", "Horas=19,24", "[EVENTOS] Horas: de 0 a 23"),
            ("Horas=20\n", "Horas=x\n", "[TORNEO] Horas=x: se esperan números separados por comas"),
            ("Cupos=16", "Cupos=64", "[TORNEO] Minimo y Cupos: de 2 a 32 y en orden"),
            ("COLINA\n' Cu", "ARENA\n' Cu", "[EVENTOS] Rotacion=BANDERA,ARENA: van BANDERA, COLINA o EQUIPOS"),
            (
                "Zona1=45-44,53-51",
                "Zona1=53-51,45-44",
                "[COLINA] Zona1: se esperan dos esquinas, x-y,x-y, y la primera es la de arriba a la izquierda",
            ),
            ("Bardo=100,", "Bardo=5,", "[BALANCE] BARDO=5,100,100: se espera Clase=daño,defensa,curación, entre 50 y 200"),
            ("Bardo=100,", "Bard=100,", "[BALANCE] BARD=100,100,100: se espera Clase=daño,defensa,curación, entre 50 y 200"),
        ] {
            let roto = t.replacen(bien, mal, 1);
            assert_ne!(roto, t);
            assert_eq!(BattleDat::parse(&roto).unwrap_err(), error);
        }
    }

    #[test]
    fn balance_en_cien() {
        let t = texto();
        assert!(BattleDat::parse(&t).unwrap().balance.is_empty());
        let d = BattleDat::parse(&t.replacen("Mago=100,100,100", "Mago=95,100,105", 1)).unwrap();
        assert_eq!((d.balance_de(class::MAGO), d.balance_de(class::BARDO)), ([95, 100, 105], [100; 3]));
    }
}

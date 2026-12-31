//! `Dat/Quests.dat`: misiones (D-190). No existe en el VB6 de CoverAO ni en V0.9; el formato
//! sigue la idea de `Quests.dat` de IAO Clon (`modQuestIAO.bas`: matar N criaturas, encontrar un
//! NPC, premio en oro/experiencia/objeto) con varios objetivos por misión y requisitos.
//!
//! ```text
//! [INIT]
//! NumQuests=2
//!
//! [QUEST1]
//! Nombre=La manada de lobos
//! Desc=Texto que cuenta el NPC.
//! NPC=151          ' número de NPC que la da (NPCs.dat)
//! Mapa=1           ' opcional: sólo la da en estos mapas (1 o 1-20); vacío = en todos
//! NivelMin=3       ' opcional (0/1 = sin mínimo)
//! NivelMax=20      ' opcional (0 = sin máximo)
//! Faccion=0        ' 0 cualquiera, 1 Imperio, 2 República, 3 Caos
//! Requiere=0       ' número de otra misión que hay que haber terminado antes
//! Repetible=0      ' 1 = se puede volver a hacer después de cobrarla
//! Matar1=501-10    ' NPC-cantidad (hasta Matar5)
//! Traer1=414-5     ' objeto-cantidad (hasta Traer5; se los queda el NPC al cobrar)
//! Hablar=0         ' número de NPC con el que hay que hablar (doble clic)
//! Entregar=0       ' NPC al que se le cobra (0 = el mismo que la da)
//! Oro=800
//! Exp=1500
//! Obj1=38-10       ' objeto-cantidad de premio (hasta Obj3)
//! Fin=Texto que dice el NPC al pagar.
//! ```

use crate::paths::DataPaths;
use vb6compat::ini::ProfileFile;

/// Archivo de las misiones.
pub const ARCHIVO_QUESTS: &str = "Dat/Quests.dat";
/// Máximo de objetivos de cada clase y de objetos de premio.
pub const MAX_MATAR: usize = 5;
pub const MAX_TRAER: usize = 5;
pub const MAX_PREMIO_OBJS: usize = 3;

/// Facción que pide una misión.
pub mod faccion_quest {
    pub const CUALQUIERA: u8 = 0;
    /// Ciudadanos imperiales y Armada Real.
    pub const IMPERIO: u8 = 1;
    /// Republicanos y Milicia.
    pub const REPUBLICA: u8 = 2;
    /// Renegados y Legión Oscura.
    pub const CAOS: u8 = 3;
}

/// Una misión de `Quests.dat`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Quest {
    pub numero: i16,
    pub nombre: String,
    pub desc: String,
    /// NPC (número de `NPCs.dat`) que la da.
    pub npc: i16,
    /// Mapas donde ese NPC la da (vacío = en todos).
    pub mapas: Vec<i16>,
    pub nivel_min: u8,
    /// 0 = sin máximo.
    pub nivel_max: u8,
    pub faccion: u8,
    /// Misión que hay que haber cobrado antes (0 = ninguna).
    pub requiere: i16,
    pub repetible: bool,
    /// (NPC, cantidad).
    pub matar: Vec<(i16, i16)>,
    /// (objeto, cantidad).
    pub traer: Vec<(i16, i16)>,
    /// NPC con el que hay que hablar (0 = ninguno).
    pub hablar: i16,
    /// NPC donde se cobra (0 = [`npc`](Self::npc)).
    pub entregar: i16,
    pub oro: i32,
    pub exp: i32,
    /// (objeto, cantidad).
    pub premio_objs: Vec<(i16, i16)>,
    pub texto_fin: String,
}

impl Quest {
    /// NPC donde se cobra.
    pub fn npc_entrega(&self) -> i16 {
        if self.entregar > 0 {
            self.entregar
        } else {
            self.npc
        }
    }

    /// ¿Ese NPC la ofrece en ese mapa?
    pub fn la_da(&self, npc: i16, mapa: i16) -> bool {
        self.npc == npc && (self.mapas.is_empty() || self.mapas.contains(&mapa))
    }
}

/// Las misiones cargadas (índice = número de misión − 1) y los problemas encontrados.
#[derive(Debug, Clone, Default)]
pub struct QuestDb {
    pub quests: Vec<Quest>,
    /// Problemas de formato (se loguean al arrancar y los muestra el editor de datos).
    pub problemas: Vec<String>,
}

impl QuestDb {
    /// Agrega a `problemas` los NPCs y objetos que no existen (la misión se carga igual).
    pub fn revisar(&mut self, existe_npc: impl Fn(i16) -> bool, existe_obj: impl Fn(i16) -> bool) {
        for q in &self.quests {
            let sec = format!("QUEST{}", q.numero);
            let mut npcs: Vec<(&str, i16)> = vec![("NPC", q.npc), ("Hablar", q.hablar), ("Entregar", q.entregar)];
            npcs.extend(q.matar.iter().map(|&(n, _)| ("Matar", n)));
            for (k, n) in npcs {
                if n > 0 && !existe_npc(n) {
                    self.problemas.push(format!("[{sec}] {k}: no existe el NPC {n}"));
                }
            }
            for (k, &(o, _)) in q.traer.iter().map(|x| ("Traer", x)).chain(q.premio_objs.iter().map(|x| ("Obj", x))) {
                if o > 0 && !existe_obj(o) {
                    self.problemas.push(format!("[{sec}] {k}: no existe el objeto {o}"));
                }
            }
        }
    }

    pub fn get(&self, numero: i16) -> Option<&Quest> {
        if numero < 1 {
            return None;
        }
        self.quests.get(numero as usize - 1).filter(|q| q.numero == numero && !q.nombre.is_empty())
    }

    /// Las misiones definidas (con nombre).
    pub fn todas(&self) -> impl Iterator<Item = &Quest> {
        self.quests.iter().filter(|q| !q.nombre.is_empty())
    }
}

/// El número del principio (`"501 ' lobo"` → 501); vacío o inválido = `None`.
fn num(v: &str) -> Option<i64> {
    let t = v.trim();
    let (neg, t) = match t.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, t),
    };
    let d: String = t.chars().take_while(|c| c.is_ascii_digit()).collect();
    let n: i64 = d.parse().ok()?;
    Some(if neg { -n } else { n })
}

/// Texto sin el comentario final (`'`) y sin espacios.
fn sin_comentario(v: &str) -> &str {
    v.split('\'').next().unwrap_or("").trim()
}

/// `"501-10"` → (501, 10). Cantidad vacía = 1.
fn par(v: &str) -> Option<(i16, i16)> {
    let v = sin_comentario(v);
    if v.is_empty() {
        return None;
    }
    let (a, b) = match v.split_once('-') {
        Some((a, b)) => (a, b),
        None => (v, "1"),
    };
    let a = num(a)?;
    let b = if b.trim().is_empty() { 1 } else { num(b)? };
    if !(1..=i16::MAX as i64).contains(&a) || !(1..=i16::MAX as i64).contains(&b) {
        return None;
    }
    Some((a as i16, b as i16))
}

/// Lee `Quests.dat` (si no existe, no hay misiones).
pub fn load_quests(paths: &DataPaths) -> QuestDb {
    let p = paths.data(ARCHIVO_QUESTS);
    if !p.exists() {
        return QuestDb::default();
    }
    load_quests_from(&ProfileFile::load(&p))
}

/// Lee las misiones de un `Quests.dat` ya abierto.
pub fn load_quests_from(f: &ProfileFile) -> QuestDb {
    let mut db = QuestDb::default();
    let n = num(&f.get("INIT", "NumQuests")).unwrap_or(0).clamp(0, 1000) as i16;
    for i in 1..=n {
        let sec = format!("QUEST{i}");
        let mut q = Quest { numero: i, ..Default::default() };
        if !f.has_section(&sec) {
            db.problemas.push(format!("[{sec}]: no existe (NumQuests={n})"));
            db.quests.push(q);
            continue;
        }
        let g = |k: &str| f.get(&sec, k);
        let entero = |k: &str, min: i64, max: i64, db: &mut QuestDb| -> i64 {
            let v = g(k);
            let v = sin_comentario(&v);
            if v.is_empty() {
                return 0;
            }
            match num(v) {
                Some(x) if (min..=max).contains(&x) => x,
                _ => {
                    db.problemas.push(format!("[{sec}] {k}={v}: tiene que ser un número entre {min} y {max}"));
                    0
                }
            }
        };
        q.nombre = g("Nombre").trim().to_string();
        if q.nombre.is_empty() {
            db.problemas.push(format!("[{sec}]: falta Nombre (la misión no se usa)"));
        }
        q.desc = g("Desc").trim().to_string();
        q.npc = entero("NPC", 0, i16::MAX as i64, &mut db) as i16;
        if q.npc == 0 && !q.nombre.is_empty() {
            db.problemas.push(format!("[{sec}]: falta NPC (nadie la da)"));
        }
        let mapas = g("Mapa");
        for m in sin_comentario(&mapas).split(['-', ',', ' ']).filter(|x| !x.trim().is_empty()) {
            match num(m) {
                Some(x) if (1..=i16::MAX as i64).contains(&x) => q.mapas.push(x as i16),
                _ => db.problemas.push(format!("[{sec}] Mapa={mapas}: mapas separados con guiones (1-20)")),
            }
        }
        q.nivel_min = entero("NivelMin", 0, 255, &mut db) as u8;
        q.nivel_max = entero("NivelMax", 0, 255, &mut db) as u8;
        q.faccion = entero("Faccion", 0, 3, &mut db) as u8;
        q.requiere = entero("Requiere", 0, i16::MAX as i64, &mut db) as i16;
        q.repetible = entero("Repetible", 0, 1, &mut db) == 1;
        for (pref, max, dest) in [("Matar", MAX_MATAR, 0), ("Traer", MAX_TRAER, 1), ("Obj", MAX_PREMIO_OBJS, 2)] {
            for j in 1..=max {
                let k = format!("{pref}{j}");
                let v = g(&k);
                if sin_comentario(&v).is_empty() {
                    continue;
                }
                match par(&v) {
                    Some(p) => match dest {
                        0 => q.matar.push(p),
                        1 => q.traer.push(p),
                        _ => q.premio_objs.push(p),
                    },
                    None => db.problemas.push(format!("[{sec}] {k}={v}: tiene que ser número-cantidad (por ejemplo 501-10)")),
                }
            }
        }
        q.hablar = entero("Hablar", 0, i16::MAX as i64, &mut db) as i16;
        q.entregar = entero("Entregar", 0, i16::MAX as i64, &mut db) as i16;
        q.oro = entero("Oro", 0, 90_000_000, &mut db) as i32;
        q.exp = entero("Exp", 0, 90_000_000, &mut db) as i32;
        q.texto_fin = g("Fin").trim().to_string();
        if !q.nombre.is_empty() && q.matar.is_empty() && q.traer.is_empty() && q.hablar == 0 {
            db.problemas.push(format!("[{sec}]: no tiene objetivos (Matar, Traer ni Hablar)"));
        }
        if q.requiere == i {
            db.problemas.push(format!("[{sec}]: Requiere={i} se pide a sí misma"));
            q.requiere = 0;
        }
        db.quests.push(q);
    }
    db
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lee_el_formato() {
        let t = "[INIT]\nNumQuests=3\n\n[QUEST1]\nNombre=Lobos\nDesc=Matá lobos.\nNPC=151 ' gobernador\nMapa=1-20\nNivelMin=3\nMatar1=501-10\nMatar2=500\nTraer1=414-5\nOro=800\nExp=1500\nObj1=38-10\nFin=Gracias.\n\n[QUEST2]\nNombre=Carta\nNPC=150\nHablar=151\nEntregar=151\nRequiere=1\nFaccion=1\n\n[QUEST3]\nNombre=Rota\nNPC=x\nMatar1=abc\n";
        let db = load_quests_from(&ProfileFile::parse(t));
        let q = db.get(1).unwrap();
        assert_eq!(q.npc, 151);
        assert_eq!(q.mapas, vec![1, 20]);
        assert_eq!(q.matar, vec![(501, 10), (500, 1)]);
        assert_eq!(q.traer, vec![(414, 5)]);
        assert_eq!(q.premio_objs, vec![(38, 10)]);
        assert_eq!((q.oro, q.exp, q.nivel_min, q.nivel_max), (800, 1500, 3, 0));
        assert!(q.la_da(151, 20) && !q.la_da(151, 34) && !q.la_da(150, 1));
        let q2 = db.get(2).unwrap();
        assert_eq!((q2.hablar, q2.npc_entrega(), q2.requiere, q2.faccion), (151, 151, 1, 1));
        assert!(db.problemas.iter().any(|p| p.contains("[QUEST3] NPC=x")), "{:?}", db.problemas);
        assert!(db.problemas.iter().any(|p| p.contains("Matar1=abc")), "{:?}", db.problemas);
        assert!(db.get(4).is_none() && db.get(0).is_none());
    }
}

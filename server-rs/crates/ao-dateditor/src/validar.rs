//! Validación de valores: usa las mismas conversiones que el servidor (`Val` + `CByte`/`CInt`/
//! `CLng` de VB6), así un error acá es exactamente un valor que el juego no podría leer.

use crate::campos::{buscar, Campo, Tipo};
use serde::Serialize;
use std::collections::HashMap;
use vb6compat::strings::{read_field, val};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Problema {
    /// Clave afectada (vacía = el registro entero).
    pub clave: String,
    /// `"error"` (no se puede guardar) o `"aviso"` (se puede guardar, pero ojo).
    pub nivel: &'static str,
    pub msg: String,
}

fn error(clave: &str, msg: String) -> Problema {
    Problema {
        clave: clave.to_string(),
        nivel: "error",
        msg,
    }
}

fn aviso(clave: &str, msg: String) -> Problema {
    Problema {
        clave: clave.to_string(),
        nivel: "aviso",
        msg,
    }
}

/// Nombres de objetos, hechizos y NPCs para chequear referencias.
#[derive(Debug, Clone, Default)]
pub struct Contexto {
    pub objs: HashMap<i32, String>,
    pub hechizos: HashMap<i32, String>,
    pub npcs: HashMap<i32, String>,
    /// Gráficos del cliente (si se abrió `Cliente/`): para avisar de números que no existen.
    pub existentes: Option<std::sync::Arc<crate::graficos::Existentes>>,
}

fn es_numero_valido(v: &str) -> bool {
    let t = v.trim();
    if t.is_empty() {
        return true;
    }
    let t = t.strip_prefix(['+', '-']).unwrap_or(t);
    !t.is_empty()
        && t.chars().filter(|&c| c == '.').count() <= 1
        && t.chars().all(|c| c.is_ascii_digit() || c == '.')
}

fn entero(clave: &str, v: &str, tipo: Tipo) -> Result<f64, Problema> {
    if !es_numero_valido(v) {
        return Err(error(
            clave,
            format!("«{v}» no es un número (usá sólo dígitos, sin puntos de miles)"),
        ));
    }
    let x = val(v);
    let (min, max, nombre) = match tipo {
        Tipo::Byte | Tipo::SiNo => (0.0, 255.0, "entre 0 y 255"),
        Tipo::Largo => (
            -2_147_483_648.0,
            2_147_483_647.0,
            "entre -2147483648 y 2147483647",
        ),
        _ => (-32768.0, 32767.0, "entre -32768 y 32767"),
    };
    // CByte/CInt/CLng redondean (bancario) antes de chequear el rango.
    let r = x.round();
    if r < min || r > max {
        return Err(error(
            clave,
            format!(
                "{v} no entra: tiene que ser {nombre}. Con este valor el juego no carga el dato."
            ),
        ));
    }
    if x.fract() != 0.0 {
        return Err(aviso(
            clave,
            format!("{v} tiene decimales: el juego lo redondea"),
        ));
    }
    Ok(x)
}

fn referencia(
    clave: &str,
    n: f64,
    mapa: &HashMap<i32, String>,
    que: &str,
    out: &mut Vec<Problema>,
) {
    let n = n as i32;
    if n > 0 && !mapa.contains_key(&n) {
        out.push(aviso(clave, format!("no existe {que} número {n}")));
    }
}

/// Valida un valor según su campo.
pub fn validar_valor(campo: &Campo, clave: &str, v: &str, ctx: &Contexto) -> Vec<Problema> {
    let mut out = Vec::new();
    let num = |t: Tipo, out: &mut Vec<Problema>| -> Option<f64> {
        match entero(clave, v, t) {
            Ok(x) => Some(x),
            Err(p) => {
                let es_error = p.nivel == "error";
                out.push(p);
                if es_error {
                    None
                } else {
                    Some(val(v))
                }
            }
        }
    };
    match campo.tipo {
        Tipo::Texto => {
            if v.chars().count() > 1023 {
                out.push(aviso(clave, "el juego lee como máximo 1023 letras".into()));
            }
        }
        Tipo::Byte | Tipo::Entero | Tipo::Largo => {
            if let Some(x) = num(campo.tipo, &mut out) {
                if let (Some(min), Some(max)) = (campo.min, campo.max) {
                    if x < min || x > max {
                        out.push(error(clave, format!("tiene que estar entre {min} y {max}")));
                    }
                }
                if !campo.opciones.is_empty()
                    && !v.trim().is_empty()
                    && !campo.opciones.iter().any(|(o, _)| val(o) == x)
                {
                    out.push(aviso(
                        clave,
                        format!("{v} no es uno de los valores conocidos"),
                    ));
                }
            }
        }
        Tipo::SiNo => {
            if let Some(x) = num(Tipo::SiNo, &mut out) {
                if x != 0.0 && x != 1.0 {
                    out.push(aviso(clave, "normalmente es 0 (no) o 1 (sí)".into()));
                }
            }
        }
        Tipo::Decimal => {
            if v.contains(',') {
                out.push(error(
                    clave,
                    "usá punto para los decimales (0.5), no coma: el juego leería sólo hasta la coma"
                        .into(),
                ));
            } else if !es_numero_valido(v) {
                out.push(error(clave, format!("«{v}» no es un número")));
            } else {
                let x = val(v);
                if let (Some(min), Some(max)) = (campo.min, campo.max) {
                    if x < min || x > max {
                        out.push(error(clave, format!("tiene que estar entre {min} y {max}")));
                    }
                }
            }
        }
        Tipo::Obj => {
            if let Some(x) = num(Tipo::Entero, &mut out) {
                referencia(clave, x, &ctx.objs, "el objeto", &mut out);
            }
        }
        Tipo::Hechizo => {
            if let Some(x) = num(Tipo::Entero, &mut out) {
                referencia(clave, x, &ctx.hechizos, "el hechizo", &mut out);
            }
        }
        Tipo::Npc => {
            if let Some(x) = num(Tipo::Entero, &mut out) {
                referencia(clave, x, &ctx.npcs, "el NPC", &mut out);
            }
        }
        Tipo::ObjCant => {
            let a = read_field(1, v, b'-');
            let b = read_field(2, v, b'-');
            if !v.contains('-') {
                out.push(error(
                    clave,
                    "tiene que ser número_de_objeto-cantidad, p.ej. 31-100".into(),
                ));
            } else {
                match entero(clave, &a, Tipo::Entero) {
                    Ok(x) => referencia(clave, x, &ctx.objs, "el objeto", &mut out),
                    Err(p) => out.push(p),
                }
                if let Err(p) = entero(clave, &b, Tipo::Entero) {
                    out.push(p);
                }
            }
        }
        Tipo::Clase => {
            if !v.trim().is_empty() && ao_data::consts::clase_to_enum(v) == 0 {
                out.push(aviso(
                    clave,
                    format!(
                        "el juego no conoce la clase «{v}» y la ignora. Clases: {}",
                        ao_data::consts::LISTA_CLASES.join(", ")
                    ),
                ));
            }
        }
    }
    out
}

/// Tipo de registro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoReg {
    Npc,
    Obj,
    Hechizo,
}

impl TipoReg {
    pub fn tabla(self) -> &'static [Campo] {
        match self {
            TipoReg::Npc => crate::campos::NPC,
            TipoReg::Obj => crate::campos::OBJ,
            TipoReg::Hechizo => crate::campos::HECHIZO,
        }
    }
}

/// Valida un registro completo (claves en el orden del archivo).
pub fn validar_registro(tipo: TipoReg, ents: &[(String, String)], ctx: &Contexto) -> Vec<Problema> {
    let mut out = Vec::new();
    let mut vistos: HashMap<String, usize> = HashMap::new();
    for (k, v) in ents {
        *vistos.entry(vb6compat::strings::ucase(k)).or_default() += 1;
        if let Some(c) = buscar(tipo.tabla(), k) {
            out.extend(validar_valor(c, k, v, ctx));
        }
    }
    for (k, n) in &vistos {
        if *n > 1 {
            let orig = ents
                .iter()
                .find(|(x, _)| vb6compat::strings::ucase(x) == *k)
                .map(|(x, _)| x.as_str())
                .unwrap_or(k);
            out.push(aviso(
                orig,
                format!("la clave {orig} está {n} veces; el editor cambia todas juntas"),
            ));
        }
    }
    let get = |k: &str| {
        ents.iter()
            .find(|(x, _)| x.eq_ignore_ascii_case(k))
            .map(|(_, v)| val(v))
    };
    let tiene = |k: &str| ents.iter().any(|(x, _)| x.eq_ignore_ascii_case(k));
    let par = |min: &str, max: &str, que: &str, out: &mut Vec<Problema>| {
        if let (Some(a), Some(b)) = (get(min), get(max)) {
            if a > b {
                out.push(aviso(
                    min,
                    format!("{que}: el mínimo ({a}) es mayor que el máximo ({b})"),
                ));
            }
        }
    };
    match tipo {
        TipoReg::Npc => {
            par("MinHIT", "MaxHIT", "Daño", &mut out);
            if let (Some(a), Some(b)) = (get("MinHP"), get("MaxHP")) {
                if a > b {
                    out.push(aviso(
                        "MinHP",
                        format!("aparece con más vida ({a}) que la máxima ({b})"),
                    ));
                }
            }
            let n = get("NROITEMS").unwrap_or(0.0) as i32;
            for i in 1..=n.min(25) {
                if !tiene(&format!("Obj{i}")) {
                    out.push(aviso(
                        "NROITEMS",
                        format!("dice {n} objetos pero falta Obj{i} (queda vacío)"),
                    ));
                }
            }
            let n = get("LanzaSpells").unwrap_or(0.0) as i32;
            for i in 1..=n.min(255) {
                if !tiene(&format!("Sp{i}")) {
                    out.push(aviso(
                        "LanzaSpells",
                        format!("dice {n} hechizos pero falta Sp{i}"),
                    ));
                }
            }
            if get("NpcType") == Some(3.0) && get("NroCriaturas").unwrap_or(0.0) < 1.0 {
                out.push(error("NroCriaturas", "un entrenador necesita al menos 1 criatura (si no, el juego da error al crearlo)".into()));
            }
            if get("Comercia") == Some(1.0) && get("NROITEMS").unwrap_or(0.0) == 0.0 {
                out.push(aviso(
                    "Comercia",
                    "es comerciante pero no tiene objetos (NROITEMS=0)".into(),
                ));
            }
        }
        TipoReg::Obj => {
            par("MinHIT", "MaxHIT", "Daño", &mut out);
            par("MINDEF", "MAXDEF", "Defensa", &mut out);
            par(
                "DefensaMagicaMin",
                "DefensaMagicaMax",
                "Defensa mágica",
                &mut out,
            );
            par(
                "MinModificador",
                "MaxModificador",
                "Efecto de poción",
                &mut out,
            );
            validar_objeto(ents, ctx, &mut out);
        }
        TipoReg::Hechizo => {
            par("MinHP", "MaxHP", "Vida", &mut out);
            par("MinMana", "MaxMana", "Maná", &mut out);
            par("MinSta", "MaxSta", "Energía", &mut out);
        }
    }
    out
}

/// Lo que cada tipo de objeto necesita para funcionar ([`crate::fichas`]) y que los números
/// de gráficos existan en el cliente (D-134).
fn validar_objeto(ents: &[(String, String)], ctx: &Contexto, out: &mut Vec<Problema>) {
    use crate::fichas::{ficha_de, TIPOS_SIN_USO};
    let get = |k: &str| {
        ents.iter()
            .find(|(x, _)| x.eq_ignore_ascii_case(k))
            .map(|(_, v)| v.trim().to_string())
    };
    let num = |k: &str| get(k).map(|v| val(&v)).unwrap_or(0.0);
    let etiqueta = |k: &str| {
        buscar(crate::campos::OBJ, k)
            .map(|c| format!("«{}» ({k})", c.etiqueta))
            .unwrap_or_else(|| k.to_string())
    };
    if get("Name").unwrap_or_default().is_empty() {
        out.push(error("Name", "el objeto no tiene nombre".into()));
    }
    let Some(t) = get("ObjType") else {
        out.push(error("ObjType", "no tiene tipo de objeto (ObjType)".into()));
        return;
    };
    let tipo = val(&t).round() as i32;
    let sub = num("SubTipo").round().clamp(0.0, 255.0) as u8;
    if !crate::campos::TIPOS_OBJ.iter().any(|(k, _)| val(k) as i32 == tipo) {
        out.push(aviso("ObjType", format!("el juego no conoce el tipo {tipo}")));
    }
    if let Some((_, por_que)) = TIPOS_SIN_USO.iter().find(|(x, _)| *x == tipo) {
        out.push(aviso("ObjType", (*por_que).to_string()));
    }
    let ficha = ficha_de(tipo, sub);
    let ex = ctx.existentes.as_deref();
    // Ícono.
    let grh = num("GrhIndex").round() as i32;
    if grh <= 0 {
        if ficha.is_some() {
            out.push(error("GrhIndex", "falta el ícono (GrhIndex): sin él el objeto no se ve en el inventario ni en el piso".into()));
        }
    } else if let Some(e) = ex {
        if !e.grh(grh) {
            out.push(error("GrhIndex", format!("el gráfico {grh} no existe en el cliente: el objeto no se vería")));
        }
    }
    let Some(f) = ficha else { return };
    let es_pocion = tipo == 11;
    let tp = num("TipoPocion").round() as i32;
    for c in f.claves {
        if c.clave.contains('#') || c.clave.eq_ignore_ascii_case("SubTipo") {
            continue;
        }
        let necesaria = match (es_pocion, c.clave) {
            (true, "MinModificador" | "MaxModificador") => matches!(tp, 1..=3),
            (true, "DuracionEfecto") => matches!(tp, 1 | 2),
            _ => c.req == "obligatorio",
        };
        let vacio = match get(c.clave) {
            None => true,
            Some(v) => v.is_empty() || (crate::inidoc::parece_numero(&v) && val(&v) == 0.0),
        };
        if vacio && necesaria {
            let nota = if c.nota.is_empty() { String::new() } else { format!(" — {}", c.nota) };
            out.push(error(
                c.clave,
                format!("{}: falta {}{nota}", f.nombre, etiqueta(c.clave)),
            ));
        } else if vacio && c.req == "recomendado" {
            out.push(aviso(c.clave, format!("conviene poner {}{}", etiqueta(c.clave), if c.nota.is_empty() { String::new() } else { format!(" — {}", c.nota) })));
        }
    }
    if es_pocion && get("TipoPocion").is_some() && !crate::campos::TIPOS_POCION.iter().any(|(k, _)| val(k) as i32 == tp) {
        out.push(error("TipoPocion", format!("el tipo de poción {tp} no hace nada en el juego")));
    }
    if tipo == 24 {
        let h = num("HechizoIndex").round() as i32;
        if h > 0 && !ctx.hechizos.is_empty() && !ctx.hechizos.contains_key(&h) {
            out.push(error("HechizoIndex", format!("no existe el hechizo {h}: el pergamino no enseñaría nada")));
        }
    }
    // Gráficos de equipado dentro de los índices del cliente.
    if let Some(e) = ex {
        use crate::fichas::Equipado;
        let (clave, max, que) = match f.equipado {
            Equipado::Arma => ("Anim", e.armas, "armas.dat"),
            Equipado::Casco => ("Anim", e.cascos, "Cascos.ind"),
            Equipado::Escudo => ("Anim", e.escudos, "escudos.dat"),
            Equipado::Ropaje => ("NumRopaje", e.cuerpos, "personajes.ind"),
            Equipado::Nada => ("", 0, ""),
        };
        if !clave.is_empty() && max > 0 {
            let n = num(clave).round() as i64;
            if n < 0 || n as usize > max {
                out.push(error(clave, format!("{n} no existe: {que} tiene del 1 al {max}")));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> Contexto {
        let mut c = Contexto::default();
        c.objs.insert(31, "Vestimenta".into());
        c
    }

    #[test]
    fn rangos() {
        let c = crate::campos::buscar(crate::campos::NPC, "AtacaDoble").unwrap();
        assert!(validar_valor(c, "AtacaDoble", "1", &ctx()).is_empty());
        assert_eq!(
            validar_valor(c, "AtacaDoble", "300", &ctx())[0].nivel,
            "error"
        );
        let c = crate::campos::buscar(crate::campos::NPC, "MaxHIT").unwrap();
        assert_eq!(
            validar_valor(c, "MaxHIT", "40000", &ctx())[0].nivel,
            "error"
        );
        assert_eq!(validar_valor(c, "MaxHIT", "abc", &ctx())[0].nivel, "error");
        assert!(validar_valor(c, "MaxHIT", "", &ctx()).is_empty());
        let c = crate::campos::buscar(crate::campos::NPC, "Obj1").unwrap();
        assert!(validar_valor(c, "Obj1", "31-100", &ctx()).is_empty());
        assert_eq!(validar_valor(c, "Obj1", "32-100", &ctx())[0].nivel, "aviso");
        assert_eq!(validar_valor(c, "Obj1", "31", &ctx())[0].nivel, "error");
        let c = crate::campos::buscar(crate::campos::NPC, "GiveEXP").unwrap();
        assert!(validar_valor(c, "GiveEXP", "20.5", &ctx()).is_empty());
        assert_eq!(
            validar_valor(c, "GiveEXP", "20000000", &ctx())[0].nivel,
            "error"
        );
        assert_eq!(validar_valor(c, "GiveEXP", "2,5", &ctx())[0].nivel, "error");
    }

    #[test]
    fn registro() {
        let e = |v: &[(&str, &str)]| -> Vec<(String, String)> {
            v.iter()
                .map(|(a, b)| (a.to_string(), b.to_string()))
                .collect()
        };
        let p = validar_registro(
            TipoReg::Npc,
            &e(&[
                ("MinHIT", "5"),
                ("MaxHIT", "2"),
                ("NROITEMS", "2"),
                ("Obj1", "31-1"),
            ]),
            &ctx(),
        );
        assert!(p.iter().any(|x| x.clave == "MinHIT"));
        assert!(p.iter().any(|x| x.msg.contains("Obj2")));
    }
}

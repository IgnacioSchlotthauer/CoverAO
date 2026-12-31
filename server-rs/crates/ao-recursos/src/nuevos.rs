//! Gráficos nuevos agregados con el editor de datos (`ao-dateditor`), sin tocar `Cliente/`.
//!
//! Viven en `cliente-editado/` (al lado de `Cliente/` y `Servidor/`):
//!
//! * `cliente-editado/Graficos/<archivo>.bmp`: la imagen (BMP de 24 bits; el negro puro es
//!   transparente, como en el resto de `Cliente/Graficos/`);
//! * `cliente-editado/graficos-nuevos.txt`: una línea por gráfico,
//!   `grh=archivo,x,y,ancho,alto,color ; nombre` (texto, fácil de ver en un diff).
//!
//! Al publicar el parche del cliente, `ao-publicar graficos-nuevos` copia los `.bmp` y agrega
//! los registros al final de `Init/graficos.ind` y `Init/minimap.dat` de la carpeta que se
//! publica ([`aplicar`]). Un número de gráfico nuevo va después del último de `graficos.ind` o
//! en un hueco (un número que el cliente no usa: hay unos 6000 libres debajo del 32013, y
//! después del 32731 quedan muy pocos); `minimap.dat` (un color por gráfico existente, en orden
//! de número) se rearma en orden. Formato de `graficos.ind`: `LoadGrhData`
//! (`Cliente/Codigo/Modules/modLoadData.bas`): 10 bytes de cabecera y registros
//! `grh, cuadros(=1), archivo, x, y, ancho, alto` (Integers) hasta el final del archivo. D-133.
//!
//! D-415 suma animaciones y cuerpos/cascos (las armaduras nuevas que se ven caminar):
//!
//! * en [`LISTA`], `grh=anim,velocidad,cuadro1,cuadro2,... ; nombre` es una animación
//!   (registro `grh, cuadros, cuadro1..N, velocidad` de `graficos.ind`);
//! * `cliente-editado/cuerpos-nuevos.txt` ([`LISTA_CUERPOS`]):
//!   `cuerpo=norte,este,sur,oeste,cabezaX,cabezaY ; nombre`, al final de `Init/personajes.ind`;
//! * `cliente-editado/cascos-nuevos.txt` ([`LISTA_CASCOS`]): `casco=norte,este,sur,oeste ;
//!   nombre`, al final de `Init/Cascos.ind`;
//! * `cliente-editado/cabezas-nuevas.txt` ([`LISTA_CABEZAS`]): igual, en `Init/cabezas.ind`. Van
//!   en los números vacíos de cada raza (C-277).
//!
//! Los cuerpos y cascos nuevos tienen que seguir al último del cliente sin huecos (el `.ind`
//! guarda sólo la cantidad).
//!
//! Prueba de PixelLab: también efectos y armas en la mano.
//!
//! * `cliente-editado/fxs-nuevos.txt` ([`LISTA_FXS`]): `fx=animacion,offsetX,offsetY ; nombre`,
//!   al final de `Init/fxs.ind` (el `FXgrh` de `Hechizos.dat`);
//! * `cliente-editado/armas-nuevas.txt` ([`LISTA_ARMAS`]): `arma=norte,este,sur,oeste ; nombre`,
//!   secciones `[ARMAn]` al final de `Init/armas.dat` (el `Anim` de un arma en `obj.dat`).
//! * D-437: `cliente-editado/escudos-nuevos.txt` ([`LISTA_ESCUDOS`]): igual, secciones `[ESCn]`
//!   al final de `Init/escudos.dat` (el `Anim` de un escudo en `obj.dat`).
//!
//! D-436: también sonidos, `cliente-editado/WAV/<n>.wav` a `Recursos/WAV/` ([`crate::sonidos`]).

use std::path::Path;

/// Nombre del archivo con la lista, dentro de `cliente-editado/`.
pub const LISTA: &str = "graficos-nuevos.txt";
/// Cuerpos nuevos (`Init/personajes.ind`), dentro de `cliente-editado/`.
pub const LISTA_CUERPOS: &str = "cuerpos-nuevos.txt";
/// Cascos nuevos (`Init/Cascos.ind`), dentro de `cliente-editado/`.
pub const LISTA_CASCOS: &str = "cascos-nuevos.txt";
/// Cabezas nuevas (`Init/cabezas.ind`), dentro de `cliente-editado/` (C-277).
pub const LISTA_CABEZAS: &str = "cabezas-nuevas.txt";
/// Efectos nuevos (`Init/fxs.ind`), dentro de `cliente-editado/`.
pub const LISTA_FXS: &str = "fxs-nuevos.txt";
/// Animaciones de armas nuevas (`Init/armas.dat`), dentro de `cliente-editado/`.
pub const LISTA_ARMAS: &str = "armas-nuevas.txt";
/// Animaciones de escudos nuevos (`Init/escudos.dat`), dentro de `cliente-editado/` (D-437).
pub const LISTA_ESCUDOS: &str = "escudos-nuevos.txt";

/// Las listas de animaciones en `.dat` de texto: lista, archivo del cliente, prefijo de las
/// secciones y clave del total en `[INIT]`.
pub const LISTAS_DAT: [(&str, &str, &str, &str); 2] = [
    (LISTA_ARMAS, "Init/armas.dat", "ARMA", "NumArmas"),
    (LISTA_ESCUDOS, "Init/escudos.dat", "ESC", "NumEscudos"),
];

/// Las listas de registros de `.ind` binarios: lista, archivo del cliente, valores por registro
/// y cuántos de ellos (los primeros) son gráficos.
pub const LISTAS_IND: [(&str, &str, usize, usize); 4] = [
    (LISTA_CABEZAS, "Init/cabezas.ind", 4, 4),
    (LISTA_CUERPOS, "Init/personajes.ind", 6, 4),
    (LISTA_CASCOS, "Init/Cascos.ind", 4, 4),
    (LISTA_FXS, "Init/fxs.ind", 3, 1),
];

/// Máximo número de gráfico y de archivo: en `graficos.ind` y en `GrhIndex` de `obj.dat` son
/// `Integer` de VB6.
pub const MAXIMO: i32 = 32767;

/// Un gráfico agregado: simple (un recorte de un `.bmp`) o, si tiene [`cuadros`](Self::cuadros),
/// una animación.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GrhNuevo {
    pub grh: i32,
    pub archivo: i32,
    pub x: i32,
    pub y: i32,
    pub ancho: i32,
    pub alto: i32,
    /// Color del minimapa (`Long` de VB6: `R + G*256 + B*65536`).
    pub color: u32,
    pub nombre: String,
    /// Animación: los gráficos de cada cuadro (2 o más). Vacío en un gráfico simple (entonces
    /// valen `archivo`, `x`, `y`, `ancho` y `alto`).
    pub cuadros: Vec<i32>,
    /// Velocidad de la animación (el cliente nuevo la ignora, como el VB6 para los cuerpos).
    pub velocidad: i32,
}

impl GrhNuevo {
    pub fn es_animacion(&self) -> bool {
        !self.cuadros.is_empty()
    }

    /// La línea de [`LISTA`].
    pub fn linea(&self) -> String {
        let nombre = self.nombre.replace(['\r', '\n'], " ");
        if self.es_animacion() {
            let c: Vec<String> = self.cuadros.iter().map(|x| x.to_string()).collect();
            return format!("{}=anim,{},{} ; {}", self.grh, self.velocidad, c.join(","), nombre.trim());
        }
        format!(
            "{}={},{},{},{},{},{} ; {}",
            self.grh, self.archivo, self.x, self.y, self.ancho, self.alto, self.color, nombre.trim()
        )
    }
}

/// Lee [`LISTA`]. Las líneas vacías o que empiezan con `'`, `;` o `#` se ignoran.
pub fn leer_lista(texto: &str) -> Result<Vec<GrhNuevo>, String> {
    leer_lista_entre(texto, LISTA, 1, MAXIMO)
}

/// Como [`leer_lista`], de la lista `de` y con los números de gráfico y de archivo entre `desde` y `hasta`.
pub fn leer_lista_entre(texto: &str, de: &str, desde: i32, hasta: i32) -> Result<Vec<GrhNuevo>, String> {
    let mut v = Vec::new();
    for (i, l) in texto.lines().enumerate() {
        let l = l.trim();
        if l.is_empty() || l.starts_with(['\'', ';', '#', '[']) {
            continue;
        }
        let (datos, nombre) = match l.split_once(';') {
            Some((a, b)) => (a.trim(), b.trim().to_string()),
            None => (l, String::new()),
        };
        let mal = || format!("{de} línea {}: «{l}» no se entiende", i + 1);
        let (g, resto) = datos.split_once('=').ok_or_else(mal)?;
        let en_rango = |x: i32, min: i32| (min..=hasta).contains(&x);
        if let Some(anim) = resto.trim().strip_prefix("anim") {
            let n: Vec<i32> = anim
                .split(',')
                .skip(1)
                .map(|x| x.trim().parse::<i32>())
                .collect::<Result<_, _>>()
                .map_err(|_| mal())?;
            if !anim.trim_start().starts_with(',') || n.len() < 3 {
                return Err(mal());
            }
            let grh: i32 = g.trim().parse().map_err(|_| mal())?;
            let cuadros = n[1..].to_vec();
            if !en_rango(grh, desde) || !en_rango(n[0], 0) || cuadros.iter().any(|&c| !en_rango(c, desde)) {
                return Err(format!("{de} línea {}: número fuera de rango", i + 1));
            }
            v.push(GrhNuevo {
                grh,
                velocidad: n[0],
                cuadros,
                nombre,
                ..Default::default()
            });
            continue;
        }
        let n: Vec<i64> = resto
            .split(',')
            .map(|x| x.trim().parse::<i64>())
            .collect::<Result<_, _>>()
            .map_err(|_| mal())?;
        if n.len() < 5 {
            return Err(mal());
        }
        let grh: i32 = g.trim().parse().map_err(|_| mal())?;
        let r = GrhNuevo {
            grh,
            archivo: n[0] as i32,
            x: n[1] as i32,
            y: n[2] as i32,
            ancho: n[3] as i32,
            alto: n[4] as i32,
            color: n.get(5).copied().unwrap_or(0).clamp(0, u32::MAX as i64) as u32,
            nombre,
            ..Default::default()
        };
        if !en_rango(r.grh, desde)
            || !en_rango(r.archivo, desde)
            || !en_rango(r.x, 0)
            || !en_rango(r.y, 0)
            || !en_rango(r.ancho, 1)
            || !en_rango(r.alto, 1)
        {
            return Err(format!("{de} línea {}: número fuera de rango", i + 1));
        }
        v.push(r);
    }
    v.sort_by_key(|g| g.grh);
    if let Some(w) = v.windows(2).find(|w| w[0].grh == w[1].grh) {
        return Err(format!("{de}: el gráfico {} está dos veces", w[0].grh));
    }
    Ok(v)
}

fn i16_en(b: &[u8], p: usize) -> Option<i16> {
    Some(i16::from_le_bytes([*b.get(p)?, *b.get(p + 1)?]))
}

/// Números de gráfico de un `graficos.ind` (en el orden del archivo) y dónde termina el último
/// registro válido.
pub fn numeros_en_ind(b: &[u8]) -> (Vec<i32>, usize) {
    let mut out = Vec::new();
    let mut p = 10;
    let mut fin = p.min(b.len());
    while let Some(g) = i16_en(b, p) {
        if g <= 0 {
            break;
        }
        let Some(nf) = i16_en(b, p + 2) else { break };
        if nf <= 0 {
            break;
        }
        let largo = if nf > 1 { 4 + 2 * nf as usize + 2 } else { 4 + 10 };
        if p + largo > b.len() {
            break;
        }
        out.push(g as i32);
        p += largo;
        fin = p;
    }
    (out, fin)
}

/// Agrega los gráficos nuevos al final de `graficos.ind` (el cliente los ubica por número, no
/// por orden) y sus colores a `minimap.dat`, que se rearma en orden de número. Un número nuevo
/// puede ir en un hueco o después del último; falla si el cliente ya lo tiene.
pub fn agregar(ind: &[u8], minimapa: &[u8], nuevos: &[GrhNuevo]) -> Result<(Vec<u8>, Vec<u8>), String> {
    let (nums, fin) = numeros_en_ind(ind);
    let max = nums.iter().copied().max().unwrap_or(0);
    let mut ind = ind[..fin.max(10.min(ind.len()))].to_vec();
    if ind.len() < 10 {
        ind.resize(10, 0);
    }
    // Un color por gráfico existente; si el archivo es más corto se completa con ceros.
    let mut mm = minimapa.to_vec();
    mm.truncate(nums.len() * 4);
    mm.resize(nums.len() * 4, 0);
    let existentes: std::collections::HashSet<i32> = nums.iter().copied().collect();
    // Color de cada gráfico existente: el i-ésimo color es el del i-ésimo número, en orden.
    let mut orden = nums.clone();
    orden.sort_unstable();
    let mut colores: std::collections::BTreeMap<i32, [u8; 4]> = orden
        .iter()
        .zip(mm.chunks_exact(4))
        .map(|(&g, c)| (g, [c[0], c[1], c[2], c[3]]))
        .collect();
    let mut ultimo = 0;
    for g in nuevos {
        if g.grh <= ultimo || existentes.contains(&g.grh) {
            return Err(format!(
                "el gráfico nuevo {} ({}) choca con los del cliente (ya existe o está repetido; \
                 el último es {max}); volvé a subir la imagen con el editor de datos para que tome \
                 otro número",
                g.grh, g.nombre
            ));
        }
        ultimo = g.grh;
        if g.es_animacion() {
            for &c in &g.cuadros {
                if !existentes.contains(&c) && !nuevos.iter().any(|x| x.grh == c && !x.es_animacion()) {
                    return Err(format!(
                        "la animación {} ({}) usa el cuadro {c}, que no existe",
                        g.grh, g.nombre
                    ));
                }
            }
            let mut r = vec![g.grh, g.cuadros.len() as i32];
            r.extend(&g.cuadros);
            r.push(g.velocidad);
            for x in r {
                ind.extend_from_slice(&(x as i16).to_le_bytes());
            }
        } else {
            for x in [g.grh, 1, g.archivo, g.x, g.y, g.ancho, g.alto] {
                ind.extend_from_slice(&(x as i16).to_le_bytes());
            }
        }
        colores.insert(g.grh, g.color.to_le_bytes());
    }
    let mm = colores.into_values().flatten().collect();
    Ok((ind, mm))
}

/// Aplica `cliente-editado/` (`nuevos`) sobre una carpeta de cliente (`cliente`, la que se
/// publica): copia los `.bmp` a `Graficos/` y agrega los registros a `Init/graficos.ind` y
/// `Init/minimap.dat`, y los cuerpos y cascos nuevos a `Init/personajes.ind` y
/// `Init/Cascos.ind`. Devuelve cuántos registros agregó en total. Sin listas no hace nada.
pub fn aplicar(cliente: &Path, nuevos: &Path) -> Result<usize, String> {
    let leer_texto = |nombre: &str| {
        std::fs::read(nuevos.join(nombre))
            .ok()
            .map(|b| vb6compat::encoding::decode_text_file(&b))
    };
    let mut total = match leer_texto(LISTA) {
        Some(t) => aplicar_graficos(cliente, nuevos, &t)?,
        None => 0,
    };
    for (lista, ind, ancho, graficos) in LISTAS_IND {
        let Some(t) = leer_texto(lista) else { continue };
        let regs = leer_lista_ind_con(&t, lista, ancho, graficos)?;
        if regs.is_empty() {
            continue;
        }
        let p = crate::buscar(cliente, ind);
        let b = std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        let b = agregar_ind(&b, ancho, &regs).map_err(|e| format!("{lista}: {e}"))?;
        std::fs::write(&p, b).map_err(|e| format!("{}: {e}", p.display()))?;
        total += regs.len();
    }
    for (lista, dat, prefijo, clave) in LISTAS_DAT {
        let Some(t) = leer_texto(lista) else { continue };
        let regs = leer_lista_ind(&t, lista, 4)?;
        if !regs.is_empty() {
            let p = crate::buscar(cliente, dat);
            let b = std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?;
            let b = agregar_anims_dat(&b, prefijo, clave, &regs).map_err(|e| format!("{lista}: {e}"))?;
            std::fs::write(&p, b).map_err(|e| format!("{}: {e}", p.display()))?;
            total += regs.len();
        }
    }
    // D-596: los de los aspectos de la tienda, en su propio archivo.
    total += crate::aspectos::aplicar(cliente, nuevos)?;
    crate::tinte::aplicar(cliente, nuevos)?;
    // D-436: sonidos nuevos (`cliente-editado/WAV/<n>.wav`).
    total += crate::sonidos::aplicar(cliente, nuevos)?;
    Ok(total)
}

/// Agrega secciones `[{prefijo}n]` con `Dir1..Dir4` al final de `armas.dat` o `escudos.dat`
/// (texto) y actualiza `{total}` en `[INIT]`. Los números siguen al último; un hueco (números
/// reservados para otro trabajo, D-447) queda con secciones vacías (`Dir1..4=0`). Trabaja sobre los bytes: el resto del archivo (en cp1252) queda igual.
pub fn agregar_anims_dat(b: &[u8], prefijo: &str, total: &str, nuevos: &[IndNuevo]) -> Result<Vec<u8>, String> {
    let texto = vb6compat::encoding::decode_text_file(b);
    let n = crate::indices::leer_anims_dat(&texto, prefijo, total).len().saturating_sub(1);
    // La línea `total=` (sin distinguir mayúsculas) y dónde está su número.
    let clave = format!("{}=", total.to_ascii_lowercase());
    let bajo = b.to_ascii_lowercase();
    let ini = bajo
        .windows(clave.len())
        .position(|w| w == clave.as_bytes())
        .ok_or_else(|| format!("no tiene {total}="))?
        + clave.len();
    let fin = ini + b[ini..].iter().take_while(|c| c.is_ascii_digit() || **c == b' ').count();
    let mut siguiente = n + 1;
    let mut cola = Vec::new();
    if !b.ends_with(b"\n") {
        cola.extend_from_slice(b"\r\n");
    }
    for r in nuevos {
        if (r.num as usize) < siguiente {
            return Err(format!(
                "el número {} ({}) no sigue al último del cliente ({n}); tiene que ser {siguiente} o más",
                r.num, r.nombre
            ));
        }
        // D-447: los números reservados para otro trabajo quedan como secciones vacías (sin
        // gráficos: el cliente no dibuja nada, como con `Anim=0`).
        while siguiente < r.num as usize {
            cola.extend_from_slice(format!("\r\n'(reservado)\r\n[{prefijo}{siguiente}]\r\n").as_bytes());
            for d in 1..=4 {
                cola.extend_from_slice(format!("Dir{d}=0\r\n").as_bytes());
            }
            siguiente += 1;
        }
        let nombre: String = r.nombre.chars().filter(|c| c.is_ascii() && !c.is_ascii_control()).collect();
        cola.extend_from_slice(format!("\r\n'{}\r\n[{prefijo}{}]\r\n", nombre.trim(), r.num).as_bytes());
        for (d, g) in r.valores.iter().enumerate() {
            cola.extend_from_slice(format!("Dir{}={g}\r\n", d + 1).as_bytes());
        }
        siguiente += 1;
    }
    let mut out = b[..ini].to_vec();
    out.extend_from_slice((siguiente - 1).to_string().as_bytes());
    out.extend_from_slice(&b[fin..]);
    out.extend_from_slice(&cola);
    Ok(out)
}

fn aplicar_graficos(cliente: &Path, nuevos: &Path, texto: &str) -> Result<usize, String> {
    let gs = leer_lista(texto)?;
    if gs.is_empty() {
        return Ok(0);
    }
    let dir_g = crate::buscar(cliente, "Graficos");
    for g in gs.iter().filter(|g| !g.es_animacion()) {
        let origen = crate::buscar(&nuevos.join("Graficos"), &format!("{}.bmp", g.archivo));
        if !origen.is_file() {
            return Err(format!("falta {} (gráfico {})", origen.display(), g.grh));
        }
        let dest = crate::buscar(&dir_g, &format!("{}.bmp", g.archivo));
        if dest.is_file() && std::fs::read(&dest).ok() != std::fs::read(&origen).ok() {
            return Err(format!(
                "el cliente ya tiene otra imagen {} (gráfico {}); volvé a subirla con el editor",
                dest.display(),
                g.grh
            ));
        }
    }
    let p_ind = crate::buscar(cliente, "Init/graficos.ind");
    let p_mm = crate::buscar(cliente, "Init/minimap.dat");
    let ind = std::fs::read(&p_ind).map_err(|e| format!("{}: {e}", p_ind.display()))?;
    let mm = std::fs::read(&p_mm).unwrap_or_default();
    let (ind, mm) = agregar(&ind, &mm, &gs)?;
    std::fs::create_dir_all(&dir_g).map_err(|e| e.to_string())?;
    for g in gs.iter().filter(|g| !g.es_animacion()) {
        let origen = crate::buscar(&nuevos.join("Graficos"), &format!("{}.bmp", g.archivo));
        std::fs::copy(&origen, dir_g.join(format!("{}.bmp", g.archivo)))
            .map_err(|e| format!("copiando {}: {e}", origen.display()))?;
    }
    std::fs::write(&p_ind, ind).map_err(|e| format!("{}: {e}", p_ind.display()))?;
    std::fs::write(&p_mm, mm).map_err(|e| format!("{}: {e}", p_mm.display()))?;
    Ok(gs.len())
}

/// Un registro de [`LISTA_CUERPOS`] o [`LISTA_CASCOS`]: número y valores (gráficos por
/// dirección norte, este, sur, oeste y, en los cuerpos, el desplazamiento de la cabeza).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndNuevo {
    pub num: i32,
    pub valores: Vec<i16>,
    pub nombre: String,
}

/// Lee una lista de cuerpos (`ancho` 6), cascos o armas (`ancho` 4). Ordenada por número.
pub fn leer_lista_ind(texto: &str, lista: &str, ancho: usize) -> Result<Vec<IndNuevo>, String> {
    leer_lista_ind_con(texto, lista, ancho, 4)
}

/// Como [`leer_lista_ind`], con `graficos` = cuántos valores (los primeros) son gráficos y
/// tienen que ser positivos (1 en los efectos: después van los desplazamientos).
pub fn leer_lista_ind_con(texto: &str, lista: &str, ancho: usize, graficos: usize) -> Result<Vec<IndNuevo>, String> {
    let mut v = Vec::new();
    for (i, l) in texto.lines().enumerate() {
        let l = l.trim();
        if l.is_empty() || l.starts_with(['\'', ';', '#', '[']) {
            continue;
        }
        let (datos, nombre) = match l.split_once(';') {
            Some((a, b)) => (a.trim(), b.trim().to_string()),
            None => (l, String::new()),
        };
        let mal = || format!("{lista} línea {}: «{l}» no se entiende", i + 1);
        let (n, resto) = datos.split_once('=').ok_or_else(mal)?;
        let num: i32 = n.trim().parse().map_err(|_| mal())?;
        let valores: Vec<i16> = resto
            .split(',')
            .map(|x| x.trim().parse::<i16>())
            .collect::<Result<_, _>>()
            .map_err(|_| mal())?;
        if valores.len() != ancho
            || !(1..=MAXIMO).contains(&num)
            || valores[..graficos.min(ancho)].iter().any(|&g| g <= 0)
        {
            return Err(mal());
        }
        v.push(IndNuevo { num, valores, nombre });
    }
    v.sort_by_key(|r| r.num);
    Ok(v)
}

/// Agrega registros al final de un `.ind` de cuerpos o cascos (cabecera de 263 bytes, cantidad
/// `Integer` y registros de `ancho` Integers). Los números tienen que seguir al último sin
/// huecos; uno que ya existe reemplaza ese registro (D-466: cuerpos originales mal recortados).
pub fn agregar_ind(b: &[u8], ancho: usize, nuevos: &[IndNuevo]) -> Result<Vec<u8>, String> {
    let n = i16_en(b, 263).ok_or("el .ind no tiene cabecera")?.max(0) as usize;
    let fin = 265 + n * ancho * 2;
    if b.len() < fin {
        return Err("el .ind está cortado".into());
    }
    let mut out = b[..fin].to_vec();
    let mut siguiente = n as i32 + 1;
    for r in nuevos {
        if (1..=n as i32).contains(&r.num) {
            let i = 265 + (r.num as usize - 1) * ancho * 2;
            for (k, x) in r.valores.iter().enumerate() {
                out[i + k * 2..i + k * 2 + 2].copy_from_slice(&x.to_le_bytes());
            }
            continue;
        }
        if r.num != siguiente {
            return Err(format!(
                "el número {} ({}) no sigue al último del cliente ({}); tiene que ser {siguiente}",
                r.num,
                r.nombre,
                siguiente - 1
            ));
        }
        for x in &r.valores {
            out.extend_from_slice(&x.to_le_bytes());
        }
        siguiente += 1;
    }
    let total = i16::try_from(siguiente - 1).map_err(|_| "demasiados registros".to_string())?;
    out[263..265].copy_from_slice(&total.to_le_bytes());
    Ok(out)
}

/// Convierte una imagen (con transparencia) al formato de `Cliente/Graficos`: BMP de 24 bits
/// donde el negro puro es transparente. Lo transparente (alfa < 128) queda negro puro y el
/// negro puro opaco pasa a casi negro (8, 8, 8) para que no desaparezca. Devuelve el BMP y el
/// color promedio de lo visible (para el minimapa, `R + G*256 + B*65536`).
pub fn a_bmp(img: &crate::imagen::Rgba) -> Result<(Vec<u8>, u32), String> {
    let mut rgb = Vec::with_capacity((img.ancho * img.alto * 3) as usize);
    let (mut sr, mut sg, mut sb, mut n) = (0u64, 0u64, 0u64, 0u64);
    for p in img.px.chunks_exact(4) {
        let (r, g, b) = if p[3] < 128 {
            (0, 0, 0)
        } else if p[0] == 0 && p[1] == 0 && p[2] == 0 {
            (8, 8, 8)
        } else {
            (p[0], p[1], p[2])
        };
        if p[3] >= 128 {
            sr += r as u64;
            sg += g as u64;
            sb += b as u64;
            n += 1;
        }
        rgb.extend_from_slice(&[r, g, b]);
    }
    let mut out = std::io::Cursor::new(Vec::new());
    image::codecs::bmp::BmpEncoder::new(&mut out)
        .encode(&rgb, img.ancho, img.alto, image::ColorType::Rgb8)
        .map_err(|e| e.to_string())?;
    let prom = |x: u64| x.checked_div(n).unwrap_or(0) as u32;
    let color = prom(sr) + prom(sg) * 256 + prom(sb) * 65536;
    Ok((out.into_inner(), color))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ind_de(regs: &[[i16; 7]]) -> Vec<u8> {
        let mut b = vec![0u8; 10];
        for r in regs {
            for x in r {
                b.extend_from_slice(&x.to_le_bytes());
            }
        }
        b
    }

    #[test]
    fn lista_ida_y_vuelta() {
        let g = GrhNuevo {
            grh: 32013,
            archivo: 19052,
            x: 0,
            y: 0,
            ancho: 32,
            alto: 32,
            color: 123,
            nombre: "Espada de fuego".into(),
            ..Default::default()
        };
        let t = format!("' comentario\n{}\n", g.linea());
        assert_eq!(leer_lista(&t).unwrap(), vec![g]);
        assert!(leer_lista("1=2,3").is_err());
        assert!(leer_lista("40000=1,0,0,32,32").is_err());
        assert!(leer_lista("5=1,0,0,32,32\n5=2,0,0,32,32").is_err());
    }

    #[test]
    fn agregar_al_final() {
        let ind = ind_de(&[[1, 1, 1, 0, 0, 32, 32], [7, 1, 2, 0, 0, 32, 32]]);
        let mm = vec![1, 0, 0, 0, 2, 0, 0, 0];
        let g = GrhNuevo { grh: 8, archivo: 9, x: 0, y: 0, ancho: 32, alto: 32, color: 5, ..Default::default() };
        let (ind2, mm2) = agregar(&ind, &mm, std::slice::from_ref(&g)).unwrap();
        let (nums, _) = numeros_en_ind(&ind2);
        assert_eq!(nums, vec![1, 7, 8]);
        assert_eq!(mm2.len(), 12);
        assert_eq!(&mm2[8..], &[5, 0, 0, 0]);
        // Lo lee igual que el cliente.
        let gr = crate::indices::Graficos::leer(&ind2);
        let x = gr.get(8).unwrap();
        assert_eq!((x.archivo, x.ancho, x.alto), (9, 32, 32));
        // Un número que ya existe choca.
        let mal = GrhNuevo { grh: 7, ..g.clone() };
        assert!(agregar(&ind, &mm, &[mal]).is_err());
        // Uno en un hueco entra, y el minimapa queda en orden de número.
        let hueco = GrhNuevo { grh: 4, color: 9, ..g };
        let (ind3, mm3) = agregar(&ind, &mm, &[hueco]).unwrap();
        assert_eq!(mm3, vec![1, 0, 0, 0, 9, 0, 0, 0, 2, 0, 0, 0]);
        let mut gr = crate::indices::Graficos::leer(&ind3);
        gr.leer_minimapa(&mm3);
        assert_eq!((gr.minimapa[1], gr.minimapa[4], gr.minimapa[7]), (1, 9, 2));
    }

    #[test]
    fn efectos_y_armas() {
        let fx = leer_lista_ind_con("2=12,0,-15 ; hielo\n", LISTA_FXS, 3, 1).unwrap();
        let mut b = vec![0u8; 263];
        b.extend_from_slice(&1i16.to_le_bytes());
        b.extend_from_slice(&[5, 0, 0, 0, 30, 0]);
        let fxs = crate::indices::leer_fxs(&agregar_ind(&b, 3, &fx).unwrap());
        assert_eq!(fxs[2].animacion, 12);
        assert_eq!(fxs[2].offset_y, -15);
        assert!(leer_lista_ind_con("2=0,0,0", LISTA_FXS, 3, 1).is_err());

        let dat = "[INIT]\r\nNumArmas=2\r\n\r\n'Espada\r\n[Arma1]\r\nDir1=4 'norte\r\nDir2=5\r\nDir3=6\r\nDir4=7\r\n[ARMA2]\r\nDir1=1\r\n*** fin";
        let a = leer_lista_ind("3=10,11,12,13 ; Espada Glacial\n", LISTA_ARMAS, 4).unwrap();
        let out = agregar_anims_dat(dat.as_bytes(), "ARMA", "NumArmas", &a).unwrap();
        let t = String::from_utf8(out).unwrap();
        let armas = crate::indices::leer_anims_dat(&t, "ARMA", "NumArmas");
        assert_eq!(armas.len(), 4);
        assert_eq!(armas[1], [4, 5, 6, 7]);
        assert_eq!(armas[3], [10, 11, 12, 13]);
        assert!(t.contains("NumArmas=3\r\n"));
        // D-447: un hueco (números reservados) queda con secciones vacías; un número repetido
        // o anterior al último del cliente sigue siendo un error.
        let hueco = leer_lista_ind("5=10,11,12,13", LISTA_ARMAS, 4).unwrap();
        let t = String::from_utf8(agregar_anims_dat(dat.as_bytes(), "ARMA", "NumArmas", &hueco).unwrap()).unwrap();
        let armas = crate::indices::leer_anims_dat(&t, "ARMA", "NumArmas");
        assert_eq!((armas.len(), armas[3], armas[4], armas[5]), (6, [0; 4], [0; 4], [10, 11, 12, 13]));
        assert!(t.contains("NumArmas=5\r\n"));
        let viejo = leer_lista_ind("2=10,11,12,13", LISTA_ARMAS, 4).unwrap();
        assert!(agregar_anims_dat(dat.as_bytes(), "ARMA", "NumArmas", &viejo).is_err());
    }

    #[test]
    fn animaciones_y_cuerpos() {
        let t = "10=1,0,0,26,46\n11=1,26,0,26,46\n12=anim,1,10,11 ; caminar\n";
        let gs = leer_lista(t).unwrap();
        assert!(gs[2].es_animacion());
        assert_eq!(leer_lista(&gs[2].linea()).unwrap(), vec![gs[2].clone()]);
        assert!(leer_lista("12=anim,1,10").is_err(), "una animación tiene 2 cuadros o más");
        assert!(leer_lista("12=animal,1,10,11").is_err());
        let ind = ind_de(&[[7, 1, 2, 0, 0, 32, 32]]);
        let (ind2, mm2) = agregar(&ind, &[0; 4], &gs).unwrap();
        assert_eq!(mm2.len(), 16, "un color también por animación");
        let gr = crate::indices::Graficos::leer(&ind2);
        assert_eq!(gr.get(12).unwrap().frames, vec![10, 11]);
        assert_eq!((gr.get(12).unwrap().ancho, gr.get(12).unwrap().alto), (26, 46));
        // Un cuadro que no existe.
        let mala = leer_lista("12=anim,1,10,99").unwrap();
        assert!(agregar(&ind, &[0; 4], &mala).is_err());

        // personajes.ind con 2 cuerpos.
        let mut pj = vec![0u8; 263];
        pj.extend_from_slice(&2i16.to_le_bytes());
        pj.extend(std::iter::repeat_n(1u8, 2 * 6 * 2));
        let c = leer_lista_ind("3=12,12,12,12,0,-38 ; nuevo\n", LISTA_CUERPOS, 6).unwrap();
        let pj2 = agregar_ind(&pj, 6, &c).unwrap();
        let cs = crate::indices::leer_cuerpos(&pj2);
        assert_eq!(cs.len(), 4);
        assert_eq!(cs[3].caminar, [12; 4]);
        assert_eq!(cs[3].cabeza_y, -38);
        let hueco = leer_lista_ind("4=12,12,12,12,0,-38", LISTA_CUERPOS, 6).unwrap();
        assert!(agregar_ind(&pj, 6, &hueco).is_err(), "sin huecos");
        // Uno que ya existe reemplaza al original y no cambia los demás (D-466).
        let c = leer_lista_ind("3=12,12,12,12,0,-38\n2=10,11,10,11,0,-40", LISTA_CUERPOS, 6).unwrap();
        let cs = crate::indices::leer_cuerpos(&agregar_ind(&pj, 6, &c).unwrap());
        assert_eq!(cs.len(), 4);
        assert_eq!((cs[1].caminar, cs[2].caminar, cs[3].caminar), ([257; 4], [10, 11, 10, 11], [12; 4]));
        assert!(leer_lista_ind("3=12,12,12", LISTA_CASCOS, 4).is_err());
    }

    #[test]
    fn los_graficos_de_d415_entran_en_el_cliente() {
        // Lo que está en `cliente-editado/` se puede aplicar sobre `Cliente/` (sin escribirlo).
        let raiz = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let (cli, ed) = (raiz.join("Cliente"), raiz.join("cliente-editado"));
        let (Ok(ind), Ok(t)) = (
            std::fs::read(crate::buscar(&cli, "Init/graficos.ind")),
            std::fs::read(ed.join(LISTA)),
        ) else {
            return;
        };
        let gs = leer_lista(&vb6compat::encoding::decode_text_file(&t)).unwrap();
        let mm = std::fs::read(crate::buscar(&cli, "Init/minimap.dat")).unwrap_or_default();
        let (ind2, _) = agregar(&ind, &mm, &gs).unwrap();
        let gr = crate::indices::Graficos::leer(&ind2);
        for g in &gs {
            assert!(gr.get(g.grh).is_some(), "{}", g.grh);
            if !g.es_animacion() {
                assert!(ed.join(format!("Graficos/{}.bmp", g.archivo)).is_file(), "{}", g.archivo);
            }
        }
        for (lista, ind, ancho, graficos) in LISTAS_IND {
            let Ok(t) = std::fs::read(ed.join(lista)) else { continue };
            let regs = leer_lista_ind_con(&vb6compat::encoding::decode_text_file(&t), lista, ancho, graficos).unwrap();
            let b = agregar_ind(&std::fs::read(crate::buscar(&cli, ind)).unwrap(), ancho, &regs).unwrap();
            let todos = crate::recursos::leer_ind(&b, ancho);
            for r in &regs {
                for &g in &todos[r.num as usize][..graficos] {
                    assert!(gr.get(g as i32).is_some(), "{lista} {}: gráfico {g}", r.num);
                    // D-643: un ícono nuevo no puede quedarse con el número de la caminata de una ropa.
                    let icono = lista == LISTA_CUERPOS && gs.iter().any(|x| x.grh == g as i32 && !x.es_animacion());
                    assert!(!icono, "{lista} {}: el gráfico {g} no es una caminata", r.num);
                }
            }
        }
        for (lista, dat, prefijo, clave) in LISTAS_DAT {
            let Ok(t) = std::fs::read(ed.join(lista)) else { continue };
            let regs = leer_lista_ind(&vb6compat::encoding::decode_text_file(&t), lista, 4).unwrap();
            let b = std::fs::read(crate::buscar(&cli, dat)).unwrap();
            let b = agregar_anims_dat(&b, prefijo, clave, &regs).unwrap();
            let anims = crate::indices::leer_anims_dat(&vb6compat::encoding::decode_text_file(&b), prefijo, clave);
            for r in &regs {
                for &g in &anims[r.num as usize] {
                    assert!(gr.get(g as i32).is_some(), "{lista} {}: gráfico {g}", r.num);
                }
            }
        }
    }

    #[test]
    fn bmp_con_transparencia() {
        let img = crate::imagen::Rgba {
            ancho: 2,
            alto: 1,
            px: vec![255, 0, 0, 255, 10, 20, 30, 0],
        };
        let (bmp, color) = a_bmp(&img).unwrap();
        let r = crate::imagen::decodificar_con_negro_transparente(&bmp).unwrap();
        assert_eq!((r.ancho, r.alto), (2, 1));
        assert_eq!(&r.px[..4], &[255, 0, 0, 255]);
        assert_eq!(r.px[7], 0, "lo transparente queda transparente");
        assert_eq!(color, 255);
        let negro = crate::imagen::Rgba { ancho: 1, alto: 1, px: vec![0, 0, 0, 255] };
        let r = crate::imagen::decodificar_con_negro_transparente(&a_bmp(&negro).unwrap().0).unwrap();
        assert_eq!(r.px, vec![8, 8, 8, 255]);
    }
}

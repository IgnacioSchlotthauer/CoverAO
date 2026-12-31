//! Botón "Publicar" (D-449): commit y push de `datos-editados/` (y `cliente-editado/`) con el
//! git local, para que el pipeline despliegue sin abrir la consola.
//!
//! Se niega (sin tocar nada) si:
//! * hay archivos modificados o preparados (staged) fuera de esas carpetas: el commit tiene que
//!   llevar sólo datos, y no queremos publicar a medias un cambio de código;
//! * la rama está atrás de la del servidor (después de un `git fetch`): primero hay que traer lo
//!   nuevo ([`actualizar`], `git pull --ff-only`);
//! * la validación encuentra errores (la del editor y, si hay Python, `revisar_datos.py`, la
//!   misma que frena el despliegue en el pipeline);
//! * no hay rama (HEAD suelto) o no hay nada que publicar.
//!
//! Nunca hace `push --force`: si alguien subió algo entre la revisión y el push, el push falla
//! y el commit queda local para reintentar después de actualizar.

use anyhow::{bail, Context, Result};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Ramas que el pipeline despliega a producción (`.github/workflows/servidor.yml`).
pub const RAMAS_QUE_DESPLIEGAN: &[&str] = &["master", "claude/sweet-lovelace-ym0n01"];

/// Resultado de un comando git.
struct Salida {
    ok: bool,
    out: String,
    err: String,
}

/// El repo donde corre el editor.
#[derive(Debug, Clone)]
pub struct Repo {
    pub raiz: PathBuf,
    /// Carpetas publicables, relativas a la raíz con `/` (`datos-editados`, `cliente-editado`).
    pub carpetas: Vec<String>,
}

/// Un archivo cambiado dentro de las carpetas publicables.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ArchivoCambiado {
    pub ruta: String,
    /// `nuevo`, `modificado` o `borrado`.
    pub estado: &'static str,
    /// Líneas agregadas y quitadas (`None` en binarios).
    pub mas: Option<u64>,
    pub menos: Option<u64>,
}

/// Lo que encontró la revisión previa.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Revision {
    pub rama: String,
    pub remoto: String,
    /// Página del repo en GitHub (si el remoto es de GitHub).
    pub web: Option<String>,
    pub archivos: Vec<ArchivoCambiado>,
    /// Commits locales que todavía no están en el servidor (sólo de datos).
    pub adelante: u32,
    /// Falta contar el cambio en [`NOVEDADES`] (o decir que no se nota): si no, el pipeline no despliega.
    pub pide_novedad: bool,
    /// Entre los que faltan subir hay un commit de datos sin novedades: ahí no alcanza con decir que no se nota.
    pub pendiente_sin_contar: bool,
    /// Commits del servidor que faltan acá.
    pub atras: u32,
    /// Archivos modificados o preparados fuera de las carpetas publicables.
    pub ajenos: Vec<String>,
    /// Errores de validación.
    pub errores: Vec<String>,
    pub avisos: Vec<String>,
    /// Por qué no se puede publicar (vacío = se puede).
    pub bloqueos: Vec<String>,
    /// `true` si el bloqueo se arregla con "Traer lo nuevo" ([`actualizar`]).
    pub puede_actualizar: bool,
}

/// Lo que leen los jugadores de cada cambio.
pub const NOVEDADES: &str = "server-rs/web/novedades.md";

/// Las guías que cuentan datos del juego: si un cambio las deja viejas (`revisar_al_dia.py`), se corrigen y
/// se publican con él.
const PRIMEROS_PASOS: &str = "server-rs/crates/ao-client/assets/guia/primeros-pasos.md";
const GUIAS: &str = "server-rs/web/guias/";

/// Una línea para [`NOVEDADES`].
#[derive(Debug, Clone)]
pub struct Novedad {
    /// "30 de diciembre de 2026".
    pub dia: String,
    pub texto: String,
}

impl Novedad {
    pub fn nueva(dia: &str, texto: &str) -> Result<Novedad> {
        let junto = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ");
        let (dia, texto) = (junto(dia), junto(texto));
        let p: Vec<&str> = dia.split(' ').collect();
        let num = |t: &str, max: u32| t.parse::<u32>().is_ok_and(|n| (1..=max).contains(&n));
        let bien = matches!(p[..], [d, "de", m, "de", a] if num(d, 31) && num(a, 9999) && m.chars().all(char::is_alphabetic));
        if !bien {
            bail!("No entiendo la fecha de la novedad: \"{dia}\".");
        }
        if texto.chars().count() < 3 || texto.chars().count() > 400 {
            bail!("La línea para las novedades tiene que tener entre 3 y 400 letras.");
        }
        Ok(Novedad { dia, texto })
    }
}

/// Las novedades con la línea nueva debajo del título de su día (que se crea arriba de todo si falta).
fn con_novedad(antes: &str, x: &Novedad) -> String {
    let (titulo, linea) = (format!("## {}", x.dia), format!("- {}", x.texto));
    let mut l: Vec<&str> = antes.lines().collect();
    if let Some(i) = l.iter().position(|t| t.trim_end() == titulo) {
        let fin = l[i + 1..].iter().position(|t| t.starts_with("## ")).map_or(l.len(), |k| i + 1 + k);
        // De un intento anterior que no llegó a subirse.
        if l[i..fin].contains(&linea.as_str()) {
            return antes.to_string();
        }
        let vacia = l.get(i + 1).is_some_and(|t| t.trim().is_empty());
        l.insert(i + 1 + vacia as usize, &linea);
    } else {
        let i = l.iter().position(|t| t.starts_with("## ")).unwrap_or(l.len());
        l.splice(i..i, [titulo.as_str(), "", linea.as_str(), ""]);
    }
    l.join("\n") + "\n"
}

/// Lo que devuelve un publicado exitoso.
#[derive(Debug, Clone, Serialize)]
pub struct Publicado {
    pub commit: String,
    pub rama: String,
    pub archivos: usize,
    /// El commit en GitHub (muestra el estado del pipeline).
    pub url_commit: Option<String>,
    /// Ejecuciones del pipeline de la rama.
    pub url_actions: Option<String>,
    pub despliega: bool,
}

/// Validación de los datos: errores (frenan) y avisos.
#[derive(Debug, Clone, Default)]
pub struct Validacion {
    pub errores: Vec<String>,
    pub avisos: Vec<String>,
}

impl Repo {
    /// Busca la raíz del repo git que contiene `dentro` y arma las carpetas publicables (las
    /// que estén dentro del repo).
    pub fn abrir(dentro: &Path, carpetas: &[&Path]) -> Result<Repo> {
        let s = git_en(dentro, &["rev-parse", "--show-toplevel"])?;
        if !s.ok {
            bail!(
                "{} no está dentro de un repositorio git (clon del repo): no se puede publicar \
                 desde acá",
                dentro.display()
            );
        }
        let raiz = PathBuf::from(s.out.trim());
        let raiz_c = raiz.canonicalize().unwrap_or_else(|_| raiz.clone());
        let mut out = Vec::new();
        for c in carpetas {
            // La carpeta puede no existir todavía (cliente-editado/): se canoniza el padre.
            let abs = match c.canonicalize() {
                Ok(p) => p,
                Err(_) => match (c.parent().and_then(|p| p.canonicalize().ok()), c.file_name()) {
                    (Some(p), Some(n)) => p.join(n),
                    _ => continue,
                },
            };
            if let Ok(rel) = abs.strip_prefix(&raiz_c) {
                let rel = rel.to_string_lossy().replace('\\', "/");
                if !rel.is_empty() && !out.contains(&rel) {
                    out.push(rel);
                }
            }
        }
        if out.is_empty() {
            bail!(
                "las carpetas de salida no están dentro del repo {}: no se puede publicar",
                raiz.display()
            );
        }
        Ok(Repo {
            raiz,
            carpetas: out,
        })
    }

    fn git(&self, args: &[&str]) -> Result<Salida> {
        git_en(&self.raiz, args)
    }

    fn git_ok(&self, args: &[&str]) -> Result<String> {
        let s = self.git(args)?;
        if !s.ok {
            bail!("git {}: {}", args.join(" "), primera_linea(&s.err, &s.out));
        }
        Ok(s.out)
    }

    fn es_nuestro(&self, ruta: &str) -> bool {
        ruta == NOVEDADES || ruta == PRIMEROS_PASOS || ruta.starts_with(GUIAS) || self.es_dato(ruta)
    }

    fn es_dato(&self, ruta: &str) -> bool {
        self.carpetas.iter().any(|c| ruta == c || ruta.starts_with(&format!("{c}/")))
    }

    fn rama(&self) -> Result<String> {
        let s = self.git(&["symbolic-ref", "--short", "-q", "HEAD"])?;
        if !s.ok || s.out.trim().is_empty() {
            bail!("el repo no está en ninguna rama (HEAD suelto): cambiá a la rama del servidor");
        }
        Ok(s.out.trim().to_string())
    }

    fn remoto(&self, rama: &str) -> String {
        self.git(&["config", "--get", &format!("branch.{rama}.remote")])
            .ok()
            .filter(|s| s.ok && !s.out.trim().is_empty())
            .map(|s| s.out.trim().to_string())
            .unwrap_or_else(|| "origin".into())
    }

    fn web(&self, remoto: &str) -> Option<String> {
        let s = self.git(&["remote", "get-url", remoto]).ok()?;
        web_de_remoto(s.out.trim())
    }

    /// Archivos cambiados (nuestros y ajenos) según `git status`.
    fn cambios(&self) -> Result<(Vec<ArchivoCambiado>, Vec<String>, usize)> {
        let out = self.git_ok(&["status", "--porcelain=v1", "-z", "--untracked-files=all"])?;
        let mut nuestros = Vec::new();
        let mut ajenos = Vec::new();
        let mut sin_seguir_ajenos = 0;
        let mut partes = out.split('\0').filter(|p| !p.is_empty());
        while let Some(p) = partes.next() {
            if p.len() < 4 {
                continue;
            }
            let (xy, ruta) = (&p[..2], &p[3..]);
            let mut rutas = vec![ruta.to_string()];
            if xy.starts_with('R') || xy.starts_with('C') {
                if let Some(orig) = partes.next() {
                    rutas.push(orig.to_string());
                }
            }
            let todas_nuestras = rutas.iter().all(|r| self.es_nuestro(r));
            if xy == "??" {
                if todas_nuestras {
                    nuestros.push(ArchivoCambiado {
                        ruta: ruta.to_string(),
                        estado: "nuevo",
                        mas: lineas_de(&self.raiz.join(ruta)),
                        menos: Some(0),
                    });
                } else {
                    sin_seguir_ajenos += 1;
                }
                continue;
            }
            if !todas_nuestras {
                ajenos.extend(rutas.into_iter().filter(|r| !self.es_nuestro(r)));
                continue;
            }
            let estado = if xy.contains('D') {
                "borrado"
            } else if xy.contains('A') {
                "nuevo"
            } else {
                "modificado"
            };
            nuestros.push(ArchivoCambiado {
                ruta: ruta.to_string(),
                estado,
                mas: None,
                menos: None,
            });
        }
        // Líneas +/- de los que git ya conoce.
        if self.git(&["rev-parse", "--verify", "-q", "HEAD"])?.ok {
            let mut args = vec!["diff", "HEAD", "--numstat", "-z", "--no-renames", "--"];
            args.extend(self.carpetas.iter().map(String::as_str));
            if let Ok(s) = self.git(&args) {
                for reg in s.out.split('\0') {
                    let mut c = reg.splitn(3, '\t');
                    let (Some(a), Some(b), Some(r)) = (c.next(), c.next(), c.next()) else {
                        continue;
                    };
                    if let Some(x) = nuestros.iter_mut().find(|x| x.ruta == r) {
                        x.mas = a.parse().ok();
                        x.menos = b.parse().ok();
                    }
                }
            }
        }
        nuestros.sort_by(|a, b| a.ruta.cmp(&b.ruta));
        ajenos.sort();
        ajenos.dedup();
        Ok((nuestros, ajenos, sin_seguir_ajenos))
    }

    /// Commits de diferencia con la rama del servidor: (adelante, atrás). `None` si la rama
    /// todavía no existe en el servidor.
    fn diferencia(&self, remoto: &str, rama: &str) -> Result<Option<(u32, u32)>> {
        let refr = format!("refs/remotes/{remoto}/{rama}");
        if !self.git(&["rev-parse", "--verify", "-q", &refr])?.ok {
            return Ok(None);
        }
        let out = self.git_ok(&["rev-list", "--left-right", "--count", &format!("HEAD...{refr}")])?;
        let mut n = out.split_whitespace().map(|x| x.parse::<u32>().unwrap_or(0));
        Ok(Some((n.next().unwrap_or(0), n.next().unwrap_or(0))))
    }

    /// Archivos que tocan los commits locales que no están en el servidor.
    fn tocados_por_commits_locales(&self, remoto: &str, rama: &str) -> Result<Vec<String>> {
        let out = self.git_ok(&[
            "diff",
            "--name-only",
            "-z",
            "--no-renames",
            &format!("refs/remotes/{remoto}/{rama}...HEAD"),
        ])?;
        Ok(out.split('\0').filter(|x| !x.is_empty()).map(String::from).collect())
    }

    /// Lo mismo que mira el pipeline (`revisar_al_dia.py --rango`): un commit sin subir que toca los datos, sin
    /// línea en las novedades ni la marca de que no se nota.
    fn pendientes_sin_contar(&self, remoto: &str, rama: &str) -> Result<bool> {
        if self.tocados_por_commits_locales(remoto, rama)?.iter().any(|t| t == NOVEDADES) {
            return Ok(false);
        }
        let mut args = vec!["log".to_string(), "--no-merges".into(), "--format=%B%x00".into(), format!("refs/remotes/{remoto}/{rama}..HEAD"), "--".into()];
        args.extend(self.carpetas.iter().cloned());
        let out = self.git_ok(&args.iter().map(String::as_str).collect::<Vec<_>>())?;
        Ok(out.split('\0').any(|m| !m.trim().is_empty() && !m.contains("[sin novedades]")))
    }

    /// Revisa todo lo que hace falta para publicar. `fetch = false` sólo en tests sin remoto.
    pub fn revisar(
        &self,
        fetch: bool,
        validar: &dyn Fn(&[ArchivoCambiado]) -> Validacion,
    ) -> Result<Revision> {
        let mut r = Revision::default();
        let rama = match self.rama() {
            Ok(x) => x,
            Err(e) => {
                r.bloqueos.push(format!("{e:#}"));
                return Ok(r);
            }
        };
        r.remoto = self.remoto(&rama);
        r.web = self.web(&r.remoto);
        r.rama = rama.clone();
        let (archivos, ajenos, sin_seguir) = self.cambios()?;
        r.archivos = archivos;
        r.ajenos = ajenos;
        if !r.ajenos.is_empty() {
            r.bloqueos.push(format!(
                "Hay {} archivo(s) modificados fuera de {} ({}). El botón sólo publica datos: \
                 subí o descartá esos cambios con git (o GitHub Desktop) antes de publicar.",
                r.ajenos.len(),
                self.carpetas.join(" y "),
                resumen_lista(&r.ajenos)
            ));
        }
        if sin_seguir > 0 {
            r.avisos.push(format!(
                "Hay {sin_seguir} archivo(s) nuevos fuera de {} sin agregar a git: no se publican.",
                self.carpetas.join(" y ")
            ));
        }
        if fetch {
            let f = self.git(&["fetch", "--quiet", &r.remoto, &rama])?;
            if !f.ok && !f.err.contains("couldn't find remote ref") {
                r.bloqueos.push(format!(
                    "No pude consultar GitHub (git fetch): {}",
                    primera_linea(&f.err, &f.out)
                ));
            }
        }
        if let Some((adelante, atras)) = self.diferencia(&r.remoto, &rama)? {
            r.adelante = adelante;
            r.atras = atras;
            if atras > 0 {
                r.puede_actualizar = true;
                r.bloqueos.push(format!(
                    "Tu copia está atrasada: hay {atras} cambio(s) en GitHub que no tenés. \
                     Traelos primero (botón \"Traer lo nuevo\", que hace git pull)."
                ));
            }
            if adelante > 0 {
                let tocados = self.tocados_por_commits_locales(&r.remoto, &rama)?;
                let otros: Vec<String> =
                    tocados.into_iter().filter(|t| !self.es_nuestro(t)).collect();
                if !otros.is_empty() {
                    r.bloqueos.push(format!(
                        "Tenés {adelante} commit(s) sin subir que cambian archivos fuera de {} \
                         ({}). Subilos con git: el botón sólo publica datos.",
                        self.carpetas.join(" y "),
                        resumen_lista(&otros)
                    ));
                }
            }
        }
        let contado = r.archivos.iter().any(|a| a.ruta == NOVEDADES);
        r.pendiente_sin_contar = r.adelante > 0 && !contado && self.pendientes_sin_contar(&r.remoto, &rama)?;
        r.pide_novedad = !contado && (r.pendiente_sin_contar || r.archivos.iter().any(|a| self.es_dato(&a.ruta)));
        if r.archivos.is_empty() && r.adelante == 0 {
            r.bloqueos.push("No hay cambios para publicar.".into());
        }
        if !RAMAS_QUE_DESPLIEGAN.contains(&rama.as_str()) {
            r.avisos.push(format!(
                "La rama {rama} no se despliega sola: el pipeline sólo despliega {}.",
                RAMAS_QUE_DESPLIEGAN.join(" y ")
            ));
        }
        if !r.archivos.is_empty() {
            let v = validar(&r.archivos);
            r.errores = v.errores;
            r.avisos.extend(v.avisos);
            if !r.errores.is_empty() {
                r.bloqueos.push(format!(
                    "La validación encontró {} error(es): corregilos antes de publicar (el \
                     pipeline también los frenaría).",
                    r.errores.len()
                ));
            }
        }
        Ok(r)
    }

    /// Commit de las carpetas publicables y push a la rama actual. Revisa todo otra vez antes. El pipeline no
    /// despliega un cambio de datos sin su línea en las novedades: `novedad` la agrega; sin ella, el commit
    /// dice que no se nota jugando (D-560).
    pub fn publicar(
        &self,
        mensaje: &str,
        novedad: Option<&Novedad>,
        fetch: bool,
        validar: &dyn Fn(&[ArchivoCambiado]) -> Validacion,
    ) -> Result<Publicado> {
        let mensaje = mensaje.split_whitespace().collect::<Vec<_>>().join(" ");
        if mensaje.chars().count() < 3 {
            bail!("Escribí un mensaje corto que diga qué cambiaste (por ejemplo: \"Más vida a los dragones\").");
        }
        if mensaje.chars().count() > 200 {
            bail!("El mensaje es muy largo (máximo 200 caracteres).");
        }
        let r = self.revisar(fetch, validar)?;
        if !r.bloqueos.is_empty() {
            bail!("No se publicó: {}", r.bloqueos.join(" "));
        }
        if r.pendiente_sin_contar && novedad.is_none() {
            bail!("No se publicó: hay un commit sin subir que no cuenta el cambio en las novedades, y así no se despliega. Escribí la línea para los jugadores.");
        }
        let n = r.archivos.len();
        if n > 0 || (novedad.is_some() && r.pide_novedad) {
            if let Some(x) = novedad {
                let p = self.raiz.join(NOVEDADES);
                let antes = std::fs::read_to_string(&p).with_context(|| format!("no pude leer {NOVEDADES}"))?;
                std::fs::write(&p, con_novedad(&antes, x)).with_context(|| format!("no pude escribir {NOVEDADES}"))?;
            }
            let contado = novedad.is_some() || r.archivos.iter().any(|a| a.ruta == NOVEDADES);
            let mut add = vec!["add", "-A", "--"];
            add.extend(r.archivos.iter().map(|a| a.ruta.as_str()).filter(|a| !self.es_dato(a)));
            if novedad.is_some() {
                add.push(NOVEDADES);
            }
            let existentes: Vec<&str> = self
                .carpetas
                .iter()
                .filter(|c| self.raiz.join(c).exists() || r.archivos.iter().any(|a| a.ruta.starts_with(c.as_str())))
                .map(String::as_str)
                .collect();
            add.extend(existentes);
            self.git_ok(&add)?;
            // Defensa: lo preparado tiene que ser sólo de las carpetas publicables.
            let prep = self.git_ok(&["diff", "--cached", "--name-only", "-z", "--no-renames"])?;
            let ajenos: Vec<&str> = prep
                .split('\0')
                .filter(|x| !x.is_empty() && !self.es_nuestro(x))
                .collect();
            if !ajenos.is_empty() {
                bail!(
                    "No se publicó: quedaron preparados archivos ajenos ({}).",
                    ajenos.join(", ")
                );
            }
            let sin = if contado { "" } else { " [sin novedades]" };
            let texto = format!("{mensaje}{sin}\n\nPublicado con el editor de datos (botón Publicar).");
            self.git_ok(&["commit", "-q", "-m", &texto])?;
        }
        let commit = self.git_ok(&["rev-parse", "HEAD"])?.trim().to_string();
        let push = self.git(&["push", &r.remoto, &format!("HEAD:refs/heads/{}", r.rama)])?;
        if !push.ok {
            bail!(
                "Se hizo el commit {} pero el push falló: {}. El commit quedó en tu PC; \
                 volvé a tocar Publicar (si dice que estás atrasado, primero \"Traer lo nuevo\").",
                &commit[..commit.len().min(7)],
                primera_linea(&push.err, &push.out)
            );
        }
        Ok(Publicado {
            url_commit: r.web.as_ref().map(|w| format!("{w}/commit/{commit}")),
            url_actions: r.web.as_ref().map(|w| {
                format!("{w}/actions?query=branch%3A{}", r.rama.replace('/', "%2F"))
            }),
            despliega: RAMAS_QUE_DESPLIEGAN.contains(&r.rama.as_str()),
            commit,
            rama: r.rama,
            archivos: n,
        })
    }

    /// `git pull --ff-only --autostash`: trae lo nuevo de la rama sin mezclas raras (si no se
    /// puede avanzar directo, falla y no toca nada).
    pub fn actualizar(&self) -> Result<String> {
        let rama = self.rama()?;
        let remoto = self.remoto(&rama);
        let s = self.git(&["pull", "--ff-only", "--autostash", "--quiet", &remoto, &rama])?;
        if !s.ok {
            bail!(
                "No se pudo traer lo nuevo (git pull): {}. Resolvelo con git o GitHub Desktop.",
                primera_linea(&s.err, &s.out)
            );
        }
        Ok(format!("Listo: tu copia está al día con {remoto}/{rama}."))
    }
}

fn git_en(dir: &Path, args: &[&str]) -> Result<Salida> {
    let o = Command::new("git")
        .args(args)
        .current_dir(dir)
        // Nunca quedarse esperando una contraseña en la consola (el administrador de
        // credenciales de Git para Windows sigue funcionando: abre su propia ventana).
        .env("GIT_TERMINAL_PROMPT", "0")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .output()
        .context("no se pudo ejecutar git: ¿está instalado Git (git-scm.com) y en el PATH?")?;
    Ok(Salida {
        ok: o.status.success(),
        out: String::from_utf8_lossy(&o.stdout).into_owned(),
        err: String::from_utf8_lossy(&o.stderr).into_owned(),
    })
}

fn primera_linea(err: &str, out: &str) -> String {
    let t = if err.trim().is_empty() { out } else { err };
    let l: Vec<&str> = t.lines().map(str::trim).filter(|l| !l.is_empty()).take(3).collect();
    if l.is_empty() {
        "error desconocido".into()
    } else {
        l.join(" / ")
    }
}

fn resumen_lista(v: &[String]) -> String {
    let mut s = v.iter().take(5).cloned().collect::<Vec<_>>().join(", ");
    if v.len() > 5 {
        s.push_str(&format!(" y {} más", v.len() - 5));
    }
    s
}

/// Líneas de un archivo de texto nuevo (`None` si parece binario o no se puede leer).
fn lineas_de(p: &Path) -> Option<u64> {
    let b = std::fs::read(p).ok()?;
    if b.contains(&0) && !b.starts_with(&[0xFF, 0xFE]) {
        return None;
    }
    Some(b.iter().filter(|&&c| c == b'\n').count() as u64)
}

/// `https://github.com/dueño/repo` a partir de la URL del remoto (https o ssh).
pub fn web_de_remoto(url: &str) -> Option<String> {
    let u = url.trim().trim_end_matches('/');
    let resto = if let Some(r) = u.strip_prefix("git@github.com:") {
        r.to_string()
    } else {
        let sin_esquema = u
            .strip_prefix("https://")
            .or_else(|| u.strip_prefix("http://"))
            .or_else(|| u.strip_prefix("ssh://"))?;
        // Saca usuario/credenciales (`usuario:token@github.com/...`).
        let sin_usuario = sin_esquema.rsplit_once('@').map(|(_, h)| h).unwrap_or(sin_esquema);
        sin_usuario.strip_prefix("github.com/")?.to_string()
    };
    let resto = resto.trim_end_matches(".git");
    let mut partes = resto.split('/');
    let (Some(d), Some(r), None) = (partes.next(), partes.next(), partes.next()) else {
        return None;
    };
    let ok = |s: &str| {
        !s.is_empty()
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    };
    (ok(d) && ok(r)).then(|| format!("https://github.com/{d}/{r}"))
}

/// Corre `server-rs/tools/revisar_datos.py` (la revisión que frena el despliegue en el
/// pipeline) si hay Python. `None` si no se pudo correr.
pub fn revisar_con_python(raiz: &Path) -> Option<std::result::Result<String, String>> {
    correr_python(raiz, "revisar_datos.py", true)
}

/// Lo que las guías cuentan y quedó viejo con los datos de ahora (`revisar_al_dia.py`, que también corre el
/// pipeline). Sin Python, nada.
pub fn revisar_al_dia(raiz: &Path) -> Vec<String> {
    let Some(Err(salida)) = correr_python(raiz, "revisar_al_dia.py", false) else { return Vec::new() };
    let viejo = |l: &str| l.strip_prefix("viejo: ").map(|t| format!("Una guía quedó vieja: {t}"));
    salida.lines().filter_map(viejo).collect()
}

fn correr_python(raiz: &Path, herramienta: &str, con_raiz: bool) -> Option<std::result::Result<String, String>> {
    let script = raiz.join("server-rs/tools").join(herramienta);
    if !script.exists() {
        return None;
    }
    let candidatos: &[&[&str]] = &[&["python3"], &["python"], &["py", "-3"]];
    for c in candidatos {
        let prueba = Command::new(c[0]).args(&c[1..]).arg("--version").output();
        if !matches!(&prueba, Ok(o) if o.status.success()) {
            continue;
        }
        let o = Command::new(c[0])
            .args(&c[1..])
            .arg(&script)
            .args(con_raiz.then_some(raiz))
            .env("PYTHONUTF8", "1")
            .env("PYTHONIOENCODING", "utf-8")
            .current_dir(raiz)
            .output()
            .ok()?;
        let texto = String::from_utf8_lossy(&o.stdout).into_owned()
            + &String::from_utf8_lossy(&o.stderr);
        return Some(if o.status.success() { Ok(texto) } else { Err(texto) });
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn novedad_en_su_dia() {
        let x = Novedad::nueva("30 de diciembre de 2026", " Los dragones  tienen más vida. ").unwrap();
        let viejo = "# Novedades\n\nLo último.\n\n## 29 de diciembre de 2026\n\n- Otra cosa.\n";
        let con = con_novedad(viejo, &x);
        assert_eq!(con, "# Novedades\n\nLo último.\n\n## 30 de diciembre de 2026\n\n- Los dragones tienen más vida.\n\n## 29 de diciembre de 2026\n\n- Otra cosa.\n");
        assert_eq!(con_novedad(&con, &x), con, "un reintento no la repite");
        let y = Novedad::nueva("30 de diciembre de 2026", "Y las arañas menos.").unwrap();
        assert!(con_novedad(&con, &y).contains("2026\n\n- Y las arañas menos.\n- Los dragones tienen más vida.\n\n## 29"));
        for (dia, t) in [("30/12/2026", "Los dragones."), ("40 de enero de 2026", "Los dragones."), ("1 de enero de 2026", "a"), ("", "Los dragones.")] {
            assert!(Novedad::nueva(dia, t).is_err(), "{dia} {t}");
        }
    }

    #[test]
    fn url_de_github() {
        let w = Some("https://github.com/Due-no/Cover.AO".to_string());
        assert_eq!(web_de_remoto("https://github.com/Due-no/Cover.AO.git"), w);
        assert_eq!(web_de_remoto("https://github.com/Due-no/Cover.AO"), w);
        assert_eq!(web_de_remoto("git@github.com:Due-no/Cover.AO.git"), w);
        assert_eq!(web_de_remoto("ssh://git@github.com/Due-no/Cover.AO.git"), w);
        assert_eq!(web_de_remoto("https://usuario:tok@github.com/Due-no/Cover.AO.git"), w);
        assert_eq!(web_de_remoto("https://gitlab.com/a/b.git"), None);
        assert_eq!(web_de_remoto("/home/x/remoto.git"), None);
    }
}

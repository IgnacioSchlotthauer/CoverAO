//! D-449: botón "Publicar" (guardas, con repos git temporales) y editor de personajes (ida y
//! vuelta de un charfile con `ao-data`).

use ao_data::charfile::CharFile;
use ao_dateditor::personajes::{self, Catalogo};
use ao_dateditor::publicar::{ArchivoCambiado, Novedad, Repo, Validacion};
use std::path::{Path, PathBuf};
use std::process::Command;

fn tmp(nombre: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("coverao-herr-{nombre}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn git(dir: &Path, args: &[&str]) -> String {
    let o = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .output()
        .unwrap();
    assert!(
        o.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    String::from_utf8_lossy(&o.stdout).trim().to_string()
}

fn configurar(dir: &Path) {
    git(dir, &["config", "user.name", "Prueba"]);
    git(dir, &["config", "user.email", "prueba@example.com"]);
    git(dir, &["config", "commit.gpgsign", "false"]);
}

/// Remoto pelado + clon con un commit inicial en `master` ya subido.
fn repos(nombre: &str) -> (PathBuf, PathBuf) {
    let base = tmp(nombre);
    let remoto = base.join("remoto.git");
    git(&base, &["init", "-q", "--bare", "-b", "master", remoto.to_str().unwrap()]);
    let clon = base.join("clon");
    git(&base, &["clone", "-q", remoto.to_str().unwrap(), clon.to_str().unwrap()]);
    configurar(&clon);
    git(&clon, &["checkout", "-q", "-b", "master"]);
    std::fs::write(clon.join("README.md"), "repo\n").unwrap();
    std::fs::create_dir_all(clon.join("datos-editados/Dat")).unwrap();
    std::fs::write(clon.join("datos-editados/Dat/NPCs.dat"), "[NPC1]\nName=Uno\n").unwrap();
    git(&clon, &["add", "-A"]);
    git(&clon, &["commit", "-q", "-m", "inicial"]);
    git(&clon, &["push", "-q", "-u", "origin", "master"]);
    (base, clon)
}

fn abrir(clon: &Path) -> Repo {
    Repo::abrir(clon, &[&clon.join("datos-editados"), &clon.join("cliente-editado")]).unwrap()
}

fn sin_errores(_: &[ArchivoCambiado]) -> Validacion {
    Validacion::default()
}

#[test]
fn publicar_guardas_y_push() {
    let (base, clon) = repos("pub");
    let r = abrir(&clon);
    assert_eq!(r.carpetas, ["datos-editados", "cliente-editado"]);

    // Nada para publicar.
    let rev = r.revisar(true, &sin_errores).unwrap();
    assert_eq!(rev.rama, "master");
    assert!(rev.bloqueos.iter().any(|b| b.contains("No hay cambios")), "{rev:?}");
    assert!(r.publicar("Nada", None, true, &sin_errores).is_err());

    // Un cambio de datos y otro fuera de las carpetas (README): se niega y no hace commit.
    std::fs::write(clon.join("datos-editados/Dat/NPCs.dat"), "[NPC1]\nName=Uno bis\nMaxHP=10\n").unwrap();
    std::fs::write(clon.join("README.md"), "repo cambiado\n").unwrap();
    let head0 = git(&clon, &["rev-parse", "HEAD"]);
    let rev = r.revisar(true, &sin_errores).unwrap();
    assert_eq!(rev.ajenos, ["README.md"]);
    assert_eq!(rev.archivos.len(), 1);
    assert_eq!(rev.archivos[0].ruta, "datos-editados/Dat/NPCs.dat");
    assert_eq!(rev.archivos[0].estado, "modificado");
    assert_eq!((rev.archivos[0].mas, rev.archivos[0].menos), (Some(2), Some(1)));
    let e = r.publicar("Más vida", None, true, &sin_errores).unwrap_err().to_string();
    assert!(e.contains("fuera de"), "{e}");
    assert_eq!(git(&clon, &["rev-parse", "HEAD"]), head0);

    // Preparado (staged) fuera de las carpetas: también se niega.
    git(&clon, &["add", "README.md"]);
    assert!(r.publicar("Más vida", None, true, &sin_errores).is_err());
    git(&clon, &["reset", "-q", "README.md"]);
    git(&clon, &["checkout", "-q", "--", "README.md"]);

    // Errores de validación: se niega.
    let con_error = |_: &[ArchivoCambiado]| Validacion {
        errores: vec!["NPCs.dat [NPC1] MaxHP: mal".into()],
        avisos: vec![],
    };
    let rev = r.revisar(true, &con_error).unwrap();
    assert_eq!(rev.errores.len(), 1);
    assert!(!rev.bloqueos.is_empty());
    assert!(r.publicar("Más vida", None, true, &con_error).is_err());
    assert_eq!(git(&clon, &["rev-parse", "HEAD"]), head0);

    // Mensaje vacío: se niega.
    assert!(r.publicar("  ", None, true, &sin_errores).is_err());

    // Otro sube algo mientras tanto: la copia queda atrás y se niega hasta traerlo.
    let otro = base.join("otro");
    git(&base, &["clone", "-q", base.join("remoto.git").to_str().unwrap(), otro.to_str().unwrap()]);
    configurar(&otro);
    std::fs::write(otro.join("OTRO.md"), "x\n").unwrap();
    git(&otro, &["add", "-A"]);
    git(&otro, &["commit", "-q", "-m", "otro"]);
    git(&otro, &["push", "-q", "origin", "master"]);
    let rev = r.revisar(true, &sin_errores).unwrap();
    assert_eq!(rev.atras, 1);
    assert!(rev.puede_actualizar);
    let e = r.publicar("Más vida", None, true, &sin_errores).unwrap_err().to_string();
    assert!(e.contains("atrasada"), "{e}");
    assert_eq!(git(&clon, &["rev-parse", "HEAD"]), head0);
    r.actualizar().unwrap();
    assert!(clon.join("OTRO.md").exists());
    // El cambio de datos sigue ahí después de traer lo nuevo (autostash).
    assert!(std::fs::read_to_string(clon.join("datos-editados/Dat/NPCs.dat")).unwrap().contains("bis"));

    // Un archivo nuevo sin seguimiento fuera de las carpetas sólo avisa y no viaja.
    std::fs::write(clon.join("notas.txt"), "mías\n").unwrap();
    std::fs::create_dir_all(clon.join("cliente-editado")).unwrap();
    std::fs::write(clon.join("cliente-editado/graficos-nuevos.txt"), "1\n").unwrap();
    let rev = r.revisar(true, &sin_errores).unwrap();
    assert!(rev.bloqueos.is_empty(), "{rev:?}");
    assert!(rev.avisos.iter().any(|a| a.contains("sin agregar")));
    assert_eq!(rev.archivos.len(), 2);
    let p = r.publicar("Más vida a los NPC", None, true, &sin_errores).unwrap();
    assert_eq!(p.rama, "master");
    assert_eq!(p.archivos, 2);
    assert!(p.despliega);
    assert_eq!(p.url_commit, None); // remoto local, no de GitHub
    // El remoto tiene el commit, con sólo las carpetas de datos.
    let remoto = base.join("remoto.git");
    assert_eq!(git(&remoto, &["rev-parse", "master"]), p.commit);
    let tocados = git(&remoto, &["show", "--name-only", "--format=%s", "master"]);
    let mut l = tocados.lines().filter(|x| !x.is_empty());
    assert_eq!(l.next(), Some("Más vida a los NPC [sin novedades]"));
    let resto: Vec<&str> = l.collect();
    assert_eq!(resto, ["cliente-editado/graficos-nuevos.txt", "datos-editados/Dat/NPCs.dat"]);
    assert!(clon.join("notas.txt").exists());

    // HEAD suelto: se niega.
    git(&clon, &["checkout", "-q", "--detach"]);
    let rev = r.revisar(false, &sin_errores).unwrap();
    assert!(rev.bloqueos.iter().any(|b| b.contains("HEAD suelto")));
    let _ = std::fs::remove_dir_all(&base);
}

/// D-648: el pipeline no despliega un cambio de datos sin novedades: el botón agrega la línea, o dice en el
/// commit que no se nota. Los respaldos del editor no se suben.
#[test]
fn publicar_lleva_novedades() {
    let (base, clon) = repos("nov");
    let remoto = base.join("remoto.git");
    let nov = clon.join(ao_dateditor::publicar::NOVEDADES);
    std::fs::create_dir_all(nov.parent().unwrap()).unwrap();
    std::fs::write(&nov, "# Novedades\n\n## 29 de diciembre de 2026\n\n- Algo.\n").unwrap();
    std::fs::copy(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../.gitignore"), clon.join(".gitignore")).unwrap();
    git(&clon, &["add", "-A"]);
    git(&clon, &["commit", "-q", "-m", "novedades"]);
    git(&clon, &["push", "-q"]);
    let r = abrir(&clon);

    std::fs::write(clon.join("datos-editados/Dat/NPCs.dat"), "[NPC1]\nName=Uno bis\n").unwrap();
    for f in ["datos-editados/Dat/NPCs.dat.bak", "datos-editados/Dat/NPCs.dat.editor-tmp", "datos-editados/Server.ini.bak"] {
        std::fs::write(clon.join(f), "viejo\n").unwrap();
    }
    assert_eq!(r.revisar(true, &sin_errores).unwrap().archivos.len(), 1);
    let x = Novedad::nueva("30 de diciembre de 2026", "Uno cambió de nombre.").unwrap();
    r.publicar("Nombre de Uno", Some(&x), true, &sin_errores).unwrap();
    assert_eq!(git(&remoto, &["show", "--name-only", "--format=%s", "master"]), "Nombre de Uno\n\ndatos-editados/Dat/NPCs.dat\nserver-rs/web/novedades.md");
    assert!(git(&remoto, &["show", "master:server-rs/web/novedades.md"]).contains("## 30 de diciembre de 2026\n\n- Uno cambió de nombre."));

    std::fs::write(clon.join("datos-editados/Dat/NPCs.dat"), "[NPC1]\nName=Uno ter\n").unwrap();
    r.publicar("Otra vez", None, true, &sin_errores).unwrap();
    assert!(git(&remoto, &["log", "-1", "--format=%B", "master"]).contains("[sin novedades]"));

    // Un commit hecho a mano sin contarlo: el pipeline lo frenaría, así que pide la línea y la sube aparte.
    std::fs::write(clon.join("datos-editados/Dat/NPCs.dat"), "[NPC1]\nName=Cuatro\n").unwrap();
    git(&clon, &["commit", "-q", "-a", "-m", "Balance"]);
    let rev = r.revisar(true, &sin_errores).unwrap();
    assert!(rev.pide_novedad && rev.pendiente_sin_contar && rev.archivos.is_empty() && rev.bloqueos.is_empty(), "{rev:?}");
    let e = r.publicar("Balance", None, true, &sin_errores).unwrap_err().to_string();
    assert!(e.contains("no cuenta el cambio"), "{e}");
    let x = Novedad::nueva("30 de diciembre de 2026", "Uno es Cuatro.").unwrap();
    r.publicar("Balance", Some(&x), true, &sin_errores).unwrap();
    assert_eq!(git(&remoto, &["show", "--name-only", "--format=%s", "master"]), "Balance\n\nserver-rs/web/novedades.md");

    // La guía que quedó vieja con el cambio va junta.
    let guia = clon.join("server-rs/web/guias/jefes.md");
    std::fs::create_dir_all(guia.parent().unwrap()).unwrap();
    std::fs::write(&guia, "Cuatro.\n").unwrap();
    git(&clon, &["add", "-A"]);
    git(&clon, &["commit", "-q", "-m", "guía [sin novedades]"]);
    std::fs::write(&guia, "Cinco.\n").unwrap();
    std::fs::write(clon.join("datos-editados/Dat/NPCs.dat"), "[NPC1]\nName=Cinco\n").unwrap();
    let rev = r.revisar(true, &sin_errores).unwrap();
    assert!(rev.bloqueos.is_empty() && rev.pide_novedad && !rev.pendiente_sin_contar, "{rev:?}");
    r.publicar("Cinco", None, true, &sin_errores).unwrap();
    assert_eq!(git(&remoto, &["show", "--name-only", "--format=", "master"]), "datos-editados/Dat/NPCs.dat\nserver-rs/web/guias/jefes.md");
    let _ = std::fs::remove_dir_all(&base);
}

/// Un commit de datos que quedó sin subir (push fallido) se puede publicar después; uno que
/// toca otros archivos, no.
#[test]
fn publicar_commits_pendientes() {
    let (base, clon) = repos("pend");
    let r = abrir(&clon);
    std::fs::write(clon.join("datos-editados/Dat/NPCs.dat"), "[NPC1]\nName=Dos\n").unwrap();
    git(&clon, &["commit", "-q", "-am", "local de datos [sin novedades]"]);
    let rev = r.revisar(true, &sin_errores).unwrap();
    assert_eq!(rev.adelante, 1);
    assert!(rev.bloqueos.is_empty(), "{rev:?}");
    let p = r.publicar("reintento", None, true, &sin_errores).unwrap();
    assert_eq!(p.archivos, 0);
    assert_eq!(git(&base.join("remoto.git"), &["rev-parse", "master"]), p.commit);

    std::fs::write(clon.join("README.md"), "código\n").unwrap();
    git(&clon, &["commit", "-q", "-am", "local de código"]);
    let rev = r.revisar(true, &sin_errores).unwrap();
    assert!(rev.bloqueos.iter().any(|b| b.contains("README.md")), "{rev:?}");
    assert!(r.publicar("no", None, true, &sin_errores).is_err());
    let _ = std::fs::remove_dir_all(&base);
}

/// Un repo sin git: no se puede publicar.
#[test]
fn publicar_sin_repo() {
    let d = tmp("sinrepo");
    let e = Repo::abrir(&d, &[&d.join("datos-editados")]);
    // Puede que el directorio temporal esté dentro de algún repo; si no, error claro.
    if let Err(e) = e {
        assert!(e.to_string().contains("repositorio"), "{e}");
    }
}

fn charfiles() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Servidor/Charfile")
}

fn copia(nombre: &str) -> PathBuf {
    let d = tmp(nombre);
    std::fs::copy(charfiles().join("ETER.chr"), d.join("ETER.chr")).unwrap();
    d
}

fn todo_existe() -> Catalogo<'static> {
    Catalogo {
        objeto_existe: &|n| n > 0 && n < 2000,
        hechizo_existe: &|n| n > 0 && n < 200,
    }
}

#[test]
fn personaje_ida_y_vuelta() {
    let d = copia("pj");
    let lista = personajes::listar(&d).unwrap();
    assert_eq!(lista.len(), 1);
    assert_eq!((lista[0].nombre.as_str(), lista[0].conectado), ("ETER", false));
    let original = std::fs::read(d.join("ETER.chr")).unwrap();
    let antes = CharFile::load(&d.join("ETER.chr")).unwrap();

    let a = personajes::abrir(&d, "eter").unwrap();
    assert_eq!(a.ficha.nivel, 60);
    assert_eq!(a.ficha.oro, 6136800);
    assert_eq!(a.ficha.inventario.len(), 43);
    assert_eq!(a.ficha.banco.len(), 40);
    assert_eq!(a.ficha.hechizos.len(), 35);
    let mut f = a.ficha.clone();
    f.nivel = 45;
    f.exp = 12345.0;
    f.elu = 99999;
    f.oro = 1_000_000;
    f.banco_oro = 2_500_000;
    f.skills[7] = 55; // Magia
    f.atributos[0] = 18;
    (f.mapa, f.x, f.y) = (34, 50, 60);
    f.hogar = 2;
    f.max_hp = 400;
    f.min_hp = 300;
    f.faccion.insert("Ciudadano".into(), 1);
    f.faccion.insert("Rango".into(), 3);
    // Casilla vacía del 6x6 (30) y otra de las 25 (18) con objetos nuevos.
    f.inventario[29].obj = 38;
    f.inventario[29].cant = 7;
    f.inventario[17].obj = 39;
    f.inventario[17].cant = 1;
    // Cantidad de un objeto equipado (casilla 11: 362, equipado): se puede.
    f.inventario[10].cant = 500;
    // Vaciar uno no equipado (casilla 1).
    f.inventario[0].obj = 0;
    // Bóveda: uno nuevo y otro vaciado.
    f.banco[0].obj = 40;
    f.banco[0].cant = 3;
    f.banco[1].obj = 0;
    f.hechizos[30] = 10;
    f.mascotas[0] = 500;
    f.familiar.insert("Tipo".into(), "93".into());
    f.familiar.insert("Nombre".into(), "Chispa".into());
    f.familiar.insert("Nivel".into(), "3".into());

    let n = personajes::guardar(&d, "ETER", &a.version, &f, &todo_existe()).unwrap();
    assert_eq!(n.ficha.nivel, 45);
    // Lo escrito lo lee ao-data (el mismo lector del servidor) con todos los cambios.
    let c = CharFile::load(&d.join("ETER.chr")).unwrap();
    assert_eq!((c.elv, c.exp, c.elu, c.gld, c.banco), (45, 12345.0, 99999, 1_000_000, 2_500_000));
    assert_eq!(c.skills[7], 55);
    assert_eq!(c.atributos[0], 18);
    assert_eq!((c.pos.map, c.pos.x, c.pos.y), (34, 50, 60));
    assert_eq!(c.hogar, 2);
    assert_eq!((c.max_hp, c.min_hp), (400, 300));
    assert_eq!((c.faccion.ciudadano, c.faccion.rango), (1, 3));
    assert_eq!((c.obj(30).obj_index, c.obj(30).amount, c.obj(30).equipped), (38, 7, 0));
    assert_eq!((c.obj(18).obj_index, c.obj(18).amount), (39, 1));
    assert_eq!((c.obj(11).obj_index, c.obj(11).amount, c.obj(11).equipped), (362, 500, 1));
    assert_eq!(c.obj(1).obj_index, 0);
    // 19 ocupadas - 1 + 2 = 20.
    assert_eq!(c.nro_items, antes.nro_items + 1);
    assert_eq!((c.banco_objs[0].obj_index, c.banco_objs[0].amount), (40, 3));
    assert_eq!(c.banco_objs[1].obj_index, 0);
    assert_eq!(c.banco_nro_items, antes.banco_nro_items);
    assert_eq!(c.hechizos[30], 10);
    assert_eq!((c.mascotas_type[0], c.nro_mascotas), (500, 1));
    // Lo que no se tocó queda igual.
    assert_eq!(c.objs[1], antes.objs[1]);
    assert_eq!(c.weapon_eqp_slot, antes.weapon_eqp_slot);
    assert_eq!((c.head, c.body, c.clase, c.raza), (antes.head, antes.body, antes.clase, antes.raza));
    let texto = vb6compat::ini::ProfileFile::load(&d.join("ETER.chr"));
    assert_eq!(texto.get("INIT", "LastIP1"), "127.0.0.1 - 02/08/2015:16:18:32");
    assert_eq!(texto.get("FAMILIAR", "Tipo"), "93");
    assert_eq!(texto.get("FAMILIAR", "Nombre"), "Chispa");
    assert_eq!(texto.get("INIT", "Logged"), "0");
    // El VB6 lee Obj1..Obj25 de [Inventory]: el formato sigue siendo idx-cant-equipado.
    assert_eq!(texto.get("Inventory", "Obj18"), "39-1-0");
    // .bak con lo que había.
    assert_eq!(std::fs::read(d.join("ETER.chr.bak")).unwrap(), original);

    // Volver a guardar con la versión vieja: el archivo cambió, se niega.
    assert!(personajes::guardar(&d, "ETER", &a.version, &f, &todo_existe()).is_err());

    // Guardar sin cambios con la versión nueva vuelve a dar lo mismo (idempotente).
    let n2 = personajes::guardar(&d, "ETER", &n.version, &n.ficha, &todo_existe()).unwrap();
    assert_eq!(n2.ficha, n.ficha);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn personaje_rechazos() {
    let d = copia("pjno");
    let a = personajes::abrir(&d, "ETER").unwrap();
    let original = std::fs::read(d.join("ETER.chr")).unwrap();
    let g = |f: &personajes::Ficha| personajes::guardar(&d, "ETER", &a.version, f, &todo_existe());

    // Cambiar el objeto de una casilla equipada (2: 1147 equipado).
    let mut f = a.ficha.clone();
    f.inventario[1].obj = 38;
    let e = g(&f).unwrap_err().to_string();
    assert!(e.contains("equipado"), "{e}");
    // Ranuras de equipo (37..43): no se editan.
    let mut f = a.ficha.clone();
    f.inventario[38].obj = 38;
    f.inventario[38].cant = 1;
    assert!(g(&f).unwrap_err().to_string().contains("equipo"));
    // Objeto o hechizo inexistente, oro de más, skill de más, posición fuera del mapa.
    for cambiar in [
        (|f: &mut personajes::Ficha| {
            f.inventario[20].obj = 5000;
            f.inventario[20].cant = 1;
        }) as fn(&mut personajes::Ficha),
        |f| {
            f.inventario[20].obj = 38;
            f.inventario[20].cant = 20000;
        },
        |f| f.hechizos[34] = 999,
        |f| f.oro = 100_000_000,
        |f| f.skills[0] = 101,
        |f| f.x = 0,
        |f| f.nivel = 0,
        |f| {
            f.familiar.insert("Nivel".into(), "muchos".into());
        },
    ] {
        let mut f = a.ficha.clone();
        cambiar(&mut f);
        assert!(g(&f).is_err(), "{f:?}");
    }
    // Nada se escribió.
    assert_eq!(std::fs::read(d.join("ETER.chr")).unwrap(), original);
    assert!(!d.join("ETER.chr.bak").exists());

    // Conectado (Logged=1): se niega.
    let mut p = vb6compat::ini::ProfileFile::load(&d.join("ETER.chr"));
    p.set("INIT", "Logged", Some("1"));
    p.save(&d.join("ETER.chr")).unwrap();
    let a = personajes::abrir(&d, "ETER").unwrap();
    assert!(a.conectado);
    let e = personajes::guardar(&d, "ETER", &a.version, &a.ficha, &todo_existe())
        .unwrap_err()
        .to_string();
    assert!(e.contains("CONECTADO"), "{e}");
    // Nombres con rutas: no.
    assert!(personajes::abrir(&d, "../ETER").is_err());
    assert!(personajes::abrir(&d, "NOEXISTE").is_err());
    let _ = std::fs::remove_dir_all(&d);
}

//! Descarga contra un servidor HTTP falso que corta las conexiones a mitad: se reanuda con
//! `Range` sin volver a bajar lo que ya estaba.

use ao_update::manifiesto::{self, Archivo, Contenido, FORMATO};
use ao_update::{Opciones, Resultado, SigningKey};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

fn tmp(n: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("ao-update-it-{n}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Servidor falso: `archivos` por ruta; corta cada respuesta de `objetos/` después de
/// `corte` bytes de cuerpo (las primeras `cortes` veces). Registra los `Range` pedidos.
struct Falso {
    addr: String,
    rangos: Arc<Mutex<Vec<String>>>,
}

fn falso(archivos: HashMap<String, Vec<u8>>, corte: usize, cortes: usize) -> Falso {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = l.local_addr().unwrap().to_string();
    let rangos = Arc::new(Mutex::new(Vec::new()));
    let r2 = rangos.clone();
    let restantes = Arc::new(Mutex::new(cortes));
    std::thread::spawn(move || {
        for s in l.incoming() {
            let Ok(mut s) = s else { continue };
            let archivos = archivos.clone();
            let rangos = r2.clone();
            let restantes = restantes.clone();
            std::thread::spawn(move || {
                let mut rd = BufReader::new(s.try_clone().unwrap());
                loop {
                    let mut linea = String::new();
                    if rd.read_line(&mut linea).unwrap_or(0) == 0 {
                        return;
                    }
                    let ruta = linea
                        .split(' ')
                        .nth(1)
                        .unwrap_or("/")
                        .trim_start_matches('/')
                        .to_string();
                    let mut desde = 0usize;
                    loop {
                        let mut h = String::new();
                        rd.read_line(&mut h).unwrap();
                        if h.trim().is_empty() {
                            break;
                        }
                        if let Some(v) = h.strip_prefix("Range: bytes=") {
                            rangos.lock().unwrap().push(format!("{ruta} {}", v.trim()));
                            desde = v.trim().trim_end_matches('-').parse().unwrap();
                        }
                    }
                    let Some(datos) = archivos.get(&ruta) else {
                        let _ = s.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
                        continue;
                    };
                    let cuerpo = &datos[desde..];
                    let estado = if desde > 0 {
                        format!(
                            "206 Partial Content\r\nContent-Range: bytes {desde}-{}/{}",
                            datos.len() - 1,
                            datos.len()
                        )
                    } else {
                        "200 OK".to_string()
                    };
                    let cab = format!(
                        "HTTP/1.1 {estado}\r\nContent-Length: {}\r\n\r\n",
                        cuerpo.len()
                    );
                    s.write_all(cab.as_bytes()).unwrap();
                    let cortar = ruta.starts_with("objetos/") && {
                        let mut r = restantes.lock().unwrap();
                        if *r > 0 {
                            *r -= 1;
                            true
                        } else {
                            false
                        }
                    };
                    if cortar {
                        let _ = s.write_all(&cuerpo[..corte.min(cuerpo.len())]);
                        let _ = s.flush();
                        let _ = s.shutdown(std::net::Shutdown::Both);
                        return;
                    }
                    let _ = s.write_all(cuerpo);
                }
            });
        }
    });
    Falso { addr, rangos }
}

fn publicar(sk: &SigningKey, version: u64, archivos: &[(&str, &[u8])]) -> HashMap<String, Vec<u8>> {
    publicar_con_exe(sk, version, archivos, None)
}

fn publicar_con_exe(sk: &SigningKey, version: u64, archivos: &[(&str, &[u8])], exe: Option<&str>) -> HashMap<String, Vec<u8>> {
    let mut m = HashMap::new();
    let mut lista = Vec::new();
    for (ruta, datos) in archivos {
        let sha = ao_update::sha256_bytes(datos);
        m.insert(format!("objetos/{sha}"), datos.to_vec());
        lista.push(Archivo {
            ruta: ruta.to_string(),
            tamano: datos.len() as u64,
            sha256: sha,
        });
    }
    lista.sort_by(|a, b| a.ruta.cmp(&b.ruta));
    let c = Contenido {
        formato: FORMATO,
        version,
        version_texto: format!("v{version}"),
        fecha: "2026-12-11T00:00:00Z".into(),
        ejecutable: exe.map(String::from),
        archivos: lista,
    };
    m.insert(
        "manifiesto.json".into(),
        manifiesto::firmar(&c, sk).unwrap(),
    );
    m
}

#[test]
fn reanuda_descargas_cortadas() {
    let sk = SigningKey::from_bytes(&[1u8; 32]);
    let grande: Vec<u8> = (0..500_000u32).map(|i| (i % 253) as u8).collect();
    let archivos = publicar(
        &sk,
        5,
        &[("Graficos/g.bmp", &grande), ("Init/x.ind", b"chico")],
    );
    // Cada corte deja pasar 100 000 bytes: hacen falta varias reanudaciones.
    let f = falso(archivos, 100_000, 4);
    let dir = tmp("reanuda");
    let mut opc = Opciones::para_carpeta(f.addr.clone(), &dir, sk.verifying_key().to_bytes());
    opc.reintentos = 2; // menos que los cortes: las descargas que avanzan no gastan intentos
    opc.espera_reintento = Duration::from_millis(10);
    let mut maximo = 0.0f32;
    let r = ao_update::actualizar(&opc, &mut |p| {
        if p.fase == ao_update::Fase::Descargando {
            maximo = maximo.max(p.fraccion());
        }
    });
    assert!(
        matches!(r, Resultado::Actualizado { version: 5, .. }),
        "{r:?}"
    );
    assert_eq!(std::fs::read(dir.join("Graficos/g.bmp")).unwrap(), grande);
    assert_eq!(std::fs::read(dir.join("Init/x.ind")).unwrap(), b"chico");
    assert_eq!(maximo, 1.0);
    let rangos = f.rangos.lock().unwrap().clone();
    let sha = ao_update::sha256_bytes(&grande);
    assert!(
        rangos.contains(&format!("objetos/{sha} 100000-"))
            && rangos.contains(&format!("objetos/{sha} 200000-")),
        "rangos: {rangos:?}"
    );
    assert!(!dir.join(ao_update::DIR_PARCHE).exists());
    let _ = std::fs::remove_dir_all(&dir);
}

/// P-209: el programa pasó de llamarse `CoverAO.exe` a `LegionAO.exe`. Quien ya lo tenía recibe el nuevo sobre el
/// que usa (los accesos directos siguen andando) y no le aparece otro al lado.
#[test]
fn el_programa_cambia_de_nombre() {
    let sk = SigningKey::from_bytes(&[4u8; 32]);
    let f = falso(publicar_con_exe(&sk, 9, &[("LegionAO.exe", b"nuevo"), ("Init/x.ind", b"dato")], Some("LegionAO.exe")), 0, 0);
    let dir = tmp("nombre");
    let viejo = dir.join("CoverAO.exe");
    std::fs::write(&viejo, b"viejo").unwrap();
    let mut opc = Opciones::para_carpeta(f.addr.clone(), &dir, sk.verifying_key().to_bytes());
    opc.exe_actual = Some(viejo.clone());
    let r = ao_update::actualizar(&opc, &mut |_| {});
    assert!(matches!(r, Resultado::Actualizado { version: 9, .. }), "{r:?}");
    assert_eq!(std::fs::read(&viejo).unwrap(), b"nuevo");
    assert_eq!(std::fs::read(dir.join("Init/x.ind")).unwrap(), b"dato");
    assert!(!dir.join("LegionAO.exe").exists());
    // La próxima vez no hay nada que bajar.
    let r = ao_update::actualizar(&opc, &mut |_| {});
    assert!(!matches!(r, Resultado::Actualizado { .. }), "{r:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn versiones() {
    let sk = SigningKey::from_bytes(&[2u8; 32]);
    let f = falso(publicar(&sk, 3, &[("a.txt", b"a")]), 0, 0);
    let dir = tmp("versiones");
    let opc = Opciones::para_carpeta(f.addr.clone(), &dir, sk.verifying_key().to_bytes());
    let v = |n: u64| ao_update::VersionLocal {
        version: n,
        version_texto: String::new(),
    };
    // Instalación descomprimida de un ZIP con los mismos archivos pero sin versión: no baja nada
    // y queda marcada.
    std::fs::write(dir.join("a.txt"), b"a").unwrap();
    let r = ao_update::actualizar(&opc, &mut |_| {});
    assert!(
        matches!(
            r,
            Resultado::Actualizado {
                version: 3,
                reiniciar: false,
                ..
            }
        ),
        "{r:?}"
    );
    assert!(f.rangos.lock().unwrap().is_empty());
    assert_eq!(
        ao_update::actualizar(&opc, &mut |_| {}),
        Resultado::AlDia { version: 3 }
    );
    // El servidor publica una versión más vieja que la local: no se baja de versión.
    ao_update::guardar_version(&dir, &v(9)).unwrap();
    std::fs::write(dir.join("a.txt"), b"modificado").unwrap();
    let r = ao_update::actualizar(&opc, &mut |_| {});
    assert!(
        matches!(r, Resultado::Fallo(ref m) if m.contains("más vieja")),
        "{r:?}"
    );
    assert_eq!(std::fs::read(dir.join("a.txt")).unwrap(), b"modificado");
    // Sin clave: no se intenta nada.
    let mut sin = opc.clone();
    sin.clave_publica = None;
    assert!(matches!(
        ao_update::actualizar(&sin, &mut |_| {}),
        Resultado::Fallo(_)
    ));
    // Servidor sin manifiesto.
    let vacio = falso(HashMap::new(), 0, 0);
    let opc2 = Opciones::para_carpeta(vacio.addr.clone(), &dir, sk.verifying_key().to_bytes());
    assert_eq!(
        ao_update::actualizar(&opc2, &mut |_| {}),
        Resultado::SinActualizaciones
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// C-283: el botón Reparar. Con la misma versión, baja lo que falta o está dañado y nada más.
#[test]
fn reparar_arregla_lo_danado() {
    let sk = SigningKey::from_bytes(&[4u8; 32]);
    let f = falso(publicar(&sk, 7, &[("a.txt", b"aaaa"), ("Graficos/1.bmp", b"uno"), ("Graficos/2.bmp", b"dos")]), 0, 0);
    let dir = tmp("reparar");
    let mut opc = Opciones::para_carpeta(f.addr.clone(), &dir, sk.verifying_key().to_bytes());
    assert!(matches!(ao_update::actualizar(&opc, &mut |_| {}), Resultado::Actualizado { version: 7, .. }));
    // Uno dañado (con el mismo tamaño), uno que falta y la configuración del jugador.
    std::fs::write(dir.join("a.txt"), b"aXaa").unwrap();
    std::fs::remove_file(dir.join("Graficos/2.bmp")).unwrap();
    std::fs::write(dir.join("coverao.toml"), b"mia").unwrap();
    assert_eq!(ao_update::actualizar(&opc, &mut |_| {}), Resultado::AlDia { version: 7 });
    opc.reparar = true;
    let r = ao_update::actualizar(&opc, &mut |_| {});
    assert_eq!(r, Resultado::Reparado { arreglados: 2, revisados: 3, reiniciar: false });
    assert!(r.mensaje().contains("se arreglaron 2"), "{}", r.mensaje());
    assert_eq!(std::fs::read(dir.join("a.txt")).unwrap(), b"aaaa");
    assert_eq!(std::fs::read(dir.join("Graficos/2.bmp")).unwrap(), b"dos");
    assert_eq!(std::fs::read(dir.join("coverao.toml")).unwrap(), b"mia");
    let r = ao_update::actualizar(&opc, &mut |_| {});
    assert_eq!(r, Resultado::Reparado { arreglados: 0, revisados: 3, reiniciar: false });
    // Tampoco reparando se vuelve a una versión anterior.
    ao_update::guardar_version(&dir, &ao_update::VersionLocal { version: 9, version_texto: String::new() }).unwrap();
    std::fs::write(dir.join("a.txt"), b"de la 9").unwrap();
    assert!(matches!(ao_update::actualizar(&opc, &mut |_| {}), Resultado::Fallo(ref m) if m.contains("más vieja")));
    assert_eq!(std::fs::read(dir.join("a.txt")).unwrap(), b"de la 9");
    let _ = std::fs::remove_dir_all(&dir);
}

/// C-283: las novedades se bajan antes que lo demás y se pueden leer mientras tanto.
#[test]
fn el_adelanto_llega_primero() {
    let sk = SigningKey::from_bytes(&[5u8; 32]);
    let f = falso(publicar(&sk, 1, &[("a.txt", b"a"), ("Init/n.txt", b"novedades"), ("b.txt", b"b"), ("c.txt", b"c")]), 0, 0);
    let dir = tmp("adelanto");
    let mut opc = Opciones::para_carpeta(f.addr.clone(), &dir, sk.verifying_key().to_bytes());
    opc.primero = Some("Init/n.txt".into());
    let mut leido = None;
    ao_update::actualizar(&opc, &mut |p| {
        if let (None, Some(a)) = (&leido, &p.adelanto) {
            leido = Some((p.archivos_hechos, std::fs::read(a).unwrap()));
        }
    });
    assert_eq!(leido, Some((1, b"novedades".to_vec())));
    assert_eq!(std::fs::read(dir.join("Init/n.txt")).unwrap(), b"novedades");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn tarea_en_segundo_plano() {
    let sk = SigningKey::from_bytes(&[3u8; 32]);
    let f = falso(publicar(&sk, 1, &[("b.txt", b"bbb")]), 0, 0);
    let dir = tmp("tarea");
    let t = ao_update::Tarea::iniciar(Opciones::para_carpeta(
        f.addr.clone(),
        &dir,
        sk.verifying_key().to_bytes(),
    ));
    let mut r = None;
    for _ in 0..500 {
        let _ = t.progreso(); // lo que dibujaría la barra
        r = t.resultado();
        if r.is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(
        matches!(r, Some(Resultado::Actualizado { version: 1, .. })),
        "{r:?}"
    );
    assert_eq!(std::fs::read(dir.join("b.txt")).unwrap(), b"bbb");
    let _ = std::fs::remove_dir_all(&dir);
}

/// D-647: con dos versiones publicadas mientras alguien baja, lo bajado que sigue sirviendo no se vuelve a pedir.
#[test]
fn lo_bajado_para_otra_version_se_aprovecha() {
    let sk = SigningKey::from_bytes(&[6u8; 32]);
    let medio: Vec<u8> = (0..300_000u32).map(|i| (i % 251) as u8).collect();
    let (sha_a, sha_m) = (ao_update::sha256_bytes(b"igual"), ao_update::sha256_bytes(&medio));
    let mut pub5 = publicar(&sk, 5, &[("a.txt", b"igual"), ("m.bin", &medio), ("n.txt", b"nuevo")]);
    pub5.remove(&format!("objetos/{sha_a}")); // si lo pidiera, fallaría
    let f = falso(pub5, 0, 0);
    let dir = tmp("otra-version");
    let v4 = dir.join(ao_update::DIR_PARCHE).join("v4");
    std::fs::create_dir_all(&v4).unwrap();
    std::fs::write(v4.join(&sha_a), b"igual").unwrap();
    std::fs::write(v4.join(format!("{sha_m}.parcial")), &medio[..100_000]).unwrap();
    let mut opc = Opciones::para_carpeta(f.addr.clone(), &dir, sk.verifying_key().to_bytes());
    (opc.reintentos, opc.espera_reintento) = (1, Duration::from_millis(10));
    let r = ao_update::actualizar(&opc, &mut |_| {});
    assert!(matches!(r, Resultado::Actualizado { version: 5, .. }), "{r:?}");
    assert_eq!(std::fs::read(dir.join("a.txt")).unwrap(), b"igual");
    assert_eq!(std::fs::read(dir.join("m.bin")).unwrap(), medio);
    assert!(f.rangos.lock().unwrap().contains(&format!("objetos/{sha_m} 100000-")));
    assert!(!dir.join(ao_update::DIR_PARCHE).exists());
    let _ = std::fs::remove_dir_all(&dir);
}

/// D-647: dos juegos abiertos en la misma carpeta no se actualizan a la vez.
#[test]
#[allow(clippy::incompatible_msrv)]
fn dos_juegos_a_la_vez() {
    let sk = SigningKey::from_bytes(&[7u8; 32]);
    let f = falso(publicar(&sk, 2, &[("a.txt", b"nuevo")]), 0, 0);
    let dir = tmp("dos-juegos");
    std::fs::write(dir.join("a.txt"), b"viejo").unwrap();
    // El otro está aplicando: su carpeta no se toca.
    let v2 = dir.join(ao_update::DIR_PARCHE).join("v2");
    std::fs::create_dir_all(&v2).unwrap();
    std::fs::write(v2.join("aplicando.json"), b"del otro").unwrap();
    let otro = std::fs::File::create(dir.join("actualizando.lock")).unwrap();
    otro.lock().unwrap();
    let mut opc = Opciones::para_carpeta(f.addr.clone(), &dir, sk.verifying_key().to_bytes());
    opc.espera_otro = Duration::from_millis(50);
    let r = ao_update::actualizar(&opc, &mut |_| {});
    assert!(matches!(r, Resultado::Fallo(ref m) if m.contains("otro juego")), "{r:?}");
    assert!(v2.join("aplicando.json").exists());
    assert_eq!(std::fs::read(dir.join("a.txt")).unwrap(), b"viejo");
    drop(otro);
    assert!(matches!(ao_update::actualizar(&opc, &mut |_| {}), Resultado::Actualizado { version: 2, .. }));
    assert_eq!(std::fs::read(dir.join("a.txt")).unwrap(), b"nuevo");
    let _ = std::fs::remove_dir_all(&dir);
}

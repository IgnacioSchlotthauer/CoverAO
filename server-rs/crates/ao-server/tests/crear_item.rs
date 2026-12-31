//! D-137: circuito completo de **crear un objeto nuevo** con el editor de datos.
//!
//! 1. Con las funciones del editor (`ao_dateditor::api::manejar`, lo mismo que llama la página)
//!    se crean una espada, una poción y una armadura desde las plantillas por tipo (D-130), se
//!    ajustan sus valores (pasando por las validaciones de D-134), se pone la espada como drop de
//!    una criatura y la poción a la venta en un comerciante (D-135).
//! 2. Se arma la carpeta de datos como el despliegue: `Servidor/`, encima `datos-editados/` y
//!    encima lo que escribió el editor.
//! 3. El servidor carga ese mundo, se le dan los objetos a un personaje y se equipan/usan por
//!    protocolo: la espada cambia el arma que se ve y pega más, la armadura cambia el cuerpo, la
//!    poción cura lo que dice.
//! 4. Los datos del cliente (`ao-publicar datos-cliente`) traen el objeto nuevo con su
//!    descripción y el drop con su probabilidad.
//!
//! Si no está `Servidor/` (no pasa en el repo) la prueba no hace nada.

use std::path::{Path, PathBuf};

use ao_dateditor::api::manejar;
use ao_dateditor::store::Store;
use ao_game::inv::Obj;
use ao_game::world::{NetCmd, World};
use ao_protocol::{ByteQueue, ClientPacket, Reader, ServerPacket};
use ao_server::config::Config;
use serde_json::{json, Value};

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn tmp(nombre: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("coverao-crear-item-{nombre}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn copiar(src: &Path, dst: &Path) {
    std::fs::create_dir_all(dst).unwrap();
    for e in std::fs::read_dir(src).unwrap() {
        let e = e.unwrap();
        let p = e.path();
        if p.is_dir() {
            copiar(&p, &dst.join(e.file_name()));
        } else {
            std::fs::copy(&p, dst.join(e.file_name())).unwrap();
        }
    }
}

/// Copia `src` sobre `dst` con enlaces simbólicos; lo de `src` reemplaza lo que haya en `dst`
/// con el mismo nombre sin importar mayúsculas (como el despliegue en Linux).
fn encima(src: &Path, dst: &Path, saltear: &[&str]) {
    std::fs::create_dir_all(dst).unwrap();
    for e in std::fs::read_dir(src).unwrap() {
        let e = e.unwrap();
        let nombre = e.file_name();
        let n = nombre.to_string_lossy().to_string();
        if saltear.iter().any(|s| s.eq_ignore_ascii_case(&n)) {
            continue;
        }
        let existente = std::fs::read_dir(dst)
            .unwrap()
            .filter_map(|x| x.ok())
            .find(|x| x.file_name().to_string_lossy().eq_ignore_ascii_case(&n))
            .map(|x| x.path());
        let p = e.path();
        if p.is_dir() {
            encima(&p, &existente.unwrap_or_else(|| dst.join(&nombre)), &[]);
        } else {
            if let Some(x) = existente {
                std::fs::remove_file(x).unwrap();
            }
            std::os::unix::fs::symlink(&p, dst.join(&nombre)).unwrap();
        }
    }
}

fn api(st: &mut Store, metodo: &str, url: &str, cuerpo: Value) -> Value {
    let b = if metodo == "POST" { serde_json::to_vec(&cuerpo).unwrap() } else { Vec::new() };
    let r = manejar(st, metodo, url, &b);
    let v: Value = serde_json::from_slice(&r.cuerpo).unwrap_or(Value::Null);
    assert_eq!(r.status, 200, "{metodo} {url}: {v}");
    v
}

/// Crea un objeto desde la plantilla de su tipo, le pone `cambios` y lo guarda. Devuelve su
/// número.
fn crear(st: &mut Store, plantilla: &str, nombre: &str, cambios: &[(&str, &str)]) -> i16 {
    let r = api(st, "POST", "/api/nuevo", json!({"archivo": "objetos", "plantilla": plantilla, "nombre": nombre}));
    let num = r["num"].as_i64().unwrap();
    let r = api(
        st,
        "POST",
        "/api/guardar",
        json!({"archivo": "objetos", "seccion": format!("OBJ{num}"), "cambios": cambios, "quitar": []}),
    );
    assert_eq!(r["ok"], true, "{nombre}: {r}");
    let errores: Vec<&Value> = r["problemas"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| p["nivel"] == "error")
        .collect();
    assert!(errores.is_empty(), "{nombre}: {errores:?}");
    num as i16
}

struct Srv {
    w: World,
    conn: i32,
    ui: i16,
    save: PathBuf,
}

impl Drop for Srv {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.save);
    }
}

impl Srv {
    fn drain(&mut self) -> Vec<ServerPacket> {
        let mut out = Vec::new();
        for c in self.w.take_outbox() {
            match c {
                NetCmd::Send(k, b) if k == self.conn => {
                    let mut r = Reader::new(&b);
                    while let Ok(Some(p)) = ServerPacket::decode(&mut r) {
                        out.push(p);
                    }
                }
                NetCmd::Close(k) => self.w.closed(k),
                _ => {}
            }
        }
        out
    }

    fn enviar(&mut self, p: &ClientPacket) -> Vec<ServerPacket> {
        let mut q = ByteQueue::with_capacity(usize::MAX);
        p.encode(&mut q).unwrap();
        self.w.data(self.conn, q.as_slice());
        self.drain()
    }

    fn nuevo(datos: &Path) -> Srv {
        let save = tmp("save");
        let toml = format!(
            "data_dir = {datos:?}\nsave_dir = {save:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n[compat]\nlimite_conexiones_ip = false\n"
        );
        let cfg = Config::from_toml(&toml).unwrap();
        let mut s = Srv { w: ao_server::build_world(&cfg).unwrap(), conn: 1, ui: 0, save };
        s.w.accept(1, "10.9.1.1");
        s.drain();
        s.enviar(&ClientPacket::CreateNewAccount {
            user_name: "itemnuevo".into(),
            user_password: "clave".into(),
            user_email: "itemnuevo@example.com".into(),
            user_answer: "r".into(),
            user_question: 1,
        });
        s.conn = 2;
        s.w.accept(2, "10.9.1.2");
        s.drain();
        s.enviar(&ClientPacket::ConnectAccount { user_name: "itemnuevo".into(), user_password: "clave".into() });
        s.enviar(&ClientPacket::LoginNewChar {
            user_name: "Probador".into(),
            account: "itemnuevo".into(),
            race: 1,
            gender: 1,
            class: 1,
            skills: [0u8; 27],
            homeland: 1,
            fuerza: 18,
            agilidad: 18,
            carisma: 6,
            constitucion: 10,
            inteligencia: 18,
            cabeza: 1,
        });
        s.ui = s.w.sock_slots[&s.conn];
        let u = &mut s.w.users[s.ui as usize];
        u.stats.elv = 10;
        u.invent.object.iter_mut().for_each(|o| *o = Default::default());
        u.invent.nro_items = 0;
        u.invent.weapon_eqp_obj_index = 0;
        u.invent.armour_eqp_obj_index = 0;
        s.drain();
        s
    }

    /// Pone el objeto en la casilla 1 y le hace doble clic (como el cliente).
    fn dar_y_usar(&mut self, oi: i16, cant: i16) -> Vec<ServerPacket> {
        let ui = self.ui;
        let u = &mut self.w.users[ui as usize];
        u.invent.object[0] = Default::default();
        u.invent.nro_items = 0;
        assert!(self.w.meter_item_en_inventario(ui, Obj { obj_index: oi, amount: cant }));
        let t = self.w.tactual();
        let c = &mut self.w.users[ui as usize].counters;
        c.timer_usar = t.wrapping_sub(100_000);
        c.timer_golpe_usar = t.wrapping_sub(100_000);
        let mut v = self.enviar(&ClientPacket::EquipItem { item_slot: 1 });
        v.extend(self.enviar(&ClientPacket::UseItem { slot: 1 }));
        v
    }
}

#[test]
fn objeto_nuevo_del_editor_funciona_en_el_juego() {
    let servidor = raiz().join("Servidor");
    if !servidor.join("Server.ini").exists() {
        eprintln!("sin Servidor/: no se prueba");
        return;
    }
    // El editor escribe en una copia de datos-editados/ (como si fuera la carpeta del repo).
    let salida = tmp("editados");
    if raiz().join("datos-editados").is_dir() {
        copiar(&raiz().join("datos-editados"), &salida);
    }
    let mut st = Store::abrir(servidor.clone(), salida.clone(), false).unwrap();

    // --- 1. Crear con el editor -----------------------------------------------------------
    let espada = crear(
        &mut st,
        "2",
        "Espada de Prueba",
        &[("MinHIT", "200"), ("MaxHIT", "200"), ("Anim", "7"), ("Texto", "Una espada que pega fuerte."), ("Valor", "1234")],
    );
    let pocion = crear(
        &mut st,
        "11",
        "Poción de Prueba",
        &[("MinModificador", "77"), ("MaxModificador", "77"), ("Texto", "Cura 77 de vida.")],
    );
    let armadura = crear(&mut st, "3", "Armadura de Prueba", &[("NumRopaje", "52"), ("MINDEF", "40"), ("MAXDEF", "40")]);
    assert_eq!(pocion, espada + 1);
    assert_eq!(armadura, espada + 2);

    // Un arma sin daño no se puede guardar (D-134): el editor lo frena antes de romper nada.
    let r = api(
        &mut st,
        "POST",
        "/api/guardar",
        json!({"archivo": "objetos", "seccion": format!("OBJ{espada}"), "cambios": [], "quitar": ["MaxHIT"]}),
    );
    assert_eq!(r["ok"], false, "{r}");
    // Una poción con un tipo que el juego no conoce, tampoco.
    let r = api(
        &mut st,
        "POST",
        "/api/guardar",
        json!({"archivo": "objetos", "seccion": format!("OBJ{pocion}"), "cambios": [["TipoPocion", "42"]], "quitar": []}),
    );
    assert_eq!(r["ok"], false, "{r}");

    // NumOBJs de [INIT] quedó en el último.
    let r = api(&mut st, "GET", "/api/lista?archivo=objetos", Value::Null);
    assert_eq!(r["cantidad"].as_i64(), Some(armadura as i64));

    // Drop de la espada en el murciélago (15 %) y la poción a la venta en el alquimista.
    let r = api(&mut st, "POST", "/api/agregar-a-npc", json!({"npc": 500, "obj": espada, "cantidad": 1, "prob": 15}));
    assert_eq!(r["ok"], true, "{r}");
    let r = api(&mut st, "POST", "/api/agregar-a-npc", json!({"npc": 14, "obj": pocion, "cantidad": 500}));
    assert_eq!(r["ok"], true, "{r}");
    drop(st);

    // --- 2. Datos como en el despliegue -----------------------------------------------------
    let datos = tmp("datos");
    encima(&servidor, &datos, &["Codigo"]);
    encima(&salida, &datos, &[]);

    // --- 3. El servidor los carga y funcionan -----------------------------------------------
    let mut s = Srv::nuevo(&datos);
    {
        let o = s.w.obj(espada).unwrap();
        assert_eq!(o.name, "Espada de Prueba");
        assert_eq!((o.min_hit, o.max_hit), (200, 200));
    }
    // Daño a mano limpia, para comparar.
    let ui = s.ui;
    let sin_arma = (0..20).map(|_| s.w.calcular_dano(ui, 0).unwrap()).max().unwrap();

    s.dar_y_usar(espada, 1);
    let u = &s.w.users[ui as usize];
    assert_eq!(u.invent.weapon_eqp_obj_index, espada, "no se equipó la espada");
    assert_eq!(u.ch.weapon_anim, 7, "no se ve el arma elegida");
    let con_arma = (0..20).map(|_| s.w.calcular_dano(ui, 0).unwrap()).min().unwrap();
    assert!(con_arma > 3 * sin_arma.max(1), "la espada no pega más: {con_arma} contra {sin_arma}");

    // La armadura.
    s.dar_y_usar(armadura, 1);
    let u = &s.w.users[ui as usize];
    assert_eq!(u.invent.armour_eqp_obj_index, armadura, "no se equipó la armadura");
    assert_eq!(u.ch.body, 52, "no cambió el cuerpo");

    // La poción: cura 77.
    {
        let st = &mut s.w.users[ui as usize].stats;
        st.max_hp = 500;
        st.min_hp = 100;
    }
    s.dar_y_usar(pocion, 3);
    let u = &s.w.users[ui as usize];
    assert_eq!(u.stats.min_hp, 177, "la poción no curó lo que dice");
    assert_eq!(u.invent.object[0].amount, 2, "no se gastó una poción");

    // Venta y drop: el alquimista la tiene a la venta y el murciélago lleva la espada.
    let alq = s.w.open_npc(14, false).unwrap();
    assert!(alq > 0);
    let inv = &s.w.npcs[alq as usize].invent;
    assert!(
        inv.object.iter().any(|o| o.obj_index == pocion && o.amount == 500),
        "el alquimista no vende la poción nueva"
    );

    // --- 4. Lo que recibe el cliente nuevo ----------------------------------------------------
    let d = ao_publicar::datos_cliente::armar(&ao_publicar::datos_cliente::Origen {
        servidor: servidor.clone(),
        editados: Some(salida.clone()),
    })
    .unwrap();
    let o = &d.objetos[&(espada as i32)];
    assert_eq!(o.nombre, "Espada de Prueba");
    assert_eq!(o.descripcion, "Una espada que pega fuerte.");
    assert_eq!((o.min_hit, o.max_hit, o.valor), (200, 200, 1234));
    assert!(o.grh > 0);
    let p = &d.objetos[&(pocion as i32)];
    assert!(p.efecto.contains("77"), "efecto de la poción: {:?}", p.efecto);
    let m = &d.npcs[&500];
    let dr = m.drops.iter().find(|x| x.obj == espada as i32).expect("el murciélago no muestra el drop");
    assert!((dr.probabilidad - 0.15).abs() < 1e-9, "{dr:?}");

    let _ = std::fs::remove_dir_all(&datos);
    let _ = std::fs::remove_dir_all(&salida);
}

/// Ícono nuevo (D-133): se sube un PNG con el editor, el objeto lo usa y `ao-publicar
/// graficos-nuevos` lo da de alta en una copia del cliente, que después lo encuentra.
#[test]
fn icono_nuevo_subido_llega_al_cliente() {
    let servidor = raiz().join("Servidor");
    let cliente = raiz().join("Cliente");
    if !servidor.join("Server.ini").exists() || !cliente.join("Init").is_dir() {
        eprintln!("sin Servidor/ o Cliente/: no se prueba");
        return;
    }
    let salida = tmp("icono-datos");
    let salida_cliente = tmp("icono-cliente-editado");
    let mut st = Store::abrir(servidor.clone(), salida.clone(), false).unwrap();
    st.abrir_cliente(&cliente, &salida_cliente);
    assert!(st.graficos.is_some(), "{:?}", st.graficos_error);

    // Un PNG de 32×32: un rombo rojo sobre transparente.
    let mut px = vec![0u8; 32 * 32 * 4];
    for y in 0..32i32 {
        for x in 0..32i32 {
            if (x - 16).abs() + (y - 16).abs() < 12 {
                let i = ((y * 32 + x) * 4) as usize;
                px[i..i + 4].copy_from_slice(&[220, 30, 30, 255]);
            }
        }
    }
    let png = ao_recursos::imagen::a_png(&ao_recursos::imagen::Rgba { ancho: 32, alto: 32, px }).unwrap();
    let b64 = base64(&png);
    let r = api(
        &mut st,
        "POST",
        "/api/grafico-nuevo",
        json!({"nombre": "Rombo rojo", "imagen": format!("data:image/png;base64,{b64}")}),
    );
    let grh = r["grh"].as_i64().unwrap();
    assert!(grh > 32012 && grh <= 32767, "{r}");
    // La vista previa del editor ya lo muestra.
    let v = manejar(&mut st, "GET", &format!("/api/grh?n={grh}"), &[]);
    assert_eq!(v.status, 200);
    assert_eq!(&v.cuerpo[1..4], b"PNG");

    // Un objeto que lo usa se puede guardar (el editor conoce el gráfico nuevo).
    let num = crear(&mut st, "11", "Poción Roja Nueva", &[("GrhIndex", &grh.to_string())]);
    assert!(num > 0);
    // Un número que no existe, no.
    let r = api(
        &mut st,
        "POST",
        "/api/guardar",
        json!({"archivo": "objetos", "seccion": format!("OBJ{num}"), "cambios": [["GrhIndex", "32700"]], "quitar": []}),
    );
    assert_eq!(r["ok"], false, "{r}");
    drop(st);

    // Lo que hace el armado del parche: copia del cliente + graficos-nuevos.
    let publicar = tmp("icono-publicar");
    std::fs::create_dir_all(publicar.join("Init")).unwrap();
    std::fs::create_dir_all(publicar.join("Graficos")).unwrap();
    for f in ["graficos.ind", "minimap.dat"] {
        let src = ao_recursos::buscar(&cliente, &format!("Init/{f}"));
        std::fs::copy(&src, publicar.join("Init").join(f)).unwrap();
    }
    let antes = std::fs::metadata(publicar.join("Init/minimap.dat")).unwrap().len();
    assert_eq!(ao_recursos::nuevos::aplicar(&publicar, &salida_cliente).unwrap(), 1);
    assert_eq!(std::fs::metadata(publicar.join("Init/minimap.dat")).unwrap().len(), antes + 4);
    // El cliente publicado (sin la carpeta de agregados) encuentra el gráfico nuevo.
    let vacio = tmp("icono-vacio");
    let mut g = ao_dateditor::graficos::Graficos::abrir(&publicar, &vacio).unwrap();
    assert!(g.png_grh(grh as i32).is_some(), "el cliente publicado no tiene el gráfico {grh}");
    // Aplicarlo de nuevo sobre el mismo cliente falla en vez de duplicarlo.
    assert!(ao_recursos::nuevos::aplicar(&publicar, &salida_cliente).is_err());

    for d in [salida, salida_cliente, publicar, vacio] {
        let _ = std::fs::remove_dir_all(d);
    }
}

fn base64(b: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::new();
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            if i <= c.len() {
                s.push(A[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                s.push('=');
            }
        }
    }
    s
}

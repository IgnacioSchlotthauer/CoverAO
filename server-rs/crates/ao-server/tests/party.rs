//! Fase 5.12: ciclo de vida de una party (mdParty.bas / clsParty.cls) sobre
//! el mundo real cargado desde `Servidor/`.

use std::path::PathBuf;

use ao_game::party::Origen;
use ao_game::world::World;
use ao_server::config::Config;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Servidor")
}

/// Con la party del VB6.
fn mundo() -> World {
    mundo_con("grupo_simple = false\n")
}

fn mundo_con(compat: &str) -> World {
    // Una carpeta por mundo: los tests corren en paralelo y se borraban la carpeta entre sí.
    use std::sync::atomic::{AtomicU32, Ordering};
    static N: AtomicU32 = AtomicU32::new(0);
    let n = N.fetch_add(1, Ordering::SeqCst);
    let save = std::env::temp_dir().join(format!("coverao-party-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&save);
    let toml = format!(
        "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n[compat]\n{compat}",
        data_dir(),
        save
    );
    let cfg = Config::from_toml(&toml).unwrap();
    ao_server::build_world(&cfg).unwrap()
}

fn user(w: &mut World, ui: i16, name: &str, x: i16) {
    let u = &mut w.users[ui as usize];
    u.flags.user_logged = true;
    u.name = name.into();
    u.pos.map = 1;
    u.pos.x = x;
    u.pos.y = 50;
    u.stats.elv = 10;
    u.stats.elu = 1_000_000;
    u.stats.user_atributos[3] = 20; // Carisma
    u.stats.user_skills[16] = 10; // Liderazgo
    u.faccion.ciudadano = 1;
    u.flags.privilegios = 1;
    if w.last_user < ui {
        w.last_user = ui;
    }
}

#[test]
fn crear_aceptar_repartir_y_disolver() {
    let mut w = mundo();
    user(&mut w, 1, "Lider", 50);
    user(&mut w, 2, "Seguidor", 51);

    assert!(w.puede_crear_party(1));
    w.crear_party(1).unwrap();
    let pi = w.users[1].party_index;
    assert_eq!(pi, 1);

    // El seguidor solicita (clickeando al líder) y el líder lo acepta.
    w.users[2].flags.target_user = 1;
    w.solicitar_ingreso_a_party(2).unwrap();
    assert_eq!(w.users[2].party_solicitud, pi);
    w.handle_party_accept_member(1, "Seguidor").unwrap();
    assert_eq!(w.users[2].party_index, pi);
    assert_eq!(w.cant_miembros(1).unwrap(), 2);

    // Mismo nivel: la experiencia se reparte por mitades (clsParty.cls:130).
    w.obtener_exito(1, 1000, 1, 50, 50, Origen::Otro).unwrap();
    let p = w.parties[pi as usize].as_ref().unwrap();
    assert_eq!(p.exp_total, 1000);
    assert!((p.members[0].experiencia - 500.0).abs() < 1e-3);
    assert!((p.members[1].experiencia - 500.0).abs() < 1e-3);

    // Sale el seguidor: cobra su parte.
    let antes = w.users[2].stats.exp;
    w.salir_de_party(2).unwrap();
    assert_eq!(w.users[2].party_index, 0);
    assert_eq!(w.users[2].stats.exp - antes, 500.0);

    // Sale el líder: se disuelve la party.
    w.salir_de_party(1).unwrap();
    assert_eq!(w.users[1].party_index, 0);
    assert!(w.parties[pi as usize].is_none());
}

/// D-532: con `Niveles.dat` un grupo de 2 reparte algo menos, y una criatura muy por encima da menos
/// al que no tiene el nivel; los jefes (`None`) dan todo.
#[test]
fn el_grupo_y_el_desnivel_achican_la_experiencia() {
    let mut w = mundo();
    let mut n = ao_data::niveles::load_niveles(&ao_data::DataPaths::new(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../datos-editados"),
        std::env::temp_dir(),
    ))
    .expect("datos-editados/Dat/Niveles.dat");
    (n.desnivel_libre, n.desnivel_por_nivel, n.desnivel_minimo) = (10.0, 0.04, 0.4);
    n.grupo = [0.8, 0.92, 1.0, 1.0];
    w.data.niveles = Some(n);
    user(&mut w, 1, "Lider", 50);
    user(&mut w, 2, "Seguidor", 51);
    w.crear_party(1).unwrap();
    w.users[2].flags.target_user = 1;
    w.solicitar_ingreso_a_party(2).unwrap();
    w.handle_party_accept_member(1, "Seguidor").unwrap();
    let pi = w.users[1].party_index as usize;
    let da = |w: &mut World, criatura| {
        let antes = w.parties[pi].as_ref().unwrap().members.map(|m| m.experiencia);
        w.obtener_exito(1, 1000, 1, 50, 50, Origen::Criatura(criatura)).unwrap();
        let m = w.parties[pi].as_ref().unwrap().members.map(|m| m.experiencia);
        ((m[0] - antes[0]).round(), (m[1] - antes[1]).round())
    };
    assert_eq!(da(&mut w, None), (500.0, 500.0));
    assert_eq!(da(&mut w, Some(12.0)), (400.0, 400.0));
    // Nivel 10 contra una de 25: 5 de más, 20 % menos.
    assert_eq!(da(&mut w, Some(25.0)), (320.0, 320.0));
    // El otro se fue: el que queda cobra su parte entera (la del ausente se pierde, clsParty.cls:130).
    w.users[2].pos.map = 2;
    assert_eq!(da(&mut w, Some(12.0)), (500.0, 0.0));
    // Solo, sin grupo.
    assert_eq!(w.exp_por_desnivel(1, Some(20.0), 1000).unwrap(), 1000);
    assert_eq!(w.exp_por_desnivel(1, Some(25.0), 1000).unwrap(), 800);
    assert_eq!(w.exp_por_desnivel(1, Some(60.0), 1000).unwrap(), 400);
    assert_eq!(w.exp_por_desnivel(1, None, 1000).unwrap(), 1000);
}

/// D-112: el cliente nuevo (saludo versión ≥ 2) recibe dónde están sus compañeros de party,
/// sólo cuando cambia; el cliente viejo y el cliente nuevo versión 1 nunca reciben el paquete.
#[test]
fn posiciones_party_solo_al_cliente_nuevo() {
    use ao_protocol::{decode_server, DecodedServer, MiembroParty, PaqueteExtra};
    let mut w = mundo();
    user(&mut w, 1, "Lider", 50);
    user(&mut w, 2, "Seguidor", 51);
    user(&mut w, 3, "Viejo", 52);
    w.users[1].cliente_nuevo = true;
    w.users[1].cliente_nuevo_version = ao_protocol::VERSION_CLIENTE_NUEVO;
    w.users[3].cliente_nuevo = true;
    w.users[3].cliente_nuevo_version = 1;

    fn salida(w: &mut World, ui: i16) -> Vec<u8> {
        let b = w.users[ui as usize].outgoing_data.as_slice().to_vec();
        w.users[ui as usize].outgoing_data.clear();
        b
    }
    fn extra(b: &[u8]) -> Option<PaqueteExtra> {
        match decode_server(b) {
            DecodedServer::Extra(p, n) => {
                assert_eq!(n, b.len());
                Some(p)
            }
            _ => None,
        }
    }

    // Sin party no se manda nada.
    w.enviar_posiciones_party();
    assert!(salida(&mut w, 1).is_empty());

    w.crear_party(1).unwrap();
    w.users[2].flags.target_user = 1;
    w.solicitar_ingreso_a_party(2).unwrap();
    w.handle_party_accept_member(1, "Seguidor").unwrap();
    w.users[3].flags.target_user = 1;
    w.solicitar_ingreso_a_party(3).unwrap();
    w.handle_party_accept_member(1, "Viejo").unwrap();
    for ui in 1..=3 {
        salida(&mut w, ui);
    }

    w.enviar_posiciones_party();
    let m = |n: &str, x| MiembroParty { nombre: n.into(), mapa: 1, x, y: 50 };
    assert_eq!(
        extra(&salida(&mut w, 1)),
        Some(PaqueteExtra::PosicionesParty { miembros: vec![m("Seguidor", 51), m("Viejo", 52)] })
    );
    // El cliente viejo (2) y el nuevo de versión 1 (3) no reciben bytes que no entienden.
    assert!(salida(&mut w, 2).is_empty());
    assert!(salida(&mut w, 3).is_empty());

    // Sin cambios no se repite; si alguien se mueve, sí.
    w.enviar_posiciones_party();
    assert!(salida(&mut w, 1).is_empty());
    w.users[2].pos.x = 60;
    w.enviar_posiciones_party();
    assert_eq!(
        extra(&salida(&mut w, 1)),
        Some(PaqueteExtra::PosicionesParty { miembros: vec![m("Seguidor", 60), m("Viejo", 52)] })
    );

    // Al disolverse la party va una lista vacía, una sola vez.
    w.salir_de_party(1).unwrap();
    salida(&mut w, 1);
    w.enviar_posiciones_party();
    assert_eq!(extra(&salida(&mut w, 1)), Some(PaqueteExtra::PosicionesParty { miembros: vec![] }));
    w.enviar_posiciones_party();
    assert!(salida(&mut w, 1).is_empty());

    // Con la opción apagada (fiel al VB6) no se manda nunca.
    w.opts.posiciones_party = false;
    w.crear_party(1).unwrap();
    w.users[2].flags.target_user = 1;
    w.solicitar_ingreso_a_party(2).unwrap();
    w.handle_party_accept_member(1, "Seguidor").unwrap();
    salida(&mut w, 1);
    w.enviar_posiciones_party();
    assert!(salida(&mut w, 1).is_empty());
}

// ------------------------------------------------------------------ D-584: el grupo simple

type EstadoGrupo = (Vec<ao_protocol::MiembroGrupo>, Vec<ao_protocol::AvisoGrupo>);

/// Lo que se le mandó a `ui` como texto, y el último estado del grupo.
fn recibido(w: &mut World, ui: i16) -> (String, Option<EstadoGrupo>) {
    let b = std::mem::take(&mut w.users[ui as usize].outgoing_data).as_slice().to_vec();
    let (mut r, mut texto, mut grupo) = (ao_protocol::Reader::new(&b), String::new(), None);
    while r.consumed() < b.len() {
        if ao_protocol::PaqueteExtra::es_extra(b[r.consumed()]) {
            if let Ok(Some(ao_protocol::PaqueteExtra::Grupo { miembros, avisos })) = ao_protocol::PaqueteExtra::decode(&mut r) {
                grupo = Some((miembros, avisos));
            }
        } else if let Ok(Some(ao_protocol::ServerPacket::ConsoleMsg { chat, .. })) = ao_protocol::ServerPacket::decode(&mut r) {
            texto += &(chat + "\n");
        }
    }
    (texto, grupo)
}

fn nuevo(w: &mut World, ui: i16, name: &str, x: i16) {
    user(w, ui, name, x);
    let u = &mut w.users[ui as usize];
    // Sin nada de lo que pedía el VB6.
    u.stats.user_atributos[3] = 1;
    u.stats.user_skills[16] = 0;
    (u.cliente_nuevo, u.cliente_nuevo_version) = (true, ao_protocol::VERSION_CLIENTE_NUEVO);
}

#[test]
fn se_invita_con_un_boton_y_la_experiencia_llega_en_el_momento() {
    let mut w = mundo_con("");
    nuevo(&mut w, 1, "Ana", 50);
    nuevo(&mut w, 2, "Beto", 52);
    nuevo(&mut w, 3, "Carla", 90);

    // De lejos y sin liderazgo.
    w.handle_comando_extra(1, "GRUPO INVITAR carla").unwrap();
    w.pasar_segundo();
    let (_, g) = recibido(&mut w, 3);
    let (miembros, avisos) = g.unwrap();
    assert!(miembros.is_empty());
    assert_eq!((avisos.len(), avisos[0].nombre.as_str(), avisos[0].pide, avisos[0].cuantos), (1, "Ana", false, 1));
    assert_eq!(w.users[1].party_index, 0, "el grupo no se arma hasta que acepta");
    w.handle_comando_extra(3, "GRUPO SI Ana").unwrap();
    let pi = w.users[1].party_index;
    assert!(pi > 0 && w.users[3].party_index == pi);

    // Beto pide entrar haciéndole clic a cualquiera del grupo; contesta la líder.
    w.users[2].flags.target_user = 3;
    w.solicitar_ingreso_a_party(2).unwrap();
    w.pasar_segundo();
    let (_, g) = recibido(&mut w, 1);
    assert!(g.unwrap().1[0].pide);
    w.handle_comando_extra(1, "GRUPO SI Beto").unwrap();
    assert_eq!(w.cant_miembros(1).unwrap(), 3);

    // Carla está lejos: Ana y Beto se reparten todo, y lo cobran sin salir del grupo.
    let antes = [w.users[1].stats.exp, w.users[2].stats.exp, w.users[3].stats.exp];
    w.obtener_exito(1, 1000, 1, 50, 50, Origen::Otro).unwrap();
    let gano = |w: &World| [1, 2, 3].map(|i| w.users[i].stats.exp - antes[i - 1]);
    assert_eq!(gano(&w), [500.0, 500.0, 0.0]);
    // De a un punto entre dos: no se pierde el medio.
    w.obtener_exito(1, 1, 1, 50, 50, Origen::Otro).unwrap();
    w.obtener_exito(1, 1, 1, 50, 50, Origen::Otro).unwrap();
    assert_eq!(gano(&w), [501.0, 501.0, 0.0]);
    // D-656: el manual suma sobre la parte de Beto y no le saca nada a Ana. Con el muñeco no cuenta.
    w.users[2].premium.manuales.quedan.insert(25, 3600);
    w.obtener_exito(1, 1000, 1, 50, 50, Origen::Criatura(None)).unwrap();
    assert_eq!(gano(&w), [1001.0, 1126.0, 0.0]);
    w.obtener_exito(1, 1000, 1, 50, 50, Origen::Otro).unwrap();
    assert_eq!(gano(&w), [1501.0, 1626.0, 0.0]);

    w.users[2].stats.max_hp = 200;
    w.users[2].stats.min_hp = 50;
    w.pasar_segundo();
    let (_, g) = recibido(&mut w, 1);
    let m = g.unwrap().0;
    assert_eq!(m.iter().map(|m| m.nombre.as_str()).collect::<Vec<_>>(), ["Ana", "Carla", "Beto"]);
    assert_eq!((m[0].lider, m[0].cobra, m[1].cobra, m[2].cobra, m[2].vida), (true, true, false, true, 25));

    // Se va la líder: queda la que sigue. Cuando queda uno, se termina.
    w.handle_comando_extra(1, "GRUPO SALIR").unwrap();
    assert_eq!((w.users[1].party_index, w.cant_miembros(3).unwrap()), (0, 2));
    assert!(recibido(&mut w, 3).0.contains("Carla es el nuevo líder"));
    recibido(&mut w, 2);
    w.handle_comando_extra(3, "GRUPO ECHAR Beto").unwrap();
    let dice = recibido(&mut w, 2).0;
    assert!(dice.contains(&format!("En total ganaste {} puntos", gano(&w)[1])), "{dice}");
    assert_eq!((w.users[2].party_index, w.users[3].party_index), (0, 0));
    assert!(w.parties[pi as usize].is_none());
}

#[test]
fn no_entra_cualquiera_ni_vale_una_invitacion_vieja() {
    let mut w = mundo_con("");
    for (i, n) in ["Ana", "Beto", "Carla", "Dani", "Eva", "Fede"].into_iter().enumerate() {
        nuevo(&mut w, i as i16 + 1, n, 50 + i as i16);
    }
    // Una invitación que nadie mandó.
    w.handle_comando_extra(2, "GRUPO SI Ana").unwrap();
    assert_eq!(w.users[2].party_index, 0);
    // Que no quiera, y que no se insista enseguida.
    w.handle_comando_extra(1, "GRUPO INVITAR Beto").unwrap();
    w.handle_comando_extra(1, "GRUPO INVITAR Beto").unwrap();
    assert!(recibido(&mut w, 1).0.contains("Ya invitaste a Beto"));
    w.handle_comando_extra(2, "GRUPO NO Ana").unwrap();
    assert!(recibido(&mut w, 1).0.contains("Beto no quiso entrar"));
    w.handle_comando_extra(2, "GRUPO SI Ana").unwrap();
    assert_eq!(w.users[2].party_index, 0);

    for i in 2..=5 {
        w.handle_comando_extra(1, &format!("GRUPO INVITAR {}", w.users[i].name.clone())).unwrap();
        w.handle_comando_extra(i as i16, "GRUPO SI").unwrap();
    }
    assert_eq!(w.cant_miembros(1).unwrap(), 5);
    recibido(&mut w, 1);
    w.handle_comando_extra(1, "GRUPO INVITAR Fede").unwrap();
    assert!(recibido(&mut w, 1).0.contains("está lleno"));
    recibido(&mut w, 2);
    w.handle_comando_extra(2, "GRUPO INVITAR Fede").unwrap();
    assert!(recibido(&mut w, 2).0.contains("Sólo el líder"));

    // De una facción enemiga no.
    w.handle_comando_extra(5, "GRUPO SALIR").unwrap();
    w.users[6].faccion.ciudadano = 0;
    w.users[6].faccion.fuerzas_caos = 1;
    recibido(&mut w, 1);
    w.handle_comando_extra(1, "GRUPO INVITAR Fede").unwrap();
    let t = recibido(&mut w, 1).0;
    assert!(!t.contains("Invitaste") && !t.is_empty(), "{t}");
}

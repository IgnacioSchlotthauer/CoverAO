//! D-663 (P-336): el Cofre de la Legión, con las armas de verdad y los premios de `Dat/Cofres.dat`.

use super::*;
use ao_data::cofre_legion::{CofreLegion, Premio};
use ao_data::consts::class;
use ao_data::maps::WorldPos;
use ao_game::cofre_legion::CorteCofre;
use ao_protocol::cofre::{que, Cofre, PARTES};

/// Los de `CATALOGO`.
const COLGANTES: [i16; 4] = [13, 14, 15, 16];
const JURAMENTO: i16 = 2124;
const FILO: i16 = 2136;
const INVIERNO: i16 = 2137;
const GUERRERO: u8 = class::GUERRERO;
/// Lo que sale cada uno.
const PRECIO: i64 = 250;

impl Srv {
    /// El catálogo de prueba con los premios de verdad.
    fn con_cofre(mas: &str) -> Srv {
        let mut s = Srv::con(mas);
        s.w.data.cofre_legion.as_mut().expect("falta Dat/Cofres.dat").colgantes = COLGANTES.to_vec();
        s
    }

    fn reiniciar_con_cofre(&mut self) {
        self.reiniciar();
        self.w.data.cofre_legion.as_mut().unwrap().colgantes = COLGANTES.to_vec();
    }

    /// El número que cae en la primera fila que cumple `f`, en la tabla que ve esa conexión.
    fn numero(&mut self, c: i32, f: impl Fn(&ao_protocol::cofre::Premio) -> bool) -> i32 {
        let t = self.cmd(c, "TIENDA COFRE VER 3").cofre().clone();
        let mut va = 0;
        for p in &t.premios {
            if f(p) {
                return va;
            }
            va += p.partes;
        }
        panic!("no está: {:?}", t.premios)
    }

    /// Abre uno en el que cae esa fila.
    fn abrir(&mut self, c: i32, f: impl Fn(&ao_protocol::cofre::Premio) -> bool) -> Salida {
        let n = self.numero(c, f);
        self.w.premium.cofre_numero = Some((n, 0));
        self.abrir_con(c, &self.pedido_nuevo())
    }

    fn pedido_nuevo(&self) -> String {
        static N: AtomicU32 = AtomicU32::new(0);
        format!("cofre{:06}", N.fetch_add(1, Ordering::SeqCst))
    }

    fn abrir_con(&mut self, c: i32, pedido: &str) -> Salida {
        self.cmd(c, &format!("TIENDA COFRE ABRIR {GUERRERO} {pedido} {PRECIO}"))
    }

    /// Cuántos lleva encima.
    fn lleva(&mut self, c: i32, oi: i16) -> i32 {
        self.u(c).invent.object.iter().filter(|o| o.obj_index == oi).map(|o| o.amount as i32).sum()
    }

    fn vaciar(&mut self, c: i32) {
        self.u(c).invent.object.iter_mut().for_each(|o| *o = UserObj::default());
    }

    fn llenar(&mut self, c: i32) {
        let max = self.u(c).invent.max_slots as usize;
        self.u(c).invent.object[..max].iter_mut().for_each(|o| *o = UserObj { obj_index: 2, amount: 1, ..Default::default() });
    }

    fn fragmentos(&mut self, cuenta: &str, n: i64) {
        self.w.premium.libro.as_mut().unwrap().fragmentos_de_reliquias(cuenta, n, "prueba", 1).unwrap();
    }
}

impl Salida {
    fn cofre(&self) -> &Cofre {
        let c = self.extras.iter().rev().find_map(|p| if let PaqueteExtra::Cofre(c) = p { Some(c) } else { None });
        c.unwrap_or_else(|| panic!("no llegó el cofre: {self:?}"))
    }

    fn salio(&self) -> (u8, &str) {
        self.cofre().salio.as_ref().map_or((0, ""), |p| (p.que, p.nombre.as_str()))
    }
}

#[test]
fn cada_pedido_se_cobra_y_se_sortea_una_vez() {
    let mut s = Srv::con_cofre("");
    let c = s.pj(1, "Ana", true);
    s.regalar("cta1", 1000);
    let v = s.cmd(c, "TIENDA");
    let t = v.cofre();
    assert_eq!((t.precio, t.clase, t.solo_regalo, t.motivo.as_str(), t.salio.as_ref()), (250, GUERRERO, true, "", None));
    assert_eq!(t.premios.iter().map(|p| p.partes).sum::<i32>(), PARTES);
    assert_eq!((t.colgante, t.arma, t.hoy, t.mes), ((0, 10), (0, 50), (0, 10), (0, 30)));
    s.w.premium.cofre_numero = Some((s.numero(c, |p| p.que == que::FRAGMENTOS), 0));
    let r = s.abrir_con(c, "pedido0001");
    assert_eq!((r.salio(), r.cofre().fragmentos, r.tienda().saldo()), ((que::FRAGMENTOS, "5 fragmentos"), 5, 750));
    assert_eq!((r.cofre().colgante, r.cofre().arma, r.cofre().hoy), ((1, 10), (1, 50), (1, 10)));
    // El mismo pedido, con el sorteo dando otra cosa: sale lo de antes y no cobra.
    s.w.premium.cofre_numero = Some((s.numero(c, |p| p.que == que::ORO), 0));
    let r = s.abrir_con(c, "pedido0001");
    assert_eq!((r.salio(), r.cofre().hoy, r.tienda().saldo()), ((que::FRAGMENTOS, "5 fragmentos"), (1, 10), 750));
    // Con el servidor reiniciado, también.
    s.salir(c);
    s.reiniciar_con_cofre();
    s.cuenta(c, 1, true);
    s.entrar(c, 1, "Ana");
    assert_eq!((s.abrir_con(c, "pedido0001").salio().1, s.saldo("cta1")), ("5 fragmentos", 750));
    // Ni la compra ni lo que trajo se devuelven, tampoco por el staff.
    let id = s.w.premium.libro.as_ref().unwrap().compras("cta1").unwrap()[0].id;
    assert!(s.cmd(c, &format!("TIENDA DEVOLVER {id}")).dice("Sólo se devuelve"));
    s.u(c).flags.privilegios |= player_type::DIOS;
    assert!(s.cmd(c, &format!("DEVOLVER {id}")).dice("no se devuelve") && s.saldo("cta1") == 750);
}

/// Mientras se paga sólo con créditos de regalo, los comprados no llegan a un cofre pasando por Premium.
#[test]
fn premium_no_vuelve_de_regalo_lo_comprado() {
    let mut s = Srv::con_cofre("");
    let mut c = s.pj(1, "Ana", true);
    let comprar = |s: &mut Srv, b, n| s.w.premium.libro.as_mut().unwrap().acreditar("CTA1", b, n, "prueba", "", "", None, 1).unwrap();
    let tiene = |s: &Srv| s.w.premium.libro.as_ref().unwrap().saldo("CTA1").unwrap();
    comprar(&mut s, Bolsillo::Comprados, 500);
    s.comprar(c, 24, 500, "");
    assert_eq!((tiene(&s).comprados, tiene(&s).regalo), (75, 0));
    s.salir(c);
    s.w.premium.desfase_s = 29 * DIA;
    c = 2;
    s.cuenta(c, 1, true);
    s.entrar(c, 1, "Ana");
    assert_eq!((tiene(&s).comprados, tiene(&s).regalo), (300, 0));
    assert!(s.abrir_con(c, "premium001").cofre().salio.is_none());
    assert_eq!(s.saldo("cta1"), 300);
}

#[test]
fn lo_que_no_se_puede() {
    let mut s = Srv::con_cofre("");
    let c = s.pj(1, "Ana", true);
    let abrir = |s: &mut Srv, args: &str| s.cmd(c, &format!("TIENDA COFRE ABRIR {args}"));
    // Los comprados no sirven mientras se pague sólo con los de regalo.
    s.w.premium.libro.as_mut().unwrap().acreditar("cta1", Bolsillo::Comprados, 5000, "pago", "", "", None, 1).unwrap();
    assert!(abrir(&mut s, "3 pedido0001 250").dice("créditos de regalo"));
    s.regalar("cta1", 20_000);
    for (args, dice) in [
        ("3 pedido0001 200", "El precio cambió"),
        ("3 corto 250", "No se entendió"),
        ("3 con-guion-1 250", "No se entendió"),
        ("3", "No se entendió"),
        ("15 pedido0001 250", "para qué clase"),
        ("0 pedido0001 250", "para qué clase"),
        ("999 pedido0001 250", "para qué clase"),
    ] {
        let r = abrir(&mut s, args);
        assert!(r.dice(dice) && r.cofre().salio.is_none(), "{args}: {:?}", r.msgs);
    }
    assert_eq!(s.saldo("cta1"), 25_000);
    // Los topes, con el reloj corrido un día y un mes.
    s.w.premium.cofre_numero = Some((s.numero(c, |p| p.que == que::FRAGMENTOS), 0));
    let mut n = 0;
    let mut diez = |s: &mut Srv| {
        for _ in 0..10 {
            n += 1;
            let r = s.abrir_con(c, &format!("tope{n:06}"));
            assert!(r.cofre().salio.is_some(), "{n}: {:?}", r.msgs);
        }
    };
    diez(&mut s);
    let r = s.abrir_con(c, "tope999999");
    assert!(r.dice("por día") && r.cofre().motivo.contains("mañana"), "{r:?}");
    // Al primer día de un mes, así los tres días caen en el mismo.
    let hoy = (s.w.premium.desfase_s + ahora() + s.w.opts.utc_offset_secs).div_euclid(DIA);
    let falta = (1..40).find(|d| dia_del_mes(hoy + d) == 1).unwrap();
    s.w.premium.desfase_s += falta * DIA;
    for _ in 0..3 {
        diez(&mut s);
        s.w.premium.desfase_s += DIA;
    }
    let r = s.abrir_con(c, "tope999999");
    assert!(r.dice("por mes") && r.cofre().motivo.contains("Este mes") && r.cofre().mes == (30, 30), "{r:?}");
    s.w.premium.desfase_s += 31 * DIA;
    assert!(s.abrir_con(c, "tope999999").cofre().salio.is_some());
}

fn ahora() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64
}

fn dia_del_mes(dia: i64) -> u32 {
    use chrono::Datelike;
    chrono::DateTime::from_timestamp(dia * DIA, 0).unwrap().day()
}

#[test]
fn cada_premio_llega() {
    let mut s = Srv::con_cofre("");
    let c = s.pj(1, "Ana", true);
    s.regalar("cta1", 20_000);
    s.vaciar(c);
    // El arma, al inventario.
    let r = s.abrir(c, |p| p.que == que::ARMA);
    assert_eq!((r.salio().0, s.lleva(c, JURAMENTO), r.cofre().arma, r.cofre().espera.len()), (que::ARMA, 1, (0, 50), 0));
    assert_eq!(r.cofre().salio.as_ref().unwrap().objeto, JURAMENTO);
    let r = s.abrir(c, |p| p.objeto == INVIERNO);
    assert_eq!((r.salio().0, s.lleva(c, INVIERNO)), (que::LEGENDARIA, 1));
    // El oro.
    let antes = s.u(c).stats.gld;
    let r = s.abrir(c, |p| p.que == que::ORO);
    assert_eq!((r.salio().1, s.u(c).stats.gld - antes), ("300.000 monedas de oro", 300_000));
    // Las pociones, de a dos.
    let oi = s.w.data.cofre_legion.as_ref().unwrap().premios.iter().find_map(|p| if let Premio::Objeto(o, 2) = p.0 { Some(o) } else { None }).unwrap();
    s.abrir(c, |p| p.objeto == oi);
    assert_eq!(s.lleva(c, oi), 2);
    // Un colgante es de la cuenta y no vuelve a salir: su parte pasa a los que faltan.
    let parte = |s: &mut Srv| s.cmd(c, "TIENDA COFRE VER 3").cofre().premios.iter().filter(|p| p.que == que::COLGANTE).map(|p| p.partes).collect::<Vec<_>>();
    assert_eq!(parte(&mut s), [6000; 4]);
    let r = s.abrir(c, |p| p.que == que::COLGANTE);
    assert_eq!(r.salio(), (que::COLGANTE, "Vampiro"));
    assert!(s.u(c).premium.tiene.contains(&13) && r.tienda().mios.iter().any(|m| m.producto == 13));
    assert_eq!(parte(&mut s), [8000; 3]);
    // Un color sin tener skins son fragmentos. Con una, un color de ésa.
    let r = s.abrir(c, |p| p.detalle.contains("Con una skin tuya"));
    assert_eq!(r.salio().1, "5 fragmentos");
    let r = s.abrir(c, |p| p.que == que::SKIN);
    let skin = *s.u(c).premium.tiene.iter().find(|&&x| x != 13).unwrap();
    assert_eq!(r.salio().0, que::SKIN);
    assert!(s.w.data.tienda.producto(skin).unwrap().precio <= 200);
    let r = s.abrir(c, |p| p.que == que::COLOR);
    assert!(r.salio().1.ends_with("(Rojo)"), "{:?}", r.salio());
    let colores = r.extras.iter().find_map(|p| if let PaqueteExtra::ColoresTienda { colores, .. } = p { Some(colores.clone()) } else { None }).unwrap();
    assert_eq!(colores.iter().find(|x| x.producto == skin).unwrap().tiene, 2);
    // Lo ganado no se devuelve.
    for x in s.w.premium.libro.as_ref().unwrap().compras("cta1").unwrap() {
        let r = s.cmd(c, &format!("TIENDA DEVOLVER {}", x.id));
        assert!(r.dice("Sólo se devuelve"), "{x:?} {:?}", r.msgs);
    }
    assert_eq!(s.saldo("cta1"), 20_000 - 8 * PRECIO);
}

#[test]
fn con_todos_los_colgantes_salen_fragmentos() {
    let mut s = Srv::con_cofre("");
    let c = s.pj(1, "Ana", true);
    s.regalar("cta1", 9000);
    for id in COLGANTES {
        assert!(s.comprar(c, id, 100, "").dice("Listo"));
    }
    let v = s.cmd(c, "TIENDA COFRE VER 3").cofre().clone();
    assert_eq!(v.colgante.1, 0, "sin garantía");
    let p = v.premios.iter().find(|p| p.detalle.contains("todos los colgantes")).unwrap();
    assert_eq!((p.nombre.as_str(), p.partes), ("10 fragmentos", PARTES / 5));
    let r = s.abrir(c, |p| p.detalle.contains("todos los colgantes"));
    assert_eq!((r.salio().1, r.cofre().fragmentos), ("10 fragmentos", 10));
}

#[test]
fn las_garantias_se_cumplen_jugando() {
    let mut s = Srv::con_cofre("");
    let c = s.pj(1, "Ana", true);
    s.regalar("cta1", 50_000);
    let d = s.w.data.cofre_legion.as_mut().unwrap();
    (d.por_dia, d.por_mes) = (200, 200);
    s.w.premium.cofre_numero = Some((s.numero(c, |p| p.que == que::FRAGMENTOS), 0));
    let mut salio = Vec::new();
    for i in 0..60 {
        // La fila de los colgantes se va achicando: el número se busca de nuevo.
        s.w.premium.cofre_numero = Some((s.numero(c, |p| p.que == que::FRAGMENTOS && p.detalle.is_empty()), 0));
        let r = s.abrir_con(c, &format!("garantia{i:04}"));
        salio.push(r.salio().0);
    }
    let donde = |q| salio.iter().enumerate().filter(move |(_, &x)| x == q).map(|(i, _)| i + 1).collect::<Vec<_>>();
    // Con los cuatro colgantes ya no hay garantía.
    assert_eq!((donde(que::COLGANTE), donde(que::ARMA)), (vec![10, 20, 30, 40], vec![50]));
}

/// Si las dos garantías caen en el mismo cofre sale el arma, y la ventana lo dice desde antes.
#[test]
fn las_dos_garantias_a_la_vez() {
    let mut s = Srv::con_cofre("");
    let c = s.pj(1, "Ana", true);
    s.regalar("cta1", 5000);
    let d = s.w.data.cofre_legion.as_mut().unwrap();
    (d.por_dia, d.garantia_colgante, d.garantia_arma) = (30, 4, 4);
    let n = s.numero(c, |p| p.que == que::FRAGMENTOS && p.detalle.is_empty());
    s.w.premium.cofre_numero = Some((n, 0));
    let mut va = Vec::new();
    for i in 0..6 {
        let v = s.cmd(c, "TIENDA").cofre().clone();
        let faltan = |x: (u8, u8)| x.1.saturating_sub(x.0).max(1);
        va.push((faltan(v.colgante), faltan(v.arma), s.abrir_con(c, &format!("empate{i:04}")).salio().0));
    }
    let f = que::FRAGMENTOS;
    assert_eq!(va, [(5, 4, f), (4, 3, f), (3, 2, f), (2, 1, que::ARMA), (1, 4, que::COLGANTE), (4, 3, f)]);
}

/// Con dos personajes de la cuenta conectados, al otro se le actualiza lo que puede salir.
#[test]
fn el_otro_personaje_de_la_cuenta_ve_la_tabla_al_dia() {
    let mut s = Srv::con_cofre("");
    let a = s.pj(1, "Ana", true);
    s.regalar("cta1", 1000);
    let b = 5;
    s.cuenta(b, 1, true);
    s.crear(b, 1, "Carla");
    s.cmd(b, "TIENDA");
    s.drain(b);
    s.abrir(a, |p| p.que == que::COLGANTE);
    let r = s.drain(b);
    assert_eq!((r.cofre().premios.iter().filter(|p| p.que == que::COLGANTE).count(), r.tienda().saldo()), (3, 750));
    assert!(r.cofre().salio.is_none());
}

#[test]
fn lo_que_no_entra_espera() {
    let mut s = Srv::con_cofre("");
    let c = s.pj(1, "Ana", true);
    s.regalar("cta1", 1000);
    s.llenar(c);
    let r = s.abrir(c, |p| p.que == que::ARMA);
    let e = r.cofre().espera.clone();
    assert!(r.dice("queda esperando") && s.lleva(c, JURAMENTO) == 0);
    assert_eq!((e.len(), e[0].objeto, e[0].cantidad), (1, JURAMENTO, 1));
    let retirar = format!("TIENDA COFRE RETIRAR {}", e[0].id);
    // Sin lugar ni se anota: el corte de prueba, que va después de anotarlo, no llega a pasar.
    s.w.premium.cofre_corte = Some(CorteCofre::Anotado);
    assert!(s.cmd(c, &retirar).dice("No tenés lugar"));
    s.w.premium.cofre_corte = None;
    // Comerciando no: el inventario se está mostrando en otra ventana.
    s.vaciar(c);
    s.u(c).flags.comerciando = true;
    assert!(s.cmd(c, &retirar).dice("comerciando"));
    s.u(c).flags.comerciando = false;
    // Otra cuenta no lo saca.
    let d = s.pj(2, "Beto", true);
    assert!(s.cmd(d, &retirar).dice("ya lo retiraste"));
    // Y otro personaje de la misma cuenta, sí.
    s.salir(c);
    s.cuenta(c, 1, true);
    s.crear(c, 1, "Carla");
    let r = s.cmd(c, &retirar);
    assert_eq!((s.lleva(c, JURAMENTO), r.cofre().espera.len()), (1, 0));
    assert!(s.cmd(c, &retirar).dice("ya lo retiraste") && s.lleva(c, JURAMENTO) == 1);
    // Con el oro al tope, espera.
    s.u(c).stats.gld = 89_900_000;
    let r = s.abrir(c, |p| p.que == que::ORO);
    assert_eq!((r.cofre().espera.len(), s.u(c).stats.gld), (1, 89_900_000));
    s.u(c).stats.gld = 0;
    s.cmd(c, &format!("TIENDA COFRE RETIRAR {}", r.cofre().espera[0].id));
    assert_eq!(s.u(c).stats.gld, 300_000);
}

#[test]
fn un_corte_no_duplica_ni_pierde() {
    for (corte, llego) in [(CorteCofre::Anotado, 0), (CorteCofre::Guardado, 1)] {
        let mut s = Srv::con_cofre("");
        let c = s.pj(1, "Ana", true);
        s.regalar("cta1", 1000);
        s.vaciar(c);
        let ui = s.ui(c);
        s.w.save_user(ui, "ANA", "", "");
        s.w.premium.cofre_corte = Some(corte);
        s.abrir(c, |p| p.que == que::ARMA);
        // Se cae: lo que no se guardó no existe.
        s.reiniciar_con_cofre();
        s.cuenta(c, 1, true);
        s.entrar(c, 1, "Ana");
        assert_eq!(s.lleva(c, JURAMENTO), llego, "{corte:?}");
        let e = s.cmd(c, "TIENDA").cofre().espera.clone();
        assert_eq!(e.len(), 1 - llego as usize, "{corte:?}");
        if let Some(e) = e.first() {
            s.cmd(c, &format!("TIENDA COFRE RETIRAR {}", e.id));
        }
        assert_eq!((s.lleva(c, JURAMENTO), s.cmd(c, "TIENDA").cofre().espera.len(), s.saldo("cta1")), (1, 0, 750), "{corte:?}");
    }
}

#[test]
fn el_libro_de_una_copia_vieja_no_lo_da_dos_veces() {
    let mut s = Srv::con_cofre("");
    let c = s.pj(1, "Ana", true);
    s.regalar("cta1", 1000);
    s.llenar(c);
    let id = s.abrir(c, |p| p.que == que::ARMA).cofre().espera[0].id;
    let copia = s.save.join("antes.db");
    s.w.premium.libro.as_ref().unwrap().copiar(&copia).unwrap();
    s.vaciar(c);
    s.cmd(c, &format!("TIENDA COFRE RETIRAR {id}"));
    assert_eq!(s.lleva(c, JURAMENTO), 1);
    s.w.premium.libro = Some(ao_creditos::Libro::abrir(&copia).unwrap());
    let r = s.cmd(c, &format!("TIENDA COFRE RETIRAR {id}"));
    assert_eq!((s.lleva(c, JURAMENTO), r.cofre().espera.len()), (1, 0));
}

#[test]
fn el_staff_no_abre_y_se_puede_apagar() {
    let mut s = Srv::con_cofre("");
    let c = s.pj(1, "Ana", true);
    s.regalar("cta1", 1000);
    // Alcanza con que otro personaje de la cuenta sea del staff.
    let dios = ProfileFile::load(&s.w.paths.staff_ini()).get("Dioses", "Dios1");
    let path = s.w.paths.account("cta1");
    let mut f = ProfileFile::load(&path);
    f.set("PJS", "NumPjs", Some("2"));
    f.set("PJS", "PJ2", Some(dios.trim_start_matches(['*', '+'])));
    f.save(&path).unwrap();
    let r = s.abrir_con(c, "pedido0001");
    assert!(r.dice("staff") && r.cofre().motivo.contains("staff") && s.saldo("cta1") == 1000, "{r:?}");
    s.fragmentos("cta1", 500);
    assert!(s.cmd(c, &format!("TIENDA COFRE CANJEAR {JURAMENTO} pedido0002 240")).dice("staff"));
    let mut s = Srv::con_cofre("[premium]\ncofres = false");
    let c = s.pj(1, "Ana", true);
    s.regalar("cta1", 1000);
    let r = s.cmd(c, "TIENDA");
    assert!(!r.extras.iter().any(|p| matches!(p, PaqueteExtra::Cofre(_))) && r.tienda().saldo() == 1000);
    assert!(s.abrir_con(c, "pedido0001").dice("no está disponible") && s.saldo("cta1") == 1000);
    // Con los comprados también, si se decide.
    let mut s = Srv::con_cofre("[premium]\ncofres_solo_regalo = false");
    let c = s.pj(1, "Ana", true);
    s.w.premium.libro.as_mut().unwrap().acreditar("cta1", Bolsillo::Comprados, 250, "pago", "", "", None, 1).unwrap();
    assert!(!s.cmd(c, "TIENDA").cofre().solo_regalo);
    assert!(s.abrir_con(c, "pedido0001").cofre().salio.is_some() && s.saldo("cta1") == 0);
}

#[test]
fn los_fragmentos_se_cambian_por_armas() {
    let mut s = Srv::con_cofre("");
    let c = s.pj(1, "Ana", true);
    s.vaciar(c);
    s.fragmentos("cta1", 721);
    let v = s.cmd(c, "TIENDA COFRE VER 3").cofre().clone();
    assert_eq!(v.canjes.iter().map(|x| (x.objeto, x.cuesta, x.legendaria)).collect::<Vec<_>>(), [(JURAMENTO, 240, false), (FILO, 480, true), (INVIERNO, 480, true)]);
    let canje = |s: &mut Srv, args: &str| s.cmd(c, &format!("TIENDA COFRE CANJEAR {args}"));
    assert!(canje(&mut s, "2 pedido0001 240").dice("no se cambia"));
    assert!(canje(&mut s, &format!("{FILO} pedido0001 240")).dice("Ahora cuesta 480"));
    let r = canje(&mut s, &format!("{FILO} pedido0001 480"));
    assert_eq!((r.cofre().fragmentos, s.lleva(c, FILO)), (241, 1));
    // Repetido no gasta de nuevo.
    let r = canje(&mut s, &format!("{FILO} pedido0001 480"));
    assert_eq!((r.cofre().fragmentos, s.lleva(c, FILO)), (241, 1));
    canje(&mut s, &format!("{JURAMENTO} pedido0002 240"));
    assert!(canje(&mut s, &format!("{JURAMENTO} pedido0003 240")).dice("No te alcanzan"));
    assert_eq!((s.lleva(c, JURAMENTO), s.cmd(c, "TIENDA").cofre().fragmentos), (1, 1));
}

#[test]
fn los_jefes_dan_fragmentos_una_vez_por_cuenta() {
    let mut s = Srv::con_cofre("");
    // Sin los Cofres de Reliquias, que también dan.
    let sueltan = s.w.data.drop_global.take().unwrap();
    let jefes = s.w.data.cofre_legion.as_ref().unwrap().fragmentos.jefes.clone();
    let (&jefe, &cuantos) = jefes.iter().find(|x| *x.1 == 5).unwrap();
    let conns: Vec<i32> = ["Ana", "Beto", "Caro", "Dani"].iter().enumerate().map(|(k, n)| s.pj(1 + k as i32, n, true)).collect();
    let uis: Vec<i16> = conns.iter().map(|&c| s.ui(c)).collect();
    let p = s.w.users[uis[0] as usize].pos;
    for &u in &uis {
        s.w.users[u as usize].stats.elv = 50;
        s.w.users[u as usize].pos = p;
    }
    let matar = |s: &mut Srv, dano: [i32; 4]| {
        let ni = s.w.spawn_npc(jefe as i16, WorldPos { x: p.x + 2, ..p }, false, false).unwrap();
        assert!(ni > 0 && s.w.npcs[ni as usize].flags.reaparece_min > 0, "{jefe}");
        for (u, d) in uis.iter().zip(dano) {
            s.w.sumar_amenaza(ni, *u, d);
        }
        s.w.npcs[ni as usize].pos = p;
        s.w.muere_npc(ni, uis[0]);
        conns.iter().map(|&c| s.drain(c)).collect::<Vec<_>>()
    };
    let tiene = |s: &mut Srv| (1..=4).map(|k| s.w.premium.libro.as_ref().unwrap().cofres_de(&format!("cta{k}"), 0, 0).unwrap().fragmentos).collect::<Vec<_>>();
    // El último golpe no alcanza: sin pelear, desde el nivel 40.
    let st = &mut s.w.users[uis[0] as usize].stats;
    (st.elv, st.elu) = (39, 2_000_000_000); // Que la experiencia del jefe no lo suba.
    matar(&mut s, [100, 50_000, 0, 0]);
    assert_eq!(tiene(&mut s), [0, 5, 0, 0]);
    // El que peleó, de cualquier nivel. El cuarto casi no le pegó.
    let r = matar(&mut s, [50_000, 40_000, 9000, 100]);
    assert_eq!(tiene(&mut s), [5, 6, 5, 0]);
    assert!(r[0].dice("+5 fragmentos: ya tenés 5") && !r[3].dice("fragmentos"));
    assert_eq!(cuantos, 5);
    // Hasta 6 por día, y mañana de nuevo.
    matar(&mut s, [50_000, 0, 0, 0]);
    let r = matar(&mut s, [50_000, 0, 0, 0]);
    assert!(r[0].dice("Hoy ya juntaste"));
    assert_eq!(tiene(&mut s), [6, 6, 5, 0]);
    s.w.premium.desfase_s += DIA;
    matar(&mut s, [50_000, 0, 0, 0]);
    assert_eq!(tiene(&mut s), [11, 6, 5, 0]);
    // Encontrar un Cofre de Reliquias, sí: a todo el que lo encuentra, aunque ya tenga los del día.
    s.w.data.drop_global = Some(ao_data::drop_global::DropGlobal { cofres: vec![(2090, 1e9)], ..sueltan });
    let r = matar(&mut s, [50_000, 0, 0, 0]);
    s.w.data.drop_global = None;
    assert!(r[0].dice("¡Encontraste un") && r[0].dice("+10 fragmentos: ya tenés"), "{:?}", r[0].msgs);
    let van = tiene(&mut s)[0];
    assert!((21..=22).contains(&van), "{van}");
    // Una criatura cualquiera no da.
    let otra = (1..700).find(|n| !jefes.contains_key(n) && s.w.data.npcs_dat.as_ref().unwrap().key_exists(&format!("NPC{n}"))).unwrap();
    let ni = s.w.spawn_npc(otra as i16, WorldPos { x: p.x + 2, ..p }, false, false).unwrap();
    s.w.muere_npc(ni, uis[0]);
    assert_eq!(tiene(&mut s)[0], van);
}

#[test]
fn las_armas_se_comercian_pero_no_se_caen_ni_se_roban_ni_van_por_plata() {
    let mut s = Srv::con_cofre("");
    let c = s.pj(1, "Ana", true);
    let ui = s.ui(c);
    s.vaciar(c);
    s.u(c).stats.elv = 50;
    let comun = (1..500).find(|&i| s.w.obj(i).is_ok_and(|o| o.obj_type == 2 && o.newbie == 0) && s.w.item_se_cae(i).unwrap()).unwrap();
    for (i, oi) in [JURAMENTO, FILO, comun].into_iter().enumerate() {
        s.u(c).invent.object[i] = UserObj { obj_index: oi, amount: 1, ..Default::default() };
    }
    assert!(s.w.item_se_cae(JURAMENTO).unwrap(), "se puede subastar y mandar por correo");
    assert!(!s.w.obj_es_robable(ui, 1).unwrap() && s.w.obj_es_robable(ui, 3).unwrap());
    s.w.tirar_todos_los_items(ui).unwrap();
    assert_eq!([JURAMENTO, FILO, comun].map(|oi| s.lleva(c, oi)), [1, 1, 0]);
    // Todas las del cofre llevan los dos datos, piden nivel 50 y son de las clases que dicen.
    let d: CofreLegion = s.w.data.cofre_legion.clone().unwrap();
    for &oi in d.armas.iter().chain(&d.legendarias) {
        let o = s.w.obj(oi).unwrap();
        assert!(o.queda_al_morir && o.sin_mercado && o.min_elv == 50 && o.newbie == 0, "{}", o.name);
        assert_eq!(o.potenciador.is_some(), d.legendarias.contains(&oi), "{}", o.name);
    }
}

#[test]
fn el_cofre_de_verdad() {
    let mut s = Srv::con("");
    s.w.data.tienda = ao_data::tienda::load_tienda(&s.w.paths);
    let d = s.w.data.cofre_legion.clone().expect("no cargó Dat/Cofres.dat");
    assert_eq!((d.precio, d.por_dia, d.por_mes, d.garantia_colgante, d.garantia_arma, d.armas.len(), d.legendarias.len()), (250, 10, 30, 10, 50, 12, 8));
    assert!(d.colgantes.iter().all(|&x| s.w.data.tienda.producto(x).unwrap().tipo == ao_data::tienda::Tipo::Colgante) && d.colgantes.len() == 4);
    let c = s.pj(1, "Ana", true);
    let v = s.cmd(c, "TIENDA").cofre().clone();
    // Las doce que pelean; las de oficios no.
    let pelean: Vec<u8> = (1..=10).chain([17, 18]).collect();
    assert_eq!(v.clases, pelean);
    let mut armas = Vec::new();
    for k in pelean {
        let v = s.cmd(c, &format!("TIENDA COFRE VER {k}")).cofre().clone();
        assert_eq!((v.clase, v.premios.iter().map(|p| p.partes).sum::<i32>()), (k, PARTES));
        let de = |q: u8| v.premios.iter().filter(|p| p.que == q).map(|p| p.partes).sum::<i32>() * 100 / PARTES;
        assert_eq!([que::COLGANTE, que::ARMA, que::LEGENDARIA, que::ORO, que::SKIN].map(de), [20, 2, 1, 10, 5]);
        armas.push(v.premios.iter().find(|p| p.que == que::ARMA).unwrap().objeto);
        assert!(v.premios.iter().all(|p| !p.nombre.is_empty()));
    }
    armas.sort_unstable();
    armas.dedup();
    assert_eq!(armas.len(), 12, "una distinta para cada clase");
    // Los jefes que dan existen y son jefes.
    for (&n, &da) in &d.fragmentos.jefes {
        let p = s.w.users[s.ui(c) as usize].pos;
        let ni = s.w.spawn_npc(n as i16, p, false, false).unwrap();
        assert!(s.w.npcs[ni as usize].flags.reaparece_min > 0 && (2..=5).contains(&da), "{n}");
        s.w.quitar_npc(ni);
    }
}

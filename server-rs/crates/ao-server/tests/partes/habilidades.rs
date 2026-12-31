//! D-627 (P-292): las habilidades de las clases guerreras, con los datos de verdad.

use super::*;
use ao_data::consts::class;
use ao_game::habilidades::{ESPERA_COMUN_MS, PARTE_CRIATURAS, TOPE_GOLPE_PCT};

const CADENAS: i16 = 156;
const GRITO: i16 = 157;
const ALIENTO: i16 = 158;
const MURO: i16 = 159;
const SED: i16 = 163;
const HIERBAS: i16 = 166;
const OJO: i16 = 167;
const PUNTO_DEBIL: i16 = 172;
const ESCURRIRSE: i16 = 176;
const INMOVILIZAR: i16 = 24;
/// Todas.
const TODAS: std::ops::RangeInclusive<i16> = 156..=177;

const GUERRERO: u8 = class::GUERRERO;
const MAGO: u8 = class::MAGO;

impl Srv {
    /// Lo pone en el libro y devuelve su lugar.
    fn saber(&mut self, ui: i16, h: i16) -> u8 {
        let v = &mut self.w.users[ui as usize].stats.user_hechizos;
        let i = v.iter().position(|&x| x == h || x == 0).unwrap();
        v[i] = h;
        i as u8 + 1
    }

    /// La elige y la lanza, como un clic en *Lanzar*.
    fn usar(&mut self, (c, ui): (i32, i16), h: i16) -> Vec<String> {
        let spell = self.saber(ui, h);
        let mut m = self.enviar(c, &ClientPacket::CastSpell { spell });
        m.extend(self.enviar(c, &ClientPacket::Work { skill: skill::MAGIA }));
        m
    }

    /// Con la vida y la energía llenas, y sin nada en marcha.
    fn descansado(&mut self, ui: i16) {
        let u = &mut self.w.users[ui as usize];
        (u.stats.min_hp, u.stats.min_sta, u.habilidades) = (u.stats.max_hp, u.stats.max_sta, Default::default());
    }

    fn hp(&self, ui: i16) -> i32 {
        self.w.users[ui as usize].stats.min_hp as i32
    }

    /// Lo que le saca un golpe de `a` a `b`, siempre con la misma suerte.
    fn golpe(&mut self, a: i16, b: i16) -> i32 {
        let suerte = self.w.rng.clone();
        self.w.users[b as usize].stats.min_hp = self.w.users[b as usize].stats.max_hp;
        self.w.user_dano_user(a, b).unwrap();
        self.w.rng = suerte;
        self.w.users[b as usize].stats.max_hp as i32 - self.hp(b)
    }
}

/// Un guerrero y otro de clase `clase` y nivel 50, uno al lado del otro en una ciudad.
fn dos(s: &mut Srv, clase: u8) -> ((i32, i16), (i32, i16)) {
    let (a, b) = (s.pj(1, "Brutus", GUERRERO, 50), s.pj(2, "Blanco", clase, 50));
    let p = s.plaza(59, 2);
    s.llevar(a.1, p);
    s.llevar(b.1, WorldPos { x: p.x + 1, ..p });
    s.descansado(a.1);
    s.descansado(b.1);
    (a, b)
}

#[test]
fn se_aprenden_sin_mana_y_cada_clase_las_suyas() {
    let mut s = Srv::nuevo("");
    let (c, ui) = s.pj(1, "Brutus", GUERRERO, 15);
    assert_eq!(s.w.users[ui as usize].stats.max_man, 0);
    let leer = |s: &mut Srv, oi: i16| {
        let inv = &mut s.w.users[ui as usize].invent.object[4];
        (inv.obj_index, inv.amount, inv.equipped) = (oi, 1, 0);
        s.enviar(c, &ClientPacket::UseItem { slot: 5 })
    };
    let de = |s: &Srv, h: i16| (1..=s.w.data.objs.num()).find(|&i| s.w.data.objs.get(i as i32).is_ok_and(|o| o.obj_type == 24 && o.hechizo_index == h)).unwrap();
    let (grito, dardo, pulso) = (de(&s, GRITO), de(&s, 2), de(&s, 160));
    let sabe = |s: &Srv, h: i16| s.w.users[ui as usize].stats.user_hechizos.contains(&h);
    leer(&mut s, grito);
    assert!(!sabe(&s, GRITO), "pide nivel 16");
    s.w.users[ui as usize].stats.elv = 16;
    leer(&mut s, grito);
    assert!(sabe(&s, GRITO));
    // Un hechizo común sigue siendo para los que tienen maná.
    leer(&mut s, dardo);
    assert!(!sabe(&s, 2));
    s.w.users[ui as usize].stats.elv = 50;
    leer(&mut s, pulso);
    assert!(!sabe(&s, 160), "es del mercenario");

    // Todas tienen quién las use, y ninguna es de una clase de magia pura ni de trabajo.
    for h in TODAS {
        let oi = de(&s, h);
        let mut clases = Vec::new();
        for clase in 1..=18 {
            s.w.users[ui as usize].clase = clase;
            if s.w.clase_puede_usar_item(ui, oi) {
                clases.push(clase as u8);
            }
        }
        assert_eq!(clases.len(), if h == CADENAS { 5 } else { 1 }, "hechizo {h}: {clases:?}");
        assert!(clases.iter().all(|c| [3, 4, 5, 8, 9, 10, 17].contains(c)), "hechizo {h}: {clases:?}");
    }
}

#[test]
fn los_datos_respetan_las_reglas() {
    let s = Srv::nuevo("");
    let mut acelera = std::collections::BTreeMap::<&str, f64>::new();
    for h in TODAS {
        let sp = s.w.data.spells.get(h as i32).unwrap();
        let a = sp.habilidad;
        assert!(sp.es_habilidad() && sp.auto_lanzar == 1, "{}", sp.nombre);
        assert_eq!((sp.mana_requerido, sp.min_skill, sp.sta_requerido), (0, 0, 0), "{}", sp.nombre);
        assert!(a.espera_ms >= 40_000 && a.efecto_ms <= 6000 && (a.efecto_ms as u32) < ESPERA_COMUN_MS, "{}", sp.nombre);
        assert!(a.vida_pct > 0 || a.energia_pct > 0, "{} es gratis", sp.nombre);
        // Lo que acelera la subida: el golpe más fuerte, un tercio, durante lo que dura.
        if a.golpe_pct > 0 {
            let clase = match h {
                157..=159 => "Guerrero",
                160..=162 => "Mercenario",
                163..=165 => "Gladiador",
                169..=171 => "Paladín",
                172..=174 => "Asesino",
                _ => "Ladrón",
            };
            *acelera.entry(clase).or_default() += a.golpe_pct as f64 / PARTE_CRIATURAS as f64 * a.efecto_ms as f64 / a.espera_ms as f64;
        }
    }
    assert!(acelera.values().all(|&x| x <= 5.0), "{acelera:?}");
}

/// Las 22, una por una: cobran lo que dicen, hacen lo suyo y se terminan.
#[test]
fn todas_andan() {
    let mut s = Srv::nuevo("");
    let r = reloj(&mut s);
    let yo = s.pj(1, "Brutus", GUERRERO, 50);
    let ui = yo.1;
    for h in TODAS {
        let sp = s.w.data.spells.get(h as i32).unwrap().clone();
        let a = sp.habilidad;
        s.descansado(ui);
        let u = &mut s.w.users[ui as usize];
        u.flags.paralizado = (sp.remover_paralisis == 1) as u8;
        u.stats.min_hp = u.stats.max_hp - (a.cura_pct > 0) as i16 * u.stats.max_hp / 2;
        let (max, antes, sta) = (u.stats.max_hp as i32, u.stats.min_hp as i32, u.stats.max_sta as i32);
        let m = s.usar(yo, h);
        let u = &s.w.users[ui as usize];
        assert_eq!(u.stats.min_hp as i32, antes - max * a.vida_pct / 100 + max * a.cura_pct / 100, "{}: {m:?}", sp.nombre);
        assert_eq!(u.stats.min_sta as i32, sta - sta * a.energia_pct / 100, "{}: {m:?}", sp.nombre);
        assert_eq!((u.habilidades.activa, u.habilidades.aciertos), if a.efecto_ms > 0 { (h, a.aciertos) } else { (0, 0) }, "{}", sp.nombre);
        assert!(!sp.propio_msg.is_empty() && dice(&m, &sp.propio_msg), "{}: {m:?}", sp.nombre);
        assert_eq!(u.flags.paralizado, 0);
        r.fetch_add(a.efecto_ms as u32, Ordering::SeqCst);
        s.w.game_timer();
        assert_eq!(s.w.users[ui as usize].habilidades.activa, 0, "{}", sp.nombre);
        r.fetch_add(ESPERA_COMUN_MS, Ordering::SeqCst);
    }
}

#[test]
fn cuestan_vida_o_energia_y_hay_que_esperar() {
    let mut s = Srv::nuevo("");
    let r = reloj(&mut s);
    let yo = s.pj(1, "Brutus", GUERRERO, 50);
    let ui = yo.1;
    let u = |s: &Srv| s.w.users[ui as usize].clone();
    let max = u(&s).stats.max_hp as i32;
    let costo = max / 10;
    // Con lo justo no alcanza: nunca mata al que la usa.
    s.w.users[ui as usize].stats.min_hp = costo as i16;
    assert!(dice(&s.usar(yo, GRITO), "No te queda vida"));
    assert_eq!((s.hp(ui), u(&s).habilidades.activa), (costo, 0));
    s.w.users[ui as usize].stats.min_hp = costo as i16 + 1;
    s.usar(yo, GRITO);
    assert_eq!((s.hp(ui), u(&s).habilidades.activa), (1, GRITO));

    // Otra, recién a los 10 s; la misma, a los 45. El aviso no se repite con el macro apretado.
    let st = &mut s.w.users[ui as usize].stats;
    (st.min_hp, st.min_sta) = (50, st.max_sta);
    r.fetch_add(ESPERA_COMUN_MS - 1000, Ordering::SeqCst);
    assert!(dice(&s.usar(yo, ALIENTO), "1 s para usar otra"));
    assert!(s.usar(yo, ALIENTO).is_empty());
    let sta = u(&s).stats;
    r.fetch_add(1000, Ordering::SeqCst);
    s.usar(yo, ALIENTO);
    assert_eq!(s.hp(ui), 50 + max / 5);
    assert_eq!(u(&s).stats.min_sta, sta.min_sta - (sta.max_sta as i32 * 60 / 100) as i16);
    r.fetch_add(34_000, Ordering::SeqCst);
    assert!(dice(&s.usar(yo, GRITO), "Podés volver a usar Grito de guerra en 1 s"));
    // Salir y entrar no es un atajo.
    s.w.close_user(ui);
    s.w.take_outbox();
    s.w.accept(50, "10.8.0.50");
    s.enviar(50, &ClientPacket::ConnectAccount { user_name: "cta1".into(), user_password: "clave".into() });
    s.enviar(50, &ClientPacket::LoginExistingChar { user_name: "Brutus".into(), cuenta: "cta1".into() });
    let otra = (50, s.w.sock_slots[&50]);
    s.w.users[otra.1 as usize].flags.modo_combate = true;
    assert!(dice(&s.usar(otra, GRITO), "Podés volver a usar"));
    r.fetch_add(1000, Ordering::SeqCst);
    s.usar(otra, GRITO);
    assert_eq!(s.w.users[otra.1 as usize].habilidades.activa, GRITO);
    // Se pasa sola, y se avisa.
    r.fetch_add(6000, Ordering::SeqCst);
    s.w.game_timer();
    assert!(dice(&s.drain(50), "se te pasó el efecto"));
    assert_eq!(s.w.users[otra.1 as usize].habilidades.activa, 0);

    // Sin energía, sin modo combate, meditando o muerto no sale ni cobra.
    s.descansado(otra.1);
    let vida = s.hp(otra.1);
    s.w.users[otra.1 as usize].stats.min_sta = 1;
    assert!(dice(&s.usar(otra, MURO), "muy cansado"));
    s.w.users[otra.1 as usize].flags.modo_combate = false;
    r.fetch_add(1000, Ordering::SeqCst);
    assert!(dice(&s.usar(otra, GRITO), "modo combate"));
    assert_eq!(s.hp(otra.1), vida);
}

#[test]
fn el_golpe_sube_con_tope_y_a_las_criaturas_un_tercio() {
    let mut s = Srv::nuevo("");
    let (a, b) = dos(&mut s, GUERRERO);
    let normal = s.golpe(a.1, b.1);
    assert!(normal > 20, "{normal}");
    s.usar(a, GRITO);
    assert_eq!(s.golpe(a.1, b.1), normal + normal * 40 / 100);
    // El que gritó recibe un 15 % más, de golpes…
    let al_que_grita = s.golpe(b.1, a.1);
    s.descansado(a.1);
    let sin = s.golpe(b.1, a.1);
    assert_eq!(al_que_grita, sin - sin * -15 / 100);
    // …y con Muro de acero, un 30 % menos, pero pega un 20 % menos.
    s.usar(a, MURO);
    assert_eq!(s.golpe(b.1, a.1), sin - sin * 30 / 100);
    assert_eq!(s.golpe(a.1, b.1), normal - normal * 20 / 100);

    // Al que tiene poca vida: la suba para en el 85 %, y un golpe que ya pasaba de ahí queda igual.
    s.descansado(a.1);
    s.usar(a, GRITO);
    for vida in [normal * 5 / 4, normal * 11 / 10, normal] {
        s.w.users[b.1 as usize].stats.max_hp = vida as i16;
        let tope = vida * TOPE_GOLPE_PCT / 100;
        let suerte = s.w.rng.clone();
        s.w.users[b.1 as usize].stats.min_hp = 30_000;
        s.w.user_dano_user(a.1, b.1).unwrap();
        s.w.rng = suerte;
        assert_eq!(30_000 - s.hp(b.1), tope.max(normal), "vida {vida}");
    }

    // A una criatura.
    let p = s.w.users[a.1 as usize].pos;
    let ni = s.w.spawn_npc(501, WorldPos { y: p.y + 1, ..p }, false, false).unwrap();
    let pega = |s: &mut Srv| {
        s.w.npcs[ni as usize].stats.min_hp = 1_000_000;
        let suerte = s.w.rng.clone();
        s.w.user_dano_npc(a.1, ni).unwrap();
        s.w.rng = suerte;
        1_000_000 - s.w.npcs[ni as usize].stats.min_hp
    };
    let con = pega(&mut s);
    s.descansado(a.1);
    let sin = pega(&mut s);
    assert_eq!(con, sin + sin * (40 / PARTE_CRIATURAS) / 100);
}

#[test]
fn los_proximos_ataques_no_fallan() {
    let mut s = Srv::nuevo("");
    let r = reloj(&mut s);
    let (a, b) = dos(&mut s, GUERRERO);
    // Contra uno imposible de acertar: queda el 10 % de siempre.
    s.w.users[b.1 as usize].stats.user_skills = [100; 27];
    s.w.users[b.1 as usize].stats.user_atributos[1] = 35;
    s.w.users[a.1 as usize].stats.user_skills = [0; 27];
    let entran = |s: &mut Srv, n: usize| (0..n).filter(|_| s.w.usuario_impacto(a.1, b.1).unwrap()).count();
    let pocos = entran(&mut s, 400);
    assert!(pocos < 200, "{pocos}");
    s.usar(a, OJO);
    let aciertos = |s: &Srv| s.w.users[a.1 as usize].habilidades.aciertos;
    assert_eq!(aciertos(&s), 3);
    for quedan in [2, 1, 0] {
        assert!(s.w.usuario_impacto(a.1, b.1).unwrap());
        s.golpe(a.1, b.1);
        assert_eq!(aciertos(&s), quedan);
    }
    // El cuarto vuelve a ser como siempre, y lo que pagó sigue hasta que se pasa.
    assert!(entran(&mut s, 400) < 200);
    assert_eq!(s.w.users[a.1 as usize].habilidades.activa, OJO);
    // Los que no usa en 6 s se pierden.
    s.descansado(a.1);
    s.usar(a, OJO);
    r.fetch_add(6000, Ordering::SeqCst);
    assert!(entran(&mut s, 400) < 200);
}

#[test]
fn esquivar_baja_la_punteria_del_otro() {
    let mut s = Srv::nuevo("");
    let (a, b) = dos(&mut s, class::LADRON);
    let entran = |s: &mut Srv| (0..3000).filter(|_| s.w.usuario_impacto(a.1, b.1).unwrap()).count() as i32 / 30;
    let antes = entran(&mut s);
    s.usar(b, ESCURRIRSE);
    let con = entran(&mut s);
    assert!(((antes - 30).max(10) - con).abs() <= 4, "{antes} % y {con} %");
    // Al que no falla no lo esquiva.
    s.usar(a, OJO);
    assert!(s.w.usuario_impacto(a.1, b.1).unwrap());
}

#[test]
fn curan_y_roban_vida_sin_pasarse() {
    let mut s = Srv::nuevo("");
    let (a, b) = dos(&mut s, GUERRERO);
    let max = s.hp(a.1);
    assert!(dice(&s.usar(a, ALIENTO), "toda la vida"));
    assert_eq!(s.w.users[a.1 as usize].habilidades.esperas, Default::default());
    s.w.users[a.1 as usize].stats.min_hp = max as i16 - 5;
    s.usar(a, ALIENTO);
    assert_eq!(s.hp(a.1), max);
    // Las hierbas sirven también con la vida llena, si hay veneno.
    s.descansado(a.1);
    s.w.users[a.1 as usize].flags.envenenado = 1;
    s.usar(a, HIERBAS);
    assert_eq!((s.w.users[a.1 as usize].flags.envenenado, s.w.users[a.1 as usize].habilidades.activa), (0, 0));

    s.descansado(a.1);
    s.usar(a, SED);
    s.w.users[a.1 as usize].stats.min_hp = 10;
    let hizo = s.golpe(a.1, b.1);
    assert_eq!(s.hp(a.1), 10 + hizo * 25 / 100);
    // No cuenta más que la vida que le quedaba al otro.
    s.w.users[a.1 as usize].stats.min_hp = 10;
    s.w.users[b.1 as usize].stats.min_hp = 8;
    s.w.user_dano_user(a.1, b.1).unwrap();
    assert_eq!(s.hp(a.1), 12);
}

#[test]
fn romper_cadenas_suelta_y_por_3_segundos_no_lo_vuelven_a_paralizar() {
    let mut s = Srv::nuevo("");
    let r = reloj(&mut s);
    let (a, b) = dos(&mut s, MAGO);
    // En Banderbill, abierta a la pelea: el del Caos no está protegido.
    s.w.map_info_mut(59).unwrap().pk = true;
    s.bando(a.1, Faccion::Caos);
    s.bando(b.1, Faccion::Real);
    assert!(dice(&s.usar(a, CADENAS), "te podés mover"));
    s.usar(a, GRITO);
    let paralizar = |s: &mut Srv| {
        let v = s.saber(b.1, INMOVILIZAR);
        s.w.users[b.1 as usize].stats.user_skills = [100; 27];
        (s.w.users[b.1 as usize].stats.max_man, s.w.users[b.1 as usize].stats.min_man) = (2000, 2000);
        let u = &mut s.w.users[b.1 as usize].flags;
        (u.hechizo, u.target_user, u.target_npc) = (v as i16, a.1, 0);
        s.w.lanzar_hechizo(v as i16, b.1).unwrap();
        s.w.users[a.1 as usize].flags.paralizado == 1
    };
    assert!(paralizar(&mut s));
    let antes = s.hp(a.1);
    // Saltea la espera común y corta el grito, pero deja su propia contra.
    s.usar(a, CADENAS);
    let u = &s.w.users[a.1 as usize];
    assert_eq!((u.flags.paralizado, u.flags.inmovilizado, u.counters.paralisis, u.habilidades.activa), (0, 0, 0, CADENAS));
    assert_eq!(s.hp(a.1), antes - u.stats.max_hp as i32 * 30 / 100);
    r.fetch_add(2900, Ordering::SeqCst);
    assert!(!paralizar(&mut s));
    r.fetch_add(200, Ordering::SeqCst);
    assert!(paralizar(&mut s));
}

/// Entrar y salir de una sala no deja las esperas en cero; empezar un duelo, sí, a los dos.
#[test]
fn las_salas_no_son_un_atajo() {
    let mut s = Srv::nuevo("");
    let (a, b) = dos(&mut s, GUERRERO);
    let esperas = |s: &Srv, ui: i16| s.w.users[ui as usize].habilidades.esperas.propias.len();
    s.usar(a, GRITO);
    s.enviar(a.0, &ClientPacket::Death);
    assert_eq!((s.w.users[a.1 as usize].flags.en_death, s.w.users[a.1 as usize].habilidades.activa, esperas(&s, a.1)), (1, 0, 1));
    s.enviar(a.0, &ClientPacket::SinDeath);
    s.enviar(a.0, &ClientPacket::Duelo);
    assert_eq!((s.w.users[a.1 as usize].flags.en_duelo, esperas(&s, a.1)), (1, 1));
    s.enviar(b.0, &ClientPacket::Duelo);
    assert_eq!((s.w.users[b.1 as usize].flags.en_duelo, esperas(&s, a.1)), (1, 0));
}

#[test]
fn descubren_se_cortan_al_morir_y_se_pueden_apagar() {
    let mut s = Srv::nuevo("");
    let r = reloj(&mut s);
    let (a, b) = dos(&mut s, class::ASESINO);
    s.w.users[a.1 as usize].flags.oculto = 1;
    s.usar(a, GRITO);
    assert_eq!(s.w.users[a.1 as usize].flags.oculto, 0);
    s.w.user_die(a.1);
    let h = &s.w.users[a.1 as usize].habilidades;
    assert!(h.activa == 0 && !h.esperas.propias.is_empty());
    s.w.revivir_usuario(a.1);
    s.w.users[a.1 as usize].flags.muerto = 0;
    s.w.users[a.1 as usize].stats.min_hp = 400;
    // La puñalada se calcula sobre el golpe sin la suba.
    s.usar(b, PUNTO_DEBIL);
    assert_eq!(s.w.users[b.1 as usize].habilidades.aciertos, 1);
    s.w.opts.habilidades = false;
    s.descansado(a.1);
    s.w.users[a.1 as usize].flags.paralizado = 1;
    for h in [GRITO, CADENAS] {
        r.fetch_add(3000, Ordering::SeqCst);
        let m = s.usar(a, h);
        assert!(dice(&m, "no están disponibles"), "{h}: {m:?}");
    }
    assert_eq!((s.w.users[a.1 as usize].habilidades.clone(), s.w.users[a.1 as usize].flags.paralizado), (Default::default(), 1));
}

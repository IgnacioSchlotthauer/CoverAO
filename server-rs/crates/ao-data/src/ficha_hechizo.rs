//! D-579 (P-230): qué hace un hechizo, en palabras, sacado de los datos.
//!
//! Lo muestran el botón Info del libro (servidor), la ayuda al pasar el mouse por el libro y los pergaminos (cliente,
//! `ao-publicar`) y la wiki. Así el texto no se desfasa cuando se cambia un número en `Hechizos.dat`.

use crate::spells::Hechizo;

/// Milisegundos de un paso del juego (`GameTimer`).
const PASO_MS: i32 = 40;
/// `DuracionEfecto` que dan los hechizos que suben o bajan atributos (modHechizos.bas).
const SUBE_MS: i32 = 1200 * PASO_MS;
const BAJA_MS: i32 = 700 * PASO_MS;

/// Lo que duran los efectos que no están en `Hechizos.dat`, en milisegundos.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Duraciones {
    /// Parálisis de un jugador (`IntervaloParalizado`).
    pub jugador: i32,
    /// Parálisis de una criatura si el hechizo no dice otra cosa.
    pub criatura: i32,
    /// Lo máximo que dura en una criatura (0 = sin tope).
    pub tope_criatura: i32,
    pub invisible: i32,
    pub invocacion: i32,
}

impl Duraciones {
    pub fn de(paralizado: i16, invisible: i16, timer_ai: i32, tope_criatura: i32) -> Self {
        Duraciones {
            jugador: paralizado as i32 * PASO_MS,
            criatura: paralizado as i32 * timer_ai,
            tope_criatura,
            invisible: invisible as i32 * PASO_MS,
            invocacion: 60_000,
        }
    }
}

/// `3000` → `3 segundos`; `6666` → `7 segundos`.
fn seg(ms: i32) -> String {
    match (ms + 500) / 1000 {
        1 => "1 segundo".into(),
        n => format!("{n} segundos"),
    }
}

fn entre(a: i32, b: i32) -> String {
    if a == b {
        a.to_string()
    } else {
        format!("{a} a {b}")
    }
}

/// `daño + Porcentaje(daño, mult * nivel)`, sin contar el arma, la clase ni la resistencia del otro.
fn a_nivel(h: &Hechizo, mult: i32, nivel: u8) -> String {
    let f = |n: i16| n as i32 + n as i32 * mult * nivel as i32 / 100;
    entre(f(h.min_h_p), f(h.max_h_p))
}

/// Qué hace, una frase por efecto. `nivel` (0 = no se sabe) agrega lo que pega o cura a ese nivel; `npc` y `obj` dan
/// el nombre de lo que invoca o crea.
pub fn efectos(
    h: &Hechizo,
    d: &Duraciones,
    nivel: u8,
    npc: &dyn Fn(i32) -> Option<String>,
    obj: &dyn Fn(i32) -> Option<String>,
) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    if matches!(h.sube_h_p, 1 | 2) {
        // Contra un jugador el nivel suma 2 % (modHechizos.bas:1505); contra una criatura y al curar, 3 %.
        let base = entre(h.min_h_p as i32, h.max_h_p as i32);
        v.push(match (h.sube_h_p, h.target, nivel) {
            (1, _, 0) => format!("Cura {base} de vida, y 3 % más por cada nivel"),
            (1, ..) => format!("Cura {} de vida a tu nivel", a_nivel(h, 3, nivel)),
            (_, 1, 0) => format!("Hace {base} de daño, y 2 % más por cada nivel"),
            (_, 2, 0) => format!("Hace {base} de daño, y 3 % más por cada nivel"),
            (_, _, 0) => format!("Hace {base} de daño, y por cada nivel 3 % más a las criaturas y 2 % más a los jugadores"),
            (_, 1, _) => format!("Hace {} de daño a tu nivel", a_nivel(h, 2, nivel)),
            (_, 2, _) => format!("Hace {} de daño a tu nivel", a_nivel(h, 3, nivel)),
            _ => format!("A tu nivel hace {} de daño a una criatura y {} a un jugador", a_nivel(h, 3, nivel), a_nivel(h, 2, nivel)),
        });
    }
    if h.paraliza > 0 || h.inmoviliza > 0 {
        let en_criatura = match (h.duracion_npc_ms, h.duracion_ms) {
            (0, 0) => d.criatura,
            (0, ms) | (ms, _) => ms,
        };
        let en_criatura = if d.tope_criatura > 0 { en_criatura.min(d.tope_criatura) } else { en_criatura };
        let en_jugador = if h.duracion_ms > 0 { h.duracion_ms } else { d.jugador };
        if h.target != 1 {
            let que = if h.paraliza > 0 { "no se mueve ni ataca" } else { "no camina, pero te pega si estás al lado y sigue lanzando hechizos" };
            v.push(format!("La criatura {que} por {}; un jefe, 3 s y una vez por minuto. No se suma con otra parálisis", seg(en_criatura)));
        }
        if h.target != 2 {
            v.push(format!("El jugador no camina por {}, pero puede pelear; menos si le llevás muchos niveles", seg(en_jugador)));
        }
    }
    if h.ceguera > 0 {
        v.push(format!("Ciega por {}", seg(d.jugador / 3)));
    }
    if h.estupidez > 0 {
        v.push(format!("Confunde: camina para cualquier lado por {}", seg(d.jugador)));
    }
    if h.envenena > 0 {
        let fuerte = if h.envenena >= 5 { "Envenena fuerte" } else { "Envenena" };
        v.push(format!("{fuerte}: saca vida de a poco hasta que se cure"));
    }
    if h.invisibilidad > 0 {
        v.push(if h.invisibilidad_arcana > 0 {
            format!("Invisible por {}, aunque lances hechizos", seg(d.invisible * 2))
        } else {
            format!("Invisible por {}; se corta al atacar o lanzar un hechizo", seg(d.invisible))
        });
    }
    let atributos = [(h.sube_fuerza, h.min_fuerza, h.max_fuerza, "fuerza"), (h.sube_agilidad, h.min_agilidad, h.max_agilidad, "agilidad")];
    for (sube, a, b, cual) in atributos {
        match sube {
            1 => v.push(format!("Suma {} de {cual} por {}, hasta 35", entre(a as i32, b as i32), seg(SUBE_MS))),
            2 => v.push(format!("Quita {} de {cual} por {}", entre(a as i32, b as i32), seg(BAJA_MS))),
            _ => {}
        }
    }
    if h.sube_tipo > 0 && h.max_def != 0 {
        let verbo = if h.max_def > 0 { "Suma" } else { "Quita" };
        v.push(format!("{verbo} {} de defensa por un rato", h.max_def.unsigned_abs()));
    }
    if h.resistencia_magica > 0 {
        v.push(format!("Suma {} de resistencia mágica por un rato", h.resistencia_magica));
    }
    if h.metamorfosis > 0 {
        let t = seg(d.invisible * 2);
        v.push(format!("Cambia tu aspecto por {t}, pero no lo que pegás. Mientras dura no podés cambiar el equipo, montar ni navegar"));
    }
    if h.sanacion > 0 {
        v.push("Saca el veneno, la parálisis, la ceguera y la confusión".into());
    }
    if h.desencantar > 0 {
        v.push("Saca el veneno, la ceguera, la confusión y la metamorfosis".into());
    }
    if h.cura_veneno > 0 {
        v.push("Cura el veneno".into());
    }
    if h.remover_paralisis > 0 {
        v.push("Saca la parálisis y la inmovilización".into());
    }
    if h.remover_estupidez > 0 {
        v.push("Saca la confusión".into());
    }
    habilidad(&h.habilidad, &mut v);
    if h.resucita > 0 {
        v.push("Revive a un jugador con el maná y la energía llenos".into());
    } else if h.revivir > 0 {
        v.push("Revive a un jugador".into());
    }
    if h.resucita_familiar > 0 {
        v.push("Revive al familiar de un jugador, con la mitad de la vida. No sirve para las criaturas domadas".into());
    }
    if h.remueve_invisibilidad_parcial > 0 {
        v.push("Muestra a los invisibles que estén cerca".into());
    }
    if h.invoca > 0 {
        if let Some(n) = npc(h.num_npc as i32) {
            let n = if h.cant > 1 { format!("{} × {n}", h.cant) } else { n };
            v.push(format!("Llama a {n}, que pelea con vos hasta {}", seg(d.invocacion)));
        }
    }
    if h.indice_de_item > 0 {
        if let Some(n) = obj(h.indice_de_item as i32) {
            v.push(format!("Crea {n}"));
        }
    }
    if h.hechizo_de_area > 0 && h.area_efecto > 0 {
        let lado = 2 * h.radio_de_area() + 1;
        v.push(format!("Le pega a todos en un área de {lado} × {lado}"));
        if h.sube_h_p == 1 {
            v.pop();
            v.push(format!("Alcanza a todos en un área de {lado} × {lado}"));
        }
    }
    v
}

/// D-627: lo que hace una habilidad.
fn habilidad(a: &crate::spells::Habilidad, v: &mut Vec<String>) {
    if a.espera_ms == 0 {
        return;
    }
    if a.pausa_ms > 0 {
        v.push(format!("Por {} no te pueden paralizar de nuevo", seg(a.pausa_ms)));
    }
    if a.cura_pct > 0 {
        v.push(format!("Te cura el {} % de tu vida máxima en el acto", a.cura_pct));
    }
    let por = format!("por {}", seg(a.efecto_ms));
    if a.aciertos > 0 {
        let que = if a.aciertos == 1 { "Tu próximo ataque no falla".to_string() } else { format!("Tus próximos {} ataques no fallan", a.aciertos) };
        v.push(format!("{que}. Lo que no uses en {} se pierde", seg(a.efecto_ms)));
    }
    match a.golpe_pct {
        0 => {}
        x if x > 0 => v.push(format!("Tus golpes hacen {x} % más de daño a los jugadores y {} % más a las criaturas, {por}", x / 3)),
        x if a.aciertos > 0 => v.push(format!("Esos ataques hacen {} % menos de daño", -x)),
        x => v.push(format!("Pegás {} % menos {por}", -x)),
    }
    if a.robo_vida_pct > 0 {
        v.push(format!("Te curás el {} % del daño que hacés con el arma, {por}", a.robo_vida_pct));
    }
    if a.esquiva_pct > 0 {
        v.push(format!("Los golpes y las flechas que te tiran tienen {} puntos menos de acertarte {por}. No sirve contra hechizos", a.esquiva_pct));
    }
    match a.defensa_pct {
        0 => {}
        x if x > 0 => v.push(format!("Recibís {x} % menos de golpes y hechizos {por}")),
        x => v.push(format!("A cambio recibís {} % más de golpes y hechizos {por}", -x)),
    }
}

/// Sobre quién se lanza.
pub fn objetivo(h: &Hechizo) -> &'static str {
    match h.target {
        _ if h.auto_lanzar > 0 => "vos mismo (se lanza solo al elegirlo)",
        1 => "jugadores",
        2 => "criaturas, no jugadores",
        3 => "jugadores y criaturas",
        _ => "un lugar del piso",
    }
}

/// Lo que cuesta, a esa clase o a cada una (D-615), y lo que pide.
pub fn costo(h: &Hechizo, clase: Option<i32>) -> String {
    if h.es_habilidad() {
        let a = &h.habilidad;
        let v: Vec<String> = [(a.vida_pct, "vida"), (a.energia_pct, "energía")].iter().filter(|x| x.0 > 0).map(|(p, que)| format!("el {p} % de tu {que}")).collect();
        return format!("Gasta {}, sin maná. Se puede volver a usar a los {}", v.join(" y "), seg(a.espera_ms));
    }
    let mana = match clase {
        None if !h.mana_clase.is_empty() => {
            // Las que gastan lo mismo van juntas, de más a menos.
            let mut v: Vec<(i16, Vec<&str>)> = Vec::new();
            for &(c, m) in &h.mana_clase {
                let n = crate::consts::clase_con_acento(c);
                match v.iter_mut().find(|x| x.0 == m) {
                    Some(x) => x.1.push(n),
                    None => v.push((m, vec![n])),
                }
            }
            v.sort_by_key(|x| std::cmp::Reverse(x.0));
            let v: Vec<String> = v.iter().map(|(m, c)| format!("{} {m}", c.join(" y "))).collect();
            format!("maná según la clase ({})", v.join(", "))
        }
        _ => format!("{} de maná", h.mana_de(clase.unwrap_or(0))),
    };
    let mut s = format!("Gasta {mana} y {} de energía. Pide {} de Magia", h.sta_requerido, h.min_skill);
    if h.nivel_maximo > 0 {
        s += &format!(" y se puede usar hasta el nivel {}", h.nivel_maximo);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d() -> Duraciones {
        Duraciones::de(500, 500, 380, 60_000)
    }

    fn txt(h: &Hechizo, nivel: u8) -> String {
        efectos(h, &d(), nivel, &|n| Some(format!("npc{n}")), &|n| Some(format!("obj{n}"))).join(". ")
    }

    #[test]
    fn dice_cuanto_gasta_cada_clase() {
        let mut h = Hechizo { mana_requerido: 450, sta_requerido: 45, min_skill: 100, ..Default::default() };
        assert_eq!(costo(&h, None), "Gasta 450 de maná y 45 de energía. Pide 100 de Magia");
        h.mana_clase = vec![(1, 330), (6, 330), (9, 160)];
        assert_eq!(costo(&h, None), "Gasta maná según la clase (Clérigo y Bardo 330, Paladín 160) y 45 de energía. Pide 100 de Magia");
        assert_eq!(costo(&h, Some(9)), "Gasta 160 de maná y 45 de energía. Pide 100 de Magia");
        assert_eq!(costo(&h, Some(2)), "Gasta 450 de maná y 45 de energía. Pide 100 de Magia");
    }

    /// D-647: el área es la que alcanza de verdad, no el `AreaEfecto` del dato.
    #[test]
    fn dice_el_area_que_alcanza() {
        for (n, lado) in [(1, 3), (2, 3), (3, 3), (4, 5), (5, 5), (8, 9)] {
            let h = Hechizo { hechizo_de_area: 1, area_efecto: n, sube_h_p: 2, target: 3, ..Default::default() };
            assert!(txt(&h, 0).contains(&format!("{lado} × {lado}")), "{n}: {}", txt(&h, 0));
        }
        let f = Hechizo { resucita_familiar: 1, target: 1, ..Default::default() };
        assert!(txt(&f, 0).contains("familiar") && !txt(&f, 0).contains("mascota"));
    }

    #[test]
    fn dice_cuanto_dura_y_a_quien() {
        // Paralizar: sólo criaturas; 500 tics de IA son 190 s, con tope de 60.
        let p = Hechizo { paraliza: 1, target: 2, ..Default::default() };
        assert_eq!(txt(&p, 0), "La criatura no se mueve ni ataca por 60 segundos; un jefe, 3 s y una vez por minuto. No se suma con otra parálisis");
        // Enredar: 20 s a una criatura y 3 a un jugador.
        let e = Hechizo { inmoviliza: 1, target: 3, duracion_ms: 3000, duracion_npc_ms: 20_000, ..Default::default() };
        let t = txt(&e, 0);
        assert!(t.contains("por 20 segundos") && t.contains("El jugador no camina por 3 segundos"), "{t}");
        assert_eq!(objetivo(&e), "jugadores y criaturas");
    }

    #[test]
    fn dano_a_tu_nivel() {
        // `daño + daño * 3 * nivel / 100`: 80 al nivel 50 son 200.
        let h = Hechizo { sube_h_p: 2, min_h_p: 80, max_h_p: 85, target: 3, ..Default::default() };
        assert_eq!(txt(&h, 50), "A tu nivel hace 200 a 212 de daño a una criatura y 160 a 170 a un jugador");
        assert!(txt(&h, 0).starts_with("Hace 80 a 85 de daño"));
    }

    #[test]
    fn todo_hechizo_que_se_aprende_explica_algo() {
        let raiz = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let f = |r: &str| vb6compat::ini::IniReader::load(&raiz.join("datos-editados").join(r)).unwrap();
        let hz = crate::spells::load_spells_from(&f("Dat/Hechizos.dat"));
        let objs = crate::objs::load_objs_from(&f("Dat/obj.dat"));
        for o in objs.objs.iter().filter(|o| o.obj_type == crate::consts::obj_type::OT_PERGAMINOS && o.hechizo_index > 0) {
            let Ok(h) = hz.get(o.hechizo_index as i32) else { continue };
            assert!(!h.desc.trim().is_empty() || !txt(h, 0).is_empty(), "{}", h.nombre);
            // Los números van en la ficha, no en la descripción.
            assert!(!h.desc.chars().any(|c| c.is_ascii_digit()), "{}: {}", h.nombre, h.desc);
        }
    }
}

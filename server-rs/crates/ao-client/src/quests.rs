//! Ventana de misiones (D-191, C-050): lo que ofrece un gobernador (doble clic sobre él) o el
//! diario del jugador (`/QUEST` o el botón *Quests* del menú). La manda el servidor con
//! `PaqueteExtra::Quests`; los botones contestan con `Comando` ("QUEST ACEPTAR n", "QUEST
//! ENTREGAR n", "QUEST ABANDONAR n"). La idea es la de `frmQuest` / `frmQuestActual` de
//! Imperium (lista a la izquierda, detalle con objetivos y recompensa a la derecha).

use ao_protocol::extra::{estado_quest, InfoQuest};
use macroquad::prelude::*;

use crate::app::*;
use crate::clasica_ventanas::{centrado, sub};
use crate::ui;

/// Comandos de misiones y torneos que se mandan tal cual al servidor (D-191, D-195).
pub const COMANDOS: [&str; 5] = ["QUEST", "QUESTS", "TORNEO", "PARTICIPAR", "SALIRTORNEO"];

/// La ventana abierta.
#[derive(Default)]
pub struct VQuests {
    /// Nombre del NPC (vacío = diario).
    pub npc: String,
    pub quests: Vec<InfoQuest>,
    pub sel: Option<usize>,
    pub scroll: usize,
    pub scroll_det: usize,
}

/// Etiqueta del estado para la lista.
pub fn etiqueta(estado: u8) -> &'static str {
    match estado {
        estado_quest::DISPONIBLE => "Nueva",
        estado_quest::EN_CURSO => "En curso",
        estado_quest::LISTA => "¡Lista!",
        estado_quest::HECHA => "Hecha",
        _ => "Bloqueada",
    }
}

/// Renglones del detalle de una misión (sin envolver): descripción, objetivos y recompensa.
pub fn detalle(q: &InfoQuest) -> Vec<(String, bool)> {
    let mut v = vec![
        (q.nombre.clone(), true),
        (format!("Estado: {}", etiqueta(q.estado)), false),
        (String::new(), false),
    ];
    if !q.desc.is_empty() {
        v.push((q.desc.clone(), false));
        v.push((String::new(), false));
    }
    v.push(("Objetivos".into(), true));
    for o in &q.objetivos {
        let marca = if o.hecho >= o.total { "[x]" } else { "[  ]" };
        let avance = if o.total > 1 || q.estado != estado_quest::DISPONIBLE {
            format!(" ({}/{})", o.hecho, o.total)
        } else {
            String::new()
        };
        v.push((format!("{marca} {}{avance}", o.texto), false));
    }
    v.push((String::new(), false));
    v.push((format!("Recompensa: {}", q.premio), false));
    let req = if q.estado == estado_quest::BLOQUEADA {
        "No podés aceptarla"
    } else {
        "Requisitos"
    };
    v.push((format!("{req}: {}", q.requisitos), false));
    if !q.entregar_a.is_empty() {
        v.push((format!("Se cobra con: {}", q.entregar_a), false));
    }
    v
}

const FILA: f32 = 15.0;

impl App {
    /// Llegó la lista del servidor.
    pub fn recibir_quests(&mut self, npc: String, abrir: bool, quests: Vec<InfoQuest>) {
        match self.v.quests.as_mut() {
            Some(v) if v.npc == npc || abrir => {
                // Mantiene elegida la misma misión si sigue en la lista.
                let elegida = v.sel.and_then(|i| v.quests.get(i)).map(|q| q.numero);
                v.sel = elegida.and_then(|n| quests.iter().position(|q| q.numero == n));
                if v.npc != npc {
                    v.scroll = 0;
                }
                v.npc = npc;
                v.quests = quests;
            }
            Some(_) => {}
            None if abrir => {
                let sel = if quests.is_empty() { None } else { Some(0) };
                self.v.quests = Some(VQuests {
                    npc,
                    quests,
                    sel,
                    ..Default::default()
                });
            }
            None => {}
        }
    }

    /// Dibuja la ventana (estilo de las ventanas clásicas sin imagen, como el correo).
    pub fn v_quests_cualquiera(&mut self) {
        if self.v.quests.is_some() {
            self.con_windows(App::v_quests);
        }
    }

    fn v_quests(&mut self) {
        let Some(mut v) = self.v.quests.take() else {
            return;
        };
        let a = centrado(540.0, 400.0);
        let titulo = if v.npc.is_empty() {
            "Diario de misiones".to_string()
        } else {
            format!("Misiones de {}", v.npc)
        };
        if self.ventana(a, &titulo) || self.ui.escape {
            self.ui.escape = false;
            return;
        }
        // Lista.
        let f = sub(a, 8.0, 4.0, 190.0, 344.0);
        self.ui.marco(
            f,
            if v.npc.is_empty() {
                "Aceptadas"
            } else {
                "Trabajos"
            },
        );
        let items: Vec<String> = v
            .quests
            .iter()
            .map(|q| format!("[{}] {}", etiqueta(q.estado), q.nombre))
            .collect();
        if let Some((i, _)) = self.ui.lista(
            sub(f, 8.0, 16.0, 174.0, 320.0),
            &items,
            v.sel,
            &mut v.scroll,
            FILA,
        ) {
            if v.sel != Some(i) {
                v.scroll_det = 0;
            }
            v.sel = Some(i);
        }
        // Detalle.
        let d = sub(a, 206.0, 4.0, 326.0, 344.0);
        self.ui.marco(d, "Detalle");
        let caja = sub(d, 8.0, 16.0, 310.0, 320.0);
        let elegida = v.sel.and_then(|i| v.quests.get(i)).cloned();
        match &elegida {
            Some(q) => {
                let mut filas = Vec::new();
                for (t, _negrita) in detalle(q) {
                    if t.is_empty() {
                        filas.push(String::new());
                    } else {
                        filas.extend(self.ui.envolver(&t, caja.w - 26.0, 11.0));
                    }
                }
                self.ui.lista(caja, &filas, None, &mut v.scroll_det, 14.0);
            }
            None => {
                self.ui.lista(caja, &[], None, &mut 0, FILA);
                let nota = if v.quests.is_empty() && v.npc.is_empty() {
                    "No tenés misiones aceptadas. Los gobernadores de las ciudades (Markman en Ullathorpe, Aleroy en Nix...) ofrecen trabajo: hacé doble clic sobre ellos."
                } else if v.quests.is_empty() {
                    "No hay trabajos por ahora."
                } else {
                    "Elegí una misión de la lista."
                };
                for (i, l) in self
                    .ui
                    .envolver(nota, caja.w - 14.0, 11.0)
                    .iter()
                    .enumerate()
                    .take(8)
                {
                    self.ui.texto(
                        l,
                        caja.x + 6.0,
                        caja.y + 6.0 + i as f32 * 14.0,
                        11.0,
                        ui::C_GRIS,
                    );
                }
            }
        }
        // Botones.
        let y = 356.0;
        let desde_npc = !v.npc.is_empty();
        let estado = elegida.as_ref().map(|q| q.estado);
        let num = elegida.as_ref().map(|q| q.numero).unwrap_or(0);
        if desde_npc {
            let b = sub(a, 8.0, y, 120.0, 30.0);
            if self
                .ui
                .boton_ex(b, "Aceptar", estado == Some(estado_quest::DISPONIBLE))
            {
                self.comando_extra(format!("QUEST ACEPTAR {num}"));
            }
            if estado == Some(estado_quest::BLOQUEADA) {
                if let Some(q) = &elegida {
                    self.ui.ayuda_si(b, &q.requisitos);
                }
            }
            let aca = elegida.as_ref().is_some_and(|q| q.se_entrega_aca);
            let b = sub(a, 136.0, y, 120.0, 30.0);
            if self
                .ui
                .boton_ex(b, "Entregar", estado == Some(estado_quest::LISTA) && aca)
            {
                self.comando_extra(format!("QUEST ENTREGAR {num}"));
            }
            if estado == Some(estado_quest::EN_CURSO) {
                self.ui.ayuda_si(b, "Todavía faltan objetivos.");
            } else if estado == Some(estado_quest::LISTA) && !aca {
                if let Some(q) = &elegida {
                    self.ui
                        .ayuda_si(b, &format!("Se cobra con {}.", q.entregar_a));
                }
            }
        }
        let activa = matches!(
            estado,
            Some(estado_quest::EN_CURSO) | Some(estado_quest::LISTA)
        );
        let bx = if desde_npc { 264.0 } else { 8.0 };
        if self
            .ui
            .boton_ex(sub(a, bx, y, 120.0, 30.0), "Abandonar", activa)
        {
            if let Some(q) = &elegida {
                self.v.confirmar = Some((
                    format!("¿Abandonar la misión «{}»? Se pierde el avance.", q.nombre),
                    AlConfirmar::Extra(format!("QUEST ABANDONAR {num}")),
                ));
            }
        }
        if self.ui.boton(sub(a, 412.0, y, 120.0, 30.0), "Cerrar") {
            return;
        }
        self.v.quests = Some(v);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ao_protocol::extra::ObjetivoQuest;

    #[test]
    fn detalle_de_una_mision() {
        let q = InfoQuest {
            numero: 2,
            nombre: "La manada de lobos".into(),
            desc: "Cazá 10 lobos.".into(),
            estado: estado_quest::EN_CURSO,
            objetivos: vec![
                ObjetivoQuest {
                    texto: "Matar: Lobo".into(),
                    hecho: 4,
                    total: 10,
                },
                ObjetivoQuest {
                    texto: "Hablar con Markman".into(),
                    hecho: 1,
                    total: 1,
                },
            ],
            premio: "800 monedas de oro".into(),
            requisitos: "Nivel 4 o más".into(),
            entregar_a: "Markman".into(),
            se_entrega_aca: true,
        };
        let t: Vec<String> = detalle(&q).into_iter().map(|x| x.0).collect();
        assert!(t.contains(&"[  ] Matar: Lobo (4/10)".to_string()), "{t:?}");
        assert!(
            t.contains(&"[x] Hablar con Markman (1/1)".to_string()),
            "{t:?}"
        );
        assert!(t.contains(&"Recompensa: 800 monedas de oro".to_string()));
        assert!(t.contains(&"Se cobra con: Markman".to_string()));
        assert_eq!(etiqueta(estado_quest::LISTA), "¡Lista!");
        let b = InfoQuest {
            estado: estado_quest::BLOQUEADA,
            requisitos: "Necesitás nivel 20.".into(),
            ..q
        };
        assert!(detalle(&b)
            .iter()
            .any(|x| x.0 == "No podés aceptarla: Necesitás nivel 20."));
    }
}

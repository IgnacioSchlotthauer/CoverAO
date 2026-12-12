//! Interfaz clásica: el resto de las ventanas del cliente viejo.
//!
//! Las que en el VB6 tienen imagen (`frmCantidad` con `Cantidad.jpg`, `frmEstadisticas` con
//! `estisticas.jpg`) se dibujan con esa imagen y los controles en las posiciones del `.frm`. Las
//! demás eran formularios comunes de Windows (gris, barra de título azul, botones y listas del
//! sistema): se dibujan así ([`crate::ui::Ui::windows`]) con los controles en las posiciones del
//! `.frm` (`Cliente/Codigo/Forms/*.frm`, twips / 15 = píxeles).

use ao_protocol::ClientPacket as C;
use macroquad::prelude::*;

use crate::app::*;
use crate::ui::{self, r, OpcCampo, R};

const NUMERO: OpcCampo = OpcCampo { clave: false, max: 10, solo_numeros: true };
const TEXTO: OpcCampo = OpcCampo { clave: false, max: 200, solo_numeros: false };
/// Alto de una fila de `ListBox` con la letra de Windows (MS Sans Serif 8).
const FILA: f32 = 13.0;

/// Área de cliente de un formulario centrado en la pantalla de 800×600 (la barra de título va
/// arriba, por fuera).
fn centrado(w: f32, h: f32) -> R {
    r(((800.0 - w) / 2.0).round(), ((600.0 - h) / 2.0 + 10.0).round(), w, h)
}

fn sub(a: R, x: f32, y: f32, w: f32, h: f32) -> R {
    r(a.x + x, a.y + y, w, h)
}

impl App {
    /// Dibuja `f` con los controles de Windows clásico.
    pub fn con_windows(&mut self, f: fn(&mut App)) {
        let antes = self.ui.windows;
        self.ui.windows = true;
        f(self);
        self.ui.windows = antes;
    }

    /// Botón de imagen con las variantes `<over>.jpg` / `<down>.jpg` de `Interfaces/`.
    fn boton_img(&mut self, a: R, over: &str, down: &str) -> bool {
        if a.contiene(self.ui.mouse) {
            let img = if self.ui.boton_abajo { down } else { over };
            if let Some(t) = self.r.interfaz(&format!("{img}.jpg")) {
                self.ui.imagen(&t, a, WHITE);
            }
        }
        self.boton_fondo(a)
    }

    // ------------------------------------------------------------------ frmCantidad

    /// `frmCantidad` (148×89, `Cantidad.jpg`): Dejar / Dejar todo.
    pub fn v_cantidad_clasica(&mut self) {
        let Some((que, mut t)) = self.v.cantidad.take() else { return };
        let a = r(326.0, 255.0, 148.0, 89.0);
        self.zonas.push(a);
        if let Some(img) = self.r.interfaz("Cantidad.jpg") {
            self.ui.imagen(&img, a, WHITE);
        }
        self.ui.foco = Some(ui::id("cantidad"));
        let enter = self.ui.campo("cantidad", sub(a, 20.0, 37.0, 99.0, 13.0), &mut t, NUMERO);
        let max = match &que {
            Cantidad::Tirar(s) => self.inv.get(*s as usize - 1).map(|i| i.cantidad).unwrap_or(0),
            Cantidad::TirarOro => self.user.oro,
        };
        // `Text1_Change`: no más de lo que hay.
        if let Ok(n) = t.trim().parse::<i64>() {
            if n > max as i64 {
                t = max.to_string();
            }
        }
        let cerrar = self.boton_fondo(sub(a, 124.0, 3.0, 22.0, 16.0)) || self.ui.escape;
        let dejar = self.boton_img(sub(a, 16.0, 64.0, 57.0, 17.0), "dejarover", "dejardown") || enter;
        let todo = self.boton_img(sub(a, 80.0, 64.0, 57.0, 17.0), "dejartodoover", "dejartododown");
        if cerrar {
            self.ui.escape = false;
            self.ui.foco = None;
            return;
        }
        if dejar || todo {
            let n = if todo {
                // `Command2_Click`: el oro, de a 100.000 como máximo.
                match que {
                    Cantidad::TirarOro => max.min(100_000),
                    _ => max,
                }
            } else {
                t.trim().parse::<i32>().unwrap_or(0).clamp(0, max.max(0))
            };
            if n > 0 {
                match que {
                    Cantidad::Tirar(s) => self.enviar(C::Drop { slot: s, amount: n }),
                    Cantidad::TirarOro => self.enviar(C::Drop { slot: FLAGORO, amount: n }),
                }
            }
            self.ui.foco = None;
            return;
        }
        self.v.cantidad = Some((que, t));
    }

    // ------------------------------------------------------------------ frmEstadisticas

    /// `frmEstadisticas` (434×454, `estisticas.jpg`): atributos, características, reputación,
    /// skills con las flechitas para repartir los puntos libres, y *Guardar*.
    pub fn v_estadisticas_clasica(&mut self) {
        let a = r(183.0, 73.0, 434.0, 454.0);
        self.zonas.push(a);
        if let Some(img) = self.r.interfaz("estisticas.jpg") {
            self.ui.imagen(&img, a, WHITE);
        }
        let u = self.user.clone();
        let mut d = self.v.skills.take().unwrap_or([0; NUM_SKILLS]);
        let blanco = WHITE;
        let tam = 10.0;
        // Atributos (`Atri(1..5)`, centrados en x 106 + 3).
        for (i, y) in [48.0, 65.0, 84.0, 102.0, 120.0].iter().enumerate() {
            self.ui.texto_centrado(&u.atributos[i].to_string(), a.x + 109.5, a.y + y, tam, blanco);
        }
        // Características (`est(0)`, `est(5)`, `est(6)`, alineados a la derecha en x 129).
        let genero = if u.mini.genero == 2 { "Femenino" } else { "Masculino" };
        for (t, y) in [(nombre_clase(u.mini.clase).to_string(), 192.0), (genero.to_string(), 208.0), (nombre_raza(u.mini.raza).to_string(), 222.0)] {
            let w = self.ui.ancho_texto(&t, 9.0);
            self.ui.texto(&t, a.x + 129.0 - w, a.y + y - 1.0, 9.0, blanco);
        }
        // Reputación (`Label4(1..6)`, a la derecha en x 122).
        let m = &u.mini;
        for (v, y) in [(m.ciudadanos, 296.0), (m.republicanos, 312.0), (m.renegados, 326.0), (m.armada, 350.0), (m.milicianos, 366.0), (m.caos, 380.0)] {
            let t = v.to_string();
            let w = self.ui.ancho_texto(&t, 9.0);
            self.ui.texto(&t, a.x + 122.0 - w, a.y + y, 9.0, blanco);
        }
        // Criaturas aniquiladas (`est(1)`).
        self.ui.texto_centrado(&m.npcs.to_string(), a.x + 205.5, a.y + 412.0, tam, blanco);
        // Skills: dos columnas con las flechas `command1(2i)` (+) y `command1(2i+1)` (−).
        const Y1: [f32; 14] = [47.0, 62.0, 77.0, 91.0, 106.0, 121.0, 136.0, 152.0, 167.0, 181.0, 197.0, 212.0, 227.0, 241.0];
        let usados: i32 = d.iter().map(|&x| x as i32).sum();
        let mut libres = u.skill_pts as i32 - usados;
        for i in 0..NUM_SKILLS {
            let (x, y) = if i < 14 { (270.0, Y1[i]) } else { (383.0, Y1[i - 14]) };
            let total = u.skills[i] as i32 + d[i] as i32;
            let col = if d[i] > 0 { RED } else { blanco };
            self.ui.texto_centrado(&total.to_string(), a.x + x + 8.5, a.y + y, tam, col);
            let mas = sub(a, x + 17.0, y, 13.0, 7.0);
            let menos = sub(a, x + 17.0, y + 7.0, 13.0, 7.0);
            if self.boton_fondo(mas) && libres > 0 && total < 100 {
                d[i] += 1;
                libres -= 1;
            }
            if self.boton_fondo(menos) && d[i] > 0 {
                d[i] -= 1;
                libres += 1;
            }
        }
        self.ui.texto_centrado(&libres.to_string(), a.x + 401.5, a.y + 253.0, tam, blanco);
        let guardar = self.boton_fondo(sub(a, 256.0, 264.0, 62.0, 24.0));
        let cerrar = self.boton_fondo(sub(a, 412.0, 4.0, 18.0, 20.0)) || self.ui.escape;
        if guardar {
            // `cmdGuardar_Click`: manda los skills nuevos (el viejo preguntaba con un MsgBox).
            if d.iter().any(|&x| x > 0) {
                self.enviar(C::ModifySkills { points: d });
                for (s, n) in self.user.skills.iter_mut().zip(d.iter()) {
                    *s = s.saturating_add(*n);
                }
                self.user.skill_pts -= d.iter().map(|&x| x as i16).sum::<i16>();
            }
            self.v.estadisticas = false;
            return;
        }
        if cerrar {
            self.ui.escape = false;
            self.v.estadisticas = false;
            return;
        }
        self.v.skills = Some(d);
    }

    // ------------------------------------------------------------------ frmHerrero / frmCarp

    /// `frmHerrero` (298×239).
    pub fn v_herrero_clasico(&mut self) {
        let a = centrado(298.0, 239.0);
        if self.ventana(a, "Herrero") {
            self.v.herrero = None;
            return;
        }
        let Some(mut v) = self.v.herrero.take() else { return };
        if self.ui.boton(sub(a, 14.0, 14.0, 114.0, 29.0), "Armas") {
            v.pestana = 0;
            v.sel = None;
            v.scroll = 0;
        }
        if self.ui.boton(sub(a, 158.0, 14.0, 114.0, 29.0), "Armaduras") {
            v.pestana = 1;
            v.sel = None;
            v.scroll = 0;
        }
        let lista = if v.pestana == 0 { &self.v.armas_herrero } else { &self.v.armaduras_herrero };
        let items: Vec<String> = lista.iter().map(|s| format!("{} ({},{},{})", s.name, s.ling_h, s.ling_p, s.ling_o)).collect();
        let indices: Vec<i16> = lista.iter().map(|s| s.index).collect();
        if let Some((i, _)) = self.ui.lista(sub(a, 10.0, 54.0, 272.0, 134.0), &items, v.sel, &mut v.scroll, FILA) {
            v.sel = Some(i);
        }
        if self.ui.boton(sub(a, 8.0, 201.0, 114.0, 29.0), "Salir") {
            return;
        }
        if self.ui.boton(sub(a, 168.0, 201.0, 114.0, 29.0), "Construir") {
            if let Some(i) = v.sel {
                self.enviar(C::CraftBlacksmith { item: indices[i] });
            }
        }
        self.v.herrero = Some(v);
    }

    /// `frmCarp` (310×211).
    pub fn v_carpintero_clasico(&mut self) {
        let a = centrado(310.0, 211.0);
        if self.ventana(a, "Carpintero") {
            self.v.carpintero = None;
            return;
        }
        let Some(mut v) = self.v.carpintero.take() else { return };
        let items: Vec<String> = self.v.objetos_carp.iter().map(|s| format!("{} ({})", s.name, s.madera)).collect();
        let indices: Vec<i16> = self.v.objetos_carp.iter().map(|s| s.index).collect();
        if let Some((i, _)) = self.ui.lista(sub(a, 18.0, 16.0, 272.0, 147.0), &items, v.sel, &mut v.scroll, FILA) {
            v.sel = Some(i);
        }
        if self.ui.boton(sub(a, 17.0, 178.0, 114.0, 29.0), "Salir") {
            return;
        }
        if self.ui.boton(sub(a, 176.0, 178.0, 114.0, 29.0), "Construir") {
            if let Some(i) = v.sel {
                self.enviar(C::CraftCarpenter { item: indices[i] });
            }
        }
        self.v.carpintero = Some(v);
    }

    // ------------------------------------------------------------------ frmComerciarUsu

    /// `frmComerciarUsu` (401×415): "Respuesta" (lo que ofrece el otro) a la izquierda y
    /// "Ofrecer" (objeto u oro de tu inventario) a la derecha.
    pub fn v_comercio_usu_clasico(&mut self) {
        let a = centrado(401.0, 415.0);
        if self.ventana(a, "Comerciar") {
            self.enviar(C::UserCommerceEnd);
            self.v.comercio_usu = None;
            return;
        }
        let Some(mut v) = self.v.comercio_usu.take() else { return };
        // Picture1: el gráfico del ítem elegido.
        let pic = sub(a, 8.0, 4.0, 36.0, 36.0);
        self.ui.rect(pic, BLACK);
        let grh = match (v.sel_otro, v.sel_inv) {
            (Some(_), _) => v.oferta_otro.as_ref().map(|i| i.grh).unwrap_or(0),
            (_, Some(i)) => self.inv.get(i).map(|i| i.grh).unwrap_or(0),
            _ => 0,
        };
        if grh > 0 {
            self.grh_ui(grh as i32, pic.x + 2.0, pic.y + 2.0, 32.0, 32.0, WHITE);
        }
        if v.esperando {
            self.ui.texto_centrado("Esperando respuesta...", a.x + 200.0, a.y + 12.0, 11.0, Color::from_rgba(0, 0, 255, 255));
        }
        if self.ui.boton(sub(a, 312.0, 4.0, 85.0, 25.0), "Cerrar") {
            self.enviar(C::UserCommerceEnd);
            return;
        }
        // Respuesta.
        let f1 = sub(a, 4.0, 40.0, 193.0, 365.0);
        self.ui.marco(f1, "Respuesta");
        let otro: Vec<String> = v.oferta_otro.iter().map(|i| i.nombre.clone()).collect();
        if let Some((i, _)) = self.ui.lista(sub(f1, 12.0, 32.0, 166.0, 264.0), &otro, v.sel_otro, &mut v.scroll_otro, FILA) {
            v.sel_otro = Some(i);
            v.sel_inv = None;
        }
        let cant = if v.sel_otro.is_some() { v.oferta_otro.as_ref().map(|i| i.cantidad).unwrap_or(0) } else { 0 };
        self.ui.texto(&format!("Cantidad: {cant}"), f1.x + 12.0, f1.y + 308.0, 11.0, BLACK);
        let hay = v.sel_otro.is_some() && v.oferta_otro.is_some();
        if self.ui.boton_ex(sub(f1, 12.0, 332.0, 82.0, 25.0), "Aceptar", hay) {
            self.enviar(C::UserCommerceOk);
        }
        if self.ui.boton_ex(sub(f1, 96.0, 332.0, 82.0, 25.0), "Rechazar", hay) {
            self.enviar(C::UserCommerceReject);
        }
        // Ofrecer.
        let f2 = sub(a, 204.0, 40.0, 193.0, 365.0);
        self.ui.marco(f2, "Ofrecer");
        for (oro, t, x) in [(false, "Objeto", 12.0), (true, "Oro", 96.0)] {
            let o = sub(f2, x, 16.0, 61.0, 13.0);
            self.ui.rect(r(o.x, o.y, 12.0, 12.0), WHITE);
            self.ui.borde3d(r(o.x, o.y, 12.0, 12.0), false);
            if v.oro == oro {
                self.ui.rect(r(o.x + 4.0, o.y + 4.0, 4.0, 4.0), BLACK);
            }
            self.ui.texto(t, o.x + 16.0, o.y, 11.0, BLACK);
            if self.boton_fondo(o) {
                v.oro = oro;
            }
        }
        let inv: Vec<String> = self.inv.iter().map(|i| if i.vacio() { String::new() } else { i.nombre.clone() }).collect();
        let l = sub(f2, 12.0, 32.0, 166.0, 264.0);
        if let Some((i, _)) = self.ui.lista(l, &inv, v.sel_inv, &mut v.scroll, FILA) {
            if !v.oro {
                v.sel_inv = Some(i);
                v.sel_otro = None;
            }
        }
        if v.oro {
            // `List1.Enabled = False`.
            self.ui.rect(r(l.x + 2.0, l.y + 2.0, l.w - 4.0, l.h - 4.0), Color::new(0.83, 0.82, 0.78, 0.6));
        }
        let w = self.ui.ancho_texto("Cantidad:", 11.0);
        self.ui.texto("Cantidad:", f2.x + 93.0 - w, f2.y + 307.0, 11.0, BLACK);
        self.ui.campo("cu.cant", sub(f2, 96.0, 304.0, 81.0, 19.0), &mut v.cantidad, NUMERO);
        let n = v.cantidad.trim().parse::<i32>().unwrap_or(1).max(1);
        if self.ui.boton(sub(f2, 12.0, 332.0, 166.0, 25.0), "Ofrecer") {
            if v.oro {
                self.enviar(C::UserCommerceOffer { slot: FLAGORO, amount: n });
                v.mi_oferta = Some(("Oro".into(), n));
                v.esperando = true;
            } else if let Some(i) = v.sel_inv.filter(|&i| self.inv.get(i).map(|it| !it.vacio()).unwrap_or(false)) {
                self.enviar(C::UserCommerceOffer { slot: i as u8 + 1, amount: n });
                v.mi_oferta = Some((self.inv[i].nombre.clone(), n));
                v.esperando = true;
            }
        }
        if self.v.comercio_usu.is_none() {
            self.v.comercio_usu = Some(v);
        }
    }

    // ------------------------------------------------------------------ Listas (clanes, entrenador...)

    /// `frmGuildAdm` (clanes), `frmEntrenador`, `frmPeaceProp` y las listas de GM.
    pub fn v_lista_clasica(&mut self) {
        let Some(mut v) = self.v.lista.take() else { return };
        let (a, lista) = match v.tipo {
            TipoLista::Clanes => (centrado(271.0, 226.0), r(24.0, 32.0, 217.0, 134.0)),
            TipoLista::Entrenador => (centrado(282.0, 247.0), r(52.0, 36.0, 166.0, 160.0)),
            TipoLista::Propuestas { .. } => (centrado(332.0, 193.0), r(8.0, 8.0, 313.0, 134.0)),
            _ => (centrado(332.0, 233.0), r(8.0, 8.0, 313.0, 173.0)),
        };
        let titulo = match v.tipo {
            TipoLista::Clanes => "Lista de Clanes Registrados".to_string(),
            TipoLista::Entrenador => "Seleccione la criatura".to_string(),
            _ => v.titulo.clone(),
        };
        if self.ventana(a, &titulo) {
            return;
        }
        if v.tipo == TipoLista::Clanes {
            self.ui.marco(sub(a, 8.0, 8.0, 257.0, 177.0), "Clanes");
        }
        if v.tipo == TipoLista::Entrenador {
            self.ui.texto_centrado("¿Con qué criatura deseas combatir?", a.x + 142.0, a.y + 7.0, 11.0, BLACK);
        }
        if let Some((i, _)) = self.ui.lista(sub(a, lista.x, lista.y, lista.w, lista.h), &v.items, v.sel, &mut v.scroll, FILA) {
            v.sel = Some(i);
        }
        let sel = v.sel.and_then(|i| v.items.get(i).cloned());
        let mut cerrar = false;
        match v.tipo {
            TipoLista::Clanes => {
                cerrar = self.ui.boton(sub(a, 8.0, 192.0, 57.0, 25.0), "Cancelar");
                if self.ui.boton(sub(a, 72.0, 192.0, 97.0, 25.0), "Solicitar Ingreso") {
                    if let Some(g) = sel.clone() {
                        self.v.solicitud_clan = Some((g, String::new()));
                        self.ui.foco = Some(ui::id("sol.texto"));
                    }
                }
                if self.ui.boton(sub(a, 176.0, 192.0, 89.0, 25.0), "Detalles") {
                    if let Some(g) = sel {
                        self.enviar(C::GuildRequestDetails { unused: g });
                    }
                }
            }
            TipoLista::Entrenador => {
                if self.ui.boton(sub(a, 52.0, 200.0, 114.0, 26.0), "Luchar") {
                    if let Some(i) = v.sel {
                        self.enviar(C::Train { pet_index: i as u8 + 1 });
                        cerrar = true;
                    }
                }
                cerrar |= self.ui.boton(sub(a, 164.0, 200.0, 58.0, 26.0), "Salir");
            }
            TipoLista::Propuestas { alianza } => {
                let g = sel.unwrap_or_default();
                cerrar = self.ui.boton(sub(a, 8.0, 152.0, 65.0, 33.0), "Cerrar");
                if self.ui.boton(sub(a, 88.0, 152.0, 65.0, 33.0), "Detalles") && !g.is_empty() {
                    if alianza {
                        self.enviar(C::GuildAllianceDetails { guild: g.clone() });
                    } else {
                        self.enviar(C::GuildPeaceDetails { guild: g.clone() });
                    }
                }
                if self.ui.boton(sub(a, 168.0, 152.0, 65.0, 33.0), "Aceptar") && !g.is_empty() {
                    if alianza {
                        self.enviar(C::GuildAcceptAlliance { guild: g.clone() });
                    } else {
                        self.enviar(C::GuildAcceptPeace { guild: g.clone() });
                    }
                    cerrar = true;
                }
                if self.ui.boton(sub(a, 248.0, 152.0, 65.0, 33.0), "Rechazar") && !g.is_empty() {
                    if alianza {
                        self.enviar(C::GuildRejectAlliance { guild: g });
                    } else {
                        self.enviar(C::GuildRejectPeace { guild: g });
                    }
                    cerrar = true;
                }
            }
            _ => {
                // Listas sin formulario propio en el fuente: lista y los botones de siempre.
                let y = a.h - 44.0;
                let hay = sel.is_some();
                match v.tipo {
                    TipoLista::Spawn => {
                        if self.ui.boton_ex(sub(a, 8.0, y, 97.0, 25.0), "Invocar", hay) {
                            if let Some(i) = v.sel {
                                self.enviar(C::SpawnCreature { npc: i as i16 + 1 });
                            }
                        }
                    }
                    TipoLista::Sos => {
                        let nombre = sel.unwrap_or_default().split(" - ").next().unwrap_or("").to_string();
                        if self.ui.boton_ex(sub(a, 8.0, y, 97.0, 25.0), "Ir", hay) {
                            self.enviar(C::GoToChar { user_name: nombre.clone() });
                        }
                        if self.ui.boton_ex(sub(a, 112.0, y, 97.0, 25.0), "Borrar", hay) {
                            self.enviar(C::SOSRemove { user_name: nombre });
                            if let Some(i) = v.sel.take() {
                                v.items.remove(i);
                            }
                        }
                    }
                    TipoLista::Alineacion => {
                        let fundar = self.ui.boton_ex(sub(a, 8.0, y, 97.0, 25.0), "Fundar", hay);
                        if let Some(i) = v.sel.filter(|_| fundar) {
                            let tipo = [0u8, 1, 2, 4, 5][i.min(4)];
                            self.enviar(C::GuildFundate { clan_type: tipo });
                            cerrar = true;
                        }
                    }
                    _ => {}
                }
                cerrar |= self.ui.boton(sub(a, a.w - 105.0, y, 97.0, 25.0), "Cerrar");
            }
        }
        if cerrar {
            return;
        }
        if self.v.lista.is_none() {
            self.v.lista = Some(v);
        }
    }

    /// `frmGuildSol` (312×233): pedido de ingreso a un clan.
    pub fn v_solicitud_clan_clasica(&mut self) {
        let a = centrado(312.0, 233.0);
        let Some((clan, mut texto)) = self.v.solicitud_clan.take() else { return };
        if self.ventana(a, "Ingreso") {
            return;
        }
        let aviso = format!(
            "Escribí una solicitud para ingresar a {clan}. El líder la leerá y decidirá si te acepta. Si tu solicitud es inapropiada podés ser sancionado."
        );
        for (i, l) in self.ui.envolver(&aviso, 265.0, 11.0).iter().enumerate().take(6) {
            self.ui.texto_centrado(l, a.x + 148.0, a.y + 8.0 + i as f32 * 13.0, 11.0, BLACK);
        }
        self.ui.campo("sol.texto", sub(a, 16.0, 96.0, 273.0, 81.0), &mut texto, TEXTO);
        if self.ui.boton(sub(a, 16.0, 192.0, 57.0, 33.0), "Cancelar") {
            self.ui.foco = None;
            return;
        }
        if self.ui.boton(sub(a, 224.0, 192.0, 65.0, 33.0), "Enviar") {
            self.enviar(C::GuildRequestMembership { guild: clan, application: texto });
            self.ui.foco = None;
            return;
        }
        self.v.solicitud_clan = Some((clan, texto));
    }

    /// `frmGuildLeader` (392×437).
    pub fn v_lider_clasico(&mut self) {
        let a = centrado(392.0, 437.0);
        if self.ventana(a, "Administración del Clan") {
            self.v.lider = None;
            return;
        }
        let Some(mut v) = self.v.lider.take() else { return };
        // Clanes.
        let f = sub(a, 0.0, 0.0, 193.0, 153.0);
        self.ui.marco(f, "Clanes");
        if let Some((i, _)) = self.ui.lista(sub(f, 8.0, 16.0, 177.0, 95.0), &v.clanes, v.sel_clan, &mut v.s1, FILA) {
            v.sel_clan = Some(i);
        }
        if self.ui.boton(sub(f, 8.0, 120.0, 177.0, 25.0), "Detalles") {
            if let Some(c) = v.sel_clan.and_then(|i| v.clanes.get(i).cloned()) {
                self.enviar(C::GuildRequestDetails { unused: c });
            }
        }
        // Miembros.
        let f = sub(a, 192.0, 0.0, 193.0, 153.0);
        self.ui.marco(f, "Miembros");
        if let Some((i, _)) = self.ui.lista(sub(f, 8.0, 16.0, 177.0, 95.0), &v.miembros, v.sel_miembro, &mut v.s2, FILA) {
            v.sel_miembro = Some(i);
        }
        if self.ui.boton(sub(f, 8.0, 120.0, 177.0, 25.0), "Detalles") {
            if let Some(m) = v.sel_miembro.and_then(|i| v.miembros.get(i).cloned()) {
                self.enviar(C::GuildMemberInfo { unused: m });
            }
        }
        // Noticias.
        let f = sub(a, 0.0, 152.0, 385.0, 105.0);
        self.ui.marco(f, "GuildNews");
        self.ui.campo("lid.noticias", sub(f, 8.0, 16.0, 369.0, 49.0), &mut v.noticias, OpcCampo { clave: false, max: 400, solo_numeros: false });
        if self.ui.boton(sub(f, 8.0, 72.0, 369.0, 25.0), "Actualizar") {
            self.enviar(C::GuildUpdateNews { unused: v.noticias.clone() });
        }
        // Solicitudes de ingreso.
        let f = sub(a, 0.0, 264.0, 193.0, 161.0);
        self.ui.marco(f, "Solicitudes de ingreso");
        if let Some((i, _)) = self.ui.lista(sub(f, 8.0, 16.0, 177.0, 56.0), &v.solicitudes, v.sel_sol, &mut v.s3, FILA) {
            v.sel_sol = Some(i);
        }
        if self.ui.boton(sub(f, 8.0, 78.0, 177.0, 25.0), "Detalles") {
            if let Some(s) = v.sel_sol.and_then(|i| v.solicitudes.get(i).cloned()) {
                self.enviar(C::GuildRequestJoinerInfo { user: s });
            }
        }
        self.ui.texto(&format!("El clan cuenta con {} miembros", v.miembros.len()), f.x + 8.0, f.y + 108.0, 11.0, BLACK);
        if self.ui.boton(sub(f, 8.0, 129.0, 177.0, 25.0), "Abrir elecciones") {
            self.enviar(C::GuildOpenElections);
        }
        // Botones de la derecha.
        if self.ui.boton(sub(a, 200.0, 262.0, 185.0, 33.0), "Editar Codex o Descripcion") {
            self.v.fundar = Some(VFundar { paso: 2, ..Default::default() });
            self.ui.foco = Some(ui::id("fun.desc"));
        }
        if self.ui.boton(sub(a, 200.0, 296.0, 185.0, 33.0), "Editar URL de la web del clan") {
            self.v.fundar = Some(VFundar { paso: 3, ..Default::default() });
            self.ui.foco = Some(ui::id("fun.web"));
        }
        if self.ui.boton(sub(a, 200.0, 330.0, 185.0, 33.0), "Propuestas de paz") {
            self.v.lista = Some(VLista { titulo: "Ofertas de paz".into(), items: vec![], sel: None, scroll: 0, tipo: TipoLista::Propuestas { alianza: false } });
            self.enviar(C::GuildPeacePropList);
        }
        if self.ui.boton(sub(a, 200.0, 364.0, 185.0, 33.0), "Propuestas de alianzas") {
            self.v.lista = Some(VLista { titulo: "Ofertas de alianza".into(), items: vec![], sel: None, scroll: 0, tipo: TipoLista::Propuestas { alianza: true } });
            self.enviar(C::GuildAlliancePropList);
        }
        if self.ui.boton(sub(a, 200.0, 398.0, 185.0, 33.0), "Cerrar") {
            return;
        }
        self.v.lider = Some(v);
    }

    /// `frmGuildFoundation` (270×256) y después `frmGuildDetails` (456×455). Con `paso` 2 es
    /// `frmGuildDetails` para editar el códice (`ClanCodexUpdate`) y con 3 `frmGuildURL`.
    pub fn v_fundar_clasico(&mut self) {
        let Some(mut v) = self.v.fundar.take() else { return };
        if v.paso == 3 {
            let a = centrado(409.0, 69.0);
            if self.ventana(a, "Oficial Web Site") {
                return;
            }
            self.ui.texto("Ingrese la direccion del site:", a.x + 8.0, a.y + 8.0, 11.0, BLACK);
            self.ui.campo("fun.web", sub(a, 8.0, 24.0, 393.0, 19.0), &mut v.web, TEXTO);
            if self.ui.boton(sub(a, 8.0, 48.0, 393.0, 17.0), "Aceptar") {
                self.enviar(C::GuildNewWebsite { unused: v.web.clone() });
                self.ui.foco = None;
                return;
            }
            self.v.fundar = Some(v);
            return;
        }
        if v.paso == 0 {
            let a = centrado(270.0, 256.0);
            if self.ventana(a, "Creación de un Clan") {
                return;
            }
            let f = sub(a, 8.0, 8.0, 257.0, 145.0);
            self.ui.marco(f, "Información básica");
            self.ui.texto("Nombre del clan:", f.x + 16.0, f.y + 24.0, 11.0, BLACK);
            let txt = "Elegí con cuidado el nombre: no se puede cambiar. Tiene que ser apropiado; si no, el clan puede ser borrado por los administradores.";
            for (i, l) in self.ui.envolver(txt, 233.0, 11.0).iter().enumerate().take(5) {
                self.ui.texto(l, f.x + 16.0, f.y + 40.0 + i as f32 * 13.0, 11.0, BLACK);
            }
            self.ui.campo("fun.nombre", sub(f, 16.0, 112.0, 225.0, 19.0), &mut v.nombre, OpcCampo { clave: false, max: 30, solo_numeros: false });
            let f = sub(a, 8.0, 160.0, 257.0, 57.0);
            self.ui.marco(f, "Web site del clan");
            self.ui.campo("fun.web", sub(f, 8.0, 24.0, 233.0, 19.0), &mut v.web, TEXTO);
            if self.ui.boton(sub(a, 8.0, 224.0, 65.0, 25.0), "Cancelar") {
                self.ui.foco = None;
                return;
            }
            if self.ui.boton(sub(a, 200.0, 224.0, 65.0, 25.0), "Siguiente") {
                if v.nombre.trim().is_empty() {
                    self.mensaje("Ingrese un nombre para el clan.");
                } else {
                    v.paso = 1;
                    self.ui.foco = Some(ui::id("fun.desc"));
                }
            }
        } else {
            let a = centrado(456.0, 455.0);
            if self.ventana(a, "Detalles del Clan") {
                return;
            }
            let f = sub(a, 8.0, 0.0, 433.0, 129.0);
            self.ui.marco(f, "Descripción");
            self.ui.campo("fun.desc", sub(f, 8.0, 24.0, 409.0, 97.0), &mut v.desc, TEXTO);
            let f = sub(a, 8.0, 136.0, 433.0, 281.0);
            self.ui.marco(f, "Codex");
            let txt = "Escribí los mandamientos de tu clan (al menos 4). Son las reglas que tendrán que respetar sus miembros.";
            for (i, l) in self.ui.envolver(txt, 417.0, 11.0).iter().enumerate().take(4) {
                self.ui.texto_centrado(l, f.x + 216.0, f.y + 16.0 + i as f32 * 13.0, 11.0, BLACK);
            }
            for i in 0..8 {
                let mut c = std::mem::take(&mut v.codex[i]);
                self.ui.campo(&format!("fun.codex{i}"), sub(f, 24.0, 80.0 + i as f32 * 24.0, 377.0, 19.0), &mut c, TEXTO);
                v.codex[i] = c;
            }
            if self.ui.boton(sub(a, 8.0, 424.0, 97.0, 25.0), "Cancelar") {
                self.ui.foco = None;
                return;
            }
            if self.ui.boton(sub(a, 344.0, 424.0, 97.0, 25.0), "Aceptar") {
                let llenos: Vec<String> = v.codex.iter().filter(|c| !c.trim().is_empty()).cloned().collect();
                if llenos.len() < 4 {
                    self.mensaje("Debes definir al menos cuatro mandamientos.");
                } else if v.paso == 2 {
                    self.enviar(C::ClanCodexUpdate { desc: v.desc.clone(), codex: llenos.join("\0") });
                    self.ui.foco = None;
                    return;
                } else {
                    self.enviar(C::CreateNewGuild { desc: v.desc.clone(), guild_name: v.nombre.trim().to_string(), site: v.web.clone(), codex: llenos.join("\0") });
                    self.ui.foco = None;
                    return;
                }
            }
        }
        self.v.fundar = Some(v);
    }

    /// Textos del servidor (detalles de un clan, información de un personaje, ayuda): un
    /// formulario de Windows con un cuadro de texto, como `frmGuildBrief` / `frmCharInfo`.
    pub fn v_info_clasica(&mut self) {
        let Some((titulo, lineas)) = self.v.info.take() else { return };
        let a = centrado(502.0, 420.0);
        if self.ventana(a, &titulo) {
            return;
        }
        let mut filas = Vec::new();
        for l in &lineas {
            if l.is_empty() {
                filas.push(String::new());
            } else {
                filas.extend(self.ui.envolver(l, a.w - 40.0, 11.0));
            }
        }
        let mut scroll = self.v.info_scroll;
        self.ui.lista(sub(a, 8.0, 8.0, 486.0, 370.0), &filas, None, &mut scroll, FILA);
        self.v.info_scroll = scroll;
        if self.ui.boton(sub(a, 8.0, 388.0, 97.0, 25.0), "Cerrar") {
            self.v.info_scroll = 0;
            return;
        }
        if self.v.info.is_none() {
            self.v.info = Some((titulo, lineas));
        }
    }

    /// `frmUserRequest` (310×162).
    pub fn v_peticion_clasica(&mut self) {
        let Some(t) = self.v.peticion.take() else { return };
        let a = centrado(310.0, 162.0);
        if self.ventana(a, "Peticion") {
            return;
        }
        let c = sub(a, 8.0, 8.0, 289.0, 105.0);
        self.ui.rect(c, WHITE);
        self.ui.borde3d(c, false);
        for (i, l) in self.ui.envolver(&t, 280.0, 11.0).iter().enumerate().take(7) {
            self.ui.texto(l, c.x + 4.0, c.y + 3.0 + i as f32 * 14.0, 11.0, BLACK);
        }
        if self.ui.boton(sub(a, 8.0, 120.0, 289.0, 33.0), "Cerrar") {
            return;
        }
        self.v.peticion = Some(t);
    }
}

impl App {
    /// Barra de desplazamiento de Windows (`HScrollBar`) para un valor 0..100.
    fn deslizador_windows(&mut self, a: R, v: &mut u8, habilitado: bool) {
        self.ui.rect(a, Color::new(0.92, 0.92, 0.9, 1.0));
        for (b, t) in [(r(a.x, a.y, a.h, a.h), "<"), (r(a.x + a.w - a.h, a.y, a.h, a.h), ">")] {
            self.ui.rect(b, ui::W_GRIS);
            self.ui.borde3d(b, true);
            self.ui.texto_centrado(t, b.x + b.w / 2.0, b.y + (b.h - 11.0) / 2.0 - 1.0, 11.0, if habilitado { BLACK } else { ui::W_SOMBRA });
            if habilitado && self.boton_fondo(b) {
                *v = if t == "<" { v.saturating_sub(10) } else { (*v + 10).min(100) };
            }
        }
        let pista = r(a.x + a.h, a.y, a.w - 2.0 * a.h, a.h);
        let x = pista.x + (pista.w - a.h) * (*v as f32 / 100.0);
        let pulgar = r(x, a.y, a.h, a.h);
        self.ui.rect(pulgar, ui::W_GRIS);
        self.ui.borde3d(pulgar, true);
        if habilitado && self.ui.boton_abajo && pista.contiene(self.ui.mouse) {
            *v = (((self.ui.mouse.x - pista.x - a.h / 2.0) / (pista.w - a.h)) * 100.0).round().clamp(0.0, 100.0) as u8;
            self.ui.click_usado = true;
        }
    }

    /// Casilla deshabilitada (opciones del viejo que este cliente no tiene).
    fn casilla_gris(&mut self, x: f32, y: f32, t: &str) {
        self.ui.rect(r(x, y, 13.0, 13.0), ui::W_GRIS);
        self.ui.borde3d(r(x, y, 13.0, 13.0), false);
        self.ui.texto(t, x + 18.0, y, 11.0, ui::W_SOMBRA);
    }

    /// `frmOpciones` (469×512) con las opciones de este cliente en los lugares del viejo, y
    /// *Configurar Teclas* (`frmCustomKeys`).
    pub fn v_opciones_clasica(&mut self) {
        let Some(mut o) = self.v.opciones.take() else { return };
        if o.pestana == 2 {
            self.teclas_clasicas(&mut o);
            self.v.opciones = Some(o);
            return;
        }
        let a = centrado(469.0, 512.0);
        if self.ventana(a, "Opciones") {
            return;
        }
        // Lenguaje (deshabilitado, como en el viejo).
        let f = sub(a, 8.0, 0.0, 217.0, 47.0);
        self.ui.marco(f, "Lenguaje (Desabilitado)");
        let combo = sub(f, 12.0, 16.0, 193.0, 21.0);
        self.ui.rect(combo, ui::W_GRIS);
        self.ui.borde3d(combo, false);
        self.ui.texto("Español", combo.x + 4.0, combo.y + 4.0, 11.0, ui::W_SOMBRA);
        // Sonidos.
        let f = sub(a, 8.0, 48.0, 217.0, 257.0);
        self.ui.marco(f, "Sonidos");
        let c = &mut o.cfg.sonido;
        self.ui.casilla(f.x + 8.0, f.y + 24.0, "Musica habilitada", &mut c.musica);
        self.ui.casilla(f.x + 8.0, f.y + 40.0, "Sonido habilitado", &mut c.efectos);
        self.casilla_gris(f.x + 8.0, f.y + 64.0, "Efecto de navegacion");
        self.casilla_gris(f.x + 8.0, f.y + 80.0, "Efectos de sonido");
        self.ui.texto("Reproducir Midi", f.x + 8.0, f.y + 96.0, 11.0, ui::W_SOMBRA);
        self.ui.texto("Volumen de musica", f.x + 8.0, f.y + 128.0, 11.0, BLACK);
        let mut vm = o.cfg.sonido.volumen_musica;
        self.deslizador_windows(sub(f, 8.0, 144.0, 193.0, 17.0), &mut vm, true);
        o.cfg.sonido.volumen_musica = vm;
        self.ui.texto("Volumen de sonidos", f.x + 8.0, f.y + 168.0, 11.0, BLACK);
        let mut ve = o.cfg.sonido.volumen_efectos;
        self.deslizador_windows(sub(f, 8.0, 184.0, 193.0, 17.0), &mut ve, true);
        o.cfg.sonido.volumen_efectos = ve;
        self.ui.texto("Volumen sonidos ambientales", f.x + 8.0, f.y + 208.0, 11.0, ui::W_SOMBRA);
        let mut amb = 0;
        self.deslizador_windows(sub(f, 8.0, 224.0, 193.0, 17.0), &mut amb, false);
        // Interfaz y video (Frame3 del viejo, donde estaban "Nombre en el Mapa" y los skins).
        let f = sub(a, 240.0, 8.0, 219.0, 199.0);
        self.ui.marco(f, "Interfaz");
        let mut clasica = o.cfg.juego.interfaz != "nueva";
        let mut y = f.y + 20.0;
        let paso = 19.0;
        self.ui.casilla(f.x + 12.0, y, "Interfaz clásica", &mut clasica);
        o.cfg.juego.interfaz = if clasica { "clasica" } else { "nueva" }.to_string();
        y += paso;
        self.ui.casilla(f.x + 12.0, y, "Nombres de los personajes", &mut o.cfg.juego.nombres);
        y += paso;
        self.ui.casilla(f.x + 12.0, y, "Pantalla completa", &mut o.cfg.video.pantalla_completa);
        y += paso;
        self.ui.casilla(f.x + 12.0, y, "Sincronización vertical", &mut o.cfg.video.vsync);
        y += paso;
        self.ui.casilla(f.x + 12.0, y, "Suavizar la imagen", &mut o.cfg.video.suavizado);
        y += paso;
        self.ui.casilla(f.x + 12.0, y, "Mostrar FPS", &mut o.cfg.video.mostrar_fps);
        y += paso;
        self.ui.casilla(f.x + 12.0, y, "Preguntar cantidad al tirar", &mut o.cfg.juego.confirmar_tirar);
        y += paso;
        let mut rec = o.cfg.cuenta.recordar;
        self.ui.casilla(f.x + 12.0, y, "Recordar la cuenta", &mut rec);
        o.cfg.cuenta.recordar = rec;
        y += paso;
        self.ui.casilla(f.x + 12.0, y, "WASD también camina", &mut o.cfg.teclas.wasd);
        // Botones de la derecha.
        if self.ui.boton(sub(a, 256.0, 216.0, 185.0, 25.0), "Cambiar Contraseña") {
            self.mensaje("El servidor no permite cambiar la contraseña desde el juego.");
        }
        if self.ui.boton(sub(a, 256.0, 248.0, 185.0, 25.0), "Mapa del Juego") {
            self.v.mapa = true;
            self.v.mapa_capa = 2;
        }
        if self.ui.boton(sub(a, 256.0, 280.0, 185.0, 25.0), "Manual de Argentum Online") {
            self.comando("/AYUDA");
        }
        self.ui.boton_ex(sub(a, 256.0, 312.0, 185.0, 25.0), "Luz en Mouse", false);
        // Límite de FPS en el lugar de la sensibilidad del mouse.
        self.ui.texto("Límite de FPS (0 = libre):", a.x + 256.0, a.y + 346.0, 11.0, BLACK);
        let mut fps = o.cfg.video.fps_maximo.to_string();
        self.ui.campo("op.fps", sub(a, 280.0, 364.0, 137.0, 21.0), &mut fps, OpcCampo { clave: false, max: 3, solo_numeros: true });
        o.cfg.video.fps_maximo = fps.trim().parse().unwrap_or(0);
        // Información.
        let f = sub(a, 8.0, 312.0, 217.0, 105.0);
        self.ui.marco(f, "Informaciòn");
        if self.ui.boton(sub(f, 12.0, 20.0, 193.0, 23.0), "Pagina Web") {
            self.consola("www.cover-ao.com.ar", WHITE, false, false, Canal::Chat);
        }
        if self.ui.boton(sub(f, 12.0, 46.0, 193.0, 23.0), "Foro") {
            self.consola("www.cover-ao.com.ar", WHITE, false, false, Canal::Chat);
        }
        if self.ui.boton(sub(f, 12.0, 72.0, 193.0, 23.0), "Ayuda") {
            self.comando("/AYUDA");
        }
        if self.ui.boton(sub(a, 8.0, 424.0, 217.0, 24.0), "Configurar Teclas") {
            o.pestana = 2;
        }
        if self.ui.boton(sub(a, 8.0, 456.0, 217.0, 24.0), "Cerrar y Guardar") {
            self.aplicar_opciones(o.cfg);
            self.ui.foco = None;
            return;
        }
        self.v.opciones = Some(o);
    }

    /// `frmCustomKeys`: una tecla por acción; clic y apretar la nueva.
    fn teclas_clasicas(&mut self, o: &mut VOpciones) {
        let a = centrado(520.0, 460.0);
        if self.ventana(a, "Configurar Teclas") {
            o.pestana = 0;
            o.esperando_tecla = None;
            return;
        }
        let campos = crate::ventanas::teclas_editables(&mut o.cfg.teclas);
        let nombres: Vec<(&'static str, String)> = campos.iter().map(|(n, v)| (*n, (**v).clone())).collect();
        drop(campos);
        let por_col = nombres.len().div_ceil(2);
        for (i, (n, v)) in nombres.iter().enumerate() {
            let (cx, fila) = if i < por_col { (a.x + 10.0, i) } else { (a.x + 266.0, i - por_col) };
            let yy = a.y + 8.0 + fila as f32 * 21.0;
            self.ui.texto(n, cx, yy + 4.0, 11.0, BLACK);
            let esperando = o.esperando_tecla == Some(i);
            let t = if esperando { "Apretá una tecla…".to_string() } else if v.is_empty() { "(ninguna)".into() } else { v.clone() };
            let c = r(cx + 128.0, yy, 112.0, 19.0);
            self.ui.rect(c, if esperando { ui::W_SELEC } else { WHITE });
            self.ui.borde3d(c, false);
            self.ui.texto_centrado(&t, c.x + c.w / 2.0, c.y + 3.0, 11.0, if esperando { WHITE } else { BLACK });
            if self.boton_fondo(c) {
                o.esperando_tecla = Some(i);
            }
        }
        let yb = a.y + a.h - 34.0;
        if self.ui.boton(r(a.x + 10.0, yb, 160.0, 25.0), "Teclas por defecto") {
            let wasd = o.cfg.teclas.wasd;
            o.cfg.teclas = Default::default();
            o.cfg.teclas.wasd = wasd;
            o.esperando_tecla = None;
        }
        if self.ui.boton(r(a.x + a.w - 110.0, yb, 100.0, 25.0), "Aceptar") {
            o.pestana = 0;
            o.esperando_tecla = None;
        }
        if let Some(i) = o.esperando_tecla {
            if is_key_pressed(KeyCode::Escape) {
                o.esperando_tecla = None;
                self.ui.escape = false;
            } else if let Some(k) = crate::teclas::todas().find(|k| is_key_pressed(*k)) {
                if let Some(nombre) = crate::teclas::tecla_a_nombre(k) {
                    let mut campos = crate::ventanas::teclas_editables(&mut o.cfg.teclas);
                    *campos[i].1 = nombre.to_string();
                }
                o.esperando_tecla = None;
            }
        }
    }
}

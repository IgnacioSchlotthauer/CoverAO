//! Ventanas del juego (F4): comercio con NPC, banco, comercio entre usuarios, herrería y
//! carpintería, clanes, party, estadísticas, skills, opciones, mapa del mundo y diálogos.

use ao_protocol::ClientPacket as C;
use macroquad::prelude::*;

use crate::app::*;
use crate::teclas;
use crate::ui::{self, r, OpcCampo, R};

fn texto_item(it: &Item, precio: bool) -> String {
    if it.vacio() {
        return "Nada".into();
    }
    if precio {
        format!(
            "{} ({}) — ${}",
            it.nombre,
            it.cantidad,
            it.precio.round() as i64
        )
    } else {
        format!("{} ({})", it.nombre, it.cantidad)
    }
}

fn cantidad(s: &str) -> i32 {
    s.trim().parse::<i32>().unwrap_or(0)
}

const NUMERO: OpcCampo = OpcCampo {
    clave: false,
    max: 9,
    solo_numeros: true,
};
const TEXTO: OpcCampo = OpcCampo {
    clave: false,
    max: 200,
    solo_numeros: false,
};

impl App {
    /// Ventana con registro de su rectángulo (ver [`App::zonas`]).
    pub fn ventana(&mut self, a: R, titulo: &str) -> bool {
        // Con el aspecto de Windows o el medieval la barra de título y el borde van por fuera
        // de `a`.
        self.zonas.push(self.ui.marco_ventana(a));
        self.ui.ventana(a, titulo)
    }

    /// Detalle del ítem seleccionado debajo de una lista.
    fn detalle_item(&mut self, it: &Item, x: f32, y: f32) {
        if it.vacio() {
            return;
        }
        let (w, h) = (32.0, 32.0);
        self.ui
            .rect(r(x, y, 36.0, 36.0), Color::new(0.0, 0.0, 0.0, 0.6));
        self.grh_ui(it.grh as i32, x + 2.0, y + 2.0, w, h, WHITE);
        let mut l = vec![it.nombre.clone()];
        let mut s = String::new();
        if it.max_hit > 0 {
            s += &format!("Golpe {}/{}  ", it.min_hit, it.max_hit);
        }
        if it.def > 0 {
            s += &format!("Defensa {}  ", it.def);
        }
        if it.precio > 0.0 {
            s += &format!("Valor ${}", it.precio.round() as i64);
        }
        l.push(s);
        for (i, t) in l.iter().enumerate() {
            self.ui
                .texto(t, x + 42.0, y + 2.0 + i as f32 * 16.0, 12.0, ui::C_TEXTO);
        }
    }

    /// Cierra una ventana no modal (Escape con ella arriba). Las de comercio avisan al
    /// servidor, como su botón de salir.
    pub fn cerrar_ventana(&mut self, v: Vid) {
        match v {
            Vid::Comercio => {
                if self.v.comercio.take().is_some() {
                    self.enviar(C::CommerceEnd);
                }
            }
            Vid::Banco => {
                if self.v.banco.take().is_some() {
                    self.enviar(C::BankEnd);
                }
            }
            Vid::ComercioUsu => {
                if self.v.comercio_usu.take().is_some() {
                    self.enviar(C::UserCommerceEnd);
                }
            }
            Vid::Herrero => self.v.herrero = None,
            Vid::Carpintero => self.v.carpintero = None,
            Vid::Oficio => self.v.oficio = None,
            Vid::Quests => self.v.quests = None,
            Vid::Lider => self.v.lider = None,
            Vid::Lista => self.v.lista = None,
            Vid::Estadisticas => self.v.estadisticas = false,
            Vid::Skills => self.v.skills = None,
            Vid::Party => self.v.party = false,
            Vid::MapaLocal => self.v.mapa_local = false,
            // Con la ficha de una criatura abierta, Escape vuelve a la lista (C-170).
            Vid::Mapa => {
                if !self.cerrar_ficha_mapa() {
                    self.v.mapa = false;
                }
            }
            Vid::Info => self.v.info = None,
            Vid::Peticion => self.v.peticion = None,
            Vid::Cartel => self.v.cartel = None,
            Vid::Foro => self.v.foro_v = None,
            Vid::Correo => self.v.correo = None,
            Vid::Amigos => self.v.amigos = None,
            Vid::Familiar => self.v.familiar = None,
            Vid::Guia => self.v.guia = None,
            Vid::Ranking => self.v.ranking = None,
            Vid::Cola => self.v.cola = None,
            Vid::Titulos => self.v.titulos = None,
            Vid::Torneo => self.v.torneo = None,
            Vid::Bandos => self.v.bandos = None,
            Vid::Clanes => self.v.clanes = None,
            Vid::PanelGm => self.v.panel_gm = None,
            Vid::GmMod => self.v.gm_mod = None,
            Vid::Subasta => self.cerrar_subasta(),
        }
        self.ui.foco = None;
        let cl = self.cfg.clasica();
        self.v.actualizar_orden(cl);
    }

    /// Dibuja una ventana no modal: registra sus rectángulos (para pasarla al frente con un
    /// clic), sólo le deja ver el Escape si es la de arriba (`tope`) y no le deja ver el mouse
    /// donde la tapa otra ventana dibujada encima (si no, un clic sobre la de arriba también
    /// apretaba el botón de la de abajo). Con una ventana que toma el teclado abierta (cantidad,
    /// fundar clan, web del clan, preguntas...) ninguna recibe el mouse, como un `Show vbModal`
    /// del VB6: si no, el campo o el botón de la ventana de abajo se llevaba el clic (C-160).
    fn dibujar_no_modal(&mut self, id: Vid, tope: Option<Vid>, esc_libre: &mut bool) {
        let n = self.zonas.len();
        let suyo = tope == Some(id) && *esc_libre;
        self.ui.escape = suyo;
        let encima: Vec<Vid> = self
            .v
            .orden
            .iter()
            .skip_while(|v| **v != id)
            .skip(1)
            .copied()
            .collect();
        let tapada = self.v.alguna_modal()
            || self
                .zonas_vid_prev
                .iter()
                .any(|(v, z)| encima.contains(v) && z.contiene(self.ui.mouse));
        let guardado = (
            self.ui.mouse,
            self.ui.click,
            self.ui.click_der,
            self.ui.doble_click,
            self.ui.rueda,
        );
        if tapada {
            self.ui.mouse = vec2(-10_000.0, -10_000.0);
            self.ui.click = false;
            self.ui.click_der = false;
            self.ui.doble_click = false;
            self.ui.rueda = 0.0;
        }
        let cl = self.cfg.clasica();
        match id {
            Vid::Comercio => {
                if cl {
                    self.v_comercio_clasico()
                } else {
                    self.v_comercio()
                }
            }
            Vid::Banco => {
                if cl {
                    self.v_banco_clasico()
                } else {
                    self.v_banco()
                }
            }
            Vid::ComercioUsu => {
                if cl {
                    self.con_windows(App::v_comercio_usu_clasico)
                } else {
                    self.v_comercio_usu()
                }
            }
            Vid::Herrero => {
                if cl {
                    self.con_windows(App::v_herrero_clasico)
                } else {
                    self.v_herrero()
                }
            }
            Vid::Carpintero => {
                if cl {
                    self.con_windows(App::v_carpintero_clasico)
                } else {
                    self.v_carpintero()
                }
            }
            Vid::Oficio => self.v_oficio_cualquiera(),
            Vid::Quests => self.v_quests_cualquiera(),
            Vid::Lider => {
                if cl {
                    self.con_windows(App::v_lider_clasico)
                } else {
                    self.v_lider()
                }
            }
            Vid::Lista => {
                if cl {
                    self.con_windows(App::v_lista_clasica)
                } else {
                    self.v_lista()
                }
            }
            Vid::Estadisticas => {
                if cl {
                    self.v_estadisticas_clasica()
                } else {
                    self.v_estadisticas()
                }
            }
            Vid::Skills => self.v_skills(),
            Vid::Party => {
                if cl {
                    self.con_windows(App::v_party)
                } else {
                    self.v_party()
                }
            }
            Vid::MapaLocal => self.v_mapa_local(),
            Vid::Mapa => {
                if cl {
                    self.con_windows(App::v_mapa_mundo)
                } else {
                    self.v_mapa_mundo()
                }
            }
            Vid::Info => {
                if cl {
                    self.con_windows(App::v_info_clasica)
                } else {
                    self.v_info()
                }
            }
            Vid::Peticion => {
                if cl {
                    self.con_windows(App::v_peticion_clasica)
                } else {
                    self.v_peticion()
                }
            }
            // El cartel se dibuja con la vista (hud).
            Vid::Cartel => {}
            Vid::Foro => self.con_windows(App::v_foro),
            Vid::Correo => self.con_windows(App::v_correo),
            Vid::Amigos => self.con_windows(App::v_amigos),
            Vid::Familiar => self.con_windows(App::v_familiar),
            Vid::Guia => self.v_guia(),
            Vid::Ranking => self.v_ranking(),
            Vid::Cola => self.v_cola(),
            Vid::Titulos => self.v_titulos(),
            Vid::Torneo => self.v_torneo(),
            Vid::Bandos => self.v_bandos(),
            Vid::Clanes => self.v_clanes(),
            Vid::PanelGm => self.con_windows(App::v_panel_gm),
            Vid::GmMod => self.v_gm_mod(),
            Vid::Subasta => self.v_subasta(),
        }
        if tapada {
            let usado = self.ui.click_usado;
            (
                self.ui.mouse,
                self.ui.click,
                self.ui.click_der,
                self.ui.doble_click,
                self.ui.rueda,
            ) = guardado;
            self.ui.click_usado = usado;
        }
        if suyo {
            *esc_libre = self.ui.escape;
        }
        self.ui.escape = *esc_libre;
        let nuevas: Vec<R> = self.zonas[n..].to_vec();
        self.zonas_vid.extend(nuevas.into_iter().map(|z| (id, z)));
    }

    /// Dibuja todas las ventanas abiertas.
    ///
    /// Las no modales se dibujan en el orden de [`Ventanas::orden`]: la última que se abrió o
    /// en la que se hizo clic queda arriba. Escape cierra primero las ventanas que toman el
    /// teclado (cantidad, opciones, preguntas...); si no hay ninguna, sólo la ventana no modal
    /// de arriba (C-141). Antes cerraba todas de una vez.
    pub fn ventanas(&mut self) {
        let cl = self.cfg.clasica();
        self.v.actualizar_orden(cl);
        self.zonas_vid_prev = std::mem::take(&mut self.zonas_vid);
        if self.ui.click && !self.v.alguna_modal() {
            if let Some((id, _)) = self
                .zonas_vid_prev
                .iter()
                .rev()
                .find(|(_, z)| z.contiene(self.ui.mouse))
            {
                let id = *id;
                // `zonas_vid_prev` va de abajo hacia arriba: la última que contiene el mouse es
                // la que se ve.
                let arriba = self
                    .v
                    .orden
                    .iter()
                    .rev()
                    .find(|v| {
                        self.zonas_vid_prev
                            .iter()
                            .any(|(x, z)| x == *v && z.contiene(self.ui.mouse))
                    })
                    .copied()
                    .unwrap_or(id);
                self.v.al_frente(arriba);
            }
        }
        let hay_modal = self.v.alguna_modal() || self.v.menu_chat;
        let esc_juego = self.ui.escape && !self.escribiendo && self.mensajes.is_empty();
        let tope = if esc_juego && !hay_modal {
            self.v.orden.last().copied()
        } else {
            None
        };
        let mut esc = self.ui.escape;
        for id in self.v.orden.clone() {
            self.dibujar_no_modal(id, tope, &mut esc);
        }
        type Dibujo = fn(&mut App);
        // De acá en adelante, las que toman el teclado (ven el Escape si nadie lo usó).
        self.ui.escape = esc;
        if let Some(paso) = self.v.fundar.as_ref().map(|f| f.paso) {
            // Editar el códice (paso 2) o la web (paso 3) del clan sólo está en las ventanas
            // de la clásica: la interfaz nueva las usa también.
            if cl || paso >= 2 {
                self.con_windows(App::v_fundar_clasico);
            } else {
                self.v_fundar();
            }
        }
        if self.v.solicitud_clan.is_some() {
            if cl {
                self.con_windows(App::v_solicitud_clan_clasica);
            } else {
                self.v_solicitud_clan();
            }
        }
        if self.v.cantidad.is_some() {
            if cl {
                self.v_cantidad_clasica();
            } else {
                self.v_cantidad();
            }
        }
        if self.v.opciones.is_some() {
            if cl {
                self.con_windows(App::v_opciones_clasica);
            } else {
                self.v_opciones();
            }
        }
        if self.v.macro_editar.is_some() {
            self.con_windows(App::v_macro);
        }
        let extras: [(bool, Dibujo); 5] = [
            (self.v.motd.is_some(), App::v_motd),
            (self.v.mensajes_rapidos.is_some(), App::v_mensajes_rapidos),
            (self.v.consejo.is_some(), App::v_consejo),
            (self.v.pregunta.is_some(), App::v_pregunta),
            (self.v.confirmar.is_some(), App::v_confirmar),
        ];
        for (abierta, dibujar) in extras {
            if abierta {
                self.con_windows(dibujar);
            }
        }
        if self.v.confirmar_salir {
            if cl {
                self.con_windows(App::v_salir);
            } else {
                self.v_salir();
            }
        }
        // Escape: primero las que toman el teclado (también con el cursor en uno de sus
        // campos), después la ventana no modal de arriba y, si no hay ninguna, suelta el
        // hechizo o la herramienta elegidos.
        if self.ui.escape && !self.escribiendo && self.mensajes.is_empty() {
            self.ui.escape = false;
            self.ui.foco = None;
            if self.v.cantidad.take().is_some()
                || self.v.solicitud_clan.take().is_some()
                || self.v.fundar.take().is_some()
                || self.v.consejo.take().is_some()
                || self.v.mensajes_rapidos.take().is_some()
                || self.v.motd.take().is_some()
                || self
                    .v
                    .opciones
                    .take()
                    .inspect(|o| self.opciones_descartadas(o))
                    .is_some()
                || self.v.macro_editar.take().is_some()
                || std::mem::take(&mut self.v.menu_chat)
                || std::mem::take(&mut self.v.confirmar_salir)
            {
                return;
            }
            if let Some(v) = tope {
                self.cerrar_ventana(v);
                return;
            }
            if self.usando_skill != 0 {
                self.usando_skill = 0;
            } else if self.pantalla == Pantalla::Juego {
                // Escape sin nada abierto ni elegido: la misma pregunta que el botón de salir.
                self.v.confirmar_salir = true;
            }
        }
    }

    // ------------------------------------------------------------------ Comercio con NPC

    fn v_comercio(&mut self) {
        let a = r(120.0, 90.0, 560.0, 420.0);
        if self.ventana(a, "Comerciar") {
            self.enviar(C::CommerceEnd);
            self.v.comercio = None;
            return;
        }
        let Some(mut v) = self.v.comercio.take() else {
            return;
        };
        if self.v.npc_inv.len() < MAX_NPC {
            self.v.npc_inv.resize(MAX_NPC, Item::default());
        }
        let npc: Vec<String> = self.v.npc_inv.iter().map(|i| texto_item(i, true)).collect();
        let inv: Vec<String> = self.inv.iter().map(|i| texto_item(i, true)).collect();
        self.ui
            .texto_ex("Vendedor", a.x + 14.0, a.y + 30.0, 13.0, ui::C_TITULO, true);
        self.ui.texto_ex(
            "Tu inventario",
            a.x + 290.0,
            a.y + 30.0,
            13.0,
            ui::C_TITULO,
            true,
        );
        let l1 = r(a.x + 12.0, a.y + 48.0, 260.0, 250.0);
        let l2 = r(a.x + 288.0, a.y + 48.0, 260.0, 250.0);
        // C-198: flechas para elegir (ver `crate::navegar`).
        self.flechas_tienda(&mut v, npc.len(), inv.len(), ((l1.h - 4.0) / 16.0) as usize);
        if let Some((i, _)) = self.ui.lista(l1, &npc, v.sel_npc, &mut v.scroll_npc, 16.0) {
            v.sel_npc = Some(i);
            v.sel_inv = None;
            v.teclado = false;
        }
        if let Some((i, _)) = self.ui.lista(l2, &inv, v.sel_inv, &mut v.scroll_inv, 16.0) {
            v.sel_inv = Some(i);
            v.sel_npc = None;
            v.teclado = false;
        }
        let it = match (v.sel_npc, v.sel_inv) {
            (Some(i), _) => self.v.npc_inv.get(i).cloned(),
            (_, Some(i)) => self.inv.get(i).cloned(),
            _ => None,
        };
        if let Some(it) = it {
            self.detalle_item(&it, a.x + 14.0, a.y + 306.0);
        }
        let y = a.y + a.h - 70.0;
        self.ui
            .texto("Cantidad:", a.x + 290.0, y + 4.0, 13.0, ui::C_TEXTO);
        let enter_campo = self.ui.campo(
            "com.cant",
            r(a.x + 360.0, y, 80.0, 22.0),
            &mut v.cantidad,
            NUMERO,
        );
        // C-198: cantidades rápidas, acotadas al oro y a lo que tiene el vendedor (o a la pila).
        let max = match (v.sel_npc, v.sel_inv) {
            (Some(i), _) => self.v.npc_inv.get(i).filter(|it| !it.vacio()).map(|it| {
                crate::cantidad_rapida::max_compra(
                    self.user.oro as i64,
                    it.precio,
                    it.cantidad as i64,
                )
            }),
            (_, Some(i)) => self
                .inv
                .get(i)
                .filter(|it| !it.vacio())
                .map(|it| it.cantidad as i64),
            _ => None,
        };
        self.botones_cantidad(
            r(a.x + 290.0, y - 26.0, 258.0, 20.0),
            &mut v.cantidad,
            max,
            crate::cantidad_rapida::MAX_PILA,
            true,
        );
        let n = cantidad(&v.cantidad).clamp(1, 10000) as i16;
        let enter = enter_campo
            || (v.teclado && self.flechas_para(Vid::Comercio, "com.cant") && self.enter_lista());
        if self.ui.boton_ex(
            r(a.x + 14.0, a.y + a.h - 38.0, 160.0, 28.0),
            "Comprar",
            v.sel_npc.is_some(),
        ) || (enter && v.sel_npc.is_some())
        {
            if let Some(i) = v.sel_npc {
                self.enviar(C::CommerceBuy {
                    slot: i as u8 + 1,
                    amount: n,
                });
            }
        }
        // D-438: con un pasaje del pirata elegido, pagarlo y viajar en el momento.
        if let Some(i) = self.pasaje_elegido(v.sel_npc) {
            if self
                .ui
                .boton(r(a.x + 180.0, a.y + a.h - 38.0, 104.0, 28.0), "Viajar ya")
            {
                self.viajar_ya(i);
            }
        }
        if self.ui.boton_ex(
            r(a.x + 290.0, a.y + a.h - 38.0, 160.0, 28.0),
            "Vender",
            v.sel_inv.is_some(),
        ) || (enter && v.sel_inv.is_some())
        {
            if let Some(i) = v.sel_inv {
                self.enviar(C::CommerceSell {
                    slot: i as u8 + 1,
                    amount: n,
                });
            }
        }
        if self
            .ui
            .boton(r(a.x + a.w - 90.0, a.y + a.h - 38.0, 76.0, 28.0), "Salir")
        {
            self.enviar(C::CommerceEnd);
            return;
        }
        if self.v.comercio.is_none() {
            self.v.comercio = Some(v);
        }
    }

    // ------------------------------------------------------------------ Banco

    fn v_banco(&mut self) {
        let a = r(120.0, 90.0, 560.0, 440.0);
        if self.ventana(a, "Bóveda") {
            self.enviar(C::BankEnd);
            self.v.banco = None;
            return;
        }
        let Some(mut v) = self.v.banco.take() else {
            return;
        };
        let banco: Vec<String> = self.banco.iter().map(|i| texto_item(i, false)).collect();
        let inv: Vec<String> = self.inv.iter().map(|i| texto_item(i, false)).collect();
        self.ui
            .texto_ex("Bóveda", a.x + 14.0, a.y + 30.0, 13.0, ui::C_TITULO, true);
        // D-210: el oro depositado (antes sólo lo decía el banquero).
        if let Some(oro) = self.v.oro_banco {
            let t = format!(
                "· {}: {}",
                if self.battle.activo { "Monedas depositadas" } else { "Oro depositado" },
                crate::datos_juego::miles(oro as i64)
            );
            let x = a.x + 14.0 + self.ui.ancho_texto_ex("Bóveda", 13.0, true) + 8.0;
            self.ui.texto_ex(
                &t,
                x,
                a.y + 31.0,
                12.0,
                Color::from_rgba(255, 215, 80, 255),
                true,
            );
        }
        self.ui.texto_ex(
            "Tu inventario",
            a.x + 290.0,
            a.y + 30.0,
            13.0,
            ui::C_TITULO,
            true,
        );
        let l1 = r(a.x + 12.0, a.y + 48.0, 260.0, 240.0);
        let l2 = r(a.x + 288.0, a.y + 48.0, 260.0, 240.0);
        // C-198: flechas para elegir; después, Enter retira o deposita.
        let visibles = ((l1.h - 4.0) / 16.0) as usize;
        if self.flechas_dos_listas(
            Vid::Banco,
            "ban.cant",
            (&mut v.sel_banco, &mut v.scroll_banco, banco.len()),
            (&mut v.sel_inv, &mut v.scroll_inv, inv.len()),
            visibles,
        ) {
            v.teclado = true;
        }
        if let Some((i, _)) = self
            .ui
            .lista(l1, &banco, v.sel_banco, &mut v.scroll_banco, 16.0)
        {
            v.sel_banco = Some(i);
            v.sel_inv = None;
            v.teclado = false;
        }
        if let Some((i, _)) = self.ui.lista(l2, &inv, v.sel_inv, &mut v.scroll_inv, 16.0) {
            v.sel_inv = Some(i);
            v.sel_banco = None;
            v.teclado = false;
        }
        let it = match (v.sel_banco, v.sel_inv) {
            (Some(i), _) => self.banco.get(i).cloned(),
            (_, Some(i)) => self.inv.get(i).cloned(),
            _ => None,
        };
        if let Some(it) = it {
            self.detalle_item(&it, a.x + 14.0, a.y + 296.0);
        }
        let y = a.y + 340.0;
        self.ui
            .texto("Cantidad:", a.x + 290.0, y + 4.0, 13.0, ui::C_TEXTO);
        self.ui.campo(
            "ban.cant",
            r(a.x + 360.0, y, 80.0, 22.0),
            &mut v.cantidad,
            NUMERO,
        );
        // C-198: cantidades rápidas (hasta la pila elegida).
        let max = match (v.sel_banco, v.sel_inv) {
            (Some(i), _) => self
                .banco
                .get(i)
                .filter(|it| !it.vacio())
                .map(|it| it.cantidad as i64),
            (_, Some(i)) => self
                .inv
                .get(i)
                .filter(|it| !it.vacio())
                .map(|it| it.cantidad as i64),
            _ => None,
        };
        self.botones_cantidad(
            r(a.x + 290.0, y - 26.0, 258.0, 20.0),
            &mut v.cantidad,
            max,
            crate::cantidad_rapida::MAX_PILA,
            true,
        );
        let n = cantidad(&v.cantidad).clamp(1, 10000) as i16;
        let yb = a.y + a.h - 76.0;
        let enter = v.teclado && self.flechas_para(Vid::Banco, "ban.cant") && self.enter_lista();
        if self.ui.boton_ex(
            r(a.x + 14.0, yb, 160.0, 26.0),
            "Retirar",
            v.sel_banco.is_some(),
        ) || (enter && v.sel_banco.is_some())
        {
            if let Some(i) = v.sel_banco {
                self.enviar(C::BankExtractItem {
                    slot: i as u8 + 1,
                    amount: n,
                });
            }
        }
        if self.ui.boton_ex(
            r(a.x + 290.0, yb, 160.0, 26.0),
            "Depositar",
            v.sel_inv.is_some(),
        ) || (enter && v.sel_inv.is_some())
        {
            if let Some(i) = v.sel_inv {
                self.enviar(C::BankDeposit {
                    slot: i as u8 + 1,
                    amount: n,
                });
            }
        }
        // Oro.
        let yo = a.y + a.h - 40.0;
        self.ui.texto(
            &format!("Oro encima: {}", self.user.oro),
            a.x + 14.0,
            yo + 5.0,
            12.0,
            Color::from_rgba(255, 215, 80, 255),
        );
        self.ui.campo(
            "ban.oro",
            r(a.x + 170.0, yo, 90.0, 24.0),
            &mut v.oro,
            NUMERO,
        );
        let oro = cantidad(&v.oro);
        if self
            .ui
            .boton_ex(r(a.x + 266.0, yo, 110.0, 24.0), "Depositar oro", oro > 0)
        {
            self.enviar(C::BankDepositGold { amount: oro });
            v.oro.clear();
        }
        if self
            .ui
            .boton_ex(r(a.x + 380.0, yo, 100.0, 24.0), "Retirar oro", oro > 0)
        {
            self.enviar(C::BankExtractGold { amount: oro });
            v.oro.clear();
        }
        if self.ui.boton(r(a.x + a.w - 72.0, yo, 60.0, 24.0), "Salir") {
            self.enviar(C::BankEnd);
            return;
        }
        if self.v.banco.is_none() {
            self.v.banco = Some(v);
        }
    }

    // ------------------------------------------------------------------ Comercio entre usuarios

    fn v_comercio_usu(&mut self) {
        let a = r(150.0, 100.0, 500.0, 380.0);
        if self.ventana(a, "Comerciar con otro usuario") {
            self.enviar(C::UserCommerceEnd);
            self.v.comercio_usu = None;
            return;
        }
        let Some(mut v) = self.v.comercio_usu.take() else {
            return;
        };
        let inv: Vec<String> = self.inv.iter().map(|i| texto_item(i, false)).collect();
        self.ui.texto_ex(
            "Tu inventario",
            a.x + 14.0,
            a.y + 30.0,
            13.0,
            ui::C_TITULO,
            true,
        );
        let l = r(a.x + 12.0, a.y + 48.0, 230.0, 214.0);
        if let Some((i, _)) = self.ui.lista(l, &inv, v.sel_inv, &mut v.scroll, 16.0) {
            v.sel_inv = Some(i);
        }
        self.ui
            .texto("Cantidad:", a.x + 14.0, a.y + 298.0, 13.0, ui::C_TEXTO);
        self.ui.campo(
            "cu.cant",
            r(a.x + 84.0, a.y + 294.0, 80.0, 22.0),
            &mut v.cantidad,
            NUMERO,
        );
        // C-198: cantidades rápidas (hasta la pila elegida).
        let max = v
            .sel_inv
            .and_then(|i| self.inv.get(i))
            .filter(|it| !it.vacio())
            .map(|it| it.cantidad as i64);
        self.botones_cantidad(
            r(a.x + 12.0, a.y + 268.0, 230.0, 20.0),
            &mut v.cantidad,
            max,
            crate::cantidad_rapida::MAX_PILA,
            true,
        );
        let n = cantidad(&v.cantidad).max(1);
        if self.ui.boton_ex(
            r(a.x + 12.0, a.y + 324.0, 110.0, 24.0),
            "Ofrecer ítem",
            v.sel_inv.is_some(),
        ) {
            if let Some(i) = v.sel_inv {
                self.enviar(C::UserCommerceOffer {
                    slot: i as u8 + 1,
                    amount: n,
                });
                v.mi_oferta = Some((self.inv[i].nombre.clone(), n));
            }
        }
        if self
            .ui
            .boton(r(a.x + 128.0, a.y + 324.0, 114.0, 24.0), "Ofrecer oro")
        {
            self.enviar(C::UserCommerceOffer {
                slot: self.flag_oro,
                amount: n,
            });
            v.mi_oferta = Some(("Oro".into(), n));
        }
        let x = a.x + 262.0;
        self.ui
            .texto_ex("Tu oferta", x, a.y + 30.0, 13.0, ui::C_TITULO, true);
        let mia = v
            .mi_oferta
            .as_ref()
            .map(|(n, c)| format!("{n} ({c})"))
            .unwrap_or_else(|| "(nada)".into());
        self.ui.texto(&mia, x, a.y + 50.0, 13.0, ui::C_TEXTO);
        self.ui
            .texto_ex("Oferta del otro", x, a.y + 90.0, 13.0, ui::C_TITULO, true);
        match v.oferta_otro.clone() {
            Some(it) => self.detalle_item(
                &Item {
                    nombre: format!("{} ({})", it.nombre, it.cantidad),
                    ..it
                },
                x,
                a.y + 110.0,
            ),
            None => self
                .ui
                .texto("Esperando la oferta…", x, a.y + 110.0, 13.0, ui::C_GRIS),
        }
        if self.ui.boton_ex(
            r(x, a.y + 300.0, 110.0, 28.0),
            "Aceptar",
            v.oferta_otro.is_some(),
        ) {
            self.enviar(C::UserCommerceOk);
        }
        if self
            .ui
            .boton(r(x + 116.0, a.y + 300.0, 110.0, 28.0), "Rechazar")
        {
            self.enviar(C::UserCommerceReject);
        }
        if self
            .ui
            .boton(r(x + 116.0, a.y + 336.0, 110.0, 28.0), "Cancelar")
        {
            self.enviar(C::UserCommerceEnd);
            return;
        }
        if self.v.comercio_usu.is_none() {
            self.v.comercio_usu = Some(v);
        }
    }

    // ------------------------------------------------------------------ Herrería / carpintería

    fn v_herrero(&mut self) {
        self.v_herrero_taller(false);
    }

    /// Cantidad y *Construir* (o *Detener* con una tanda en curso) de la interfaz nueva.
    pub(crate) fn construir_n_nueva(
        &mut self,
        a: R,
        texto: &mut String,
        hay_sel: bool,
    ) -> Option<u32> {
        let y = a.y + a.h - 40.0;
        self.ui
            .texto("Cantidad", a.x + 172.0, y + 7.0, 13.0, ui::C_TEXTO);
        let enter = self.ui.campo(
            "fabricar.cantidad",
            r(a.x + 232.0, y + 3.0, 44.0, 22.0),
            texto,
            OpcCampo {
                clave: false,
                max: 3,
                solo_numeros: true,
            },
        );
        if let Some(f) = self.fabricacion.clone() {
            self.ui.texto(
                &f.estado(),
                a.x + 12.0,
                a.y + a.h - 58.0,
                12.0,
                Color::from_rgba(120, 230, 120, 255),
            );
            if self.ui.boton(r(a.x + 12.0, y, 150.0, 28.0), "Detener") {
                self.detener_fabricacion("");
            }
            return None;
        }
        if self
            .ui
            .boton_ex(r(a.x + 12.0, y, 150.0, 28.0), "Construir", hay_sel)
            || (enter && hay_sel)
        {
            self.ui.foco = None;
            return Some(crate::fabricar::cantidad(texto));
        }
        None
    }

    fn v_carpintero(&mut self) {
        self.v_carpintero_taller(false);
    }

    // ------------------------------------------------------------------ Listas

    fn v_lista(&mut self) {
        let Some(mut v) = self.v.lista.take() else {
            return;
        };
        let a = r(230.0, 110.0, 340.0, 360.0);
        if self.ventana(a, &v.titulo.clone()) {
            return;
        }
        if let Some((i, doble)) = self.ui.lista(
            r(a.x + 12.0, a.y + 32.0, a.w - 24.0, 266.0),
            &v.items,
            v.sel,
            &mut v.scroll,
            17.0,
        ) {
            v.sel = Some(i);
            if doble && v.tipo == TipoLista::Clanes {
                self.enviar(C::GuildRequestDetails {
                    unused: v.items[i].clone(),
                });
            }
        }
        let sel = v.sel.and_then(|i| v.items.get(i).cloned());
        let hay = sel.is_some();
        let y = a.y + a.h - 50.0;
        let mut cerrar = false;
        match v.tipo {
            TipoLista::Clanes => {
                if self
                    .ui
                    .boton_ex(r(a.x + 12.0, y, 100.0, 26.0), "Detalles", hay)
                {
                    self.enviar(C::GuildRequestDetails {
                        unused: sel.clone().unwrap_or_default(),
                    });
                }
                if self
                    .ui
                    .boton_ex(r(a.x + 118.0, y, 130.0, 26.0), "Pedir ingreso", hay)
                {
                    self.v.solicitud_clan = Some((sel.clone().unwrap_or_default(), String::new()));
                    self.ui.foco = Some(ui::id("sol.texto"));
                }
            }
            TipoLista::Entrenador => {
                if self
                    .ui
                    .boton_ex(r(a.x + 12.0, y, 140.0, 26.0), "Pelear", hay)
                {
                    if let Some(i) = v.sel {
                        self.enviar(C::Train {
                            pet_index: i as u8 + 1,
                        });
                        cerrar = true;
                    }
                }
            }
            TipoLista::Spawn => {
                if self
                    .ui
                    .boton_ex(r(a.x + 12.0, y, 140.0, 26.0), "Invocar", hay)
                {
                    if let Some(i) = v.sel {
                        self.enviar(C::SpawnCreature { npc: i as i16 + 1 });
                    }
                }
            }
            TipoLista::Sos => {
                let nombre = sel.clone().unwrap_or_default();
                let nombre = nombre.split(" - ").next().unwrap_or("").to_string();
                if self.ui.boton_ex(r(a.x + 12.0, y, 100.0, 26.0), "Ir", hay) {
                    self.enviar(C::GoToChar {
                        user_name: nombre.clone(),
                    });
                }
                if self
                    .ui
                    .boton_ex(r(a.x + 118.0, y, 100.0, 26.0), "Borrar", hay)
                {
                    self.enviar(C::SOSRemove { user_name: nombre });
                    if let Some(i) = v.sel.take() {
                        v.items.remove(i);
                    }
                }
            }
            TipoLista::Propuestas { alianza } => {
                let g = sel.clone().unwrap_or_default();
                if self
                    .ui
                    .boton_ex(r(a.x + 12.0, y, 96.0, 26.0), "Detalles", hay)
                {
                    if alianza {
                        self.enviar(C::GuildAllianceDetails { guild: g.clone() });
                    } else {
                        self.enviar(C::GuildPeaceDetails { guild: g.clone() });
                    }
                }
                if self
                    .ui
                    .boton_ex(r(a.x + 112.0, y, 96.0, 26.0), "Aceptar", hay)
                {
                    if alianza {
                        self.enviar(C::GuildAcceptAlliance { guild: g.clone() });
                    } else {
                        self.enviar(C::GuildAcceptPeace { guild: g.clone() });
                    }
                    cerrar = true;
                }
                if self
                    .ui
                    .boton_ex(r(a.x + 212.0, y, 96.0, 26.0), "Rechazar", hay)
                {
                    if alianza {
                        self.enviar(C::GuildRejectAlliance { guild: g });
                    } else {
                        self.enviar(C::GuildRejectPeace { guild: g });
                    }
                    cerrar = true;
                }
            }
            TipoLista::Alineacion => {
                if self
                    .ui
                    .boton_ex(r(a.x + 12.0, y, 140.0, 26.0), "Fundar", hay)
                {
                    if let Some(i) = v.sel {
                        // Real, mal, neutral, legal, criminal (`eClanType`).
                        let tipo = [0u8, 1, 2, 4, 5][i.min(4)];
                        self.enviar(C::GuildFundate { clan_type: tipo });
                        cerrar = true;
                    }
                }
            }
            TipoLista::Informativa => {}
        }
        if self.ui.boton(r(a.x + a.w - 92.0, y, 80.0, 26.0), "Cerrar") || cerrar {
            return;
        }
        if self.v.lista.is_none() {
            self.v.lista = Some(v);
        }
    }

    fn v_solicitud_clan(&mut self) {
        let a = r(220.0, 200.0, 360.0, 170.0);
        let Some((clan, mut texto)) = self.v.solicitud_clan.take() else {
            return;
        };
        if self.ventana(a, &format!("Pedir ingreso a {clan}")) {
            return;
        }
        self.ui.texto(
            "Contale al líder por qué querés entrar:",
            a.x + 12.0,
            a.y + 34.0,
            13.0,
            ui::C_TEXTO,
        );
        let enter = self.ui.campo(
            "sol.texto",
            r(a.x + 12.0, a.y + 56.0, a.w - 24.0, 24.0),
            &mut texto,
            TEXTO,
        );
        if self
            .ui
            .boton(r(a.x + 12.0, a.y + a.h - 44.0, 120.0, 28.0), "Enviar")
            || enter
        {
            self.enviar(C::GuildRequestMembership {
                guild: clan,
                application: texto,
            });
            self.ui.foco = None;
            return;
        }
        if self.ui.boton(
            r(a.x + a.w - 112.0, a.y + a.h - 44.0, 100.0, 28.0),
            "Cancelar",
        ) {
            self.ui.foco = None;
            return;
        }
        self.v.solicitud_clan = Some((clan, texto));
    }

    // ------------------------------------------------------------------ Clan (líder)

    fn v_lider(&mut self) {
        let a = r(110.0, 70.0, 580.0, 470.0);
        if self.ventana(a, "Administración del clan") {
            self.v.lider = None;
            return;
        }
        let Some(mut v) = self.v.lider.take() else {
            return;
        };
        let col = 180.0;
        // Clanes.
        self.ui
            .texto_ex("Clanes", a.x + 12.0, a.y + 30.0, 13.0, ui::C_TITULO, true);
        if let Some((i, _)) = self.ui.lista(
            r(a.x + 12.0, a.y + 48.0, col, 200.0),
            &v.clanes,
            v.sel_clan,
            &mut v.s1,
            16.0,
        ) {
            v.sel_clan = Some(i);
        }
        let clan = v.sel_clan.and_then(|i| v.clanes.get(i).cloned());
        let y = a.y + 254.0;
        let hay = clan.is_some();
        if self
            .ui
            .boton_ex(r(a.x + 12.0, y, 88.0, 22.0), "Detalles", hay)
        {
            self.enviar(C::GuildRequestDetails {
                unused: clan.clone().unwrap_or_default(),
            });
        }
        if self
            .ui
            .boton_ex(r(a.x + 104.0, y, 88.0, 22.0), "Guerra", hay)
        {
            self.enviar(C::GuildDeclareWar {
                guild: clan.clone().unwrap_or_default(),
            });
        }
        if self
            .ui
            .boton_ex(r(a.x + 12.0, y + 26.0, 88.0, 22.0), "Ofrecer paz", hay)
        {
            self.enviar(C::GuildOfferPeace {
                guild: clan.clone().unwrap_or_default(),
                proposal: "Propuesta de paz".into(),
            });
        }
        if self
            .ui
            .boton_ex(r(a.x + 104.0, y + 26.0, 88.0, 22.0), "Ofrecer alianza", hay)
        {
            self.enviar(C::GuildOfferAlliance {
                guild: clan.clone().unwrap_or_default(),
                proposal: "Propuesta de alianza".into(),
            });
        }
        if self
            .ui
            .boton(r(a.x + 12.0, y + 52.0, 88.0, 22.0), "Propuestas paz")
        {
            self.v.lista = Some(VLista {
                titulo: "Propuestas de paz".into(),
                items: vec![],
                sel: None,
                scroll: 0,
                tipo: TipoLista::Propuestas { alianza: false },
            });
            self.enviar(C::GuildPeacePropList);
        }
        if self
            .ui
            .boton(r(a.x + 104.0, y + 52.0, 88.0, 22.0), "Prop. alianza")
        {
            self.v.lista = Some(VLista {
                titulo: "Propuestas de alianza".into(),
                items: vec![],
                sel: None,
                scroll: 0,
                tipo: TipoLista::Propuestas { alianza: true },
            });
            self.enviar(C::GuildAlliancePropList);
        }
        // Miembros.
        let x2 = a.x + 12.0 + col + 12.0;
        self.ui.texto_ex(
            &format!("Miembros ({})", v.miembros.len()),
            x2,
            a.y + 30.0,
            13.0,
            ui::C_TITULO,
            true,
        );
        if let Some((i, _)) = self.ui.lista(
            r(x2, a.y + 48.0, col, 200.0),
            &v.miembros,
            v.sel_miembro,
            &mut v.s2,
            16.0,
        ) {
            v.sel_miembro = Some(i);
        }
        let miembro = v.sel_miembro.and_then(|i| v.miembros.get(i).cloned());
        if self
            .ui
            .boton_ex(r(x2, y, 88.0, 22.0), "Información", miembro.is_some())
        {
            self.enviar(C::GuildMemberInfo {
                unused: miembro.clone().unwrap_or_default(),
            });
        }
        if self
            .ui
            .boton_ex(r(x2 + 92.0, y, 88.0, 22.0), "Echar", miembro.is_some())
        {
            self.enviar(C::GuildKickMember {
                user_name: miembro.clone().unwrap_or_default(),
            });
        }
        if self
            .ui
            .boton(r(x2, y + 26.0, 180.0, 22.0), "Abrir elecciones")
        {
            self.enviar(C::GuildOpenElections);
        }
        // Solicitudes.
        let x3 = x2 + col + 12.0;
        self.ui
            .texto_ex("Solicitudes", x3, a.y + 30.0, 13.0, ui::C_TITULO, true);
        if let Some((i, _)) = self.ui.lista(
            r(x3, a.y + 48.0, col, 200.0),
            &v.solicitudes,
            v.sel_sol,
            &mut v.s3,
            16.0,
        ) {
            v.sel_sol = Some(i);
        }
        let sol = v.sel_sol.and_then(|i| v.solicitudes.get(i).cloned());
        let hay = sol.is_some();
        if self.ui.boton_ex(r(x3, y, 88.0, 22.0), "Ver", hay) {
            self.enviar(C::GuildRequestJoinerInfo {
                user: sol.clone().unwrap_or_default(),
            });
        }
        if self
            .ui
            .boton_ex(r(x3 + 92.0, y, 88.0, 22.0), "Aceptar", hay)
        {
            self.enviar(C::GuildAcceptNewMember {
                user_name: sol.clone().unwrap_or_default(),
            });
            if let Some(i) = v.sel_sol.take() {
                v.solicitudes.remove(i);
            }
        }
        if self
            .ui
            .boton_ex(r(x3, y + 26.0, 180.0, 22.0), "Rechazar", hay)
        {
            self.enviar(C::GuildRejectNewMember {
                user_name: sol.unwrap_or_default(),
                reason: "Solicitud rechazada.".into(),
            });
            if let Some(i) = v.sel_sol.take() {
                v.solicitudes.remove(i);
            }
        }
        // Noticias.
        self.ui.texto_ex(
            "Noticias del clan",
            a.x + 12.0,
            a.y + 340.0,
            13.0,
            ui::C_TITULO,
            true,
        );
        self.ui.campo(
            "lid.noticias",
            r(a.x + 12.0, a.y + 360.0, a.w - 24.0, 24.0),
            &mut v.noticias,
            OpcCampo {
                clave: false,
                max: 400,
                solo_numeros: false,
            },
        );
        if self.ui.boton(
            r(a.x + 12.0, a.y + 390.0, 160.0, 24.0),
            "Actualizar noticias",
        ) {
            self.enviar(C::GuildUpdateNews {
                unused: v.noticias.clone(),
            });
        }
        // `frmGuildLeader`: "Editar Codex o Descripcion" y "Editar URL de la web del clan"
        // (`ClanCodexUpdate` y `GuildNewWebsite`), con las ventanas de la clásica.
        if self.ui.boton(
            r(a.x + 180.0, a.y + 390.0, 196.0, 24.0),
            "Editar códice o descripción",
        ) {
            self.v.fundar = Some(VFundar {
                paso: 2,
                ..Default::default()
            });
            self.ui.foco = Some(ui::id("fun.desc"));
        }
        if self.ui.boton(
            r(a.x + 384.0, a.y + 390.0, 150.0, 24.0),
            "Editar web del clan",
        ) {
            self.v.fundar = Some(VFundar {
                paso: 3,
                ..Default::default()
            });
            self.ui.foco = Some(ui::id("fun.web"));
        }
        if self.ui.boton(
            r(a.x + a.w - 112.0, a.y + a.h - 38.0, 100.0, 28.0),
            "Cerrar",
        ) {
            return;
        }
        self.v.lider = Some(v);
    }

    fn v_fundar(&mut self) {
        let a = r(170.0, 60.0, 460.0, 480.0);
        if self.ventana(a, "Fundar clan") {
            self.v.fundar = None;
            return;
        }
        let Some(mut v) = self.v.fundar.take() else {
            return;
        };
        let mut y = a.y + 32.0;
        self.ui
            .texto("Nombre del clan", a.x + 12.0, y, 13.0, ui::C_TEXTO);
        self.ui.campo(
            "fun.nombre",
            r(a.x + 12.0, y + 16.0, a.w - 24.0, 22.0),
            &mut v.nombre,
            OpcCampo {
                clave: false,
                max: 30,
                solo_numeros: false,
            },
        );
        y += 44.0;
        self.ui.texto("Sitio web", a.x + 12.0, y, 13.0, ui::C_TEXTO);
        self.ui.campo(
            "fun.web",
            r(a.x + 12.0, y + 16.0, a.w - 24.0, 22.0),
            &mut v.web,
            TEXTO,
        );
        y += 44.0;
        self.ui
            .texto("Descripción", a.x + 12.0, y, 13.0, ui::C_TEXTO);
        self.ui.campo(
            "fun.desc",
            r(a.x + 12.0, y + 16.0, a.w - 24.0, 22.0),
            &mut v.desc,
            TEXTO,
        );
        y += 44.0;
        self.ui.texto(
            "Códice (mandamientos del clan, al menos 4)",
            a.x + 12.0,
            y,
            13.0,
            ui::C_TEXTO,
        );
        y += 18.0;
        for i in 0..8 {
            let mut c = std::mem::take(&mut v.codex[i]);
            self.ui.campo(
                &format!("fun.codex{i}"),
                r(a.x + 12.0, y, a.w - 24.0, 20.0),
                &mut c,
                TEXTO,
            );
            v.codex[i] = c;
            y += 24.0;
        }
        let llenos = v.codex.iter().filter(|c| !c.trim().is_empty()).count();
        if self.ui.boton_ex(
            r(a.x + 12.0, a.y + a.h - 40.0, 140.0, 28.0),
            "Fundar",
            !v.nombre.trim().is_empty() && llenos >= 4,
        ) {
            let codex = v
                .codex
                .iter()
                .filter(|c| !c.trim().is_empty())
                .cloned()
                .collect::<Vec<_>>()
                .join("\0");
            self.enviar(C::CreateNewGuild {
                desc: v.desc.clone(),
                guild_name: v.nombre.trim().to_string(),
                site: v.web.clone(),
                codex,
            });
            self.ui.foco = None;
            return;
        }
        if self.ui.boton(
            r(a.x + a.w - 112.0, a.y + a.h - 40.0, 100.0, 28.0),
            "Cancelar",
        ) {
            self.ui.foco = None;
            return;
        }
        self.v.fundar = Some(v);
    }

    // ------------------------------------------------------------------ Textos

    fn v_info(&mut self) {
        let Some((titulo, lineas)) = self.v.info.take() else {
            return;
        };
        let a = r(200.0, 90.0, 400.0, 420.0);
        if self.ventana(a, &titulo) {
            return;
        }
        let mut filas = Vec::new();
        for l in &lineas {
            if l.is_empty() {
                filas.push(String::new());
            } else {
                filas.extend(self.ui.envolver(l, a.w - 30.0, 13.0));
            }
        }
        let mut scroll = 0usize;
        self.ui.lista(
            r(a.x + 10.0, a.y + 30.0, a.w - 20.0, a.h - 76.0),
            &filas,
            None,
            &mut scroll,
            16.0,
        );
        if self.ui.boton(
            r(a.x + a.w / 2.0 - 50.0, a.y + a.h - 38.0, 100.0, 28.0),
            "Cerrar",
        ) {
            return;
        }
        if self.v.info.is_none() {
            self.v.info = Some((titulo, lineas));
        }
    }

    fn v_peticion(&mut self) {
        let Some(t) = self.v.peticion.take() else {
            return;
        };
        let a = r(220.0, 160.0, 360.0, 240.0);
        if self.ventana(a, "Solicitud") {
            return;
        }
        let l = self.ui.envolver(&t, a.w - 24.0, 13.0);
        for (i, s) in l.iter().enumerate().take(10) {
            self.ui.texto(
                s,
                a.x + 12.0,
                a.y + 32.0 + i as f32 * 16.0,
                13.0,
                ui::C_TEXTO,
            );
        }
        if self.ui.boton(
            r(a.x + a.w / 2.0 - 50.0, a.y + a.h - 38.0, 100.0, 28.0),
            "Cerrar",
        ) {
            return;
        }
        self.v.peticion = Some(t);
    }

    // ------------------------------------------------------------------ Estadísticas y skills

    fn v_estadisticas(&mut self) {
        let a = r(150.0, 40.0, 500.0, 520.0);
        if self.ventana(a, "Estadísticas") {
            self.v.estadisticas = false;
            return;
        }
        let u = self.user.clone();
        let x = a.x + 14.0;
        let mut y = a.y + 32.0;
        self.ui.texto_ex(
            &format!(
                "{} — {} {} {} — Nivel {}",
                u.nombre,
                nombre_raza(u.mini.raza),
                if u.mini.genero == 2 {
                    "mujer"
                } else {
                    "hombre"
                },
                nombre_clase(u.mini.clase),
                u.nivel
            ),
            x,
            y,
            14.0,
            ui::C_TITULO,
            true,
        );
        y += 26.0;
        self.ui
            .texto_ex("Atributos", x, y, 13.0, ui::C_TITULO, true);
        for (i, n) in ATRIBUTOS.iter().enumerate() {
            self.ui.texto(
                &format!("{n}: {}", u.atributos[i]),
                x,
                y + 18.0 + i as f32 * 16.0,
                13.0,
                ui::C_TEXTO,
            );
        }
        let x2 = a.x + 180.0;
        self.ui
            .texto_ex("Estadísticas", x2, y, 13.0, ui::C_TITULO, true);
        let m = &u.mini;
        let est = [
            format!("Ciudadanos matados: {}", m.ciudadanos),
            format!("Renegados matados: {}", m.renegados),
            format!("Republicanos matados: {}", m.republicanos),
            format!("Armadas matados: {}", m.armada),
            format!("Caos matados: {}", m.caos),
            format!("Milicianos matados: {}", m.milicianos),
            format!("Usuarios matados: {}", m.usuarios),
            format!("Criaturas matadas: {}", m.npcs),
        ];
        for (i, t) in est.iter().enumerate() {
            self.ui
                .texto(t, x2, y + 18.0 + i as f32 * 16.0, 13.0, ui::C_TEXTO);
        }
        y += 150.0;
        self.ui.texto_ex(
            &format!("Skills (puntos libres: {})", u.skill_pts),
            x,
            y,
            13.0,
            ui::C_TITULO,
            true,
        );
        y += 18.0;
        for (i, n) in SKILLS.iter().enumerate() {
            let (cx, fila) = if i < 14 { (x, i) } else { (x + 240.0, i - 14) };
            self.ui.texto(
                &format!("{n}: {}", u.skills[i]),
                cx,
                y + fila as f32 * 16.0,
                12.0,
                ui::C_TEXTO,
            );
        }
        if self.ui.boton_ex(
            r(x, a.y + a.h - 40.0, 160.0, 28.0),
            "Asignar skills",
            u.skill_pts > 0,
        ) {
            self.v.skills = Some([0; NUM_SKILLS]);
        }
        if self.ui.boton(
            r(a.x + a.w - 112.0, a.y + a.h - 40.0, 100.0, 28.0),
            "Cerrar",
        ) {
            self.v.estadisticas = false;
        }
    }

    fn v_skills(&mut self) {
        let a = r(180.0, 70.0, 440.0, 460.0);
        if self.ventana(a, "Asignar skills") {
            self.v.skills = None;
            return;
        }
        let Some(mut d) = self.v.skills.take() else {
            return;
        };
        let usados: i32 = d.iter().map(|&x| x as i32).sum();
        let libres = self.user.skill_pts as i32 - usados;
        self.ui.texto_ex(
            &format!("Puntos libres: {libres}"),
            a.x + 14.0,
            a.y + 30.0,
            13.0,
            ui::C_TITULO,
            true,
        );
        for (i, n) in SKILLS.iter().enumerate() {
            let (cx, fila) = if i < 14 {
                (a.x + 14.0, i)
            } else {
                (a.x + 228.0, i - 14)
            };
            let y = a.y + 52.0 + fila as f32 * 26.0;
            let total = self.user.skills[i] as i32 + d[i] as i32;
            self.ui.texto(
                &format!("{n}: {total}"),
                cx,
                y + 4.0,
                12.0,
                if d[i] > 0 { ui::C_TITULO } else { ui::C_TEXTO },
            );
            if self
                .ui
                .boton_ex(r(cx + 160.0, y, 20.0, 20.0), "-", d[i] > 0)
            {
                d[i] -= 1;
            }
            if self
                .ui
                .boton_ex(r(cx + 182.0, y, 20.0, 20.0), "+", libres > 0 && total < 100)
            {
                d[i] += 1;
            }
        }
        if self.ui.boton_ex(
            r(a.x + 14.0, a.y + a.h - 40.0, 140.0, 28.0),
            "Aceptar",
            usados > 0,
        ) {
            self.enviar(C::ModifySkills { points: d });
            for (s, n) in self.user.skills.iter_mut().zip(d.iter()) {
                *s = s.saturating_add(*n);
            }
            self.user.skill_pts -= usados as i16;
            return;
        }
        if self.ui.boton(
            r(a.x + a.w - 112.0, a.y + a.h - 40.0, 100.0, 28.0),
            "Cancelar",
        ) {
            return;
        }
        self.v.skills = Some(d);
    }

    // ------------------------------------------------------------------ Party

    pub fn v_party(&mut self) {
        let a = r(250.0, 150.0, 300.0, 300.0);
        if self.ventana(a, "Party") {
            self.v.party = false;
            return;
        }
        let x = a.x + 12.0;
        let w = (a.w - 30.0) / 2.0;
        if self.ui.boton(r(x, a.y + 32.0, w, 26.0), "Crear party") {
            self.comando("/CREARPARTY");
        }
        if self
            .ui
            .boton(r(x + w + 6.0, a.y + 32.0, w, 26.0), "Pedir entrar")
        {
            self.comando("/PARTY");
        }
        if self.ui.boton(r(x, a.y + 62.0, w, 26.0), "Integrantes") {
            self.enviar(C::PartyOnline);
        }
        if self
            .ui
            .boton(r(x + w + 6.0, a.y + 62.0, w, 26.0), "Salir de la party")
        {
            self.enviar(C::PartyLeave);
        }
        self.ui
            .texto("Nombre de un personaje:", x, a.y + 100.0, 13.0, ui::C_TEXTO);
        let mut t = std::mem::take(&mut self.v.party_texto);
        self.ui.campo(
            "party.nick",
            r(x, a.y + 118.0, a.w - 24.0, 24.0),
            &mut t,
            OpcCampo {
                clave: false,
                max: 30,
                solo_numeros: false,
            },
        );
        let hay = !t.trim().is_empty();
        let w3 = (a.w - 36.0) / 3.0;
        if self
            .ui
            .boton_ex(r(x, a.y + 148.0, w3, 26.0), "Aceptar", hay)
        {
            self.enviar(C::PartyAcceptMember {
                user_name: t.trim().to_string(),
            });
        }
        if self
            .ui
            .boton_ex(r(x + w3 + 6.0, a.y + 148.0, w3, 26.0), "Echar", hay)
        {
            self.enviar(C::PartyKick {
                user_name: t.trim().to_string(),
            });
        }
        if self.ui.boton_ex(
            r(x + 2.0 * (w3 + 6.0), a.y + 148.0, w3, 26.0),
            "Hacer líder",
            hay,
        ) {
            self.enviar(C::PartySetLeader {
                user_name: t.trim().to_string(),
            });
        }
        self.v.party_texto = t;
        let ayuda = self.ui.envolver("Para hablar con la party escribí /PMSG y el mensaje. La experiencia se reparte entre los integrantes cercanos.", a.w - 24.0, 12.0);
        for (i, l) in ayuda.iter().enumerate() {
            self.ui
                .texto(l, x, a.y + 190.0 + i as f32 * 15.0, 12.0, ui::C_GRIS);
        }
        if self.ui.boton(
            r(a.x + a.w - 112.0, a.y + a.h - 38.0, 100.0, 28.0),
            "Cerrar",
        ) {
            self.v.party = false;
        }
    }

    // ------------------------------------------------------------------ Diálogos

    fn v_cantidad(&mut self) {
        if matches!(
            self.v.cantidad,
            Some((Cantidad::Depositar(_) | Cantidad::Retirar(_), _))
        ) {
            self.v_cantidad_boveda();
            return;
        }
        let Some((que, mut t)) = self.v.cantidad.take() else {
            return;
        };
        let a = r(290.0, 210.0, 220.0, 156.0);
        self.zonas.push(a);
        self.ui.panel(a);
        let titulo = match &que {
            Cantidad::TirarOro => "¿Cuánto oro tirás?",
            _ => "¿Cuántos tirás?",
        };
        self.ui
            .texto_ex(titulo, a.x + 12.0, a.y + 10.0, 13.0, ui::C_TITULO, true);
        self.ui.foco = Some(ui::id("cantidad"));
        let enter = self.ui.campo(
            "cantidad",
            r(a.x + 12.0, a.y + 34.0, a.w - 24.0, 24.0),
            &mut t,
            NUMERO,
        );
        let max = self.max_cantidad(&que);
        // C-198: botones rápidos.
        let techo = if matches!(que, Cantidad::TirarOro) {
            100_000
        } else {
            crate::cantidad_rapida::MAX_PILA
        };
        self.botones_cantidad(
            r(a.x + 12.0, a.y + 64.0, a.w - 24.0, 20.0),
            &mut t,
            Some(max as i64),
            techo,
            true,
        );
        let mut enviar = enter;
        if self
            .ui
            .boton(r(a.x + 12.0, a.y + 92.0, 94.0, 24.0), "Tirar")
        {
            enviar = true;
        }
        if self
            .ui
            .boton(r(a.x + 114.0, a.y + 92.0, 94.0, 24.0), "Todo")
        {
            t = max.to_string();
            enviar = true;
        }
        let cancelar = self
            .ui
            .boton(r(a.x + 12.0, a.y + 122.0, 196.0, 24.0), "Cancelar")
            || self.ui.escape;
        if cancelar {
            self.ui.foco = None;
            self.ui.escape = false;
            return;
        }
        if enviar {
            let n = cantidad(&t).clamp(0, max.max(0));
            self.hacer_cantidad(&que, n);
            self.ui.foco = None;
            return;
        }
        self.v.cantidad = Some((que, t));
    }

    /// "¿Querés salir?" con el panel oscuro de los diálogos (C-195).
    pub fn v_salir(&mut self) {
        let a = r(270.0, 200.0, 260.0, 186.0);
        let (cerrar, y0) = self.ventana_oscura(a, "¿Querés salir?");
        let x = a.x + 26.0;
        let w = a.w - 52.0;
        let cuenta = self.ui.boton(r(x, y0 + 4.0, w, 28.0), "Volver a la cuenta");
        let juego = self.ui.boton(r(x, y0 + 40.0, w, 28.0), "Cerrar el juego");
        let seguir = self.ui.boton(r(x, y0 + 76.0, w, 28.0), "Seguir jugando");
        self.fin_oscuro();
        if cuenta {
            self.v.confirmar_salir = false;
            self.comando("/SALIR");
        }
        if juego {
            self.v.confirmar_salir = false;
            self.enviar(C::Quit);
            self.salir_app = true;
        }
        if seguir || self.ui.escape || cerrar {
            self.ui.escape = false;
            self.v.confirmar_salir = false;
        }
    }

    // ------------------------------------------------------------------ Opciones

    pub fn abrir_opciones(&mut self) {
        self.v.opciones = Some(VOpciones {
            cfg: self.cfg.clone(),
            ..Default::default()
        });
    }

    pub fn v_opciones(&mut self) {
        let a = r(130.0, 60.0, 540.0, 480.0);
        if self.ventana(a, "Opciones") {
            self.v.opciones = None;
            return;
        }
        let Some(mut o) = self.v.opciones.take() else {
            return;
        };
        // La solapa Cuenta (5) es la misma que en la clásica (`SOLAPA_CUENTA`), así el botón
        // "Cambiar contraseña" de Información lleva a la misma solapa en las dos interfaces.
        let pestanas = ["Video", "Sonido", "Teclas", "Juego", "Servidor", "Cuenta", "Consola"];
        let paso = (a.w - 24.0) / pestanas.len() as f32;
        for (i, t) in pestanas.iter().enumerate() {
            let b = r(a.x + 12.0 + i as f32 * paso, a.y + 30.0, paso - 4.0, 22.0);
            let sel = o.pestana == i;
            self.ui.rect(
                b,
                if sel {
                    Color::from_rgba(90, 66, 30, 255)
                } else {
                    Color::from_rgba(40, 32, 22, 255)
                },
            );
            self.ui.borde(b, ui::C_BORDE_OSCURO);
            self.ui.texto_centrado(
                t,
                b.x + b.w / 2.0,
                b.y + 4.0,
                13.0,
                if sel { ui::C_TITULO } else { ui::C_TEXTO },
            );
            if self.ui.click && b.contiene(self.ui.mouse) && !self.ui.click_usado {
                self.ui.click_usado = true;
                o.pestana = i;
                o.esperando_tecla = None;
            }
        }
        let x = a.x + 20.0;
        let mut y = a.y + 66.0;
        match o.pestana {
            0 => {
                let c = &mut o.cfg.video;
                self.ui.casilla(
                    x,
                    y,
                    "Pantalla completa (también Alt+Enter o F11)",
                    &mut c.pantalla_completa,
                );
                y += 22.0;
                self.ui.casilla(x + 20.0, y, "Sin bordes (ventana del tamaño del monitor: no se congela al compartir pantalla)", &mut c.sin_bordes);
                y += 26.0;
                self.ui.casilla(
                    x,
                    y,
                    "Sincronización vertical (VSync; se aplica al reiniciar)",
                    &mut c.vsync,
                );
                y += 26.0;
                self.ui
                    .casilla(x, y, "Suavizar la imagen al agrandarla", &mut c.suavizado);
                y += 26.0;
                self.ui.casilla(x, y, "Mostrar FPS", &mut c.mostrar_fps);
                y += 26.0;
                self.ui.casilla(
                    x,
                    y,
                    "Cursores del juego (mira para hechizos, herramienta al trabajar)",
                    &mut c.cursor_propio,
                );
                y += 34.0;
                let fps = if c.fps_maximo == 0 {
                    "sin límite".to_string()
                } else {
                    c.fps_maximo.to_string()
                };
                self.ui.texto(
                    &format!("Límite de FPS: {fps}"),
                    x,
                    y + 4.0,
                    13.0,
                    ui::C_TEXTO,
                );
                let opciones = [0u32, 30, 60, 120, 144, 240];
                for (i, v) in opciones.iter().enumerate() {
                    let t = if *v == 0 {
                        "Libre".to_string()
                    } else {
                        v.to_string()
                    };
                    if self
                        .ui
                        .boton(r(x + 180.0 + i as f32 * 52.0, y, 48.0, 22.0), &t)
                    {
                        c.fps_maximo = *v;
                    }
                }
                y += 34.0;
                self.ui.texto(
                    "Tamaño de la ventana al iniciar:",
                    x,
                    y + 4.0,
                    13.0,
                    ui::C_TEXTO,
                );
                for (i, (w, h)) in [(800u32, 600u32), (1024, 768), (1280, 960), (1600, 1200)]
                    .iter()
                    .enumerate()
                {
                    if self.ui.boton(
                        r(x + 230.0 + i as f32 * 72.0, y, 68.0, 22.0),
                        &format!("{w}x{h}"),
                    ) {
                        c.ancho = *w;
                        c.alto = *h;
                        if !c.pantalla_completa {
                            request_new_screen_size(*w as f32, *h as f32);
                        }
                    }
                }
                y += 30.0;
                self.ui.texto(
                    &format!("Actual: {}x{}", c.ancho, c.alto),
                    x,
                    y,
                    12.0,
                    ui::C_GRIS,
                );
            }
            1 => {
                let c = &mut o.cfg.sonido;
                self.ui.casilla(x, y, "Efectos de sonido", &mut c.efectos);
                y += 26.0;
                deslizador(
                    &mut self.ui,
                    x,
                    y,
                    "Volumen de efectos",
                    &mut c.volumen_efectos,
                );
                y += 40.0;
                self.ui.casilla(
                    x,
                    y,
                    "Efecto de navegación (el agua al andar en barco)",
                    &mut c.navegacion,
                );
                y += 30.0;
                self.ui.casilla(
                    x,
                    y,
                    "Música de fondo",
                    &mut c.musica,
                );
                y += 26.0;
                deslizador(
                    &mut self.ui,
                    x,
                    y,
                    "Volumen de música",
                    &mut c.volumen_musica,
                );
            }
            2 => {
                let campos = teclas_editables(&mut o.cfg.teclas);
                let mut nombres: Vec<(&'static str, String)> =
                    campos.iter().map(|(n, v)| (*n, (**v).clone())).collect();
                drop(campos);
                let por_col = nombres.len().div_ceil(2);
                for (i, (n, v)) in nombres.iter().enumerate() {
                    let (cx, fila) = if i < por_col {
                        (x, i)
                    } else {
                        (x + 256.0, i - por_col)
                    };
                    let yy = y + fila as f32 * 18.0;
                    self.ui.texto(n, cx, yy + 2.0, 11.0, ui::C_TEXTO);
                    let esperando = o.esperando_tecla == Some(i);
                    let t = if esperando {
                        "Apretá una tecla…".to_string()
                    } else if v.is_empty() {
                        "(ninguna)".into()
                    } else {
                        v.clone()
                    };
                    if self.ui.boton(r(cx + 128.0, yy, 112.0, 17.0), &t) {
                        o.esperando_tecla = Some(i);
                    }
                }
                let yy = y + por_col as f32 * 18.0 + 4.0;
                self.ui
                    .casilla(x, yy, "WASD también camina", &mut o.cfg.teclas.wasd);
                if self.ui.boton(
                    r(x + 256.0, yy - 4.0, 200.0, 22.0),
                    "Volver a las de fábrica",
                ) {
                    o.cfg.teclas = Default::default();
                    o.esperando_tecla = None;
                }
                if let Some(i) = o.esperando_tecla {
                    if is_key_pressed(KeyCode::Escape) {
                        o.esperando_tecla = None;
                        self.ui.escape = false;
                    } else if let Some(k) = teclas::todas().find(|k| is_key_pressed(*k)) {
                        if let Some(nombre) = teclas::tecla_a_nombre(k) {
                            nombres[i].1 = nombre.to_string();
                            let mut campos = teclas_editables(&mut o.cfg.teclas);
                            *campos[i].1 = nombre.to_string();
                            drop(campos);
                        }
                        o.esperando_tecla = None;
                    }
                }
            }
            3 => {
                let c = &mut o.cfg.juego;
                let mut clasica = c.interfaz != "nueva";
                self.ui.casilla(
                    x,
                    y,
                    "Interfaz clásica (la del cliente viejo)",
                    &mut clasica,
                );
                c.interfaz = if clasica { "clasica" } else { "nueva" }.to_string();
                y += 26.0;
                self.ui.casilla(
                    x,
                    y,
                    "Mostrar los nombres de los personajes",
                    &mut c.nombres,
                );
                y += 26.0;
                self.ui.casilla(
                    x,
                    y,
                    "Mostrar el nombre del mapa al entrar",
                    &mut c.nombre_mapa,
                );
                y += 26.0;
                self.ui.casilla(
                    x,
                    y,
                    "Diálogos y hechizos entran subiendo (animados)",
                    &mut c.textos_animados,
                );
                y += 26.0;
                self.ui.casilla(
                    x,
                    y,
                    "Mostrar cuánto les queda de parálisis a las criaturas",
                    &mut c.tiempo_paralisis,
                );
                y += 26.0;
                self.ui.casilla(
                    x,
                    y,
                    "Preguntar la cantidad al tirar objetos",
                    &mut c.confirmar_tirar,
                );
                y += 26.0;
                let mut rec = o.cfg.cuenta.recordar;
                self.ui
                    .casilla(x, y, "Recordar el nombre de la cuenta", &mut rec);
                o.cfg.cuenta.recordar = rec;
                y += 34.0;
                self.ui.texto(
                    &format!("Carpeta de recursos: {}", self.r.dir.display()),
                    x,
                    y,
                    12.0,
                    ui::C_GRIS,
                );
                y += 18.0;
                self.ui.texto(
                    &format!("Configuración: {}", self.ruta_cfg.display()),
                    x,
                    y,
                    12.0,
                    ui::C_GRIS,
                );
                // Los botones de información de la clásica (mapa, ayuda, mensajes, consejo...).
                self.op_informacion(&mut o, r(x - 8.0, a.y + 330.0, a.w - 24.0, 92.0));
            }
            crate::clasica_ventanas::SOLAPA_CUENTA => {
                self.op_cuenta(&mut o, r(x - 8.0, y, a.w - 24.0, 300.0));
            }
            crate::clasica_ventanas::SOLAPA_CONSOLA => {
                self.op_consola(&mut o, r(x - 8.0, y, a.w - 24.0, 332.0));
            }
            _ => {
                let c = &mut o.cfg.servidor;
                self.ui
                    .texto("Dirección del servidor:", x, y + 4.0, 13.0, ui::C_TEXTO);
                self.ui.campo(
                    "op.ip",
                    r(x + 170.0, y, 220.0, 22.0),
                    &mut c.ip,
                    OpcCampo {
                        clave: false,
                        max: 60,
                        solo_numeros: false,
                    },
                );
                y += 30.0;
                let mut p = c.puerto.to_string();
                self.ui.texto("Puerto:", x, y + 4.0, 13.0, ui::C_TEXTO);
                self.ui.campo(
                    "op.puerto",
                    r(x + 170.0, y, 80.0, 22.0),
                    &mut p,
                    OpcCampo {
                        clave: false,
                        max: 5,
                        solo_numeros: true,
                    },
                );
                if let Ok(v) = p.parse() {
                    c.puerto = v;
                }
                y += 30.0;
                if self.ui.boton(r(x, y, 160.0, 22.0), "Por defecto") {
                    *c = Default::default();
                }
                y += 30.0;
                self.ui.texto(
                    "El cambio se usa en la próxima conexión.",
                    x,
                    y,
                    12.0,
                    ui::C_GRIS,
                );
            }
        }
        let yb = a.y + a.h - 40.0;
        // `o.aceptar`: un botón de Información (mapa, ayuda...) guarda y cierra Opciones.
        if self.ui.boton(r(a.x + 12.0, yb, 140.0, 28.0), "Aceptar") || o.aceptar {
            let foco = self.ui.foco.filter(|_| o.aceptar);
            self.aplicar_opciones(o.cfg);
            self.ui.foco = foco;
            return;
        }
        if self
            .ui
            .boton(r(a.x + a.w - 152.0, yb, 140.0, 28.0), "Cancelar")
        {
            self.ui.foco = None;
            return;
        }
        self.v.opciones = Some(o);
    }

    pub fn aplicar_opciones(&mut self, nuevo: crate::config::Config) {
        let antes = self.cfg.clone();
        self.cfg = nuevo;
        if self.cfg.modo_pantalla() != antes.modo_pantalla() {
            let modo = self.cfg.modo_pantalla();
            self.poner_modo_pantalla(modo);
        }
        if self.cfg.video.suavizado != antes.video.suavizado {
            if let Some(rt) = &self.rt_mundo {
                rt.texture.set_filter(if self.cfg.video.suavizado {
                    FilterMode::Linear
                } else {
                    FilterMode::Nearest
                });
            }
        }
        self.mostrar_fps = self.cfg.video.mostrar_fps;
        self.mundo.nombres = self.cfg.juego.nombres;
        self.recordar = self.cfg.cuenta.recordar;
        self.son.aplicar_config(&self.cfg.sonido);
        self.guardar_config();
    }
}

fn deslizador(ui: &mut ui::Ui, x: f32, y: f32, texto: &str, v: &mut u8) {
    ui.texto(&format!("{texto}: {v}%"), x, y, 13.0, ui::C_TEXTO);
    let a = r(x + 200.0, y + 2.0, 200.0, 12.0);
    ui.barra(a, *v as f32, 100.0, ui::C_BORDE, "");
    if ui.boton_abajo && a.contiene(ui.mouse) {
        *v = (((ui.mouse.x - a.x) / a.w) * 100.0)
            .round()
            .clamp(0.0, 100.0) as u8;
        ui.click_usado = true;
    }
}

pub fn teclas_editables(t: &mut crate::config::Teclas) -> Vec<(&'static str, &mut String)> {
    t.normalizar_macros();
    let mut v = vec![
        ("Arriba", &mut t.arriba),
        ("Abajo", &mut t.abajo),
        ("Izquierda", &mut t.izquierda),
        ("Derecha", &mut t.derecha),
        ("Atacar", &mut t.atacar),
        ("Agarrar", &mut t.agarrar),
        ("Tirar", &mut t.tirar),
        ("Usar", &mut t.usar),
        ("Equipar", &mut t.equipar),
        ("Domar", &mut t.domar),
        ("Robar", &mut t.robar),
        ("Ocultarse", &mut t.ocultarse),
        ("Modo combate", &mut t.modo_combate),
        ("Seguro", &mut t.seguro),
        ("Seguro resurrección", &mut t.seguro_resurreccion),
        ("Nombres", &mut t.nombres),
        ("Actualizar posición", &mut t.actualizar_posicion),
        ("Meditar", &mut t.meditar),
        ("Hablar", &mut t.hablar),
        ("Hablar al clan", &mut t.hablar_clan),
        ("Mostrar FPS", &mut t.mostrar_fps),
        ("Opciones", &mut t.opciones),
        ("Captura", &mut t.captura),
        ("Pantalla completa", &mut t.pantalla_completa),
        ("Música", &mut t.musica),
        ("Salir", &mut t.salir),
        ("Macro de trabajo", &mut t.macro_trabajo),
    ];
    v.extend(NOMBRES_MACRO.iter().copied().zip(t.macros.iter_mut()));
    v
}

/// Nombres de las teclas de los macros en la ventana de teclas.
const NOMBRES_MACRO: [&str; crate::config::MAX_MACROS] = [
    "Macro 1", "Macro 2", "Macro 3", "Macro 4", "Macro 5", "Macro 6", "Macro 7", "Macro 8",
    "Macro 9", "Macro 10", "Macro 11",
];

//! Paquetes del servidor → estado del cliente (los `Handle*` de `Protocol.bas`).

use ao_protocol::{ClientPacket, ServerPacket};
use macroquad::prelude::*;

use crate::app::*;
use crate::mundo::{self, CABEZA_FANTASMA};
use crate::particulas::Grupo;
use crate::recursos::Anim;
use crate::red::Evento;

const CRIATURA_FALLA: &str = "¡¡¡La criatura fallo el golpe!!!";
const CRIATURA_MATO: &str = "¡¡¡La criatura te ha matado!!!";
const RECHAZO_ESCUDO: &str = "¡¡¡Has rechazado el ataque con el escudo!!!";
const USUARIO_RECHAZO_ESCUDO: &str = "¡¡¡El usuario rechazo el ataque con su escudo!!!";
const FALLASTE: &str = "¡¡¡Has fallado el golpe!!!";
const PIERDE_NOBLEZA: &str = "¡¡Has perdido puntaje de nobleza y ganado puntaje de criminalidad!! Si sigues ayudando a criminales te convertirás en uno de ellos y serás perseguido por las tropas de las ciudades.";
const USAR_MEDITANDO: &str = "¡Estás meditando! Debes dejar de meditar para usar objetos.";

/// Parte del cuerpo (`bCabeza`...) → (golpe de criatura, golpe recibido, golpe dado).
fn parte(t: u8) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match t {
        1 => (
            "¡¡La criatura te ha pegado en la cabeza por ",
            " te ha pegado en la cabeza por ",
            " en la cabeza por ",
        ),
        2 => (
            "¡¡La criatura te ha pegado la pierna izquierda por ",
            " te ha pegado la pierna izquierda por ",
            " en la pierna izquierda por ",
        ),
        3 => (
            "¡¡La criatura te ha pegado la pierna derecha por ",
            " te ha pegado la pierna derecha por ",
            " en la pierna derecha por ",
        ),
        4 => (
            "¡¡La criatura te ha pegado el brazo derecho por ",
            " te ha pegado el brazo derecho por ",
            " en el brazo derecho por ",
        ),
        5 => (
            "¡¡La criatura te ha pegado el brazo izquierdo por ",
            " te ha pegado el brazo izquierdo por ",
            " en el brazo izquierdo por ",
        ),
        6 => (
            "¡¡La criatura te ha pegado en el torso por ",
            " te ha pegado en el torso por ",
            " en el torso por ",
        ),
        _ => return None,
    })
}

fn lista_separada(s: &str) -> Vec<String> {
    s.split('\0')
        .filter(|x| !x.is_empty())
        .map(|x| x.to_string())
        .collect()
}

impl App {
    /// Nombre visible de un personaje (sin el clan).
    pub fn nombre_pj(&self, ci: i16) -> String {
        let n = self
            .mundo
            .personajes
            .get(&ci)
            .map(|p| p.nombre.clone())
            .unwrap_or_default();
        match n.find('<') {
            Some(p) => n[..p].trim_end().to_string(),
            None => n,
        }
    }

    /// Atiende todos los eventos de red pendientes (como mucho unos cientos por cuadro).
    pub fn procesar_red(&mut self) {
        if self.reconectar_a.is_some_and(|t| get_time() >= t) {
            self.conectar(AlConectar::EntrarCuenta);
        }
        for _ in 0..2000 {
            let Some(red) = self.red.as_mut() else { return };
            let Some(ev) = red.recibir() else { return };
            match ev {
                Evento::Conectado(_) => self.al_abrir_conexion(),
                Evento::Paquete(p) => self.paquete(*p),
                Evento::Extra(p) => self.paquete_extra(*p),
                Evento::Cerrado(error) => {
                    self.al_cerrar_conexion(error);
                    return;
                }
            }
        }
    }

    pub(crate) fn paquete_extra(&mut self, p: ao_protocol::PaqueteExtra) {
        match p {
            ao_protocol::PaqueteExtra::ClaveServidor { publica, reto } => self.sello_recibido(publica, reto),
            ao_protocol::PaqueteExtra::PosicionesParty { miembros } => self.mundo.party = miembros,
            ao_protocol::PaqueteExtra::Grupo { miembros, avisos } => self.grupo.recibir(miembros, avisos),
            ao_protocol::PaqueteExtra::Compras { abrir, max_objetos, banco, productos, listas } => {
                self.recibir_compras(abrir, max_objetos, banco, productos, listas)
            }
            ao_protocol::PaqueteExtra::CorreoBandeja { cartas } => {
                if let Some(v) = self.v.correo.as_mut() {
                    v.sel = v.sel.filter(|&i| i < cartas.len());
                    v.cartas = cartas;
                    v.con_servidor = true;
                }
            }
            ao_protocol::PaqueteExtra::CorreoAviso { no_leidas } => {
                self.v.correo_sin_leer = no_leidas
            }
            ao_protocol::PaqueteExtra::RecetasOficio { oficio, recetas } => {
                self.abrir_oficio(oficio, recetas)
            }
            ao_protocol::PaqueteExtra::Quests { npc, abrir, quests } => {
                self.recibir_quests(npc, abrir, quests)
            }
            ao_protocol::PaqueteExtra::ListaAmigos {
                amigos,
                pedidos,
                pareja,
                pareja_conectada,
            } => {
                let n = self.v.datos_amigos.amigos.len();
                self.v.datos_amigos = crate::amigos::DatosAmigos {
                    amigos,
                    pedidos,
                    pareja,
                    pareja_conectada,
                    recibida: true,
                };
                if let Some(v) = self.v.amigos.as_mut() {
                    if self.v.datos_amigos.amigos.len() != n {
                        v.sel = None;
                    }
                }
            }
            ao_protocol::PaqueteExtra::OroBanco { oro } => self.v.oro_banco = Some(oro),
            // D-445: la casa de subastas.
            ao_protocol::PaqueteExtra::CasaSubastas { abrir, reglas, lotes, historial } => self.recibir_casa(abrir, reglas, lotes, historial),
            // D-439: inventario 6×6 y ranuras de equipo.
            ao_protocol::PaqueteExtra::DisposicionInventario {
                casillas,
                equipo,
                flag_oro,
            } => self.disposicion_inventario(casillas, equipo, flag_oro),
            ao_protocol::PaqueteExtra::PreguntaServidor { texto, comando } => {
                // Con otra sin contestar no la pisa: ya salió escrita en la consola.
                if self.v.pregunta_servidor.is_none() {
                    self.v.pregunta_servidor = Some((texto, comando, get_time()));
                }
            }
            // D-350: panel del familiar.
            ao_protocol::PaqueteExtra::Familiar { abrir, info } => {
                self.v.datos_familiar = Some(info);
                if abrir && self.v.familiar.is_none() {
                    self.v.familiar = Some(crate::familiar::VFamiliar::default());
                }
            }
            // D-351: criaturas para elegir y habilidades por nivel.
            ao_protocol::PaqueteExtra::FamiliarTipos {
                puede_elegir,
                actual,
                opciones,
            } => {
                self.v
                    .tipos_familiar
                    .fijar_tipos(puede_elegir, actual, opciones);
            }
            // D-424: todos los familiares con su progreso.
            ao_protocol::PaqueteExtra::FamiliaresPropios {
                seleccionado,
                familiares,
            } => {
                self.v
                    .tipos_familiar
                    .fijar_propios(seleccionado, familiares);
            }
            // D-417: `/VELOCIDAD` del staff.
            ao_protocol::PaqueteExtra::VelocidadStaff { centesimas } => {
                self.mundo.fijar_velocidad_staff(centesimas)
            }
            // D-448: sonido con número de 16 bits (`cliente-editado/WAV/<n>.wav`).
            ao_protocol::PaqueteExtra::SonidoExt { wave, x, y } => self.sonar_en(wave as i32, x, y),
            ao_protocol::PaqueteExtra::Intervalos { golpe, hechizo, flechas, combo, pociones } => {
                self.iv.tiempos = crate::app::Tiempos { golpe, hechizo, flechas, combo, pociones };
            }
            ao_protocol::PaqueteExtra::InsigniaFaccion { char_index, ejercito, nivel } => {
                if let Some(p) = self.mundo.personajes.get_mut(&char_index) {
                    p.insignia = (ejercito, nivel);
                }
            }
            ao_protocol::PaqueteExtra::Colores(l) => self.colores = l.into_iter().collect(),
            // D-550: la tienda.
            ao_protocol::PaqueteExtra::ColoresTienda { parcial, colores } => self.colores_tienda = (parcial, colores.into_iter().map(|c| (c.producto, c)).collect()),
            ao_protocol::PaqueteExtra::Tienda(t) => self.recibir_tienda(*t),
            ao_protocol::PaqueteExtra::Cofre(c) => self.recibir_cofre(*c),
            ao_protocol::PaqueteExtra::Beneficios { personajes, boveda, atajos } => {
                self.recibir_beneficios(crate::tienda::Beneficios { personajes, boveda, atajos });
            }
            ao_protocol::PaqueteExtra::Premium { horas, cara_premium, cara_tienda } => {
                self.caras = crate::tienda::Caras { horas, premium: cara_premium, tienda: cara_tienda };
            }
            ao_protocol::PaqueteExtra::Aspecto { char_index, aspecto } => {
                if let Some(p) = self.mundo.personajes.get_mut(&char_index) {
                    p.aspecto = aspecto;
                }
            }
            ao_protocol::PaqueteExtra::Conjuro { hechizo, desde, hacia, fx, vueltas, particula } => {
                self.mundo.conjurar(&self.r, &crate::conjuros::Aviso { hechizo, desde, hacia, vueltas }, fx, particula);
            }
            p @ ao_protocol::PaqueteExtra::Habilidad { .. } => self.recibir_habilidad(p),
            ao_protocol::PaqueteExtra::EsperaHechizos { espera_ms, hechizos } => self.recibir_espera_de_area(espera_ms, hechizos),
            ao_protocol::PaqueteExtra::Brillo { char_index, brillo } => {
                if let Some(p) = self.mundo.personajes.get_mut(&char_index) {
                    p.brillo = Some(brillo);
                }
            }
            ao_protocol::PaqueteExtra::BrilloColgante { char_index, brillo } => {
                if let Some(p) = self.mundo.personajes.get_mut(&char_index) {
                    p.brillo_colgante = brillo;
                }
            }
            ao_protocol::PaqueteExtra::Jinete { char_index, ropa, aspecto } => {
                if let Some(p) = self.mundo.personajes.get_mut(&char_index) {
                    p.jinete = (ropa, aspecto);
                }
            }
            ao_protocol::PaqueteExtra::CodigoCuenta { paso, para, correo, confirmado, activo, disponible, aviso } => {
                self.recibir_codigo(paso, para, crate::codigo::Estado { correo, confirmado, activo, disponible }, aviso);
            }
            ao_protocol::PaqueteExtra::Tutorial(g) => self.recibir_tutorial(*g),
            // D-553: las caras propias.
            ao_protocol::PaqueteExtra::CaraDe { char_index, id } => {
                if char_index < 0 {
                    if let Some(p) = self.pjs.get_mut((-(char_index + 1)) as usize) {
                        p.cara = id;
                    }
                } else if let Some(p) = self.mundo.personajes.get_mut(&char_index) {
                    p.cara = id;
                    self.r.caras.hace_falta(id, ao_protocol::cara::CABEZA);
                }
            }
            ao_protocol::PaqueteExtra::CaraDibujo { id, parte, datos } => self.r.caras.recibir(Self::id_de_dibujo(id), parte, &datos),
            ao_protocol::PaqueteExtra::CaraFoto { servicio, estado, quedan, dibujos, aviso } => {
                self.recibir_foto(crate::foto::MiFoto { servicio, estado, quedan, dibujos }, aviso);
            }
            ao_protocol::PaqueteExtra::CaraMia { id, puesta, sin_casco } => {
                self.user.cara = crate::caras::MiCara { id, puesta, sin_casco };
                self.r.caras.hace_falta(id, ao_protocol::cara::CABEZA);
            }
            ao_protocol::PaqueteExtra::BattleMarca { char_index, monedas } => {
                if let Some(p) = self.mundo.personajes.get_mut(&char_index) {
                    p.precio = monedas;
                }
            }
            ao_protocol::PaqueteExtra::EstadoNpc { char_index, paralizado_ms, inmovilizado_ms } => {
                if let Some(p) = self.mundo.personajes.get_mut(&char_index) {
                    let ms = paralizado_ms.max(inmovilizado_ms);
                    p.paralisis_hasta = (ms > 0)
                        .then(|| (get_time() + ms as f64 / 1000.0, paralizado_ms == 0));
                }
            }
            ao_protocol::PaqueteExtra::MaterialesBoveda { objetos } => {
                self.boveda_materiales = objetos.into_iter().map(|(o, n)| (o, n as i64)).collect();
            }
            ao_protocol::PaqueteExtra::Zona { id, tipo, aviso_ms, dura_ms, baldosas } => {
                self.mundo.peligros.retain(|p| p.id != id);
                if !baldosas.is_empty() {
                    let p = crate::peligro::Peligro::nuevo(id, tipo, aviso_ms, dura_ms, &baldosas, get_time());
                    self.mundo.peligros.push(p);
                }
            }
            ao_protocol::PaqueteExtra::BattleInsignia { char_index, aura, bando, clan } => {
                if let Some(p) = self.mundo.personajes.get_mut(&char_index) {
                    (p.aura_battle, p.bando, p.clan) = (aura, bando, clan);
                }
            }
            ao_protocol::PaqueteExtra::BattleAdorno { char_index, rgb, bandera } => {
                if let Some(p) = self.mundo.personajes.get_mut(&char_index) {
                    (p.adorno, p.bandera) = (crate::titulos::color_de(rgb), bandera);
                }
            }
            p @ (ao_protocol::PaqueteExtra::ModoBattle
            | ao_protocol::PaqueteExtra::BattleBarra { .. }
            | ao_protocol::PaqueteExtra::BattleArena { .. }
            | ao_protocol::PaqueteExtra::BattleAviso { .. }) => self.battle.recibir(p, get_time()),
            p @ ao_protocol::PaqueteExtra::BattleRanking { .. } => self.recibir_ranking(p),
            p @ ao_protocol::PaqueteExtra::BattleCola { .. } => self.recibir_cola(p),
            p @ ao_protocol::PaqueteExtra::BattleMarcador { .. } => self.recibir_marcador(p),
            p @ ao_protocol::PaqueteExtra::BattleEvento { .. } => self.recibir_evento(p),
            p @ ao_protocol::PaqueteExtra::BattleTorneo { .. } => self.recibir_torneo(p),
            p @ ao_protocol::PaqueteExtra::BattleBandos { .. } => self.recibir_bandos(p),
            p @ ao_protocol::PaqueteExtra::BattleClan { .. } => self.recibir_clanes(p),
            p @ (ao_protocol::PaqueteExtra::ClanMundo(_)
            | ao_protocol::PaqueteExtra::ClanBoveda(_)
            | ao_protocol::PaqueteExtra::ClanRegistro(_)) => self.recibir_clan_mundo(p),
            ao_protocol::PaqueteExtra::Voz { puerto, token, alcances } => self.recibir_voz(puerto, token, alcances),
            p @ ao_protocol::PaqueteExtra::BattleObjetivo { .. } => self.recibir_objetivo(p),
            p @ ao_protocol::PaqueteExtra::BattleVitrina { .. } => self.recibir_vitrina(p),
            ao_protocol::PaqueteExtra::BattleGm { tema, titulo, filas } => {
                self.recibir_gm_battle(crate::gm_battle::Datos { tema, titulo, filas })
            }
        }
    }

    /// `PlayWave`/`SonidoExt`: suena `wave` más bajo cuanto más lejos esté (x, y); (0, 0) =
    /// sin distancia.
    fn sonar_en(&mut self, wave: i32, x: u8, y: u8) {
        let d = if x == 0 && y == 0 {
            0
        } else {
            (x as i32 - self.mundo.user_x)
                .abs()
                .max((y as i32 - self.mundo.user_y).abs())
        };
        self.son.wav(wave, d);
    }

    fn al_abrir_conexion(&mut self) {
        if matches!(self.al_conectar, AlConectar::Nada) {
            self.conectando = false;
        } else {
            self.sello_esperar(); // C-247
        }
    }

    /// Manda lo que se había pedido al conectar, ya con la clave del servidor resuelta.
    pub(crate) fn mandar_al_conectar(&mut self) {
        self.conectando = false;
        match std::mem::replace(&mut self.al_conectar, AlConectar::Nada) {
            AlConectar::Nada => {}
            AlConectar::EntrarCuenta => {
                let p = ClientPacket::ConnectAccount {
                    user_name: self.cuenta.clone(),
                    user_password: self.clave.clone(),
                };
                self.enviar_con_clave(p);
            }
            AlConectar::CrearCuenta {
                nombre,
                clave,
                mail,
                pregunta,
                respuesta,
            } => {
                let p = ClientPacket::CreateNewAccount {
                    user_name: nombre.clone(),
                    user_password: clave.clone(),
                    user_email: mail,
                    user_answer: respuesta,
                    user_question: pregunta,
                };
                self.enviar_con_clave(p);
                self.al_conectar = AlConectar::CrearCuenta {
                    nombre,
                    clave,
                    mail: String::new(),
                    pregunta: 0,
                    respuesta: String::new(),
                };
            }
            AlConectar::Recuperar(texto) => {
                self.comando_con_clave(texto);
                self.al_conectar = AlConectar::Recuperar(String::new());
            }
        }
    }

    fn al_cerrar_conexion(&mut self, error: Option<String>) {
        self.red = None;
        self.codigo.sin_conexion();
        self.tutorial = Default::default();
        self.mundo.huella = None;
        self.mundo.velocidad_staff = 1.0;
        self.conectando = false;
        let pedido = std::mem::replace(&mut self.al_conectar, AlConectar::Nada);
        let contesto = self.contesto.take();
        if let Some(e) = &error {
            crate::registro::info(&format!("conexión cerrada: {e}"));
        }
        match pedido {
            AlConectar::Recuperar(_) => {
                // D-208: el servidor contesta (pregunta, error o "restablecida") y cierra.
                if let Some(m) = contesto {
                    self.mensaje(m);
                }
                self.al_terminar_recuperar(error);
                return;
            }
            AlConectar::CrearCuenta { nombre, clave, .. } => {
                self.al_terminar_crear(nombre, clave, contesto, error);
                return;
            }
            _ => {}
        }
        if self.logged || self.pantalla == Pantalla::Juego {
            let volver = self.reentrar_cuenta;
            self.reiniciar_juego();
            if volver {
                // Salió con /SALIR o el servidor lo desconectó a propósito: volver a la cuenta.
                self.reentrar_cuenta = false;
                self.pantalla = Pantalla::Cuenta;
                self.conectar(AlConectar::EntrarCuenta);
            } else {
                self.volver_al_login();
                if self.mensajes.is_empty() {
                    self.mensaje(
                        error.unwrap_or_else(|| "Se perdió la conexión con el servidor.".into()),
                    );
                }
            }
            return;
        }
        match self.pantalla {
            Pantalla::Cuenta | Pantalla::CrearPj => {
                if let Some(e) = error {
                    if self.mensajes.is_empty() {
                        self.mensaje(e);
                    }
                    self.volver_al_login();
                } else if self.cuenta_mostrada {
                    // El servidor cierra tras un error de creación/entrada: volver a abrir la
                    // cuenta para que se pueda seguir.
                    self.conectar(AlConectar::EntrarCuenta);
                } else if !self.servidor_hablo && !self.cuenta_reintento {
                    // Cerró sin decir nada: dos conexiones en el mismo segundo. Una vez más, después de ese segundo.
                    self.cuenta_reintento = true;
                    self.conectando = true;
                    self.reconectar_a = Some(get_time() + 1.2);
                } else {
                    // C-305: no dejó entrar. Insistir gastaba los intentos de contraseña.
                    if self.mensajes.is_empty() && !self.servidor_hablo {
                        self.mensaje("El servidor cerró la conexión. Volvé a entrar.");
                    }
                    self.volver_al_login();
                }
            }
            _ => {
                // El motivo que mandó puede estar ya en la pantalla: el cierre llega aparte.
                let callado = || (!self.servidor_hablo).then(|| "El servidor cerró la conexión sin contestar. Probá de nuevo.".to_string());
                if let Some(m) = error.or_else(callado).filter(|_| self.mensajes.is_empty()) {
                    self.mensaje(m);
                }
                self.pantalla = Pantalla::Conectar;
            }
        }
    }

    /// Atiende un paquete del servidor.
    pub fn paquete(&mut self, p: ServerPacket) {
        use ServerPacket as S;
        // Las ventanas de información y de lista se reusan: si ya estaba abierta (detrás de la
        // que pidió los datos, p. ej. las noticias del clan detrás de la administración) los
        // datos nuevos la traen al frente (C-160).
        let al_frente = match &p {
            S::GuildNews { .. } | S::CharacterInfo { .. } | S::GuildDetails { .. } => {
                Some(Vid::Info)
            }
            S::GuildList { .. }
            | S::TrainerCreatureList { .. }
            | S::SpawnList { .. }
            | S::ShowSOSForm { .. }
            | S::UserNameList { .. }
            | S::AlianceProposalsList { .. }
            | S::PeaceProposalsList { .. } => Some(Vid::Lista),
            _ => None,
        };
        if let Some(v) = al_frente {
            self.v.al_frente(v);
        }
        match p {
            S::Logged => {
                self.logged = true;
                self.grupo = Default::default();
                // D-417: el servidor vuelve a x1 al entrar.
                self.mundo.velocidad_staff = 1.0;
                self.pantalla = Pantalla::Juego;
                self.reentrar_cuenta = false;
                // La consola se limpia al pedir entrar (`LoginExistingChar`/`LoginNewChar`), no
                // acá: lo que el servidor manda antes de `Logged` (MOTD, cartas sin leer,
                // misiones, récord de usuarios) se borraba. `HandleLogged` del VB6 no la limpia
                // (C-160).
                self.proximo_ping = get_time() + 1.0;
                self.dar_consejo();
                // D-446 (P-72): clase, raza y género (`MiniStats`) para saber qué objetos se
                // pueden usar en la tienda, la bóveda y el inventario.
                self.enviar(ClientPacket::RequestEstadisticas);
                crate::registro::info("entró al juego");
            }
            S::RemoveDialogs => {
                for p in self.mundo.personajes.values_mut() {
                    p.dialogo = None;
                }
            }
            S::RemoveCharDialog { char_index } => {
                if let Some(p) = self.mundo.personajes.get_mut(&char_index) {
                    p.dialogo = None;
                }
            }
            S::NavigateToggle => {
                self.user.navegando = !self.user.navegando;
                if !self.user.navegando {
                    self.son.dejar_de_navegar();
                }
            }
            S::EquitateToggle => {
                self.user.montando = !self.user.montando;
                let m = if self.user.montando {
                    "Montaste: caminás más rápido. Bajo techo y en los dungeons te bajás solo."
                } else {
                    "Te bajaste de la montura."
                };
                self.consola(
                    m,
                    Color::from_rgba(255, 220, 120, 255),
                    false,
                    false,
                    Canal::Chat,
                );
            }
            S::Disconnect => {
                // Fin de /SALIR: el servidor manda enseguida el panel de la cuenta por la misma
                // conexión (si en cambio la cierra, se vuelve a entrar a la cuenta).
                self.reiniciar_juego();
                self.reentrar_cuenta = false;
                self.pantalla = Pantalla::Cuenta;
            }
            S::CommerceEnd => self.v.comercio = None,
            S::BankEnd => self.v.banco = None,
            S::CommerceInit => {
                self.v.comercio = Some(VComercio {
                    cantidad: "1".into(),
                    ..Default::default()
                });
            }
            S::BankInit => {
                self.v.banco = Some(VBanco {
                    cantidad: "1".into(),
                    ..Default::default()
                });
                // La interfaz nueva muestra todas las pestañas juntas.
                if !self.cfg.clasica() {
                    self.avisar_pestania(u8::MAX);
                }
            }
            S::UserCommerceInit => {
                self.v.comercio_usu = Some(VComercioUsu {
                    cantidad: "1".into(),
                    ..Default::default()
                });
            }
            S::UserCommerceEnd => self.v.comercio_usu = None,
            S::ShowBlacksmithForm => self.v.herrero = Some(VHerrero::default()),
            S::ShowCarpenterForm => self.v.carpintero = Some(VCarpintero::default()),
            S::NPCSwing => self.combate(CRIATURA_FALLA),
            S::NPCKillUser => self.combate(CRIATURA_MATO),
            S::BlockedWithShieldUser => self.combate(RECHAZO_ESCUDO),
            S::BlockedWithShieldOther => self.combate(USUARIO_RECHAZO_ESCUDO),
            S::UserSwing => self.combate(FALLASTE),
            S::UpdateNeeded => {
                self.mensaje("Hay una versión nueva del juego. Actualizá el cliente.")
            }
            S::SafeModeOn => {
                self.user.seguro = true;
                self.combate("Seguro activado");
            }
            S::SafeModeOff => {
                self.user.seguro = false;
                self.combate("Seguro desactivado");
            }
            S::ResuscitationSafeOn => {
                self.user.seguro_resu = true;
                self.combate("SEGURO DE RESURRECCION ACTIVADO");
            }
            S::ResuscitationSafeOff => {
                self.user.seguro_resu = false;
                self.combate("SEGURO DE RESURRECCION DESACTIVADO");
            }
            S::NobilityLost => self.consola(PIERDE_NOBLEZA, rojo(), false, false, Canal::Chat),
            S::CantUseWhileMeditating => {
                self.consola(USAR_MEDITANDO, rojo(), false, false, Canal::Chat)
            }
            S::UpdateSta { min_sta } => self.user.min_sta = min_sta,
            S::UpdateMana { min_man } => self.user.min_man = min_man,
            S::UpdateHP { min_hp } => self.user.min_hp = min_hp,
            S::UpdateGold { gld } => self.user.oro = gld,
            S::UpdateExp { exp } => self.user.exp = exp,
            S::ChangeMap { map, map_name, .. } => {
                self.mundo.peligros.clear();
                self.boveda_materiales.clear();
                if let Err(e) = self.mundo.cargar_mapa(&mut self.r, map) {
                    crate::registro::error(&e);
                    self.mensaje(e);
                }
                if self.cfg.juego.nombre_mapa
                    && !map_name.trim().is_empty()
                    && map_name != self.mundo.nombre_mapa
                {
                    self.cartel_mapa = Some((map_name.trim().to_string(), get_time() + 4.0));
                }
                self.mundo.nombre_mapa = map_name;
                self.son.mapa_nuevo(map as i32);
                self.ultimo_minimapa = None;
            }
            S::PosUpdate { x, y } => {
                let ci = self.mundo.user_char;
                let (x, y) = (x as i32, y as i32);
                // El servidor rechazó un paso (bloqueado, más rápido de lo permitido, o un cruce
                // de costa que no pudo hacer) y dice dónde está: se planta ahí el personaje y la
                // cámara. Si ya está ahí, se deja terminar la animación (sin tirón).
                let ya_esta = self
                    .mundo
                    .personajes
                    .get(&ci)
                    .is_some_and(|p| (p.x, p.y) == (x, y))
                    && (self.mundo.user_x, self.mundo.user_y) == (x, y);
                if ya_esta {
                    return;
                }
                crate::registro::info(&format!(
                    "PosUpdate: el servidor corrige la posición de {},{} a {x},{y}",
                    self.mundo.user_x, self.mundo.user_y
                ));
                if let Some(p) = self.mundo.personajes.get(&ci) {
                    let (ox, oy) = (p.x, p.y);
                    if let Some(b) = self.mundo.bm(ox, oy) {
                        if b.personaje == ci {
                            b.personaje = 0;
                        }
                    }
                }
                if let Some(p) = self.mundo.personajes.get_mut(&ci) {
                    p.x = x;
                    p.y = y;
                    p.mov_x = 0.0;
                    p.mov_y = 0.0;
                    p.moviendo = false;
                }
                if let Some(b) = self.mundo.bm(x, y) {
                    b.personaje = ci;
                }
                self.mundo.user_x = x;
                self.mundo.user_y = y;
                self.mundo.off_x = 0.0;
                self.mundo.off_y = 0.0;
                self.mundo.add_x = 0;
                self.mundo.add_y = 0;
                self.mundo.user_moving = false;
            }
            S::NPCHitUser { target, damage } => {
                if let Some((t, _, _)) = parte(target) {
                    self.combate(format!("{t}{damage}!!"));
                }
                if !self.user.combate {
                    self.aviso_combate = get_time() + 8.0;
                }
            }
            S::UserHitNPC { damage } => {
                self.combate(format!("¡¡Le has pegado a la criatura por {damage}!!"))
            }
            S::UserAttackedSwing { char_index } => {
                let n = self.nombre_completo(char_index);
                self.combate(format!("¡¡{n} te ataco y fallo!!"));
            }
            S::UserHittedByUser {
                attacker_char,
                target,
                damage,
            } => {
                let n = self.nombre_completo(attacker_char);
                if let Some((_, t, _)) = parte(target) {
                    self.combate(format!("¡¡{n}{t}{damage}!!"));
                }
            }
            S::UserHittedUser {
                attacked_char,
                target,
                damage,
            } => {
                let n = self.nombre_completo(attacked_char);
                if let Some((_, _, t)) = parte(target) {
                    self.combate(format!("¡¡Le has pegado a {n}{t}{damage}!!"));
                }
            }
            S::ChatOverHead {
                chat,
                char_index,
                red,
                green,
                blue,
            } => {
                let c = Color::from_rgba(red, green, blue, 255);
                let existe = self.mundo.personajes.contains_key(&char_index);
                if existe {
                    self.mundo.decir(char_index, &chat, c);
                    let n = self.nombre_pj(char_index);
                    // Los números de daño (D-235) van solo sobre la cabeza, no a la consola.
                    let es_dano = crate::mundo::es_numero_dano(&chat);
                    // Lo del clan (`< texto >` en amarillo, modGuilds) ya llega a la consola por su canal.
                    let es_clan = (red, green, blue) == (255, 255, 0) && chat.starts_with("< ") && chat.ends_with(" >");
                    if !es_dano && !es_clan && !self.mundo.personajes[&char_index].nombre.is_empty() {
                        // `COLOR_PALABRAS_MAGICAS` del servidor: ya se ven arriba de la cabeza.
                        let tipo = if (red, green, blue) == (128, 128, 0) {
                            crate::mensajes::Tipo::PalabrasMagicas
                        } else {
                            crate::mensajes::Tipo::Otro
                        };
                        self.consola_tipo(format!("[{n}]{chat}"), c, false, false, Canal::Chat, tipo);
                    }
                }
            }
            S::ConsoleMsg {
                chat,
                console,
                font_index,
            } => {
                self.al_mensaje_servidor(&chat);
                self.continuo_al_mensaje(&chat);
                // D-606: al entrar puede venir ya en modo combate.
                match chat.as_str() {
                    "Has pasado al modo combate." => self.user.combate = true,
                    "Has salido del modo combate." => self.user.combate = false,
                    _ => {}
                }
                // Sin el modo combate el golpe no sale y el aviso se perdía entre los diálogos
                // de las criaturas: va a la pestaña Combate (y a Todo) y queda sobre la vista.
                let sin_modo = chat.starts_with("No estás en modo de combate")
                    || chat.starts_with("Debes estar en modo de combate");
                let canal = if sin_modo {
                    self.aviso_combate = get_time() + 8.0;
                    Canal::Combate
                } else {
                    crate::mensajes::canal(console, font_index, &chat)
                };
                match texto_con_color(&chat) {
                    Some((t, c, b, i)) => self.consola(t, c, b, i, canal),
                    None => self.consola_fuente(chat, font_index, canal),
                }
            }
            S::GuildChat { chat } => match texto_con_color(&chat) {
                Some((t, c, b, i)) => self.consola(t, c, b, i, Canal::Clan),
                None => self.consola_fuente(chat, 10, Canal::Clan),
            },
            S::ShowMessageBox { message } => self.mensaje_del_servidor(message),
            S::UserIndexInServer { .. } => {}
            S::UserCharIndexInServer { char_index } => {
                self.mundo.user_char = char_index;
                if let Some(p) = self.mundo.personajes.get(&char_index) {
                    self.mundo.user_x = p.x;
                    self.mundo.user_y = p.y;
                    self.user.nombre = self.nombre_pj(char_index);
                }
                (self.mundo.off_x, self.mundo.off_y) = (0.0, 0.0);
                (self.mundo.add_x, self.mundo.add_y) = (0, 0);
                self.mundo.user_moving = false;
            }
            S::CharacterCreate {
                char_index,
                body,
                head,
                heading,
                x,
                y,
                weapon,
                shield,
                helmet,
                fx,
                fx_loops,
                name,
                criminal,
                privileges,
            } => {
                {
                    let p = self.mundo.personajes.entry(char_index).or_default();
                    p.nombre = name;
                    p.criminal = criminal;
                    p.privilegios = privileges;
                    p.color_nombre = None;
                    (p.adorno, p.bandera) = (None, 0);
                    p.invisible = false;
                    p.particulas.clear();
                }
                self.mundo.crear_personaje(
                    &self.r, char_index, body, head, heading, x as i32, y as i32, weapon, shield,
                    helmet,
                );
                self.mundo.poner_fx(&self.r, char_index, fx, fx_loops);
                if char_index == self.mundo.user_char {
                    self.user.nombre = self.nombre_pj(char_index);
                }
            }
            S::CharacterRemove { char_index } => self.mundo.borrar_personaje(char_index),
            S::CharacterMove { char_index, x, y } => {
                let (dist, sonar) = match self.mundo.personajes.get(&char_index) {
                    Some(p) => {
                        let d = (p.x - self.mundo.user_x)
                            .abs()
                            .max((p.y - self.mundo.user_y).abs());
                        (d, !p.muerto && !matches!(p.privilegios, 1 | 2 | 3 | 5 | 25))
                    }
                    None => (0, false),
                };
                if sonar {
                    self.pasos(char_index, dist);
                }
                self.mundo.mover_personaje_a(char_index, x as i32, y as i32);
            }
            S::ForceCharMove { direccion } => {
                let ci = self.mundo.user_char;
                self.mundo.mover_personaje_rumbo(ci, direccion);
                self.mundo.mover_pantalla(direccion);
            }
            S::CharacterChange {
                char_index,
                body,
                head,
                heading,
                weapon,
                shield,
                helmet,
                fx,
                fx_loops,
            } => {
                if let Some(p) = self.mundo.personajes.get_mut(&char_index) {
                    // Hasta que el servidor avise qué lleva puesto, lo que se le veía a pie.
                    if p.cuerpo > 0 && crate::mundo::es_cuerpo_montura(body) && !crate::mundo::es_cuerpo_montura(p.cuerpo) {
                        p.jinete = (p.cuerpo, p.aspecto.cuerpo);
                    }
                    p.cuerpo = body;
                    p.cabeza = head;
                    let estaba_muerto = p.muerto;
                    p.muerto = head == CABEZA_FANTASMA;
                    if estaba_muerto && !p.muerto {
                        p.particulas.retain(|g| g.tipo != 22);
                    }
                    if (1..=4).contains(&heading) {
                        p.rumbo = heading;
                    }
                    if weapon != 0 {
                        p.arma = weapon;
                    }
                    if shield != 0 {
                        p.escudo = shield;
                    }
                    if helmet != 0 {
                        p.casco = helmet;
                    }
                    mundo::poner_aura(&self.r, p);
                }
                self.mundo.poner_fx(&self.r, char_index, fx, fx_loops);
            }
            S::CharStatus { char_index, priv_ } => {
                if let Some(p) = self.mundo.personajes.get_mut(&char_index) {
                    p.privilegios = priv_ as u8;
                    if let Some(c) = mundo::color_faccion(priv_ as u8) {
                        p.color_nombre = Some(c);
                    }
                }
            }
            S::ObjectCreate {
                x,
                y,
                grh_index,
                name,
            } => {
                let (x, y) = (x as i32, y as i32);
                if grh_index == 669 {
                    // Fogata: partícula 34.
                    let g = Grupo::nuevo(&self.r, 34, 0).map(Box::new);
                    if let Some(b) = self.mundo.bm(x, y) {
                        b.particula = g;
                    }
                    if let Some(b) = self.mundo.bm(x, y) {
                        b.obj = Some(mundo::ObjSuelo {
                            anim: Anim::quieta(0),
                            nombre: name,
                        });
                    }
                } else {
                    let anim = Anim::nueva(&self.r, grh_index as i32);
                    if let Some(b) = self.mundo.bm(x, y) {
                        b.obj = Some(mundo::ObjSuelo { anim, nombre: name });
                    }
                }
            }
            S::ObjectDelete { x, y } => {
                if let Some(b) = self.mundo.bm(x as i32, y as i32) {
                    b.obj = None;
                    if b.particula.as_ref().map(|g| g.tipo == 34).unwrap_or(false) {
                        b.particula = None;
                    }
                }
            }
            S::BlockPosition { x, y, blocked } => {
                if let Some(b) = self.mundo.bm(x as i32, y as i32) {
                    b.bloqueado = blocked;
                }
            }
            S::PlayMidi { midi, .. } => self.son.pedir_musica(midi as i32),
            S::PlayWave { wave, x, y } => self.sonar_en(wave as i32, x, y),
            S::GuildList { tmp } => {
                self.v.lista = Some(VLista {
                    titulo: "Clanes".into(),
                    items: lista_separada(&tmp),
                    sel: None,
                    scroll: 0,
                    tipo: TipoLista::Clanes,
                });
            }
            S::AreaChanged { x, y } => self.mundo.cambio_de_area(x as i32, y as i32),
            S::PauseToggle => self.user.pausa = !self.user.pausa,
            S::RainToggle => {
                // `HandleRainToggle`: al parar suena el final de la lluvia (adentro o afuera).
                if self.mundo.lluvia {
                    let fin = if self.mundo.bajo_techo() {
                        "lluviainend"
                    } else {
                        "lluviaoutend"
                    };
                    self.son.wav_nombre(fin, 0);
                }
                self.mundo.lluvia = !self.mundo.lluvia;
            }
            S::CreateFX {
                char_index,
                fx,
                fx_loops,
            } => self.mundo.poner_fx(&self.r, char_index, fx, fx_loops),
            S::UpdateUserStats {
                max_hp,
                min_hp,
                max_man,
                min_man,
                max_sta,
                min_sta,
                gld,
                elv,
                elu,
                exp,
            } => {
                let u = &mut self.user;
                u.max_hp = max_hp;
                u.min_hp = min_hp;
                u.max_man = max_man;
                u.min_man = min_man;
                u.max_sta = max_sta;
                u.min_sta = min_sta;
                u.oro = gld;
                u.elu = elu;
                u.exp = exp;
                if std::mem::replace(&mut u.nivel, elv) != elv {
                    self.recalcular_usables();
                }
            }
            // C-289: el mineral de una fundición en marcha: el clic ya se hizo.
            S::WorkRequestTarget { skill } if self.continuo_espera(skill) => {}
            S::WorkRequestTarget { skill } => {
                self.usando_skill = skill;
                let m = match skill {
                    8 => "Haz click sobre el objetivo...",
                    18 => "Haz click sobre el sitio donde quieres pescar...",
                    14 => "Haz click sobre la víctima...",
                    20 | 21 => "Haz click sobre el árbol...",
                    5 => "Haz click sobre la victima...",
                    19 => "Haz click sobre el yacimiento...",
                    88 => "Haz click sobre la fragua...",
                    22 => "Haz click sobre el yunque...",
                    12 => "Haz click sobre la criatura...",
                    6 => "Haz click sobre la victima...",
                    _ => "",
                };
                if !m.is_empty() {
                    self.consola(
                        m,
                        Color::from_rgba(100, 100, 120, 255),
                        false,
                        false,
                        Canal::Chat,
                    );
                }
            }
            S::ChangeInventorySlot {
                slot,
                obj_index,
                name,
                amount,
                equipped,
                grh_index,
                obj_type,
                max_hit,
                min_hit,
                def,
                sale_price,
                can_use,
            } => {
                if let Some(a) = self.auto_uso.as_mut().filter(|a| a.0 == slot) {
                    a.2 = true;
                }
                // D-446: lo del servidor (clase, sexo, facción) y la raza de la ropa.
                let puede_usar = can_use != 0 && self.usable_por_mi(obj_index);
                // D-439: las casillas 37..=43 son las ranuras de equipo.
                let mut antes = None;
                if let Some(it) = self.casilla_mut(slot) {
                    antes = Some(it.clone());
                    *it = Item {
                        obj: obj_index,
                        nombre: name,
                        cantidad: amount as i32,
                        equipado: equipped,
                        grh: grh_index,
                        tipo: obj_type,
                        max_hit,
                        min_hit,
                        def,
                        precio: sale_price,
                        puede_usar,
                        no_sirve: can_use == 0,
                    };
                    if it.obj == 0 {
                        it.nombre.clear();
                    }
                }
                if let Some(a) = antes {
                    self.ayuda_herramienta(&a, slot);
                }
            }
            S::ChangeBankSlot {
                slot,
                obj_index,
                name,
                amount,
                grh_index,
                obj_type,
                max_hit,
                min_hit,
                def,
                valor,
            } => {
                let puede_usar = self.usable_por_mi(obj_index);
                if let Some(it) = self.banco.get_mut((slot as usize).wrapping_sub(1)) {
                    *it = Item {
                        obj: obj_index,
                        nombre: if obj_index == 0 { String::new() } else { name },
                        cantidad: amount as i32,
                        grh: grh_index,
                        tipo: obj_type,
                        max_hit,
                        min_hit,
                        def,
                        precio: valor as f32,
                        puede_usar,
                        ..Default::default()
                    };
                }
            }
            S::ChangeSpellSlot {
                slot,
                spell_index,
                name,
            } => {
                if let Some(h) = self.hechizos.get_mut((slot as usize).wrapping_sub(1)) {
                    *h = (spell_index, name);
                }
            }
            S::Atributes {
                user_atributos,
                user_atributos2,
                user_atributos3,
                user_atributos4,
                user_atributos5,
            } => {
                self.user.atributos = [
                    user_atributos,
                    user_atributos2,
                    user_atributos3,
                    user_atributos4,
                    user_atributos5,
                ];
            }
            S::BlacksmithWeapons { items } => self.v.armas_herrero = items,
            S::BlacksmithArmors { items } => self.v.armaduras_herrero = items,
            S::CarpenterObjects { items } => self.v.objetos_carp = items,
            S::RestOK => self.user.descansando = !self.user.descansando,
            S::ErrorMsg { message } => self.mensaje_del_servidor(message),
            S::Blind => self.user.ciego = true,
            S::Dumb => self.user.estupido = true,
            // C-310: el VB6 lo dibujaba en una tabla sobre el mundo, que había que cerrar.
            S::ShowSignal { texto, .. } => {
                let t = format!("El cartel dice: {}", texto.trim());
                // Con varios clics seguidos, una sola vez.
                if !self.consola.last().is_some_and(|l| l.texto == t) {
                    self.consola(t, Color::from_rgba(255, 226, 168, 255), true, false, Canal::Chat);
                }
            }
            S::ChangeNPCInventorySlot {
                slot,
                name,
                amount,
                price,
                grh_index,
                obj_index,
                obj_type,
                max_hit,
                min_hit,
                def,
            } => {
                let i = (slot as usize).wrapping_sub(1);
                let puede_usar = self.usable_por_mi(obj_index);
                let it = Item {
                    obj: obj_index,
                    nombre: name,
                    cantidad: amount as i32,
                    grh: grh_index,
                    tipo: obj_type,
                    max_hit,
                    min_hit,
                    def,
                    precio: price,
                    // D-446 (P-72): el servidor no lo manda; antes quedaba en `false` y la
                    // tienda entera se veía en rojo.
                    puede_usar,
                    ..Default::default()
                };
                poner_casilla_tienda(&mut self.v.npc_inv, self.v.comercio.is_some(), i, it);
            }
            S::ShowGuildFundationForm => self.v.fundar = Some(VFundar::default()),
            S::ParalizeOK => self.user.paralizado = !self.user.paralizado,
            S::ShowUserRequest { details } => self.v.peticion = Some(details),
            S::TradeOK | S::BankOK => {}
            S::ChangeUserTradeSlot {
                obj_index,
                name,
                amount,
                grh_index,
                obj_type,
                max_hit,
                min_hit,
                def,
                sale_price,
            } => {
                if let Some(c) = self.v.comercio_usu.as_mut() {
                    c.esperando = false;
                    c.oferta_otro = Some(Item {
                        obj: obj_index,
                        nombre: name,
                        cantidad: amount,
                        grh: grh_index,
                        tipo: obj_type,
                        max_hit,
                        min_hit,
                        def,
                        precio: sale_price as f32,
                        ..Default::default()
                    });
                }
            }
            // `clsMeteorologic`: de noche el mundo se tiñe con (170, 170, 170).
            S::SendNight { night } => self.mundo.noche = night,
            S::UpdateHungerAndThirst {
                max_agu,
                min_agu,
                max_ham,
                min_ham,
            } => {
                self.user.max_agu = max_agu;
                self.user.min_agu = min_agu;
                self.user.max_ham = max_ham;
                self.user.min_ham = min_ham;
            }
            S::MiniStats {
                ciudadanos_matados,
                renegados_matados,
                republicanos_matados,
                armada_matados,
                caos_matados,
                milicianos_matados,
                usuarios_matados,
                np_cs_muertos,
                clase,
                raza,
                genero,
                skill_pts,
            } => {
                self.user.mini = MiniStats {
                    ciudadanos: ciudadanos_matados,
                    renegados: renegados_matados,
                    republicanos: republicanos_matados,
                    armada: armada_matados,
                    caos: caos_matados,
                    milicianos: milicianos_matados,
                    usuarios: usuarios_matados,
                    npcs: np_cs_muertos,
                    clase,
                    raza,
                    genero,
                };
                self.user.skill_pts = skill_pts;
                self.recalcular_usables();
            }
            S::AddForumMsg { title, message } => self.v.foro.push((title, message)),
            S::ShowForumForm => self.abrir_foro(),
            S::ShowCorreo => {
                if self.v.correo.is_none() {
                    self.v.correo = Some(VCorreo::default());
                }
            }
            S::SetInvisible {
                char_index,
                invisible,
            } => {
                if let Some(p) = self.mundo.personajes.get_mut(&char_index) {
                    p.invisible = invisible;
                }
            }
            S::MeditateToggle => self.user.meditando = !self.user.meditando,
            S::BlindNoMore => self.user.ciego = false,
            S::DumbNoMore => self.user.estupido = false,
            S::SendSkills { skills } => self.user.skills = skills,
            S::TrainerCreatureList { str } => {
                self.v.lista = Some(VLista {
                    titulo: "Entrenador".into(),
                    items: lista_separada(&str),
                    sel: None,
                    scroll: 0,
                    tipo: TipoLista::Entrenador,
                });
            }
            S::GuildNews {
                guild_news,
                tmp,
                tmp2,
            } => {
                let mut l: Vec<String> = guild_news
                    .split(['\r', '\n'])
                    .filter(|s| !s.is_empty())
                    .map(String::from)
                    .collect();
                l.push(String::new());
                l.push("Clanes en guerra:".into());
                l.extend(lista_separada(&tmp).into_iter().map(|s| format!("   {s}")));
                l.push("Clanes aliados:".into());
                l.extend(lista_separada(&tmp2).into_iter().map(|s| format!("   {s}")));
                self.v.info = Some(("Noticias del clan".into(), l));
            }
            S::OfferDetails { details } => self.v.peticion = Some(details),
            S::Pong => {
                if let Some(t) = self.ping_enviado.take() {
                    let ms = ((get_time() - t) * 1000.0).round().max(0.0) as u32;
                    self.ping_ms = Some(ms);
                    if self.ping_manual {
                        self.ping_manual = false;
                        self.consola(
                            format!("El ping es {ms} ms."),
                            rojo(),
                            true,
                            false,
                            Canal::Chat,
                        );
                    }
                }
            }
            S::UpdateTagAndStatus {
                char_index,
                is_criminal,
                tag,
            } => {
                if let Some(p) = self.mundo.personajes.get_mut(&char_index) {
                    p.criminal = is_criminal as u8;
                    p.nombre = tag;
                    let nuevo = mundo::priv_tras_estado(p.privilegios, is_criminal);
                    if nuevo != p.privilegios {
                        p.privilegios = nuevo;
                        p.color_nombre = mundo::color_faccion(nuevo);
                    }
                }
            }
            S::SpawnList { tmp } => {
                self.v.lista = Some(VLista {
                    titulo: "Criaturas".into(),
                    items: lista_separada(&tmp),
                    sel: None,
                    scroll: 0,
                    tipo: TipoLista::Spawn,
                });
            }
            S::ShowSOSForm { tmp } => {
                self.v.lista = Some(VLista {
                    titulo: "Pedidos de ayuda (SOS)".into(),
                    items: lista_separada(&tmp),
                    sel: None,
                    scroll: 0,
                    tipo: TipoLista::Sos,
                });
            }
            S::ShowMOTDEditionForm { current_motd } => {
                self.v.motd = Some(VMotd {
                    texto: current_motd.replace("\r\n", "\n").replace('\r', "\n"),
                    ..Default::default()
                });
                self.ui.foco = Some(crate::ui::id("motd.texto"));
            }
            // P-17: `/MOD` solo pidió el panel nuevo.
            S::ShowGMPanelForm if std::mem::take(&mut self.v.gm_mod_pedido) => self.abrir_gm_mod(),
            S::ShowGMPanelForm => self.abrir_panel_gm(),
            S::UserNameList { tmp } if self.v.gm_mod.is_some() => {
                let l = lista_separada(&tmp);
                if let Some(p) = self.v.panel_gm.as_mut() {
                    p.usuarios = l.clone();
                }
                if let Some(p) = self.v.gm_mod.as_mut() {
                    p.usuarios = l;
                }
            }
            // Con el panel de GM abierto la lista es la de su desplegable (`cboListaUsus`).
            S::UserNameList { tmp } if self.v.panel_gm.is_some() => {
                if let Some(p) = self.v.panel_gm.as_mut() {
                    p.usuarios = lista_separada(&tmp);
                    p.scroll = 0;
                }
            }
            S::UserNameList { tmp } => {
                self.v.lista = Some(VLista {
                    titulo: "Usuarios conectados".into(),
                    items: lista_separada(&tmp),
                    sel: None,
                    scroll: 0,
                    tipo: TipoLista::Informativa,
                });
            }
            S::AddPJ {
                index,
                name_user,
                head,
                body,
                casco,
                weapon,
                shield,
                nivel,
                asd2,
                clase,
                color,
            } => {
                let i = (index as usize).wrapping_sub(1);
                if i < u8::MAX as usize {
                    if self.pjs.len() <= i {
                        self.pjs.resize(i + 1, Pj::default());
                    }
                    if name_user == self.ultimo_pj {
                        (self.pj_sel, self.pj_pagina) = (Some(i), i / crate::pantallas::POR_PAGINA);
                    }
                    self.pjs[i] = Pj {
                        nombre: name_user,
                        cabeza: head,
                        cara: 0,
                        cuerpo: body,
                        casco,
                        arma: weapon,
                        escudo: shield,
                        nivel,
                        mapa: asd2,
                        clase,
                        color,
                    };
                    if self.pj_sel.is_none() {
                        self.pj_sel = Some(i);
                    }
                }
            }
            S::ShowAccount => {
                self.cuenta_mostrada = true;
                self.cuenta_reintento = false;
                self.pjs.clear();
                (self.pj_sel, self.pj_pagina) = (None, 0);
                // D-207: después de borrar un personaje llega la lista de nuevo.
                self.borrar_pj = None;
                if self.pantalla != Pantalla::CrearPj {
                    self.pantalla = Pantalla::Cuenta;
                }
                if self.recordar {
                    self.guardar_config();
                }
            }
            S::AlianceProposalsList { tmp } | S::PeaceProposalsList { tmp } => {
                // Los dos llegan igual; se distinguen por el pedido que se hizo.
                let alianza = self
                    .v
                    .lista
                    .as_ref()
                    .map(|l| l.tipo == TipoLista::Propuestas { alianza: true })
                    .unwrap_or(false);
                self.v.lista = Some(VLista {
                    titulo: if alianza {
                        "Propuestas de alianza".into()
                    } else {
                        "Propuestas de paz".into()
                    },
                    items: lista_separada(&tmp),
                    sel: None,
                    scroll: 0,
                    tipo: TipoLista::Propuestas { alianza },
                });
            }
            S::CharacterInfo {
                char_name,
                race,
                class,
                gender,
                level,
                gold,
                bank,
                reputation,
                previous_petitions,
                current_guild,
                previous_guilds,
                royal_army,
                caos_legion,
                citicens_killed,
                criminals_killed,
            } => {
                let mut l = vec![
                    format!(
                        "Nombre: {char_name}{}",
                        if reputation > 0 {
                            " (Ciudadano)"
                        } else {
                            " (Criminal)"
                        }
                    ),
                    format!("Raza: {}", nombre_raza(race)),
                    format!("Clase: {}", nombre_clase(class)),
                    format!("Género: {}", if gender == 1 { "Hombre" } else { "Mujer" }),
                    format!("Nivel: {level}"),
                    format!("{}: {gold}", self.battle.moneda()),
                    format!("Banco: {bank}"),
                    format!("Reputación: {reputation}"),
                    format!("Clan: {current_guild}"),
                ];
                if royal_army {
                    l.push("Ejército: Armada Real".into());
                } else if caos_legion {
                    l.push("Ejército: Legión Oscura".into());
                }
                l.push(format!("Ciudadanos asesinados: {citicens_killed}"));
                l.push(format!("Criminales asesinados: {criminals_killed}"));
                if !previous_guilds.is_empty() {
                    l.push(format!("Clanes anteriores: {previous_guilds}"));
                }
                if !previous_petitions.is_empty() {
                    l.push(format!("Solicitudes: {previous_petitions}"));
                }
                self.v.info = Some((format!("Información de {char_name}"), l));
                if let Some(s) = self.v.solicitud_clan.as_mut() {
                    s.0 = char_name;
                }
            }
            S::GuildLeaderInfo {
                tmp,
                tmp2,
                guild_news,
                tmp3,
            } => {
                self.v.lider = Some(VLider {
                    clanes: lista_separada(&tmp),
                    miembros: lista_separada(&tmp2),
                    noticias: guild_news,
                    solicitudes: lista_separada(&tmp3),
                    ..Default::default()
                });
            }
            S::GuildDetails {
                guild_name,
                founder,
                foundation_date,
                leader,
                url,
                member_count,
                elections_open,
                alignment,
                enemies_count,
                allies_count,
                antifaction_points,
                temp,
                guild_desc,
            } => {
                let mut l = vec![
                    format!("Nombre: {guild_name}"),
                    format!("Fundador: {founder}"),
                    format!("Fecha de creación: {foundation_date}"),
                    format!("Líder: {leader}"),
                    format!("Sitio web: {url}"),
                    format!("Miembros: {member_count}"),
                    format!(
                        "Elección de líder: {}",
                        if elections_open { "ABIERTA" } else { "CERRADA" }
                    ),
                    format!("Alineación: {alignment}"),
                    format!("Clanes enemigos: {enemies_count}"),
                    format!("Clanes aliados: {allies_count}"),
                    format!("Puntos Antifaccion: {antifaction_points}"),
                    String::new(),
                    "Códice:".into(),
                ];
                l.extend(
                    temp.split('\0')
                        .filter(|s| !s.is_empty())
                        .map(|s| format!("   {s}")),
                );
                l.push(String::new());
                l.extend(
                    guild_desc
                        .split(['\r', '\n'])
                        .filter(|s| !s.is_empty())
                        .map(String::from),
                );
                self.v.info = Some((format!("Clan {guild_name}"), l));
            }
            S::Fuerza { user_atributos } => self.user.fuerza = user_atributos,
            S::Agilidad { user_atributos } => self.user.agilidad = user_atributos,
            // Los nombres están cruzados en el VB6 (Protocol.bas:16634-16660): el 111
            // (`ParticleCreate`) lo arma `PrepareMessageDestParticle` con sólo la posición, o sea
            // que *saca* la partícula de la baldosa; el 113 (`DestParticle`) lo arma
            // `PrepareMessageCreateParticle` con posición y número: la *crea*.
            S::ParticleCreate { x, y } => {
                if let Some(b) = self.mundo.bm(x as i32, y as i32) {
                    b.particula = None;
                }
            }
            S::CharParticleCreate {
                particle,
                char_index,
            }
            | S::CharParticleCreateAlt {
                particle,
                char_index,
                ..
            } => {
                self.mundo.poner_particula(&self.r, char_index, particle);
            }
            S::DestParticle { x, y, particle } => {
                let g = if particle >= 1 {
                    Grupo::nuevo(&self.r, particle as usize, -1).map(Box::new)
                } else {
                    None
                };
                if let Some(b) = self.mundo.bm(x as i32, y as i32) {
                    b.particula = g;
                }
            }
            S::DestCharParticle {
                particle,
                char_index,
            } => {
                if let Some(p) = self.mundo.personajes.get_mut(&char_index) {
                    p.particulas.retain(|x| x.tipo != particle as usize);
                }
            }
        }
    }

    /// Nombre completo (con clan) para los mensajes de combate.
    fn nombre_completo(&self, ci: i16) -> String {
        self.mundo
            .personajes
            .get(&ci)
            .map(|p| p.nombre.clone())
            .unwrap_or_default()
    }

    /// `DoPasosFx`.
    pub fn pasos(&mut self, ci: i16, distancia: i32) {
        let propio = ci == self.mundo.user_char;
        let navegando = propio && self.user.navegando;
        if navegando {
            self.son.wav(50, distancia);
            return;
        }
        // `DoPasosFx` (TileEngine.bas:488) sin navegar siempre suena, montado o no (la rama
        // `ElseIf UserMontando` vacía nunca se alcanza). Montado (el propio con /MONTAR, o un
        // cuerpo de montura) suenan los cascos (D-436) si el cliente los tiene.
        let hay_cascos = self.son.hay_cascos();
        if let Some(p) = self.mundo.personajes.get_mut(&ci) {
            p.pie = !p.pie;
            let montado =
                (propio && self.user.montando) || crate::mundo::es_cuerpo_montura(p.cuerpo);
            let w = crate::sonido::sonido_paso(montado, p.pie, hay_cascos);
            self.son.wav(w, distancia);
        }
    }
}

impl App {
    /// D-446 (P-72): ¿el personaje puede usar el objeto `obj`? Con la clase, raza y género de
    /// `MiniStats` y los datos de `Init/coverao-datos.json` ([`crate::datos_juego::puede_usar`]), y
    /// con su nivel (P-309); sin esos datos, sí (rojo sólo si de verdad no se puede).
    pub fn usable_por_mi(&mut self, obj: i16) -> bool {
        if obj <= 0 {
            return true;
        }
        let m = &self.user.mini;
        let (c, r, g, nivel) = (m.clase, m.raza, m.genero, self.user.nivel);
        match self.datos_juego() {
            Some(d) => d
                .objeto(obj as i32)
                .map_or(true, |o| crate::datos_juego::puede_usar(o, c, r, g) && crate::datos_juego::alcanza_el_nivel(o, nivel)),
            None => true,
        }
    }

    /// Al llegar la clase/raza (`MiniStats`) o cambiar de nivel: vuelve a calcular qué se puede usar en la tienda, la bóveda y
    /// el inventario (en éste cuenta también lo que mandó el servidor).
    fn recalcular_usables(&mut self) {
        for i in 0..self.v.npc_inv.len() {
            let o = self.v.npc_inv[i].obj;
            self.v.npc_inv[i].puede_usar = self.usable_por_mi(o);
        }
        for i in 0..self.banco.len() {
            let o = self.banco[i].obj;
            self.banco[i].puede_usar = self.usable_por_mi(o);
        }
        for i in 0..self.inv.len() {
            let o = self.inv[i].obj;
            let u = self.usable_por_mi(o);
            self.inv[i].puede_usar = u && !self.inv[i].no_sirve;
        }
        for i in 0..self.equipo.len() {
            let o = self.equipo[i].obj;
            let u = self.usable_por_mi(o);
            self.equipo[i].puede_usar = u && !self.equipo[i].no_sirve;
        }
    }
}

/// Casilla `i` (desde 0) de la tienda que llegó en `ChangeNPCInventorySlot`.
///
/// C-208: el servidor manda la tienda entera (casilla 1 primero) antes de `CommerceInit`. Una
/// tienda de 25 no pisa las casillas 26-50, así que la casilla 1 con el comercio cerrado vacía
/// la lista: si no, quedaban los objetos de la tienda grande anterior (túnicas en el vendedor de
/// caballos). Con el comercio abierto (una compra o venta) sólo cambia esa casilla.
pub fn poner_casilla_tienda(inv: &mut Vec<Item>, comercio_abierto: bool, i: usize, it: Item) {
    if i == 0 && !comercio_abierto {
        inv.clear();
    }
    if i < MAX_NPC {
        if inv.len() < MAX_NPC {
            inv.resize(MAX_NPC, Item::default());
        }
        inv[i] = it;
    }
}

pub fn rojo() -> Color {
    Color::from_rgba(255, 0, 0, 255)
}

#[cfg(test)]
mod tests_tienda {
    use super::*;

    fn obj(n: i16) -> Item {
        Item { obj: n, nombre: format!("Objeto {n}"), cantidad: 1, ..Default::default() }
    }

    /// C-208: abrir una tienda de 25 después de una de 50 no deja las casillas 26-50 viejas.
    #[test]
    fn la_tienda_chica_no_muestra_lo_de_la_grande_anterior() {
        let mut inv = Vec::new();
        for i in 0..50 {
            poner_casilla_tienda(&mut inv, false, i, obj(1000 + i as i16));
        }
        assert!(inv.iter().all(|x| !x.vacio()));
        // Se cierra y se abre el vendedor de caballos (25 casillas, 10 con objeto).
        for i in 0..25 {
            let it = if i < 10 { obj(2000 + i as i16) } else { Item::default() };
            poner_casilla_tienda(&mut inv, false, i, it);
        }
        assert_eq!(inv.len(), MAX_NPC);
        assert_eq!(inv.iter().filter(|x| !x.vacio()).count(), 10);
        assert!(inv.iter().all(|x| x.vacio() || x.obj >= 2000));
        // Con el comercio abierto, una compra cambia sólo su casilla.
        poner_casilla_tienda(&mut inv, true, 0, Item::default());
        assert_eq!(inv.iter().filter(|x| !x.vacio()).count(), 9);
        // Fuera de rango no hace nada.
        poner_casilla_tienda(&mut inv, true, 60, obj(1));
        assert_eq!(inv.len(), MAX_NPC);
    }
}

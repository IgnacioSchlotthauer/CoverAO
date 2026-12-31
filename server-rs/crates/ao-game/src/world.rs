//! Estado global del servidor (las variables `Public` de Declares.bas) y la interfaz con la
//! capa de red.
//!
//! El VB6 es monohilo: todos los eventos (sockets y timers) se procesan en el hilo de la
//! ventana. Acá el `World` es dueño de todo el estado y lo usa un único task; la red le
//! entrega eventos (`accept`, `data`, `closed`) y retira los bytes a enviar de
//! [`World::outbox`].

use crate::areas::AreaTables;
use crate::npc::{Npc, MAXNPCS};
use crate::user::User;
use ao_data::maps::{MapBlock, MapInfo};
use ao_data::paths::DataPaths;
use ao_data::world::GameData;
use std::collections::HashMap;
use vb6compat::rnd::VbRng;
use vb6compat::time::VbDateTime;
use vb6compat::{VbError, VbResult};

/// Valor inicial de `GetTickCount`: el VB6 corre en una máquina encendida hace rato, así que
/// los contadores en 0 de un slot nuevo nunca bloquean la primera acción (D-023).
pub const TICK_BASE_MS: u64 = 3_600_000;

/// `MAXCHARS` (Declares.bas:286).
pub const MAXCHARS: i16 = 10000;
/// D-645: conexiones por IP que todavía no están jugando.
pub const CONEXIONES_SIN_JUGAR: usize = 10;

/// Orden para la capa de red.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NetCmd {
    /// Enviar bytes por la conexión.
    Send(i32, Vec<u8>),
    /// Cerrar la conexión (`closesocket`).
    Close(i32),
}

/// Opciones que no existen en el VB6 (desvíos documentados en MIGRATION_LOG).
#[derive(Debug, Clone)]
pub struct GameOptions {
    /// Atiende el paquete `Beta` (D-007). Por defecto `true`.
    pub beta_packet: bool,
    /// Exige que `LoginExistingChar`/`LoginNewChar` usen la cuenta autenticada con
    /// contraseña en la misma conexión (D-020). Por defecto `false` (como el VB6).
    pub login_estricto: bool,
    /// D-547: guarda las contraseñas y las respuestas secretas con hash (Argon2id) y convierte las
    /// que están como texto. Por defecto `false` (como el VB6).
    pub claves_con_hash: bool,
    /// D-548: espera creciente después de varias contraseñas mal, y aviso al dueño de la cuenta.
    /// Por defecto `false` (como el VB6).
    pub limite_intentos_entrada: bool,
    /// D-561: código por mail al entrar desde una computadora nueva.
    pub codigo_por_mail: bool,
    /// D-564: atender a la página de la cuenta.
    pub cuenta_web: bool,
    /// D-546: deja entrar a las cuentas de ejemplo de `Servidor/Cuentas/` con su contraseña, que es
    /// pública (una de ellas tiene un personaje Dios). Por defecto `true` (como el VB6).
    pub cuentas_de_ejemplo: bool,
    /// D-545: personajes que entran en una cuenta. El VB6 sólo lo controla en el cliente. 0 = sin
    /// tope (VB6).
    pub max_personajes_cuenta: usize,
    /// D-550: la tienda por créditos (`premium.rs`). `false` = no existe.
    pub premium: bool,
    /// Créditos que un GM puede dar por día antes de avisarle al resto del staff (0: nunca avisa).
    pub premium_tope_diario: i64,
    /// D-663: el Cofre de la Legión (`cofre_legion.rs`), y si se paga sólo con créditos de regalo.
    pub cofres: bool,
    pub cofres_solo_regalo: bool,
    /// D-565: el mercado de la web (`mercado.rs`). `false`: devuelve lo que nadie reservó.
    pub mercado: bool,
    /// Créditos por publicar (vuelven si no se vende) y publicaciones abiertas por cuenta.
    pub mercado_comision: i64,
    pub mercado_por_cuenta: usize,
    /// D-566: vender personajes enteros: si se puede, los créditos por publicar, desde qué nivel y cuántos días
    /// después de cambiar de dueño se puede vender otra vez.
    pub mercado_personajes: bool,
    pub mercado_comision_personaje: i64,
    pub mercado_nivel_personaje: u8,
    pub mercado_reventa_dias: i64,
    /// Días sin poder usarlo después de confirmar o cambiar el mail.
    pub mercado_espera_dias: i64,
    /// D-569: días sin poder vender después de cambiar la contraseña o el mail.
    pub mercado_freno_dias: i64,
    /// Avisar que todavía no se usa plata de verdad.
    pub mercado_prueba: bool,
    /// Corrige la fuga de `NumUsers` al volver al panel de cuenta (R-022). Por defecto
    /// `false` (como el VB6).
    pub corregir_fuga_numusers: bool,
    /// Evita el error 6 de `MakeUserChar` con renegados (R-023). Por defecto `false`.
    pub corregir_overflow_criminal: bool,
    /// Desfase horario local respecto de UTC (para `Date`/`Time`).
    pub utc_offset_secs: i64,
    /// `SecurityIp`: rechaza más de una conexión por IP por segundo (D-038). Por defecto
    /// `true` (como el VB6).
    pub limite_conexiones_ip: bool,
    /// Interpreta los IDs del cliente con la numeración del ejecutable distribuido, que no
    /// tiene `Hogar` (D-064). Por defecto `false` (numeración del fuente); `server.toml` la activa.
    pub cliente_sin_hogar: bool,
    /// Manda el panel de cuenta un segundo después del `Disconnect` de `/SALIR` (D-065).
    pub cuenta_diferida_al_salir: bool,
    /// Al cambiar de mapa manda el nombre del mapa nuevo, no el del viejo (D-066).
    pub corregir_nombre_mapa: bool,
    /// Vida mínima que se gana al subir de nivel (D-067). `0` = fórmula del VB6, que con
    /// Constitución baja da aumentos negativos. También repara al entrar la vida máxima de
    /// personajes que ya quedaron por debajo de `15 + (nivel-1) * mínimo`.
    pub vida_minima_por_nivel: i16,
    /// La runa (`otRuna`) se puede usar muerto y con `UseItem` (D-071). El VB6 sólo la atiende
    /// en `EquiparInvItem`, que `HandleEquipItem` corta si el usuario está muerto.
    pub runa_muerto: bool,
    /// La poción violeta (`TipoPocion = 5`) cura el veneno, como en AO, y la de Remover Parálisis
    /// (`Case 7`, obj 893) saca la parálisis (D-072). El VB6 de CoverAO: la violeta sólo saca la
    /// parálisis y el `Case 7` es inalcanzable.
    pub pocion_violeta_cura_veneno: bool,
    /// `/HOGAR` con un sacerdote seleccionado elige la ciudad de ese sacerdote como hogar
    /// (D-074, reemplaza a D-073); la runa lleva al hogar elegido. El VB6 llama
    /// `WarpUserChar(1, UserIndex, 34, 40, 87)` con los argumentos corridos (R-067) y el hogar
    /// es siempre Nix.
    pub hogar_sacerdote: bool,
    /// Ciudades por facción (D-075, `Dat/CiudadesFaccion.dat`): sin PvP contra los de la
    /// facción de la ciudad (todos en las neutrales) y guardias que atacan a las facciones
    /// enemigas. El VB6 no tiene facción por ciudad.
    pub ciudades_faccion: bool,
    /// Constitución mínima para el promedio de vida por nivel (D-076). `0` = VB6. También sube
    /// al entrar la vida máxima de los personajes que quedaron por debajo.
    pub constitucion_minima_vida: i16,
    /// Resucitar con el sacerdote sin fallas (D-078): el doble clic / clic derecho sobre la
    /// cabeza del NPC (baldosa de arriba) también cuenta, volver a hacer clic mientras se
    /// resucita no reinicia la espera de 5 s, y el sacerdote revive con la vida llena. El VB6
    /// sólo mira la baldosa exacta, reinicia el contador en cada clic y revive con
    /// `MinHP = Constitución`.
    pub corregir_resucitar: bool,
    /// Valida en `ConnectNewUser` los atributos que manda el cliente (D-079): cada uno entre 6
    /// y 18 y la suma no más de 70 (reparto de 40 puntos desde 6). El VB6 sólo rechaza si la
    /// Fuerza queda en 0 (TCP.bas:338-342).
    pub validar_atributos_creacion: bool,
    /// Probabilidad de drop por objeto con un tercer campo `ObjN=idx-cant-prob` en `NPCs.dat`
    /// (D-080). Sin el campo, 9 % como el VB6 (`ProbTirar = 9`, MODULO_NPCs.bas:803).
    pub drop_probabilidad_por_objeto: bool,
    /// Distribución de vida como AO 0.13 (D-082): promedio entero con
    /// `DistribucionEnteraVida(1)` y sin el caso especial del mago. El VB6 usa
    /// `DistribucionSemienteraVida(1)` y 33/33/34 % para el mago (Modulo_UsUaRiOs.bas:436-445).
    pub distribucion_vida_013: bool,
    /// `TipoPocion = 9` (Poción Anti-Estupidez, obj 896) cura la estupidez, como en AO20 (D-083).
    /// El VB6 no tiene `Case 9`: no hace nada.
    pub pocion_anti_estupidez: bool,
    /// Tope de las pociones de atributo en 2× el valor original (`UserAtributosBackUP`), como
    /// AO 0.13 (D-084). El VB6 sólo topea en `MAXATRIBUTOS`, y así está el juego (D-573).
    pub tope_pociones_atributo: bool,
    /// D-453: los hechizos que suben agilidad o fuerza (Celeridad, Fuerza...) topean como las
    /// pociones con `tope_pociones_atributo`: en 2× el valor original. El VB6 sólo en
    /// `MAXATRIBUTOS`.
    pub tope_hechizos_atributo: bool,
    /// Oro de un NPC (> 100.001) muerto sin usuario: se tira al piso (D-085). El VB6 hace
    /// `UserList(0).Stats.GLD = ...` (MODULO_NPCs.bas:709-710) ⇒ error 9.
    pub oro_npc_sin_usuario_al_piso: bool,
    /// Chequeos de AO 0.13 al enlistarse (D-086): no más de 4 reenlistadas (o expulsión
    /// definitiva, `Reenlistadas = 200`) y no haber matado a gente de la propia facción.
    pub facciones_013: bool,
    /// `UserCommerceEnd` sin comercio entre usuarios se ignora (D-087). El VB6 lee
    /// `UserList(0)` (Protocol.bas:1929) ⇒ error 9 y desconecta.
    pub ignorar_fin_comercio_sin_comercio: bool,
    /// Con ciudades por facción, el sacerdote de una ciudad de facción no resucita, cura ni
    /// acepta `/HOGAR` de los usuarios de las facciones enemigas (D-088). El VB6 atiende a todos.
    pub sacerdotes_faccion: bool,
    /// Los comerciantes y la veterinaria de una ciudad de facción no atienden a sus enemigos
    /// (los mismos que atacan sus guardias) (D-463). Los piratas y los banqueros, sí.
    pub comerciantes_faccion: bool,
    /// Con un arma de dos manos (`DosManos=1` en `obj.dat`) sólo se lleva un escudo para dos
    /// manos (D-464), como en CoverAO V0.9.
    pub armas_dos_manos: bool,
    /// Rangos de facción con méritos, nivel y días de servicio, iguales para los tres ejércitos,
    /// con recompensas (D-465, `rangos_faccion.rs`). El VB6 compara las muertes de toda la vida.
    pub rangos_faccion_v2: bool,
    /// Los piratas sólo venden y aceptan pasajes a ciudades de la facción del usuario o
    /// neutrales (D-463).
    pub pasajes_faccion: bool,
    /// La runa lleva a la ciudad por defecto de la facción si el hogar no es válido (fuera de
    /// `Ciudades.Dat` o de una facción enemiga) (D-089): renegado → Rinkel, Sagrada Orden → Nix,
    /// Milicia → Illiandor, Caos → Orac.
    pub hogar_por_faccion: bool,
    /// `/CONTRASEÑA` guarda la contraseña nueva tal cual se escribió (D-091). El VB6 la guarda
    /// en mayúsculas (Protocol.bas:6028) y el login la compara exacta.
    pub contrasena_respeta_mayusculas: bool,
    /// Para bajarse del barco hay que estar al lado de tierra (D-092). El VB6 deja desembarcar
    /// en cualquier lado (`Or .flags.Navegando = 1`, InvUsuario.bas:1352) y el jugador queda
    /// parado sobre el agua.
    pub desembarcar_en_costa: bool,
    /// Montar en tierra (D-107). El VB6 copia la condición del barco (InvUsuario.bas:1332-1341):
    /// sólo deja montar con agua al lado y si no dice "No puedes montar en el mar.". Con la
    /// opción se monta en cualquier lado salvo navegando (V09/Trabajo.bas `DoEquita`).
    pub montar_en_tierra: bool,
    /// La "Caña de Pesca" (objeto 881 de los datos de CoverAO) pesca (D-108). El VB6 sólo
    /// reconoce `CAÑA_PESCA = 138` y `RED_PESCA = 543` (Declares.bas:299-300), pero en el
    /// `obj.dat` de CoverAO el 138 es la "Red de Pesca", el 543 no existe y la caña que venden
    /// es el 881 (los números de V0.9, Declares.bas:382-383): usarla no hacía nada.
    pub cana_de_pesca: bool,
    /// Los yacimientos del `obj.dat` de CoverAO (`ObjType=20`, "muebles", con `MineralIndex`)
    /// se pueden minar (D-109). El VB6 exige `otYacimiento = 22` (Protocol.bas `Case Mineria`)
    /// y respondía siempre "Ahí no hay ningún yacimiento.". Cuenta como yacimiento cualquier
    /// objeto con `MineralIndex`.
    pub yacimientos_por_mineral: bool,
    /// D-461: clic derecho sobre un pozo (`ObjType=40`) llena el maná o la sed, como en V0.9.
    pub pozos: bool,
    /// Trabajar se entiende (D-110): usar una herramienta sin tenerla equipada avisa
    /// "Antes de usar la herramienta deberías equipártela." en vez de pedir el objetivo y
    /// después no hacer nada; hacer clic con otra herramienta equipada dice cuál hace falta; y
    /// "¡No has pescado nada!" (y los de tala y minería) se repiten cada 3 segundos como mucho
    /// en vez de una sola vez (`UltimoMensaje`), así cada intento muestra algo. Fundir mira la
    /// fragua donde se hizo clic (el VB6 usaba el objeto del último clic común).
    pub avisos_trabajo: bool,
    /// Las listas del herrero y del carpintero muestran sólo lo que se puede construir (D-111).
    /// `ArmasHerrero.dat` y `ObjCarpintero.dat` de CoverAO apuntan a muchos objetos sin
    /// `SkHerreria`/`SkCarpinteria` ("Puerta abierta", "Casco Caótico", "Escalera hacia
    /// abajo"...), que `HandleCraftBlacksmith`/`HandleCraftCarpenter` rechazan en silencio; el
    /// VB6 los lista igual (con skill 0 la lista del herrero era sólo eso), y los repetidos
    /// (las cinco "Dagas" son la Espada Mata Dragones). Un objeto que no existe se saltea en vez
    /// de cortar la lista entera, y si no queda nada se avisa que falta skill.
    pub recetas_validas: bool,
    /// D-112: cada segundo se le manda al cliente nuevo (saludo versión ≥ 2) dónde están los
    /// otros miembros de su party (`ao_protocol::PaqueteExtra::PosicionesParty`), para verlos
    /// en el minimapa y en el mapa del mundo. El cliente viejo nunca lo recibe. El VB6 no
    /// manda posiciones de party.
    pub posiciones_party: bool,
    /// D-584 (`grupo.rs`): invitar con un botón, sin requisitos de carisma y liderazgo ni estar al lado, y la
    /// experiencia en el momento. `false`: la party del VB6.
    pub grupo_simple: bool,
    /// Los NPC de las ciudades por facción (guardias y comerciantes, no las criaturas hostiles)
    /// llevan el color de su facción en el nombre (D-093): se manda en `privileges` de
    /// `CharacterCreate`, como el de los usuarios. El VB6 manda 0 (nombre blanco).
    pub colores_npc: bool,
    /// Bloque de alineación de Imperium / CoverAO V0.9 (D-094): se nace ciudadano o republicano
    /// según el hogar (y los personajes viejos sin alineación la reciben al entrar), se cuentan
    /// las muertes de renegados, ciudadanos y republicanos, el NPC convertidor (`NpcType 18`)
    /// perdona a los renegados por oro, `/RETIRAR` sin ejército vuelve renegado, no se puede
    /// atacar ni robar al propio bando y los requisitos para enlistarse son los de V0.9. El VB6:
    /// nadie tiene alineación y nada de eso funciona (REFERENCIA-IMPERIUM §3.1-3.2).
    pub alineacion: bool,
    /// `/DUELO` y `/DEATH` usan salas propias (`mapa_duelo`, `mapa_death`) en vez de Ullathorpe
    /// (D-095): se entra desde cualquier zona segura, el chequeo de cárcel usa `Prision.map`, al
    /// morir en el deathmatch se sale del modo y al desconectarse se guarda la posición de
    /// origen. El VB6 usa el mapa 1 para todo (`MapaDuelo = MapaDeath = 1`, Declares.bas:32-33).
    pub arenas_duelo: bool,
    /// Mapa de la sala de duelos con `arenas_duelo` (centro en 50, 50).
    pub mapa_duelo: i16,
    /// Mapa de la sala de deathmatch con `arenas_duelo` (centro en 50, 50).
    pub mapa_death: i16,
    /// `/APOSTAR` atiende al Timbero de los datos (`NpcType = 12`) y no a los piratas
    /// (`NpcType = 7`) (D-096). El VB6 compara con `eNPCType.Timbero = 7` (Protocol.bas:6094).
    pub timbero_apuestas: bool,
    /// Errores de `ModFacciones.bas` (D-097): la Milicia da a enanos y gnomos la ropa 1589 (no la
    /// 1587 imperial), `RecompensaMilicia` usa `matadosMilicia`, `RecompensaCaos` suma las
    /// muertes de sus enemigos y las clases sin `Case` reciben la ropa del Mercenario.
    pub corregir_facciones: bool,
    /// Al dejar de ser newbie dentro de un mapa `Restringir=NEWBIE` se va a la ciudad de hogar
    /// (la de la facción si el hogar no sirve, D-089) y no siempre a Nix (D-098;
    /// InvUsuario.bas:112-119, Modulo_UsUaRiOs.bas:612-617).
    pub newbie_a_su_ciudad: bool,
    /// `/HOGAR` muerto y sin un sacerdote seleccionado lleva al sacerdote de la ciudad de hogar,
    /// como `RegresarHogar` de V0.9 (D-099). Con un sacerdote seleccionado sigue eligiendo hogar
    /// (D-074).
    pub hogar_muerto_regresa: bool,
    /// D-380: la runa (vivo) deja en el medio de la ciudad de hogar y no en el punto de
    /// Ciudades.Dat (el VB6: Nix 40, 87, abajo del mapa): `CentroX`/`CentroY` de la ciudad si
    /// los tiene, si no el lugar libre al aire libre más cercano a (50, 50) unido caminando al
    /// punto de la ciudad. Pedido del dueño del juego.
    pub runa_centro_ciudad: bool,
    /// Equitación sube al caminar montado y Navegación al navegar (D-100). En el VB6 ninguna de
    /// las dos sube por uso.
    pub skills_montar_navegar: bool,
    /// Hechizos `Tipo = 7` ("Materializar: Comida/Bebida", 55 y 60): crean el objeto
    /// `IndiceDeItem` en la baldosa elegida (D-101). El VB6 no los atiende.
    pub hechizo_materializar: bool,
    /// La Veterinaria (`NpcType = 11`) cura con doble clic a las mascotas del usuario (D-102).
    /// El VB6 no hace nada.
    pub veterinaria_cura: bool,
    /// Morir en una ciudad segura para el muerto (D-075) no tira el inventario, como el
    /// `MapInfo.Pk = False` de V0.9 (D-103). El VB6 tira todo salvo en arenas.
    pub sin_drop_en_ciudad_propia: bool,
    /// Pasajes: el pirata se reconoce por `NpcType = 7` y tiene que estar en el mapa `Desde` del
    /// pasaje (D-104). El VB6 mira el nombre ("Pirata") y acepta cualquier pasaje.
    pub pasajes_validar_puerto: bool,
    /// Guardias defensores en las ciudades por facción (D-120, sólo con `ciudades_faccion`):
    /// descubren al intruso en su área de visión, avisan a los guardias cercanos (hasta
    /// `MaxGuardias` por intruso), lo persiguen sin alejarse de su puesto más que `Correa`,
    /// tiran hechizos cada `IntervaloHechizo` y después vuelven al puesto; no atacan a newbies,
    /// muertos ni GMs (`[DEFENSA]` de CiudadesFaccion.dat). El VB6: el guardia pega sólo al que
    /// tiene al lado y únicamente los de `Movement` 2 y 5 persiguen (los de la Milicia y del
    /// Caos, `Movement` 11 y 12, no se mueven ni tiran hechizos) y nunca vuelven a su lugar.
    pub guardias_defensores: bool,
    /// D-141: un NPC hostil (`Hostile=1`) nunca hace de sacerdote, y el `/CURAR` del resucitador
    /// newbie (`NpcType = 9`) sólo cura a newbies, como su resurrección. El VB6 cura a cualquiera
    /// con un `NpcType = 9`, y en los datos de CoverAO lo tienen los demonios 543, 572 y 596.
    pub sacerdotes_no_hostiles: bool,
    /// D-142: bardos y druidas resucitan sin instrumento, como V0.9 (modHechizos.bas:1015-1040),
    /// y el laúd y la flauta mágicos son el "Laúd" 469 y la "Flauta" 540 del `obj.dat` de CoverAO
    /// (llevados en el inventario: son instrumentos, no anillos). El VB6 exige equipar el 696 y
    /// el 208, que acá son una puerta y nada (Declares.bas:163-165).
    pub instrumentos_v09: bool,
    /// D-143: las clases prohibidas de los objetos se leen como en CoverAO V0.9
    /// (`ObjData::clase_prohibida_v09`: `CAZARECOMPENSAS` = Gladiador, `DRAKKAR` = Mercenario,
    /// sin cortar en el primer `CPn` que falta, `CP=Clase` = sólo esa clase). Con el VB6
    /// gladiadores y mercenarios usaban todo y cualquiera aprendía los pergaminos de clase.
    pub clases_prohibidas_v09: bool,
    /// D-144: susurrar a algo que no es un usuario (un NPC) responde "Usuario inexistente." en
    /// vez de cortar la conexión (el VB6 hace `UserList(0)` ⇒ error 9 ⇒ `CloseSocket`).
    pub susurro_sin_destino: bool,
    /// D-145: efectos de hechizos de los datos de CoverAO que el VB6 no lee: área
    /// (`HechizoDeArea`/`AreaEfecto`), `Sanacion`, `Resucita`, `Metamorfosis`, `Desencantar` y
    /// `ResucitaFamiliar` (V0.9 modHechizos.bas e InmortalAO, ver MIGRATION_LOG).
    pub hechizos_v09: bool,
    /// D-146: la `ResistenciaMagica` de los objetos equipados (casco, escudo, armadura, anillo y
    /// montura) se resta del daño de los hechizos, como V0.9; la skill Resistencia Mágica sube al
    /// recibir un hechizo (V0.9) y quita `(skill + 1) / 4` % del daño (Imperium Clásico).
    pub resistencia_magica: bool,
    /// D-161: las herramientas se reconocen también por la clave `Herramienta=` de `obj.dat`
    /// (1 hacha, 2 piquete, 3 caña, 4 red, 5 martillo, 6 serrucho, 7 tijeras, 8 olla,
    /// 9 costurero), así el dueño crea herramientas nuevas con el editor de datos. El VB6 sólo
    /// conoce los números fijos de `Declares.bas` (hacha 127, piquete 187, `CAÑA_PESCA` 138,
    /// `RED_PESCA` 543, martillo 389, serrucho 198), que siguen valiendo sin la clave.
    pub herramientas_por_propiedad: bool,
    /// D-162..D-164: los oficios de CoverAO V0.9 que el VB6 no tiene: Botánica (juntar raíces de
    /// los árboles con las Tijeras 885), Alquimia (pociones de `ObjDruida.dat` con la Olla 887
    /// y raíces) y Sastrería (ropa de `ObjSastre.dat` con el Costurero 886 y pieles). Las listas
    /// van sólo al cliente nuevo (`PaqueteExtra::RecetasOficio`); el pedido de fabricar llega
    /// por `CraftCarpenter` con el objeto de la receta.
    pub alquimia_sastreria: bool,
    /// D-165: armas arrojadizas (`SubTipo=5`: dagas arrojadizas, shuriken, jabalinas,
    /// hachas arrojadizas): con doble clic se apunta como con el arco y se lanza una del montón
    /// equipado, con la skill Armas Arrojadizas (V0.9 `HandleWorkLeftClick`
    /// `Case eSkill.ArmasArrojadizas`). Cuerpo a cuerpo no se usan. El VB6 las trata como un arma
    /// común y la skill no sirve para nada.
    pub arrojadizas: bool,
    /// D-251: `EfectoMagico`/`CuantoAumento`/`QueSkill`/`QueAtributo` de `obj.dat` como V0.9
    /// (`InvUsuario.bas` `EquiparInvItem`/`Desequipar`, `SistemaCombate.bas` `CalcularDaño`,
    /// `modHechizos.bas`): el anillo equipado suma a una skill (3) o a un atributo (2), golpea
    /// más fuerte a los NPC (6) o no dice las palabras mágicas (16); el arma con `DañoMagico`
    /// (14) suma al daño de los hechizos. El VB6 no lee esas claves.
    pub efecto_magico: bool,
    /// D-250: hechizo 53 "Portal planar" (`Tipo=5`, V0.9 `HechizoCreateTelep` y
    /// `PasarSegundotelep`): a los 5 s abre en la baldosa elegida un portal (objeto 672) a
    /// `TeleportMap/X/Y` del hechizo (Intermundia) que dura hasta los 15 s.
    pub portal_planar: bool,
    /// D-252: montar y navegar como V0.9 (`DoEquita`, `DoNavega`): la montura pide su `MinSkill`
    /// de Equitación, no se monta en un dungeon (zona `DUNGEON`) ni en `Trigger >= 20` (con
    /// aviso), subir al barco baja de la montura, y montar o subir al barco te vuelve visible.
    /// D-264: montado no se ve el arma y al bajar vuelven escudo, arma y casco.
    pub montar_navegar_v09: bool,
    /// D-175: `/GLOBAL` (chat global, pestaña "Global" del cliente nuevo) y `/FMSG` (chat de
    /// tu ejército), con nivel mínimo, intervalo anti-spam y `/MUTEGLOBAL` / `/ACTIVARGLOBAL`
    /// para los GMs. El VB6 no tiene chat global para jugadores.
    pub chat_global: bool,
    /// D-176: `/TRANSFERIR nick cantidad` frente al banquero pasa oro del banco propio al banco
    /// de otro personaje, conectado o no (V0.9 `HandleTransferGOLD`). El VB6 no lo tiene.
    pub transferir_oro: bool,
    /// D-177: correo de CoverAO V0.9 (`mod_Correos.bas`): los buzones abren la bandeja del
    /// cliente nuevo, se mandan cartas con un objeto y oro aunque el destinatario no esté, y se
    /// avisa al entrar. El VB6 sólo abre una ventana que no hace nada.
    pub correo: bool,
    /// D-178: `/RETAR nick [oro]`: duelo 1 contra 1 aceptado por los dos en la sala de duelos
    /// (D-095), con apuesta opcional. El VB6 no lo tiene.
    pub retos: bool,
    /// D-179: el Subastador (`NpcType = 16`) atiende `/SUBASTAR` y `/OFERTAR`; los objetos y el
    /// oro se entregan por correo. El VB6 no hace nada con el NPC.
    pub subastas: bool,
    /// D-445 (P-16): casa de subastas con muchos lotes a la vez (con `subastas` y `correo`):
    /// ventana del cliente nuevo al hacer clic en el Subastador, precio inicial, "comprar ya",
    /// duración a elección con comisión, vencimiento que devuelve el objeto y todo guardado en
    /// `Subastas/casa.txt`. Sin la opción queda la subasta única de D-179.
    pub casa_subastas: bool,
    /// D-530 (P-139): clanes con roles y permisos, oro, bóveda, registro, mejoras y sede
    /// (`clanes_mundo.rs`; números en `Dat/Clanes.dat`), con ventana en el cliente nuevo y un
    /// Maestre de Clanes (`NpcType=17`). Sin la opción, los clanes del VB6.
    pub clanes_con_roles: bool,
    /// D-612 (P-286): a un clan sólo lo funda y sólo entra el que está en un ejército (Armada Real,
    /// Milicia o Caos), y todos tienen que ser del mismo. El que todavía no tiene nivel para enlistarse
    /// entra si es de ese bando (D-665). Los que ya existían sin ejército siguen con
    /// su gente y sus cosas, pero no suman a nadie hasta que el líder los pasa (`CLAN EJERCITO`).
    /// Necesita `clanes_con_roles`.
    pub clanes_de_faccion: bool,
    /// D-651: nivel para enlistarse en la Sagrada Orden y en la Milicia. El VB6 pide 25; el Caos, siempre 40.
    pub nivel_enlistarse: u8,
    /// D-448: sonidos con número de más de 255 (`cliente-editado/WAV/<n>.wav`, `WAV=` de
    /// `Hechizos.dat` y `SND` de `NPCs.dat`): al cliente nuevo (saludo 12 o más) se le mandan
    /// con `PaqueteExtra::SonidoExt`; al VB6 y a clientes nuevos más viejos, el sonido original
    /// que reemplazan (`sonidos::respaldo`) con `PlayWave`. Sin la opción todos reciben el de
    /// respaldo.
    pub sonidos_ext: bool,
    /// D-597 (P-257): los hechizos se le avisan al cliente nuevo (saludo 39 o más) con `PaqueteExtra::Conjuro`, para que
    /// cada uno tenga su efecto. Sin la opción, todos reciben el FX y la partícula del VB6.
    pub conjuros: bool,
    /// D-454 (P-89): al cliente nuevo (saludo 13 o más) se le manda `PaqueteExtra::EstadoNpc`
    /// con cuánto le queda paralizada o inmovilizada a cada criatura que ve, para que dibuje
    /// la cuenta regresiva. El VB6 no recibe nada nuevo.
    pub timers_paralisis: bool,
    /// D-190..D-193: misiones de `Dat/Quests.dat` (matar criaturas, traer objetos, hablar con
    /// un NPC; premio en oro, experiencia y objetos) con los gobernadores (`NpcType = 13`), la
    /// ventana del cliente nuevo y el avance guardado en el charfile (`[QUESTS]`). El VB6 no
    /// tiene misiones.
    pub quests: bool,
    /// D-562: tutorial guiado para los personajes nuevos.
    pub tutorial: bool,
    /// D-350..D-355: familiar por clase como en Expansiones (mago, druida y cazador): hechizo
    /// "Llamado al familiar" con 3 s de casteo, sube de nivel con su EXP (hasta 550 de vida en
    /// el 50), panel del cliente nuevo, canal MASCOTA, la Veterinaria lo cura y lo revive y se
    /// guarda en `[FAMILIAR]` del charfile. El VB6 no tiene familiares.
    pub familiares: bool,
    /// D-195..D-197: torneos 1 contra 1 por eliminación en la sala de duelos (D-095):
    /// `/TORNEO` para los GMs, `/PARTICIPAR`, rondas, premio y anuncios en el chat global. El
    /// VB6 sólo tiene un `modTorneo.bas` que nadie llama.
    pub torneos: bool,
    /// D-196: cada cuántos minutos se abre solo un torneo (0 = sólo los de los GMs).
    pub torneo_cada_minutos: i32,
    /// D-205: lista de amigos de V0.9 (`/AMIGOS`, `/ADDAMIGO`, `/DELAMIGO`, `/AMSG`): pedido y
    /// aceptación, aviso cuando un amigo entra o sale, panel del cliente nuevo. El VB6 no la tiene.
    pub amigos: bool,
    /// D-206: casamiento de V0.9 (`/CASAR` frente a un sacerdote, `/ACEPTO`, `/DIVORCIO`); no se
    /// puede atacar a la pareja. El VB6 no lo tiene.
    pub casamiento: bool,
    /// D-207: el cliente nuevo borra personajes desde la pantalla de cuenta (nombre y
    /// contraseña de la cuenta); el charfile se mueve a `Borrados/`. El VB6 no lo hace.
    pub borrar_personaje: bool,
    /// D-208: recuperar la contraseña con la respuesta secreta de la cuenta, desde la pantalla
    /// de entrada del cliente nuevo. El VB6 guarda la respuesta pero nunca la usa.
    pub recuperar_cuenta: bool,
    /// D-210: el cliente nuevo recibe el oro depositado al abrir la bóveda y cada vez que
    /// cambia (`PaqueteExtra::OroBanco`). El VB6 sólo lo dice el banquero.
    pub oro_boveda: bool,
    /// D-230: al entrar con el 3x3 lleno se busca la casilla libre más cercana (radio creciente)
    /// en vez de expulsar al que está parado ahí (R-103, TCP.bas:980-1029).
    pub entrada_sin_expulsar: bool,
    /// D-231: el que pidió entrar a una party recibe el motivo cuando no lo pueden aceptar
    /// (facción, distancia, party llena), y si su bando no es compatible se le avisa al pedir.
    /// El VB6 sólo se lo dice al líder.
    pub party_aviso_rechazo: bool,
    /// D-236: arma inicial por clase como CoverAO V0.9 (`Dat/NACIMIENTO.ini`). El VB6 le da a
    /// todos el "Martillo de Piedra (Newbies)" (574).
    pub arma_inicial_por_clase: bool,
    /// D-618: el personaje nuevo empieza con más pociones, el Paladín con maná y su primer hechizo, y la barca se gana
    /// con la tarea que enseña a trabajar. El VB6 da 100 pociones de cada una, al Paladín nada y la barca de regalo.
    pub comienzo_con_mas: bool,
    /// D-619: el chat dice en dorado cuánto oro se agarró del piso. El VB6 sólo cambia el número.
    pub aviso_oro: bool,
    /// D-621: la criatura va contra el primero que le pegó hasta que lo pierde de vista ([`crate::foco`]). En el VB6 cambia
    /// con cada golpe.
    pub foco_al_primero: bool,
    /// D-622: el oro de las criaturas va directo al que la mató, o repartido entre su grupo. El VB6 lo tira al piso.
    pub oro_al_bolsillo: bool,
    /// D-623: el sacerdote cura con efecto y sonido, y cada tanto. En el VB6 cura sin aviso las veces que uno quiera.
    pub sacerdote_con_espera: bool,
    /// D-624: el clic sobre un portal o una salida dice a qué mapa lleva.
    pub clic_en_portal: bool,
    /// D-625: a un mercader se le acaba lo que vendía de a más de uno y vuelve a tener 9999. En el VB6 la casilla queda vacía
    /// hasta que se le acaba todo.
    pub mercaderes_reponen: bool,
    /// D-260 (REFERENCIA-IMPERIUM #6, `PuedeAyudar` de V0.9 e InmortalAO): con `alineacion`, los
    /// hechizos de ayuda (curar, remover parálisis, resucitar, subir atributos...) sólo se tiran
    /// sobre el propio bando fuera de las zonas de pelea: ciudadano o Armada ayuda sólo a
    /// ciudadanos o Armada, republicano o Milicia sólo a republicanos o Milicia; renegados y
    /// Caos ayudan a cualquiera. El VB6 sólo frena a la Armada que ayuda a criminales.
    pub ayuda_por_bando: bool,
    /// D-261 (AUDITORIA-3 fila 15): `SubeTipo`/`MinDef`/`MaxDef` de `Hechizos.dat` (82 "Intimidar
    /// al espíritu" -20, 83 "Cobijo seguro de Leomundo" +40) dan defensa temporal que se resta
    /// (o se suma) al daño físico recibido, como el "aura" (`eMinDef`/`dMinDef`) de InmortalAO.
    /// El VB6 no lee esas claves.
    pub hechizo_defensa: bool,
    /// D-267 (REFERENCIA-IMPERIUM #40): el Cazarecompensas (`NpcType = 10`) atiende `/BUSCADOS`
    /// y `/OFRECER nick cantidad`; quien mata al buscado fuera de una arena cobra la recompensa
    /// en su bóveda (`Buscados.dat`). El VB6 no hace nada con el NPC.
    pub buscados: bool,
    /// D-268: las armaduras de facción (`Real`/`Caos`/`Milicia`) se compran en los intendentes
    /// de cada ejército sólo siendo del ejército (1ª Jerarquía) y con el rango de la 2ª (6 en
    /// Armada y Caos, 4 en la Milicia); ninguna se vende a un NPC. El VB6 sólo las regala.
    pub armaduras_faccion_venta: bool,
    /// D-280: golpe y hechizo no se saltean el intervalo del otro: pegar pide el intervalo de golpe y
    /// el combo (`IntervaloMagiaGolpe`, 400 ms de V0.9 si el `Server.ini` trae 0) desde el último
    /// hechizo; lanzar, el de hechizos y el combo desde el último golpe. El VB6 deja que el combo
    /// pise el intervalo propio y, con los combos en 0, golpe y hechizo se encadenaban sin espera.
    pub combo_estricto: bool,
    /// D-281: se puede pelear contra los guardias de una ciudad de facción enemiga sin sacarse el
    /// seguro ni volverse criminal (es guerra), y un guardia de facción muerto por un jugador
    /// reaparece en su puesto a los `GUARDIA_REAPARECE_MS` (no al instante) con aviso al mapa.
    /// El VB6 pide `/SEG` y vuelve criminal a cualquiera que ataque un `GuardiaReal`, y el guardia
    /// reaparecía en el acto.
    pub guardias_matables: bool,
    /// D-282: invasiones de ciudades: cada tanto una horda de criaturas aparece en una ciudad de
    /// facción con aviso a todos; guardias y jugadores la defienden y al final se anuncia el
    /// resultado. Ni el VB6 ni V0.9 tienen invasiones.
    pub invasiones: bool,
    /// D-283: llegar a tierra (pasaje, teleport, /TELEP...) siempre termina la navegación y llegar
    /// al agua con un barco en el inventario navega; el personaje se guarda con su cuerpo, arma,
    /// escudo y casco reales (no el barco) y al entrar en tierra no queda navegando. El VB6 dejaba
    /// al jugador en el muelle con el barco "puesto" y guardaba el cuerpo del barco con su cabeza.
    pub barco_consistente: bool,
    /// D-634: cada embarcación se ve como es. El VB6 muestra la Barca al subir a cualquiera.
    pub barcas_propias: bool,
    /// D-284: caminar de tierra al agua con un barco en el inventario (y la skill) sube al barco, y
    /// navegando, caminar hacia tierra baja. El VB6 obliga a usar el barco a mano.
    pub navegacion_automatica: bool,
    /// D-285: control de velocidad de caminata en el servidor: no más de un paso cada
    /// `PASO_MINIMO_MS` en promedio (con ráfagas de `PASOS_RAFAGA`), un 30 % más rápido montado
    /// (el cliente V0.9 camina un 20 % más rápido montado). Los GMs no se controlan. El VB6 no
    /// controla la velocidad.
    pub control_velocidad: bool,
    /// D-417: `/VELOCIDAD x` (y `/MOD nick VELOCIDAD x`) para el staff: multiplica la velocidad
    /// de caminata del GM en el cliente nuevo (0,5 a 4) para probar cosas. Sólo GMs; se vuelve a
    /// 1 al salir. El VB6 no lo tiene.
    pub velocidad_staff: bool,
    /// D-425: la runa se usa en cualquier ciudad (también las de otra facción) si no hubo
    /// combate en los últimos 10 s; fuera de las ciudades sigue sin funcionar (vivo).
    pub runa_cualquier_ciudad: bool,
    /// D-437: `/SALIR` sin espera en una zona segura para uno mismo.
    pub salir_directo_zona_segura: bool,
    /// D-452: no se puede cerrar una puerta con alguien parado en ella.
    pub puerta_no_cierra_ocupada: bool,
    /// D-556: el cuerpo y el arma que se ven son los del equipo puesto (al crear, al entrar y al
    /// resucitar), y lo que está en las ranuras de equipo se lleva puesto.
    pub vestir_con_equipo: bool,
    /// D-428: el skill Comercio sube 5 veces más seguido al comprar o vender.
    pub comercio_sube_rapido: bool,
    /// D-552: ver [`crate::skills_nivel`].
    pub skills_tope_nivel: bool,
    pub skills_al_ritmo_del_nivel: bool,
    pub navegacion_alcanzable: bool,
    /// D-426: invisibilidad arcana de los magos (`InvisibilidadArcana`): se lanza sola sobre uno
    /// mismo al elegirla (`AutoLanzar`), dura el doble y no se rompe al lanzar hechizos. La
    /// invisibilidad común se rompe al lanzar un hechizo y cualquiera al golpear o disparar
    /// (como el `UsuarioAtacaNpc` de V0.9). El VB6 no deja de ser invisible por atacar.
    pub invisibilidad_arcana: bool,
    /// D-427: el cliente nuevo acomoda el inventario y la bóveda arrastrando objetos
    /// ([`ao_protocol::PaqueteExtraCliente::MoverObjeto`]). El VB6 no lo tiene.
    pub mover_objetos: bool,
    /// D-439: el cliente nuevo (saludo ≥ 11) tiene 36 casillas de inventario (6×6). El `.exe`
    /// viejo sigue con 25; lo de las casillas 26..=36 se guarda como `Obj26..Obj36` y queda
    /// guardado (o pasa a las 25 si hay lugar) cuando entra con el viejo.
    pub inventario_6x6: bool,
    /// D-439: el cliente nuevo tiene ranuras de equipo fuera del inventario (arma, armadura,
    /// casco, escudo, barca, montura y runa, casillas 37..=43 de `Invent.Object`); se guardan
    /// en `[Equipo]` del charfile.
    pub ranuras_equipo: bool,
    /// D-286: montado, entrar a una baldosa techada (`Trigger >= 20`) o a un mapa `Zona=DUNGEON`
    /// baja de la montura, como `MoveUserChar` de V0.9. El VB6 deja andar montado bajo techo.
    pub desmontar_automatico: bool,
    /// D-330: el servidor no deja al cliente con otra posición o estado que el suyo durante la
    /// pelea. Un paso rechazado por parálisis contesta `PosUpdate` (el cliente ya movió el
    /// personaje si el `ParalizeOK` llegó después de mandar el paso); caminar descansando sólo
    /// deja de descansar, como meditando (los dos clientes no mueven el personaje descansando
    /// y el VB6 lo movía en el servidor: quedaban a una baldosa de distancia); sacar la parálisis
    /// (poción, muerte) también saca la inmovilización.
    pub combate_sincronizado: bool,
    /// D-340: errores del VB6 que cortan o arruinan la pelea. `UsuarioImpacto` con escudo y
    /// Defensa con escudos + Tácticas en 0 divide 0/0 (error 6: el golpe fallado se corta);
    /// con la opción no se tira el rechazo, como `NpcImpacto` (SistemaCombate.bas:193). El
    /// personaje nuevo nace con todas las stats en 0 (el VB6 deja el maná máximo, los golpes y
    /// las skills del que usó el slot antes, TCP.bas:386-401). Aprender el hechizo 36 avisa
    /// "No tenés espacio para más hechizos." en vez de echar con error 9 (modHechizos.bas:208).
    pub errores_combate: bool,
    /// D-341: los usos de objetos más rápidos que `IntervaloUserPuedeUsar` se ignoran sin
    /// echar al cliente nuevo (el VB6 echa al 20.º seguido, modNuevoTimer.bas:179). El
    /// cliente VB6 sigue con la expulsión.
    pub usar_sin_expulsar: bool,
    /// D-411 (regla del dueño): el golpe con nudillos puede paralizar (jugadores y NPCs) a
    /// cualquier clase, al Bardo con más probabilidad. Fórmula de V0.9
    /// (`GolpeParalizaUsuario`/`GolpeParalizaNPC`): `skill × 0,2 + nivel × 0,66` sobre 500
    /// (Bardo sobre 300).
    pub nudillos_paralizan: bool,
    /// D-594 (regla del dueño): el golpe entre jugadores hace más en la cabeza y menos en las piernas
    /// ([`crate::combate::porciento_por_parte`]).
    pub dano_por_parte: bool,
    /// D-595 (regla del dueño): el Guerrero y el Mercenario, con un arma de `Alcance=2`, le pegan al que está a dos
    /// casillas si adelante no hay nadie.
    pub armas_largas: bool,
    /// D-635: las hachas del Guerrero, el Mercenario y el Gladiador y la Flecha Eléctrica del Cazador (`GolpeEnArea` en
    /// `obj.dat`) alcanzan a las criaturas pegadas a la golpeada.
    pub golpe_en_area: bool,
    /// D-649: las flechas con `Envenena`, `Quema` o `Paraliza` en `obj.dat` hacen eso (`flechas.rs`).
    pub flechas_con_efecto: bool,
    /// D-637: `EsperaAreaMs` de `Hechizos.dat`, lo que hay que esperar entre dos hechizos que dañan en área.
    pub espera_hechizos_area: bool,
    /// D-575: la puñalada a un jugador suma entre un 70 y un 90 % del golpe, y no el 140 % (Asesino)
    /// o 150 % del VB6.
    pub apunalada_suave: bool,
    /// D-578: lo máximo que una criatura queda paralizada o inmovilizada, en milisegundos, y sin superponer
    /// una cosa con la otra. 0 = como el VB6 (190 s, y una pisa a la otra).
    pub paralisis_criaturas_ms: i32,
    /// D-523 (P-126, regla del dueño): hasta nivel 24 sólo ataca quien lleva 5 niveles o menos;
    /// la parálisis dura según la diferencia de nivel, tiene 5 s de pausa entre jugadores y se
    /// corta para las clases sin maná como en V0.9; matar a un rival da experiencia; boleadoras
    /// (`pelea_bajos.rs`).
    pub pelea_niveles_bajos: bool,
    /// D-524 (P-131/P-132, regla del dueño): los jefes no se paralizan, ven a los invisibles, no
    /// los frenan las orbes y atacan al que más daño les hizo (`jefes.rs`).
    pub jefes_para_grupos: bool,
    /// D-593 (P-258, regla del dueño): a un jefe los hechizos lo frenan 3 segundos, una vez por minuto. Apagado, nunca.
    pub jefes_se_paralizan: bool,
    /// D-593 (P-258, regla del dueño): la criatura inmovilizada no camina, pero lanza hechizos y pega a quien tenga al
    /// lado, mire donde mire. Apagado, sólo hacia donde mira (VB6).
    pub inmovilizada_se_defiende: bool,
    /// D-535 (P-155/P-156, pedido del dueño): jefes que llaman criaturas en la pelea, según
    /// `InvocaNpc=` de `NPCs.dat` (`invocadores.rs`). Necesita `jefes_para_grupos`.
    pub jefes_que_invocan: bool,
    /// D-536 (P-153, pedido del dueño): ataques de los jefes que se marcan en el piso, según
    /// `ZonaTipo=` de `NPCs.dat` (`zonas.rs`). Necesita `jefes_para_grupos`.
    pub jefes_ataques_zona: bool,
    /// D-537 (P-150 a P-152, pedido del dueño): criaturas comunes que guardan distancia, llaman a
    /// las suyas, escapan, se curan entre ellas o se sueltan de la parálisis (`astutas.rs`).
    pub criaturas_astutas: bool,
    /// D-655 (P-333, pedido del dueño): las criaturas buscan el camino hasta su objetivo, lo miran antes de pegarle y no pegan y
    /// caminan a la vez (`pasos.rs`). Sin esto, el `FindDirection` del VB6 con sus errores.
    pub caminan_bien: bool,
    /// D-540 (P-167 a P-170, pedido del dueño): trabajar gasta la energía de verdad y se descansa solo;
    /// un personaje trabajando por jugador; se corre la voz de las cargas grandes (`/TRABAJADORES`); ni
    /// pesca ni tala ni raíces en las ciudades (`trabajo_continuo.rs`).
    pub trabajo_continuo: bool,
    /// D-542 (P-174, pedido del dueño): en una ciudad propia o neutral, fabricar también usa los
    /// materiales de la bóveda (`materiales.rs`).
    pub fabricar_con_boveda: bool,
    /// D-501: los nudillos equipados siguen puestos al volver a entrar y no los hereda el
    /// siguiente personaje que usa el mismo slot (`NudiEqpSlot` no se guardaba ni se limpiaba).
    pub nudillos_guardados: bool,
    /// D-502: un pergamino cuyo hechizo pide más maná del que el personaje va a tener nunca no
    /// se aprende, y al comprarlo primero se avisa.
    pub avisar_hechizo_sin_mana: bool,
    /// D-511 y D-512: daño por clase sólo contra criaturas (`[MODDAÑOCRIATURAS]`) y manuales de
    /// caza de las clases sin magia.
    pub caza_por_clase: bool,
    /// D-503: apuntando a los pies de un enemigo, el hechizo o la flecha no se van contra uno
    /// mismo ni contra el fantasma que esté parado justo debajo.
    pub clic_al_blanco: bool,
    /// D-505: hacen efecto los anillos, orbes y amuletos que en V0.9 no hacían nada
    /// (regeneración, maná, veneno, fuego, parálisis, sombras, inhibición, experto…).
    pub efectos_anillos: bool,
    /// D-422: nadie queda en una baldosa bloqueada ni debajo de una criatura. El respawn en la
    /// posición original (`PosOrig=1`, invasiones) usa la legal más cercana si hay alguien
    /// parado ahí; un warp (Shift + click del staff, `/TELEP`, portales) a una baldosa
    /// bloqueada o fuera de los bordes termina en la libre más cercana; al entrar y cada
    /// segundo se corrige al que esté en una baldosa bloqueada o con una criatura encima. El
    /// VB6 ponía a la criatura encima del usuario y dejaba al staff caer en las paredes.
    pub posiciones_validas: bool,
    /// D-423: las criaturas que lanzan hechizos pelean como un usuario de su nivel: sobre todo
    /// hechizos de daño, a lo sumo un control (paralizar, inmovilizar, debilitar) cada 4
    /// lanzamientos y nunca sobre alguien ya paralizado o inmovilizado; no curan al usuario ni
    /// gastan el turno en hechizos sin efecto (si no les queda ninguno, pegan). Al staff se le
    /// muestra el hechizo de daño aunque no le saque vida. El VB6 elige al azar entre todos.
    pub hechizos_npc_variados: bool,
    /// D-416 (pedido del dueño): `/MOD <nick> ORO` acepta hasta `MAXORO` (90 millones) en vez
    /// de menos de 5 millones (Protocol.bas:7941); hay hechizos que cuestan 3 millones.
    pub mod_oro_hasta_maxoro: bool,
    /// D-429 (reporte del dueño, "la mascota no toma bien los objetivos"): el familiar ataca
    /// primero lo que ataca el dueño (antes que a lo que lo ataca a él), un hechizo de área
    /// deja como atacada la criatura elegida (no la última que tocó) y, al morir o sacarse un
    /// NPC, las mascotas que lo tenían de objetivo lo sueltan (si no, perseguían al NPC que
    /// reaparecía con el mismo índice). El VB6 no tiene familiares.
    pub familiar_sigue_objetivo: bool,
    /// D-430 (pedido del dueño): el llamado al familiar tarda 5 s (antes 3) y las demás
    /// invocaciones 3 s (antes instantáneas), no se encadenan, las criaturas invocadas duran 60
    /// s y, si matan una invocación o el familiar, hay que esperar 15 s para volver a invocar
    /// (`invocaciones.rs`). El VB6 invoca al instante y la invocación dura `IntervaloInvocacion`
    /// tics del timer del juego.
    pub invocaciones_con_tiempos: bool,
    /// D-627 (pedido del dueño): las habilidades de las clases guerreras (`habilidades.rs`): los hechizos con `EsperaMs`
    /// se usan sobre uno mismo, cuestan vida o energía y también los aprende el que no tiene maná. En el VB6 no hay.
    pub habilidades: bool,
    /// D-431 (reporte del dueño, "hay NPCs que se buggean y hitean 2 seguidos"): entre dos
    /// golpes o hechizos del mismo NPC pasa al menos `IntervaloNpcPuedeAtacar`, contado por NPC.
    /// En el VB6 `npcataca_Timer` habilita a todos a la vez: un NPC que pegó justo antes volvía
    /// a pegar en el tic siguiente de la IA.
    pub npc_golpe_sin_doble: bool,
    /// D-438: en la ventana del pirata (`NpcType = 7`) el cliente nuevo puede "Viajar ya": paga
    /// el pasaje y viaja en el momento sin que el pasaje pase por el inventario
    /// ([`ao_protocol::PaqueteExtraCliente::ViajarDirecto`]). El VB6 sólo vende el pasaje.
    pub pasaje_viaje_directo: bool,
    /// D-440: armas y báculos cazadores (`MataFamilia=`/`MultiplicadorFamilia=` en obj.dat)
    /// multiplican el golpe y el daño de los hechizos contra los NPCs de esa familia
    /// (`Familia=` en NPCs.dat); la Espada Mata Dragones deja la regla del VB6 (1 de daño a
    /// todo lo que no es `NpcType=6`, `CalcularDaño`) y pasa a ser una más de ellas.
    pub armas_contra_familias: bool,
    /// D-441: un NPC comerciante con más de 25 objetos en NPCs.dat vende hasta 50 (un solo
    /// herrero, sastre y carpintero por ciudad con toda la escalera de equipo). El VB6 corta
    /// la carga con error 9 si pasa de 25 (`OpenNPC`, `CargarInvent`); su cliente ya tenía 50.
    pub tiendas_de_50: bool,
    /// D-450: nivel máximo 60. Del 51 al 60 no se gana vida, maná, energía, golpe ni
    /// skillpoints y las fórmulas cuentan el nivel como 50 (`World::nivel_formulas`); en PvP el
    /// de más nivel pega `ventaja_nivel_pct` % más y recibe ese % menos por nivel de diferencia
    /// por encima del 50, con tope `ventaja_nivel_tope` %. El VB6 topea en 50.
    pub nivel_maximo_60: bool,
    /// D-450: % por nivel de la ventaja PvP (con `nivel_maximo_60`).
    pub ventaja_nivel_pct: i16,
    /// D-450: tope en % de la ventaja PvP (con `nivel_maximo_60`).
    pub ventaja_nivel_tope: i16,
    /// D-484: carpeta de guardado del battle, para no repetir nombres entre cuentas.
    pub nombres_battle: Option<std::path::PathBuf>,
}

impl Default for GameOptions {
    fn default() -> Self {
        Self {
            beta_packet: true,
            login_estricto: false,
            claves_con_hash: false,
            limite_intentos_entrada: false,
            codigo_por_mail: false,
            cuenta_web: false,
            cuentas_de_ejemplo: true,
            max_personajes_cuenta: 0,
            premium: false,
            premium_tope_diario: 0,
            cofres: false,
            cofres_solo_regalo: true,
            mercado: false,
            mercado_comision: 30,
            mercado_por_cuenta: 10,
            mercado_personajes: false,
            mercado_comision_personaje: 150,
            mercado_nivel_personaje: 25,
            mercado_reventa_dias: 30,
            mercado_espera_dias: 0,
            mercado_freno_dias: 7,
            mercado_prueba: true,
            corregir_fuga_numusers: false,
            corregir_overflow_criminal: false,
            utc_offset_secs: 0,
            limite_conexiones_ip: true,
            cliente_sin_hogar: false,
            cuenta_diferida_al_salir: false,
            corregir_nombre_mapa: false,
            vida_minima_por_nivel: 0,
            runa_muerto: false,
            pocion_violeta_cura_veneno: false,
            hogar_sacerdote: false,
            ciudades_faccion: false,
            constitucion_minima_vida: 0,
            corregir_resucitar: false,
            validar_atributos_creacion: false,
            drop_probabilidad_por_objeto: false,
            distribucion_vida_013: false,
            pocion_anti_estupidez: false,
            tope_pociones_atributo: false,
            tope_hechizos_atributo: false,
            oro_npc_sin_usuario_al_piso: false,
            facciones_013: false,
            ignorar_fin_comercio_sin_comercio: false,
            sacerdotes_faccion: false,
            comerciantes_faccion: false,
            pasajes_faccion: false,
            armas_dos_manos: false,
            rangos_faccion_v2: false,
            hogar_por_faccion: false,
            contrasena_respeta_mayusculas: false,
            desembarcar_en_costa: false,
            montar_en_tierra: false,
            cana_de_pesca: false,
            yacimientos_por_mineral: false,
            pozos: false,
            avisos_trabajo: false,
            recetas_validas: false,
            posiciones_party: false,
            grupo_simple: false,
            colores_npc: false,
            alineacion: false,
            arenas_duelo: false,
            mapa_duelo: 1,
            mapa_death: 1,
            timbero_apuestas: false,
            corregir_facciones: false,
            newbie_a_su_ciudad: false,
            hogar_muerto_regresa: false,
            runa_centro_ciudad: false,
            skills_montar_navegar: false,
            hechizo_materializar: false,
            veterinaria_cura: false,
            sin_drop_en_ciudad_propia: false,
            pasajes_validar_puerto: false,
            guardias_defensores: false,
            sacerdotes_no_hostiles: false,
            instrumentos_v09: false,
            clases_prohibidas_v09: false,
            susurro_sin_destino: false,
            hechizos_v09: false,
            resistencia_magica: false,
            herramientas_por_propiedad: false,
            alquimia_sastreria: false,
            arrojadizas: false,
            efecto_magico: false,
            portal_planar: false,
            montar_navegar_v09: false,
            chat_global: false,
            transferir_oro: false,
            correo: false,
            retos: false,
            subastas: false,
            casa_subastas: false,
            clanes_con_roles: false,
            clanes_de_faccion: false,
            nivel_enlistarse: 25,
            sonidos_ext: false,
            conjuros: false,
            timers_paralisis: false,
            quests: false,
            tutorial: false,
            familiares: false,
            torneos: false,
            torneo_cada_minutos: 0,
            amigos: false,
            casamiento: false,
            borrar_personaje: false,
            recuperar_cuenta: false,
            oro_boveda: false,
            entrada_sin_expulsar: false,
            party_aviso_rechazo: false,
            arma_inicial_por_clase: false,
            comienzo_con_mas: false,
            aviso_oro: false,
            foco_al_primero: false,
            oro_al_bolsillo: false,
            sacerdote_con_espera: false,
            clic_en_portal: false,
            mercaderes_reponen: false,
            ayuda_por_bando: false,
            hechizo_defensa: false,
            buscados: false,
            armaduras_faccion_venta: false,
            combo_estricto: false,
            guardias_matables: false,
            invasiones: false,
            barco_consistente: false,
            barcas_propias: false,
            navegacion_automatica: false,
            control_velocidad: false,
            velocidad_staff: false,
            runa_cualquier_ciudad: false,
            salir_directo_zona_segura: false,
            puerta_no_cierra_ocupada: false,
            vestir_con_equipo: false,
            comercio_sube_rapido: false,
            skills_tope_nivel: false,
            skills_al_ritmo_del_nivel: false,
            navegacion_alcanzable: false,
            invisibilidad_arcana: false,
            mover_objetos: false,
            inventario_6x6: false,
            ranuras_equipo: false,
            desmontar_automatico: false,
            combate_sincronizado: false,
            errores_combate: false,
            usar_sin_expulsar: false,
            nudillos_paralizan: false,
            dano_por_parte: false,
            armas_largas: false,
            golpe_en_area: false,
            flechas_con_efecto: false,
            espera_hechizos_area: false,
            apunalada_suave: false,
            paralisis_criaturas_ms: 0,
            pelea_niveles_bajos: false,
            jefes_para_grupos: false,
            jefes_se_paralizan: false,
            inmovilizada_se_defiende: false,
            jefes_que_invocan: false,
            jefes_ataques_zona: false,
            criaturas_astutas: false,
            caminan_bien: false,
            trabajo_continuo: false,
            fabricar_con_boveda: false,
            nudillos_guardados: false,
            avisar_hechizo_sin_mana: false,
            caza_por_clase: false,
            clic_al_blanco: false,
            efectos_anillos: false,
            posiciones_validas: false,
            hechizos_npc_variados: false,
            mod_oro_hasta_maxoro: false,
            familiar_sigue_objetivo: false,
            invocaciones_con_tiempos: false,
            habilidades: false,
            npc_golpe_sin_doble: false,
            pasaje_viaje_directo: false,
            armas_contra_familias: false,
            tiendas_de_50: false,
            nivel_maximo_60: false,
            ventaja_nivel_pct: 1,
            ventaja_nivel_tope: 10,
            nombres_battle: None,
        }
    }
}

/// `MinXBorder`... (General.bas:343).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Borders {
    pub min_x: i16,
    pub max_x: i16,
    pub min_y: i16,
    pub max_y: i16,
}

/// `XWindow`/`YWindow` (Declares.bas): 17 × 13.
pub const XWINDOW: i16 = 17;
pub const YWINDOW: i16 = 13;

/// Estado global.
pub struct World {
    pub paths: DataPaths,
    pub data: GameData,
    pub opts: GameOptions,
    /// Paneles de cuenta pendientes tras `/SALIR` (slot, conexión, cuenta), D-065.
    pub cuentas_diferidas: Vec<(i16, i32, String)>,
    /// D-649: los que se están quemando por una flecha, y el número del último.
    pub(crate) fuegos: Vec<crate::flechas::Fuego>,
    pub(crate) proximo_fuego: u32,
    /// D-549: la clave secreta X25519 del servidor para la entrada cifrada del cliente nuevo.
    /// `None`: no la ofrece.
    pub clave_servidor: Option<ao_protocol::sellado::Clave>,
    /// D-547, D-548: contraseñas con hash y límite de intentos.
    pub claves: crate::claves::Claves,
    /// D-561: los códigos por mail.
    pub codigos: crate::codigos::Codigos,
    /// D-564: la cuenta en la web.
    pub web: crate::cuenta_web::CuentaWeb,
    pub mercado: crate::mercado::Mercado,
    /// D-550: la tienda por créditos.
    pub premium: crate::premium::Premium,
    /// `UserList(1 To MaxUsers)`; el índice 0 no se usa.
    pub users: Vec<User>,
    /// `Npclist(1 To MAXNPCS)`; el índice 0 no se usa.
    pub npcs: Vec<Npc>,
    /// `CharList(1 To MAXCHARS)`.
    pub char_list: Vec<i16>,
    /// `ConnGroups(1 To NumMaps).UserEntrys` (índice 0 sin uso).
    pub conn_groups: Vec<Vec<i16>>,
    pub area_tables: AreaTables,
    pub borders: Borders,
    pub max_users: i16,
    pub last_user: i16,
    pub num_users: i32,
    pub last_npc: i16,
    pub num_npcs: i32,
    pub last_char: i16,
    pub num_chars: i32,
    pub record_usuarios: i32,
    pub lloviendo: bool,
    pub haciendo_bk: bool,
    pub en_pausa: bool,
    pub rng: VbRng,
    /// Bytes y cierres pendientes para la capa de red.
    pub outbox: Vec<NetCmd>,
    /// `BuscaSlotSock`: conexión → UserIndex.
    pub sock_slots: HashMap<i32, i16>,
    /// Reloj (`Date`/`Time`); reemplazable en tests.
    pub clock: Box<dyn Fn() -> VbDateTime + Send>,
    /// `GetTickCount` (ms); reemplazable en tests. Ver MIGRATION_LOG D-023.
    pub ticks: Box<dyn Fn() -> u32 + Send>,
    /// `pretorianosVivos` (praetorians.bas:57).
    pub pretorianos_vivos: i16,
    /// `CentinelaNPCIndex` (modCentinela.bas:41).
    pub centinela_npc_index: i16,
    /// `centinelaActivado` (modCentinela.bas:52). Arranca en False (no se lee de Server.ini).
    pub centinela_activado: bool,
    /// `Centinela As tCentinela` (modCentinela.bas:54).
    pub centinela: crate::centinela::Centinela,
    /// `Ayuda As New cCola` (Declares.bas:1523): pedidos de ayuda a GMs.
    pub ayuda: crate::ayuda::Cola,
    /// `Apuestas As tAPuestas` (Admin.bas:45).
    pub apuestas: crate::usercmds::Apuestas,
    /// `ConsultaPopular As New ConsultasPopulares` (Declares.bas:1524).
    pub consulta: crate::usercmds::ConsultaPopular,
    /// `IpTables` de SecurityIp.bas (tabla `IP_INTERVALOS`): IP → último `GetTickCount`.
    pub ip_intervalos: HashMap<String, i64>,
    /// `tInicioServer` (General.bas:489).
    pub t_inicio_server: i32,
    /// `Static centinelSecs As Byte` de `Auditoria_Timer` (frmMain.frm:342).
    pub centinel_secs: u8,
    /// `TmpArray` de PathFinding.bas (persiste entre búsquedas, R-042).
    pub pf_table: crate::pathfinding::PfTable,
    /// `TrashCollector` (Declares.bas:43): fogatas a borrar en `LimpiarMundo`.
    pub trash_collector: Vec<ao_data::maps::WorldPos>,
    /// `Parties(1 To MAX_PARTIES) As clsParty` (Declares.bas:1510); índice 0 sin uso.
    pub parties: Vec<Option<crate::party::Party>>,
    /// Variables `Static` de `AutoSave_Timer`.
    pub auto_save: crate::worldsave::AutoSaveState,
    /// `guilds(1 To CANTIDADDECLANES)` de modGuilds: `guilds[gi - 1]`.
    pub guilds: Vec<crate::clan::Clan>,
    /// Estado de los comandos de GM 176-238 (`DeNoche`, pedido de apagado, ...).
    pub gmb: crate::gm_b::GmBState,
    /// D-145: durante un hechizo de área ya se dijeron las palabras mágicas (no se repiten por
    /// cada objetivo).
    pub palabras_dichas: bool,
    /// D-430: se está terminando una invocación con tiempo (se tira de verdad).
    pub terminando_invocacion: bool,
    /// D-627: lo que les falta a los que salieron para volver a usar cada habilidad, por nombre en mayúsculas.
    pub esperas_habilidad: std::collections::HashMap<String, crate::habilidades::Esperas>,
    /// D-250: portales planares en curso.
    pub portales: Vec<crate::hechizos_portal::Portal>,
    /// D-175..D-179: chat global, retos y subasta en curso.
    pub sociales: crate::sociales::EstadoMundo,
    /// D-531: el chat de voz, si está prendido.
    pub voz: Option<crate::voz::EstadoVoz>,
    /// D-195: el torneo en curso y cuándo se abre el próximo automático.
    pub torneos: crate::torneos::EstadoTorneos,
    /// D-205..D-208: amigos, casamientos e intentos de recuperar cuentas.
    pub vinculos: crate::vinculos::EstadoVinculos,
    /// D-281/D-282: guardias por reaparecer e invasión en curso.
    pub invasiones: crate::invasiones::EstadoInvasiones,
    /// D-646: a qué casillas se puede llegar.
    pub(crate) alcance: crate::alcance::Alcance,
    /// D-536: zonas marcadas por los jefes, el último número usado y el reloj del veneno.
    pub zonas: Vec<crate::zonas::Zona>,
    pub(crate) zona_id: i16,
    pub(crate) veneno_fuerte_tic: i32,
    /// D-523: (matador, víctima, hora) de las muertes que ya dieron experiencia.
    pub muertes_pagas: Vec<(String, String, i64)>,
    /// D-482: `Some` sólo en el proceso del modo Battlemap (`[battle] activo = true`).
    pub battle: Option<Box<crate::battle::Battle>>,
}

impl World {
    /// Construye el mundo a partir de los datos cargados (fin de `Main`).
    pub fn new(paths: DataPaths, data: GameData, opts: GameOptions) -> Self {
        let max_users = data.server_ini.max_users.max(1);
        let num_maps = data.num_maps.max(0) as usize;
        let offset = opts.utc_offset_secs;
        let mut w = Self {
            paths,
            data,
            opts,
            cuentas_diferidas: Vec::new(),
            fuegos: Vec::new(),
            proximo_fuego: 0,
            clave_servidor: None,
            claves: Default::default(),
            codigos: Default::default(),
            web: Default::default(),
            mercado: Default::default(),
            premium: Default::default(),
            users: (0..=max_users as usize).map(|_| User::default()).collect(),
            npcs: (0..=MAXNPCS as usize).map(|_| Npc::default()).collect(),
            char_list: vec![0; MAXCHARS as usize + 1],
            conn_groups: vec![Vec::new(); num_maps + 1],
            area_tables: AreaTables::default(),
            borders: Borders {
                min_x: 1 + XWINDOW / 2,
                max_x: 100 - XWINDOW / 2,
                min_y: 1 + YWINDOW / 2,
                max_y: 100 - YWINDOW / 2,
            },
            max_users,
            last_user: 0,
            num_users: 0,
            last_npc: 0,
            num_npcs: 0,
            last_char: 0,
            num_chars: 0,
            record_usuarios: 0,
            lloviendo: false,
            haciendo_bk: false,
            en_pausa: false,
            rng: VbRng::new(),
            outbox: Vec::new(),
            sock_slots: HashMap::new(),
            clock: Box::new(move || {
                let secs = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs() as i64)
                    .unwrap_or(0);
                VbDateTime::from_unix(secs, offset)
            }),
            ticks: {
                let start = std::time::Instant::now();
                Box::new(move || {
                    let ms = start.elapsed().as_millis() as u64 + TICK_BASE_MS;
                    ms as u32
                })
            },
            pretorianos_vivos: 0,
            centinela_npc_index: 0,
            centinela_activado: false,
            centinela: Default::default(),
            centinel_secs: 0,
            ayuda: Default::default(),
            apuestas: Default::default(),
            consulta: Default::default(),
            t_inicio_server: 0,
            ip_intervalos: HashMap::new(),
            trash_collector: Vec::new(),
            parties: vec![None; crate::party::MAX_PARTIES as usize + 1],
            auto_save: Default::default(),
            pf_table: Default::default(),
            guilds: Vec::new(),
            gmb: Default::default(),
            palabras_dichas: false,
            terminando_invocacion: false,
            esperas_habilidad: Default::default(),
            portales: Vec::new(),
            sociales: Default::default(),
            voz: None,
            torneos: Default::default(),
            vinculos: Default::default(),
            invasiones: Default::default(),
            alcance: Default::default(),
            zonas: Vec::new(),
            zona_id: 0,
            veneno_fuerte_tic: 0,
            muertes_pagas: Vec::new(),
            battle: None,
        };
        w.record_usuarios = w.data.server_ini.record_usuarios;
        // `Main` (General.bas:361) y `LoadSini` (FileIO.bas:1682).
        w.carga_apuestas();
        w.cargar_consulta_popular();
        w.load_guilds_db();
        // Sin `Randomize` (D-006): el RNG arranca en la semilla por defecto de VB6.
        w.spawn_map_npcs();
        w.t_inicio_server = w.tactual();
        w
    }

    /// Retira las órdenes pendientes para la red.
    pub fn take_outbox(&mut self) -> Vec<NetCmd> {
        std::mem::take(&mut self.outbox)
    }

    // ------------------------------------------------------------------ accesos

    /// `UserList(i)` con chequeo de rango (error 9).
    pub fn user(&self, i: i32) -> VbResult<&User> {
        if i >= 1 && i <= self.max_users as i32 {
            Ok(&self.users[i as usize])
        } else {
            Err(VbError::SubscriptOutOfRange)
        }
    }

    /// Versión mutable de [`user`](Self::user).
    pub fn user_mut(&mut self, i: i32) -> VbResult<&mut User> {
        if i >= 1 && i <= self.max_users as i32 {
            Ok(&mut self.users[i as usize])
        } else {
            Err(VbError::SubscriptOutOfRange)
        }
    }

    /// `NumMaps`.
    pub fn num_maps(&self) -> i16 {
        self.data.num_maps
    }

    /// `MapaValido` (General.bas:527).
    pub fn mapa_valido(&self, map: i16) -> bool {
        map >= 1 && map <= self.num_maps() && (map as usize) <= self.data.maps.len()
    }

    /// `MapData(map, x, y)` con los límites del array (error 9).
    pub fn tile(&self, map: i16, x: i16, y: i16) -> VbResult<&MapBlock> {
        if !self.mapa_valido(map) {
            return Err(VbError::SubscriptOutOfRange);
        }
        self.data.maps[(map - 1) as usize]
            .tiles
            .get(x as i32, y as i32)
    }

    /// Versión mutable de [`tile`](Self::tile).
    pub fn tile_mut(&mut self, map: i16, x: i16, y: i16) -> VbResult<&mut MapBlock> {
        if !self.mapa_valido(map) {
            return Err(VbError::SubscriptOutOfRange);
        }
        self.data.maps[(map - 1) as usize]
            .tiles
            .get_mut(x as i32, y as i32)
    }

    /// `MapInfo(map)`.
    pub fn map_info(&self, map: i16) -> VbResult<&MapInfo> {
        if !self.mapa_valido(map) {
            return Err(VbError::SubscriptOutOfRange);
        }
        Ok(&self.data.maps[(map - 1) as usize].info)
    }

    /// Versión mutable de [`map_info`](Self::map_info).
    pub fn map_info_mut(&mut self, map: i16) -> VbResult<&mut MapInfo> {
        if !self.mapa_valido(map) {
            return Err(VbError::SubscriptOutOfRange);
        }
        Ok(&mut self.data.maps[(map - 1) as usize].info)
    }

    /// `ConnGroups(map)`.
    pub fn conn_group_mut(&mut self, map: i16) -> VbResult<&mut Vec<i16>> {
        if !self.mapa_valido(map) {
            return Err(VbError::SubscriptOutOfRange);
        }
        Ok(&mut self.conn_groups[map as usize])
    }

    /// `CharList(i)`.
    pub fn char_list_get(&self, i: i16) -> VbResult<i16> {
        if (1..=MAXCHARS).contains(&i) {
            Ok(self.char_list[i as usize])
        } else {
            Err(VbError::SubscriptOutOfRange)
        }
    }

    /// `CharList(i)` mutable.
    pub fn char_list_mut(&mut self, i: i16) -> VbResult<&mut i16> {
        if (1..=MAXCHARS).contains(&i) {
            Ok(&mut self.char_list[i as usize])
        } else {
            Err(VbError::SubscriptOutOfRange)
        }
    }

    /// `NextOpenCharIndex` (Modulo_UsUaRiOs.bas:747). Devuelve 0 si no hay lugar.
    pub fn next_open_char_index(&mut self) -> i16 {
        for i in 1..=MAXCHARS {
            if self.char_list[i as usize] == 0 {
                self.num_chars += 1;
                if i > self.last_char {
                    self.last_char = i;
                }
                return i;
            }
        }
        0
    }

    /// `NextOpenUser` (Modulo_UsUaRiOs.bas:763).
    pub fn next_open_user(&self) -> i16 {
        let mut i: i32 = 1;
        while i <= self.max_users as i32 {
            let u = &self.users[i as usize];
            if u.conn_id == -1 && !u.flags.user_logged {
                break;
            }
            i += 1;
        }
        i as i16
    }

    /// `GetTickCount()`.
    pub fn get_tick_count(&self) -> u32 {
        (self.ticks)()
    }

    /// `GetTickCount() And &H7FFFFFFF` (el patrón usado en todo el código).
    pub fn tactual(&self) -> i32 {
        (self.get_tick_count() & 0x7FFF_FFFF) as i32
    }

    /// `Date` + `Time` actuales.
    pub fn now(&self) -> VbDateTime {
        (self.clock)()
    }

    // ------------------------------------------------------------------ red (wskapiAO)

    /// `EventoSockAccept` (wskapiAO.bas:377). `conn` es el id que la red le da a la
    /// conexión. Devuelve `false` si se rechazó (ya se encoló el cierre).
    pub fn accept(&mut self, conn: i32, ip: &str) -> bool {
        // wskapiAO.bas:402: antes de buscar slot.
        if self.opts.limite_conexiones_ip && !self.ip_security_aceptar_nueva_conexion(ip) {
            self.outbox.push(NetCmd::Close(conn));
            return false;
        }
        // D-645: las que no están jugando, hasta diez por IP (`LIMITECONEXIONESxIP`, SecurityIp.bas), para que una sola no llene el servidor.
        if self.opts.limite_conexiones_ip
            && self.users.iter().skip(1).filter(|u| u.conn_id != -1 && !u.flags.user_logged && u.ip == ip).count() >= CONEXIONES_SIN_JUGAR
        {
            self.outbox.push(NetCmd::Close(conn));
            return false;
        }
        let new_index = self.next_open_user();
        if new_index <= self.max_users {
            let u = &mut self.users[new_index as usize];
            u.incoming_data.clear();
            u.outgoing_data.clear();
            u.ip = ip.to_string();
            if self.data.ban_ips.iter().any(|b| b == ip) {
                // El VB6 escribe el mensaje y hace FlushBuffer con ConnID = -1 (todavía no
                // asignado): el mensaje se descarta y sólo se cierra el socket.
                self.write_error_msg(new_index, "Su IP se encuentra bloqueada en este servidor.");
                self.flush_buffer(new_index);
                self.outbox.push(NetCmd::Close(conn));
                return false;
            }
            if new_index > self.last_user {
                self.last_user = new_index;
            }
            let u = &mut self.users[new_index as usize];
            u.conn_id = conn;
            u.conn_id_valida = true;
            u.cuenta_autenticada = None;
            u.esperando_clave = false;
            u.codigo = None;
            u.codigo_dado = None;
            u.reto = None;
            u.cliente_nuevo = false;
            u.cliente_nuevo_version = 0;
            u.voz_token = 0;
            u.familiar_inicial = None;
            u.posiciones_party_enviadas = None;
            u.grupo = Default::default();
            self.sock_slots.insert(conn, new_index);
            true
        } else {
            let msg = crate::send::encode(&ao_protocol::ServerPacket::ErrorMsg {
                message:
                    "El server se encuentra lleno en este momento. Disculpe las molestias ocasionadas."
                        .into(),
            });
            self.outbox.push(NetCmd::Send(conn, msg));
            self.outbox.push(NetCmd::Close(conn));
            false
        }
    }

    /// `FD_READ` + `EventoSockRead` (wskapiAO.bas:250, :500).
    pub fn data(&mut self, conn: i32, bytes: &[u8]) {
        let Some(&slot) = self.sock_slots.get(&conn) else {
            self.outbox.push(NetCmd::Close(conn));
            return;
        };
        // `recv` lee de a 8192 bytes; cada lectura se agrega a `incomingData` (10240). Si no
        // entra, `WriteBlock` falla y el `On Error Resume Next` de WndProc descarta el bloque.
        for chunk in bytes.chunks(8192) {
            if self.users[slot as usize].conn_id != conn {
                break;
            }
            if self.users[slot as usize]
                .incoming_data
                .write_block(chunk)
                .is_err()
            {
                continue;
            }
            if self.users[slot as usize].conn_id != -1 {
                self.handle_incoming_data(slot);
            }
        }
    }

    /// Error de lectura (`recv < 0`): `CloseSocketSL` + `Cerrar_Usuario`.
    pub fn read_error(&mut self, conn: i32) {
        if let Some(&slot) = self.sock_slots.get(&conn) {
            self.close_socket_sl(slot);
            self.cerrar_usuario(slot);
        }
    }

    /// `FD_CLOSE` (wskapiAO.bas:291) + `EventoSockClose`.
    pub fn closed(&mut self, conn: i32) {
        let Some(slot) = self.sock_slots.remove(&conn) else {
            return;
        };
        {
            let u = &mut self.users[slot as usize];
            u.conn_id = -1;
            u.conn_id_valida = false;
        }
        if self.users[slot as usize].flags.user_logged {
            self.close_socket_sl(slot);
            self.cerrar_usuario(slot);
        } else {
            self.close_socket(slot, true);
        }
    }

    /// `CloseSocketSL` (TCP.bas:641): cierra el socket sin limpiar el slot.
    pub fn close_socket_sl(&mut self, user_index: i16) {
        let u = &mut self.users[user_index as usize];
        if u.conn_id != -1 && u.conn_id_valida {
            let c = u.conn_id;
            u.conn_id_valida = false;
            self.sock_slots.remove(&c);
            self.outbox.push(NetCmd::Close(c));
        }
    }

    /// Recorrido de `m_Iterador_ProximoUserIndex(GuildIndex)` (modGuilds.bas:896): miembros
    /// en línea del clan (vacío si el índice está fuera de `1..=CANTIDADDECLANES`).
    pub fn guild_online_members(&self, guild_index: i16) -> Vec<i16> {
        if guild_index > 0 && (guild_index as usize) <= self.guilds.len() {
            self.guilds[(guild_index - 1) as usize]
                .online_members
                .clone()
        } else {
            Vec::new()
        }
    }

    /// Recorrido de `Iterador_ProximoGM(GuildIndex)` (modGuilds.bas:904).
    pub fn guild_listening_gms(&self, guild_index: i16) -> Vec<i16> {
        if guild_index > 0 && (guild_index as usize) <= self.guilds.len() {
            self.guilds[(guild_index - 1) as usize].gms_online.clone()
        } else {
            Vec::new()
        }
    }
}

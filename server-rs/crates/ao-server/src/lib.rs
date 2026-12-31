//! Servidor de CoverAO en Rust: configuración, carga del mundo y capa de red (tokio).
//!
//! El VB6 procesaba todo en el hilo de la ventana (mensajes de Winsock y timers). Acá hay un
//! único task de juego dueño del [`ao_game::World`]; los sockets corren en tasks aparte y se
//! comunican con él por canales, así que el orden de procesamiento es secuencial como en el
//! original.

pub mod balance;
mod battle;
pub mod clave_servidor;
pub mod config;
pub mod estado;
pub mod http;
pub mod net;
pub mod ranking_web;
pub mod voz;
#[cfg(unix)]
pub mod web;

use ao_data::paths::DataPaths;
use ao_data::world::GameData;
use ao_game::{GameOptions, World};
use config::Config;

/// Construye el mundo (fin de `Main`): carga datos, crea el `World` y spawnea los NPCs.
pub fn build_world(cfg: &Config) -> anyhow::Result<World> {
    let paths = DataPaths::new(&cfg.data_dir, cfg.save_dir());
    battle::carpeta_propia(cfg)?;
    paths.seed_save_dir()?;
    let intervals = cfg.intervals.clone();
    let mut data = GameData::load(&paths, &|k: &str| intervals.get(k).copied());
    for e in &data.load_errors {
        tracing::warn!("Error de carga: {e}");
    }
    tracing::info!(
        "Ciudades de hogar: {}; mapas con facción (CiudadesFaccion.dat): {}",
        data.ciudades.len(),
        data.ciudades_faccion.len()
    );
    let offset = chrono::Local::now().offset().local_minus_utc() as i64;
    let mut opts = GameOptions {
        beta_packet: cfg.compat.beta_packet_enabled,
        login_estricto: cfg.compat.login_estricto,
        claves_con_hash: cfg.compat.claves_con_hash,
        limite_intentos_entrada: cfg.compat.limite_intentos_entrada,
        codigo_por_mail: cfg.compat.codigo_por_mail,
        cuenta_web: cfg.compat.cuenta_web,
        cuentas_de_ejemplo: cfg.compat.cuentas_de_ejemplo,
        max_personajes_cuenta: cfg.compat.max_personajes_cuenta,
        premium: cfg.premium.activo,
        premium_tope_diario: cfg.premium.tope_diario_staff,
        cofres: cfg.premium.cofres,
        cofres_solo_regalo: cfg.premium.cofres_solo_regalo,
        mercado: cfg.mercado.activo,
        mercado_comision: cfg.mercado.comision.max(0),
        mercado_por_cuenta: cfg.mercado.por_cuenta,
        mercado_personajes: cfg.mercado.personajes,
        mercado_comision_personaje: cfg.mercado.comision_personaje.max(0),
        mercado_nivel_personaje: cfg.mercado.nivel_personaje,
        mercado_reventa_dias: cfg.mercado.reventa_dias.max(0),
        mercado_espera_dias: cfg.mercado.espera_dias.max(0),
        mercado_freno_dias: cfg.mercado.freno_dias.max(0),
        mercado_prueba: cfg.mercado.prueba,
        corregir_fuga_numusers: cfg.compat.corregir_fuga_numusers,
        corregir_overflow_criminal: cfg.compat.corregir_overflow_criminal,
        utc_offset_secs: offset,
        limite_conexiones_ip: cfg.compat.limite_conexiones_ip,
        cliente_sin_hogar: cfg.compat.cliente_sin_hogar,
        cuenta_diferida_al_salir: cfg.compat.cuenta_diferida_al_salir,
        corregir_nombre_mapa: cfg.compat.corregir_nombre_mapa,
        vida_minima_por_nivel: cfg.compat.vida_minima_por_nivel,
        runa_muerto: cfg.compat.runa_muerto,
        pocion_violeta_cura_veneno: cfg.compat.pocion_violeta_cura_veneno,
        hogar_sacerdote: cfg.compat.hogar_sacerdote,
        ciudades_faccion: cfg.compat.ciudades_faccion,
        constitucion_minima_vida: cfg.compat.constitucion_minima_vida,
        corregir_resucitar: cfg.compat.corregir_resucitar,
        contrasena_respeta_mayusculas: cfg.compat.contrasena_respeta_mayusculas,
        desembarcar_en_costa: cfg.compat.desembarcar_en_costa,
        montar_en_tierra: cfg.compat.montar_en_tierra,
        cana_de_pesca: cfg.compat.cana_de_pesca,
        yacimientos_por_mineral: cfg.compat.yacimientos_por_mineral,
        pozos: cfg.compat.pozos,
        avisos_trabajo: cfg.compat.avisos_trabajo,
        recetas_validas: cfg.compat.recetas_validas,
        posiciones_party: cfg.compat.posiciones_party,
        grupo_simple: cfg.compat.grupo_simple,
        colores_npc: cfg.compat.colores_npc,
        validar_atributos_creacion: cfg.compat.validar_atributos_creacion,
        drop_probabilidad_por_objeto: cfg.compat.drop_probabilidad_por_objeto,
        distribucion_vida_013: cfg.compat.distribucion_vida_013,
        pocion_anti_estupidez: cfg.compat.pocion_anti_estupidez,
        tope_pociones_atributo: cfg.compat.tope_atributo_doble && cfg.compat.tope_pociones_atributo,
        tope_hechizos_atributo: cfg.compat.tope_atributo_doble && cfg.compat.tope_hechizos_atributo,
        oro_npc_sin_usuario_al_piso: cfg.compat.oro_npc_sin_usuario_al_piso,
        facciones_013: cfg.compat.facciones_013,
        ignorar_fin_comercio_sin_comercio: cfg.compat.ignorar_fin_comercio_sin_comercio,
        sacerdotes_faccion: cfg.compat.sacerdotes_faccion,
        comerciantes_faccion: cfg.compat.comerciantes_faccion,
        pasajes_faccion: cfg.compat.pasajes_faccion,
        armas_dos_manos: cfg.compat.armas_dos_manos,
        rangos_faccion_v2: cfg.compat.rangos_faccion_v2,
        hogar_por_faccion: cfg.compat.hogar_por_faccion,
        alineacion: cfg.compat.alineacion,
        arenas_duelo: cfg.compat.arenas_duelo,
        timbero_apuestas: cfg.compat.timbero_apuestas,
        corregir_facciones: cfg.compat.corregir_facciones,
        newbie_a_su_ciudad: cfg.compat.newbie_a_su_ciudad,
        hogar_muerto_regresa: cfg.compat.hogar_muerto_regresa,
        runa_centro_ciudad: cfg.compat.runa_centro_ciudad,
        skills_montar_navegar: cfg.compat.skills_montar_navegar,
        hechizo_materializar: cfg.compat.hechizo_materializar,
        veterinaria_cura: cfg.compat.veterinaria_cura,
        sin_drop_en_ciudad_propia: cfg.compat.sin_drop_en_ciudad_propia,
        pasajes_validar_puerto: cfg.compat.pasajes_validar_puerto,
        guardias_defensores: cfg.compat.guardias_defensores,
        sacerdotes_no_hostiles: cfg.compat.sacerdotes_no_hostiles,
        instrumentos_v09: cfg.compat.instrumentos_v09,
        clases_prohibidas_v09: cfg.compat.clases_prohibidas_v09,
        susurro_sin_destino: cfg.compat.susurro_sin_destino,
        hechizos_v09: cfg.compat.hechizos_v09,
        resistencia_magica: cfg.compat.resistencia_magica,
        herramientas_por_propiedad: cfg.compat.herramientas_por_propiedad,
        alquimia_sastreria: cfg.compat.alquimia_sastreria,
        arrojadizas: cfg.compat.arrojadizas,
        efecto_magico: cfg.compat.efecto_magico,
        portal_planar: cfg.compat.portal_planar,
        montar_navegar_v09: cfg.compat.montar_navegar_v09,
        chat_global: cfg.compat.chat_global,
        transferir_oro: cfg.compat.transferir_oro,
        correo: cfg.compat.correo,
        retos: cfg.compat.retos,
        subastas: cfg.compat.subastas,
        casa_subastas: cfg.compat.casa_subastas,
        clanes_con_roles: cfg.compat.clanes_con_roles,
        clanes_de_faccion: cfg.compat.clanes_de_faccion && cfg.compat.clanes_con_roles,
        nivel_enlistarse: cfg.compat.nivel_enlistarse,
        sonidos_ext: cfg.compat.sonidos_ext,
        conjuros: cfg.compat.conjuros,
        timers_paralisis: cfg.compat.timers_paralisis,
        quests: cfg.compat.quests,
        tutorial: cfg.compat.tutorial,
        familiares: cfg.compat.familiares,
        torneos: cfg.compat.torneos,
        torneo_cada_minutos: cfg.compat.torneo_cada_minutos,
        amigos: cfg.compat.amigos,
        casamiento: cfg.compat.casamiento,
        borrar_personaje: cfg.compat.borrar_personaje,
        recuperar_cuenta: cfg.compat.recuperar_cuenta,
        oro_boveda: cfg.compat.oro_boveda,
        entrada_sin_expulsar: cfg.compat.entrada_sin_expulsar,
        party_aviso_rechazo: cfg.compat.party_aviso_rechazo,
        arma_inicial_por_clase: cfg.compat.arma_inicial_por_clase,
        comienzo_con_mas: cfg.compat.comienzo_con_mas,
        aviso_oro: cfg.compat.aviso_oro,
        foco_al_primero: cfg.compat.foco_al_primero,
        oro_al_bolsillo: cfg.compat.oro_al_bolsillo,
        sacerdote_con_espera: cfg.compat.sacerdote_con_espera,
        clic_en_portal: cfg.compat.clic_en_portal,
        mercaderes_reponen: cfg.compat.mercaderes_reponen,
        ayuda_por_bando: cfg.compat.ayuda_por_bando,
        hechizo_defensa: cfg.compat.hechizo_defensa,
        buscados: cfg.compat.buscados,
        armaduras_faccion_venta: cfg.compat.armaduras_faccion_venta,
        combo_estricto: cfg.compat.combo_estricto,
        guardias_matables: cfg.compat.guardias_matables,
        invasiones: cfg.compat.invasiones,
        barco_consistente: cfg.compat.barco_consistente,
        barcas_propias: cfg.compat.barcas_propias,
        navegacion_automatica: cfg.compat.navegacion_automatica,
        control_velocidad: cfg.compat.control_velocidad,
        velocidad_staff: cfg.compat.velocidad_staff,
        runa_cualquier_ciudad: cfg.compat.runa_cualquier_ciudad,
        salir_directo_zona_segura: cfg.compat.salir_directo_zona_segura,
        puerta_no_cierra_ocupada: cfg.compat.puerta_no_cierra_ocupada,
        vestir_con_equipo: cfg.compat.vestir_con_equipo,
        comercio_sube_rapido: cfg.compat.comercio_sube_rapido,
        skills_tope_nivel: cfg.compat.skills_tope_nivel,
        skills_al_ritmo_del_nivel: cfg.compat.skills_al_ritmo_del_nivel,
        navegacion_alcanzable: cfg.compat.navegacion_alcanzable,
        invisibilidad_arcana: cfg.compat.invisibilidad_arcana,
        mover_objetos: cfg.compat.mover_objetos,
        inventario_6x6: cfg.compat.inventario_6x6,
        ranuras_equipo: cfg.compat.ranuras_equipo,
        desmontar_automatico: cfg.compat.desmontar_automatico,
        combate_sincronizado: cfg.compat.combate_sincronizado,
        errores_combate: cfg.compat.errores_combate,
        usar_sin_expulsar: cfg.compat.usar_sin_expulsar,
        nudillos_paralizan: cfg.compat.nudillos_paralizan,
        dano_por_parte: cfg.compat.dano_por_parte,
        armas_largas: cfg.compat.armas_largas,
        golpe_en_area: cfg.compat.golpe_en_area,
        flechas_con_efecto: cfg.compat.flechas_con_efecto,
        espera_hechizos_area: cfg.compat.espera_hechizos_area,
        apunalada_suave: cfg.compat.apunalada_suave,
        paralisis_criaturas_ms: cfg.compat.paralisis_criaturas_segundos.clamp(0, 600) * 1000,
        pelea_niveles_bajos: cfg.compat.pelea_niveles_bajos,
        jefes_para_grupos: cfg.compat.jefes_para_grupos,
        jefes_se_paralizan: cfg.compat.jefes_se_paralizan,
        inmovilizada_se_defiende: cfg.compat.inmovilizada_se_defiende,
        jefes_que_invocan: cfg.compat.jefes_que_invocan,
        jefes_ataques_zona: cfg.compat.jefes_ataques_zona,
        criaturas_astutas: cfg.compat.criaturas_astutas,
        caminan_bien: cfg.compat.caminan_bien,
        trabajo_continuo: cfg.compat.trabajo_continuo,
        fabricar_con_boveda: cfg.compat.fabricar_con_boveda,
        nudillos_guardados: cfg.compat.nudillos_guardados,
        avisar_hechizo_sin_mana: cfg.compat.avisar_hechizo_sin_mana,
        caza_por_clase: cfg.compat.caza_por_clase,
        clic_al_blanco: cfg.compat.clic_al_blanco,
        efectos_anillos: cfg.compat.efectos_anillos,
        posiciones_validas: cfg.compat.posiciones_validas,
        hechizos_npc_variados: cfg.compat.hechizos_npc_variados,
        mod_oro_hasta_maxoro: cfg.compat.mod_oro_hasta_maxoro,
        familiar_sigue_objetivo: cfg.compat.familiar_sigue_objetivo,
        invocaciones_con_tiempos: cfg.compat.invocaciones_con_tiempos,
        habilidades: cfg.compat.habilidades,
        npc_golpe_sin_doble: cfg.compat.npc_golpe_sin_doble,
        pasaje_viaje_directo: cfg.compat.pasaje_viaje_directo,
        armas_contra_familias: cfg.compat.armas_contra_familias,
        tiendas_de_50: cfg.compat.tiendas_de_50,
        nivel_maximo_60: cfg.compat.nivel_maximo_60,
        ventaja_nivel_pct: cfg.compat.ventaja_nivel_pct,
        ventaja_nivel_tope: cfg.compat.ventaja_nivel_tope,
        nombres_battle: cfg.compat.nombres_battle.clone(),
        mapa_duelo: cfg.compat.mapa_duelo,
        mapa_death: cfg.compat.mapa_death,
    };
    let modo_battle = battle::preparar(cfg, &paths, &mut data, &mut opts)?;
    let mut w = World::new(paths, data, opts);
    if let Some((opciones, datos)) = modo_battle {
        w.battle_iniciar(opciones, datos);
    }
    w.sacar_nombres_mal_armados();
    // D-646: acá y no la primera vez que muere una criatura, que frenaría el juego un momento.
    w.se_puede_llegar(Default::default());
    w.premium_abrir();
    w.mercado_abrir();
    // `/RELOADSINI` vuelve a aplicar los intervalos de server.toml (D-055).
    w.gmb.ini_overrides = intervals;
    if cfg.compat.entrada_cifrada {
        w.clave_servidor = clave_servidor::cargar(cfg.save_dir());
    }
    Ok(w)
}

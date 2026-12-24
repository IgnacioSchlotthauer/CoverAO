//! Arranque del modo Battlemap (D-482): el mismo `ao-server` con `[battle] activo = true`.

use crate::config::Config;
use ao_data::battle::BattleDat;
use ao_data::paths::DataPaths;
use ao_data::world::GameData;
use ao_game::battle::{apagar_opciones, Opciones};
use ao_game::GameOptions;

/// Comprueba que el battle tenga su propia carpeta de guardado y la crea vacía. Si faltara,
/// `seed_save_dir` la llenaría con los personajes y cuentas de `Servidor/`, como hace el mundo.
pub fn carpeta_propia(cfg: &Config) -> anyhow::Result<()> {
    if !cfg.battle.activo {
        return Ok(());
    }
    let Some(mundo) = &cfg.battle.mundo else {
        anyhow::bail!("[battle] activo = true necesita `mundo` (la carpeta de guardado del mundo)");
    };
    if !mundo.is_dir() {
        anyhow::bail!("[battle] mundo = {}: la carpeta no existe", mundo.display());
    }
    let save = cfg.save_dir();
    for d in ["Charfile", "Cuentas", "guilds", "logs"] {
        std::fs::create_dir_all(save.join(d))?;
    }
    let real = |p: &std::path::Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
    if real(save) == real(mundo) || real(save) == real(&cfg.data_dir) {
        anyhow::bail!(
            "[battle] save_dir ({}) tiene que ser una carpeta propia, no la del mundo ni la de los datos",
            save.display()
        );
    }
    Ok(())
}

/// Con el battle prendido: lee `Battle.dat`, deja listos los datos y apaga las opciones que no
/// van. Devuelve lo que necesita [`ao_game::World::battle_iniciar`].
pub fn preparar(
    cfg: &Config,
    paths: &DataPaths,
    data: &mut GameData,
    opts: &mut GameOptions,
) -> anyhow::Result<Option<(Opciones, BattleDat)>> {
    let b = &cfg.battle;
    let (true, Some(mundo)) = (b.activo, &b.mundo) else { return Ok(None) };
    let datos = BattleDat::load(paths).map_err(anyhow::Error::msg)?;
    datos.preparar(paths, data).map_err(anyhow::Error::msg)?;
    apagar_opciones(opts);
    let opciones = Opciones {
        mundo: mundo.clone(),
        max_personajes: b.max_personajes,
        misma_ip_cuenta: b.misma_ip_cuenta,
        un_personaje_por_ip: b.un_personaje_por_ip,
        ip_sin_control: b.ip_sin_control.clone(),
        ranking_web: b.ranking_web,
        cliente_minimo: b.cliente_minimo,
    };
    Ok(Some((opciones, datos)))
}

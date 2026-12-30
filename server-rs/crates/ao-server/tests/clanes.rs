//! Fase 5.10: clanes sobre los datos reales de `Servidor/` y una carpeta de guardado
//! temporal. Un PJ funda un clan, otro pide entrar y es aceptado, se declara una guerra y
//! el aspirante se va. Se verifican los archivos INI escritos (formato de clsClan.cls).

use std::path::{Path, PathBuf};

use ao_data::world::GuildHeader;
use ao_game::world::World;
use ao_protocol::ClientPacket;
use ao_server::config::Config;
use vb6compat::ini::{get_var, ProfileFile};

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Servidor")
}

fn config(save: &Path) -> Config {
    let toml = format!(
        "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n[compat]\nclanes_con_roles = false\n",
        data_dir(),
        save
    );
    Config::from_toml(&toml).unwrap()
}

/// Deja el slot `ui` como un PJ logueado y crea su charfile mínimo.
fn preparar_user(w: &mut World, ui: i16, name: &str) {
    let path = w.paths.charfile(name);
    let mut f = ProfileFile::default();
    f.set("GUILD", "GUILDINDEX", Some("0"));
    f.set("REP", "Promedio", Some("0"));
    f.save(&path).unwrap();
    let u = &mut w.users[ui as usize];
    u.flags.user_logged = true;
    u.flags.privilegios = 1;
    u.name = name.into();
    u.pos.map = 1;
    u.pos.x = 50;
    u.pos.y = 50;
    u.stats.elv = 30;
    if w.last_user < ui {
        w.last_user = ui;
    }
}

fn guild(w: &mut World, ui: i16, p: ClientPacket) {
    assert!(w.handle_guild_packet(ui, p).unwrap().is_none());
}

#[test]
fn fundar_aceptar_guerra_y_salir() {
    let save = std::env::temp_dir().join(format!("coverao-clanes-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&save);
    let cfg = config(&save);
    let mut w = ao_server::build_world(&cfg).unwrap();
    // Servidor/guilds/guildsinfo.inf: NroGuilds=11.
    assert_eq!(w.cantidad_de_clanes(), 11);
    assert_eq!(w.guild_name(3), "ImperiumAO Staff");

    preparar_user(&mut w, 1, "Fundador");
    preparar_user(&mut w, 2, "Aspirante");
    {
        let u = &mut w.users[1];
        u.stats.user_skills[16] = 100; // Liderazgo
        u.invent.object[0].obj_index = 406; // Gema lunar
        u.invent.object[0].amount = 1;
        u.invent.nro_items = 1;
    }

    // Sin la Gema Lunar no se funda.
    w.users[1].invent.object[0].obj_index = 0;
    guild(&mut w, 1, ClientPacket::GuildFundate { clan_type: 2 });
    assert_eq!(w.users[1].fundando_guild_alineacion, 0);
    w.users[1].invent.object[0].obj_index = 406;

    // /FUNDARCLAN neutral (eClanType.ct_Neutral = 2) y el formulario.
    guild(&mut w, 1, ClientPacket::GuildFundate { clan_type: 2 });
    assert_eq!(w.users[1].fundando_guild_alineacion, 3);
    guild(
        &mut w,
        1,
        ClientPacket::CreateNewGuild {
            desc: "desc\r\nlinea".into(),
            guild_name: "Los Testers".into(),
            site: "www.ejemplo.com".into(),
            codex: "uno\0dos".into(),
        },
    );
    assert_eq!(w.cantidad_de_clanes(), 12);
    assert_eq!(w.users[1].guild_index, 12);
    assert_eq!(w.guilds[11].online_members, vec![1]);
    assert_eq!(w.users[1].invent.object[0].amount, 0, "se consume la gema");
    // ProcesarFundacionDeOtroClan: todos los clanes conocen al nuevo.
    assert!(w.guilds.iter().all(|c| c.relaciones.len() == 12));

    let info = w.paths.save("guilds/guildsinfo.inf");
    let g = |k: &str| get_var(&info, "GUILD12", k);
    assert_eq!(get_var(&info, "INIT", "NroGuilds"), "12");
    assert_eq!(g("Founder"), "Fundador");
    assert_eq!(g("GuildName"), "Los Testers");
    assert_eq!(g("Alineacion"), "Neutro");
    assert_eq!(g("Antifaccion"), "0");
    assert_eq!(g("Codex1"), "uno");
    assert_eq!(g("Codex2"), "dos");
    assert_eq!(g("Desc"), "desclinea", "ReplaceInvalidChars");
    assert_eq!(g("GuildNews"), "Clan creado con alineación : Neutro");
    assert_eq!(g("Leader"), "Fundador");
    assert_eq!(g("URL"), "www.ejemplo.com");
    assert_eq!(g("Date").len(), 10);
    // Los otros clanes siguen intactos.
    assert_eq!(get_var(&info, "GUILD3", "GuildName"), "ImperiumAO Staff");

    let mem = w.paths.save("guilds/Los Testers-members.mem");
    assert_eq!(get_var(&mem, "INIT", "NroMembers"), "1");
    assert_eq!(get_var(&mem, "Members", "Member1"), "Fundador");
    let chr1 = w.paths.charfile("Fundador");
    assert_eq!(get_var(&chr1, "GUILD", "GUILDINDEX"), "12");

    // El aspirante pide entrar (el nombre del clan se busca sin distinguir mayúsculas).
    guild(
        &mut w,
        2,
        ClientPacket::GuildRequestMembership {
            guild: "los testers".into(),
            application: "quiero entrar".into(),
        },
    );
    let sol = w.paths.save("guilds/Los Testers-solicitudes.sol");
    assert_eq!(get_var(&sol, "INIT", "CantSolicitudes"), "1");
    assert_eq!(get_var(&sol, "SOLICITUD1", "Nombre"), "Aspirante");
    assert_eq!(get_var(&sol, "SOLICITUD1", "Detalle"), "quiero entrar");
    let chr2 = w.paths.charfile("Aspirante");
    assert_eq!(get_var(&chr2, "GUILD", "ASPIRANTEA"), "12");
    assert_eq!(
        w.a_detalles_aspirante(1, "ASPIRANTE").unwrap(),
        "quiero entrar"
    );

    // El líder lo acepta.
    guild(
        &mut w,
        1,
        ClientPacket::GuildAcceptNewMember {
            user_name: "Aspirante".into(),
        },
    );
    assert_eq!(get_var(&mem, "INIT", "NroMembers"), "2");
    assert_eq!(get_var(&mem, "Members", "Member2"), "Aspirante");
    assert_eq!(get_var(&sol, "INIT", "CantSolicitudes"), "0");
    assert_eq!(get_var(&sol, "SOLICITUD1", "Nombre"), "");
    assert_eq!(get_var(&chr2, "GUILD", "GUILDINDEX"), "12");
    assert_eq!(get_var(&chr2, "GUILD", "ASPIRANTEA"), "0");
    assert_eq!(get_var(&chr2, "GUILD", "Pedidos"), "Los Testers");
    assert_eq!(w.users[2].guild_index, 12);
    assert_eq!(w.guilds[11].online_members, vec![1, 2]);
    assert_eq!(w.m_lista_de_miembros_online(1, 12), "Aspirante");
    w.send_guild_news(2).unwrap();

    // Guerra contra "ImperiumAO Staff" (GuildIndex pasa el nombre a mayúsculas).
    guild(
        &mut w,
        1,
        ClientPacket::GuildDeclareWar {
            guild: "imperiumao staff".into(),
        },
    );
    let rel = w.paths.save("guilds/Los Testers-relaciones.rel");
    assert_eq!(get_var(&rel, "RELACIONES", "3"), "G");
    let rel3 = w.paths.save("guilds/ImperiumAO Staff-relaciones.rel");
    assert_eq!(get_var(&rel3, "RELACIONES", "12"), "G");
    assert_eq!(w.guilds[11].cantidad_enemys(), 1);
    // Propuesta de paz del otro lado: se guarda en el archivo del destinatario.
    w.guilds[2].set_leader("Fundador"); // sólo para poder proponer desde el slot 1
    w.users[1].guild_index = 3;
    guild(
        &mut w,
        1,
        ClientPacket::GuildOfferPeace {
            guild: "Los Testers".into(),
            proposal: "paz?".into(),
        },
    );
    w.users[1].guild_index = 12;
    let pro = w.paths.save("guilds/Los Testers-propositions.pro");
    assert_eq!(get_var(&pro, "3", "Tipo"), "P");
    assert_eq!(get_var(&pro, "3", "Pendiente"), "1");
    assert_eq!(get_var(&pro, "3", "Detalle"), "paz?");
    assert!(w.guilds[11].hay_propuesta(3, 0));
    guild(
        &mut w,
        1,
        ClientPacket::GuildAcceptPeace {
            guild: "ImperiumAO Staff".into(),
        },
    );
    assert_eq!(get_var(&rel, "RELACIONES", "3"), "P");
    assert_eq!(get_var(&pro, "3", "Pendiente"), "0");
    assert!(!w.guilds[11].hay_propuesta(3, 0));

    // El aspirante se va.
    guild(&mut w, 2, ClientPacket::GuildLeave);
    assert_eq!(w.users[2].guild_index, 0);
    assert_eq!(w.guilds[11].online_members, vec![1]);
    assert_eq!(get_var(&mem, "INIT", "NroMembers"), "1");
    assert_eq!(get_var(&mem, "Members", "Member2"), "");
    assert_eq!(get_var(&chr2, "GUILD", "GuildIndex"), "");
    assert_eq!(get_var(&chr2, "GUILD", "Miembro"), "Los Testers");

    // El fundador no puede salir (m_PuedeSalirDeClan).
    guild(&mut w, 1, ClientPacket::GuildLeave);
    assert_eq!(w.users[1].guild_index, 12);

    // Al desconectar (ResetGuildInfo) deja de figurar en línea.
    w.reset_guild_info(1);
    assert!(w.guilds[11].online_members.is_empty());

    // Un servidor nuevo sobre la misma carpeta de guardado ve el clan.
    let w2 = ao_server::build_world(&cfg).unwrap();
    assert_eq!(w2.cantidad_de_clanes(), 12);
    assert_eq!(
        w2.data.guilds[11],
        GuildHeader {
            name: "Los Testers".into(),
            alineacion: 3
        }
    );
    assert_eq!(w2.guild_name(12), "Los Testers");
    assert_eq!(w2.guilds[11].get_relacion(3).unwrap(), 0);
    assert_eq!(w2.guilds[2].get_relacion(12).unwrap(), 0);

    // Nada se escribió en Servidor/.
    assert!(!data_dir().join("guilds/Los Testers-members.mem").exists());
    let _ = std::fs::remove_dir_all(&save);
}

/// D-528 (`Dat/Clanes.dat`): para fundar hacen falta las cuatro gemas de CoverAO V0.9 y treinta millones de
/// oro. Al que no llega se le dice todo lo que le falta y no se le saca nada.
#[test]
fn fundar_pide_cuatro_gemas_y_oro() {
    const GEMAS: [i16; 4] = [406, 408, 410, 409];
    let save = std::env::temp_dir().join(format!("coverao-clanes-costo-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&save);
    let mut w = ao_server::build_world(&config(&save)).unwrap();
    let dat = data_dir().join("../datos-editados/Dat/Clanes.dat");
    let r = ao_data::clanes::load_fundar_clan_from(&ProfileFile::load(&dat));
    assert_eq!((r.nivel, r.liderazgo, r.oro), (40, 90, 30_000_000));
    assert_eq!(r.objetos, GEMAS.map(|g| (g, 1)));
    w.data.fundar_clan = Some(r);
    preparar_user(&mut w, 1, "Fundador");
    let puede = |w: &World| {
        let mut e = String::new();
        // ALINEACION_NEUTRO = 3
        (w.puede_fundar_un_clan(1, 3, &mut e), e)
    };

    let u = &mut w.users[1];
    u.stats.elv = 39;
    u.stats.gld = 1_250_000;
    u.invent.object[0].obj_index = 406;
    u.invent.object[0].amount = 1;
    u.invent.nro_items = 1;
    assert_eq!(
        puede(&w),
        (
            false,
            "Para fundar un clan te falta: ser nivel 40, 90 skills en Liderazgo, 1 Gema Naranja, 1 Gema Dorada, \
             1 Gema Gris, 30.000.000 de oro encima (tenés 1.250.000)."
                .to_string()
        )
    );

    let u = &mut w.users[1];
    u.stats.elv = 40;
    u.stats.user_skills[16] = 90;
    u.stats.gld = 30_000_300;
    for (i, g) in GEMAS.into_iter().enumerate() {
        u.invent.object[i].obj_index = g;
        u.invent.object[i].amount = 2;
    }
    u.invent.nro_items = 4;
    assert_eq!(puede(&w), (true, String::new()));
    let crear = |w: &mut World, nombre: &str| {
        guild(w, 1, ClientPacket::GuildFundate { clan_type: 2 });
        guild(
            w,
            1,
            ClientPacket::CreateNewGuild {
                desc: "desc".into(),
                guild_name: nombre.into(),
                site: String::new(),
                codex: "uno".into(),
            },
        );
    };
    // Un nombre que ya existe no cuesta nada.
    crear(&mut w, "ImperiumAO Staff");
    assert_eq!((w.users[1].guild_index, w.users[1].stats.gld), (0, 30_000_300));
    assert!(w.users[1].invent.object[..4].iter().all(|o| o.amount == 2));
    crear(&mut w, "Los Caros");
    assert_eq!((w.users[1].guild_index, w.users[1].stats.gld), (12, 300));
    assert!(w.users[1].invent.object[..4].iter().all(|o| o.amount == 1), "una de cada una");
}

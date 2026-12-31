//! Auditoría de `UseInvItem` / `EquiparInvItem` (InvUsuario.bas:599 y :904) por protocolo,
//! como los manda el cliente: doble clic = `EquipItem` + `UseItem` (frmMain.frm
//! `picInv_DblClick`), tecla "U" = `UseItem`.
//!
//! - D-071: la runa se usa muerto (`[compat] runa_muerto`).
//! - D-072: la poción violeta cura el veneno (`[compat] pocion_violeta_cura_veneno`).
//! - `/HOGAR` del VB6 (`[compat] hogar_sacerdote = false`; D-074 en `tests/ciudades.rs`).
//! - Cada `TipoPocion` de Obj.dat con los valores del VB6.

use std::path::PathBuf;

use ao_data::consts::{attr, skill};
use ao_game::inv::Obj;
use ao_game::world::{NetCmd, World};
use ao_protocol::{ByteQueue, ClientPacket, Reader, ServerPacket};
use ao_server::config::Config;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Servidor")
}

const RUNA: i16 = 854;
const AMARILLA: i16 = 36; // TipoPocion 1
const VERDE: i16 = 39; // TipoPocion 2
const ROJA: i16 = 38; // TipoPocion 3
const AZUL: i16 = 37; // TipoPocion 4
const VIOLETA: i16 = 166; // TipoPocion 5
const REMOVER_PARALISIS: i16 = 893; // TipoPocion 5 en Obj.dat, Case 7 por nombre
const PORTAL: i16 = 895; // TipoPocion 8 (sin Case en el VB6)
const ANTI_ESTUPIDEZ: i16 = 896; // TipoPocion 9 (sin Case en el VB6)
const INVISIBILIDAD: i16 = 1096; // ObjType 50 (OtPOTSINVI)

struct Srv {
    w: World,
    conn: i32,
    ui: i16,
    save: PathBuf,
}

impl Drop for Srv {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.save);
    }
}

impl Srv {
    fn nuevo(compat: &str) -> Srv {
        use std::sync::atomic::{AtomicU32, Ordering};
        static N: AtomicU32 = AtomicU32::new(0);
        let n = N.fetch_add(1, Ordering::SeqCst);
        let save =
            std::env::temp_dir().join(format!("coverao-audit-items-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&save);
        let toml = format!(
            "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n[compat]\nlimite_conexiones_ip = false\n{compat}\n",
            data_dir(),
            save
        );
        let cfg = Config::from_toml(&toml).unwrap();
        let mut s = Srv {
            w: ao_server::build_world(&cfg).unwrap(),
            conn: 0,
            ui: 0,
            save,
        };
        s.pj();
        s
    }

    fn drain(&mut self) -> Vec<ServerPacket> {
        let mut out = Vec::new();
        for c in self.w.take_outbox() {
            match c {
                NetCmd::Send(k, b) if k == self.conn => {
                    let mut r = Reader::new(&b);
                    while let Ok(Some(p)) = ServerPacket::decode(&mut r) {
                        out.push(p);
                    }
                }
                NetCmd::Close(k) => self.w.closed(k),
                _ => {}
            }
        }
        out
    }

    fn enviar(&mut self, p: &ClientPacket) -> Vec<ServerPacket> {
        let mut q = ByteQueue::with_capacity(usize::MAX);
        p.encode(&mut q).unwrap();
        self.w.data(self.conn, q.as_slice());
        self.drain()
    }

    fn pj(&mut self) {
        self.conn = 1;
        self.w.accept(1, "10.9.0.1");
        self.drain();
        self.enviar(&ClientPacket::CreateNewAccount {
            user_name: "itemcta".into(),
            user_password: "clave".into(),
            user_email: "itemcta@example.com".into(),
            user_answer: "r".into(),
            user_question: 1,
        });
        self.conn = 2;
        self.w.accept(2, "10.9.0.2");
        self.drain();
        self.enviar(&ClientPacket::ConnectAccount {
            user_name: "itemcta".into(),
            user_password: "clave".into(),
        });
        self.enviar(&ClientPacket::LoginNewChar {
            user_name: "Pocionero".into(),
            account: "itemcta".into(),
            race: 1,
            gender: 1,
            class: 1,
            skills: [0u8; 27],
            homeland: 1,
            fuerza: 18,
            agilidad: 18,
            // D-079: 6..18 y suma <= 70 (reparto de 40 puntos desde 6).
            carisma: 6,
            constitucion: 10,
            inteligencia: 18,
            cabeza: 1,
        });
        self.ui = self.w.sock_slots[&self.conn];
        let u = &mut self.w.users[self.ui as usize];
        u.stats.elv = 10; // ya no es newbie: los objetos de Obj.dat no son de newbie.
        u.invent
            .object
            .iter_mut()
            .for_each(|o| *o = Default::default());
        u.invent.nro_items = 0;
        u.invent.weapon_eqp_obj_index = 0;
        u.invent.armour_eqp_obj_index = 0;
        u.invent.escudo_eqp_obj_index = 0;
        u.invent.casco_eqp_obj_index = 0;
        u.invent.municion_eqp_obj_index = 0;
        self.drain();
    }

    /// Deja vencidos los intervalos de usar y de golpe-usar.
    fn listo(&mut self) {
        let t = self.w.tactual();
        let c = &mut self.w.users[self.ui as usize].counters;
        c.timer_usar = t.wrapping_sub(100_000);
        c.timer_golpe_usar = t.wrapping_sub(100_000);
    }

    /// Pone `cant` unidades de `oi` en la casilla 1.
    fn dar(&mut self, oi: i16, cant: i16) {
        let u = &mut self.w.users[self.ui as usize];
        u.invent.object[0] = Default::default();
        u.invent.nro_items = 0;
        let ui = self.ui;
        assert!(self.w.meter_item_en_inventario(
            ui,
            Obj {
                obj_index: oi,
                amount: cant
            }
        ));
        assert_eq!(self.w.users[ui as usize].invent.object[0].obj_index, oi);
    }

    fn cant(&self) -> i16 {
        self.w.users[self.ui as usize].invent.object[0].amount
    }

    fn usar(&mut self) -> Vec<ServerPacket> {
        self.listo();
        self.enviar(&ClientPacket::UseItem { slot: 1 })
    }

    /// Doble clic del cliente: `EquipItem` y enseguida `UseItem`.
    fn doble_clic(&mut self) -> Vec<ServerPacket> {
        self.listo();
        let mut v = self.enviar(&ClientPacket::EquipItem { item_slot: 1 });
        v.extend(self.enviar(&ClientPacket::UseItem { slot: 1 }));
        v
    }

    /// Mueve al personaje a un mapa inseguro (`Pk = True`).
    fn a_zona_insegura(&mut self) {
        for m in 1..=self.w.num_maps() {
            if m == 34 || !self.w.map_info(m).unwrap().pk {
                continue;
            }
            for y in 30..70 {
                for x in 30..70 {
                    if self.w.legal_pos(m, x, y, false, true).unwrap_or(false) {
                        self.w.warp_user_char(self.ui, m, x, y, false).unwrap();
                        self.drain();
                        return;
                    }
                }
            }
        }
        panic!("no hay mapa inseguro");
    }

    fn matar(&mut self) {
        let ui = self.ui;
        self.w.user_die(ui);
        self.drain();
        assert_eq!(self.w.users[ui as usize].flags.muerto, 1);
    }
}

fn mensajes(v: &[ServerPacket]) -> Vec<String> {
    v.iter()
        .filter_map(|p| match p {
            ServerPacket::ConsoleMsg { chat, .. } => Some(chat.clone()),
            _ => None,
        })
        .collect()
}

fn dice(v: &[ServerPacket], texto: &str) -> bool {
    mensajes(v).iter().any(|m| m.contains(texto))
}

// ------------------------------------------------------------------ runa (D-071)

#[test]
fn runa_muerto_en_zona_insegura_lleva_a_nix_con_use_item() {
    let mut s = Srv::nuevo("");
    s.a_zona_insegura();
    s.matar();
    s.dar(RUNA, 1);
    // El cliente nuevo no manda EquipItem estando muerto: sólo UseItem (tecla U o doble clic).
    let v = s.usar();
    let p = s.w.users[s.ui as usize].pos;
    assert_eq!(p.map, 34, "no volvió a Nix (hogar 1): {p:?}");
    // Al lado del sacerdote de su ciudad de hogar, para que lo resucite.
    let sac =
        s.w.sacerdote_de(s.w.ciudad_hogar(s.ui))
            .expect("Nix no tiene sacerdote");
    assert!(
        (p.x - sac.x).abs() <= 2 && (p.y - sac.y).abs() <= 2,
        "lejos del sacerdote {sac:?}: {p:?}"
    );
    assert!(dice(&v, "sacerdote"), "{:?}", mensajes(&v));
    assert_eq!(
        s.w.users[s.ui as usize].flags.muerto, 1,
        "la runa no resucita"
    );
    assert_eq!(s.cant(), 1, "la runa no se gasta");
}

#[test]
fn runa_muerto_con_equip_item_del_exe_viejo_sin_doble_viaje() {
    let mut s = Srv::nuevo("");
    s.a_zona_insegura();
    s.matar();
    s.dar(RUNA, 1);
    let v = s.doble_clic();
    assert!(!dice(&v, "Estás muerto"), "{:?}", mensajes(&v));
    assert_eq!(s.w.users[s.ui as usize].pos.map, 34);
    // EquipItem tomó el intervalo de usar: el UseItem del mismo doble clic no la repite.
    assert_eq!(s.w.users[s.ui as usize].counters.failed_usage_attempts, 1);
}

#[test]
fn runa_vivo_sigue_exigiendo_zona_segura() {
    let mut s = Srv::nuevo("");
    s.a_zona_insegura();
    let antes = s.w.users[s.ui as usize].pos;
    s.dar(RUNA, 1);
    let v = s.usar();
    assert!(dice(&v, "dentro de una ciudad"), "{:?}", mensajes(&v));
    assert_eq!(s.w.users[s.ui as usize].pos, antes);
    // Vivo y en zona segura: como el VB6, a Nix (34, 40, 87).
    let ui = s.ui;
    s.w.warp_user_char(ui, 34, 60, 60, false).ok();
    let p = s.w.users[ui as usize].pos;
    if p.map == 34 && !s.w.map_info(34).unwrap().pk {
        s.usar();
        let p = s.w.users[ui as usize].pos;
        assert_eq!(p.map, 34);
        assert!((p.x - 40).abs() <= 1 && (p.y - 87).abs() <= 1, "{p:?}");
    }
}

#[test]
fn runa_no_saca_de_la_carcel_ni_anda_navegando() {
    let mut s = Srv::nuevo("");
    s.a_zona_insegura();
    s.matar();
    s.dar(RUNA, 1);
    let antes = s.w.users[s.ui as usize].pos;
    s.w.users[s.ui as usize].counters.pena = 5;
    let v = s.usar();
    assert!(dice(&v, "preso"), "{:?}", mensajes(&v));
    assert_eq!(s.w.users[s.ui as usize].pos, antes);
    s.w.users[s.ui as usize].counters.pena = 0;
    s.w.users[s.ui as usize].flags.navegando = 1;
    let v = s.usar();
    assert!(dice(&v, "navegas"), "{:?}", mensajes(&v));
    assert_eq!(s.w.users[s.ui as usize].pos, antes);
}

#[test]
fn runa_fiel_al_vb6_no_anda_muerto() {
    let mut s = Srv::nuevo("runa_muerto = false");
    s.a_zona_insegura();
    s.matar();
    s.dar(RUNA, 1);
    let antes = s.w.users[s.ui as usize].pos;
    // HandleEquipItem (Protocol.bas:2905): "Dead users can't equip items".
    let v = s.doble_clic();
    assert!(dice(&v, "Estás muerto"), "{:?}", mensajes(&v));
    assert_eq!(s.w.users[s.ui as usize].pos, antes);
}

// ------------------------------------------------------------------ poción violeta (D-072)

#[test]
fn violeta_cura_veneno_sin_estar_paralizado() {
    let mut s = Srv::nuevo("");
    s.dar(VIOLETA, 3);
    s.w.users[s.ui as usize].flags.envenenado = 1;
    let v = s.usar();
    assert!(dice(&v, "curado del envenenamiento"), "{:?}", mensajes(&v));
    assert_eq!(s.w.users[s.ui as usize].flags.envenenado, 0);
    assert_eq!(s.cant(), 2);
    // D-420: el mismo sonido y FX (2) que el hechizo "Curar veneno" (WAV 239 en
    // datos-editados, como V0.9).
    let wav = s.w.data.spells.get(1).unwrap().wav as u8;
    assert!(v.iter().any(|p| matches!(p, ServerPacket::PlayWave { wave, .. } if *wave == wav)), "{v:?}");
    assert!(v.iter().any(|p| matches!(p, ServerPacket::CreateFX { fx: 2, .. })), "{v:?}");
}

#[test]
fn violeta_ya_no_saca_la_paralisis_y_se_gasta_siempre() {
    // Como en AO (ao-libre InvUsuario.bas:1897-1902): se consume aunque no haya veneno.
    let mut s = Srv::nuevo("");
    s.dar(VIOLETA, 3);
    s.w.users[s.ui as usize].flags.paralizado = 1;
    s.usar();
    assert_eq!(s.w.users[s.ui as usize].flags.paralizado, 1);
    assert_eq!(s.cant(), 2);
    s.w.users[s.ui as usize].flags.paralizado = 0;
    s.usar();
    assert_eq!(s.cant(), 1);
}

#[test]
fn remover_paralisis_893_saca_la_paralisis() {
    // Obj 893 tiene TipoPocion=5 en Obj.dat; por su nombre es el Case 7, que en el VB6 nunca
    // llega a sacar la parálisis (Exit Sub en InvUsuario.bas:1153).
    let mut s = Srv::nuevo("");
    assert_eq!(s.w.obj(REMOVER_PARALISIS).unwrap().tipo_pocion, 5);
    s.dar(REMOVER_PARALISIS, 3);
    let v = s.usar();
    assert!(dice(&v, "Solo puedes utilizarla si estas paralizado"));
    assert_eq!(s.cant(), 3);
    s.w.users[s.ui as usize].flags.paralizado = 1;
    s.w.users[s.ui as usize].flags.envenenado = 1;
    let v = s.usar();
    assert!(v.iter().any(|p| matches!(p, ServerPacket::ParalizeOK)));
    assert_eq!(s.w.users[s.ui as usize].flags.paralizado, 0);
    assert_eq!(
        s.w.users[s.ui as usize].flags.envenenado, 1,
        "no cura veneno"
    );
    assert_eq!(s.cant(), 2);
}

// ------------------------------------------------------------------ /HOGAR (VB6)

/// Con `hogar_sacerdote = false`, `HanDleHogar` del VB6 (R-067): sólo muerto. La versión nueva
/// (D-074) se prueba en `tests/ciudades.rs` con los datos editados.
#[test]
fn hogar_fiel_al_vb6_solo_muerto() {
    // El ID 74 (Hogar) sólo existe con la numeración del fuente (D-064).
    let mut s = Srv::nuevo("cliente_sin_hogar = false\nhogar_sacerdote = false");
    let v = s.enviar(&ClientPacket::Hogar);
    assert!(dice(&v, "estando muerto"), "{:?}", mensajes(&v));
    assert_eq!(
        s.w.ciudad_hogar(s.ui).map,
        34,
        "sin la opción el hogar es Nix"
    );
}

#[test]
fn violeta_fiel_al_vb6_solo_saca_paralisis() {
    let mut s = Srv::nuevo("pocion_violeta_cura_veneno = false");
    s.dar(VIOLETA, 3);
    s.w.users[s.ui as usize].flags.envenenado = 1;
    let v = s.usar();
    // InvUsuario.bas:1136-1146.
    assert!(dice(&v, "Solo puedes utilizarla si estas paralizado"));
    assert_eq!(s.w.users[s.ui as usize].flags.envenenado, 1);
    assert_eq!(s.cant(), 3);
}

// ------------------------------------------------------------------ cada TipoPocion

#[test]
fn amarilla_y_verde_suben_agilidad_y_fuerza_con_duracion() {
    // InvUsuario.bas:1086-1113: + RandomNumber(MinModificador, MaxModificador), tope 35 (MAXATRIBUTOS).
    let mut s = Srv::nuevo("");
    for (oi, at) in [(AMARILLA, attr::AGILIDAD), (VERDE, attr::FUERZA)] {
        let o = s.w.obj(oi).unwrap().clone();
        assert_eq!(o.tipo_pocion, if oi == AMARILLA { 1 } else { 2 });
        s.dar(oi, 2);
        let antes = s.w.users[s.ui as usize].stats.user_atributos[(at - 1) as usize] as i32;
        let v = s.usar();
        let u = &s.w.users[s.ui as usize];
        let ahora = u.stats.user_atributos[(at - 1) as usize] as i32;
        assert!(
            ahora >= (antes + o.min_modificador as i32).min(35)
                && ahora <= (antes + o.max_modificador as i32).min(35),
            "{oi}: {antes} -> {ahora}"
        );
        assert!(u.flags.tomo_pocion);
        assert_eq!(u.flags.duracion_efecto, o.duracion_efecto);
        assert_eq!(s.cant(), 1);
        assert!(v.iter().any(|p| matches!(
            p,
            ServerPacket::Agilidad { .. } | ServerPacket::Fuerza { .. }
        )));
    }
}

#[test]
fn roja_cura_vida_con_tope() {
    // InvUsuario.bas:1115-1123.
    let mut s = Srv::nuevo("");
    s.dar(ROJA, 2);
    let o = s.w.obj(ROJA).unwrap().clone();
    {
        let st = &mut s.w.users[s.ui as usize].stats;
        st.max_hp = 200;
        st.min_hp = 10;
    }
    s.usar();
    let hp = s.w.users[s.ui as usize].stats.min_hp;
    assert!(
        hp >= 10 + o.min_modificador && hp <= 10 + o.max_modificador,
        "{hp}"
    );
    s.w.users[s.ui as usize].stats.min_hp = 199;
    s.usar();
    assert_eq!(s.w.users[s.ui as usize].stats.min_hp, 200);
    assert_eq!(s.cant(), 0);
}

#[test]
fn azul_recupera_mana_con_la_formula_del_vb6() {
    // InvUsuario.bas:1128: MinMAN + Porcentaje(MaxMAN, 4) + ELV \ 2 + 40 / ELV.
    let mut s = Srv::nuevo("");
    s.dar(AZUL, 1);
    {
        let st = &mut s.w.users[s.ui as usize].stats;
        st.max_man = 1000;
        st.min_man = 100;
        st.elv = 10;
    }
    s.usar();
    // 100 + 40 + 5 + 4 = 149.
    assert_eq!(s.w.users[s.ui as usize].stats.min_man, 149);
    assert_eq!(s.cant(), 0);
}

#[test]
fn pociones_sin_case_en_el_vb6_no_hacen_nada() {
    // TipoPocion 8 (Portal) y 9 (Anti-Estupidez) no tienen Case: no se gastan.
    let mut s = Srv::nuevo("pocion_anti_estupidez = false");
    for oi in [PORTAL, ANTI_ESTUPIDEZ] {
        s.dar(oi, 1);
        s.usar();
        assert_eq!(s.cant(), 1, "{oi}");
    }
    // Con las opciones por defecto el Portal (8) sigue sin hacer nada: no hay equivalente en
    // AO de referencia y nadie lo vende (D-083).
    let mut s = Srv::nuevo("");
    s.dar(PORTAL, 1);
    s.usar();
    assert_eq!(s.cant(), 1);
}

/// D-083: la Anti-Estupidez (obj 896, `TipoPocion=9`) cura la estupidez y se gasta siempre,
/// como la `TipoPocion=9` de AO20 y el hechizo `RemoverEstupidez` (modHechizos.bas).
#[test]
fn anti_estupidez_cura_la_estupidez() {
    let mut s = Srv::nuevo("");
    assert_eq!(s.w.obj(ANTI_ESTUPIDEZ).unwrap().tipo_pocion, 9);
    s.dar(ANTI_ESTUPIDEZ, 2);
    s.w.users[s.ui as usize].flags.estupidez = 1;
    let v = s.usar();
    assert_eq!(s.w.users[s.ui as usize].flags.estupidez, 0);
    assert!(v.iter().any(|p| matches!(p, ServerPacket::DumbNoMore)));
    assert!(dice(&v, "Te has curado de la estupidez."));
    assert_eq!(s.cant(), 1);
    // Sin estupidez también se gasta (como la violeta de D-072), sin mensaje.
    let v = s.usar();
    assert!(!dice(&v, "estupidez"));
    assert_eq!(s.w.users[s.ui as usize].invent.object[0].obj_index, 0);
}

/// D-573: 35 para todos, como el VB6. D-084: con `tope_atributo_doble`, 2× el atributo original
/// (`UserAtributosBackUP`) como AO 0.13
/// (ao-server InvUsuario.bas:1824/1847). El VB6 de CoverAO (InvUsuario.bas:1086-1113) sólo
/// topea en `MAXATRIBUTOS` = 35. Verde (obj 39): +1..+5; Amarilla (obj 36): +1..+10.
#[test]
fn pociones_de_atributo_con_tope_doble() {
    let f = (attr::FUERZA - 1) as usize;
    let a = (attr::AGILIDAD - 1) as usize;
    for (compat, tope) in [("tope_atributo_doble = true", true), ("", false)] {
        let mut s = Srv::nuevo(compat);
        {
            let st = &mut s.w.users[s.ui as usize].stats;
            st.user_atributos[f] = 12;
            st.user_atributos_backup[f] = 6;
            st.user_atributos[a] = 8;
            st.user_atributos_backup[a] = 6;
        }
        s.dar(VERDE, 1);
        s.usar();
        let fu = s.w.users[s.ui as usize].stats.user_atributos[f];
        if tope {
            // 12 + (1..5) > 2 × 6 ⇒ 12.
            assert_eq!(fu, 12);
        } else {
            assert!((13..=17).contains(&fu), "{fu}");
        }
        s.dar(AMARILLA, 1);
        s.usar();
        let ag = s.w.users[s.ui as usize].stats.user_atributos[a];
        if tope {
            // 8 + (1..10) con tope 12.
            assert!((9..=12).contains(&ag), "{ag}");
        } else {
            assert!((9..=18).contains(&ag), "{ag}");
        }
    }
}

/// D-081: `otRuna` y `otMapas` valían los dos 38 (Declares.bas:539-541). Los dos objetos con
/// `ObjType=38` (854 y 606) son runas; ningún objeto es un mapa.
#[test]
fn runa_y_mapas_no_comparten_tipo() {
    use ao_data::consts::obj_type::{OT_MAPAS, OT_RUNA};
    let s = Srv::nuevo("");
    assert_eq!(OT_RUNA, 38);
    assert_ne!(OT_MAPAS, OT_RUNA);
    assert_eq!(s.w.obj(854).unwrap().obj_type, OT_RUNA);
    assert_eq!(s.w.obj(606).unwrap().obj_type, OT_RUNA);
    assert!(s.w.data.objs.objs.iter().all(|o| o.obj_type != OT_MAPAS));
}

/// D-079: el cliente reparte 40 puntos desde 6 con tope 18 (frmCrearPersonaje.frm:1775-1789);
/// el VB6 sólo rechaza Fuerza 0 (TCP.bas:338-342).
#[test]
fn atributos_de_creacion_validados() {
    let mut s = Srv::nuevo("");
    let crear = |s: &mut Srv, k: i32, nombre: &str, a: [u8; 5]| -> (Vec<ServerPacket>, bool) {
        let cuenta = format!("attcta{k}");
        s.conn = 10 + 2 * k;
        s.w.accept(s.conn, &format!("10.9.1.{k}"));
        s.drain();
        s.enviar(&ClientPacket::CreateNewAccount {
            user_name: cuenta.clone(),
            user_password: "clave".into(),
            user_email: format!("{cuenta}@example.com"),
            user_answer: "r".into(),
            user_question: 1,
        });
        s.conn = 11 + 2 * k;
        s.w.accept(s.conn, &format!("10.9.2.{k}"));
        s.drain();
        s.enviar(&ClientPacket::ConnectAccount {
            user_name: cuenta.clone(),
            user_password: "clave".into(),
        });
        let v = s.enviar(&ClientPacket::LoginNewChar {
            user_name: nombre.into(),
            account: cuenta,
            race: if nombre == "Enanito" { 5 } else { 1 },
            gender: 1,
            class: 1,
            skills: [0u8; 27],
            homeland: 1,
            fuerza: a[0],
            agilidad: a[1],
            inteligencia: a[2],
            carisma: a[3],
            constitucion: a[4],
            cabeza: 1,
        });
        let creado = s.w.paths.charfile(nombre).exists();
        (v, creado)
    };
    let error = |v: &[ServerPacket]| {
        v.iter()
            .any(|p| matches!(p, ServerPacket::ErrorMsg { message } if message == "Atributos inválidos."))
    };
    // 18 × 5 = 90 > 70: rechazado.
    let (v, creado) = crear(&mut s, 1, "Tramposo", [18; 5]);
    assert!(error(&v) && !creado);
    // Uno por debajo de 6 o por encima de 18.
    let (v, creado) = crear(&mut s, 2, "Bajito", [5, 18, 18, 18, 11]);
    assert!(error(&v) && !creado);
    let (v, creado) = crear(&mut s, 3, "Altito", [19, 18, 18, 6, 9]);
    assert!(error(&v) && !creado);
    // Reparto completo (70) y con puntos sin gastar (30): válidos.
    let (v, creado) = crear(&mut s, 4, "Repartido", [18, 18, 18, 6, 10]);
    assert!(!error(&v) && creado);
    let (v, creado) = crear(&mut s, 5, "Ahorrador", [6; 5]);
    assert!(!error(&v) && creado);
    // D-571: un enano con la inteligencia en 6 (−7 de la raza) daba negativo y no se creaba.
    let (v, creado) = crear(&mut s, 7, "Enanito", [18, 18, 6, 10, 18]);
    assert!(!error(&v) && creado);
    // Sin la opción, como el VB6: acepta 18 × 5.
    let mut s = Srv::nuevo("validar_atributos_creacion = false");
    let (v, creado) = crear(&mut s, 6, "Viejito", [18; 5]);
    assert!(!error(&v) && creado);
    assert!(ao_game::tcp::atributos_creacion_validos(&[
        18, 18, 18, 10, 6
    ]));
    assert!(!ao_game::tcp::atributos_creacion_validos(&[
        18, 18, 18, 10, 7
    ]));
}

#[test]
fn manual_de_liderazgo_si_existe() {
    // TipoPocion 6: Liderazgo = 100 (InvUsuario.bas:1148-1150).
    let mut s = Srv::nuevo("");
    let n = s.w.data.objs.objs.len() as i16;
    let Some(oi) = (1..=n).find(|&i| {
        s.w.obj(i)
            .map(|o| o.obj_type == 11 && o.tipo_pocion == 6 && o.min_elv == 0)
            .unwrap_or(false)
    }) else {
        return; // Obj.dat tiene [OBJ1110] duplicado; puede quedar el pergamino.
    };
    s.dar(oi, 1);
    s.usar();
    assert_eq!(
        s.w.users[s.ui as usize].stats.user_skills[(skill::LIDERAZGO - 1) as usize],
        100
    );
    assert_eq!(s.cant(), 0);
}

#[test]
fn pociones_muerto_no_se_toman() {
    let mut s = Srv::nuevo("");
    s.matar();
    for oi in [ROJA, AZUL, VIOLETA, INVISIBILIDAD] {
        s.dar(oi, 1);
        let v = s.usar();
        assert!(dice(&v, "vivo"), "{oi}: {:?}", mensajes(&v));
        assert_eq!(s.cant(), 1, "{oi}");
    }
}

#[test]
fn pocion_de_invisibilidad() {
    // Case OtPOTSINVI (InvUsuario.bas:983-997).
    let mut s = Srv::nuevo("");
    s.dar(INVISIBILIDAD, 2);
    // D-647: donde la invisibilidad no funciona no se gasta.
    let mapa = s.w.users[s.ui as usize].pos.map;
    s.w.map_info_mut(mapa).unwrap().invi_sin_efecto = 1;
    s.usar();
    assert_eq!((s.w.users[s.ui as usize].flags.invisible, s.cant()), (0, 2));
    s.w.map_info_mut(mapa).unwrap().invi_sin_efecto = 0;
    let v = s.usar();
    let yo = s.w.users[s.ui as usize].ch.char_index;
    assert!(v.iter().any(|p| matches!(p, ServerPacket::SetInvisible { char_index, invisible: true } if *char_index == yo)), "se avisa: {v:?}");
    assert_eq!(s.w.users[s.ui as usize].flags.invisible, 1);
    assert_eq!(s.cant(), 1);
    let v = s.usar();
    assert!(dice(&v, "Ya estas Invisible"));
    assert_eq!(s.cant(), 1);
}

#[test]
fn intervalo_entre_pociones() {
    // IntervaloPermiteUsar + IntervaloPermiteGolpeUsar: dos UseItem seguidos, sólo uno toma.
    let mut s = Srv::nuevo("");
    s.dar(ROJA, 5);
    s.w.users[s.ui as usize].stats.max_hp = 500;
    s.usar();
    s.enviar(&ClientPacket::UseItem { slot: 1 });
    assert_eq!(s.cant(), 4);
}

#[test]
fn meditando_no_se_usan_items() {
    // HandleUseItem (Protocol.bas:2270): If .flags.Meditando Then Exit Sub.
    let mut s = Srv::nuevo("");
    s.dar(ROJA, 2);
    s.w.users[s.ui as usize].flags.meditando = true;
    s.usar();
    assert_eq!(s.cant(), 2);
}

// ------------------------------------------------------------------ barco (D-092)

/// D-092: con el barco en aguas abiertas no se puede bajar; al lado de la costa sí. VB6:
/// `Or .flags.Navegando = 1` deja bajar en cualquier lado (InvUsuario.bas:1347-1353).
#[test]
fn bajar_del_barco_solo_en_la_costa() {
    const BARCA: i16 = 474;
    let mut s = Srv::nuevo("");
    s.w.users[s.ui as usize].stats.user_skills[(skill::NAVEGACION - 1) as usize] = 100;
    let ui = s.ui;
    // Una baldosa de agua sin tierra al lado y otra de agua con tierra al lado.
    let (mut mar, mut costa) = (None, None);
    'buscar: for m in 1..=s.w.num_maps() {
        for y in 10..90 {
            for x in 10..90 {
                if !s.w.legal_pos(m, x, y, true, false).unwrap_or(false) {
                    continue;
                }
                let tierra = [(-1, 0), (1, 0), (0, -1), (0, 1)]
                    .iter()
                    .any(|(dx, dy)| s.w.legal_pos(m, x + dx, y + dy, false, true).unwrap_or(false));
                let agua_todo = [(-1, 0), (1, 0), (0, -1), (0, 1)]
                    .iter()
                    .all(|(dx, dy)| s.w.legal_pos(m, x + dx, y + dy, true, false).unwrap_or(false));
                if tierra && costa.is_none() {
                    costa = Some((m, x, y));
                } else if agua_todo && mar.is_none() {
                    mar = Some((m, x, y));
                }
                if mar.is_some() && costa.is_some() {
                    break 'buscar;
                }
            }
        }
    }
    let (mar, costa) = (mar.unwrap(), costa.unwrap());
    s.dar(BARCA, 1);
    s.w.warp_user_char(ui, mar.0, mar.1, mar.2, false).unwrap();
    s.w.users[ui as usize].flags.navegando = 1;
    s.drain();
    let v = s.usar();
    assert!(dice(&v, "costa"), "{:?}", mensajes(&v));
    assert_eq!(s.w.users[ui as usize].flags.navegando, 1);

    s.w.warp_user_char(ui, costa.0, costa.1, costa.2, false).unwrap();
    s.drain();
    let v = s.usar();
    assert_eq!(s.w.users[ui as usize].flags.navegando, 0, "{:?}", mensajes(&v));

    // Fiel al VB6: se baja en cualquier lado.
    s.w.opts.desembarcar_en_costa = false;
    s.w.warp_user_char(ui, mar.0, mar.1, mar.2, false).unwrap();
    s.w.users[ui as usize].flags.navegando = 1;
    s.drain();
    s.usar();
    assert_eq!(s.w.users[ui as usize].flags.navegando, 0);
}

/// D-107: la montura se usa en tierra. El VB6 pide agua al lado (copia la condición del barco,
/// InvUsuario.bas:1332-1341) y lejos del agua dice "No puedes montar en el mar.".
#[test]
fn montar_lejos_del_agua() {
    const MONTURA_ALTOS: i16 = 1342;
    let mut s = Srv::nuevo("");
    let ui = s.ui;
    s.w.users[ui as usize].raza = 1; // humano: "Altos" (RazaTipo=1)
    s.w.users[ui as usize].stats.user_skills[(skill::EQUITACION - 1) as usize] = 100;
    // Una baldosa de tierra sin agua alrededor, en un mapa de campo.
    let mut tierra = None;
    'buscar: for m in 1..=s.w.num_maps() {
        for y in 10..90 {
            for x in 10..90 {
                let ok = s.w.legal_pos(m, x, y, false, true).unwrap_or(false)
                    && s.w.tile(m, x, y).map(|t| t.trigger < 20).unwrap_or(false)
                    && [(-1, 0), (1, 0), (0, -1), (0, 1)]
                        .iter()
                        .all(|(dx, dy)| !s.w.legal_pos(m, x + dx, y + dy, true, false).unwrap_or(true));
                if ok {
                    tierra = Some((m, x, y));
                    break 'buscar;
                }
            }
        }
    }
    let (m, x, y) = tierra.unwrap();
    s.w.warp_user_char(ui, m, x, y, false).unwrap();
    s.dar(MONTURA_ALTOS, 1);
    s.drain();
    let v = s.usar();
    assert_eq!(s.w.users[ui as usize].flags.montando, 1, "{:?}", mensajes(&v));
    // Y se baja.
    s.usar();
    assert_eq!(s.w.users[ui as usize].flags.montando, 0);

    // Fiel al VB6: lejos del agua no deja.
    s.w.opts.montar_en_tierra = false;
    let v = s.usar();
    assert!(dice(&v, "montar en el mar"), "{:?}", mensajes(&v));
    assert_eq!(s.w.users[ui as usize].flags.montando, 0);
}

/// D-428 (pedido del dueño: "el comercio no sube al comprar o tiene una cuota muy baja"). El VB6
/// sube Comercio con 1 en 50 por operación desde el nivel 20 (`SubirSkill`, Comercio.bas:194);
/// con `comercio_sube_rapido` es 1 en 10. El tope por nivel no cambia.
#[test]
fn comercio_sube_mas_seguido() {
    let mut s = Srv::nuevo("");
    let ui = s.ui;
    let contar = |s: &mut Srv, rapido: bool| -> i32 {
        s.w.opts.comercio_sube_rapido = rapido;
        let u = &mut s.w.users[ui as usize];
        u.stats.elv = 40;
        u.flags.hambre = 0;
        u.flags.sed = 0;
        u.stats.user_skills[ao_data::consts::skill::COMERCIAR as usize - 1] = 0;
        for _ in 0..500 {
            s.w.subir_skill(ui, ao_data::consts::skill::COMERCIAR).unwrap();
        }
        s.w.users[ui as usize].stats.user_skills[ao_data::consts::skill::COMERCIAR as usize - 1] as i32
    };
    let lento = contar(&mut s, false);
    let rapido = contar(&mut s, true);
    // 500 operaciones: ≈10 puntos como el VB6, ≈50 con la opción.
    assert!((3..=20).contains(&lento), "VB6: {lento}");
    assert!(rapido >= 35, "rápido: {rapido}");
}

/// D-647: el Pendiente del Sacrificio cuida los objetos a cualquier nivel y con cualquier clase, y se rompe.
#[test]
fn el_pendiente_del_sacrificio_cuida_los_objetos() {
    const PENDIENTE: i16 = 1081;
    const HIERRO: i16 = 192;
    use ao_data::consts::class;
    for (clase, nivel, galeon, pendiente) in
        [(class::GUERRERO, 11, 0, true), (class::GUERRERO, 40, 0, true), (class::MERCENARIO, 40, 476, true), (class::GUERRERO, 40, 0, false)]
    {
        let mut s = Srv::nuevo("");
        s.a_zona_insegura();
        let ui = s.ui;
        let u = &mut s.w.users[ui as usize];
        (u.clase, u.stats.elv, u.invent.barco_obj_index) = (clase as i32, nivel, galeon);
        s.dar(HIERRO, 10);
        if pendiente {
            assert!(s.w.meter_item_en_inventario(ui, ao_game::inv::Obj { obj_index: PENDIENTE, amount: 1 }));
            let slot = s.w.users[ui as usize].invent.object.iter().position(|o| o.obj_index == PENDIENTE).unwrap() as u8 + 1;
            s.enviar(&ClientPacket::EquipItem { item_slot: slot });
            assert_eq!(s.w.users[ui as usize].invent.anillo_eqp_obj_index, PENDIENTE);
        }
        let p = s.w.users[ui as usize].pos;
        s.w.user_die(ui);
        s.w.flush_buffer(ui);
        let v = s.drain();
        let lleva = |s: &Srv, o: i16| s.w.users[ui as usize].invent.object.iter().any(|x| x.obj_index == o);
        assert_eq!((lleva(&s, HIERRO), lleva(&s, PENDIENTE)), (pendiente, false), "clase {clase} nivel {nivel}");
        assert_eq!(dice(&v, "Se rompió tu Pendiente del Sacrificio"), pendiente);
        let en_el_piso = (p.y - 15..=p.y + 15)
            .flat_map(|y| (p.x - 15..=p.x + 15).map(move |x| (x, y)))
            .any(|(x, y)| s.w.tile(p.map, x, y).is_ok_and(|t| t.obj_info.obj_index == PENDIENTE));
        assert!(!en_el_piso);
    }
}

/// D-647: al morir se va el efecto de las pociones de fuerza y agilidad, y el cliente se entera.
#[test]
fn al_morir_se_va_el_efecto_y_el_cliente_se_entera() {
    let mut s = Srv::nuevo("");
    s.dar(VERDE, 1);
    s.usar();
    let u = &s.w.users[s.ui as usize];
    let normal = u.stats.user_atributos_backup;
    assert!(u.flags.tomo_pocion && u.stats.user_atributos[0] > normal[0]);
    s.w.user_die(s.ui);
    s.w.flush_buffer(s.ui);
    let v = s.drain();
    assert!(v.iter().any(|p| matches!(p, ServerPacket::Fuerza { user_atributos } if *user_atributos == normal[0])), "{v:?}");
    assert!(v.iter().any(|p| matches!(p, ServerPacket::Agilidad { user_atributos } if *user_atributos == normal[1])));
    let u = &s.w.users[s.ui as usize];
    assert_eq!((u.flags.tomo_pocion, u.flags.duracion_efecto), (false, 0));
}

/// D-647: el Carro de Minería puesto cuida 70 de cada 100 minerales al morir; lo demás se cae igual.
#[test]
fn el_carro_de_mineria_cuida_los_minerales() {
    const CARRO: i16 = 880;
    const HIERRO: i16 = 192;
    for (nivel, carro) in [(12, true), (30, true), (30, false)] {
        let mut s = Srv::nuevo("");
        s.a_zona_insegura();
        let ui = s.ui;
        s.w.users[ui as usize].stats.elv = nivel;
        s.dar(HIERRO, 200);
        if carro {
            assert!(s.w.meter_item_en_inventario(ui, ao_game::inv::Obj { obj_index: CARRO, amount: 1 }));
            let slot = s.w.users[ui as usize].invent.object.iter().position(|o| o.obj_index == CARRO).unwrap() as u8 + 1;
            s.enviar(&ClientPacket::EquipItem { item_slot: slot });
            assert_eq!(s.w.users[ui as usize].invent.anillo_eqp_obj_index, CARRO);
        }
        // Con el `.exe` viejo hay casillas que no se ven: valen igual (D-439).
        s.w.users[ui as usize].invent.max_slots = 25;
        s.w.users[ui as usize].invent.object[29] = ao_game::user::UserObj { obj_index: HIERRO, amount: 100, ..Default::default() };
        s.w.users[ui as usize].invent.nro_items += 1;
        s.w.user_die(ui);
        let quedan: i16 = s.w.users[ui as usize].invent.object.iter().filter(|o| o.obj_index == HIERRO).map(|o| o.amount).sum();
        assert_eq!(quedan, if carro { 210 } else { 0 }, "nivel {nivel}");
    }
}

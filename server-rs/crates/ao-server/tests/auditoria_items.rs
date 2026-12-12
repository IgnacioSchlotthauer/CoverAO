//! Auditoría de `UseInvItem` / `EquiparInvItem` (InvUsuario.bas:599 y :904) por protocolo,
//! como los manda el cliente: doble clic = `EquipItem` + `UseItem` (frmMain.frm
//! `picInv_DblClick`), tecla "U" = `UseItem`.
//!
//! - D-071: la runa se usa muerto (`[compat] runa_muerto`).
//! - D-072: la poción violeta cura el veneno (`[compat] pocion_violeta_cura_veneno`).
//! - D-073: `/HOGAR` muerto lleva al sacerdote (`[compat] corregir_hogar`).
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
            carisma: 18,
            constitucion: 18,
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
    assert!(dice(&v, "Zona Segura"), "{:?}", mensajes(&v));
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

// ------------------------------------------------------------------ /HOGAR (D-073)

#[test]
fn hogar_muerto_lleva_al_sacerdote() {
    // El ID 74 (Hogar) sólo existe con la numeración del fuente (D-064).
    let mut s = Srv::nuevo("cliente_sin_hogar = false");
    let v = s.enviar(&ClientPacket::Hogar);
    assert!(dice(&v, "estando muerto"), "{:?}", mensajes(&v));
    s.a_zona_insegura();
    s.matar();
    s.enviar(&ClientPacket::Hogar);
    let p = s.w.users[s.ui as usize].pos;
    let sac = s.w.sacerdote_de(s.w.ciudad_hogar(s.ui)).unwrap();
    assert_eq!(p.map, sac.map);
    assert!(
        (p.x - sac.x).abs() <= 2 && (p.y - sac.y).abs() <= 2,
        "{sac:?}: {p:?}"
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
    let mut s = Srv::nuevo("");
    for oi in [PORTAL, ANTI_ESTUPIDEZ] {
        s.dar(oi, 1);
        s.usar();
        assert_eq!(s.cant(), 1, "{oi}");
    }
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
    s.usar();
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

//! NPCs: tipo `npc` (Declares.bas:1236-1388) y MODULO_NPCs.bas (OpenNPC, MakeNPCChar,
//! MoveNPCChar, QuitarNPC, SpawnNpc, CrearNPC).

use crate::areas::{AreaInfo, USER_NUEVO};
use crate::send::SendTarget;
use crate::user::Char;
use crate::world::World;
use ao_data::consts::{MAX_INVENTORY_SLOTS, MAX_NPC_INVENTORY_SLOTS};
use ao_data::conv::{vb, vi, vl};
use ao_data::maps::WorldPos;
use ao_protocol::ServerPacket;
use vb6compat::strings::read_field;
use vb6compat::{VbError, VbResult};

/// `MAXNPCS` (Declares.bas:285).
pub const MAXNPCS: i16 = 10000;
/// `MAXSPAWNATTEMPS` (Declares.bas:46).
pub const MAXSPAWNATTEMPS: i32 = 60;
/// `SND_WARP` (Declares.bas:470).
pub const SND_WARP: u8 = 3;
/// `FXIDs.FXWARP` (Declares.bas:172).
pub const FXWARP: i16 = 1;

/// D-080: probabilidad de drop del tercer campo de `ObjN=idx-cant-prob` (en %, 0 a 100), o
/// `None` si la línea tiene sólo dos campos. No se usa `ReadField(3, ...)`: con dos campos el
/// `ReadField` del VB6 vuelve a empezar y devuelve el primero.
pub fn prob_tirar_dat(ln: &str) -> Option<u8> {
    let campo = ln.splitn(3, '-').nth(2)?;
    let v = vb6compat::strings::val(campo);
    Some(v.round().clamp(0.0, 100.0) as u8)
}

/// `TipoAI` (AI_NPC.bas:32).
pub mod tipo_ai {
    pub const ESTATICO: i32 = 1;
    pub const MUEVE_AL_AZAR: i32 = 2;
    pub const NPC_MALO_ATACA_USERS_BUENOS: i32 = 3;
    pub const NPC_DEFENSA: i32 = 4;
    pub const GUARDIAS_ATACAN_CRIMINALES: i32 = 5;
    pub const SIGUE_AMO: i32 = 8;
    pub const NPC_ATACA_NPC: i32 = 9;
    pub const NPC_PATHFINDING: i32 = 10;
}

/// `NPCStats`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NpcStats {
    pub alineacion: i16,
    pub max_hp: i32,
    pub min_hp: i32,
    pub max_hit: i16,
    pub min_hit: i16,
    pub def: i16,
    pub def_m: i16,
}

/// `NpcCounters`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NpcCounters {
    pub paralisis: i16,
    /// D-291: tics de IA que le quedan al veneno y tics desde el último daño.
    pub veneno_restante: i16,
    pub veneno: i16,
    /// D-649: lo envenenó una flecha (`ai_npc::VENENO_DE_FLECHA_TOPE`).
    pub veneno_de_flecha: bool,
    pub tiempo_existencia: i32,
    /// D-454: `(paralizado, inmovilizado, paralisis)` del último `EstadoNpc` avisado
    /// (`estado_npc`).
    pub paralisis_avisada: (u8, u8, i16),
    /// D-593: hasta cuándo (`TActual`) un jefe no se deja frenar otra vez.
    pub resiste_hasta: Option<i32>,
}

/// `NPCFlags`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NpcFlags {
    /// D-411: `GetTickCount` desde el que un golpe con nudillos puede volver a paralizarlo.
    pub golpe_paraliza_hasta: u32,
    pub afecta_paralisis: u8,
    pub domable: i16,
    pub respawn: u8,
    pub npc_active: bool,
    pub follow: bool,
    pub faccion: u8,
    pub ataca_doble: u8,
    pub lanza_spells: u8,
    pub exp_count: i32,
    pub old_movement: i32,
    pub old_hostil: u8,
    pub agua_valida: u8,
    pub tierra_invalida: u8,
    pub sound: i16,
    pub attacked_by: i16,
    pub attacked_first_by: String,
    pub backup: u8,
    pub respawn_orig_pos: u8,
    /// D-509: `ReapareceMin=` (no está en el VB6): minutos que tarda en volver un jefe muerto.
    pub reaparece_min: i16,
    pub envenenado: u8,
    pub paralizado: u8,
    pub inmovilizado: u8,
    pub invisible: u8,
    pub maldicion: u8,
    pub bendicion: u8,
    pub snd1: i16,
    pub snd2: i16,
    pub snd3: i16,
}

/// `tCriaturasEntrenador`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CriaturaEntrenador {
    pub npc_index: i16,
    pub npc_name: String,
    pub tmp_index: i16,
}

/// `NpcPathFindingInfo`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PathFindingInfo {
    pub path: Vec<(i16, i16)>,
    pub target: (i16, i16),
    pub path_lenght: i16,
    pub cur_pos: i16,
    pub target_user: i16,
    pub no_path: bool,
}

/// D-441: casillas del inventario de un NPC según cuántos objetos le da NPCs.dat: 25 como el
/// VB6 (que con más de 25 corta con error 9), o 50 con `[compat] tiendas_de_50` para los que
/// tienen más de 25.
pub fn capacidad_npc_inv(tiendas_de_50: bool, nro_items: i16) -> u8 {
    if tiendas_de_50 && nro_items > MAX_INVENTORY_SLOTS as i16 {
        MAX_NPC_INVENTORY_SLOTS
    } else {
        MAX_INVENTORY_SLOTS
    }
}

/// Inventario de NPC (mismo tipo `Inventario` que el usuario; sólo se usan los objetos).
/// D-441: lugar para 50; [`NpcInvent::capacidad`] dice cuántas casillas usa (25 como en el
/// VB6, o 50 con `[compat] tiendas_de_50` si NPCs.dat le da más de 25 objetos).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NpcInvent {
    pub object: [crate::user::UserObj; MAX_NPC_INVENTORY_SLOTS as usize],
    pub nro_items: i16,
    /// `Invent.ArmourEqpSlot`: los pretorianos lo usan como "alcoba".
    pub armour_eqp_slot: u8,
    /// D-441: casillas en uso (`MAX_INVENTORY_SLOTS` o `MAX_NPC_INVENTORY_SLOTS`): las que se
    /// mandan al abrir el comercio y donde puede caer lo que le venden.
    pub capacidad: u8,
}

impl Default for NpcInvent {
    fn default() -> Self {
        Self {
            object: [crate::user::UserObj::default(); MAX_NPC_INVENTORY_SLOTS as usize],
            nro_items: 0,
            armour_eqp_slot: 0,
            capacidad: MAX_INVENTORY_SLOTS,
        }
    }
}

/// `npc` (Declares.bas:1328).
#[derive(Debug, Clone, Default)]
pub struct Npc {
    pub name: String,
    pub ch: Char,
    pub desc: String,
    pub npc_type: i32,
    /// D-440: `Familia=` de `NPCs.dat` (ver [`ao_data::consts::familia`]); 0 = ninguna.
    pub familia: u8,
    pub numero: i16,
    pub inv_respawn: u8,
    pub comercia: i16,
    pub target: i32,
    pub target_npc: i32,
    pub tipo_items: i16,
    pub veneno: u8,
    pub pos: WorldPos,
    pub old_pos: WorldPos,
    pub orig: WorldPos,
    pub skill_domar: i16,
    pub movement: i32,
    pub attackable: u8,
    pub hostile: u8,
    pub poder_ataque: i32,
    pub poder_evasion: i32,
    pub give_exp: i32,
    pub give_gld: i32,
    pub stats: NpcStats,
    pub flags: NpcFlags,
    pub contadores: NpcCounters,
    pub invent: NpcInvent,
    pub can_attack: u8,
    /// D-431: cuándo pegó o tiró un hechizo por última vez (`npc_golpe_sin_doble`).
    pub ultimo_ataque: Option<i32>,
    pub nro_expresiones: u8,
    /// `Expresiones(1 To NroExpresiones)`; `ReDim` sólo si `NroExpresiones > 0`.
    pub expresiones: Vec<String>,
    pub nro_spells: u8,
    /// `Spells(1 To LanzaSpells)`.
    pub spells: Vec<i16>,
    pub nro_criaturas: i16,
    pub criaturas: Vec<CriaturaEntrenador>,
    pub maestro_user: i16,
    pub maestro_npc: i16,
    pub mascotas: i16,
    pub pfinfo: PathFindingInfo,
    pub areas_info: AreaInfo,
    /// Guardia defensor de una ciudad por facción (D-120); no existe en el VB6.
    pub defensa: crate::guardias::DefensaGuardia,
    /// D-423: hechizos lanzados desde el último control (paralizar, inmovilizar, debilitar).
    pub hechizos_sin_control: u8,
    /// D-524: daño que le hizo cada usuario a un jefe (con peso, ver `jefes.rs`).
    pub amenaza: Vec<(i16, i64)>,
    /// D-621: quiénes le pegaron, en orden (`foco.rs`).
    pub foco: crate::foco::Foco,
    /// D-535: las criaturas que llama en la pelea (`invocadores.rs`).
    pub invoca: crate::invocadores::Invocador,
    /// D-536: el ataque en el piso de los jefes (`zonas.rs`).
    pub zona: crate::zonas::AtaqueZona,
    /// D-537: cómo pelea una criatura común (`astutas.rs`).
    pub astucia: crate::astutas::Astucia,
    /// Cuántas criaturas nacieron en este lugar de la lista: para saber si sigue siendo la misma.
    pub nacio: u32,
}

impl Npc {
    /// Envenena a la criatura (o renueva el veneno). Devuelve si ya estaba envenenada. Una flecha no le suma fuerza
    /// al veneno de un hechizo, que no tiene tope.
    pub(crate) fn envenenar(&mut self, fuerza: u8, con_flecha: bool) -> bool {
        let ya = self.flags.envenenado;
        let c = &mut self.contadores;
        if ya == 0 || !con_flecha || c.veneno_de_flecha {
            self.flags.envenenado = ya.max(fuerza);
            c.veneno_de_flecha = con_flecha;
        }
        c.veneno_restante = crate::ai_npc::VENENO_NPC_TICS;
        ya != 0
    }
}

impl World {
    /// `Npclist(i)` con chequeo de rango (error 9).
    pub fn npc(&self, i: i32) -> VbResult<&Npc> {
        if (1..=MAXNPCS as i32).contains(&i) {
            Ok(&self.npcs[i as usize])
        } else {
            Err(VbError::SubscriptOutOfRange)
        }
    }

    /// `NextOpenNPC` (MODULO_NPCs.bas:583).
    pub fn next_open_npc(&self) -> i16 {
        let mut i: i32 = 1;
        while i <= MAXNPCS as i32 {
            if !self.npcs[i as usize].flags.npc_active {
                break;
            }
            i += 1;
        }
        i as i16
    }

    /// `OpenNPC` (MODULO_NPCs.bas:714). Devuelve 0 si `NPC<n>` no existe y `MAXNPCS+1` si
    /// no hay lugar. Los errores de conversión (`Val` → tipo entero) se propagan como en el
    /// VB6 (no tiene `On Error`); el NPC queda a medio cargar.
    pub fn open_npc(&mut self, npc_number: i16, respawn: bool) -> VbResult<i16> {
        let drop_por_objeto = self.opts.drop_probabilidad_por_objeto;
        let tiendas_de_50 = self.opts.tiendas_de_50;
        let mult_exp = self.multiplicador_exp();
        let mult_oro = self.multiplicador_oro();
        let Some(leer) = self.data.npcs_dat.as_ref() else {
            // `LeerNPCs` sin inicializar ⇒ "Object variable not set" (91).
            return Err(VbError::ObjectNotSet);
        };
        let sec = format!("NPC{npc_number}");
        if !leer.key_exists(&sec) {
            return Ok(0);
        }
        let npc_index = self.next_open_npc();
        if npc_index > MAXNPCS {
            return Ok(npc_index);
        }
        let g = |k: &str| leer.get_value(&sec, k);
        let n = &mut self.npcs[npc_index as usize];
        n.numero = npc_number;
        n.hechizos_sin_control = crate::hechizos_npc::LANZAMIENTOS_ENTRE_CONTROLES;
        n.amenaza.clear();
        n.foco = Default::default();
        n.nacio = n.nacio.wrapping_add(1);
        n.name = g("Name");
        n.desc = g("Desc");
        n.movement = vl(&g("Movement"))?;
        n.flags.old_movement = n.movement;
        n.flags.agua_valida = vb(&g("AguaValida"))?;
        n.flags.tierra_invalida = vb(&g("TierraInValida"))?;
        n.flags.faccion = vb(&g("Faccion"))?;
        n.flags.ataca_doble = vb(&g("AtacaDoble"))?;
        n.npc_type = vl(&g("NpcType"))?;
        n.familia = ao_data::consts::familia::desde_texto(&g("Familia"));
        n.ch.body = vi(&g("Body"))?;
        n.ch.head = vi(&g("Head"))?;
        // D-290: equipo a la vista (no existe en el VB6, que manda 0): índices de `armas.dat`,
        // `escudos.dat` y `Cascos.ind` del cliente, como `WeaponAnim`/`ShieldAnim`/`CascoAnim`
        // de un jugador. Sin la clave, 0 (nada), como antes.
        n.ch.weapon_anim = vi(&g("Arma"))?;
        n.ch.shield_anim = vi(&g("Escudo"))?;
        n.ch.casco_anim = vi(&g("Casco"))?;
        n.ch.heading = vl(&g("Heading"))?;
        n.attackable = vb(&g("Attackable"))?;
        n.comercia = vi(&g("Comercia"))?;
        n.hostile = vb(&g("Hostile"))?;
        n.flags.old_hostil = n.hostile;
        // `.GiveEXP = Val(...) * 200` (Double → Long); el 200 se cambia en Server.ini (D-504).
        n.give_exp = vb6compat::num::clng(vb6compat::strings::val(&g("GiveEXP")) * mult_exp)?;
        n.flags.exp_count = n.give_exp;
        n.veneno = vb(&g("Veneno"))?;
        n.flags.domable = vi(&g("Domable"))?;
        // `* 40` en el VB6; se cambia en Server.ini (D-506).
        n.give_gld = vb6compat::num::clng(vb6compat::strings::val(&g("GiveGLD")) * mult_oro)?;
        n.poder_ataque = vl(&g("PoderAtaque"))?;
        n.poder_evasion = vl(&g("PoderEvasion"))?;
        n.inv_respawn = vb(&g("InvReSpawn"))?;
        n.stats.max_hp = vl(&g("MaxHP"))?;
        n.stats.min_hp = vl(&g("MinHP"))?;
        n.stats.max_hit = vi(&g("MaxHIT"))?;
        n.stats.min_hit = vi(&g("MinHIT"))?;
        n.stats.def = vi(&g("DEF"))?;
        n.stats.def_m = vi(&g("DEFm"))?;
        n.stats.alineacion = vi(&g("Alineacion"))?;
        n.invent.nro_items = vi(&g("NROITEMS"))?;
        n.invent.capacidad = capacidad_npc_inv(tiendas_de_50, n.invent.nro_items);
        if n.invent.nro_items > 0 {
            for i in 1..=n.invent.nro_items as i32 {
                if i > n.invent.capacidad as i32 {
                    return Err(VbError::SubscriptOutOfRange);
                }
                let ln = g(&format!("Obj{i}"));
                let o = &mut n.invent.object[(i - 1) as usize];
                o.prob_tirar = 9;
                o.obj_index = vi(&read_field(1, &ln, 45))?;
                o.amount = vi(&read_field(2, &ln, 45))?;
                // D-080: tercer campo opcional con la probabilidad en %.
                if drop_por_objeto {
                    if let Some(p) = prob_tirar_dat(&ln) {
                        o.prob_tirar = p;
                    }
                }
            }
        }
        n.flags.lanza_spells = vb(&g("LanzaSpells"))?;
        if n.flags.lanza_spells > 0 {
            n.spells = vec![0; n.flags.lanza_spells as usize];
        }
        for i in 1..=n.flags.lanza_spells as usize {
            n.spells[i - 1] = vi(&g(&format!("Sp{i}")))?;
        }
        if n.npc_type == ao_data::consts::npc_type::ENTRENADOR as i32 {
            n.nro_criaturas = vi(&g("NroCriaturas"))?;
            // `ReDim .Criaturas(1 To NroCriaturas)` con NroCriaturas < 1 ⇒ error 9.
            if n.nro_criaturas < 1 {
                return Err(VbError::SubscriptOutOfRange);
            }
            n.criaturas = vec![CriaturaEntrenador::default(); n.nro_criaturas as usize];
            for i in 1..=n.nro_criaturas as usize {
                // String → Integer implícito: CInt estricto.
                n.criaturas[i - 1].npc_index = vb6compat::strings::cint_str(&g(&format!("CI{i}")))?;
                n.criaturas[i - 1].npc_name = g(&format!("CN{i}"));
            }
        }
        n.flags.npc_active = true;
        n.flags.respawn = if respawn { vb(&g("ReSpawn"))? } else { 1 };
        n.flags.backup = vb(&g("BackUp"))?;
        n.flags.respawn_orig_pos = vb(&g("OrigPos"))?;
        n.flags.reaparece_min = vi(&g("ReapareceMin"))?;
        n.zona = crate::zonas::AtaqueZona {
            tipo: vb(&g("ZonaTipo"))?,
            forma: vb(&g("ZonaForma"))?,
            radio: vi(&g("ZonaRadio"))?.clamp(0, 4),
            cada: vl(&g("ZonaCada"))?,
            aviso: vl(&g("ZonaAviso"))?,
            dano: vl(&g("ZonaDano"))?,
            dura: vl(&g("ZonaDura"))?,
            furia: vl(&g("ZonaFuria"))? as i64,
            frase: g("ZonaFrase"),
            frase_furia: g("FuriaFrase"),
            ..Default::default()
        };
        n.astucia = crate::astutas::Astucia {
            manada: vb(&g("Manada"))? != 0,
            huye: vi(&g("Huye"))?,
            se_suelta: vi(&g("SeSuelta"))?,
            cura: vi(&g("CuraAliados"))?,
            ..Default::default()
        };
        n.invoca = crate::invocadores::Invocador {
            npc: vi(&g("InvocaNpc"))?,
            cuantos: vi(&g("InvocaCuantos"))?.max(1),
            cada: vl(&g("InvocaCada"))?,
            libera: vl(&g("InvocaLibera"))?,
            cura: vl(&g("InvocaCura"))?,
            protege: vb(&g("InvocaProtege"))? != 0,
            distancia: vi(&g("GuardaDistancia"))?,
            frase_llama: g("InvocaFrase"),
            frase_libera: g("LiberaFrase"),
            frase_sola: g("SolaFrase"),
            ..Default::default()
        };
        n.flags.afecta_paralisis = vb(&g("AfectaParalisis"))?;
        n.flags.snd1 = vi(&g("Snd1"))?;
        n.flags.snd2 = vi(&g("Snd2"))?;
        n.flags.snd3 = vi(&g("Snd3"))?;
        n.nro_expresiones = vb(&g("NROEXP"))?;
        if n.nro_expresiones > 0 {
            n.expresiones = vec![String::new(); n.nro_expresiones as usize];
        }
        for i in 1..=n.nro_expresiones as usize {
            n.expresiones[i - 1] = g(&format!("Exp{i}"));
        }
        n.tipo_items = vi(&g("TipoItems"))?;
        if npc_index > self.last_npc {
            self.last_npc = npc_index;
        }
        self.num_npcs += 1;
        Ok(npc_index)
    }

    /// `MakeNPCChar` (MODULO_NPCs.bas:457).
    pub fn make_npc_char(
        &mut self,
        to_map: bool,
        snd_index: i16,
        npc_index: i16,
        map: i16,
        x: i16,
        y: i16,
    ) -> VbResult<()> {
        if self.npc(npc_index as i32)?.ch.char_index == 0 {
            let ci = self.next_open_char_index();
            self.npcs[npc_index as usize].ch.char_index = ci;
            *self.char_list_mut(ci)? = npc_index;
        }
        self.tile_mut(map, x, y)?.npc_index = npc_index;
        if !to_map {
            let color = self.color_npc(npc_index, map);
            let n = &self.npcs[npc_index as usize];
            let p = ServerPacket::CharacterCreate {
                char_index: n.ch.char_index,
                body: n.ch.body,
                head: n.ch.head,
                heading: crate::send::to_u8(n.ch.heading),
                x: crate::send::to_u8(x as i32),
                y: crate::send::to_u8(y as i32),
                weapon: n.ch.weapon_anim,
                shield: n.ch.shield_anim,
                helmet: n.ch.casco_anim,
                fx: 0,
                fx_loops: 0,
                name: n.name.clone(),
                criminal: 0,
                privileges: color,
            };
            self.write(snd_index, &p);
            self.write_estado_npc(snd_index, npc_index);
            self.flush_buffer(snd_index);
        } else {
            self.agregar_npc(npc_index)?;
        }
        Ok(())
    }

    /// `ChangeNPCChar` (MODULO_NPCs.bas:484).
    pub fn change_npc_char(&mut self, npc_index: i16, body: i16, head: i16, heading: i32) {
        if npc_index > 0 {
            let c = &mut self.npcs[npc_index as usize].ch;
            c.body = body;
            c.head = head;
            c.heading = heading;
            let p = ServerPacket::CharacterChange {
                char_index: c.char_index,
                body,
                head,
                heading: crate::send::to_u8(heading),
                weapon: c.weapon_anim,
                shield: c.shield_anim,
                helmet: c.casco_anim,
                fx: 0,
                fx_loops: 0,
            };
            self.send_data(SendTarget::ToNPCArea, npc_index, &p);
        }
    }

    /// `EraseNPCChar` (MODULO_NPCs.bas:496).
    pub fn erase_npc_char(&mut self, npc_index: i16) -> VbResult<()> {
        let ci = self.npcs[npc_index as usize].ch.char_index;
        if ci != 0 {
            *self.char_list_mut(ci)? = 0;
        }
        if ci == self.last_char {
            loop {
                if self.char_list_get(self.last_char)? > 0 {
                    break;
                }
                self.last_char -= 1;
                if self.last_char <= 1 {
                    break;
                }
            }
        }
        let pos = self.npcs[npc_index as usize].pos;
        self.tile_mut(pos.map, pos.x, pos.y)?.npc_index = 0;
        self.send_data(
            SendTarget::ToNPCArea,
            npc_index,
            &ServerPacket::CharacterRemove { char_index: ci },
        );
        self.npcs[npc_index as usize].ch.char_index = 0;
        self.num_chars -= 1;
        Ok(())
    }

    /// `MoveNPCChar` (MODULO_NPCs.bas:523). Tiene `On Error GoTo errh` ⇒ los errores sólo se
    /// loguean.
    pub fn move_npc_char(&mut self, npc_index: i16, n_heading: u8) {
        if let Err(e) = self.move_npc_char_inner(npc_index, n_heading) {
            tracing::error!("Error en move npc {npc_index} ({e:?})");
        }
    }

    fn move_npc_char_inner(&mut self, npc_index: i16, n_heading: u8) -> VbResult<()> {
        let mut npos = self.npc(npc_index as i32)?.pos;
        crate::gamelogic::head_to_pos(n_heading as i32, &mut npos);
        let (pos, agua_valida, tierra_invalida, maestro_user, movement) = {
            let n = &self.npcs[npc_index as usize];
            (
                n.pos,
                n.flags.agua_valida,
                n.flags.tierra_invalida,
                n.maestro_user,
                n.movement,
            )
        };
        if self.legal_pos_npc(pos.map, npos.x, npos.y, agua_valida == 1)? {
            if agua_valida == 0 && self.hay_agua(pos.map, npos.x, npos.y) {
                return Ok(());
            }
            if tierra_invalida == 1 && !self.hay_agua(pos.map, npos.x, npos.y) {
                return Ok(());
            }
            let ci = self.npcs[npc_index as usize].ch.char_index;
            self.send_data(
                SendTarget::ToNPCArea,
                npc_index,
                &ServerPacket::CharacterMove {
                    char_index: ci,
                    x: crate::send::to_u8(npos.x as i32),
                    y: crate::send::to_u8(npos.y as i32),
                },
            );
            let ui = self.tile(pos.map, npos.x, npos.y)?.user_index;
            if ui > 0 {
                let upos = self.user(ui as i32)?.pos;
                self.tile_mut(upos.map, upos.x, upos.y)?.user_index = 0;
                {
                    let u = &mut self.users[ui as usize];
                    u.pos.x = pos.x;
                    u.pos.y = pos.y;
                }
                let upos = self.users[ui as usize].pos;
                self.tile_mut(upos.map, upos.x, upos.y)?.user_index = ui;
                let uci = self.users[ui as usize].ch.char_index;
                self.send_data(
                    SendTarget::ToPCAreaButIndex,
                    ui,
                    &ServerPacket::CharacterMove {
                        char_index: uci,
                        x: crate::send::to_u8(upos.x as i32),
                        y: crate::send::to_u8(upos.y as i32),
                    },
                );
                let inv = crate::gamelogic::invert_heading(n_heading as i32);
                self.write(
                    ui,
                    &ServerPacket::ForceCharMove {
                        direccion: crate::send::to_u8(inv),
                    },
                );
            }
            self.tile_mut(pos.map, pos.x, pos.y)?.npc_index = 0;
            {
                let n = &mut self.npcs[npc_index as usize];
                n.old_pos = n.pos;
                n.pos = npos;
                n.ch.heading = n_heading as i32;
            }
            self.tile_mut(pos.map, npos.x, npos.y)?.npc_index = npc_index;
            self.check_update_needed_npc(npc_index, n_heading)?;
        } else if maestro_user == 0 && movement == tipo_ai::NPC_PATHFINDING {
            self.npcs[npc_index as usize].pfinfo.path_lenght = 0;
        }
        Ok(())
    }

    /// `QuitarMascota` (MODULO_NPCs.bas:47).
    pub fn quitar_mascota(&mut self, user_index: i16, npc_index: i16) {
        let u = &mut self.users[user_index as usize];
        for i in 0..u.mascotas_index.len() {
            if u.mascotas_index[i] == npc_index {
                u.mascotas_index[i] = 0;
                u.mascotas_type[i] = 0;
                u.nro_mascotas -= 1;
                break;
            }
        }
    }

    /// `QuitarNPC` (MODULO_NPCs.bas:301). Errores ⇒ `LogError` y salir.
    pub fn quitar_npc(&mut self, npc_index: i16) {
        if let Err(e) = self.quitar_npc_inner(npc_index) {
            tracing::error!("Error en QuitarNPC ({e:?})");
        }
    }

    fn quitar_npc_inner(&mut self, npc_index: i16) -> VbResult<()> {
        self.npc(npc_index as i32)?;
        self.quitar_invocadas(npc_index); // D-535
        self.npcs[npc_index as usize].flags.npc_active = false;
        let pos = self.npcs[npc_index as usize].pos;
        if self.in_map_bounds(pos.map, pos.x, pos.y) {
            self.erase_npc_char(npc_index)?;
        }
        // ResetNpcInv (Modulo_InventANDobj.bas:133).
        {
            let n = &mut self.npcs[npc_index as usize];
            n.invent.nro_items = 0;
            n.invent.capacidad = MAX_INVENTORY_SLOTS;
            for o in n.invent.object.iter_mut() {
                o.obj_index = 0;
                o.amount = 0;
            }
            n.inv_respawn = 0;
            // ResetNpcFlags.
            let f = &mut n.flags;
            f.afecta_paralisis = 0;
            f.agua_valida = 0;
            f.attacked_by = 0;
            f.attacked_first_by.clear();
            f.backup = 0;
            f.bendicion = 0;
            f.domable = 0;
            f.envenenado = 0;
            f.faccion = 0;
            f.follow = false;
            f.ataca_doble = 0;
            f.lanza_spells = 0;
            f.invisible = 0;
            f.maldicion = 0;
            f.old_hostil = 0;
            f.old_movement = 0;
            f.paralizado = 0;
            f.inmovilizado = 0;
            f.golpe_paraliza_hasta = 0;
            f.respawn = 0;
            f.respawn_orig_pos = 0;
            f.reaparece_min = 0;
            f.snd1 = 0;
            f.snd2 = 0;
            f.snd3 = 0;
            f.tierra_invalida = 0;
            // ResetNpcCounters.
            n.contadores = NpcCounters::default();
        }
        // ResetNpcMainInfo.
        let (mu, mn) = {
            let n = &mut self.npcs[npc_index as usize];
            n.attackable = 0;
            n.can_attack = 0;
            n.comercia = 0;
            n.give_exp = 0;
            n.give_gld = 0;
            n.hostile = 0;
            n.inv_respawn = 0;
            (n.maestro_user, n.maestro_npc)
        };
        if mu > 0 {
            self.quitar_mascota(mu, npc_index);
        }
        if mn > 0 {
            self.npcs[mn as usize].mascotas -= 1;
        }
        {
            let n = &mut self.npcs[npc_index as usize];
            n.maestro_user = 0;
            n.maestro_npc = 0;
            n.mascotas = 0;
            n.movement = 0;
            n.name.clear();
            n.npc_type = 0;
            n.numero = 0;
            n.orig = WorldPos::default();
            n.poder_ataque = 0;
            n.poder_evasion = 0;
            n.pos = WorldPos::default();
            n.skill_domar = 0;
            n.target = 0;
            n.target_npc = 0;
            n.tipo_items = 0;
            n.veneno = 0;
            n.desc.clear();
            // D-120 (no existe en el VB6).
            n.defensa = Default::default();
            // `For j = 1 To .NroSpells: .Spells(j) = 0` (NroSpells nunca se asigna: 0).
            let ns = n.nro_spells as usize;
            for s in n.spells.iter_mut().take(ns) {
                *s = 0;
            }
            // ResetNpcCharInfo.
            n.ch.body = 0;
            n.ch.casco_anim = 0;
            n.ch.char_index = 0;
            n.ch.fx = 0;
            n.ch.head = 0;
            n.ch.heading = 0;
            n.ch.loops = 0;
            n.ch.shield_anim = 0;
            n.ch.weapon_anim = 0;
            // ResetNpcCriatures.
            let nc = n.nro_criaturas.max(0) as usize;
            for c in n.criaturas.iter_mut().take(nc) {
                c.npc_index = 0;
                c.npc_name.clear();
            }
            n.nro_criaturas = 0;
            // ResetExpresiones.
            let ne = n.nro_expresiones as usize;
            for e in n.expresiones.iter_mut().take(ne) {
                e.clear();
            }
            n.nro_expresiones = 0;
            n.ultimo_ataque = None;
        }
        // D-429: las mascotas (y los NPCs) que lo tenían de objetivo lo sueltan; si no, el índice
        // reusado por otro NPC (el respawn) los mandaba contra una criatura cualquiera.
        if self.opts.familiar_sigue_objetivo {
            self.soltar_objetivo_npc(npc_index);
        }
        if npc_index == self.last_npc {
            while !self.npcs[self.last_npc as usize].flags.npc_active {
                self.last_npc -= 1;
                if self.last_npc < 1 {
                    break;
                }
            }
        }
        if self.num_npcs != 0 {
            self.num_npcs -= 1;
        }
        Ok(())
    }

    /// D-429: los NPCs que atacaban a `ni` lo sueltan: las mascotas vuelven con su amo y las
    /// demás criaturas a su movimiento de siempre.
    fn soltar_objetivo_npc(&mut self, ni: i16) {
        for i in 1..=self.last_npc {
            if i == ni || self.npcs[i as usize].target_npc != ni as i32 || !self.npcs[i as usize].flags.npc_active {
                continue;
            }
            if self.npcs[i as usize].maestro_user > 0 {
                self.follow_amo(i);
            } else {
                let n = &mut self.npcs[i as usize];
                n.target_npc = 0;
                if n.movement == tipo_ai::NPC_ATACA_NPC {
                    n.movement = n.flags.old_movement;
                    n.hostile = n.flags.old_hostil;
                }
            }
        }
    }

    /// `TestSpawnTrigger` (MODULO_NPCs.bas:338).
    fn test_spawn_trigger(&self, pos: WorldPos, puede_agua: bool) -> VbResult<bool> {
        if self.legal_pos(pos.map, pos.x, pos.y, puede_agua, true)? {
            let t = self.tile(pos.map, pos.x, pos.y)?.trigger;
            Ok(t != 3 && t != 2 && t != 1)
        } else {
            Ok(false)
        }
    }

    /// `CrearNPC` (MODULO_NPCs.bas:349).
    pub fn crear_npc(&mut self, nro_npc: i16, mapa: i16, orig_pos: WorldPos) -> VbResult<()> {
        let n_index = self.open_npc(nro_npc, true)?;
        if n_index > MAXNPCS {
            return Ok(());
        }
        let (puede_agua, puede_tierra) = {
            let n = self.npc(n_index as i32)?;
            (n.flags.agua_valida != 0, n.flags.tierra_invalida != 1)
        };
        let map;
        let x;
        let y;
        if self.in_map_bounds(orig_pos.map, orig_pos.x, orig_pos.y) {
            // D-422: si hay alguien parado en la posición original, la legal más cercana.
            let pos = self.posicion_respawn_npc(orig_pos, puede_agua, puede_tierra)?;
            map = pos.map;
            x = pos.x;
            y = pos.y;
            self.npcs[n_index as usize].orig = orig_pos;
            self.npcs[n_index as usize].pos = pos;
        } else {
            let mut pos = WorldPos {
                map: mapa,
                ..Default::default()
            };
            let mut altpos = WorldPos {
                map: mapa,
                ..Default::default()
            };
            let mut newpos = WorldPos::default();
            let mut posicion_valida = false;
            let mut iteraciones: i32 = 0;
            let b = self.borders;
            while !posicion_valida {
                pos.x = self.rng.random_number(b.min_x as i32, b.max_x as i32) as i16;
                pos.y = self.rng.random_number(b.min_y as i32, b.max_y as i32) as i16;
                self.closest_legal_pos(pos, &mut newpos, puede_agua, puede_tierra)?;
                // D-646: el VB6 buscaba de nuevo aceptando tierra, y las de agua (el Leviatán) quedaban clavadas en la costa.
                // Y a donde no llega nadie, no.
                let llegan = newpos.x != 0 && newpos.y != 0 && self.se_puede_llegar(newpos);
                if llegan {
                    altpos.x = newpos.x;
                    altpos.y = newpos.y;
                }
                if llegan
                    && self.legal_pos_npc(newpos.map, newpos.x, newpos.y, puede_agua)?
                    && !self.hay_pc_area(newpos)?
                    && self.test_spawn_trigger(newpos, puede_agua)?
                {
                    let n = &mut self.npcs[n_index as usize];
                    n.pos.map = newpos.map;
                    n.pos.x = newpos.x;
                    n.pos.y = newpos.y;
                    posicion_valida = true;
                } else {
                    newpos.x = 0;
                    newpos.y = 0;
                }
                iteraciones += 1;
                if iteraciones > MAXSPAWNATTEMPS {
                    if altpos.x != 0 && altpos.y != 0 {
                        let n = &mut self.npcs[n_index as usize];
                        n.pos = altpos;
                        return self.make_npc_char(
                            true, altpos.map, n_index, altpos.map, altpos.x, altpos.y,
                        );
                    } else {
                        altpos.x = 50;
                        altpos.y = 50;
                        self.closest_legal_pos(altpos, &mut newpos, false, true)?;
                        if newpos.x != 0 && newpos.y != 0 {
                            self.npcs[n_index as usize].pos = newpos;
                            return self.make_npc_char(
                                true, newpos.map, n_index, newpos.map, newpos.x, newpos.y,
                            );
                        } else {
                            self.quitar_npc(n_index);
                            tracing::error!(
                                "{MAXSPAWNATTEMPS} iteraciones en CrearNpc Mapa:{mapa} NroNpc:{nro_npc}"
                            );
                            return Ok(());
                        }
                    }
                }
            }
            map = newpos.map;
            x = self.npcs[n_index as usize].pos.x;
            y = self.npcs[n_index as usize].pos.y;
        }
        self.make_npc_char(true, map, n_index, map, x, y)
    }

    /// `SpawnNpc` (MODULO_NPCs.bas:612).
    pub fn spawn_npc(
        &mut self,
        npc_number: i16,
        pos: WorldPos,
        fx: bool,
        respawn: bool,
    ) -> VbResult<i16> {
        let n_index = self.open_npc(npc_number, respawn)?;
        if n_index > MAXNPCS {
            return Ok(0);
        }
        let (puede_agua, puede_tierra) = {
            let n = self.npc(n_index as i32)?;
            (n.flags.agua_valida != 0, n.flags.tierra_invalida != 1)
        };
        let mut newpos = WorldPos::default();
        let mut altpos = WorldPos::default();
        self.closest_legal_pos(pos, &mut newpos, puede_agua, puede_tierra)?;
        self.closest_legal_pos(pos, &mut altpos, puede_agua, true)?;
        let valida = if newpos.x != 0 && newpos.y != 0 {
            self.npcs[n_index as usize].pos = newpos;
            true
        } else if altpos.x != 0 && altpos.y != 0 {
            self.npcs[n_index as usize].pos = altpos;
            true
        } else {
            false
        };
        if !valida {
            self.quitar_npc(n_index);
            return Ok(0);
        }
        // `Map = newpos.Map` aunque se haya usado altpos (mismo mapa en ambos).
        let map = newpos.map;
        let x = self.npcs[n_index as usize].pos.x;
        let y = self.npcs[n_index as usize].pos.y;
        self.make_npc_char(true, map, n_index, map, x, y)?;
        if fx {
            self.send_data(
                SendTarget::ToNPCArea,
                n_index,
                &ServerPacket::PlayWave {
                    wave: SND_WARP,
                    x: crate::send::to_u8(x as i32),
                    y: crate::send::to_u8(y as i32),
                },
            );
            let ci = self.npcs[n_index as usize].ch.char_index;
            self.send_data(
                SendTarget::ToNPCArea,
                n_index,
                &ServerPacket::CreateFX {
                    char_index: ci,
                    fx: FXWARP,
                    fx_loops: 0,
                },
            );
        }
        Ok(n_index)
    }

    /// `FollowAmo` (MODULO_NPCs.bas:879).
    pub fn follow_amo(&mut self, npc_index: i16) {
        let n = &mut self.npcs[npc_index as usize];
        n.flags.follow = true;
        n.movement = tipo_ai::SIGUE_AMO;
        n.hostile = 0;
        n.target = 0;
        n.target_npc = 0;
    }

    /// Instancia los NPCs de los mapas (`CargarMapa`, FileIO.bas:1336-1362), en el orden de
    /// carga. Un error corta el resto de NPCs de ese mapa (el VB6 abortaba `CargarMapa`).
    pub fn spawn_map_npcs(&mut self) {
        for mi in 0..self.data.maps.len() {
            let map = (mi + 1) as i16;
            let spawns = self.data.maps[mi].npc_spawns.clone();
            for s in spawns {
                if let Err(e) = self.spawn_map_npc(map, s.x, s.y, s.npc_number) {
                    tracing::error!("Error cargando mapa: {map} (NPC {}) {e:?}", s.npc_number);
                    break;
                }
            }
        }
        let _ = USER_NUEVO;
    }

    fn spawn_map_npc(&mut self, map: i16, x: i16, y: i16, numero: i16) -> VbResult<()> {
        self.tile_mut(map, x, y)?.npc_index = numero;
        if numero <= 0 {
            return Ok(());
        }
        let pos_orig = self
            .data
            .npcs_dat
            .as_ref()
            .map(|r| r.get_value(&format!("NPC{numero}"), "PosOrig"))
            .unwrap_or_default();
        let idx = self.open_npc(numero, true)?;
        self.tile_mut(map, x, y)?.npc_index = idx;
        if vb6compat::strings::val(&pos_orig) == 1.0 {
            let n = self.npc_mut_checked(idx as i32)?;
            n.orig = WorldPos { map, x, y };
        }
        if idx != 0 {
            let n = self.npc_mut_checked(idx as i32)?;
            n.pos = WorldPos { map, x, y };
            self.make_npc_char(true, 0, idx, map, x, y)?;
        }
        Ok(())
    }

    /// `Npclist(i)` mutable con chequeo de rango.
    pub fn npc_mut_checked(&mut self, i: i32) -> VbResult<&mut Npc> {
        if (1..=MAXNPCS as i32).contains(&i) {
            Ok(&mut self.npcs[i as usize])
        } else {
            Err(VbError::SubscriptOutOfRange)
        }
    }
}

//! D-439: inventario 6×6 y ranuras de equipo fuera del inventario para el cliente nuevo
//! (`[compat] inventario_6x6` y `ranuras_equipo`).
//!
//! `Invent.Object` tiene 43 casillas físicas: 1..=25 las del VB6, 26..=36 las del inventario
//! 6×6 y 37..=43 las ranuras de equipo ([`ranura_equipo`]: arma, armadura, casco, escudo, barca,
//! montura y runa). Lo equipado vive en su ranura con `Equipped = 1` y los `*EqpSlot` apuntan
//! ahí, así que el combate, la defensa, la navegación y la montura leen lo mismo que siempre.
//!
//! * Equipar algo del inventario lo intercambia con lo que haya en su ranura: lo anterior se
//!   desequipa y queda en la casilla de donde salió lo nuevo.
//! * En la ranura va una sola unidad (D-605): si era una pila, el resto queda en su casilla y lo que estaba
//!   puesto pasa a otra. Las armas que se lanzan van todas, porque se gastan de a una.
//! * Desequipar desde la ranura (doble clic o arrastrar al inventario) lo pasa a una casilla
//!   libre; si el inventario está lleno, no se desequipa y se avisa.
//! * Usar (o equipar) una barca, montura o runa del inventario la pasa primero a su ranura.
//! * El `.exe` viejo y las opciones apagadas ven 25 casillas sin ranuras: al entrar, lo
//!   equipado y la barca o montura en uso que estén en casillas que no ve se mueven a las 25
//!   (si están llenas, se intercambian con objetos sin equipar, que quedan guardados). Nada se
//!   pierde: lo que no entra queda en el charfile y vuelve a verse con el cliente nuevo.
//! * Anillos, instrumentos y municiones siguen equipándose en el inventario, como en el VB6.

use ao_data::consts::{obj_type as ot, ranura_equipo, MAX_INVENTORY_SLOTS, MAX_INVENTORY_SLOTS_NUEVO};
use ao_protocol::PaqueteExtra;
use vb6compat::VbResult;

use crate::send::font;
use crate::user::Inventario;
use crate::world::World;

/// Versión del saludo del cliente nuevo que conoce las 36 casillas y las ranuras de equipo.
pub const VERSION_INVENTARIO_NUEVO: u8 = ao_protocol::extra::VERSION_INVENTARIO_NUEVO;

/// Milisegundos durante los que un `UseItem` de la casilla de donde salió lo que se acaba de
/// equipar se redirige a la ranura (el doble clic manda `EquipItem` y `UseItem`).
const REDIRECCION_MS: u32 = 1000;

/// La ranura de equipo de un objeto según su tipo (`None`: va en el inventario).
pub fn ranura_de_tipo(obj_type: i32, sub_tipo: u8) -> Option<u8> {
    match obj_type {
        ot::OT_WEAPON | ot::OT_NUDILLOS => Some(ranura_equipo::ARMA),
        ot::OT_ARMADURA => match sub_tipo {
            0 => Some(ranura_equipo::ARMADURA),
            1 => Some(ranura_equipo::CASCO),
            2 => Some(ranura_equipo::ESCUDO),
            _ => None,
        },
        ot::OT_BARCOS => Some(ranura_equipo::BARCA),
        ot::OT_MONTURAS => Some(ranura_equipo::MONTURA),
        ot::OT_RUNA => Some(ranura_equipo::RUNA),
        _ => None,
    }
}

/// ¿Es una de las 4 ranuras de equipo propiamente dicho (lo que se equipa con `Equipped`)?
pub(crate) fn ranura_equipable(r: u8) -> bool {
    matches!(
        r,
        ranura_equipo::ARMA | ranura_equipo::ARMADURA | ranura_equipo::CASCO | ranura_equipo::ESCUDO
    )
}

/// ¿La casilla está en uso (equipada, o la barca o montura con la que navega o monta)?
fn en_uso(inv: &Inventario, slot: u8) -> bool {
    slot > 0 && (inv.object[slot as usize - 1].equipped == 1 || inv.barco_slot == slot || inv.montura_slot == slot)
}

/// Al entrar: mueve lo que esté en casillas que la conexión no ve (`max_slots` y
/// `con_equipo` ya puestos) a las que ve. Primero lo que está en uso (si no hay lugar, se
/// intercambia con un objeto sin equipar de las últimas casillas, que queda guardado); después
/// lo demás, mientras haya casillas libres. Devuelve las casillas físicas que cambiaron.
pub fn acomodar_ocultas(inv: &mut Inventario) -> Vec<u8> {
    let mut cambiadas = Vec::new();
    let total = inv.object.len() as u8;
    let ocultas: Vec<u8> = (1..=total).filter(|&s| !inv.valido(s as i32)).collect();
    let visibles: Vec<u8> = (1..=inv.max_slots).collect();
    for uso in [true, false] {
        for &h in &ocultas {
            if inv.object[h as usize - 1].obj_index <= 0 || en_uso(inv, h) != uso {
                continue;
            }
            let libre = visibles.iter().copied().find(|&v| inv.object[v as usize - 1].obj_index <= 0);
            let destino = match libre {
                Some(v) => Some(v),
                None if uso => visibles.iter().rev().copied().find(|&v| !en_uso(inv, v)),
                None => None,
            };
            if let Some(v) = destino {
                crate::mover_objetos::intercambiar_inventario(inv, h, v);
                cambiadas.push(h);
                cambiadas.push(v);
            }
        }
    }
    cambiadas
}

/// Al entrar con las ranuras de equipo: lo equipado, la barca, la montura y la runa del
/// inventario pasan a su ranura (si está vacía). `ranura` da la ranura de cada objeto.
pub fn pasar_a_ranuras(inv: &mut Inventario, ranura: &dyn Fn(i16) -> Option<u8>) {
    let max = inv.max_slots;
    // Primero lo que está en uso (equipado, barca con la que navega, montura en la que monta).
    for uso in [true, false] {
        for s in 1..=max {
            let o = inv.object[s as usize - 1];
            if o.obj_index <= 0 || en_uso(inv, s) != uso {
                continue;
            }
            let Some(r) = ranura(o.obj_index) else { continue };
            // Sin usar, sólo la barca, la montura y la runa (un arma de repuesto queda).
            if !uso && ranura_equipable(r) {
                continue;
            }
            if inv.object[r as usize - 1].obj_index <= 0 {
                crate::mover_objetos::intercambiar_inventario(inv, s, r);
            }
        }
    }
}

impl World {
    /// La ranura de equipo del objeto `oi` (`None`: va en el inventario o no existe).
    pub fn ranura_de(&self, oi: i16) -> Option<u8> {
        if oi <= 0 {
            return None;
        }
        let d = self.data.objs.get(oi as i32).ok()?;
        ranura_de_tipo(d.obj_type, d.sub_tipo)
    }

    /// ¿La conexión entiende el inventario nuevo (36 casillas y ranuras)?
    fn cliente_inventario_nuevo(&self, ui: i16) -> bool {
        let u = &self.users[ui as usize];
        u.cliente_nuevo && u.cliente_nuevo_version >= VERSION_INVENTARIO_NUEVO
    }

    /// D-439: al entrar, después de cargar el charfile: decide las casillas de la conexión
    /// (25 o 36 y las ranuras), acomoda el inventario y se lo avisa al cliente nuevo.
    pub fn inventario_al_entrar(&mut self, ui: i16) {
        let nuevo = self.cliente_inventario_nuevo(ui);
        let max = if nuevo && self.opts.inventario_6x6 { MAX_INVENTORY_SLOTS_NUEVO } else { MAX_INVENTORY_SLOTS };
        let equipo = nuevo && self.opts.ranuras_equipo;
        let objs = &self.data.objs;
        let ranura = |oi: i16| objs.get(oi as i32).ok().and_then(|d| ranura_de_tipo(d.obj_type, d.sub_tipo));
        let u = &mut self.users[ui as usize];
        u.redir_uso = None;
        let inv = &mut u.invent;
        inv.max_slots = max;
        inv.con_equipo = equipo;
        acomodar_ocultas(inv);
        if equipo {
            pasar_a_ranuras(inv, &ranura);
            self.sacar_sobrantes(ui);
        }
        // Los `*EqpObjIndex` siguen siendo los mismos objetos (sólo cambiaron de casilla).
        if nuevo {
            let flag_oro = self.users[ui as usize].invent.flag_oro();
            let p = PaqueteExtra::DisposicionInventario { casillas: max, equipo, flag_oro };
            self.write_extra(ui, &p);
        }
        self.enviar_intervalos(ui);
    }

    /// Manda un paquete extra (sólo a clientes nuevos que lo entienden).
    fn write_extra(&mut self, ui: i16, p: &PaqueteExtra) {
        let u = &self.users[ui as usize];
        if u.cliente_nuevo && u.cliente_nuevo_version >= p.version_minima() {
            self.write_raw(ui, &p.bytes());
        }
    }

    /// Mueve el objeto de la casilla `s` del inventario a la ranura `r` (intercambia con lo que
    /// haya). No mueve una barca o montura en uso. Devuelve si se movió.
    fn mover_a_ranura(&mut self, ui: i16, s: u8, r: u8) -> bool {
        let inv = &self.users[ui as usize].invent;
        let u = &self.users[ui as usize];
        let ocupada_en_uso = (u.flags.navegando == 1 && (inv.barco_slot == r || inv.barco_slot == s))
            || (u.flags.montando == 1 && (inv.montura_slot == r || inv.montura_slot == s));
        if ocupada_en_uso || !self.hay_lugar_para_cambiar(ui, s, r) {
            return false;
        }
        let u = &mut self.users[ui as usize];
        crate::mover_objetos::intercambiar_inventario(&mut u.invent, s, r);
        let f = &mut u.flags;
        if f.target_obj_inv_slot == s as i16 {
            f.target_obj_inv_slot = r as i16;
        } else if f.target_obj_inv_slot == r as i16 {
            f.target_obj_inv_slot = s as i16;
        }
        self.write_change_inventory_slot(ui, s);
        self.write_change_inventory_slot(ui, r);
        self.dejar_uno_en_ranura(ui, s, r);
        true
    }

    /// D-605: en la ranura va una sola unidad, salvo las armas que se lanzan, que se gastan de a una. ¿Cuántas de la pila
    /// `o` sobran?
    fn sobran_en_ranura(&self, o: crate::user::UserObj) -> i16 {
        if o.obj_index <= 0 || o.amount <= 1 || self.arrojadiza(o.obj_index) { 0 } else { o.amount - 1 }
    }

    /// Lo de la casilla `s`, ¿puede pasar a la ranura `r`? Si es una pila, lo que sobra se queda en `s` y lo que había en
    /// la ranura necesita otro lugar. Si no lo hay, lo dice.
    fn hay_lugar_para_cambiar(&mut self, ui: i16, s: u8, r: u8) -> bool {
        let inv = &self.users[ui as usize].invent;
        let (o, antes) = (inv.object[s as usize - 1], inv.object[r as usize - 1]);
        if self.sobran_en_ranura(o) == 0
            || antes.obj_index <= 0
            || antes.obj_index == o.obj_index
            || self.casilla_para_sin(ui, antes.obj_index, antes.amount, s).is_some()
        {
            return true;
        }
        self.write_console_msg(1, ui, "Hacé un lugar en el inventario para lo que tenés puesto.", font::INFO);
        false
    }

    /// Después de poner la pila de `s` en la ranura `r`: deja una y devuelve el resto a `s` (lo que quedó ahí, que es lo que
    /// estaba en la ranura, pasa a otra casilla). Sin lugar, como estaba.
    fn dejar_uno_en_ranura(&mut self, ui: i16, s: u8, r: u8) {
        let inv = &self.users[ui as usize].invent;
        let (o, antes) = (inv.object[r as usize - 1], inv.object[s as usize - 1]);
        let sobran = self.sobran_en_ranura(o);
        if sobran == 0 {
            self.juntar_lo_que_salio(ui, s);
            return;
        }
        // Era lo mismo que ya estaba puesto: la pila vuelve entera a su casilla.
        if antes.obj_index == o.obj_index {
            let inv = &mut self.users[ui as usize].invent;
            inv.object[r as usize - 1].amount = 1;
            let junta = &mut inv.object[s as usize - 1].amount;
            *junta = junta.saturating_add(sobran).min(crate::consts::MAX_INVENTORY_OBJS);
            self.write_change_inventory_slot(ui, s);
            self.write_change_inventory_slot(ui, r);
            return;
        }
        if antes.obj_index > 0 {
            let Some(d) = self.casilla_para_sin(ui, antes.obj_index, antes.amount, s) else { return };
            let inv = &mut self.users[ui as usize].invent;
            if inv.object[d as usize - 1].obj_index == antes.obj_index {
                inv.object[d as usize - 1].amount += antes.amount;
                inv.object[s as usize - 1] = Default::default();
                inv.nro_items -= 1;
            } else {
                crate::mover_objetos::intercambiar_inventario(inv, s, d);
            }
            self.write_change_inventory_slot(ui, d);
        }
        let inv = &mut self.users[ui as usize].invent;
        inv.object[r as usize - 1].amount = 1;
        inv.object[s as usize - 1] = crate::user::UserObj { amount: sobran, equipped: 0, ..o };
        inv.nro_items += 1;
        self.write_change_inventory_slot(ui, s);
        self.write_change_inventory_slot(ui, r);
    }

    /// D-614: lo que salió de la ranura a la casilla `s` se junta con los iguales que ya había en el inventario, como al
    /// sacarlo con doble clic.
    fn juntar_lo_que_salio(&mut self, ui: i16, s: u8) {
        let o = self.users[ui as usize].invent.object[s as usize - 1];
        if o.obj_index <= 0 || o.equipped == 1 {
            return;
        }
        let Some(d) = self.casilla_para_sin(ui, o.obj_index, o.amount, s) else { return };
        let inv = &mut self.users[ui as usize].invent;
        if inv.object[d as usize - 1].obj_index != o.obj_index || inv.object[d as usize - 1].equipped == 1 {
            return;
        }
        inv.object[d as usize - 1].amount += o.amount;
        inv.object[s as usize - 1] = Default::default();
        inv.nro_items -= 1;
        self.write_change_inventory_slot(ui, s);
        self.write_change_inventory_slot(ui, d);
    }

    /// D-605: al entrar, lo que sobra en las ranuras (de antes de la regla) vuelve al inventario, si entra.
    fn sacar_sobrantes(&mut self, ui: i16) {
        for r in ranura_equipo::PRIMERA..=ranura_equipo::ULTIMA {
            let o = self.users[ui as usize].invent.object[r as usize - 1];
            let sobran = self.sobran_en_ranura(o);
            if sobran == 0 {
                continue;
            }
            let Some(d) = self.casilla_para(ui, o.obj_index, sobran) else { continue };
            let inv = &mut self.users[ui as usize].invent;
            inv.object[r as usize - 1].amount = 1;
            if inv.object[d as usize - 1].obj_index == o.obj_index {
                inv.object[d as usize - 1].amount += sobran;
            } else {
                inv.object[d as usize - 1] = crate::user::UserObj { amount: sobran, equipped: 0, ..o };
                inv.nro_items += 1;
            }
        }
    }

    /// Primera casilla del inventario donde puede ir `oi` (la misma pila si entra, o una vacía).
    pub(crate) fn casilla_para(&self, ui: i16, oi: i16, cant: i16) -> Option<u8> {
        self.casilla_para_sin(ui, oi, cant, 0)
    }

    /// `casilla_para` sin contar la casilla `menos` (0: todas).
    fn casilla_para_sin(&self, ui: i16, oi: i16, cant: i16, menos: u8) -> Option<u8> {
        let inv = &self.users[ui as usize].invent;
        let max = inv.max_slots;
        let sirve = |s: &u8| {
            let o = inv.object[*s as usize - 1];
            o.obj_index == oi && o.amount as i32 + cant as i32 <= crate::consts::MAX_INVENTORY_OBJS as i32
        };
        // Las armas arrojadizas se apilan; el resto va a una casilla vacía.
        let mut casillas = (1..=max).filter(|&s| s != menos);
        casillas.clone().find(sirve).or_else(|| casillas.find(|&s| inv.object[s as usize - 1].obj_index <= 0))
    }

    /// Saca lo de la ranura `r` al inventario: a `destino` si se da (vacía), si no a la primera
    /// casilla que sirva. Lo desequipa antes. `false` si no hay lugar o está en uso.
    fn sacar_de_ranura(&mut self, ui: i16, r: u8, destino: Option<u8>) -> VbResult<bool> {
        let o = self.users[ui as usize].invent.object[r as usize - 1];
        if o.obj_index <= 0 {
            return Ok(false);
        }
        {
            let u = &self.users[ui as usize];
            if (u.flags.navegando == 1 && u.invent.barco_slot == r) || (u.flags.montando == 1 && u.invent.montura_slot == r) {
                let msg = if r == ranura_equipo::BARCA {
                    "No podés guardar la barca mientras navegás."
                } else {
                    "No podés guardar la montura mientras estás montado."
                };
                self.write_console_msg(1, ui, msg, font::INFO);
                return Ok(false);
            }
        }
        let destino = match destino {
            Some(d) if self.users[ui as usize].invent.object[d as usize - 1].obj_index <= 0 => Some(d),
            Some(_) => None,
            None => self.casilla_para(ui, o.obj_index, o.amount),
        };
        let Some(d) = destino else {
            self.write_console_msg(1, ui, "No tenés lugar en el inventario para sacarlo.", font::INFO);
            return Ok(false);
        };
        if o.equipped == 1 {
            self.desequipar(ui, r)?;
        }
        let u = &mut self.users[ui as usize];
        let od = u.invent.object[d as usize - 1];
        if od.obj_index == o.obj_index {
            // A la misma pila.
            u.invent.object[d as usize - 1].amount += o.amount;
            u.invent.object[r as usize - 1] = Default::default();
            u.invent.nro_items -= 1;
        } else {
            crate::mover_objetos::intercambiar_inventario(&mut u.invent, r, d);
        }
        self.write_change_inventory_slot(ui, r);
        self.write_change_inventory_slot(ui, d);
        Ok(true)
    }

    /// D-464 (`[compat] armas_dos_manos`): se va a usar un arma de dos manos: si el escudo que
    /// lleva no es para dos manos, se desequipa y vuelve al inventario (sin lugar, queda sin
    /// equipar en su ranura). V0.9 (InvUsuario.bas:1039) no dejaba equipar el arma.
    pub(crate) fn guardar_escudo_de_una_mano(&mut self, ui: i16) -> VbResult<()> {
        let (escudo, slot) = {
            let i = &self.users[ui as usize].invent;
            (i.escudo_eqp_obj_index, i.escudo_eqp_slot)
        };
        if !self.opts.armas_dos_manos || escudo <= 0 || slot == 0 {
            return Ok(());
        }
        let o = self.obj(escudo)?;
        if o.dos_manos == 1 {
            return Ok(());
        }
        let nombre = o.name.clone();
        if !Inventario::es_ranura(slot) || !self.sacar_de_ranura(ui, slot, None)? {
            self.desequipar(ui, slot)?;
        }
        self.write_console_msg(
            1,
            ui,
            &format!("{nombre} no se puede llevar con un arma de dos manos: te lo quitas."),
            font::INFO,
        );
        Ok(())
    }

    /// D-464: al entrar con un arma de dos manos y un escudo común (personajes anteriores a la
    /// regla) se quita el escudo, antes de crear el personaje en el mapa. `true` si lo quitó.
    pub(crate) fn revisar_dos_manos_al_entrar(&mut self, ui: i16) -> VbResult<bool> {
        let i = &self.users[ui as usize].invent;
        let (arma, escudo, slot) = (i.weapon_eqp_obj_index, i.escudo_eqp_obj_index, i.escudo_eqp_slot);
        if !self.opts.armas_dos_manos
            || arma <= 0
            || escudo <= 0
            || slot == 0
            || self.obj(arma)?.dos_manos == 0
            || self.obj(escudo)?.dos_manos == 1
        {
            return Ok(false);
        }
        let inv = &mut self.users[ui as usize].invent;
        inv.object[slot as usize - 1].equipped = 0;
        inv.escudo_eqp_obj_index = 0;
        inv.escudo_eqp_slot = 0;
        if Inventario::es_ranura(slot) {
            let libre = (1..=inv.max_slots).find(|&s| inv.object[s as usize - 1].obj_index <= 0);
            if let Some(d) = libre {
                crate::mover_objetos::intercambiar_inventario(inv, slot, d);
            }
        }
        Ok(true)
    }

    /// D-556: al entrar o resucitar, a pie y vivo, el cuerpo, el arma, el escudo y el casco son los de lo que
    /// lleva puesto. El VB6 usa los del charfile, que al crear el personaje salen de una tabla por
    /// raza y género (el orco nacía desnudo) y sin arma en la mano.
    pub(crate) fn aspecto_del_equipo(&mut self, ui: i16) -> VbResult<()> {
        let f = &self.users[ui as usize].flags;
        if !self.opts.vestir_con_equipo || f.muerto != 0 || f.navegando != 0 || f.montando != 0 {
            return Ok(());
        }
        let c = self.aspecto_a_pie(ui)?;
        let u = &mut self.users[ui as usize];
        u.ch = c;
        (u.orig_char.body, u.orig_char.weapon_anim) = (c.body, c.weapon_anim);
        (u.orig_char.shield_anim, u.orig_char.casco_anim) = (c.shield_anim, c.casco_anim);
        Ok(())
    }

    /// D-556: lo que está en las ranuras de arma, armadura, casco y escudo se lleva puesto. Al
    /// morir se desequipa todo y lo que no se cae (de principiante, de facción) quedaba en su
    /// ranura sin equipar: se resucitaba desnudo con todo a la vista. Lo que ya no puede usar
    /// vuelve al inventario, si hay lugar. Se puede repetir.
    pub(crate) fn vestir_ranuras(&mut self, ui: i16) -> VbResult<()> {
        let u = &self.users[ui as usize];
        if !self.opts.vestir_con_equipo || !u.invent.con_equipo || u.flags.muerto != 0 || u.flags.meta_char.is_some() {
            return Ok(());
        }
        let sin_poner = |w: &World, r: u8| {
            let o = w.users[ui as usize].invent.object[r as usize - 1];
            o.obj_index > 0 && o.equipped == 0
        };
        // El arma antes que el escudo: una de dos manos decide cuál se puede llevar.
        let orden = [ranura_equipo::ARMADURA, ranura_equipo::CASCO, ranura_equipo::ARMA, ranura_equipo::ESCUDO];
        if !orden.iter().any(|&r| sin_poner(self, r)) {
            return Ok(());
        }
        // Navegando no se cambia la ropa: se pone igual, para cuando baje, y se sigue viendo el barco.
        let (barco, ch) = (std::mem::take(&mut self.users[ui as usize].flags.navegando), self.users[ui as usize].ch);
        for r in orden {
            if sin_poner(self, r) {
                self.equipar_inv_item(ui, r);
                let o = self.users[ui as usize].invent.object[r as usize - 1];
                if o.equipped == 0 && self.casilla_para(ui, o.obj_index, o.amount).is_some() {
                    self.sacar_de_ranura(ui, r, None)?;
                }
            }
        }
        let u = &mut self.users[ui as usize];
        u.flags.navegando = barco;
        if barco == 1 || u.flags.montando == 1 {
            u.ch = ch;
            self.refresh_user_char(ui);
        }
        self.write_update_user_stats(ui)
    }

    /// D-439: `EquipItem` con las ranuras de equipo. Sin ellas (o para anillos, municiones,
    /// instrumentos) es `EquiparInvItem` tal cual.
    pub fn equipar_con_ranuras(&mut self, ui: i16, slot: u8) {
        self.users[ui as usize].redir_uso = None;
        if let Err(e) = self.equipar_con_ranuras_inner(ui, slot) {
            tracing::error!("EquipItem (ranuras) Slot:{slot} - Error: {} - {e}", e.number());
        }
    }

    fn equipar_con_ranuras_inner(&mut self, ui: i16, slot: u8) -> VbResult<()> {
        let inv = &self.users[ui as usize].invent;
        if !inv.con_equipo || !inv.valido(slot as i32) {
            self.equipar_inv_item(ui, slot);
            return Ok(());
        }
        let o = inv.object[slot as usize - 1];
        let Some(r) = self.ranura_de(o.obj_index) else {
            self.equipar_inv_item(ui, slot);
            return Ok(());
        };
        if Inventario::es_ranura(slot) {
            if slot != r {
                // Un objeto en una ranura que no es la suya (no debería pasar): se equipa ahí.
                self.equipar_inv_item(ui, slot);
                return Ok(());
            }
            if ranura_equipable(r) && o.equipped == 1 {
                // Doble clic sobre lo equipado: se desequipa y vuelve al inventario.
                if self.bloquea_por_metamorfosis(ui) {
                    return Ok(());
                }
                self.sacar_de_ranura(ui, r, None)?;
                self.write_update_user_stats(ui)?;
            } else {
                // Algo sin equipar en su ranura (o barca, montura, runa): lo de siempre.
                self.equipar_inv_item(ui, slot);
            }
            return Ok(());
        }
        // Del inventario a su ranura.
        if ranura_equipable(r) {
            if !self.hay_lugar_para_cambiar(ui, slot, r) {
                return Ok(());
            }
            self.equipar_inv_item(ui, slot);
            // Si no se pudo equipar (clase, nivel, facción...), queda donde estaba.
            if self.users[ui as usize].invent.object[slot as usize - 1].equipped != 1 {
                return Ok(());
            }
            let t = self.get_tick_count();
            let u = &mut self.users[ui as usize];
            crate::mover_objetos::intercambiar_inventario(&mut u.invent, slot, r);
            u.redir_uso = Some((slot, r, t));
            self.write_change_inventory_slot(ui, slot);
            self.write_change_inventory_slot(ui, r);
            self.dejar_uno_en_ranura(ui, slot, r);
        } else if self.mover_a_ranura(ui, slot, r) {
            self.users[ui as usize].redir_uso = Some((slot, r, self.get_tick_count()));
            if r == ranura_equipo::RUNA {
                // La runa se usa al equiparla (D-071), ahora desde su ranura.
                self.equipar_inv_item(ui, r);
            }
        }
        Ok(())
    }

    /// D-439: al morir, lo que está en casillas que la conexión no ve (el `.exe` viejo con
    /// objetos en la 26..36 o en las ranuras) se cae igual que lo visible, así no queda a salvo
    /// por entrar con el cliente viejo. Sin paquetes: el cliente no conoce esas casillas.
    pub(crate) fn tirar_ocultas(&mut self, ui: i16, sin_newbies: bool, carro: i32) -> VbResult<()> {
        let total = self.users[ui as usize].invent.object.len() as u8;
        for h in 1..=total {
            let o = self.users[ui as usize].invent.object[h as usize - 1];
            if o.obj_index <= 0 || self.users[ui as usize].invent.valido(h as i32) {
                continue;
            }
            if !self.se_cae_al_morir(o.obj_index)? || (sin_newbies && self.obj(o.obj_index)?.newbie == 1) {
                continue;
            }
            let n = self.cuantos_se_caen(ao_data::maps::ObjSlot { obj_index: o.obj_index, amount: o.amount }, carro)?.min(o.amount);
            if n <= 0 {
                continue;
            }
            let pos = self.users[ui as usize].pos;
            let mut nueva = ao_data::maps::WorldPos::default();
            let obj = ao_data::maps::ObjSlot { obj_index: o.obj_index, amount: n };
            self.tile_libre(pos, &mut nueva, obj, true, true)?;
            if nueva.x == 0 || nueva.y == 0 {
                continue;
            }
            self.make_obj(obj, nueva.map, nueva.x, nueva.y)?;
            let u = &mut self.users[ui as usize];
            if n < o.amount {
                u.invent.object[h as usize - 1].amount -= n;
                continue;
            }
            u.invent.object[h as usize - 1] = Default::default();
            u.invent.nro_items -= 1;
        }
        Ok(())
    }

    /// D-439: si `slot` es la casilla de donde recién salió lo equipado hacia su ranura,
    /// devuelve la ranura; si no, la misma casilla.
    pub fn redireccion_de_uso(&mut self, ui: i16, slot: u8) -> u8 {
        let ahora = self.get_tick_count();
        if let Some((s, r, t)) = self.users[ui as usize].redir_uso.take() {
            if s == slot && ahora.wrapping_sub(t) <= REDIRECCION_MS {
                return r;
            }
        }
        slot
    }

    /// D-439: `UseItem` de una casilla con las ranuras de equipo: una barca, montura o runa del
    /// inventario pasa primero a su ranura. Devuelve la casilla a usar.
    pub fn a_ranura_al_usar(&mut self, ui: i16, slot: u8) -> VbResult<u8> {
        let inv = &self.users[ui as usize].invent;
        if !inv.con_equipo || !inv.valido(slot as i32) || Inventario::es_ranura(slot) {
            return Ok(slot);
        }
        let oi = inv.object[slot as usize - 1].obj_index;
        match self.ranura_de(oi) {
            Some(r) if !ranura_equipable(r) => {
                if self.mover_a_ranura(ui, slot, r) {
                    Ok(r)
                } else {
                    Ok(slot)
                }
            }
            _ => Ok(slot),
        }
    }

    /// D-439: arrastrar entre el inventario y una ranura de equipo (`MoverObjeto`). `true` si
    /// lo atendió (alguna de las dos casillas es una ranura).
    pub fn mover_con_ranuras(&mut self, ui: i16, desde: u8, hasta: u8) -> VbResult<bool> {
        let (rd, rh) = (Inventario::es_ranura(desde), Inventario::es_ranura(hasta));
        if !rd && !rh {
            return Ok(false);
        }
        let devolver = |w: &mut World| {
            w.write_change_inventory_slot(ui, desde);
            w.write_change_inventory_slot(ui, hasta);
        };
        if rd && rh {
            devolver(self);
            return Ok(true);
        }
        let (s, r) = if rh { (desde, hasta) } else { (hasta, desde) };
        let os = self.users[ui as usize].invent.object[s as usize - 1];
        if rh || os.obj_index > 0 {
            // Algo del inventario a una ranura (o soltar lo de la ranura sobre otro objeto del
            // mismo tipo, que es equipar ese).
            if self.ranura_de(os.obj_index) != Some(r) {
                if os.obj_index > 0 {
                    self.write_console_msg(1, ui, &format!("Eso no va en la ranura de {}.", ranura_equipo::nombre(r)), font::INFO);
                }
                devolver(self);
                return Ok(true);
            }
            if ranura_equipable(r) {
                self.equipar_con_ranuras_inner(ui, s)?;
            } else {
                self.mover_a_ranura(ui, s, r);
            }
            self.users[ui as usize].redir_uso = None;
        } else if !self.sacar_de_ranura(ui, r, Some(s))? {
            devolver(self);
        } else {
            self.write_update_user_stats(ui)?;
        }
        // Que el cliente quede igual que el servidor aunque no haya pasado nada.
        devolver(self);
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::user::UserObj;

    fn obj(oi: i16, eq: u8) -> UserObj {
        UserObj { obj_index: oi, amount: 1, equipped: eq, prob_tirar: 0 }
    }

    #[test]
    fn ranuras_por_tipo() {
        assert_eq!(ranura_de_tipo(ot::OT_WEAPON, 0), Some(ranura_equipo::ARMA));
        assert_eq!(ranura_de_tipo(ot::OT_NUDILLOS, 0), Some(ranura_equipo::ARMA));
        assert_eq!(ranura_de_tipo(ot::OT_ARMADURA, 0), Some(ranura_equipo::ARMADURA));
        assert_eq!(ranura_de_tipo(ot::OT_ARMADURA, 1), Some(ranura_equipo::CASCO));
        assert_eq!(ranura_de_tipo(ot::OT_ARMADURA, 2), Some(ranura_equipo::ESCUDO));
        assert_eq!(ranura_de_tipo(ot::OT_BARCOS, 0), Some(ranura_equipo::BARCA));
        assert_eq!(ranura_de_tipo(ot::OT_MONTURAS, 0), Some(ranura_equipo::MONTURA));
        assert_eq!(ranura_de_tipo(ot::OT_RUNA, 0), Some(ranura_equipo::RUNA));
        assert_eq!(ranura_de_tipo(ot::OT_ANILLO, 0), None);
        assert_eq!(ranura_de_tipo(ot::OT_FLECHAS, 0), None);
        assert_eq!(ranura_de_tipo(ot::OT_POCIONES, 0), None);
    }

    #[test]
    fn ocultas_pasan_a_las_visibles_sin_perder_nada() {
        let mut inv = Inventario { max_slots: 25, ..Default::default() };
        // Lleno de 1 a 25, un arma equipada en la ranura y una poción en la 30.
        for s in 0..25 {
            inv.object[s] = obj(100 + s as i16, 0);
        }
        inv.object[ranura_equipo::ARMA as usize - 1] = obj(7, 1);
        inv.weapon_eqp_slot = ranura_equipo::ARMA;
        inv.object[29] = obj(50, 0);
        let antes: Vec<i16> = {
            let mut v: Vec<i16> = inv.object.iter().map(|o| o.obj_index).filter(|&o| o > 0).collect();
            v.sort();
            v
        };
        acomodar_ocultas(&mut inv);
        // El arma equipada entró a las 25 (intercambiada con la última sin equipar).
        assert!(inv.weapon_eqp_slot >= 1 && inv.weapon_eqp_slot <= 25);
        assert_eq!(inv.object[inv.weapon_eqp_slot as usize - 1].obj_index, 7);
        assert_eq!(inv.object[inv.weapon_eqp_slot as usize - 1].equipped, 1);
        let mut despues: Vec<i16> = inv.object.iter().map(|o| o.obj_index).filter(|&o| o > 0).collect();
        despues.sort();
        assert_eq!(antes, despues, "no se pierde ningún objeto");
        // Con lugar, lo guardado pasa a una casilla libre.
        let mut inv = Inventario { max_slots: 25, ..Default::default() };
        inv.object[30] = obj(9, 0);
        inv.object[ranura_equipo::BARCA as usize - 1] = obj(474, 0);
        inv.barco_slot = ranura_equipo::BARCA;
        acomodar_ocultas(&mut inv);
        assert_eq!(inv.barco_slot, 1);
        assert_eq!(inv.object[0].obj_index, 474);
        assert_eq!(inv.object[1].obj_index, 9);
        assert!(inv.object[25..].iter().all(|o| o.obj_index == 0));
    }

    #[test]
    fn al_entrar_lo_equipado_va_a_su_ranura() {
        let mut inv = Inventario { max_slots: 36, con_equipo: true, ..Default::default() };
        inv.object[0] = obj(1, 1); // arma equipada
        inv.weapon_eqp_slot = 1;
        inv.object[1] = obj(2, 0); // armadura sin equipar: queda
        inv.object[2] = obj(3, 0); // barca: a su ranura
        inv.object[3] = obj(4, 1); // casco equipado
        inv.casco_eqp_slot = 4;
        let ranura = |oi: i16| match oi {
            1 => Some(ranura_equipo::ARMA),
            2 => Some(ranura_equipo::ARMADURA),
            3 => Some(ranura_equipo::BARCA),
            4 => Some(ranura_equipo::CASCO),
            _ => None,
        };
        pasar_a_ranuras(&mut inv, &ranura);
        assert_eq!(inv.weapon_eqp_slot, ranura_equipo::ARMA);
        assert_eq!(inv.object[ranura_equipo::ARMA as usize - 1].obj_index, 1);
        assert_eq!(inv.casco_eqp_slot, ranura_equipo::CASCO);
        assert_eq!(inv.object[1].obj_index, 2);
        assert_eq!(inv.object[ranura_equipo::BARCA as usize - 1].obj_index, 3);
        assert_eq!(inv.object[0].obj_index, 0);
    }
}

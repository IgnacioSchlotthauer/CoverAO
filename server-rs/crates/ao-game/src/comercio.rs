//! Port de `Comercio.bas` (comercio con NPCs), `mdlCOmercioConUsuario.bas` (comercio
//! seguro entre usuarios) y de sus handlers de `Protocol.bas`.

use crate::consts::*;
use crate::inv::{distancia, Obj};
use crate::send::{font, SendTarget};
use crate::usuarios::{chat_over_head, VB_WHITE};
use crate::world::World;
use ao_data::consts::{obj_type as ot, player_type, skill, MAX_INVENTORY_SLOTS};
use ao_data::objs::ObjData;
use ao_protocol::ServerPacket;
use vb6compat::num::{clng, fix, long_to_byte, long_to_int};
use vb6compat::{VbError, VbResult};

/// `REDUCTOR_PRECIOVENTA` (Comercio.bas:31).
pub const REDUCTOR_PRECIOVENTA: u8 = 3;
/// `FLAGORO` (Declares.bas:501).
pub const FLAGORO: i16 = MAX_INVENTORY_SLOTS as i16 + 1;
/// D-439: `ComUsu.Objeto` de una oferta de la casilla 26 del inventario 6×6 (el 26 es
/// `FLAGORO`, el oro).
pub const SLOT_26_NUEVO: i16 = 1026;

/// D-439: la casilla del inventario de un `ComUsu.Objeto` que no es oro.
pub fn slot_real(objeto: i16) -> i32 {
    if objeto == SLOT_26_NUEVO {
        FLAGORO as i32
    } else {
        objeto as i32
    }
}
/// `MAX_ORO_LOGUEABLE` (mdlCOmercioConUsuario.bas:25).
const MAX_ORO_LOGUEABLE: i32 = 50_000;
/// `MAX_OBJ_LOGUEABLE` (mdlCOmercioConUsuario.bas:26).
const MAX_OBJ_LOGUEABLE: i32 = 1000;

/// `eModoComercio` (Comercio.bas:26).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModoComercio {
    Compra = 1,
    Venta = 2,
}

/// `Descuento` (Comercio.bas:230): `1 + skill / 100` guardado en un `Single`.
pub fn descuento(skill_comerciar: u8) -> f32 {
    (1.0 + skill_comerciar as f64 / 100.0) as f32
}

/// `SalePrice` (Comercio.bas:278): `Valor / REDUCTOR_PRECIOVENTA` como `Single`.
pub fn sale_price(valor: i32) -> f32 {
    (valor as f64 / REDUCTOR_PRECIOVENTA as f64) as f32
}

/// Precio de compra al NPC (Comercio.bas:80):
/// `CLng((Valor / Descuento * Cantidad) + 0.5)`. `Long / Single` es `Double`, y el `CLng`
/// redondea al par (R-044).
pub fn precio_compra(valor: i32, desc: f32, cantidad: i16) -> VbResult<i32> {
    clng(valor as f64 / desc as f64 * cantidad as f64 + 0.5)
}

/// Precio de venta al NPC (Comercio.bas:173): `Fix(SalePrice(Valor) * Cantidad)`,
/// con `Single * Integer` en `Single`.
pub fn precio_venta(valor: i32, cantidad: i16) -> VbResult<i32> {
    clng(fix((sale_price(valor) * cantidad as f32) as f64))
}

/// Precio unitario que muestra `EnviarNpcInv` (Comercio.bas:254): `Valor / Descuento`.
pub fn precio_mostrado(valor: i32, desc: f32) -> f32 {
    (valor as f64 / desc as f64) as f32
}

impl World {
    pub(crate) fn descuento_user(&self, ui: i16) -> f32 {
        descuento(self.users[ui as usize].stats.user_skills[skill::COMERCIAR as usize - 1])
    }

    /// Slot del inventario del usuario con chequeo de rango (`Object(1 To 25)`).
    fn user_inv_slot(&self, ui: i16, slot: i32) -> VbResult<crate::user::UserObj> {
        // D-439: las casillas que usa la conexión (25 o 36 y las ranuras de equipo).
        self.users[ui as usize].invent.slot(slot).copied()
    }

    /// `EnviarNpcInv` (Comercio.bas:244).
    pub fn enviar_npc_inv(&mut self, ui: i16, ni: i16) -> VbResult<()> {
        self.npc(ni as i32)?;
        let desc = self.descuento_user(ui);
        // D-441: 25 casillas como el VB6, o 50 si es una tienda grande (`tiendas_de_50`).
        let cap = self.npcs[ni as usize].invent.capacidad;
        for slot in 1..=cap {
            let o = self.npcs[ni as usize].invent.object[slot as usize - 1];
            let (obj, price) = if o.obj_index > 0 {
                let valor = self.obj(o.obj_index)?.valor;
                (
                    Obj {
                        obj_index: o.obj_index,
                        amount: o.amount,
                    },
                    precio_mostrado(valor, desc),
                )
            } else {
                (Obj::default(), 0.0)
            };
            self.write_change_npc_inventory_slot(ui, slot, obj, price)?;
        }
        Ok(())
    }

    /// `WriteChangeNPCInventorySlot` (Protocol.bas:14995).
    pub fn write_change_npc_inventory_slot(
        &mut self,
        ui: i16,
        slot: u8,
        obj: Obj,
        price: f32,
    ) -> VbResult<()> {
        let info = if obj.obj_index >= 1 && obj.obj_index <= self.data.objs.num() {
            self.obj(obj.obj_index)?.clone()
        } else {
            ObjData::default()
        };
        let p = ServerPacket::ChangeNPCInventorySlot {
            slot,
            name: info.name.clone(),
            amount: obj.amount,
            price,
            grh_index: info.grh_index,
            obj_index: obj.obj_index,
            obj_type: long_to_byte(info.obj_type)?,
            max_hit: info.max_hit,
            min_hit: info.min_hit,
            def: info.def,
        };
        self.write(ui, &p);
        Ok(())
    }

    /// `WriteChangeUserTradeSlot` (Protocol.bas:15831).
    fn write_change_user_trade_slot(&mut self, ui: i16, oi: i16, amount: i32) -> VbResult<()> {
        let o = self.obj(oi)?;
        let p = ServerPacket::ChangeUserTradeSlot {
            obj_index: oi,
            name: o.name.clone(),
            amount,
            grh_index: o.grh_index,
            obj_type: long_to_byte(o.obj_type)?,
            max_hit: o.max_hit,
            min_hit: o.min_hit,
            def: o.def,
            sale_price: clng(sale_price(o.valor) as f64)?,
        };
        self.write(ui, &p);
        Ok(())
    }

    /// `IniciarComercioNPC` (Comercio.bas:192).
    pub fn iniciar_comercio_npc(&mut self, ui: i16) -> VbResult<()> {
        let tn = self.users[ui as usize].flags.target_npc;
        self.enviar_npc_inv(ui, tn)?;
        self.users[ui as usize].flags.comerciando = true;
        self.write(ui, &ServerPacket::CommerceInit);
        Ok(())
    }

    /// `SlotEnNPCInv` (Comercio.bas:201).
    fn slot_en_npc_inv(&mut self, ni: i16, objeto: i16, cantidad: i16) -> i32 {
        let n = &mut self.npcs[ni as usize];
        // D-441: `MAX_INVENTORY_SLOTS` del VB6, o 50 en una tienda grande.
        let cap = n.invent.capacidad as i32;
        let mut s: i32 = 1;
        loop {
            let o = n.invent.object[s as usize - 1];
            if o.obj_index == objeto
                && o.amount as i32 + cantidad as i32 <= MAX_INVENTORY_OBJS as i32
            {
                break;
            }
            s += 1;
            if s > cap {
                break;
            }
        }
        if s > cap {
            s = 1;
            loop {
                if n.invent.object[s as usize - 1].obj_index == 0 {
                    break;
                }
                s += 1;
                if s > cap {
                    break;
                }
            }
            if s <= cap {
                n.invent.nro_items += 1;
            }
        }
        s
    }

    /// `EnviarNpcInv` + `WriteTradeOK`: la salida temprana más común de `Comercio`.
    fn comercio_refrescar(&mut self, ui: i16) -> VbResult<()> {
        let tn = self.users[ui as usize].flags.target_npc;
        self.enviar_npc_inv(ui, tn)?;
        self.write(ui, &ServerPacket::TradeOK);
        Ok(())
    }

    fn comercio_rechazo(&mut self, ui: i16, msg: &str, fuente: u8) -> VbResult<()> {
        self.write_console_msg(1, ui, msg, fuente);
        self.comercio_refrescar(ui)
    }

    pub(crate) fn log_obj_comercio(&self, oi: i16, amount: i16, texto: &str) -> VbResult<()> {
        let o = self.obj(oi)?;
        if o.log == 1 || (amount == 1000 && o.no_log != 1) {
            self.log_desarrollo(&format!("{} {} {}", texto, amount, o.name));
        }
        Ok(())
    }

    /// `Comercio` (Comercio.bas:41).
    pub fn comercio(
        &mut self,
        modo: ModoComercio,
        ui: i16,
        ni: i16,
        slot: i32,
        mut cantidad: i16,
    ) -> VbResult<()> {
        if cantidad < 1 || slot < 1 {
            return Ok(());
        }
        if self.en_battle() {
            return self.battle_comercio(modo, ui, ni, slot, cantidad); // D-488
        }
        let tn = self.users[ui as usize].flags.target_npc;
        match modo {
            ModoComercio::Compra => {
                let cap = self.npcs.get(ni as usize).map_or(MAX_INVENTORY_SLOTS, |n| n.invent.capacidad);
                if slot > cap as i32 {
                    return Ok(());
                } else if cantidad > MAX_INVENTORY_OBJS {
                    let name = self.users[ui as usize].name.clone();
                    let msg = format!("{name} ha sido baneado por el sistema anti-cheats.");
                    self.send_data(
                        SendTarget::ToAll,
                        0,
                        &ServerPacket::ConsoleMsg {
                            console: 1,
                            chat: msg,
                            font_index: font::FIGHT,
                        },
                    );
                    self.ban(
                        &name,
                        "Sistema Anti Cheats",
                        &format!(
                            "Intentar hackear el sistema de comercio. Quiso comprar demasiados items:{cantidad}"
                        ),
                    );
                    self.users[ui as usize].flags.ban = 1;
                    self.write_error_msg(ui, "Has sido baneado por el Sistema AntiCheat.");
                    self.flush_buffer(ui);
                    self.close_socket(ui, true);
                    return Ok(());
                }
                self.npc(ni as i32)?;
                let s = slot as usize - 1;
                if self.npcs[ni as usize].invent.object[s].amount <= 0 {
                    return Ok(());
                }
                if cantidad > self.npcs[ni as usize].invent.object[s].amount {
                    cantidad = self.npc(tn as i32)?.invent.object[s].amount;
                }
                let objeto = Obj {
                    amount: cantidad,
                    obj_index: self.npcs[ni as usize].invent.object[s].obj_index,
                };
                // D-268: armaduras de facción, sólo para el ejército y el rango.
                if !self.puede_comprar_faccionaria(ui, objeto.obj_index) {
                    return Ok(());
                }
                // D-463: los pasajes a una ciudad enemiga no se venden.
                let o = self.obj(objeto.obj_index)?;
                let pasaje = (o.obj_type == ot::OT_PASAJES).then_some(o.hasta_map);
                if pasaje.is_some_and(|m| self.pasaje_a_ciudad_enemiga(ui, m)) {
                    return Ok(());
                }
                let valor = self.obj(objeto.obj_index)?.valor;
                let precio = precio_compra(valor, self.descuento_user(ui), cantidad)?;
                if self.users[ui as usize].stats.gld < precio {
                    self.write_console_msg(1, ui, "No tienes suficiente dinero.", font::INFO);
                    return Ok(());
                }
                // D-502: el primer intento de comprar un pergamino inalcanzable sólo avisa.
                if self.users[ui as usize].flags.aviso_pergamino != objeto.obj_index {
                    let aviso = self.pergamino_inalcanzable(ui, objeto.obj_index);
                    if let Some(m) = aviso.or_else(|| self.manual_no_sirve(ui, objeto.obj_index)) {
                        self.users[ui as usize].flags.aviso_pergamino = objeto.obj_index;
                        self.write_console_msg(1, ui, &format!("{m} Si es para otro, compralo de nuevo."), font::INFO);
                        return Ok(());
                    }
                }
                if !self.meter_item_en_inventario(ui, objeto) {
                    return self.comercio_refrescar(ui);
                }
                self.users[ui as usize].stats.gld -= precio;
                self.quitar_npc_inv_item(tn, long_to_byte(slot)?, cantidad)?;
                let nombre = self.users[ui as usize].name.clone();
                self.log_obj_comercio(
                    objeto.obj_index,
                    objeto.amount,
                    &format!("{nombre} compró del NPC"),
                )?;
                let o = self.obj(objeto.obj_index)?;
                if o.obj_type == ot::OT_LLAVES {
                    // D-029: WriteVar(DatPath & "NPCs.dat") va a la carpeta de guardado.
                    let oname = o.name.clone();
                    let numero = self.npcs[ni as usize].numero;
                    let path = self.paths.save("Dat\\NPCs.dat");
                    if let Some(dir) = path.parent() {
                        let _ = std::fs::create_dir_all(dir);
                    }
                    if let Err(e) = vb6compat::ini::write_var(
                        &path,
                        &format!("NPC{numero}"),
                        &format!("obj{slot}"),
                        Some(&format!("{}-0", objeto.obj_index)),
                    ) {
                        tracing::error!("No se pudo escribir {}: {}", path.display(), e);
                    }
                    self.log_venta_casa(&format!("{nombre} compro {oname}"));
                }
            }
            ModoComercio::Venta => {
                let uo = self.user_inv_slot(ui, slot)?;
                if cantidad > uo.amount {
                    cantidad = uo.amount;
                }
                let objeto = Obj {
                    amount: cantidad,
                    obj_index: uo.obj_index,
                };
                if objeto.obj_index == 0 {
                    return Ok(());
                }
                self.npc(ni as i32)?;
                let o = self.obj(objeto.obj_index)?;
                let (newbie, real, caos, otype) = (o.newbie, o.real, o.caos, o.obj_type);
                let milicia = o.milicia;
                let tipo_items = self.npcs[ni as usize].tipo_items as i32;
                if !o.reliquias.is_empty() || o.potenciador.is_some() || o.sin_mercado || o.obj_type == ot::OT_MONTURAS && o.valor == 0 {
                    // D-644, D-659: no tiene precio, y el General lo pagaría 0 y lo revendería gratis. D-664: las armas que sólo salen de un
                    // cofre, las pagaría 1.433 y cualquiera se las compraba por 4.300.
                    return self.comercio_rechazo(ui, "Eso no lo compro. Vendéselo a otro jugador o subastalo.", font::INFO);
                }
                if self.opts.armaduras_faccion_venta && (real == 1 || caos == 1 || milicia == 1) {
                    // D-268: ninguna ropa de facción se vende a un NPC (el VB6 deja vender las
                    // de la Milicia y, a un NPC llamado "SR"/"SC", las otras).
                    return self.comercio_rechazo(
                        ui,
                        "No podés vender tu armadura faccionaria.",
                        font::INFO,
                    );
                }
                if newbie == 1 {
                    return self.comercio_rechazo(
                        ui,
                        "Lo siento, no comercio objetos para newbies.",
                        font::INFO,
                    );
                } else if (tipo_items != otype && tipo_items != ot::OT_CUALQUIERA)
                    || objeto.obj_index == I_ORO
                {
                    return self.comercio_rechazo(
                        ui,
                        "Lo siento, no estoy interesado en este tipo de objetos.",
                        font::INFO,
                    );
                } else if real == 1 {
                    if self.npcs[ni as usize].name != "SR" {
                        return self.comercio_rechazo(
                            ui,
                            "No puedes Vender Tu armadura Faccionaria.",
                            font::INFO,
                        );
                    }
                } else if caos == 1 {
                    if self.npcs[ni as usize].name != "SC" {
                        return self.comercio_rechazo(
                            ui,
                            "No puedes Vender Tu armadura Faccionaria.",
                            font::INFO,
                        );
                    }
                } else if uo.amount < 0 || cantidad == 0 {
                    return Ok(());
                } else if self.users[ui as usize].flags.privilegios & player_type::CONSEJERO != 0 {
                    return self.comercio_rechazo(ui, "No puedes vender items.", font::WARNING);
                }
                self.quitar_user_inv_item(ui, long_to_byte(slot)?, cantidad)?;
                let precio = precio_venta(self.obj(objeto.obj_index)?.valor, cantidad)?;
                let u = &mut self.users[ui as usize];
                u.stats.gld = u.stats.gld.checked_add(precio).ok_or(VbError::Overflow)?;
                if u.stats.gld > MAXORO {
                    u.stats.gld = MAXORO;
                }
                let npc_slot = self.slot_en_npc_inv(ni, objeto.obj_index, objeto.amount);
                if npc_slot <= self.npcs[ni as usize].invent.capacidad as i32 {
                    let o = &mut self.npcs[ni as usize].invent.object[npc_slot as usize - 1];
                    o.obj_index = objeto.obj_index;
                    o.amount += objeto.amount;
                    if o.amount > MAX_INVENTORY_OBJS {
                        o.amount = MAX_INVENTORY_OBJS;
                    }
                }
                let nombre = self.users[ui as usize].name.clone();
                self.log_obj_comercio(
                    objeto.obj_index,
                    objeto.amount,
                    &format!("{nombre} vendió al NPC"),
                )?;
            }
        }
        self.update_user_inv(true, ui, 0)?;
        self.write_update_user_stats(ui)?;
        self.comercio_refrescar(ui)?;
        self.subir_skill(ui, skill::COMERCIAR)
    }

    // ------------------------------------------------------------------
    // Comercio entre usuarios (mdlCOmercioConUsuario.bas)
    // ------------------------------------------------------------------

    /// `FinComerciarUsu` con el chequeo de rango de `UserList(i)` (error 9).
    fn fin_comerciar_usu_checked(&mut self, i: i32) -> VbResult<()> {
        self.user(i)?;
        self.fin_comerciar_usu(i as i16);
        Ok(())
    }

    /// `IniciarComercioConUsuario` (mdlCOmercioConUsuario.bas:43).
    pub fn iniciar_comercio_con_usuario(&mut self, origen: i16, destino: i16) {
        if let Err(e) = self.iniciar_comercio_con_usuario_inner(origen, destino) {
            tracing::error!("Error en IniciarComercioConUsuario: {}", e);
        }
    }

    fn iniciar_comercio_con_usuario_inner(&mut self, origen: i16, destino: i16) -> VbResult<()> {
        if self.user(origen as i32)?.com_usu.dest_usu == destino
            && self.user(destino as i32)?.com_usu.dest_usu == origen
        {
            self.update_user_inv(true, origen, 0)?;
            self.write(origen, &ServerPacket::UserCommerceInit);
            self.users[origen as usize].flags.comerciando = true;
            self.update_user_inv(true, destino, 0)?;
            self.write(destino, &ServerPacket::UserCommerceInit);
            self.users[destino as usize].flags.comerciando = true;
        } else {
            let msg = format!(
                "{} desea comerciar. Si deseas aceptar, Escribe /COMERCIAR.",
                self.users[origen as usize].name
            );
            self.write_console_msg(1, destino, &msg, font::TALK);
            self.users[destino as usize].flags.target_user = origen;
        }
        self.flush_buffer(destino);
        Ok(())
    }

    /// `EnviarObjetoTransaccion` (mdlCOmercioConUsuario.bas:77).
    fn enviar_objeto_transaccion(&mut self, a_quien: i16) -> VbResult<()> {
        let dest = self.user(a_quien as i32)?.com_usu.dest_usu;
        let d = self.user(dest as i32)?;
        let obj_cant = d.com_usu.cant;
        let obj_ind = if d.com_usu.objeto == FLAGORO {
            I_ORO
        } else {
            self.user_inv_slot(dest, slot_real(d.com_usu.objeto))?.obj_index
        };
        if obj_cant <= 0 || obj_ind <= 0 {
            return Ok(());
        }
        self.write_change_user_trade_slot(a_quien, obj_ind, obj_cant)?;
        self.flush_buffer(a_quien);
        Ok(())
    }

    /// Arma `Obj1`/`Obj2` de `AceptarComercioUsu` y valida que alcance la cantidad.
    fn obj_ofrecido(&mut self, ui: i16) -> VbResult<(Obj, bool)> {
        let c = self.users[ui as usize].com_usu.clone();
        if c.objeto == FLAGORO {
            let falta = c.cant > self.users[ui as usize].stats.gld;
            Ok((
                Obj {
                    obj_index: I_ORO,
                    amount: 0,
                },
                falta,
            ))
        } else {
            let amount = long_to_int(c.cant)?;
            let uo = self.user_inv_slot(ui, slot_real(c.objeto))?;
            Ok((
                Obj {
                    obj_index: uo.obj_index,
                    amount,
                },
                amount > uo.amount || uo.obj_index != c.obj_index,
            ))
        }
    }

    /// `AceptarComercioUsu` (mdlCOmercioConUsuario.bas:118).
    pub fn aceptar_comercio_usu(&mut self, ui: i16) -> VbResult<()> {
        let mut terminar = false;
        let dest = self.users[ui as usize].com_usu.dest_usu;
        if dest <= 0 || dest > self.max_users {
            terminar = true;
        }
        let otro = dest;
        if !terminar
            && (!self.user(otro as i32)?.flags.user_logged
                || !self.users[ui as usize].flags.user_logged)
        {
            terminar = true;
        }
        if !terminar && self.users[otro as usize].com_usu.dest_usu != ui {
            terminar = true;
        }
        if !terminar && self.users[otro as usize].name != self.users[ui as usize].com_usu.dest_nick
        {
            terminar = true;
        }
        if !terminar && self.users[ui as usize].name != self.users[otro as usize].com_usu.dest_nick
        {
            terminar = true;
        }
        if terminar {
            self.fin_comerciar_usu(ui);
            // R-045: la condición está invertida en el original; con un índice inválido
            // `UserList(OtroUserIndex)` da error 9.
            if otro <= 0 || otro > self.max_users {
                self.fin_comerciar_usu_checked(otro as i32)?;
                self.flush_buffer(otro);
            }
            return Ok(());
        }

        self.users[ui as usize].com_usu.acepto = true;
        if !self.users[otro as usize].com_usu.acepto {
            self.write_console_msg(
                1,
                ui,
                "El otro usuario aun no ha aceptado tu oferta.",
                font::TALK,
            );
            return Ok(());
        }

        let (obj1, falta1) = self.obj_ofrecido(ui)?;
        if falta1 {
            self.write_console_msg(1, ui, "No tienes esa cantidad.", font::TALK);
        }
        let (obj2, falta2) = self.obj_ofrecido(otro)?;
        if falta2 {
            self.write_console_msg(1, otro, "No tienes esa cantidad.", font::TALK);
        }
        if falta1 || falta2 {
            for (quien, suyo) in [(ui, falta2), (otro, falta1)] {
                if suyo {
                    self.write_console_msg(1, quien, "El otro ya no tiene lo que ofreció: el comercio se canceló.", font::TALK);
                }
            }
            self.fin_comerciar_usu(ui);
            self.fin_comerciar_usu(otro);
            self.flush_buffer(otro);
            return Ok(());
        }
        self.flush_buffer(otro);

        let nombre_ui = self.users[ui as usize].name.clone();
        let nombre_otro = self.users[otro as usize].name.clone();

        // Lo que da el otro.
        if self.users[otro as usize].com_usu.objeto == FLAGORO {
            let cant = self.users[otro as usize].com_usu.cant;
            self.users[otro as usize].stats.gld -= cant;
            if cant > MAX_ORO_LOGUEABLE {
                self.log_desarrollo(&format!(
                    "{nombre_otro} solto oro en comercio seguro con {nombre_ui}. Cantidad: {cant}"
                ));
            }
            self.write_update_user_stats(otro)?;
            let u = &mut self.users[ui as usize];
            u.stats.gld = u.stats.gld.checked_add(cant).ok_or(VbError::Overflow)?;
            if cant > MAX_ORO_LOGUEABLE {
                self.log_desarrollo(&format!(
                    "{nombre_ui} recibio oro en comercio seguro con {nombre_otro}. Cantidad: {cant}"
                ));
            }
            self.write_update_user_stats(ui)?;
        } else {
            if !self.meter_item_en_inventario(ui, obj2) {
                let pos = self.users[ui as usize].pos;
                self.tirar_item_al_piso(pos, obj2, true);
            }
            self.quitar_objetos(obj2.obj_index, obj2.amount, otro)?;
            self.log_comercio_seguro(obj2, &nombre_otro, &nombre_ui, &nombre_otro, &nombre_ui)?;
        }

        // Lo que da este usuario.
        if self.users[ui as usize].com_usu.objeto == FLAGORO {
            let cant = self.users[ui as usize].com_usu.cant;
            self.users[ui as usize].stats.gld -= cant;
            if cant > MAX_ORO_LOGUEABLE {
                self.log_desarrollo(&format!(
                    "{nombre_ui} soltó oro en comercio seguro con {nombre_otro}. Cantidad: {cant}"
                ));
            }
            self.write_update_user_stats(ui)?;
            let u = &mut self.users[otro as usize];
            u.stats.gld = u.stats.gld.checked_add(cant).ok_or(VbError::Overflow)?;
            self.write_update_user_stats(otro)?;
        } else {
            if !self.meter_item_en_inventario(otro, obj1) {
                let pos = self.users[otro as usize].pos;
                self.tirar_item_al_piso(pos, obj1, true);
            }
            self.quitar_objetos(obj1.obj_index, obj1.amount, ui)?;
            // El segundo log del original invierte los nombres (mdlCOmercioConUsuario.bas:270).
            self.log_comercio_seguro(obj1, &nombre_ui, &nombre_otro, &nombre_otro, &nombre_ui)?;
        }

        self.update_user_inv(true, ui, 0)?;
        self.update_user_inv(true, otro, 0)?;
        self.fin_comerciar_usu(ui);
        self.fin_comerciar_usu(otro);
        // D-645: los dos a la vez. Si se guarda uno solo y el servidor se corta, lo que cambió de manos queda en los dos o en ninguno.
        self.guardar_ahora(ui);
        self.guardar_ahora(otro);
        Ok(())
    }

    /// Los dos `LogDesarrollo` de cada lado de `AceptarComercioUsu`: el de `Log = 1` usa
    /// `(da, recibe)` y el de "mucha cantidad" usa `(da2, recibe2)`.
    fn log_comercio_seguro(
        &self,
        obj: Obj,
        da: &str,
        recibe: &str,
        da2: &str,
        recibe2: &str,
    ) -> VbResult<()> {
        let o = self.obj(obj.obj_index)?;
        if o.log == 1 {
            self.log_desarrollo(&format!(
                "{da} le pasó en comercio seguro a {recibe} {} {}",
                obj.amount, o.name
            ));
        }
        if obj.amount as i32 > MAX_OBJ_LOGUEABLE && o.no_log != 1 {
            self.log_desarrollo(&format!(
                "{da2} le pasó en comercio seguro a {recibe2} {} {}",
                obj.amount, o.name
            ));
        }
        Ok(())
    }

    // ------------------------------------------------------------------
    // Handlers de Protocol.bas
    // ------------------------------------------------------------------

    /// `HandleCommerceEnd` (Protocol.bas:1898).
    pub fn handle_commerce_end(&mut self, ui: i16) {
        self.users[ui as usize].flags.comerciando = false;
        self.write(ui, &ServerPacket::CommerceEnd);
    }

    /// `HandleUserCommerceEnd` (Protocol.bas:1917). La condición es
    /// `.ComUsu.DestUsu > 0 And UserList(.ComUsu.DestUsu).ComUsu.DestUsu = UserIndex`: VB
    /// evalúa los dos lados del `And`, así que sin comercio en curso (`DestUsu = 0`)
    /// `UserList(0)` da error 9 y se cierra la conexión (AUDITORIA-2 A2-01).
    pub fn handle_user_commerce_end(&mut self, ui: i16) -> VbResult<()> {
        let dest = self.users[ui as usize].com_usu.dest_usu;
        if dest <= 0 && self.opts.ignorar_fin_comercio_sin_comercio {
            // D-087: el cliente manda el fin de comercio al cerrar la ventana aunque el otro ya
            // lo haya terminado; sin comercio en curso no hay nada que hacer.
            return Ok(());
        }
        let es_conmigo = self.user(dest as i32)?.com_usu.dest_usu == ui;
        if dest > 0 && es_conmigo {
            let msg = format!(
                "{} ha dejado de comerciar con vos.",
                self.users[ui as usize].name
            );
            self.write_console_msg(1, dest, &msg, font::TALK);
            self.fin_comerciar_usu(dest);
            self.flush_buffer(dest);
        }
        self.fin_comerciar_usu(ui);
        Ok(())
    }

    /// `HandleUserCommerceReject` (Protocol.bas:1984).
    pub fn handle_user_commerce_reject(&mut self, ui: i16) -> VbResult<()> {
        let other = self.users[ui as usize].com_usu.dest_usu;
        if other > 0 && self.user(other as i32)?.flags.user_logged {
            let msg = format!("{} ha rechazado tu oferta.", self.users[ui as usize].name);
            self.write_console_msg(1, other, &msg, font::TALK);
            self.fin_comerciar_usu(other);
            self.flush_buffer(other);
        }
        self.write_console_msg(
            1,
            ui,
            "Has rechazado la oferta del otro usuario.",
            font::TALK,
        );
        self.fin_comerciar_usu(ui);
        Ok(())
    }

    /// Chequeos comunes de `HandleCommerceBuy`/`HandleCommerceSell`. Devuelve el NPC.
    fn commerce_npc_valido(&mut self, ui: i16) -> VbResult<Option<i16>> {
        if self.users[ui as usize].flags.muerto == 1 {
            self.write_console_msg(1, ui, "¡¡Estás muerto!!", font::INFO);
            return Ok(None);
        }
        let tn = self.users[ui as usize].flags.target_npc;
        if tn < 1 {
            return Ok(None);
        }
        let n = self.npc(tn as i32)?;
        if n.comercia == 0 {
            let ci = n.ch.char_index;
            self.send_data(
                SendTarget::ToPCArea,
                ui,
                &chat_over_head("No tengo ningún interés en comerciar.", ci, VB_WHITE),
            );
            return Ok(None);
        }
        Ok(Some(tn))
    }

    /// `HandleCommerceBuy` (Protocol.bas:3083).
    pub fn handle_commerce_buy(&mut self, ui: i16, slot: u8, amount: i16) -> VbResult<()> {
        let Some(tn) = self.commerce_npc_valido(ui)? else {
            return Ok(());
        };
        if !self.users[ui as usize].flags.comerciando {
            self.write_console_msg(1, ui, "No estás comerciando", font::INFO);
            return Ok(());
        }
        self.comercio(ModoComercio::Compra, ui, tn, slot as i32, amount)
    }

    /// `HandleCommerceSell` (Protocol.bas:3180). No exige `flags.Comerciando` (R-046).
    pub fn handle_commerce_sell(&mut self, ui: i16, slot: u8, amount: i16) -> VbResult<()> {
        let Some(tn) = self.commerce_npc_valido(ui)? else {
            return Ok(());
        };
        self.comercio(ModoComercio::Venta, ui, tn, slot as i32, amount)
    }

    /// `HandleUserCommerceOffer` (Protocol.bas:3437).
    pub fn handle_user_commerce_offer(&mut self, ui: i16, slot: u8, amount: i32) -> VbResult<()> {
        let t_user = self.users[ui as usize].com_usu.dest_usu;
        // D-439: el oro llega con el `FLAGORO` de la conexión (26 o 44 con 36 casillas) y se
        // guarda como `FLAGORO`; una casilla 26 de verdad se guarda como `SLOT_26_NUEVO`.
        let flag_oro = self.users[ui as usize].invent.flag_oro();
        let slot = if slot == flag_oro {
            FLAGORO
        } else if !self.users[ui as usize].invent.valido(slot as i32) {
            return Ok(());
        } else if slot as i16 == FLAGORO {
            SLOT_26_NUEVO
        } else {
            slot as i16
        };
        if amount <= 0 {
            return Ok(());
        }
        if t_user < 1 || t_user > self.max_users {
            return Ok(());
        }
        if self.users[t_user as usize].com_usu.dest_usu != ui {
            self.fin_comerciar_usu(ui);
            return Ok(());
        }
        if !self.users[t_user as usize].flags.user_logged
            || self.users[t_user as usize].flags.muerto == 1
        {
            self.fin_comerciar_usu(ui);
            return Ok(());
        }
        let tiene = if slot == FLAGORO {
            self.users[ui as usize].stats.gld
        } else {
            self.user_inv_slot(ui, slot_real(slot))?.amount as i32
        };
        if amount > tiene {
            self.write_console_msg(1, ui, "No tienes esa cantidad.", font::TALK);
            return Ok(());
        }
        if self.users[ui as usize].com_usu.objeto > 0 {
            self.write_console_msg(1, ui, "No puedes cambiar tu oferta.", font::TALK);
            return Ok(());
        }
        let u = &self.users[ui as usize];
        if u.flags.navegando == 1 && u.invent.barco_slot as i32 == slot_real(slot) {
            self.write_console_msg(
                1,
                ui,
                "No podés vender tu barco mientras lo estés usando.",
                font::TALK,
            );
            return Ok(());
        }
        // D-465: el equipo de un ejército no se le pasa a alguien de afuera.
        if self.opts.rangos_faccion_v2 && slot != FLAGORO {
            let oi = self.user_inv_slot(ui, slot_real(slot))?.obj_index;
            if self.ejercito_de_obj(oi).is_some() && !self.faccion_puede_usar_item(t_user, oi)? {
                self.write_console_msg(1, ui, "Sólo podés darle ese equipo a alguien de tu mismo ejército.", font::TALK);
                return Ok(());
            }
        }
        let obj_index = if slot == FLAGORO { I_ORO } else { self.user_inv_slot(ui, slot_real(slot))?.obj_index };
        let u = &mut self.users[ui as usize];
        u.com_usu.obj_index = obj_index;
        u.com_usu.objeto = slot;
        u.com_usu.cant = amount;
        if self.users[t_user as usize].com_usu.acepto {
            self.users[t_user as usize].com_usu.acepto = false;
            let msg = format!("{} ha cambiado su oferta.", self.users[ui as usize].name);
            self.write_console_msg(1, t_user, &msg, font::TALK);
        }
        self.enviar_objeto_transaccion(t_user)
    }

    /// `HandleCommerceStart` (Protocol.bas:5058).
    pub fn handle_commerce_start(&mut self, ui: i16) -> VbResult<()> {
        if self.users[ui as usize].flags.muerto == 1 {
            self.write_console_msg(1, ui, "¡¡Estás muerto!!", font::INFO);
            return Ok(());
        }
        if self.users[ui as usize].flags.comerciando {
            self.write_console_msg(1, ui, "Ya estás comerciando", font::INFO);
            return Ok(());
        }
        let tn = self.users[ui as usize].flags.target_npc;
        let tu = self.users[ui as usize].flags.target_user;
        if tn > 0 {
            let n = self.npc(tn as i32)?;
            if n.comercia == 0 {
                if !n.desc.is_empty() {
                    let p = chat_over_head(
                        "No tengo ningún interés en comerciar.",
                        n.ch.char_index,
                        VB_WHITE,
                    );
                    self.write(ui, &p);
                }
                return Ok(());
            }
            if distancia(n.pos, self.users[ui as usize].pos) > 3 {
                self.write_console_msg(1, ui, "Estás demasiado lejos del vendedor.", font::INFO);
                return Ok(());
            }
            if self.npc_rechaza_enemigo(ui, tn) {
                return Ok(());
            }
            self.iniciar_comercio_npc(ui)?;
        } else if tu > 0 {
            if self.users[ui as usize].flags.privilegios & player_type::CONSEJERO != 0 {
                self.write_console_msg(1, ui, "No puedes vender items.", font::WARNING);
                return Ok(());
            }
            if self.user(tu as i32)?.flags.muerto == 1 {
                self.write_console_msg(
                    1,
                    ui,
                    "¡¡No puedes comerciar con los muertos!!",
                    font::INFO,
                );
                return Ok(());
            }
            if tu == ui {
                self.write_console_msg(1, ui, "No puedes comerciar con vos mismo...", font::INFO);
                return Ok(());
            }
            if distancia(self.users[tu as usize].pos, self.users[ui as usize].pos) > 3 {
                self.write_console_msg(1, ui, "Estás demasiado lejos del usuario.", font::INFO);
                return Ok(());
            }
            let t = &self.users[tu as usize];
            if t.flags.comerciando && t.com_usu.dest_usu != ui {
                self.write_console_msg(
                    1,
                    ui,
                    "No puedes comerciar con el usuario en este momento.",
                    font::INFO,
                );
                return Ok(());
            }
            let nick = self.users[tu as usize].name.clone();
            let c = &mut self.users[ui as usize].com_usu;
            c.dest_usu = tu;
            c.dest_nick = nick;
            c.cant = 0;
            c.objeto = 0;
            c.acepto = false;
            self.iniciar_comercio_con_usuario(ui, tu);
        } else {
            self.write_console_msg(
                1,
                ui,
                "Primero haz clic izquierdo sobre el personaje.",
                font::INFO,
            );
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Comercio.bas:230 — `Descuento = 1 + skill / 100` en Single.
    #[test]
    fn descuento_single() {
        assert_eq!(descuento(0), 1.0);
        assert_eq!(descuento(100), 2.0);
        assert_eq!(descuento(33), 1.33f32);
    }

    /// Comercio.bas:80 — `CLng((Valor / Descuento * Cantidad) + 0.5)`.
    #[test]
    fn precio_compra_redondeo() {
        // Sin skill: 10 * 1 + 0.5 = 10.5 ⇒ CLng redondea al par ⇒ 10 (R-044).
        assert_eq!(precio_compra(10, descuento(0), 1).unwrap(), 10);
        // 11 + 0.5 = 11.5 ⇒ 12.
        assert_eq!(precio_compra(11, descuento(0), 1).unwrap(), 12);
        // Skill 50: 100 / 1.5 = 66.67 * 3 = 200 + 0.5 = 200.5 ⇒ 200.
        assert_eq!(precio_compra(100, descuento(50), 3).unwrap(), 200);
        // Skill 10: 1000 / 1.1(single) = 909.0908... + 0.5 ⇒ 910 (techo).
        assert_eq!(precio_compra(1000, descuento(10), 1).unwrap(), 910);
    }

    /// Comercio.bas:173 — `Fix(SalePrice(Valor) * Cantidad)`, SalePrice = Valor / 3.
    #[test]
    fn precio_venta_fix() {
        assert_eq!(precio_venta(10, 1).unwrap(), 3);
        assert_eq!(precio_venta(10, 3).unwrap(), 10);
        assert_eq!(precio_venta(100, 7).unwrap(), 233);
        assert_eq!(precio_venta(1, 1).unwrap(), 0);
    }

    /// Protocol.bas:15848 — `WriteLong(SalePrice(Valor))`: CLng del Single (al par).
    #[test]
    fn sale_price_en_long() {
        assert_eq!(clng(sale_price(10) as f64).unwrap(), 3);
        assert_eq!(clng(sale_price(20) as f64).unwrap(), 7);
    }

    /// Comercio.bas:254 — precio mostrado `Valor / Descuento` como Single.
    #[test]
    fn precio_mostrado_single() {
        assert_eq!(precio_mostrado(100, descuento(0)), 100.0);
        assert_eq!(precio_mostrado(150, descuento(50)), 100.0);
    }
}

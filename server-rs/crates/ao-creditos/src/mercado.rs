//! D-565: las ventas entre jugadores (`docs-migracion/PLAN-WEB.md` §4), en el mismo archivo que los
//! créditos: así apartar la comisión y publicar, o devolverla y retirar, es una sola operación.
//!
//! - **`ventas`**: qué se vende, a cuánto y en qué anda ([`Estado`]).
//! - **`venta_pasos`**: todo lo que pasó con cada venta y quién lo hizo. No se edita ni se borra.
//! - **`operaciones`**: los números de operación usados. Cada uno sirve para una sola venta.
//! - **`faltas`**: reservas sin pagar y reclamos perdidos.
//!
//! Se vende un objeto o, desde D-566, un personaje entero ([`Venta::es_personaje`]).
//!
//! Acá no se mueve nada: eso es de `ao-game/src/mercado.rs`. Un cambio de estado dice de qué
//! estados puede venir; si la venta ya no estaba en uno de esos, no pasa nada y devuelve `false`.

use crate::{anotar, mayus, saldo, Libro, Renglon, Res, Saldo};
use rusqlite::{params, OptionalExtension, Row, Transaction};

/// Dónde está el objeto: en `Publicando` todavía puede estar en la bóveda; desde `Venta` hasta `Aprobada` y
/// en `Devolviendo` lo guarda el servidor; en `Vendida`, `Retirada` y `Anulada` ya está en una bóveda.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Estado {
    Publicando,
    Venta,
    Reservada,
    /// El comprador subió el comprobante.
    Pagada,
    /// El vendedor vio la plata.
    Confirmada,
    /// Lo tiene que resolver el staff.
    Reclamo,
    /// El staff la aprobó: falta que llegue a la bóveda del comprador.
    Aprobada,
    Vendida,
    /// Vuelve al vendedor: falta que llegue a su bóveda.
    Devolviendo,
    Retirada,
    /// No se llegó a publicar.
    Anulada,
    /// D-569: el comprador desconoció el pago y el staff la deshace: falta que el personaje vuelva.
    Deshaciendo,
    Deshecha,
}

use Estado::*;

impl Estado {
    pub const TODOS: [(Estado, &'static str); 13] = [
        (Publicando, "publicando"),
        (Venta, "venta"),
        (Reservada, "reservada"),
        (Pagada, "pagada"),
        (Confirmada, "confirmada"),
        (Reclamo, "reclamo"),
        (Aprobada, "aprobada"),
        (Vendida, "vendida"),
        (Devolviendo, "devolviendo"),
        (Retirada, "retirada"),
        (Anulada, "anulada"),
        (Deshaciendo, "deshaciendo"),
        (Deshecha, "deshecha"),
    ];
    /// Las que no terminaron.
    pub const ABIERTAS: [Estado; 9] = [Publicando, Venta, Reservada, Pagada, Confirmada, Reclamo, Aprobada, Devolviendo, Deshaciendo];

    pub fn texto(self) -> &'static str {
        Self::TODOS.iter().find(|x| x.0 == self).map_or("", |x| x.1)
    }

    fn de(t: &str) -> Estado {
        Self::TODOS.iter().find(|x| x.1 == t).map_or(Reclamo, |x| x.0)
    }

    pub fn abierta(self) -> bool {
        Self::ABIERTAS.contains(&self)
    }
}

/// Lo que va en `objeto` cuando lo que se vende es el personaje (D-566). No hay ningún objeto con ese número.
pub const PERSONAJE: i64 = 0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Venta {
    pub id: i64,
    pub creada: i64,
    /// El vendedor, y el personaje de cuya bóveda salió o el que se vende.
    pub cuenta: String,
    pub personaje: String,
    pub objeto: i64,
    pub cantidad: i64,
    pub nombre: String,
    /// En pesos.
    pub precio: i64,
    pub alias: String,
    pub titular: String,
    pub comision: Saldo,
    pub estado: Estado,
    /// Cuándo pasó a ese estado.
    pub cambio: i64,
    /// Hasta cuándo vale ese estado (0: no vence).
    pub vence: i64,
    pub comprador: String,
    /// El personaje a cuya bóveda va.
    pub recibe: String,
    /// De quién es la cuenta que pagó.
    pub pagador: String,
    pub operacion: String,
    /// Cuántos comprobantes se subieron, con los de compradores anteriores. El último es el que vale, si hay
    /// `operacion`.
    pub comprobantes: i64,
    /// Lo último que escribió el staff o el vendedor sobre un problema.
    pub nota: String,
}

impl Venta {
    /// Se vende el personaje entero y no un objeto suyo.
    pub fn es_personaje(&self) -> bool {
        self.objeto == PERSONAJE
    }
}

/// Lo que se publica.
#[derive(Debug, Clone, Default)]
pub struct Publicar<'a> {
    pub cuenta: &'a str,
    pub personaje: &'a str,
    pub objeto: i64,
    pub cantidad: i64,
    pub nombre: &'a str,
    pub precio: i64,
    pub alias: &'a str,
    pub titular: &'a str,
    pub comision: i64,
    /// Número único del pedido.
    pub pedido: &'a str,
    /// Publicaciones abiertas que puede tener la cuenta.
    pub tope: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Publicada {
    Hecha(i64),
    /// Ese pedido ya se había hecho.
    Repetida(i64),
    SinSaldo,
    /// Llegó al tope de publicaciones.
    Muchas,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pagado {
    /// Con el número del comprobante.
    Hecho(i64),
    /// Ese número de operación es de otra venta.
    OperacionUsada,
    NoSePuede,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paso {
    pub cuando: i64,
    pub quien: String,
    pub que: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Falta {
    /// Reservó y no pagó.
    SinPagar,
    /// Perdió un reclamo.
    Reclamo,
}

impl Falta {
    pub(crate) fn texto(self) -> &'static str {
        match self {
            Falta::SinPagar => "sin pagar",
            Falta::Reclamo => "reclamo",
        }
    }
}

/// Lo que hizo una cuenta en el mercado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Historial {
    pub vendio: i64,
    pub compro: i64,
    pub sin_pagar: i64,
    pub reclamos: i64,
}

pub(crate) const ESQUEMA: &str = "
CREATE TABLE IF NOT EXISTS ventas(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  creada INTEGER NOT NULL,
  cuenta TEXT NOT NULL,
  personaje TEXT NOT NULL,
  objeto INTEGER NOT NULL,
  cantidad INTEGER NOT NULL CHECK(cantidad > 0),
  nombre TEXT NOT NULL,
  precio INTEGER NOT NULL CHECK(precio > 0),
  alias TEXT NOT NULL,
  titular TEXT NOT NULL,
  comprados INTEGER NOT NULL,
  regalo INTEGER NOT NULL,
  pedido TEXT NOT NULL,
  estado TEXT NOT NULL,
  cambio INTEGER NOT NULL,
  vence INTEGER NOT NULL DEFAULT 0,
  comprador TEXT NOT NULL DEFAULT '',
  recibe TEXT NOT NULL DEFAULT '',
  pagador TEXT NOT NULL DEFAULT '',
  operacion TEXT NOT NULL DEFAULT '',
  comprobantes INTEGER NOT NULL DEFAULT 0,
  nota TEXT NOT NULL DEFAULT '',
  UNIQUE(cuenta, pedido));
CREATE INDEX IF NOT EXISTS ven_estado ON ventas(estado);
CREATE INDEX IF NOT EXISTS ven_cuenta ON ventas(cuenta);
CREATE INDEX IF NOT EXISTS ven_comprador ON ventas(comprador);
CREATE TRIGGER IF NOT EXISTS ven_fijo
  BEFORE UPDATE OF id, creada, cuenta, objeto, cantidad, nombre, precio, comprados, regalo, pedido ON ventas
  BEGIN SELECT RAISE(ABORT, 'las ventas no se editan'); END;
CREATE TRIGGER IF NOT EXISTS ven_queda BEFORE DELETE ON ventas
  BEGIN SELECT RAISE(ABORT, 'las ventas no se borran'); END;
CREATE TABLE IF NOT EXISTS venta_pasos(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  venta INTEGER NOT NULL,
  cuando INTEGER NOT NULL,
  quien TEXT NOT NULL,
  que TEXT NOT NULL);
CREATE INDEX IF NOT EXISTS paso_venta ON venta_pasos(venta);
CREATE TRIGGER IF NOT EXISTS paso_fijo BEFORE UPDATE ON venta_pasos
  BEGIN SELECT RAISE(ABORT, 'los pasos no se editan'); END;
CREATE TRIGGER IF NOT EXISTS paso_queda BEFORE DELETE ON venta_pasos
  BEGIN SELECT RAISE(ABORT, 'los pasos no se borran'); END;
CREATE TABLE IF NOT EXISTS operaciones(
  numero TEXT PRIMARY KEY,
  venta INTEGER NOT NULL);
CREATE TABLE IF NOT EXISTS faltas(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  cuenta TEXT NOT NULL,
  cuando INTEGER NOT NULL,
  venta INTEGER NOT NULL,
  tipo TEXT NOT NULL);
CREATE INDEX IF NOT EXISTS falta_cuenta ON faltas(cuenta);
";

const COLUMNAS: &str = "id,creada,cuenta,personaje,objeto,cantidad,nombre,precio,alias,titular,comprados,regalo,estado,cambio,vence,\
                        comprador,recibe,pagador,operacion,comprobantes,nota";
/// Cómo empieza el paso de una captura: sigue el número.
pub const CAPTURA: &str = "manda la captura ";
/// Olvida al comprador.
const SIN_COMPRADOR: &str = "comprador='', recibe='', pagador='', operacion='', nota=''";

fn venta_de(r: &Row<'_>) -> Res<Venta> {
    Ok(Venta {
        id: r.get(0)?,
        creada: r.get(1)?,
        cuenta: r.get(2)?,
        personaje: r.get(3)?,
        objeto: r.get(4)?,
        cantidad: r.get(5)?,
        nombre: r.get(6)?,
        precio: r.get(7)?,
        alias: r.get(8)?,
        titular: r.get(9)?,
        comision: Saldo { comprados: r.get(10)?, regalo: r.get(11)? },
        estado: Estado::de(&r.get::<_, String>(12)?),
        cambio: r.get(13)?,
        vence: r.get(14)?,
        comprador: r.get(15)?,
        recibe: r.get(16)?,
        pagador: r.get(17)?,
        operacion: r.get(18)?,
        comprobantes: r.get(19)?,
        nota: r.get(20)?,
    })
}

pub(crate) fn buscar(db: &rusqlite::Connection, id: i64) -> Res<Option<Venta>> {
    db.query_row(&format!("SELECT {COLUMNAS} FROM ventas WHERE id=?1"), [id], venta_de).optional()
}

/// `'venta','reservada'`: los nombres son fijos, no hay nada que escapar.
fn lista(e: &[Estado]) -> String {
    e.iter().map(|e| format!("'{}'", e.texto())).collect::<Vec<_>>().join(",")
}

fn anotar_paso(t: &Transaction<'_>, venta: i64, ahora: i64, quien: &str, que: &str) -> Res<()> {
    t.execute("INSERT INTO venta_pasos(venta,cuando,quien,que) VALUES(?1,?2,?3,?4)", params![venta, ahora, quien, que])?;
    Ok(())
}

pub(crate) fn anotar_falta(t: &Transaction<'_>, cuenta: &str, venta: i64, f: Falta, ahora: i64) -> Res<()> {
    t.execute("INSERT INTO faltas(cuenta,cuando,venta,tipo) VALUES(?1,?2,?3,?4)", params![cuenta, ahora, venta, f.texto()])?;
    Ok(())
}

/// Un cambio de estado y su renglón en la historia.
pub(crate) struct Cambio<'a> {
    pub id: i64,
    pub de: &'a [Estado],
    pub a: Estado,
    pub vence: i64,
    /// Más columnas que cambian: texto fijo del programa, con `?1`… para los valores.
    pub mas: &'a str,
    pub con: &'a [&'a dyn rusqlite::ToSql],
    pub quien: &'a str,
    pub que: &'a str,
    pub ahora: i64,
}

pub(crate) fn cambiar(t: &Transaction<'_>, c: &Cambio<'_>) -> Res<bool> {
    let coma = if c.mas.is_empty() { "" } else { ", " };
    let sql = format!(
        "UPDATE ventas SET estado='{}', cambio={}, vence={}{coma}{} WHERE id={} AND estado IN ({})",
        c.a.texto(),
        c.ahora,
        c.vence,
        c.mas,
        c.id,
        lista(c.de)
    );
    if t.execute(&sql, c.con)? == 0 {
        return Ok(false);
    }
    anotar_paso(t, c.id, c.ahora, c.quien, c.que)?;
    Ok(true)
}

impl Libro {
    /// Aparta la comisión y anota la venta. El objeto sigue en la bóveda hasta que se lo saque.
    pub fn venta_crear(&mut self, p: &Publicar<'_>, ahora: i64) -> Res<Publicada> {
        let cuenta = mayus(p.cuenta);
        let t = self.transaccion()?;
        let ya: Option<i64> = t.query_row("SELECT id FROM ventas WHERE cuenta=?1 AND pedido=?2", [&cuenta, p.pedido], |r| r.get(0)).optional()?;
        if let Some(id) = ya {
            return Ok(Publicada::Repetida(id));
        }
        let abiertas: i64 =
            t.query_row(&format!("SELECT COUNT(*) FROM ventas WHERE cuenta=?1 AND estado IN ({})", lista(&Estado::ABIERTAS)), [&cuenta], |r| r.get(0))?;
        if abiertas >= p.tope as i64 {
            return Ok(Publicada::Muchas);
        }
        let Some(pago) = saldo(&t, &cuenta)?.repartir(p.comision) else { return Ok(Publicada::SinSaldo) };
        t.execute(
            "INSERT INTO ventas(creada,cuenta,personaje,objeto,cantidad,nombre,precio,alias,titular,comprados,regalo,pedido,estado,cambio) \
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?1)",
            params![
                ahora,
                cuenta,
                p.personaje,
                p.objeto,
                p.cantidad,
                p.nombre,
                p.precio,
                p.alias,
                p.titular,
                pago.comprados,
                pago.regalo,
                p.pedido,
                Publicando.texto()
            ],
        )?;
        let id = t.last_insert_rowid();
        if p.comision > 0 {
            anotar(
                &t,
                ahora,
                &Renglon {
                    cuenta: &cuenta,
                    monto: Saldo { comprados: -pago.comprados, regalo: -pago.regalo },
                    tipo: "mercado",
                    detalle: &format!("Mercado: {}", p.nombre),
                    quien: p.personaje,
                    referencia: Some(&format!("venta-{id}")),
                },
            )?;
        }
        anotar_paso(&t, id, ahora, &cuenta, &format!("la publica a ${}", p.precio))?;
        t.commit()?;
        Ok(Publicada::Hecha(id))
    }

    /// Un cambio que no necesita nada más.
    fn venta_pasar(&mut self, c: &Cambio<'_>) -> Res<bool> {
        let t = self.transaccion()?;
        let ok = cambiar(&t, c)?;
        t.commit()?;
        Ok(ok)
    }

    /// Termina una venta sin vender: vuelve la comisión, a los mismos bolsillos.
    fn venta_sin_vender(&mut self, id: i64, de: Estado, a: Estado, que: &str, ahora: i64) -> Res<bool> {
        let t = self.transaccion()?;
        let Some(v) = buscar(&t, id)? else { return Ok(false) };
        if !cambiar(&t, &Cambio { id, de: &[de], a, vence: 0, mas: "", con: &[], quien: "servidor", que, ahora })? {
            return Ok(false);
        }
        if v.comision.total() != 0 {
            let r = Renglon {
                cuenta: &v.cuenta,
                monto: v.comision,
                tipo: "mercado",
                detalle: &format!("Vuelve: {}", v.nombre),
                quien: "servidor",
                referencia: Some(&format!("venta-{id}-vuelve")),
            };
            anotar(&t, ahora, &r)?;
        }
        t.commit()?;
        Ok(true)
    }

    fn de_personaje(&self, id: i64) -> Res<bool> {
        Ok(self.venta(id)?.is_some_and(|v| v.es_personaje()))
    }

    /// Lo que se vende ya está guardado: aparece en el mercado hasta `vence`.
    pub fn venta_lista(&mut self, id: i64, vence: i64, ahora: i64) -> Res<bool> {
        let que = if self.de_personaje(id)? { "el personaje quedó congelado" } else { "el objeto quedó guardado" };
        self.venta_pasar(&Cambio { id, de: &[Publicando], a: Venta, vence, mas: "", con: &[], quien: "servidor", que, ahora })
    }

    /// El objeto no salió de la bóveda.
    pub fn venta_anular(&mut self, id: i64, ahora: i64) -> Res<bool> {
        self.venta_sin_vender(id, Publicando, Anulada, "no se llegó a publicar", ahora)
    }

    pub fn venta_reservar(&mut self, id: i64, comprador: &str, recibe: &str, vence: i64, ahora: i64) -> Res<bool> {
        let comprador = mayus(comprador);
        let t = self.transaccion()?;
        if !buscar(&t, id)?.is_some_and(|v| v.cuenta != comprador) {
            return Ok(false);
        }
        let c = Cambio { id, de: &[Venta], a: Reservada, vence, mas: "comprador=?1, recibe=?2", con: &[&comprador, &recibe], quien: &comprador, que: "la reserva", ahora };
        let ok = cambiar(&t, &c)?;
        t.commit()?;
        Ok(ok)
    }

    /// Una reserva sin pagar vuelve a la venta y queda anotada como falta.
    pub fn venta_soltar(&mut self, id: i64, quien: &str, que: &str, vence: i64, ahora: i64) -> Res<bool> {
        self.venta_vuelve(id, &[Reservada], quien, que, vence, Some(Falta::SinPagar), ahora)
    }

    /// El staff no la aprobó: vuelve a la venta. `falta`: el comprador perdió el reclamo.
    pub fn venta_rechazar(&mut self, id: i64, quien: &str, que: &str, vence: i64, falta: bool, ahora: i64) -> Res<bool> {
        self.venta_vuelve(id, &[Pagada, Confirmada, Reclamo], quien, que, vence, falta.then_some(Falta::Reclamo), ahora)
    }

    #[allow(clippy::too_many_arguments)] // Son los datos del cambio.
    fn venta_vuelve(&mut self, id: i64, de: &[Estado], quien: &str, que: &str, vence: i64, falta: Option<Falta>, ahora: i64) -> Res<bool> {
        let t = self.transaccion()?;
        let Some(v) = buscar(&t, id)? else { return Ok(false) };
        if !cambiar(&t, &Cambio { id, de, a: Venta, vence, mas: SIN_COMPRADOR, con: &[], quien, que, ahora })? {
            return Ok(false);
        }
        if let Some(f) = falta {
            anotar_falta(&t, &v.comprador, id, f, ahora)?;
        }
        t.commit()?;
        Ok(true)
    }

    /// El comprador subió un comprobante. Después del primero, uno nuevo reemplaza al anterior sin cambiar en
    /// qué anda la venta.
    pub fn venta_pagar(&mut self, id: i64, pagador: &str, operacion: &str, vence: i64, ahora: i64) -> Res<Pagado> {
        let t = self.transaccion()?;
        let Some(v) = buscar(&t, id)?.filter(|v| matches!(v.estado, Reservada | Pagada | Confirmada | Reclamo)) else {
            return Ok(Pagado::NoSePuede);
        };
        let de_otra: Option<i64> = t.query_row("SELECT venta FROM operaciones WHERE numero=?1", [operacion], |r| r.get(0)).optional()?;
        if de_otra.is_some_and(|x| x != id) {
            return Ok(Pagado::OperacionUsada);
        }
        t.execute("INSERT OR IGNORE INTO operaciones(numero,venta) VALUES(?1,?2)", params![operacion, id])?;
        let (a, vence) = if v.estado == Reservada { (Pagada, vence) } else { (v.estado, v.vence) };
        let c = Cambio {
            id,
            de: &[v.estado],
            a,
            vence,
            mas: "pagador=?1, operacion=?2, comprobantes=comprobantes+1, nota=''",
            con: &[&pagador, &operacion],
            quien: &v.comprador,
            que: &format!("sube el comprobante de la operación {operacion}"),
            ahora,
        };
        cambiar(&t, &c)?;
        t.commit()?;
        Ok(Pagado::Hecho(v.comprobantes + 1))
    }

    pub fn venta_confirmar(&mut self, id: i64, quien: &str, ahora: i64) -> Res<bool> {
        self.venta_pasar(&Cambio { id, de: &[Pagada, Reclamo], a: Confirmada, vence: 0, mas: "", con: &[], quien, que: "dice que recibió la plata", ahora })
    }

    pub fn venta_reclamo(&mut self, id: i64, quien: &str, que: &str, ahora: i64) -> Res<bool> {
        self.venta_pasar(&Cambio { id, de: &[Pagada], a: Reclamo, vence: 0, mas: "", con: &[], quien, que, ahora })
    }

    /// Lo que el staff les pide a los dos.
    pub fn venta_nota(&mut self, id: i64, quien: &str, nota: &str, ahora: i64) -> Res<bool> {
        let t = self.transaccion()?;
        let estados = lista(&[Pagada, Confirmada, Reclamo]);
        let ok = t.execute(&format!("UPDATE ventas SET nota=?1 WHERE id=?2 AND estado IN ({estados})"), params![nota, id])? > 0;
        if ok {
            anotar_paso(&t, id, ahora, quien, &format!("pide: {nota}"))?;
        }
        t.commit()?;
        Ok(ok)
    }

    /// Uno de los dos escribe algo para el staff. `false`: ya no corresponde, o ya escribió `tope` veces.
    pub fn venta_decir(&mut self, id: i64, quien: &str, texto: &str, tope: i64, ahora: i64) -> Res<bool> {
        let t = self.transaccion()?;
        let dichos: i64 = t.query_row("SELECT COUNT(*) FROM venta_pasos WHERE venta=?1 AND quien=?2 AND que LIKE 'dice: %'", params![id, quien], |r| r.get(0))?;
        let abierta = buscar(&t, id)?.is_some_and(|v| matches!(v.estado, Pagada | Confirmada | Reclamo));
        if !abierta || dichos >= tope {
            return Ok(false);
        }
        anotar_paso(&t, id, ahora, quien, &format!("dice: {texto}"))?;
        t.commit()?;
        Ok(true)
    }

    /// Uno de los dos le manda una captura al staff. Devuelve su número en la venta, desde 1; `None`: ya no
    /// corresponde, o ya mandó `tope`.
    pub fn venta_captura(&mut self, id: i64, quien: &str, tope: i64, ahora: i64) -> Res<Option<i64>> {
        let t = self.transaccion()?;
        let abierta = buscar(&t, id)?.is_some_and(|v| matches!(v.estado, Pagada | Confirmada | Reclamo));
        let (todas, suyas): (i64, i64) =
            t.query_row("SELECT COUNT(*), COALESCE(SUM(quien=?2),0) FROM venta_pasos WHERE venta=?1 AND que LIKE 'manda la captura %'", params![id, quien], |r| Ok((r.get(0)?, r.get(1)?)))?;
        if !abierta || suyas >= tope {
            return Ok(None);
        }
        anotar_paso(&t, id, ahora, quien, &format!("{CAPTURA}{}", todas + 1))?;
        t.commit()?;
        Ok(Some(todas + 1))
    }

    /// El staff la aprobó. `falta`: el vendedor había dicho que no le llegó y no era cierto.
    pub fn venta_aprobar(&mut self, id: i64, quien: &str, falta: bool, ahora: i64) -> Res<bool> {
        let t = self.transaccion()?;
        let Some(v) = buscar(&t, id)? else { return Ok(false) };
        let c = Cambio { id, de: &[Confirmada, Reclamo], a: Aprobada, vence: 0, mas: "nota=''", con: &[], quien, que: "la aprueba", ahora };
        if !cambiar(&t, &c)? {
            return Ok(false);
        }
        if falta {
            anotar_falta(&t, &v.cuenta, id, Falta::Reclamo, ahora)?;
        }
        t.commit()?;
        Ok(true)
    }

    /// Vuelve al vendedor. Falta que llegue a su bóveda.
    pub fn venta_devolver(&mut self, id: i64, quien: &str, que: &str, ahora: i64) -> Res<bool> {
        let t = self.transaccion()?;
        let ok = cambiar(&t, &Cambio { id, de: &[Venta], a: Devolviendo, vence: 0, mas: "recibe=personaje", con: &[], quien, que, ahora })?;
        t.commit()?;
        Ok(ok)
    }

    /// Otro personaje de la misma cuenta lo recibe.
    pub fn venta_recibe(&mut self, id: i64, personaje: &str) -> Res<bool> {
        let sql = format!("UPDATE ventas SET recibe=?1 WHERE id=?2 AND estado IN ({})", lista(&[Aprobada, Devolviendo]));
        Ok(self.db.execute(&sql, params![personaje, id])? > 0)
    }

    /// Llegó a la bóveda, o a la cuenta si es un personaje.
    pub fn venta_entregada(&mut self, id: i64, ahora: i64) -> Res<bool> {
        if let Some(v) = self.venta(id)?.filter(|v| v.estado == Devolviendo) {
            let que = if v.es_personaje() { "ya se puede jugar con él de nuevo" } else { "volvió a la bóveda" };
            return self.venta_sin_vender(id, Devolviendo, Retirada, que, ahora);
        }
        if self.venta(id)?.is_some_and(|v| v.estado == Deshaciendo) {
            return self.venta_sin_vender(id, Deshaciendo, Deshecha, "el personaje volvió a quien lo vendía", ahora);
        }
        self.venta_pasar(&Cambio { id, de: &[Aprobada], a: Vendida, vence: 0, mas: "", con: &[], quien: "servidor", que: "entregada", ahora })
    }

    // ------------------------------------------------------------------ mirar

    pub fn venta(&self, id: i64) -> Res<Option<Venta>> {
        buscar(&self.db, id)
    }

    /// Las que están en alguno de esos estados, de la más nueva a la más vieja.
    pub fn ventas_en(&self, e: &[Estado], tope: usize) -> Res<Vec<Venta>> {
        self.db
            .prepare_cached(&format!("SELECT {COLUMNAS} FROM ventas WHERE estado IN ({}) ORDER BY id DESC LIMIT ?1", lista(e)))?
            .query_map([tope as i64], venta_de)?
            .collect()
    }

    /// Las de una cuenta, como vendedor o comprador: primero las abiertas y después las últimas.
    pub fn ventas_de(&self, cuenta: &str, tope: usize) -> Res<Vec<Venta>> {
        let abiertas = lista(&Estado::ABIERTAS);
        self.db
            .prepare_cached(&format!(
                "SELECT {COLUMNAS} FROM ventas WHERE (cuenta=?1 OR comprador=?1) AND estado<>'anulada' ORDER BY estado IN ({abiertas}) DESC, id DESC LIMIT ?2"
            ))?
            .query_map(params![mayus(cuenta), tope as i64], venta_de)?
            .collect()
    }

    /// Compras de la cuenta sin terminar.
    pub fn reservas_de(&self, cuenta: &str) -> Res<i64> {
        let sql = format!("SELECT COUNT(*) FROM ventas WHERE comprador=?1 AND estado IN ({})", lista(&[Reservada, Pagada, Confirmada, Reclamo]));
        self.db.query_row(&sql, [mayus(cuenta)], |r| r.get(0))
    }

    /// Personajes que la cuenta está comprando y todavía no le llegaron.
    pub fn personajes_por_llegar(&self, cuenta: &str) -> Res<i64> {
        let sql = format!(
            "SELECT COUNT(*) FROM ventas WHERE comprador=?1 AND objeto={PERSONAJE} AND estado IN ({})",
            lista(&[Reservada, Pagada, Confirmada, Reclamo, Aprobada])
        );
        self.db.query_row(&sql, [mayus(cuenta)], |r| r.get(0))
    }

    /// Cuándo cambió de dueño por última vez.
    pub fn personaje_vendido(&self, personaje: &str) -> Res<Option<i64>> {
        let sql = format!("SELECT MAX(cambio) FROM ventas WHERE objeto={PERSONAJE} AND estado='vendida' AND personaje=?1 COLLATE NOCASE");
        self.db.query_row(&sql, [personaje], |r| r.get(0))
    }

    /// La venta que se hizo con ese número de pedido.
    pub fn venta_del_pedido(&self, cuenta: &str, pedido: &str) -> Res<Option<i64>> {
        self.db.query_row("SELECT id FROM ventas WHERE cuenta=?1 AND pedido=?2", [&mayus(cuenta), pedido], |r| r.get(0)).optional()
    }

    /// Las que se pasaron de su plazo.
    pub fn ventas_vencidas(&self, ahora: i64) -> Res<Vec<Venta>> {
        self.db
            .prepare_cached(&format!("SELECT {COLUMNAS} FROM ventas WHERE vence>0 AND vence<=?1 AND estado IN ({}) ORDER BY id", lista(&Estado::ABIERTAS)))?
            .query_map([ahora], venta_de)?
            .collect()
    }

    /// Si un personaje de esa cuenta tiene una venta sin terminar, como vendedor o para recibir. Las que dejó otro dueño (D-646) no lo traban.
    pub fn venta_abierta_con(&self, cuenta: &str, personaje: &str) -> Res<bool> {
        let sql = format!(
            "SELECT 1 FROM ventas WHERE estado IN ({}) AND ((personaje=?1 COLLATE NOCASE AND (cuenta=?2 OR objeto={PERSONAJE})) \
             OR (recibe=?1 COLLATE NOCASE AND CASE estado WHEN 'devolviendo' THEN cuenta ELSE comprador END=?2)) LIMIT 1",
            lista(&Estado::ABIERTAS)
        );
        Ok(self.db.query_row(&sql, params![personaje, mayus(cuenta)], |_| Ok(())).optional()?.is_some())
    }

    pub fn venta_pasos(&self, id: i64) -> Res<Vec<Paso>> {
        self.db
            .prepare_cached("SELECT cuando,quien,que FROM venta_pasos WHERE venta=?1 ORDER BY id")?
            .query_map([id], |r| Ok(Paso { cuando: r.get(0)?, quien: r.get(1)?, que: r.get(2)? }))?
            .collect()
    }

    /// Lo que hizo la cuenta; las faltas, desde `desde`.
    pub fn historial_mercado(&self, cuenta: &str, desde_sin_pagar: i64, desde_reclamos: i64) -> Res<Historial> {
        let c = mayus(cuenta);
        let uno = |sql: &str, p: &[&dyn rusqlite::ToSql]| self.db.query_row(sql, p, |r| r.get(0));
        let faltas = "SELECT COUNT(*) FROM faltas WHERE cuenta=?1 AND tipo=?2 AND cuando>=?3 AND id NOT IN (SELECT falta FROM faltas_quitadas)";
        Ok(Historial {
            vendio: uno("SELECT COUNT(*) FROM ventas WHERE cuenta=?1 AND estado='vendida'", &[&c])?,
            compro: uno("SELECT COUNT(*) FROM ventas WHERE comprador=?1 AND estado='vendida'", &[&c])?,
            sin_pagar: uno(faltas, &[&c, &Falta::SinPagar.texto(), &desde_sin_pagar])?,
            reclamos: uno(faltas, &[&c, &Falta::Reclamo.texto(), &desde_reclamos])?,
        })
    }

    /// Un personaje cambió de nombre.
    pub fn ventas_renombrar(&mut self, viejo: &str, nuevo: &str) -> Res<()> {
        let t = self.transaccion()?;
        t.execute("UPDATE ventas SET personaje=?1 WHERE personaje=?2 COLLATE NOCASE", [nuevo, viejo])?;
        t.execute("UPDATE ventas SET recibe=?1 WHERE recibe=?2 COLLATE NOCASE", [nuevo, viejo])?;
        t.commit()
    }

    /// Borra el alias y los nombres de las ventas terminadas antes de `antes`. Devuelve cuáles, para borrar
    /// también sus comprobantes.
    pub fn ventas_olvidar(&mut self, antes: i64) -> Res<Vec<i64>> {
        // Con un reclamo sin resolver todavía hacen falta.
        let donde = "estado IN ('vendida','retirada','anulada','deshecha') AND cambio<?1 AND alias<>'' \
                     AND id NOT IN (SELECT venta FROM reclamos WHERE cerrado=0)";
        let t = self.transaccion()?;
        let ids: Vec<i64> = t.prepare(&format!("SELECT id FROM ventas WHERE {donde}"))?.query_map([antes], |r| r.get(0))?.collect::<Res<_>>()?;
        t.execute(&format!("UPDATE ventas SET alias='', titular='', pagador='', nota='' WHERE {donde}"), [antes])?;
        t.commit()?;
        Ok(ids)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Bolsillo;

    fn con(regalo: i64, comprados: i64) -> Libro {
        let mut l = Libro::en_memoria().unwrap();
        l.acreditar("ana", Bolsillo::Regalo, regalo, "staff", "", "", None, 1).unwrap();
        l.acreditar("ana", Bolsillo::Comprados, comprados, "pago", "", "", None, 1).unwrap();
        l
    }

    fn espada(pedido: &str) -> Publicar<'_> {
        Publicar {
            cuenta: "Ana",
            personaje: "Anita",
            objeto: 7,
            cantidad: 1,
            nombre: "Espada",
            precio: 5000,
            alias: "ana.mp",
            titular: "Ana Paz",
            comision: 30,
            pedido,
            tope: 2,
        }
    }

    fn publicada(l: &mut Libro, pedido: &str) -> i64 {
        let Publicada::Hecha(id) = l.venta_crear(&espada(pedido), 10).unwrap() else { panic!() };
        assert!(l.venta_lista(id, 1000, 11).unwrap());
        id
    }

    fn estado(l: &Libro, id: i64) -> Estado {
        l.venta(id).unwrap().unwrap().estado
    }

    /// D-566: un personaje pasa por los mismos estados que un objeto.
    #[test]
    fn un_personaje() {
        let mut l = con(0, 300);
        let p = Publicar { objeto: PERSONAJE, nombre: "Anita (Mago, nivel 40)", comision: 150, ..espada("p") };
        let Publicada::Hecha(id) = l.venta_crear(&p, 10).unwrap() else { panic!() };
        let objeto = publicada(&mut l, "o");
        assert_eq!([id, objeto].map(|v| l.venta(v).unwrap().unwrap().es_personaje()), [true, false]);
        assert_eq!((l.venta_del_pedido("ANA", "p").unwrap(), l.venta_del_pedido("beto", "p").unwrap()), (Some(id), None));
        assert!(l.venta_lista(id, 1000, 11).unwrap());
        assert_eq!(l.saldo("ana").unwrap().total(), 120);
        // Cuenta para el lugar de quien compra desde que lo reserva hasta que le llega.
        let por_llegar = |l: &Libro| l.personajes_por_llegar("beto").unwrap();
        assert_eq!(por_llegar(&l), 0);
        assert!(l.venta_reservar(id, "beto", "", 50, 13).unwrap());
        assert_eq!(por_llegar(&l), 1);
        assert_eq!(l.venta_pagar(id, "Beto Paz", "123", 99, 15).unwrap(), Pagado::Hecho(1));
        assert!(l.venta_confirmar(id, "ANA", 16).unwrap() && l.venta_aprobar(id, "DIOS", false, 17).unwrap());
        assert_eq!((por_llegar(&l), l.personaje_vendido("ANITA").unwrap()), (1, None));
        assert!(l.venta_entregada(id, 18).unwrap());
        // Desde cuándo no se puede revender. Haber vendido un objeto con él no cuenta.
        assert_eq!((por_llegar(&l), l.personaje_vendido("anita").unwrap(), l.personaje_vendido("Otra").unwrap()), (0, Some(18), None));
        let pasos: Vec<String> = l.venta_pasos(id).unwrap().into_iter().map(|p| p.que).collect();
        assert!(pasos[1].contains("congelado") && !pasos.iter().any(|q| q.contains("objeto")), "{pasos:?}");
    }

    #[test]
    fn de_punta_a_punta() {
        let mut l = con(20, 100);
        let id = publicada(&mut l, "a");
        // La comisión sale primero de los de regalo.
        assert_eq!(l.saldo("ana").unwrap(), Saldo { comprados: 90, regalo: 0 });
        assert_eq!(l.venta_crear(&espada("a"), 12).unwrap(), Publicada::Repetida(id));
        // Uno no se compra a sí mismo, y dos no reservan lo mismo.
        assert!(!l.venta_reservar(id, "ANA", "Otra", 50, 13).unwrap());
        assert!(l.venta_reservar(id, "beto", "Betito", 50, 13).unwrap());
        assert!(!l.venta_reservar(id, "caro", "Carito", 50, 13).unwrap());
        // Nada se saltea.
        assert!(!l.venta_confirmar(id, "ANA", 14).unwrap());
        assert!(!l.venta_aprobar(id, "DIOS", false, 14).unwrap());
        assert!(!l.venta_entregada(id, 14).unwrap());
        assert!(!l.venta_devolver(id, "ANA", "la retira", 14).unwrap());
        assert_eq!(l.venta_pagar(id, "Beto Paz", "123", 99, 15).unwrap(), Pagado::Hecho(1));
        assert_eq!((estado(&l, id), l.venta(id).unwrap().unwrap().vence), (Pagada, 99));
        assert!(!l.venta_aprobar(id, "DIOS", false, 16).unwrap());
        assert!(l.venta_confirmar(id, "ANA", 16).unwrap());
        assert!(!l.venta_soltar(id, "BETO", "", 0, 16).unwrap());
        assert!(l.venta_aprobar(id, "DIOS", false, 17).unwrap());
        assert!(!l.venta_rechazar(id, "DIOS", "", 0, true, 17).unwrap());
        assert!(l.venta_entregada(id, 18).unwrap());
        assert!(!l.venta_entregada(id, 19).unwrap());
        let v = l.venta(id).unwrap().unwrap();
        assert_eq!((v.estado, v.comprador.as_str(), v.recibe.as_str(), v.operacion.as_str()), (Vendida, "BETO", "Betito", "123"));
        // Vendida, la comisión no vuelve.
        assert_eq!(l.saldo("ana").unwrap().total(), 90);
        let h = |l: &Libro, c| l.historial_mercado(c, 0, 0).unwrap();
        assert_eq!((h(&l, "ana").vendio, h(&l, "beto").compro, h(&l, "beto").sin_pagar), (1, 1, 0));
        let pasos: Vec<_> = l.venta_pasos(id).unwrap().into_iter().map(|p| (p.cuando, p.quien)).collect();
        assert_eq!(pasos.len(), 7);
        assert_eq!(pasos[5], (17, "DIOS".to_string()));
        for sql in ["UPDATE venta_pasos SET que='x'", "DELETE FROM venta_pasos", "DELETE FROM ventas", "UPDATE ventas SET precio=1"] {
            assert!(l.db.execute(sql, []).is_err(), "{sql}");
        }
        // A los 90 días se olvida de quién era la plata, no de la venta.
        assert!(l.ventas_olvidar(18).unwrap().is_empty());
        assert_eq!(l.ventas_olvidar(19).unwrap(), [id]);
        let v = l.venta(id).unwrap().unwrap();
        assert_eq!((v.alias.as_str(), v.titular.as_str(), v.pagador.as_str(), v.operacion.as_str()), ("", "", "", "123"));
        assert!(l.ventas_olvidar(19).unwrap().is_empty());
    }

    #[test]
    fn la_comision_vuelve_si_no_se_vende() {
        let mut l = con(20, 100);
        let Publicada::Hecha(a) = l.venta_crear(&espada("a"), 10).unwrap() else { panic!() };
        assert!(l.venta_anular(a, 11).unwrap());
        assert!(!l.venta_anular(a, 11).unwrap() && !l.venta_lista(a, 0, 11).unwrap());
        assert_eq!(l.saldo("ana").unwrap(), Saldo { comprados: 100, regalo: 20 });
        let b = publicada(&mut l, "b");
        assert!(l.venta_devolver(b, "ANA", "la retira", 12).unwrap());
        // Hasta que no llega a la bóveda, no.
        assert_eq!(l.saldo("ana").unwrap().total(), 90);
        assert_eq!(l.venta(b).unwrap().unwrap().recibe, "Anita");
        assert!(l.venta_entregada(b, 13).unwrap());
        assert_eq!((estado(&l, b), l.saldo("ana").unwrap()), (Retirada, Saldo { comprados: 100, regalo: 20 }));
        assert!(!l.venta_entregada(b, 13).unwrap());
    }

    #[test]
    fn topes() {
        let mut l = con(70, 0);
        let a = publicada(&mut l, "a");
        publicada(&mut l, "b");
        assert_eq!(l.venta_crear(&espada("c"), 12).unwrap(), Publicada::Muchas);
        l.venta_devolver(a, "ANA", "", 12).unwrap();
        l.venta_entregada(a, 12).unwrap();
        publicada(&mut l, "c");
        assert_eq!(l.venta_crear(&Publicar { tope: 9, ..espada("d") }, 12).unwrap(), Publicada::SinSaldo);
        assert_eq!(l.ventas_de("ana", 9).unwrap().iter().map(|v| v.estado).collect::<Vec<_>>(), [Venta, Venta, Retirada]);
        assert_eq!(l.ventas_en(&[Venta], 1).unwrap().len(), 1);
    }

    #[test]
    fn una_operacion_sirve_una_vez() {
        let mut l = con(100, 0);
        let (a, b) = (publicada(&mut l, "a"), publicada(&mut l, "b"));
        for v in [a, b] {
            l.venta_reservar(v, "beto", "Betito", 50, 13).unwrap();
        }
        assert_eq!(l.reservas_de("beto").unwrap(), 2);
        assert_eq!(l.venta_pagar(a, "Beto", "123", 99, 15).unwrap(), Pagado::Hecho(1));
        assert_eq!(l.venta_pagar(b, "Beto", "123", 99, 15).unwrap(), Pagado::OperacionUsada);
        assert_eq!(estado(&l, b), Reservada);
        // El staff pide otra foto: la misma operación vale para la misma venta.
        assert!(l.venta_nota(a, "DIOS", "No se lee la fecha", 16).unwrap());
        assert_eq!(l.venta(a).unwrap().unwrap().nota, "No se lee la fecha");
        assert!(l.venta_decir(a, "BETO", "Ya la mando", 1, 16).unwrap());
        assert!(!l.venta_decir(a, "BETO", "Y otra", 1, 16).unwrap() && !l.venta_decir(b, "BETO", "Hola", 1, 16).unwrap());
        assert_eq!(l.venta_pagar(a, "Beto", "123", 500, 17).unwrap(), Pagado::Hecho(2));
        let v = l.venta(a).unwrap().unwrap();
        assert_eq!((v.estado, v.vence, v.nota.as_str()), (Pagada, 99, ""));
        // Aunque se rechace, ese número ya se usó.
        assert!(l.venta_rechazar(a, "DIOS", "no llegó", 900, true, 18).unwrap());
        assert_eq!(l.venta_pagar(b, "Beto", "123", 99, 19).unwrap(), Pagado::OperacionUsada);
        let v = l.venta(a).unwrap().unwrap();
        assert_eq!((v.estado, v.comprador.as_str(), v.operacion.as_str(), v.comprobantes, v.vence), (Venta, "", "", 2, 900));
        assert_eq!(l.historial_mercado("beto", 0, 0).unwrap().reclamos, 1);
    }

    #[test]
    fn vencen_y_quedan_anotadas() {
        let mut l = con(100, 0);
        let a = publicada(&mut l, "a");
        l.venta_reservar(a, "beto", "Betito", 50, 13).unwrap();
        assert!(l.ventas_vencidas(49).unwrap().is_empty());
        assert_eq!(l.ventas_vencidas(50).unwrap()[0].id, a);
        assert!(l.venta_soltar(a, "servidor", "venció", 1000, 50).unwrap());
        assert!(l.ventas_vencidas(51).unwrap().is_empty());
        let h = |l: &Libro, desde| l.historial_mercado("beto", desde, 0).unwrap().sin_pagar;
        assert_eq!((h(&l, 0), h(&l, 51)), (1, 0));
        // El vendedor cobró y dijo que no: la falta es suya.
        l.venta_reservar(a, "beto", "Betito", 90, 60).unwrap();
        l.venta_pagar(a, "Beto", "9", 99, 61).unwrap();
        assert!(l.venta_reclamo(a, "ANA", "dice que no le llegó", 62).unwrap());
        assert!(l.venta_aprobar(a, "DIOS", true, 63).unwrap());
        assert_eq!(l.historial_mercado("ana", 0, 0).unwrap().reclamos, 1);
        assert!(l.venta_abierta_con("beto", "BETITO").unwrap() && l.venta_abierta_con("ana", "anita").unwrap() && !l.venta_abierta_con("beto", "Otro").unwrap());
        l.ventas_renombrar("betito", "Beto Nuevo").unwrap();
        assert_eq!(l.venta(a).unwrap().unwrap().recibe, "Beto Nuevo");
        assert!(l.venta_recibe(a, "Otro").unwrap());
        l.venta_entregada(a, 64).unwrap();
        assert!(!l.venta_abierta_con("beto", "Otro").unwrap() && !l.venta_recibe(a, "X").unwrap());
    }
}

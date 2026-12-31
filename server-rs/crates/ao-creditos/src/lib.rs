//! Libro de créditos de la tienda (D-550, `docs-migracion/PLAN-PREMIUM.md` §7).
//!
//! Un archivo SQLite en `save_dir/creditos.db`:
//!
//! - **`movimientos`**: un renglón por cada cambio de saldo. No se editan ni se borran (la base lo
//!   impide): el saldo es la suma, así que cualquier diferencia se puede explicar.
//! - **`compras`**: qué se compró, con lo que salió de cada bolsillo. Lo que tiene una cuenta son sus
//!   compras sin devolver.
//!   De una skin, `datos` dice con qué colores: ninguno (como se dibujó), el número de uno o [`TODOS`]. Los que se compran
//!   después van en renglones de tipo [`COLOR`] (D-639).
//! - **`nombres`**: los cambios de nombre, para el historial y para reservar el nombre viejo.
//! - Las ventas entre jugadores están en [`mercado`], y el cofre con premios al azar en [`cofres`].
//!
//! Cada operación es una transacción: se cobra y se entrega, o no pasa nada. `pedido` y `referencia`
//! son números únicos del que pide: repetir un pedido no cobra ni acredita dos veces.
//!
//! Las cuentas van en mayúsculas, como en `Cuentas/`. Los tiempos son segundos desde 1970.

pub mod cofres;
pub mod mercado;
pub mod reclamos;

use rusqlite::{params, Connection, OptionalExtension, Transaction, TransactionBehavior};
use std::path::Path;

/// Tipo de la compra de un color, o de los que faltaban, para una skin que ya se tiene (`producto`).
pub const COLOR: &str = "Color";
/// `datos` de la compra de una skin, o de un [`COLOR`], con todos los colores.
pub const TODOS: &str = "TODOS";

pub type Error = rusqlite::Error;
pub type Res<T> = Result<T, Error>;

/// Lo que se puede gastar. `comprados` puede quedar negativo si se devuelve un pago ya gastado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Saldo {
    pub comprados: i64,
    pub regalo: i64,
}

impl Saldo {
    pub fn total(&self) -> i64 {
        self.comprados + self.regalo
    }

    /// De qué bolsillos sale `precio`: primero los de regalo. `None` si no alcanza.
    pub fn repartir(&self, precio: i64) -> Option<Saldo> {
        if precio < 0 || self.total() < precio {
            return None;
        }
        let regalo = self.regalo.clamp(0, precio);
        let comprados = precio - regalo;
        (comprados <= self.comprados.max(0)).then_some(Saldo { comprados, regalo })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bolsillo {
    Comprados,
    Regalo,
}

/// Un pedido de compra.
#[derive(Debug, Clone, Default)]
pub struct Pedido<'a> {
    pub cuenta: &'a str,
    pub personaje: &'a str,
    /// Número del producto en `Tienda.dat`.
    pub producto: i64,
    /// Nombre y tipo de ese momento, para que el historial no cambie si se edita el catálogo.
    pub nombre: &'a str,
    pub tipo: &'a str,
    pub precio: i64,
    /// Número único del pedido.
    pub pedido: &'a str,
    /// Detalle del producto (nombre nuevo, cabeza elegida…).
    pub datos: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Compra {
    pub id: i64,
    pub cuando: i64,
    pub cuenta: String,
    pub personaje: String,
    pub producto: i64,
    pub nombre: String,
    pub tipo: String,
    pub precio: i64,
    pub pagado: Saldo,
    pub datos: String,
    pub usada: bool,
    pub devuelta: bool,
    /// Le salió en un cofre: no la pagó.
    pub premio: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Comprado {
    Hecha(i64),
    /// Ese pedido ya se había cobrado: no se cobró otra vez.
    Repetida(i64),
    SinSaldo,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Movimiento {
    pub cuando: i64,
    pub monto: Saldo,
    pub tipo: String,
    pub detalle: String,
    pub quien: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CambioNombre {
    pub cuando: i64,
    pub cuenta: String,
    pub viejo: String,
    pub nuevo: String,
}

const ESQUEMA: &str = "
CREATE TABLE IF NOT EXISTS movimientos(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  cuando INTEGER NOT NULL,
  cuenta TEXT NOT NULL,
  comprados INTEGER NOT NULL,
  regalo INTEGER NOT NULL,
  tipo TEXT NOT NULL,
  detalle TEXT NOT NULL,
  quien TEXT NOT NULL,
  referencia TEXT UNIQUE);
CREATE INDEX IF NOT EXISTS mov_cuenta ON movimientos(cuenta);
CREATE TRIGGER IF NOT EXISTS mov_fijo BEFORE UPDATE ON movimientos
  BEGIN SELECT RAISE(ABORT, 'los movimientos no se editan'); END;
CREATE TRIGGER IF NOT EXISTS mov_queda BEFORE DELETE ON movimientos
  BEGIN SELECT RAISE(ABORT, 'los movimientos no se borran'); END;
CREATE TABLE IF NOT EXISTS compras(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  cuando INTEGER NOT NULL,
  cuenta TEXT NOT NULL,
  personaje TEXT NOT NULL,
  producto INTEGER NOT NULL,
  nombre TEXT NOT NULL,
  tipo TEXT NOT NULL,
  precio INTEGER NOT NULL,
  comprados INTEGER NOT NULL,
  regalo INTEGER NOT NULL,
  pedido TEXT NOT NULL,
  datos TEXT NOT NULL,
  usada INTEGER NOT NULL DEFAULT 0,
  devuelta INTEGER NOT NULL DEFAULT 0,
  UNIQUE(cuenta, pedido));
CREATE INDEX IF NOT EXISTS com_cuenta ON compras(cuenta);
CREATE TRIGGER IF NOT EXISTS com_fijo
  BEFORE UPDATE OF id, cuando, cuenta, producto, nombre, tipo, precio, comprados, regalo, pedido ON compras
  BEGIN SELECT RAISE(ABORT, 'las compras no se editan'); END;
CREATE TRIGGER IF NOT EXISTS com_queda BEFORE DELETE ON compras
  BEGIN SELECT RAISE(ABORT, 'las compras no se borran'); END;
CREATE TABLE IF NOT EXISTS nombres(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  cuando INTEGER NOT NULL,
  cuenta TEXT NOT NULL,
  viejo TEXT NOT NULL COLLATE NOCASE,
  nuevo TEXT NOT NULL COLLATE NOCASE);
CREATE TABLE IF NOT EXISTS arreglos(nombre TEXT PRIMARY KEY);
PRAGMA user_version = 1;
";

pub struct Libro {
    db: Connection,
}

/// La cuenta como la nombra el juego (`normalize_name`, el `UCase$` y el `Trim$` del VB6): sólo saca espacios comunes y cambia letra
/// por letra. Con `trim` y `to_uppercase` dos cuentas distintas eran la misma acá: `ANA` y `ANA` con un espacio duro, `ß` y `SS`.
fn mayus(cuenta: &str) -> String {
    let letra = |c: char| {
        let mut m = c.to_uppercase();
        match (m.next(), m.next()) {
            (Some(x), None) => x,
            _ => c,
        }
    };
    cuenta.trim_matches(' ').chars().map(letra).collect()
}

fn saldo(db: &Connection, cuenta: &str) -> Res<Saldo> {
    db.query_row(
        "SELECT COALESCE(SUM(comprados),0), COALESCE(SUM(regalo),0) FROM movimientos WHERE cuenta=?1",
        [cuenta],
        |r| Ok(Saldo { comprados: r.get(0)?, regalo: r.get(1)? }),
    )
}

struct Renglon<'a> {
    cuenta: &'a str,
    monto: Saldo,
    tipo: &'a str,
    detalle: &'a str,
    quien: &'a str,
    referencia: Option<&'a str>,
}

fn anotar(t: &Transaction<'_>, ahora: i64, m: &Renglon<'_>) -> Res<()> {
    t.execute(
        "INSERT INTO movimientos(cuando,cuenta,comprados,regalo,tipo,detalle,quien,referencia) VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",
        params![ahora, m.cuenta, m.monto.comprados, m.monto.regalo, m.tipo, m.detalle, m.quien, m.referencia],
    )?;
    Ok(())
}

/// Anota la compra de `cuenta` (ya en mayúsculas) y lo que se pagó, dentro de `t`.
fn cobrar(t: &Transaction<'_>, ahora: i64, cuenta: &str, p: &Pedido<'_>, pago: Saldo) -> Res<i64> {
    t.execute(
        "INSERT INTO compras(cuando,cuenta,personaje,producto,nombre,tipo,precio,comprados,regalo,pedido,datos) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
        params![ahora, cuenta, p.personaje, p.producto, p.nombre, p.tipo, p.precio, pago.comprados, pago.regalo, p.pedido, p.datos],
    )?;
    let id = t.last_insert_rowid();
    anotar(
        t,
        ahora,
        &Renglon {
            cuenta,
            monto: Saldo { comprados: -pago.comprados, regalo: -pago.regalo },
            tipo: "compra",
            detalle: p.nombre,
            quien: p.personaje,
            referencia: Some(&format!("compra-{id}")),
        },
    )?;
    Ok(id)
}

const COLUMNAS: &str = "id,cuando,cuenta,personaje,producto,nombre,tipo,precio,comprados,regalo,datos,usada,devuelta,pedido";

fn compra_de(r: &rusqlite::Row<'_>) -> Res<Compra> {
    Ok(Compra {
        id: r.get(0)?,
        cuando: r.get(1)?,
        cuenta: r.get(2)?,
        personaje: r.get(3)?,
        producto: r.get(4)?,
        nombre: r.get(5)?,
        tipo: r.get(6)?,
        precio: r.get(7)?,
        pagado: Saldo { comprados: r.get(8)?, regalo: r.get(9)? },
        datos: r.get(10)?,
        usada: r.get(11)?,
        devuelta: r.get(12)?,
        premio: r.get::<_, String>(13)?.starts_with(cofres::PEDIDO_PREMIO),
    })
}

impl Libro {
    pub fn abrir(archivo: &Path) -> Res<Self> {
        Self::preparar(Connection::open(archivo)?)
    }

    pub fn en_memoria() -> Res<Self> {
        Self::preparar(Connection::open_in_memory()?)
    }

    fn preparar(db: Connection) -> Res<Self> {
        db.busy_timeout(std::time::Duration::from_secs(2))?;
        // WAL: el panel puede leer mientras el juego escribe. FULL: lo confirmado no se pierde en un
        // corte de luz.
        db.query_row("PRAGMA journal_mode=WAL", [], |_| Ok(()))?;
        db.execute_batch("PRAGMA synchronous=FULL;")?;
        db.execute_batch(ESQUEMA)?;
        db.execute_batch(mercado::ESQUEMA)?;
        db.execute_batch(reclamos::ESQUEMA)?;
        db.execute_batch(cofres::ESQUEMA)?;
        let mut l = Self { db };
        l.colores_de_antes()?;
        Ok(l)
    }

    /// D-639: hasta entonces cada skin venía en todos los colores. Las compradas los conservan. Se hace una sola vez.
    fn colores_de_antes(&mut self) -> Res<()> {
        let t = self.transaccion()?;
        if t.execute("INSERT OR IGNORE INTO arreglos VALUES('colores')", [])? == 1 {
            t.execute(
                "UPDATE compras SET datos=?1 WHERE tipo IN ('Armadura','Arma','Escudo','Casco','Conjunto','Montura','Barca')",
                [TODOS],
            )?;
        }
        t.commit()
    }

    fn transaccion(&mut self) -> Res<Transaction<'_>> {
        self.db.transaction_with_behavior(TransactionBehavior::Immediate)
    }

    pub fn saldo(&self, cuenta: &str) -> Res<Saldo> {
        saldo(&self.db, &mayus(cuenta))
    }

    /// Suma `cantidad` (negativa: resta) a un bolsillo. Con una `referencia` ya usada no hace nada.
    #[allow(clippy::too_many_arguments)] // Son los campos del renglón.
    pub fn acreditar(
        &mut self,
        cuenta: &str,
        bolsillo: Bolsillo,
        cantidad: i64,
        tipo: &str,
        detalle: &str,
        quien: &str,
        referencia: Option<&str>,
        ahora: i64,
    ) -> Res<Saldo> {
        let cuenta = mayus(cuenta);
        let t = self.transaccion()?;
        let ya = match referencia {
            Some(r) => t.query_row("SELECT 1 FROM movimientos WHERE referencia=?1", [r], |_| Ok(())).optional()?.is_some(),
            None => false,
        };
        if !ya && cantidad != 0 {
            let monto = match bolsillo {
                Bolsillo::Comprados => Saldo { comprados: cantidad, regalo: 0 },
                Bolsillo::Regalo => Saldo { comprados: 0, regalo: cantidad },
            };
            anotar(&t, ahora, &Renglon { cuenta: &cuenta, monto, tipo, detalle, quien, referencia })?;
        }
        let s = saldo(&t, &cuenta)?;
        t.commit()?;
        Ok(s)
    }

    pub fn comprar(&mut self, p: &Pedido<'_>, ahora: i64) -> Res<Comprado> {
        let cuenta = mayus(p.cuenta);
        let t = self.transaccion()?;
        let ya: Option<i64> = t
            .query_row("SELECT id FROM compras WHERE cuenta=?1 AND pedido=?2", [&cuenta, p.pedido], |r| r.get(0))
            .optional()?;
        if let Some(id) = ya {
            return Ok(Comprado::Repetida(id));
        }
        let Some(pago) = saldo(&t, &cuenta)?.repartir(p.precio) else { return Ok(Comprado::SinSaldo) };
        let id = cobrar(&t, ahora, &cuenta, p, pago)?;
        t.commit()?;
        Ok(Comprado::Hecha(id))
    }

    /// Devuelve una compra: los créditos vuelven al bolsillo del que salieron. `None` si no existe o
    /// ya estaba devuelta.
    pub fn devolver(&mut self, id: i64, quien: &str, ahora: i64) -> Res<Option<Compra>> {
        let t = self.transaccion()?;
        let c = t
            .query_row(&format!("SELECT {COLUMNAS} FROM compras WHERE id=?1 AND devuelta=0"), [id], compra_de)
            .optional()?;
        // Un cofre abierto no se deshace: ya se sorteó.
        let Some(mut c) = c.filter(|c| c.tipo != cofres::COFRE && !c.premio) else { return Ok(None) };
        t.execute("UPDATE compras SET devuelta=1 WHERE id=?1", [id])?;
        anotar(
            &t,
            ahora,
            &Renglon {
                cuenta: &c.cuenta,
                monto: c.pagado,
                tipo: "devolucion",
                detalle: &c.nombre,
                quien,
                referencia: Some(&format!("devolucion-{id}")),
            },
        )?;
        t.commit()?;
        c.devuelta = true;
        Ok(Some(c))
    }

    pub fn compra(&self, id: i64) -> Res<Option<Compra>> {
        self.db.query_row(&format!("SELECT {COLUMNAS} FROM compras WHERE id=?1"), [id], compra_de).optional()
    }

    /// Todas las de la cuenta, de la más nueva a la más vieja.
    pub fn compras(&self, cuenta: &str) -> Res<Vec<Compra>> {
        self.db
            .prepare_cached(&format!("SELECT {COLUMNAS} FROM compras WHERE cuenta=?1 ORDER BY id DESC"))?
            .query_map([mayus(cuenta)], compra_de)?
            .collect()
    }

    /// Copia entera y consistente del libro en `destino`, para el backup (el archivo vivo no se puede
    /// copiar a mano mientras se usa).
    pub fn copiar(&self, destino: &std::path::Path) -> Res<()> {
        if let Some(d) = destino.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let tmp = destino.with_extension("tmp");
        let _ = std::fs::remove_file(&tmp);
        self.db.execute("VACUUM INTO ?1", [tmp.to_string_lossy()])?;
        std::fs::rename(&tmp, destino).map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))
    }

    /// Los cambios (cabeza, género o nombre: `tipos`) que se cobraron y no se llegaron a aplicar, del
    /// más viejo al más nuevo.
    pub fn pendientes(&self, tipos: &[&str]) -> Res<Vec<Compra>> {
        let todas: Vec<Compra> = self
            .db
            .prepare_cached(&format!("SELECT {COLUMNAS} FROM compras WHERE usada=0 AND devuelta=0 ORDER BY id"))?
            .query_map([], compra_de)?
            .collect::<Res<_>>()?;
        Ok(todas.into_iter().filter(|c| tipos.contains(&c.tipo.as_str())).collect())
    }

    pub fn marcar_usada(&mut self, id: i64) -> Res<()> {
        self.db.execute("UPDATE compras SET usada=1 WHERE id=?1 AND usada=0", [id])?;
        Ok(())
    }

    /// La usó `personaje`, que puede no ser el que la compró (si aquél ya no está en la cuenta).
    pub fn usar_en(&mut self, id: i64, personaje: &str) -> Res<bool> {
        Ok(self.db.execute("UPDATE compras SET usada=1, personaje=?2 WHERE id=?1 AND devuelta=0", params![id, personaje])? > 0)
    }

    /// Los últimos `n` movimientos de la cuenta, del más nuevo al más viejo.
    pub fn movimientos(&self, cuenta: &str, n: usize) -> Res<Vec<Movimiento>> {
        self.db
            .prepare_cached("SELECT cuando,comprados,regalo,tipo,detalle,quien FROM movimientos WHERE cuenta=?1 ORDER BY id DESC LIMIT ?2")?
            .query_map(params![mayus(cuenta), n as i64], |r| {
                Ok(Movimiento {
                    cuando: r.get(0)?,
                    monto: Saldo { comprados: r.get(1)?, regalo: r.get(2)? },
                    tipo: r.get(3)?,
                    detalle: r.get(4)?,
                    quien: r.get(5)?,
                })
            })?
            .collect()
    }

    /// Cuántos créditos de regalo dio `quien` desde `desde`.
    pub fn dados_por(&self, quien: &str, desde: i64) -> Res<i64> {
        self.db.query_row(
            "SELECT COALESCE(SUM(regalo),0) FROM movimientos WHERE tipo='staff' AND quien=?1 AND regalo>0 AND cuando>=?2",
            params![quien, desde],
            |r| r.get(0),
        )
    }

    // ------------------------------------------------------------------ nombres

    /// Un personaje cambió de nombre: queda en el historial y sus compras pasan al nuevo.
    pub fn renombrar(&mut self, cuenta: &str, viejo: &str, nuevo: &str, ahora: i64) -> Res<()> {
        let cuenta = mayus(cuenta);
        let t = self.transaccion()?;
        t.execute("INSERT INTO nombres(cuando,cuenta,viejo,nuevo) VALUES(?1,?2,?3,?4)", params![ahora, cuenta, viejo, nuevo])?;
        t.execute("UPDATE compras SET personaje=?1 WHERE cuenta=?2 AND personaje=?3 COLLATE NOCASE", [nuevo, &cuenta, viejo])?;
        t.execute("UPDATE entregas SET personaje=?1 WHERE cuenta=?2 AND personaje=?3 COLLATE NOCASE", [nuevo, &cuenta, viejo])?;
        t.commit()
    }

    /// La cuenta que dejó `nombre` después de `desde`, si alguien lo dejó.
    pub fn dejado_por(&self, nombre: &str, desde: i64) -> Res<Option<String>> {
        self.db
            .query_row("SELECT cuenta FROM nombres WHERE viejo=?1 AND cuando>=?2 ORDER BY id DESC LIMIT 1", params![nombre, desde], |r| r.get(0))
            .optional()
    }

    /// Cuándo cambió de nombre por última vez el que hoy se llama `nombre`.
    pub fn ultimo_cambio(&self, nombre: &str) -> Res<Option<i64>> {
        self.db.query_row("SELECT MAX(cuando) FROM nombres WHERE nuevo=?1", [nombre], |r| r.get(0))
    }

    /// Los cambios en los que aparece `nombre`, del más nuevo al más viejo.
    pub fn historial(&self, nombre: &str) -> Res<Vec<CambioNombre>> {
        self.db
            .prepare_cached("SELECT cuando,cuenta,viejo,nuevo FROM nombres WHERE viejo=?1 OR nuevo=?1 ORDER BY id DESC")?
            .query_map([nombre], |r| Ok(CambioNombre { cuando: r.get(0)?, cuenta: r.get(1)?, viejo: r.get(2)?, nuevo: r.get(3)? }))?
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dos_cuentas_parecidas_no_comparten_creditos() {
        assert_eq!(mayus(" añá "), "AÑÁ");
        assert_ne!(mayus("ana\u{a0}"), mayus("ana"));
        assert_ne!(mayus("ma\u{df}a"), mayus("massa"));
    }

    fn con(comprados: i64, regalo: i64) -> Libro {
        let mut l = Libro::en_memoria().unwrap();
        l.acreditar("ana", Bolsillo::Comprados, comprados, "pago", "", "", None, 1).unwrap();
        l.acreditar("ANA", Bolsillo::Regalo, regalo, "staff", "evento", "Dios", None, 2).unwrap();
        l
    }

    fn pedido<'a>(precio: i64, pedido: &'a str) -> Pedido<'a> {
        Pedido { cuenta: "Ana", personaje: "Anita", producto: 3, nombre: "Túnica", tipo: "aspecto", precio, pedido, datos: "" }
    }

    const fn s(comprados: i64, regalo: i64) -> Saldo {
        Saldo { comprados, regalo }
    }

    /// D-639: a quien compró cuando venían incluidos no se le saca ningún color, y lo comprado después no los trae.
    #[test]
    fn las_skins_de_antes_conservan_sus_colores() {
        let mut l = con(1000, 0);
        let datos = |l: &Libro| l.compras("ana").unwrap().into_iter().map(|c| c.datos).collect::<Vec<_>>();
        l.comprar(&Pedido { tipo: "Arma", ..pedido(50, "a1") }, 10).unwrap();
        l.comprar(&Pedido { tipo: "Cabeza", datos: "12", ..pedido(50, "a2") }, 10).unwrap();
        l.comprar(&Pedido { tipo: "Boveda", ..pedido(50, "a3") }, 10).unwrap();
        l.db.execute("DELETE FROM arreglos", []).unwrap();
        l.colores_de_antes().unwrap();
        assert_eq!(datos(&l), ["", "12", TODOS]);
        l.comprar(&Pedido { tipo: "Arma", ..pedido(50, "a4") }, 10).unwrap();
        l.colores_de_antes().unwrap();
        assert_eq!(datos(&l), ["", "", "12", TODOS]);
    }

    #[test]
    fn se_gastan_primero_los_de_regalo() {
        assert_eq!(s(100, 30).repartir(50), Some(s(20, 30)));
        assert_eq!(s(100, 80).repartir(50), Some(s(0, 50)));
        assert_eq!(s(100, 0).repartir(100), Some(s(100, 0)));
        assert_eq!(s(100, 0).repartir(101), None);
        // Con deuda, los de regalo primero la tapan.
        assert_eq!(s(-50, 60).repartir(20), None);
        assert_eq!(s(-50, 80).repartir(20), Some(s(0, 20)));
        assert_eq!(s(10, 10).repartir(-5), None);
    }

    #[test]
    fn comprar_y_devolver() {
        let mut l = con(100, 30);
        let Comprado::Hecha(id) = l.comprar(&pedido(50, "a1"), 10).unwrap() else { panic!() };
        assert_eq!(l.saldo("ana").unwrap(), s(80, 0));
        // El mismo pedido repetido no cobra otra vez; en otra cuenta es otro pedido.
        assert_eq!(l.comprar(&pedido(50, "a1"), 11).unwrap(), Comprado::Repetida(id));
        assert_eq!(l.comprar(&Pedido { cuenta: "beto", ..pedido(0, "a1") }, 11).unwrap(), Comprado::Hecha(id + 1));
        assert_eq!(l.comprar(&pedido(81, "a2"), 12).unwrap(), Comprado::SinSaldo);
        assert_eq!((l.saldo("ana").unwrap(), l.compras("ana").unwrap().len()), (s(80, 0), 1));
        l.marcar_usada(id).unwrap();
        assert!(l.compra(id).unwrap().unwrap().usada);
        // Vuelve a cada bolsillo lo suyo, una sola vez.
        assert_eq!(l.devolver(id, "Dios", 20).unwrap().unwrap().pagado, s(20, 30));
        assert_eq!(l.devolver(id, "Dios", 21).unwrap(), None);
        assert_eq!(l.devolver(999, "Dios", 21).unwrap(), None);
        assert_eq!(l.saldo("ana").unwrap(), s(100, 30));
        let m = l.movimientos("ana", 2).unwrap();
        assert_eq!((m[0].tipo.as_str(), m[1].tipo.as_str(), m[1].monto), ("devolucion", "compra", s(-20, -30)));
    }

    #[test]
    fn un_pago_se_acredita_una_vez_y_nada_se_edita() {
        let mut l = con(0, 0);
        for _ in 0..3 {
            assert_eq!(l.acreditar("ana", Bolsillo::Comprados, 700, "pago", "Soldado", "", Some("mp-1"), 5).unwrap(), s(700, 0));
        }
        l.comprar(&pedido(50, "x"), 6).unwrap();
        for sql in [
            "UPDATE movimientos SET comprados=9999",
            "DELETE FROM movimientos",
            "UPDATE compras SET precio=0",
            "UPDATE compras SET cuenta='BETO'",
            "DELETE FROM compras",
        ] {
            assert!(l.db.execute(sql, []).is_err(), "{sql}");
        }
        assert_eq!(l.saldo("ana").unwrap(), s(650, 0));
        assert_eq!(l.dados_por("Dios", 0).unwrap(), 0);
    }

    #[test]
    fn los_nombres_quedan_en_el_historial() {
        let mut l = con(10, 0);
        l.comprar(&pedido(5, "n"), 50).unwrap();
        l.renombrar("ana", "Anita", "Reina", 100).unwrap();
        assert_eq!(l.compras("ana").unwrap()[0].personaje, "Reina");
        assert_eq!(l.dejado_por("ANITA", 50).unwrap().as_deref(), Some("ANA"));
        assert_eq!(l.dejado_por("Anita", 101).unwrap(), None);
        assert_eq!((l.ultimo_cambio("reina").unwrap(), l.ultimo_cambio("Anita").unwrap()), (Some(100), None));
        assert_eq!(l.historial("anita").unwrap()[0].nuevo, "Reina");
    }

    #[test]
    fn queda_en_el_disco() {
        let d = std::env::temp_dir().join(format!("ao-creditos-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let f = d.join("creditos.db");
        Libro::abrir(&f).unwrap().acreditar("ana", Bolsillo::Regalo, 5, "staff", "x", "D", None, 1).unwrap();
        // Dos a la vez (el juego y el panel).
        let (a, mut b) = (Libro::abrir(&f).unwrap(), Libro::abrir(&f).unwrap());
        assert_eq!(b.acreditar("ana", Bolsillo::Regalo, 5, "staff", "x", "D", None, 2).unwrap(), s(0, 10));
        assert_eq!((a.saldo("ana").unwrap(), a.dados_por("D", 2).unwrap()), (s(0, 10), 5));
        drop((a, b));
        std::fs::remove_dir_all(&d).unwrap();
    }
}

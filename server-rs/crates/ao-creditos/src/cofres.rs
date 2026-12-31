//! D-663: el Cofre de la Legión (`docs-migracion/PLAN-COFRE-CREDITOS.md`), en el mismo archivo que los créditos: cobrar, sortear y
//! anotar el premio es una sola operación. Se corta y no pasó nada, o pasó todo.
//!
//! - **`tiradas`**: cada cofre abierto, con el número que salió, de cuántas partes, y qué trajo. No se editan ni se borran.
//! - **`fragmentos`**: lo que suma y lo que gasta cada cuenta. El saldo es la suma, como en los créditos.
//! - **`entregas`**: los objetos y el oro que ganó y todavía no llegaron a un personaje. `personaje` dice en cuál se están poniendo: si
//!   el servidor se cae en el medio, al arrancar se mira si llegaron.
//!
//! Los colgantes, las skins y los colores que salen quedan como compras de la cuenta sin precio.

use crate::{cobrar, mayus, saldo, Libro, Pedido, Res, Saldo};
use rusqlite::{params, Connection, OptionalExtension, Row};

/// Tipo de la compra de un cofre.
pub const COFRE: &str = "Cofre";
/// Con qué empieza el `pedido` de lo que salió en uno. Los pedidos de los jugadores son sólo letras y números.
pub const PEDIDO_PREMIO: &str = "cofre-";
/// Qué garantía salió ([`Tirada::garantia`]).
pub const POR_COLGANTE: &str = "colgante";
pub const POR_ARMA: &str = "arma";

pub(crate) const ESQUEMA: &str = "
CREATE TABLE IF NOT EXISTS tiradas(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  cuando INTEGER NOT NULL,
  cuenta TEXT NOT NULL,
  personaje TEXT NOT NULL,
  compra INTEGER NOT NULL UNIQUE,
  version INTEGER NOT NULL,
  clase INTEGER NOT NULL,
  numero INTEGER NOT NULL,
  partes INTEGER NOT NULL,
  garantia TEXT NOT NULL,
  que INTEGER NOT NULL,
  premio TEXT NOT NULL,
  detalle TEXT NOT NULL,
  objeto INTEGER NOT NULL,
  icono INTEGER NOT NULL,
  sin_colgante INTEGER NOT NULL,
  sin_arma INTEGER NOT NULL);
CREATE INDEX IF NOT EXISTS tir_cuenta ON tiradas(cuenta);
CREATE TRIGGER IF NOT EXISTS tir_fija BEFORE UPDATE ON tiradas
  BEGIN SELECT RAISE(ABORT, 'las tiradas no se editan'); END;
CREATE TRIGGER IF NOT EXISTS tir_queda BEFORE DELETE ON tiradas
  BEGIN SELECT RAISE(ABORT, 'las tiradas no se borran'); END;
CREATE TABLE IF NOT EXISTS fragmentos(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  cuando INTEGER NOT NULL,
  cuenta TEXT NOT NULL,
  cantidad INTEGER NOT NULL,
  tipo TEXT NOT NULL,
  detalle TEXT NOT NULL,
  referencia TEXT UNIQUE);
CREATE INDEX IF NOT EXISTS fra_cuenta ON fragmentos(cuenta);
CREATE TRIGGER IF NOT EXISTS fra_fijo BEFORE UPDATE ON fragmentos
  BEGIN SELECT RAISE(ABORT, 'los fragmentos no se editan'); END;
CREATE TRIGGER IF NOT EXISTS fra_queda BEFORE DELETE ON fragmentos
  BEGIN SELECT RAISE(ABORT, 'los fragmentos no se borran'); END;
CREATE TABLE IF NOT EXISTS entregas(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  cuando INTEGER NOT NULL,
  cuenta TEXT NOT NULL,
  origen TEXT NOT NULL,
  objeto INTEGER NOT NULL,
  cantidad INTEGER NOT NULL,
  nombre TEXT NOT NULL,
  personaje TEXT NOT NULL DEFAULT '',
  hecha INTEGER NOT NULL DEFAULT 0);
CREATE INDEX IF NOT EXISTS ent_cuenta ON entregas(cuenta, hecha);
CREATE TRIGGER IF NOT EXISTS ent_fija BEFORE UPDATE OF id, cuando, cuenta, origen, objeto, cantidad, nombre ON entregas
  BEGIN SELECT RAISE(ABORT, 'las entregas no se editan'); END;
CREATE TRIGGER IF NOT EXISTS ent_una BEFORE UPDATE OF hecha ON entregas WHEN OLD.hecha=1 AND NEW.hecha=0
  BEGIN SELECT RAISE(ABORT, 'una entrega no se hace dos veces'); END;
CREATE TRIGGER IF NOT EXISTS ent_queda BEFORE DELETE ON entregas
  BEGIN SELECT RAISE(ABORT, 'las entregas no se borran'); END;
";

/// Cuántos cofres seguidos abrió la cuenta sin que saliera un colgante, y sin que saliera un arma.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Seguidos {
    pub sin_colgante: i64,
    pub sin_arma: i64,
}

/// Lo que da un premio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Da {
    /// Queda en la cuenta, como si se hubiera comprado.
    Producto { producto: i64, nombre: String, tipo: &'static str, datos: String },
    /// Va a la espera de lugar. Oro: `objeto` 0.
    Objeto { objeto: i64, cantidad: i64, nombre: String },
    Fragmentos(i64),
}

/// Lo que salió. Los campos son los de `ao_protocol::cofre::Premio`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Tirada {
    pub numero: i64,
    pub partes: i64,
    /// Vacía, [`POR_COLGANTE`] o [`POR_ARMA`]: salió porque tocaba y no por el número.
    pub garantia: String,
    pub que: i64,
    pub premio: String,
    pub detalle: String,
    pub objeto: i64,
    pub icono: i64,
    /// Cómo quedan los [`Seguidos`].
    pub sin_colgante: i64,
    pub sin_arma: i64,
}

/// El pedido de abrir uno.
#[derive(Debug, Clone, Default)]
pub struct Abrir<'a> {
    pub cuenta: &'a str,
    pub personaje: &'a str,
    /// Número único del pedido.
    pub pedido: &'a str,
    pub precio: i64,
    /// La de los porcentajes con los que se sortea.
    pub version: i64,
    pub clase: i64,
    /// Se paga sólo con los de regalo.
    pub solo_regalo: bool,
    /// Desde cuándo se cuentan los de hoy y los de este mes, y hasta cuántos.
    pub dia: (i64, i64),
    pub mes: (i64, i64),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Abierto {
    Hecho(Tirada),
    /// Ese pedido ya se había hecho: es lo que salió entonces, y no se cobró otra vez.
    Repetido(Tirada),
    SinSaldo,
    TopeDelDia,
    TopeDelMes,
}

/// Lo de una cuenta.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Cuenta {
    pub seguidos: Seguidos,
    pub hoy: i64,
    pub mes: i64,
    pub fragmentos: i64,
    /// Los que le dieron los jefes hoy.
    pub jefes_hoy: i64,
    pub entregas: Vec<Entrega>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Entrega {
    pub id: i64,
    pub cuando: i64,
    pub cuenta: String,
    /// 0: oro.
    pub objeto: i64,
    pub cantidad: i64,
    pub nombre: String,
    /// En qué personaje se está poniendo.
    pub personaje: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Canjeado {
    Hecho,
    Repetido,
    NoAlcanza,
}

const DE_ENTREGA: &str = "id,cuando,cuenta,objeto,cantidad,nombre,personaje";

fn entrega_de(r: &Row<'_>) -> Res<Entrega> {
    Ok(Entrega { id: r.get(0)?, cuando: r.get(1)?, cuenta: r.get(2)?, objeto: r.get(3)?, cantidad: r.get(4)?, nombre: r.get(5)?, personaje: r.get(6)? })
}

fn seguidos(db: &Connection, cuenta: &str) -> Res<Seguidos> {
    let r = db
        .query_row("SELECT sin_colgante,sin_arma FROM tiradas WHERE cuenta=?1 ORDER BY id DESC LIMIT 1", [cuenta], |r| {
            Ok(Seguidos { sin_colgante: r.get(0)?, sin_arma: r.get(1)? })
        })
        .optional()?;
    Ok(r.unwrap_or_default())
}

fn abiertos(db: &Connection, cuenta: &str, desde: i64) -> Res<i64> {
    db.query_row("SELECT COUNT(*) FROM tiradas WHERE cuenta=?1 AND cuando>=?2", params![cuenta, desde], |r| r.get(0))
}

fn fragmentos(db: &Connection, cuenta: &str) -> Res<i64> {
    db.query_row("SELECT COALESCE(SUM(cantidad),0) FROM fragmentos WHERE cuenta=?1", [cuenta], |r| r.get(0))
}

fn de_jefes(db: &Connection, cuenta: &str, desde: i64) -> Res<i64> {
    db.query_row("SELECT COALESCE(SUM(cantidad),0) FROM fragmentos WHERE cuenta=?1 AND tipo='jefe' AND cuando>=?2", params![cuenta, desde], |r| r.get(0))
}

fn sumar(db: &Connection, ahora: i64, cuenta: &str, cantidad: i64, (tipo, detalle): (&str, &str), referencia: Option<&str>) -> Res<()> {
    db.execute(
        "INSERT INTO fragmentos(cuando,cuenta,cantidad,tipo,detalle,referencia) VALUES(?1,?2,?3,?4,?5,?6)",
        params![ahora, cuenta, cantidad, tipo, detalle, referencia],
    )?;
    Ok(())
}

fn esperar(db: &Connection, ahora: i64, cuenta: &str, origen: &str, (objeto, cantidad, nombre): (i64, i64, &str)) -> Res<()> {
    db.execute(
        "INSERT INTO entregas(cuando,cuenta,origen,objeto,cantidad,nombre) VALUES(?1,?2,?3,?4,?5,?6)",
        params![ahora, cuenta, origen, objeto, cantidad, nombre],
    )?;
    Ok(())
}

/// Lo que salió con ese pedido.
fn del_pedido(db: &Connection, cuenta: &str, pedido: &str) -> Res<Option<Tirada>> {
    db.query_row(
        "SELECT numero,partes,garantia,que,premio,detalle,objeto,icono,sin_colgante,sin_arma FROM tiradas
         WHERE compra=(SELECT id FROM compras WHERE cuenta=?1 AND pedido=?2)",
        [cuenta, pedido],
        |r| {
            Ok(Tirada {
                numero: r.get(0)?,
                partes: r.get(1)?,
                garantia: r.get(2)?,
                que: r.get(3)?,
                premio: r.get(4)?,
                detalle: r.get(5)?,
                objeto: r.get(6)?,
                icono: r.get(7)?,
                sin_colgante: r.get(8)?,
                sin_arma: r.get(9)?,
            })
        },
    )
    .optional()
}

impl Libro {
    /// Cobra un cofre, lo sortea y anota lo que salió. `sortear` recibe cómo viene la cuenta y no tiene que tocar nada: si después algo
    /// falla, no se abrió ninguno.
    pub fn abrir_cofre(&mut self, a: &Abrir<'_>, ahora: i64, sortear: impl FnOnce(Seguidos) -> (Tirada, Da)) -> Res<Abierto> {
        let cuenta = mayus(a.cuenta);
        let t = self.transaccion()?;
        if let Some(r) = del_pedido(&t, &cuenta, a.pedido)? {
            return Ok(Abierto::Repetido(r));
        }
        if abiertos(&t, &cuenta, a.dia.0)? >= a.dia.1 {
            return Ok(Abierto::TopeDelDia);
        }
        if abiertos(&t, &cuenta, a.mes.0)? >= a.mes.1 {
            return Ok(Abierto::TopeDelMes);
        }
        let s = saldo(&t, &cuenta)?;
        let pago = match s.repartir(a.precio) {
            Some(_) if a.solo_regalo && s.regalo < a.precio => None,
            Some(_) if a.solo_regalo => Some(Saldo { comprados: 0, regalo: a.precio }),
            p => p,
        };
        let Some(pago) = pago else { return Ok(Abierto::SinSaldo) };
        let (r, da) = sortear(seguidos(&t, &cuenta)?);
        let p = Pedido { cuenta: a.cuenta, personaje: a.personaje, producto: 0, nombre: "Cofre de la Legión", tipo: COFRE, precio: a.precio, pedido: a.pedido, datos: &r.premio };
        let compra = cobrar(&t, ahora, &cuenta, &p, pago)?;
        t.execute(
            "INSERT INTO tiradas(cuando,cuenta,personaje,compra,version,clase,numero,partes,garantia,que,premio,detalle,objeto,icono,sin_colgante,sin_arma)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16)",
            params![
                ahora, cuenta, a.personaje, compra, a.version, a.clase, r.numero, r.partes, r.garantia, r.que, r.premio, r.detalle, r.objeto, r.icono, r.sin_colgante, r.sin_arma
            ],
        )?;
        let pedido = format!("{PEDIDO_PREMIO}{compra}");
        match &da {
            Da::Producto { producto, nombre, tipo, datos } => {
                let p = Pedido { cuenta: a.cuenta, personaje: a.personaje, producto: *producto, nombre, tipo, precio: 0, pedido: &pedido, datos };
                cobrar(&t, ahora, &cuenta, &p, Saldo::default())?;
            }
            Da::Objeto { objeto, cantidad, nombre } => esperar(&t, ahora, &cuenta, &pedido, (*objeto, *cantidad, nombre))?,
            Da::Fragmentos(n) => sumar(&t, ahora, &cuenta, *n, ("cofre", "Cofre de la Legión"), Some(&pedido))?,
        }
        t.commit()?;
        Ok(Abierto::Hecho(r))
    }

    /// Lo que salió con ese pedido, si ya se hizo.
    pub fn cofre_del_pedido(&self, cuenta: &str, pedido: &str) -> Res<Option<Tirada>> {
        del_pedido(&self.db, &mayus(cuenta), pedido)
    }

    /// Cómo viene la cuenta. `dia` y `mes`: desde cuándo se cuentan.
    pub fn cofres_de(&self, cuenta: &str, dia: i64, mes: i64) -> Res<Cuenta> {
        let c = mayus(cuenta);
        Ok(Cuenta {
            seguidos: seguidos(&self.db, &c)?,
            hoy: abiertos(&self.db, &c, dia)?,
            mes: abiertos(&self.db, &c, mes)?,
            fragmentos: fragmentos(&self.db, &c)?,
            jefes_hoy: de_jefes(&self.db, &c, dia)?,
            entregas: self
                .db
                .prepare_cached(&format!("SELECT {DE_ENTREGA} FROM entregas WHERE cuenta=?1 AND hecha=0 ORDER BY id"))?
                .query_map([&c], entrega_de)?
                .collect::<Res<_>>()?,
        })
    }

    /// Suma los que dio un jefe, hasta `tope` por día. Devuelve cuántos entraron.
    pub fn fragmentos_de_jefe(&mut self, cuenta: &str, cantidad: i64, detalle: &str, (dia, tope): (i64, i64), ahora: i64) -> Res<i64> {
        let cuenta = mayus(cuenta);
        let t = self.transaccion()?;
        let n = cantidad.min(tope - de_jefes(&t, &cuenta, dia)?).max(0);
        if n > 0 {
            sumar(&t, ahora, &cuenta, n, ("jefe", detalle), None)?;
        }
        t.commit()?;
        Ok(n)
    }

    /// Los de un Cofre de Reliquias que encontró.
    pub fn fragmentos_de_reliquias(&mut self, cuenta: &str, cantidad: i64, detalle: &str, ahora: i64) -> Res<()> {
        sumar(&self.db, ahora, &mayus(cuenta), cantidad, ("reliquias", detalle), None)
    }

    /// Cambia `cuesta` fragmentos por un objeto, que queda en espera.
    pub fn canjear(&mut self, cuenta: &str, pedido: &str, cuesta: i64, (objeto, nombre): (i64, &str), ahora: i64) -> Res<Canjeado> {
        let cuenta = mayus(cuenta);
        let referencia = format!("canje-{cuenta}-{pedido}");
        let t = self.transaccion()?;
        if t.query_row("SELECT 1 FROM fragmentos WHERE referencia=?1", [&referencia], |_| Ok(())).optional()?.is_some() {
            return Ok(Canjeado::Repetido);
        }
        if cuesta <= 0 || fragmentos(&t, &cuenta)? < cuesta {
            return Ok(Canjeado::NoAlcanza);
        }
        sumar(&t, ahora, &cuenta, -cuesta, ("canje", nombre), Some(&referencia))?;
        esperar(&t, ahora, &cuenta, &referencia, (objeto, 1, nombre))?;
        t.commit()?;
        Ok(Canjeado::Hecho)
    }

    /// `personaje` va a recibir la entrega. `None` si no es de esa cuenta, ya se hizo o se está haciendo.
    pub fn entrega_toma(&mut self, cuenta: &str, id: i64, personaje: &str) -> Res<Option<Entrega>> {
        let cuenta = mayus(cuenta);
        let t = self.transaccion()?;
        if t.execute("UPDATE entregas SET personaje=?3 WHERE id=?1 AND cuenta=?2 AND hecha=0 AND personaje=''", params![id, cuenta, personaje])? == 0 {
            return Ok(None);
        }
        let e = t.query_row(&format!("SELECT {DE_ENTREGA} FROM entregas WHERE id=?1"), [id], entrega_de)?;
        t.commit()?;
        Ok(Some(e))
    }

    /// Llegó al personaje, o (`false`) no entró y sigue esperando.
    pub fn entrega_termina(&mut self, id: i64, llego: bool) -> Res<()> {
        let sql = if llego { "UPDATE entregas SET hecha=1 WHERE id=?1 AND hecha=0" } else { "UPDATE entregas SET personaje='' WHERE id=?1 AND hecha=0" };
        self.db.execute(sql, [id])?;
        Ok(())
    }

    /// Las que se estaban entregando cuando se cortó.
    pub fn entregas_a_medias(&self) -> Res<Vec<Entrega>> {
        self.db.prepare_cached(&format!("SELECT {DE_ENTREGA} FROM entregas WHERE hecha=0 AND personaje<>'' ORDER BY id"))?.query_map([], entrega_de)?.collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Bolsillo;

    fn con(comprados: i64, regalo: i64) -> Libro {
        let mut l = Libro::en_memoria().unwrap();
        l.acreditar("ana", Bolsillo::Comprados, comprados, "pago", "", "", None, 1).unwrap();
        l.acreditar("ana", Bolsillo::Regalo, regalo, "staff", "", "D", None, 1).unwrap();
        l
    }

    fn abrir(pedido: &str) -> Abrir<'_> {
        Abrir { cuenta: "Ana", personaje: "Anita", pedido, precio: 250, version: 1, clase: 3, solo_regalo: true, dia: (100, 2), mes: (50, 3) }
    }

    fn sale(que: i64, da: Da) -> impl FnOnce(Seguidos) -> (Tirada, Da) {
        move |s| {
            let t = Tirada { numero: 7, partes: 100, que, premio: format!("premio {que}"), sin_colgante: s.sin_colgante + 1, sin_arma: s.sin_arma + 1, ..Default::default() };
            (t, da)
        }
    }

    #[test]
    fn se_cobra_y_se_anota_todo_junto() {
        let mut l = con(1000, 600);
        let skin = Da::Producto { producto: 40, nombre: "Hoja".into(), tipo: "Arma", datos: String::new() };
        let Abierto::Hecho(t) = l.abrir_cofre(&abrir("a1"), 100, sale(7, skin)).unwrap() else { panic!() };
        assert_eq!((t.numero, t.sin_colgante, l.saldo("ana").unwrap()), (7, 1, Saldo { comprados: 1000, regalo: 350 }));
        // El mismo pedido da lo mismo, no cobra y ni siquiera sortea.
        assert_eq!(l.abrir_cofre(&abrir("a1"), 101, |_| panic!()).unwrap(), Abierto::Repetido(t));
        let c = l.compras("ana").unwrap();
        assert_eq!(c.iter().map(|c| (c.tipo.as_str(), c.precio, c.premio)).collect::<Vec<_>>(), [("Arma", 0, true), (COFRE, 250, false)]);
        // No se devuelve ni el cofre ni lo que trajo.
        for c in &c {
            assert_eq!(l.devolver(c.id, "Dios", 102).unwrap(), None);
        }
        l.abrir_cofre(&abrir("a2"), 102, sale(4, Da::Fragmentos(5))).unwrap();
        let v = l.cofres_de("ANA", 100, 50).unwrap();
        assert_eq!((v.seguidos, v.hoy, v.mes, v.fragmentos), (Seguidos { sin_colgante: 2, sin_arma: 2 }, 2, 2, 5));
        assert_eq!(l.cofres_de("beto", 0, 0).unwrap(), Cuenta::default());
    }

    #[test]
    fn topes_y_bolsillos() {
        let mut l = con(5000, 499);
        let f = || sale(4, Da::Fragmentos(5));
        l.abrir_cofre(&abrir("a1"), 60, f()).unwrap();
        // Con los comprados le sobra, pero se paga sólo con los de regalo.
        assert_eq!(l.abrir_cofre(&abrir("a2"), 61, |_| panic!()).unwrap(), Abierto::SinSaldo);
        assert!(matches!(l.abrir_cofre(&Abrir { solo_regalo: false, ..abrir("a2") }, 61, f()).unwrap(), Abierto::Hecho(_)));
        assert_eq!(l.saldo("ana").unwrap(), Saldo { comprados: 4999, regalo: 0 });
        l.acreditar("ana", Bolsillo::Regalo, 9000, "staff", "", "D", None, 62).unwrap();
        assert!(matches!(l.abrir_cofre(&abrir("a3"), 100, f()).unwrap(), Abierto::Hecho(_)));
        assert_eq!(l.abrir_cofre(&abrir("a4"), 101, |_| panic!()).unwrap(), Abierto::TopeDelMes);
        let otro_mes = |p| Abrir { mes: (90, 30), ..abrir(p) };
        assert!(matches!(l.abrir_cofre(&otro_mes("a4"), 102, f()).unwrap(), Abierto::Hecho(_)));
        assert_eq!(l.abrir_cofre(&otro_mes("a5"), 103, |_| panic!()).unwrap(), Abierto::TopeDelDia);
        // Con deuda, los de regalo primero la tapan.
        let mut l = con(-100, 300);
        assert_eq!(l.abrir_cofre(&abrir("b1"), 100, |_| panic!()).unwrap(), Abierto::SinSaldo);
    }

    #[test]
    fn si_algo_falla_no_se_cobro() {
        let mut l = con(0, 500);
        l.db.execute("CREATE TRIGGER falla BEFORE INSERT ON entregas BEGIN SELECT RAISE(ABORT, 'corte'); END", []).unwrap();
        assert!(l.abrir_cofre(&abrir("a1"), 100, sale(6, Da::Objeto { objeto: 0, cantidad: 5, nombre: "Oro".into() })).is_err());
        assert_eq!((l.saldo("ana").unwrap().total(), l.compras("ana").unwrap().len(), l.cofres_de("ana", 0, 0).unwrap()), (500, 0, Cuenta::default()));
    }

    #[test]
    fn los_fragmentos_se_juntan_y_se_cambian() {
        let mut l = con(0, 0);
        let hoy = (100, 6);
        assert_eq!(l.fragmentos_de_jefe("ana", 5, "Draco", hoy, 100).unwrap(), 5);
        assert_eq!(l.fragmentos_de_jefe("ana", 5, "Draco", hoy, 110).unwrap(), 1);
        assert_eq!(l.fragmentos_de_jefe("ana", 5, "Draco", hoy, 120).unwrap(), 0);
        assert_eq!(l.fragmentos_de_jefe("ana", 5, "Draco", (200, 6), 200).unwrap(), 5);
        l.fragmentos_de_reliquias("ana", 10, "Cofre", 201).unwrap();
        let c = l.cofres_de("ana", 200, 0).unwrap();
        assert_eq!((c.fragmentos, c.jefes_hoy), (21, 5));
        assert_eq!(l.canjear("ana", "p1", 22, (2124, "Juramento"), 300).unwrap(), Canjeado::NoAlcanza);
        assert_eq!(l.canjear("ana", "p1", 20, (2124, "Juramento"), 300).unwrap(), Canjeado::Hecho);
        assert_eq!(l.canjear("ana", "p1", 1, (2124, "Juramento"), 301).unwrap(), Canjeado::Repetido);
        assert_eq!(l.canjear("ana", "p2", 0, (2124, "Juramento"), 301).unwrap(), Canjeado::NoAlcanza);
        let c = l.cofres_de("ana", 200, 0).unwrap();
        assert_eq!((c.fragmentos, c.entregas.len(), c.entregas[0].objeto), (1, 1, 2124));
    }

    #[test]
    fn cada_entrega_una_vez() {
        let mut l = con(0, 0);
        l.fragmentos_de_reliquias("ana", 10, "Cofre", 1).unwrap();
        l.canjear("ana", "p1", 5, (2124, "J"), 2).unwrap();
        let id = l.cofres_de("ana", 0, 0).unwrap().entregas[0].id;
        assert_eq!(l.entrega_toma("beto", id, "Beto").unwrap(), None);
        assert_eq!(l.entrega_toma("ana", id, "Anita").unwrap().unwrap().personaje, "Anita");
        assert_eq!(l.entrega_toma("ana", id, "Otra").unwrap(), None);
        l.renombrar("ana", "anita", "Reina", 3).unwrap();
        assert_eq!(l.entregas_a_medias().unwrap()[0].personaje, "Reina");
        l.entrega_termina(id, false).unwrap();
        assert!(l.entregas_a_medias().unwrap().is_empty());
        l.entrega_toma("ana", id, "Anita").unwrap().unwrap();
        l.entrega_termina(id, true).unwrap();
        l.entrega_termina(id, false).unwrap();
        assert!(l.cofres_de("ana", 0, 0).unwrap().entregas.is_empty() && l.entrega_toma("ana", id, "Anita").unwrap().is_none());
        for sql in ["UPDATE entregas SET hecha=0", "DELETE FROM entregas", "UPDATE entregas SET cantidad=9", "DELETE FROM fragmentos", "UPDATE fragmentos SET cantidad=9"] {
            assert!(l.db.execute(sql, []).is_err(), "{sql}");
        }
    }
}

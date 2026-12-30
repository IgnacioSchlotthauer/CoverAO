//! D-569: lo que pasa cuando algo sale mal en el mercado (`docs-migracion/PLAN-WEB.md` §4.5).
//!
//! - **`reclamos`**: los de ventas que ya terminaron: el que vendió y le desconocieron el pago, o el que pagó y se
//!   la rechazaron. Lo que pasa mientras la venta está en marcha queda en la venta (`mercado.rs`).
//! - **`reclamo_pasos`**: lo que se dijo en cada uno; no se edita ni se borra. Va aparte de los pasos de la venta
//!   porque una rechazada sigue con otro comprador, que no tiene por qué leerlo.
//! - **`faltas_quitadas`** y **`bloqueos`**: lo que decide el staff sobre una cuenta, con quién y por qué.

use crate::mercado::{anotar_falta, buscar, cambiar, Cambio, Estado, Falta, Paso, Venta, CAPTURA};
use crate::{mayus, Libro, Res};
use rusqlite::{params, OptionalExtension, Row, Transaction};

pub(crate) const ESQUEMA: &str = "
CREATE TABLE IF NOT EXISTS reclamos(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  venta INTEGER NOT NULL,
  creado INTEGER NOT NULL,
  cuenta TEXT NOT NULL,
  contra TEXT NOT NULL,
  cerrado INTEGER NOT NULL DEFAULT 0,
  razon INTEGER NOT NULL DEFAULT 0,
  nota TEXT NOT NULL DEFAULT '',
  UNIQUE(venta, cuenta));
CREATE INDEX IF NOT EXISTS rec_cuenta ON reclamos(cuenta);
CREATE INDEX IF NOT EXISTS rec_contra ON reclamos(contra);
CREATE INDEX IF NOT EXISTS rec_cerrado ON reclamos(cerrado);
CREATE TRIGGER IF NOT EXISTS rec_queda BEFORE DELETE ON reclamos
  BEGIN SELECT RAISE(ABORT, 'los reclamos no se borran'); END;
CREATE TABLE IF NOT EXISTS reclamo_pasos(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  reclamo INTEGER NOT NULL,
  cuando INTEGER NOT NULL,
  quien TEXT NOT NULL,
  que TEXT NOT NULL);
CREATE INDEX IF NOT EXISTS recpaso_reclamo ON reclamo_pasos(reclamo);
CREATE TRIGGER IF NOT EXISTS recpaso_fijo BEFORE UPDATE ON reclamo_pasos
  BEGIN SELECT RAISE(ABORT, 'los pasos no se editan'); END;
CREATE TRIGGER IF NOT EXISTS recpaso_queda BEFORE DELETE ON reclamo_pasos
  BEGIN SELECT RAISE(ABORT, 'los pasos no se borran'); END;
CREATE INDEX IF NOT EXISTS paso_quien ON venta_pasos(quien, cuando);
CREATE TABLE IF NOT EXISTS faltas_quitadas(
  falta INTEGER PRIMARY KEY,
  cuando INTEGER NOT NULL,
  quien TEXT NOT NULL,
  motivo TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS bloqueos(
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  cuenta TEXT NOT NULL,
  cuando INTEGER NOT NULL,
  quien TEXT NOT NULL,
  bloquea INTEGER NOT NULL,
  motivo TEXT NOT NULL);
CREATE INDEX IF NOT EXISTS bloqueo_cuenta ON bloqueos(cuenta);
";

const RESERVA: &str = "la reserva";
const PAGO: &str = "sube el comprobante";
const RECHAZO: &str = "la rechaza: ";

/// El de una venta terminada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reclamo {
    pub id: i64,
    pub venta: i64,
    pub creado: i64,
    /// Quién reclama y a quién.
    pub cuenta: String,
    pub contra: String,
    /// Cuándo lo resolvió el staff (0: todavía no).
    pub cerrado: i64,
    /// Tenía razón el que reclamó.
    pub razon: bool,
    /// Lo que contestó el staff.
    pub nota: String,
}

const COLUMNAS: &str = "id,venta,creado,cuenta,contra,cerrado,razon,nota";

fn reclamo_de(r: &Row<'_>) -> Res<Reclamo> {
    Ok(Reclamo { id: r.get(0)?, venta: r.get(1)?, creado: r.get(2)?, cuenta: r.get(3)?, contra: r.get(4)?, cerrado: r.get(5)?, razon: r.get(6)?, nota: r.get(7)? })
}

/// Cómo lo resuelve el staff.
#[derive(Debug, Clone, Copy)]
pub struct Cierre<'a> {
    pub id: i64,
    pub quien: &'a str,
    pub nota: &'a str,
    /// Tenía razón el que reclamó.
    pub razon: bool,
    /// El otro pierde el reclamo y queda marcado.
    pub falta: bool,
    /// El personaje vendido vuelve a quien lo vendía.
    pub deshacer: bool,
}

/// Una compra que el staff rechazó.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rechazo {
    pub venta: Venta,
    pub cuando: i64,
    pub motivo: String,
}

/// Una falta de una cuenta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Marca {
    pub id: i64,
    pub cuenta: String,
    pub cuando: i64,
    pub venta: i64,
    /// Reservó y no pagó. Si no, perdió un reclamo.
    pub sin_pagar: bool,
    /// Por qué la sacó el staff.
    pub quitada: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bloqueo {
    pub cuando: i64,
    pub quien: String,
    pub motivo: String,
}

fn anotar(t: &Transaction<'_>, reclamo: i64, ahora: i64, quien: &str, que: &str) -> Res<()> {
    t.execute("INSERT INTO reclamo_pasos(reclamo,cuando,quien,que) VALUES(?1,?2,?3,?4)", params![reclamo, ahora, quien, que])?;
    Ok(())
}

fn abierto(t: &Transaction<'_>, id: i64) -> Res<Option<Reclamo>> {
    t.query_row(&format!("SELECT {COLUMNAS} FROM reclamos WHERE id=?1 AND cerrado=0"), [id], reclamo_de).optional()
}

impl Libro {
    /// `None`: esa cuenta ya reclamó por esa venta.
    pub fn reclamo_abrir(&mut self, venta: i64, cuenta: &str, contra: &str, texto: &str, ahora: i64) -> Res<Option<i64>> {
        let (cuenta, contra) = (mayus(cuenta), mayus(contra));
        let t = self.transaccion()?;
        if t.execute("INSERT OR IGNORE INTO reclamos(venta,creado,cuenta,contra) VALUES(?1,?2,?3,?4)", params![venta, ahora, cuenta, contra])? == 0 {
            return Ok(None);
        }
        let id = t.last_insert_rowid();
        anotar(&t, id, ahora, &cuenta, &format!("dice: {texto}"))?;
        t.commit()?;
        Ok(Some(id))
    }

    /// Uno de los dos o el staff (`pide: `) escribe algo. `false`: está cerrado, o ya escribió `tope` veces.
    pub fn reclamo_decir(&mut self, id: i64, quien: &str, que: &str, tope: i64, ahora: i64) -> Res<bool> {
        let t = self.transaccion()?;
        let dichos: i64 =
            t.query_row("SELECT COUNT(*) FROM reclamo_pasos WHERE reclamo=?1 AND quien=?2 AND que NOT LIKE ?3", params![id, quien, format!("{CAPTURA}%")], |r| r.get(0))?;
        if abierto(&t, id)?.is_none() || dichos >= tope {
            return Ok(false);
        }
        anotar(&t, id, ahora, quien, que)?;
        t.commit()?;
        Ok(true)
    }

    /// Como [`Libro::venta_captura`].
    pub fn reclamo_captura(&mut self, id: i64, quien: &str, tope: i64, ahora: i64) -> Res<Option<i64>> {
        let t = self.transaccion()?;
        let (todas, suyas): (i64, i64) = t.query_row(
            "SELECT COUNT(*), COALESCE(SUM(quien=?2),0) FROM reclamo_pasos WHERE reclamo=?1 AND que LIKE ?3",
            params![id, quien, format!("{CAPTURA}%")],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        if abierto(&t, id)?.is_none() || suyas >= tope {
            return Ok(None);
        }
        anotar(&t, id, ahora, quien, &format!("{CAPTURA}{}", todas + 1))?;
        t.commit()?;
        Ok(Some(todas + 1))
    }

    /// Lo resuelve el staff. Con `deshacer` cambia también la venta, junto o nada: falta que el personaje vuelva.
    pub fn reclamo_cerrar(&mut self, c: &Cierre<'_>, ahora: i64) -> Res<bool> {
        let t = self.transaccion()?;
        let Some(r) = abierto(&t, c.id)? else { return Ok(false) };
        t.execute("UPDATE reclamos SET cerrado=?1, razon=?2, nota=?3 WHERE id=?4", params![ahora, c.razon, c.nota, c.id])?;
        anotar(&t, c.id, ahora, c.quien, &format!("lo resuelve {}: {}", if c.razon { "a favor de quien reclamó" } else { "en contra de quien reclamó" }, c.nota))?;
        if c.falta {
            anotar_falta(&t, if c.razon { &r.contra } else { &r.cuenta }, r.venta, Falta::Reclamo, ahora)?;
        }
        if c.deshacer {
            let cambio = Cambio { id: r.venta, de: &[Estado::Vendida], a: Estado::Deshaciendo, vence: 0, mas: "", con: &[], quien: c.quien, que: "la deshace", ahora };
            if !buscar(&t, r.venta)?.is_some_and(|v| v.es_personaje()) || !cambiar(&t, &cambio)? {
                return Ok(false);
            }
        }
        t.commit()?;
        Ok(true)
    }

    pub fn reclamo(&self, id: i64) -> Res<Option<Reclamo>> {
        self.db.query_row(&format!("SELECT {COLUMNAS} FROM reclamos WHERE id=?1"), [id], reclamo_de).optional()
    }

    /// Los que esperan al staff, del más viejo al más nuevo.
    pub fn reclamos_abiertos(&self, tope: usize) -> Res<Vec<Reclamo>> {
        self.db.prepare_cached(&format!("SELECT {COLUMNAS} FROM reclamos WHERE cerrado=0 ORDER BY id LIMIT ?1"))?.query_map([tope as i64], reclamo_de)?.collect()
    }

    /// Los que hizo o le hicieron a una cuenta: primero los abiertos.
    pub fn reclamos_de(&self, cuenta: &str, tope: usize) -> Res<Vec<Reclamo>> {
        self.db
            .prepare_cached(&format!("SELECT {COLUMNAS} FROM reclamos WHERE cuenta=?1 OR contra=?1 ORDER BY cerrado<>0, id DESC LIMIT ?2"))?
            .query_map(params![mayus(cuenta), tope as i64], reclamo_de)?
            .collect()
    }

    /// Los de una venta, estén como estén.
    pub fn reclamos_de_venta(&self, venta: i64) -> Res<Vec<Reclamo>> {
        self.db.prepare_cached(&format!("SELECT {COLUMNAS} FROM reclamos WHERE venta=?1 ORDER BY id"))?.query_map([venta], reclamo_de)?.collect()
    }

    pub fn reclamo_pasos(&self, id: i64) -> Res<Vec<Paso>> {
        self.db
            .prepare_cached("SELECT cuando,quien,que FROM reclamo_pasos WHERE reclamo=?1 ORDER BY id")?
            .query_map([id], |r| Ok(Paso { cuando: r.get(0)?, quien: r.get(1)?, que: r.get(2)? }))?
            .collect()
    }

    /// Ese personaje se vendió y hay un reclamo sin resolver por esa venta.
    pub fn personaje_en_reclamo(&self, personaje: &str) -> Res<bool> {
        let sql = "SELECT 1 FROM reclamos r JOIN ventas v ON v.id=r.venta WHERE r.cerrado=0 AND v.objeto=0 AND v.estado='vendida' AND v.personaje=?1 COLLATE NOCASE LIMIT 1";
        Ok(self.db.query_row(sql, [personaje], |_| Ok(())).optional()?.is_some())
    }

    /// Las compras que esa cuenta pagó y el staff rechazó desde `desde`, de la más nueva a la más vieja. La venta
    /// siguió su camino: en ella ya no figura.
    pub fn rechazos_de(&self, cuenta: &str, desde: i64) -> Res<Vec<Rechazo>> {
        let cuenta = mayus(cuenta);
        // Alcanza con las últimas que pagó.
        let ids: Vec<i64> = self
            .db
            .prepare_cached("SELECT DISTINCT venta FROM venta_pasos WHERE quien=?1 AND que LIKE ?2 ORDER BY venta DESC LIMIT 50")?
            .query_map(params![cuenta, format!("{PAGO}%")], |r| r.get(0))?
            .collect::<Res<_>>()?;
        let mut v = Vec::new();
        for id in ids {
            let (mut comprador, mut ultimo) = (String::new(), None);
            for p in self.venta_pasos(id)? {
                if p.que == RESERVA {
                    comprador = p.quien;
                } else if let Some(m) = p.que.strip_prefix(RECHAZO).filter(|_| comprador == cuenta && p.quien != cuenta) {
                    ultimo = Some((p.cuando, m.to_string()));
                }
            }
            if let (Some((cuando, motivo)), Some(venta)) = (ultimo.filter(|u| u.0 >= desde), self.venta(id)?) {
                v.push(Rechazo { venta, cuando, motivo });
            }
        }
        Ok(v)
    }

    // ------------------------------------------------------------------ marcas y bloqueos

    /// Las faltas de una cuenta, de la más nueva a la más vieja, también las que sacó el staff.
    pub fn marcas_de(&self, cuenta: &str, tope: usize) -> Res<Vec<Marca>> {
        self.db
            .prepare_cached("SELECT f.id,f.cuenta,f.cuando,f.venta,f.tipo,q.motivo FROM faltas f LEFT JOIN faltas_quitadas q ON q.falta=f.id WHERE f.cuenta=?1 ORDER BY f.id DESC LIMIT ?2")?
            .query_map(params![mayus(cuenta), tope as i64], |r| {
                Ok(Marca {
                    id: r.get(0)?,
                    cuenta: r.get(1)?,
                    cuando: r.get(2)?,
                    venta: r.get(3)?,
                    sin_pagar: r.get::<_, String>(4)? == Falta::SinPagar.texto(),
                    quitada: r.get(5)?,
                })
            })?
            .collect()
    }

    /// De quién es una falta.
    pub fn marca_cuenta(&self, falta: i64) -> Res<Option<String>> {
        self.db.query_row("SELECT cuenta FROM faltas WHERE id=?1", [falta], |r| r.get(0)).optional()
    }

    /// El staff la saca: deja de contar. `false`: ya la habían sacado.
    pub fn marca_quitar(&mut self, falta: i64, quien: &str, motivo: &str, ahora: i64) -> Res<bool> {
        let sql = "INSERT OR IGNORE INTO faltas_quitadas(falta,cuando,quien,motivo) SELECT id,?2,?3,?4 FROM faltas WHERE id=?1";
        Ok(self.db.execute(sql, params![falta, ahora, quien, motivo])? > 0)
    }

    /// `false`: ya estaba así.
    pub fn mercado_bloquear(&mut self, cuenta: &str, bloquea: bool, quien: &str, motivo: &str, ahora: i64) -> Res<bool> {
        if self.mercado_bloqueo(cuenta)?.is_some() == bloquea {
            return Ok(false);
        }
        self.db.execute("INSERT INTO bloqueos(cuenta,cuando,quien,bloquea,motivo) VALUES(?1,?2,?3,?4,?5)", params![mayus(cuenta), ahora, quien, bloquea, motivo])?;
        Ok(true)
    }

    /// Si el staff la dejó afuera del mercado.
    pub fn mercado_bloqueo(&self, cuenta: &str) -> Res<Option<Bloqueo>> {
        let ultimo: Option<(bool, Bloqueo)> = self
            .db
            .query_row("SELECT bloquea,cuando,quien,motivo FROM bloqueos WHERE cuenta=?1 ORDER BY id DESC LIMIT 1", [mayus(cuenta)], |r| {
                Ok((r.get(0)?, Bloqueo { cuando: r.get(1)?, quien: r.get(2)?, motivo: r.get(3)? }))
            })
            .optional()?;
        Ok(ultimo.filter(|u| u.0).map(|u| u.1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mercado::{Pagado, Publicada, Publicar, PERSONAJE};
    use crate::Bolsillo;

    /// Ana le vendió un personaje a Beto: la venta 1, terminada en el segundo 18.
    fn vendido() -> Libro {
        let mut l = Libro::en_memoria().unwrap();
        l.acreditar("ana", Bolsillo::Comprados, 500, "pago", "", "", None, 1).unwrap();
        pagado(&mut l, "a");
        assert!(l.venta_confirmar(1, "ANA", 16).unwrap() && l.venta_aprobar(1, "DIOS", false, 17).unwrap() && l.venta_entregada(1, 18).unwrap());
        l
    }

    fn pagado(l: &mut Libro, pedido: &str) -> i64 {
        let p = Publicar {
            cuenta: "ana",
            personaje: "Anita",
            objeto: PERSONAJE,
            cantidad: 1,
            nombre: "Anita (Mago, nivel 40)",
            precio: 5000,
            alias: "ana.mp",
            titular: "Ana Paz",
            comision: 150,
            pedido,
            tope: 5,
        };
        let Publicada::Hecha(id) = l.venta_crear(&p, 10).unwrap() else { panic!() };
        assert!(l.venta_lista(id, 1000, 11).unwrap() && l.venta_reservar(id, "beto", "", 50, 13).unwrap());
        assert_eq!(l.venta_pagar(id, "Beto Paz", pedido, 99, 15).unwrap(), Pagado::Hecho(1));
        id
    }

    fn cierre(id: i64) -> Cierre<'static> {
        Cierre { id, quien: "DIOS", nota: "Se ve en la captura", razon: true, falta: true, deshacer: true }
    }

    #[test]
    fn se_deshace_una_venta() {
        let mut l = vendido();
        assert_eq!(l.saldo("ana").unwrap().total(), 350);
        let r = l.reclamo_abrir(1, "ana", "beto", "Me sacaron la plata", 20).unwrap().unwrap();
        assert_eq!(l.reclamo_abrir(1, "ANA", "beto", "Otra vez", 21).unwrap(), None);
        assert!(l.personaje_en_reclamo("anita").unwrap() && !l.personaje_en_reclamo("Betito").unwrap());
        // Mientras tanto no se olvida de quién era la plata.
        assert!(l.ventas_olvidar(9999).unwrap().is_empty());
        assert!(l.reclamo_decir(r, "BETO", "dice: No fui yo", 1, 22).unwrap() && !l.reclamo_decir(r, "BETO", "dice: De verdad", 1, 22).unwrap());
        assert_eq!([22, 23, 24].map(|t| l.reclamo_captura(r, "ANA", 2, t).unwrap()), [Some(1), Some(2), None]);
        // Las capturas no gastan mensajes.
        assert!(l.reclamo_decir(r, "ANA", "dice: Ahí están", 2, 24).unwrap());
        assert_eq!((l.reclamos_abiertos(9).unwrap().len(), l.reclamos_de("beto", 9).unwrap()[0].id), (1, r));
        assert!(l.reclamo_cerrar(&cierre(r), 30).unwrap() && !l.reclamo_cerrar(&cierre(r), 31).unwrap());
        assert!(!l.reclamo_decir(r, "ANA", "dice: Gracias", 9, 32).unwrap() && l.reclamo_captura(r, "BETO", 9, 32).unwrap().is_none());
        let x = l.reclamo(r).unwrap().unwrap();
        assert!(x.cerrado == 30 && x.razon && x.nota == "Se ve en la captura" && l.reclamos_abiertos(9).unwrap().is_empty());
        assert_eq!((l.historial_mercado("beto", 0, 0).unwrap().reclamos, l.historial_mercado("ana", 0, 0).unwrap().reclamos), (1, 0));
        // Hasta que el personaje no vuelve sigue abierta; ahí vuelve también la comisión.
        let v = |l: &Libro| l.venta(1).unwrap().unwrap().estado;
        assert!(v(&l) == Estado::Deshaciendo && l.venta_abierta_con("ana", "Anita").unwrap() && l.saldo("ana").unwrap().total() == 350);
        assert!(l.venta_entregada(1, 40).unwrap() && !l.venta_entregada(1, 41).unwrap());
        assert_eq!((v(&l), l.saldo("ana").unwrap().total(), l.personaje_vendido("Anita").unwrap()), (Estado::Deshecha, 500, None));
        assert_eq!(l.ventas_olvidar(9999).unwrap(), [1]);
        for sql in ["UPDATE reclamo_pasos SET que='x'", "DELETE FROM reclamo_pasos", "DELETE FROM reclamos"] {
            assert!(l.db.execute(sql, []).is_err(), "{sql}");
        }
    }

    /// Si la venta no se puede deshacer, el reclamo queda abierto y nadie marcado.
    #[test]
    fn deshacer_es_todo_o_nada() {
        let mut l = vendido();
        let r = l.reclamo_abrir(1, "ana", "beto", "x", 20).unwrap().unwrap();
        l.db.execute("UPDATE ventas SET estado='deshecha' WHERE id=1", []).unwrap();
        assert!(!l.reclamo_cerrar(&cierre(r), 30).unwrap());
        assert_eq!((l.reclamo(r).unwrap().unwrap().cerrado, l.historial_mercado("beto", 0, 0).unwrap().reclamos, l.reclamo_pasos(r).unwrap().len()), (0, 0, 1));
        // En contra del que reclamó, la marca es para él.
        assert!(l.reclamo_cerrar(&Cierre { razon: false, deshacer: false, ..cierre(r) }, 31).unwrap());
        assert_eq!((l.historial_mercado("ana", 0, 0).unwrap().reclamos, l.historial_mercado("beto", 0, 0).unwrap().reclamos), (1, 0));
    }

    #[test]
    fn las_compras_rechazadas() {
        let mut l = vendido();
        let id = pagado(&mut l, "b");
        assert!(l.rechazos_de("beto", 0).unwrap().is_empty());
        // Lo que escriba un jugador no pasa por un rechazo.
        assert!(l.venta_reclamo(id, "ANA", "dice que no le llegó", 16).unwrap() && l.venta_decir(id, "ANA", "la rechaza: x", 9, 16).unwrap());
        assert!(l.rechazos_de("beto", 0).unwrap().is_empty());
        assert_eq!([17, 18].map(|t| l.venta_captura(id, "ANA", 1, t).unwrap()), [Some(1), None]);
        assert_eq!(l.venta_captura(id, "BETO", 1, 18).unwrap(), Some(2));
        assert!(l.venta_rechazar(id, "DIOS", "la rechaza: No se ve la fecha", 900, false, 20).unwrap());
        assert_eq!(l.venta_captura(id, "ANA", 9, 21).unwrap(), None);
        // La reserva otro, que no pagó: el rechazo sigue siendo de Beto.
        assert!(l.venta_reservar(id, "caro", "", 950, 30).unwrap());
        let r = l.rechazos_de("beto", 20).unwrap();
        assert_eq!((r.len(), r[0].venta.id, r[0].cuando, r[0].motivo.as_str()), (1, id, 20, "No se ve la fecha"));
        assert!(l.rechazos_de("beto", 21).unwrap().is_empty() && l.rechazos_de("caro", 0).unwrap().is_empty());
    }

    #[test]
    fn marcas_y_bloqueos() {
        let mut l = vendido();
        let r = l.reclamo_abrir(1, "ana", "beto", "x", 20).unwrap().unwrap();
        l.reclamo_cerrar(&Cierre { deshacer: false, ..cierre(r) }, 30).unwrap();
        let m = l.marcas_de("beto", 9).unwrap();
        assert_eq!((m.len(), m[0].cuando, m[0].venta, m[0].sin_pagar, m[0].quitada.clone()), (1, 30, 1, false, None));
        assert_eq!(l.marca_cuenta(m[0].id).unwrap().unwrap(), "BETO");
        assert!(l.marca_quitar(m[0].id, "DIOS", "Fue un error", 40).unwrap() && !l.marca_quitar(m[0].id, "DIOS", "x", 41).unwrap());
        assert!(!l.marca_quitar(999, "DIOS", "x", 41).unwrap());
        assert_eq!((l.historial_mercado("beto", 0, 0).unwrap().reclamos, l.marcas_de("beto", 9).unwrap()[0].quitada.as_deref()), (0, Some("Fue un error")));
        assert!(!l.mercado_bloquear("beto", false, "DIOS", "", 50).unwrap() && l.mercado_bloqueo("beto").unwrap().is_none());
        assert!(l.mercado_bloquear("beto", true, "DIOS", "Estafó", 50).unwrap() && !l.mercado_bloquear("BETO", true, "DIOS", "x", 51).unwrap());
        assert_eq!(l.mercado_bloqueo("beto").unwrap().unwrap().motivo, "Estafó");
        assert!(l.mercado_bloquear("beto", false, "DIOS", "Devolvió la plata", 52).unwrap() && l.mercado_bloqueo("beto").unwrap().is_none());
    }
}

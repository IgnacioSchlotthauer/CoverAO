//! Cuántos pedidos se le aceptan a cada dirección. Las contraseñas mal puestas las cuenta el juego; esto es para
//! que nadie lo tape a pedidos.

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::Mutex;
use std::time::Instant;

/// Seguidos, y cuántos se recuperan por segundo.
const TOPE: f64 = 40.0;
const POR_SEGUNDO: f64 = 1.0;
const MAX_DIRECCIONES: usize = 50_000;

#[derive(Default)]
pub struct Limite(Mutex<HashMap<IpAddr, (f64, Instant)>>);

impl Limite {
    pub fn deja(&self, ip: IpAddr, cuesta: f64, ahora: Instant) -> bool {
        let mut m = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let lleno = |&(n, t): &(f64, Instant)| (n + ahora.duration_since(t).as_secs_f64() * POR_SEGUNDO).min(TOPE);
        if m.len() >= MAX_DIRECCIONES {
            m.retain(|_, x| lleno(x) < TOPE);
        }
        let x = m.entry(ip).or_insert((TOPE, ahora));
        *x = (lleno(x), ahora);
        if x.0 < cuesta {
            return false;
        }
        x.0 -= cuesta;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn frena_al_apurado_y_a_nadie_mas() {
        let (l, t) = (Limite::default(), Instant::now());
        let (a, b): (IpAddr, IpAddr) = ("10.0.0.1".parse().unwrap(), "10.0.0.2".parse().unwrap());
        assert_eq!((0..100).filter(|_| l.deja(a, 4.0, t)).count(), 10);
        assert!(l.deja(b, 1.0, t));
        assert!(!l.deja(a, 4.0, t + Duration::from_secs(3)));
        assert!(l.deja(a, 4.0, t + Duration::from_secs(4)));
    }
}

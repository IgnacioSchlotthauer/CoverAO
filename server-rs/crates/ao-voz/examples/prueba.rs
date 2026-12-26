//! Prueba técnica: escucharse a uno mismo con los aparatos de esta computadora y ver cuánto cuesta.
//!
//! `prueba [segundos]`

use ao_voz::{dispositivo, Motor, Orden};
use std::time::Duration;

fn main() {
    let seg: u64 = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(5);
    let m = Motor::nuevo(dispositivo::del_sistema).expect("hilo de la voz");
    m.mandar(Orden::Buscar);
    m.mandar(Orden::Probar(true));
    for i in 0..seg * 2 {
        std::thread::sleep(Duration::from_millis(500));
        let e = m.estado();
        if i == 1 {
            println!("micrófonos: {:?}\nparlantes: {:?}", e.microfonos, e.parlantes);
        }
        println!(
            "{:4.1} s  nivel {:.2}  uso {:.2} % de un núcleo  {}{}",
            (i + 1) as f32 / 2.0,
            e.nivel,
            e.uso,
            e.error_microfono,
            e.error_parlantes
        );
    }
}

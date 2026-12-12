//! Reloj estilo Windows: `GetTickCount` y formatos de fecha/hora del servidor original.

use std::time::Instant;

/// Emula `GetTickCount` (milisegundos desde el arranque, u32 que da la vuelta cada ~49,7
/// días). El VB6 lo declara `As Long`, por eso [`TickClock::tick_long`] lo devuelve con signo
/// (negativo a partir de los 24,8 días, ver la rareza correspondiente en FORMULAS.md).
#[derive(Debug, Clone)]
pub struct TickClock {
    start: Instant,
    offset_ms: u32,
}

impl Default for TickClock {
    fn default() -> Self {
        Self::new()
    }
}

impl TickClock {
    /// Reloj que arranca en 0 ahora.
    pub fn new() -> Self {
        Self {
            start: Instant::now(),
            offset_ms: 0,
        }
    }

    /// Reloj con un desplazamiento inicial (útil para tests y para simular uptime).
    pub fn with_offset(offset_ms: u32) -> Self {
        Self {
            start: Instant::now(),
            offset_ms,
        }
    }

    /// Valor sin signo, como lo devuelve la API.
    pub fn tick(&self) -> u32 {
        (self.start.elapsed().as_millis() as u64 as u32).wrapping_add(self.offset_ms)
    }

    /// Valor como `Long` de VB6 (reinterpretación con signo).
    pub fn tick_long(&self) -> i32 {
        self.tick() as i32
    }
}

/// `GetTickCount() And &H7FFFFFFF`, la forma enmascarada que usa parte del código VB6.
pub fn mask_tick(t: i32) -> i32 {
    t & 0x7FFF_FFFF
}

/// Fecha y hora "civil" para formatear como el VB6 con configuración regional española.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VbDateTime {
    /// Año.
    pub year: i32,
    /// Mes 1..12.
    pub month: u32,
    /// Día 1..31.
    pub day: u32,
    /// Hora 0..23.
    pub hour: u32,
    /// Minuto.
    pub minute: u32,
    /// Segundo.
    pub second: u32,
}

impl VbDateTime {
    /// `Date` con regional es-AR: `dd/mm/aaaa`.
    pub fn date_str(&self) -> String {
        format!("{:02}/{:02}/{:04}", self.day, self.month, self.year)
    }

    /// `Time` con regional es-AR: `hh:mm:ss` (24 h).
    pub fn time_str(&self) -> String {
        format!("{:02}:{:02}:{:02}", self.hour, self.minute, self.second)
    }

    /// `Format(Now, "Short Time")`: `hh:mm`.
    pub fn short_time_str(&self) -> String {
        format!("{:02}:{:02}", self.hour, self.minute)
    }

    /// Construye desde segundos Unix (UTC) más un desplazamiento horario en segundos.
    pub fn from_unix(secs: i64, utc_offset_secs: i64) -> Self {
        let t = secs + utc_offset_secs;
        let days = t.div_euclid(86_400);
        let sod = t.rem_euclid(86_400);
        // Algoritmo civil_from_days (Howard Hinnant).
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        let year = (if m <= 2 { y + 1 } else { y }) as i32;
        Self {
            year,
            month: m,
            day: d,
            hour: (sod / 3600) as u32,
            minute: ((sod % 3600) / 60) as u32,
            second: (sod % 60) as u32,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tick_con_signo() {
        let c = TickClock::with_offset(0x8000_0000);
        assert!(c.tick_long() < 0);
        assert!(mask_tick(c.tick_long()) >= 0);
        let c = TickClock::with_offset(1000);
        assert!(c.tick() >= 1000);
    }

    #[test]
    fn formato_fecha() {
        // 2015-08-02 16:18:32 UTC = 1438532312
        let d = VbDateTime::from_unix(1_438_532_312, 0);
        assert_eq!(d.date_str(), "02/08/2015");
        assert_eq!(d.time_str(), "16:18:32");
        assert_eq!(d.short_time_str(), "16:18");
        let d = VbDateTime::from_unix(0, -3 * 3600);
        assert_eq!(d.date_str(), "31/12/1969");
        assert_eq!(d.time_str(), "21:00:00");
    }
}

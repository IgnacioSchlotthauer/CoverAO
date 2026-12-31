//! Micrófono y parlantes. En Windows, WASAPI en modo compartido: Windows convierte solo al formato
//! que se le pide, así que siempre se trabaja en 48 kHz de punto flotante. En los demás sistemas no
//! hay (el cliente se publica sólo para Windows); las pruebas usan [`simulado`].

pub type Res<T> = Result<T, String>;

/// Un micrófono abierto: mono, 48 kHz.
pub trait Entrada {
    /// Agrega a `sale` lo que haya desde la última vez.
    fn leer(&mut self, sale: &mut Vec<f32>) -> Res<()>;
}

/// Unos parlantes abiertos: estéreo intercalado, 48 kHz.
pub trait Salida {
    /// Muestras (por oído) que todavía no sonaron.
    fn pendiente(&mut self) -> Res<usize>;
    fn escribir(&mut self, estereo: &[f32]) -> Res<()>;
}

/// Los aparatos de esta computadora. Se usa siempre desde el hilo de la voz.
pub trait Aparatos {
    /// `nombre` vacío: el que Windows tenga por defecto.
    fn microfono(&mut self, nombre: &str) -> Res<Box<dyn Entrada>>;
    fn parlantes(&mut self, nombre: &str) -> Res<Box<dyn Salida>>;
    /// Nombres de los micrófonos y de los parlantes.
    fn nombres(&mut self) -> (Vec<String>, Vec<String>);
}

/// Los de verdad.
#[cfg(not(windows))]
pub fn del_sistema() -> Box<dyn Aparatos> {
    struct Nada;
    impl Aparatos for Nada {
        fn microfono(&mut self, _: &str) -> Res<Box<dyn Entrada>> {
            Err("El micrófono sólo anda en Windows.".into())
        }
        fn parlantes(&mut self, _: &str) -> Res<Box<dyn Salida>> {
            Err("El chat de voz sólo anda en Windows.".into())
        }
        fn nombres(&mut self) -> (Vec<String>, Vec<String>) {
            Default::default()
        }
    }
    Box::new(Nada)
}

#[cfg(windows)]
pub use windows::del_sistema;

#[cfg(windows)]
mod windows {
    use super::*;
    use crate::codec::HZ;
    use std::collections::VecDeque;
    use wasapi::{
        AudioCaptureClient, AudioClient, AudioRenderClient, DeviceEnumerator, Direction, SampleType,
        StreamMode, WaveFormat,
    };

    /// Buffer que se le pide a Windows: 200 ms, en unidades de 100 ns.
    const BUFFER: i64 = 2_000_000;

    struct Wasapi;

    pub fn del_sistema() -> Box<dyn Aparatos> {
        // Por hilo; si el hilo ya estaba inicializado no cambia nada.
        let _ = wasapi::initialize_mta();
        Box::new(Wasapi)
    }

    fn abrir(d: Direction, nombre: &str, canales: usize) -> Res<AudioClient> {
        let e = |x: wasapi::WasapiError| x.to_string();
        let en = DeviceEnumerator::new().map_err(e)?;
        let ap = if nombre.is_empty() {
            en.get_default_device(d).map_err(|_| {
                match d {
                    Direction::Capture => "Windows no encuentra ningún micrófono.",
                    Direction::Render => "Windows no encuentra parlantes ni auriculares.",
                }
                .to_string()
            })?
        } else {
            en.get_device_collection(d)
                .and_then(|c| c.get_device_with_name(nombre))
                .map_err(|_| format!("No está conectado: {nombre}"))?
        };
        let mut c = ap.get_iaudioclient().map_err(e)?;
        let f = WaveFormat::new(32, 32, SampleType::Float, HZ, canales, None);
        let modo = StreamMode::PollingShared { autoconvert: true, buffer_duration_hns: BUFFER };
        c.initialize_client(&f, d, modo, None).map_err(|x| match d {
            // E_ACCESSDENIED: Configuración > Privacidad > Micrófono.
            Direction::Capture if x.to_string().contains("0x80070005") => {
                "Windows no deja usar el micrófono. Permitilo en Configuración > Privacidad > Micrófono.".into()
            }
            _ => x.to_string(),
        })?;
        Ok(c)
    }

    struct Mic(AudioClient, AudioCaptureClient, VecDeque<u8>);

    impl Entrada for Mic {
        fn leer(&mut self, sale: &mut Vec<f32>) -> Res<()> {
            let e = |x: wasapi::WasapiError| x.to_string();
            while self.1.get_next_packet_size().map_err(e)?.unwrap_or(0) > 0 {
                self.1.read_from_device_to_deque(&mut self.2).map_err(e)?;
            }
            let b = self.2.make_contiguous();
            sale.extend(b.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])));
            self.2.clear();
            Ok(())
        }
    }

    impl Drop for Mic {
        fn drop(&mut self) {
            let _ = self.0.stop_stream();
        }
    }

    struct Parlantes(AudioClient, AudioRenderClient, Vec<u8>);

    impl Salida for Parlantes {
        fn pendiente(&mut self) -> Res<usize> {
            self.0.get_current_padding().map(|n| n as usize).map_err(|x| x.to_string())
        }
        fn escribir(&mut self, estereo: &[f32]) -> Res<()> {
            self.2.clear();
            self.2.extend(estereo.iter().flat_map(|v| v.to_le_bytes()));
            self.1.write_to_device(&self.2, None).map_err(|x| x.to_string())
        }
    }

    impl Drop for Parlantes {
        fn drop(&mut self) {
            let _ = self.0.stop_stream();
        }
    }

    impl Aparatos for Wasapi {
        fn microfono(&mut self, nombre: &str) -> Res<Box<dyn Entrada>> {
            let c = abrir(Direction::Capture, nombre, 1)?;
            let cap = c.get_audiocaptureclient().map_err(|x| x.to_string())?;
            c.start_stream().map_err(|x| x.to_string())?;
            Ok(Box::new(Mic(c, cap, VecDeque::new())))
        }
        fn parlantes(&mut self, nombre: &str) -> Res<Box<dyn Salida>> {
            let c = abrir(Direction::Render, nombre, 2)?;
            let r = c.get_audiorenderclient().map_err(|x| x.to_string())?;
            c.start_stream().map_err(|x| x.to_string())?;
            Ok(Box::new(Parlantes(c, r, Vec::new())))
        }
        fn nombres(&mut self) -> (Vec<String>, Vec<String>) {
            let de = |d| -> Vec<String> {
                let Ok(c) = DeviceEnumerator::new().and_then(|e| e.get_device_collection(d)) else {
                    return Vec::new();
                };
                let n = c.get_nbr_devices().unwrap_or(0);
                (0..n)
                    .filter_map(|i| c.get_device_at_index(i).and_then(|d| d.get_friendlyname()).ok())
                    .collect()
            };
            (de(Direction::Capture), de(Direction::Render))
        }
    }
}

/// Aparatos de mentira, en tiempo real, para probar el resto sin sonido.
pub mod simulado {
    use super::*;
    use crate::codec::HZ;
    use std::sync::{Arc, Mutex};
    use std::time::Instant;

    /// Lo que "dice" el micrófono (se repite) y todo lo que sonó por los parlantes.
    #[derive(Clone, Default)]
    pub struct Simulado {
        pub mic: Arc<Vec<f32>>,
        pub sono: Arc<Mutex<Vec<f32>>>,
    }

    struct Mic(Arc<Vec<f32>>, Instant, usize);
    impl Entrada for Mic {
        fn leer(&mut self, sale: &mut Vec<f32>) -> Res<()> {
            let hasta = (self.1.elapsed().as_secs_f64() * HZ as f64) as usize;
            if self.0.is_empty() {
                return Err("sin micrófono".into());
            }
            sale.extend((self.2..hasta).map(|i| self.0[i % self.0.len()]));
            self.2 = hasta;
            Ok(())
        }
    }

    struct Parlantes(Arc<Mutex<Vec<f32>>>, Instant, usize);
    impl Salida for Parlantes {
        fn pendiente(&mut self) -> Res<usize> {
            let sono = (self.1.elapsed().as_secs_f64() * HZ as f64) as usize;
            if sono > self.2 {
                self.2 = sono; // Se quedó sin nada que sonar.
            }
            Ok(self.2 - sono)
        }
        fn escribir(&mut self, estereo: &[f32]) -> Res<()> {
            self.2 += estereo.len() / 2;
            self.0.lock().expect("sono").extend_from_slice(estereo);
            Ok(())
        }
    }

    impl Aparatos for Simulado {
        fn microfono(&mut self, _: &str) -> Res<Box<dyn Entrada>> {
            Ok(Box::new(Mic(self.mic.clone(), Instant::now(), 0)))
        }
        fn parlantes(&mut self, _: &str) -> Res<Box<dyn Salida>> {
            Ok(Box::new(Parlantes(self.sono.clone(), Instant::now(), 0)))
        }
        fn nombres(&mut self) -> (Vec<String>, Vec<String>) {
            (vec!["Micrófono de prueba".into()], vec!["Parlantes de prueba".into()])
        }
    }
}

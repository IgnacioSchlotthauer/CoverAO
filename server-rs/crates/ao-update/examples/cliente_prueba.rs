//! Cliente de prueba del actualizador: se actualiza a sí mismo (incluido su propio ejecutable)
//! desde un servidor. Se usa para probar de punta a punta sin el cliente gráfico:
//!
//! ```text
//! cliente_prueba 127.0.0.1:7666 <clave_publica_base64>
//! ```
//!
//! Sale con 0 si quedó al día, 3 si se reemplazó el ejecutable (hay que volver a abrirlo) y
//! 1 si no se pudo actualizar.

fn main() {
    let mut args = std::env::args().skip(1);
    let servidor = args.next().unwrap_or_else(|| "127.0.0.1:7666".into());
    let mut opc = ao_update::Opciones::para_este_ejecutable(servidor).expect("ejecutable actual");
    if let Some(k) = args.next() {
        opc.clave_publica = ao_update::manifiesto::clave_publica_desde_base64(&k);
    }
    let exe = opc.exe_actual.clone().expect("exe");
    println!(
        "ejecutable {} sha256 {}",
        exe.display(),
        ao_update::sha256_archivo(&exe).unwrap()
    );
    let mut ultima = ao_update::Fase::Listo;
    let r = ao_update::actualizar(&opc, &mut |p| {
        if p.fase != ultima {
            ultima = p.fase;
            println!(
                "{} ({} archivos, {} bytes)",
                p.fase.texto(),
                p.archivos_total,
                p.bytes_total
            );
        }
    });
    println!("{}", r.mensaje());
    match r {
        ao_update::Resultado::Actualizado {
            reiniciar: true, ..
        } => std::process::exit(3),
        ao_update::Resultado::AlDia { .. }
        | ao_update::Resultado::Actualizado { .. }
        | ao_update::Resultado::SinActualizaciones => {}
        _ => std::process::exit(1),
    }
}

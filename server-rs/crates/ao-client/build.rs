//! En Linux, macroquad (quad-snd) enlaza con `-lasound`. Muchas máquinas tienen la biblioteca
//! de ALSA instalada (`libasound.so.2`) pero no el paquete de desarrollo (`libasound.so`), y
//! entonces el enlazado falla. Si pasa eso, se crea el enlace `libasound.so` en `OUT_DIR`.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if os != "linux" {
        return;
    }
    let dirs = [
        "/usr/lib/x86_64-linux-gnu",
        "/usr/lib/aarch64-linux-gnu",
        "/usr/lib64",
        "/usr/lib",
        "/lib/x86_64-linux-gnu",
        "/lib64",
        "/lib",
    ];
    if dirs
        .iter()
        .any(|d| std::path::Path::new(d).join("libasound.so").exists())
    {
        return;
    }
    let Some(real) = dirs
        .iter()
        .map(|d| std::path::Path::new(d).join("libasound.so.2"))
        .find(|p| p.exists())
    else {
        println!("cargo:warning=No se encontró libasound (ALSA): instalá libasound2-dev para compilar el cliente.");
        return;
    };
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
    let link = out.join("libasound.so");
    let _ = std::fs::remove_file(&link);
    #[cfg(unix)]
    {
        if std::os::unix::fs::symlink(&real, &link).is_ok() {
            println!("cargo:rustc-link-search=native={}", out.display());
        }
    }
}

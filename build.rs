use std::env;
use std::path::PathBuf;

fn main() {
    println!("cargo::rustc-check-cfg=cfg(univer_import_linked)");
    println!("cargo:rerun-if-env-changed=UNIVER_EXCHANGE_IMPORT_LIB_DIR");

    let Ok(lib_dir) = env::var("UNIVER_EXCHANGE_IMPORT_LIB_DIR") else {
        return;
    };
    let lib_dir = lib_dir.trim();
    if lib_dir.is_empty() {
        return;
    }

    let path = PathBuf::from(lib_dir);
    assert!(
        path.is_dir(),
        "UNIVER_EXCHANGE_IMPORT_LIB_DIR does not point to an existing directory: {}",
        path.display()
    );

    println!("cargo:rustc-cfg=univer_import_linked");
    println!("cargo:rustc-link-search=native={}", path.display());
    println!("cargo:rustc-link-lib=static=univer_exchange_import_ffi");

    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();

    match target_os.as_str() {
        "windows" if target_env == "msvc" => {
            for lib in ["ws2_32", "userenv", "bcrypt", "ntdll"] {
                println!("cargo:rustc-link-lib={lib}");
            }
        }
        "linux" => {
            for lib in ["pthread", "dl", "m"] {
                println!("cargo:rustc-link-lib={lib}");
            }
        }
        "macos" => {
            for lib in ["bz2", "lzma"] {
                println!("cargo:rustc-link-lib={lib}");
            }
        }
        _ => {}
    }
}

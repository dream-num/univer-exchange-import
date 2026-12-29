//! Minimal end-to-end smoke example for the precompiled `univer-exchange-import` staticlib.
//!
//! Run with an unpacked release archive:
//!   UNIVER_EXCHANGE_IMPORT_LIB_DIR=/path/to/unpacked cargo run --example smoke -- [file]

#[cfg(univer_import_linked)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use std::env;
    use std::fs;
    use std::path::Path;
    use univer_exchange_import::{ABI_VERSION, ImportOptions, abi_version, import_bytes};

    let abi = abi_version();
    assert_eq!(abi, ABI_VERSION, "unexpected C ABI version: {abi}");

    let (file_name, bytes) = match env::args().nth(1) {
        Some(path) => {
            let name = Path::new(&path)
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("input")
                .to_owned();
            (name, fs::read(&path)?)
        }
        None => ("smoke.csv".to_owned(), b"name,value\nalpha,42\n".to_vec()),
    };

    let options = ImportOptions::new().with_unit_id("smoke-unit");
    let output = import_bytes(&file_name, &bytes, &options)?;
    println!(
        "abi={abi} file={file_name} format={:?} snapshot_bytes={} metadata={} sheet_blocks={}",
        output.format(),
        output.snapshot_json().len(),
        output.metadata_len(),
        output.sheet_block_len(),
    );
    Ok(())
}

#[cfg(not(univer_import_linked))]
fn main() {
    eprintln!(
        "UNIVER_EXCHANGE_IMPORT_LIB_DIR is not set; compiled in unlinked mode. \
         Set UNIVER_EXCHANGE_IMPORT_LIB_DIR to an unpacked ABI v2 release archive and re-run."
    );
    std::process::exit(2);
}

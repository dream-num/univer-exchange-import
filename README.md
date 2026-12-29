# univer-exchange-import

Rust wrapper, C ABI v1 header, UWIR v1 binary frame decoder, and 6-platform precompiled `staticlib` release distribution for **Univer Office Import** (`xlsx`, `xls`, `csv`, `tsv`, `docx`, `doc`, `pptx`, `ppt`).

## License Boundary (Important)

- **Source code in this repository** (`src/`, `build.rs`, `include/`, `Cargo.toml`, docs): licensed under **Apache-2.0** ([`LICENSE`](./LICENSE)).
- **Precompiled static libraries distributed via GitHub Releases** (`libuniver_exchange_import_ffi.a`, `univer_exchange_import_ffi.lib`, release archives): **proprietary closed-source binaries**, **NOT** covered by Apache-2.0. See [`LICENSE-BINARY`](./LICENSE-BINARY) for binary usage and redistribution terms.

## Supported Platforms (GitHub Releases)

Each release tag `vX.Y.Z` ships 6 precompiled `staticlib` targets plus `SHA256SUMS` and `univer_exchange_import.h`:

| OS | Arch | Rust Target | Baseline |
| --- | --- | --- | --- |
| Linux | x64 | `x86_64-unknown-linux-gnu` | glibc 2.35 (`ubuntu-22.04`), 3-symbol export whitelist |
| Linux | ARM64 | `aarch64-unknown-linux-gnu` | glibc 2.35 (`ubuntu-22.04`), 3-symbol export whitelist |
| macOS | ARM64 | `aarch64-apple-darwin` | macOS 13.0+, 3-symbol export whitelist |
| macOS | x64 | `x86_64-apple-darwin` | macOS 13.0+, 3-symbol export whitelist |
| Windows | x64 | `x86_64-pc-windows-msvc` | MSVC `+crt-static` |
| Windows | ARM64 | `aarch64-pc-windows-msvc` | MSVC `+crt-static` |

## C ABI v1 Surface

Only 3 symbols are exported (see [`include/univer_exchange_import.h`](./include/univer_exchange_import.h)):

- `uint32_t univer_import_abi_version(void)` — returns `1`.
- `UniverImportResult univer_import_bytes(...)` — imports raw Office bytes into a UWIR v1 little-endian binary frame.
- `void univer_import_free(UniverImportResult result)` — releases payload/error buffers returned by `univer_import_bytes`.

## Rust Usage

Set `UNIVER_EXCHANGE_IMPORT_LIB_DIR` to the unpacked release directory containing `libuniver_exchange_import_ffi.a` (Unix) or `univer_exchange_import_ffi.lib` (Windows MSVC) before building:

```rust
use univer_exchange_import::{abi_version, import_bytes};

assert_eq!(abi_version(), 1);
let output = import_bytes("sample.xlsx", &xlsx_bytes, None)?;
println!("format={:?}, snapshot_len={}", output.format, output.snapshot_json.len());
```

Without `UNIVER_EXCHANGE_IMPORT_LIB_DIR`, the crate compiles in decoder-only mode (`decode_uwir_v1`) so unit tests and protocol tooling work without downloading binaries.

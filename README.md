# univer-exchange-import

Safe Rust wrapper, C ABI v1 header, UWIR v1 binary frame decoder, and 6-platform precompiled `staticlib` release distribution for **Univer Office Import** (`xlsx`, `xlsm`, `xls`, `csv`, `tsv`, `docx`, `doc`, `pptx`, `ppt`).

## License Boundary (Important)

- **Source code in this repository** (`src/`, `build.rs`, `examples/`, `include/`, `Cargo.toml`, docs): licensed under **Apache-2.0** ([`LICENSE`](./LICENSE)).
- **Precompiled static libraries distributed via GitHub Releases** (`libuniver_exchange_import_ffi.a`, `univer_exchange_import_ffi.lib`, release archives): **proprietary closed-source binaries**, **NOT** covered by Apache-2.0. See [`LICENSE-BINARY`](./LICENSE-BINARY) for binary usage and redistribution terms.

## Supported Platforms (GitHub Releases)

Each release tag `vX.Y.Z` ships 6 precompiled `staticlib` archives plus `univer_exchange_import.h` and `SHA256SUMS`:

| Platform ID | Rust Target | Archive | Compatibility Baseline | Static Library File |
| --- | --- | --- | --- | --- |
| `linux-x86_64` | `x86_64-unknown-linux-gnu` | `univer-exchange-import-vX.Y.Z-linux-x86_64.tar.xz` | glibc 2.35 (`ubuntu-22.04`), 3-symbol export whitelist | `libuniver_exchange_import_ffi.a` |
| `linux-aarch64` | `aarch64-unknown-linux-gnu` | `univer-exchange-import-vX.Y.Z-linux-aarch64.tar.xz` | glibc 2.35 (`ubuntu-22.04`), 3-symbol export whitelist | `libuniver_exchange_import_ffi.a` |
| `macos-aarch64` | `aarch64-apple-darwin` | `univer-exchange-import-vX.Y.Z-macos-aarch64.tar.xz` | macOS 13.0+, symbol-isolated staticlib | `libuniver_exchange_import_ffi.a` |
| `macos-x86_64` | `x86_64-apple-darwin` | `univer-exchange-import-vX.Y.Z-macos-x86_64.tar.xz` | macOS 13.0+, symbol-isolated staticlib | `libuniver_exchange_import_ffi.a` |
| `windows-x86_64` | `x86_64-pc-windows-msvc` | `univer-exchange-import-vX.Y.Z-windows-x86_64.zip` | MSVC `+crt-static` | `univer_exchange_import_ffi.lib` |
| `windows-aarch64` | `aarch64-pc-windows-msvc` | `univer-exchange-import-vX.Y.Z-windows-aarch64.zip` | MSVC `+crt-static` | `univer_exchange_import_ffi.lib` |

Unpacking any release archive yields a flat directory ready to pass directly as `UNIVER_EXCHANGE_IMPORT_LIB_DIR`:

```text
<unpacked-dir>/
├── libuniver_exchange_import_ffi.a   # (or univer_exchange_import_ffi.lib on Windows)
├── include/univer_exchange_import.h
└── manifest.json
```

## Integration Guide (Rust / Cargo)

### 1. Add the Wrapper Dependency

Pin to a specific release commit or tag (the crate is currently `publish = false`):

```toml
[dependencies]
univer-exchange-import = { git = "https://github.com/dream-num/univer-exchange-import.git", rev = "<commit-sha>" }
```

If your workspace enforces `cargo-deny` (`unknown-git = "deny"`), allow this repository explicitly in `deny.toml`:

```toml
[sources]
allow-git = ["https://github.com/dream-num/univer-exchange-import"]
```

### 2. Download, Verify SHA-256, and Cache the Precompiled Staticlib

Do **not** commit binary archives to Git or fetch them unchecked inside `build.rs`. Pin the release version and 6 platform SHA-256 digests from the release's `SHA256SUMS` in a build/setup script, verify the archive before unpacking, and export `UNIVER_EXCHANGE_IMPORT_LIB_DIR` to Cargo:

```bash
VERSION="1.7.0"
PLATFORM="macos-aarch64"   # or linux-x86_64 / linux-aarch64 / macos-x86_64 / windows-x86_64 / windows-aarch64
ARCHIVE="univer-exchange-import-v${VERSION}-${PLATFORM}.tar.xz"
DEST="${HOME}/.cache/univer-exchange-import/v${VERSION}/${PLATFORM}"

mkdir -p "${DEST}"
curl -fsSL "https://github.com/dream-num/univer-exchange-import/releases/download/v${VERSION}/${ARCHIVE}" -o "/tmp/${ARCHIVE}"
curl -fsSL "https://github.com/dream-num/univer-exchange-import/releases/download/v${VERSION}/SHA256SUMS" -o /tmp/SHA256SUMS
grep "  ${ARCHIVE}$" /tmp/SHA256SUMS | (cd /tmp && shasum -a 256 -c -)
tar -xJf "/tmp/${ARCHIVE}" -C "${DEST}"

export UNIVER_EXCHANGE_IMPORT_LIB_DIR="${DEST}"
```

### 3. Platform Linking Requirements

`build.rs` automatically emits the required system libraries when `UNIVER_EXCHANGE_IMPORT_LIB_DIR` is set:

| Target OS | Emitted by `build.rs` | Host Build Requirement |
| --- | --- | --- |
| **macOS** (`apple-darwin`) | `bz2`, `lzma` (Apple system dylibs) | macOS 13.0+ deployment target (`MACOSX_DEPLOYMENT_TARGET=13.0`) |
| **Linux** (`unknown-linux-gnu`) | `pthread`, `dl`, `m` | glibc 2.35+ (e.g. Ubuntu 22.04+) |
| **Windows** (`pc-windows-msvc`) | `ws2_32`, `userenv`, `bcrypt`, `ntdll` | **Must** build with `-C target-feature=+crt-static` (static MSVC CRT) |

Without `UNIVER_EXCHANGE_IMPORT_LIB_DIR`, the crate compiles in decoder-only mode (`decode_uwir_v1`) so unit tests and tooling work without downloading binaries.

### 4. Call the Safe Rust API

```rust
use univer_exchange_import::{ABI_VERSION, abi_version, import_bytes};

assert_eq!(abi_version(), ABI_VERSION);

let opts = r#"{"unitId":"workbook-1"}"#;
let output = import_bytes("report.xlsx", &xlsx_bytes, Some(opts))?;

// `output.format`: ImportFormat (Xlsx, Xls, Csv, Tsv, Docx, Doc, Pptx, Ppt)
// `output.snapshot_json`: UTF-8 Univer snapshot JSON
// `output.metadata`: Vec<MetadataBuffer> (sidecar binary metadata buffers)
// `output.sheet_blocks`: Vec<SheetBlock> (chunked spreadsheet block buffers)
println!(
    "format={:?}, snapshot_bytes={}, metadata={}, sheet_blocks={}",
    output.format,
    output.snapshot_json.len(),
    output.metadata.len(),
    output.sheet_blocks.len(),
);
```

Try it end-to-end with the bundled smoke example:

```bash
UNIVER_EXCHANGE_IMPORT_LIB_DIR="${DEST}" cargo run --example smoke -- /path/to/sample.xlsx
# Or omit the file argument to run a built-in CSV smoke import:
UNIVER_EXCHANGE_IMPORT_LIB_DIR="${DEST}" cargo run --example smoke
```

## `options_json` & Error Contract

`options_json` is an optional UTF-8 JSON object (unknown fields are ignored for forward compatibility across ABI v1):

| Field (camelCase) | Type | Description |
| --- | --- | --- |
| `format` | `"xlsx" \| "xls" \| "csv" \| "tsv" \| "docx" \| "doc" \| "pptx" \| "ppt"` | Override format detection (defaults to file extension; `.xlsm` maps to `xlsx`). |
| `unitId` | `string` | Requested Univer workbook/document/presentation unit ID. |
| `docxCompatibilityMode` | `"traditional" \| "modern"` | DOCX layout compatibility mode (defaults to `"traditional"`). |
| `minSheetRowCount` | `number` | Minimum row count for imported spreadsheet sheets. |
| `minSheetColumnCount` | `number` | Minimum column count for imported spreadsheet sheets. |
| `maxFileBytes` | `number` | Optional upper limit on input file size in bytes. |

Failures return `Err(ImportError::Ffi { status, error_json })`, where `error_json` has the shape `{"code":"...","message":"..."}` and `status` maps directly to the C ABI status codes:

| Code | `ImportStatus` | Meaning |
| ---: | --- | --- |
| `0` | _(Ok)_ | Success; payload holds a UWIR v1 binary frame. |
| `1` | `UnsupportedFormat` | Extension/container format is not supported. |
| `2` | `CorruptFile` | Malformed ZIP/OLE2/XML/Office container. |
| `3` | `FileTooLarge` | Input exceeds configured `maxFileBytes`. |
| `4` | `OutOfMemory` | Allocation failure during import. |
| `5` | `ImportFailed` | General conversion/import error. |
| `6` | `InvalidArg` | Invalid UTF-8 filename, options JSON, or null/length argument. |
| `7` | `Panic` | Caught internal panic at the FFI boundary (`catch_unwind`). |

## C ABI v1 Surface (Non-Rust Consumers)

The public C ABI surface consists of 3 entry symbols (see [`include/univer_exchange_import.h`](./include/univer_exchange_import.h)). Symbol isolation per platform:
- **Linux**: only the 3 C ABI symbols are globally exported (`ld -r` + symbol whitelist).
- **macOS**: intra-object symbols are localized and cross-object internal symbols are namespace-isolated under `___univer_ffi_*` (consumers linking with `-Wl,-no_exported_symbols` or an export list expose no internal symbols).
- **Windows**: `rust_eh_personality` is isolated to prevent Rust host linker collisions (other internal C dependency symbols are not prefixed).

- `uint32_t univer_import_abi_version(void)` — returns `1`.
- `UniverImportResult univer_import_bytes(...)` — imports raw Office bytes into a UWIR v1 little-endian binary frame.
- `void univer_import_free(UniverImportResult result)` — releases payload/error buffers returned by `univer_import_bytes`.

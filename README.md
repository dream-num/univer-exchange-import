# univer-exchange-import

Zero-dependency safe Rust wrapper, C ABI v2 header, and 6-platform precompiled `staticlib` release distribution for **Univer Office Import** (`xlsx`, `xlsm`, `xls`, `csv`, `tsv`, `docx`, `doc`, `pptx`, `ppt`).

## License Boundary (Important)

- **Source code in this repository** (`src/`, `build.rs`, `examples/`, `include/`, `Cargo.toml`, docs): licensed under **Apache-2.0** ([`LICENSE`](./LICENSE)).
- **Precompiled static libraries distributed via GitHub Releases** (`libuniver_exchange_import_ffi.a`, `univer_exchange_import_ffi.lib`, release archives): **proprietary closed-source binaries**, **NOT** covered by Apache-2.0. See [`LICENSE-BINARY`](./LICENSE-BINARY) for binary usage and redistribution terms.

## Supported Platforms (GitHub Releases)

Each ABI v2 release tag `vX.Y.Z` ships 6 precompiled `staticlib` archives plus `univer_exchange_import.h` and `SHA256SUMS`:

| Platform ID | Rust Target | Archive | Compatibility Baseline | Static Library File |
| --- | --- | --- | --- | --- |
| `linux-x86_64` | `x86_64-unknown-linux-gnu` | `univer-exchange-import-vX.Y.Z-linux-x86_64.tar.xz` | glibc 2.35 (`ubuntu-22.04`), 11-symbol export whitelist | `libuniver_exchange_import_ffi.a` |
| `linux-aarch64` | `aarch64-unknown-linux-gnu` | `univer-exchange-import-vX.Y.Z-linux-aarch64.tar.xz` | glibc 2.35 (`ubuntu-22.04`), 11-symbol export whitelist | `libuniver_exchange_import_ffi.a` |
| `macos-aarch64` | `aarch64-apple-darwin` | `univer-exchange-import-vX.Y.Z-macos-aarch64.tar.xz` | macOS 13.0+, 11-symbol export whitelist | `libuniver_exchange_import_ffi.a` |
| `macos-x86_64` | `x86_64-apple-darwin` | `univer-exchange-import-vX.Y.Z-macos-x86_64.tar.xz` | macOS 13.0+, 11-symbol export whitelist | `libuniver_exchange_import_ffi.a` |
| `windows-x86_64` | `x86_64-pc-windows-msvc` | `univer-exchange-import-vX.Y.Z-windows-x86_64.zip` | MSVC `+crt-static` | `univer_exchange_import_ffi.lib` |
| `windows-aarch64` | `aarch64-pc-windows-msvc` | `univer-exchange-import-vX.Y.Z-windows-aarch64.zip` | MSVC `+crt-static` | `univer_exchange_import_ffi.lib` |

Unpacking any release archive yields a flat directory ready to pass directly as `UNIVER_EXCHANGE_IMPORT_LIB_DIR`:

```text
<unpacked-dir>/
├── libuniver_exchange_import_ffi.a   # (or univer_exchange_import_ffi.lib on Windows)
├── include/univer_exchange_import.h
└── manifest.json
```

> **ABI Compatibility**: This wrapper targets **C ABI v2** (`ABI_VERSION = 2`) and must be paired with an ABI v2 release archive (`manifest.json` `"abiVersion": 2`). `import_bytes` checks `abi_version() == ABI_VERSION` before invoking the native import entrypoint.

## Integration Guide (Rust / Cargo)

### 1. Add the Wrapper Dependency

Pin to a specific ABI v2 release tag or commit (the crate is currently `publish = false`):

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
VERSION="<abi-v2-release-version>"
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

Without `UNIVER_EXCHANGE_IMPORT_LIB_DIR`, the crate compiles in unlinked mode exposing all typed option, error, view, and owned data types (`ImportOptions`, `ImportError`, `MetadataView`, `SheetBlockView`, `OwnedImportOutput`) so downstream unit tests compile without downloading binaries.

### 4. Call the Safe Rust API (Zero-Copy `ImportOutput`)

```rust
use univer_exchange_import::{ABI_VERSION, ImportOptions, abi_version, import_bytes};

assert_eq!(abi_version(), ABI_VERSION);

let options = ImportOptions::new()
    .with_unit_id("workbook-1")
    .with_max_file_bytes(50 * 1024 * 1024);

let output = import_bytes("report.xlsx", &xlsx_bytes, &options)?;

// Borrowed zero-copy accessors backed by the opaque native handle:
println!(
    "format={:?}, snapshot_bytes={}, metadata={}, sheet_blocks={}",
    output.format(),
    output.snapshot_json().len(),
    output.metadata_len(),
    output.sheet_block_len(),
);

for block in output.sheet_blocks_iter() {
    println!("block id={} rows={}..{} bytes={}", block.id, block.start_row, block.end_row, block.data.len());
}

// Or copy into an independent owned struct if you need to drop the native handle immediately:
let owned = output.to_owned_output();
```

Try it end-to-end with the bundled smoke example:

```bash
UNIVER_EXCHANGE_IMPORT_LIB_DIR="${DEST}" cargo run --example smoke -- /path/to/sample.xlsx
# Or omit the file argument to run a built-in CSV smoke import:
UNIVER_EXCHANGE_IMPORT_LIB_DIR="${DEST}" cargo run --example smoke
```

## Options & Error Contract

In Rust, configure options via the strongly-typed `ImportOptions` builder. Across the C ABI v2 boundary, `options_json` is an optional **strict** UTF-8 JSON object (`additionalProperties: false` — unknown fields fail closed with `UNIVER_IMPORT_STATUS_INVALID_ARG`, while unset fields are omitted):

| Field (camelCase) | Type | Description |
| --- | --- | --- |
| `format` | `"xlsx" \| "xls" \| "csv" \| "tsv" \| "docx" \| "doc" \| "pptx" \| "ppt"` | Override format detection (defaults to file extension; `.xlsm` maps to `xlsx`). |
| `unitId` | `string` | Requested non-blank Univer workbook/document/presentation unit ID. |
| `docxCompatibilityMode` | `"traditional" \| "modern"` | DOCX layout compatibility mode (defaults to `"traditional"`). |
| `minSheetRowCount` | `number` | Minimum row count for imported spreadsheet sheets. |
| `minSheetColumnCount` | `number` | Minimum column count for imported spreadsheet sheets. |
| `maxFileBytes` | `number` | Upper limit on input file size in bytes (`0` rejects any non-empty input). |

Failures return `Err(ImportError::Ffi { status, message })`, where `message` is a plain UTF-8 diagnostic string (no JSON wrapper) and `status` maps directly to the C ABI status codes:

| Code | `ImportStatus` | Meaning |
| ---: | --- | --- |
| `0` | _(Ok)_ | Success; opaque `UniverImportResult *` exposes zero-copy views. |
| `1` | `UnsupportedFormat` | Extension/container format is not supported. |
| `2` | `CorruptFile` | Malformed ZIP/OLE2/XML/Office container. |
| `3` | `FileTooLarge` | Input exceeds configured `maxFileBytes`. |
| `4` | `OutOfMemory` | Checked allocation failure during import. |
| `5` | `ImportFailed` | General conversion/import error. |
| `6` | `InvalidArg` | Invalid UTF-8, unknown/malformed options JSON, or invalid pointer/length argument. |
| `7` | `Panic` | Caught internal panic at the FFI boundary (`catch_unwind`). |

## C ABI v2 Surface (Non-Rust Consumers)

Exactly 11 symbols are exported (see [`include/univer_exchange_import.h`](./include/univer_exchange_import.h)):

- `uint32_t univer_import_abi_version(void)` — returns `2`.
- `int32_t univer_import_bytes(...)` — imports raw Office bytes into an immutable opaque `UniverImportResult *` handle.
- `int32_t univer_import_result_status(const UniverImportResult *)` — returns `UNIVER_IMPORT_STATUS_*`.
- `int32_t univer_import_result_error_message(const UniverImportResult *, UniverBytesView *)` — borrows plain UTF-8 error text (NOT NUL-terminated).
- `int32_t univer_import_result_format(const UniverImportResult *, uint32_t *)` — writes `UNIVER_IMPORT_FORMAT_*`.
- `int32_t univer_import_result_snapshot_json(const UniverImportResult *, UniverBytesView *)` — borrows UTF-8 Univer snapshot JSON.
- `size_t univer_import_result_metadata_count(const UniverImportResult *)` / `int32_t univer_import_result_metadata_at(...)` — borrows sidecar binary metadata views.
- `size_t univer_import_result_sheet_block_count(const UniverImportResult *)` / `int32_t univer_import_result_sheet_block_at(...)` — borrows chunked spreadsheet block views.
- `void univer_import_result_free(UniverImportResult *)` — releases the opaque handle (`NULL` safe).

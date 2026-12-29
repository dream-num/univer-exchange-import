//! Safe Rust wrapper and UWIR v1 binary frame decoder for the Univer Office Import C ABI staticlib.
//!
//! This wrapper crate is licensed under Apache-2.0. The precompiled closed-source static libraries
//! distributed via GitHub Releases are governed separately by `LICENSE-BINARY`.

use std::fmt;

pub const ABI_VERSION: u32 = 1;
pub const UWIR_MAGIC: &[u8; 4] = b"UWIR";
pub const UWIR_VERSION: u32 = 1;

pub const STATUS_OK: i32 = 0;
pub const STATUS_UNSUPPORTED_FORMAT: i32 = 1;
pub const STATUS_CORRUPT_FILE: i32 = 2;
pub const STATUS_FILE_TOO_LARGE: i32 = 3;
pub const STATUS_OUT_OF_MEMORY: i32 = 4;
pub const STATUS_IMPORT_FAILED: i32 = 5;
pub const STATUS_INVALID_ARG: i32 = 6;
pub const STATUS_PANIC: i32 = 7;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum ImportFormat {
    Xlsx = 0,
    Xls = 1,
    Csv = 2,
    Tsv = 3,
    Docx = 4,
    Doc = 5,
    Pptx = 6,
    Ppt = 7,
}

impl ImportFormat {
    pub fn from_code(code: u32) -> Result<Self, DecodeError> {
        match code {
            0 => Ok(Self::Xlsx),
            1 => Ok(Self::Xls),
            2 => Ok(Self::Csv),
            3 => Ok(Self::Tsv),
            4 => Ok(Self::Docx),
            5 => Ok(Self::Doc),
            6 => Ok(Self::Pptx),
            7 => Ok(Self::Ppt),
            other => Err(DecodeError::InvalidFormatCode(other)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportStatus {
    UnsupportedFormat,
    CorruptFile,
    FileTooLarge,
    OutOfMemory,
    ImportFailed,
    InvalidArg,
    Panic,
    Unknown(i32),
}

impl ImportStatus {
    pub fn from_code(status: i32) -> Self {
        match status {
            STATUS_UNSUPPORTED_FORMAT => Self::UnsupportedFormat,
            STATUS_CORRUPT_FILE => Self::CorruptFile,
            STATUS_FILE_TOO_LARGE => Self::FileTooLarge,
            STATUS_OUT_OF_MEMORY => Self::OutOfMemory,
            STATUS_IMPORT_FAILED => Self::ImportFailed,
            STATUS_INVALID_ARG => Self::InvalidArg,
            STATUS_PANIC => Self::Panic,
            other => Self::Unknown(other),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    Truncated { field: &'static str },
    InvalidMagic([u8; 4]),
    UnsupportedVersion(u32),
    InvalidFormatCode(u32),
    InvalidHasOwner(u8),
    InvalidUtf8 { field: &'static str },
    LengthOverflow { field: &'static str },
    TrailingBytes(usize),
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Truncated { field } => write!(f, "UWIR v1 frame truncated while reading {field}"),
            Self::InvalidMagic(m) => write!(f, "invalid UWIR magic: {m:?}"),
            Self::UnsupportedVersion(v) => write!(f, "unsupported UWIR version: {v}"),
            Self::InvalidFormatCode(c) => write!(f, "invalid UWIR format code: {c}"),
            Self::InvalidHasOwner(v) => write!(f, "invalid UWIR has_owner flag: {v}"),
            Self::InvalidUtf8 { field } => write!(f, "invalid UTF-8 in UWIR field {field}"),
            Self::LengthOverflow { field } => write!(f, "length overflow in UWIR field {field}"),
            Self::TrailingBytes(n) => write!(f, "unexpected {n} trailing bytes in UWIR v1 frame"),
        }
    }
}

impl std::error::Error for DecodeError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportError {
    Ffi {
        status: ImportStatus,
        error_json: String,
    },
    Decode(DecodeError),
}

impl fmt::Display for ImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ffi { status, error_json } => {
                write!(f, "univer import failed ({status:?}): {error_json}")
            }
            Self::Decode(err) => write!(f, "failed to decode UWIR v1 output: {err}"),
        }
    }
}

impl std::error::Error for ImportError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetadataBuffer {
    pub kind: String,
    pub owner_id: Option<String>,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SheetBlock {
    pub id: String,
    pub start_row: i32,
    pub end_row: i32,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedWireOutput {
    pub format: ImportFormat,
    pub snapshot_json: String,
    pub metadata: Vec<MetadataBuffer>,
    pub sheet_blocks: Vec<SheetBlock>,
}

struct Cursor<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    fn take(&mut self, n: usize, field: &'static str) -> Result<&'a [u8], DecodeError> {
        let end = self
            .pos
            .checked_add(n)
            .ok_or(DecodeError::LengthOverflow { field })?;
        if end > self.bytes.len() {
            return Err(DecodeError::Truncated { field });
        }
        let slice = &self.bytes[self.pos..end];
        self.pos = end;
        Ok(slice)
    }

    fn read_u8(&mut self, field: &'static str) -> Result<u8, DecodeError> {
        Ok(self.take(1, field)?[0])
    }

    fn read_u32(&mut self, field: &'static str) -> Result<u32, DecodeError> {
        let raw: [u8; 4] = self.take(4, field)?.try_into().unwrap();
        Ok(u32::from_le_bytes(raw))
    }

    fn read_i32(&mut self, field: &'static str) -> Result<i32, DecodeError> {
        let raw: [u8; 4] = self.take(4, field)?.try_into().unwrap();
        Ok(i32::from_le_bytes(raw))
    }

    fn read_u64_usize(&mut self, field: &'static str) -> Result<usize, DecodeError> {
        let raw: [u8; 8] = self.take(8, field)?.try_into().unwrap();
        usize::try_from(u64::from_le_bytes(raw)).map_err(|_| DecodeError::LengthOverflow { field })
    }

    fn read_string_u32(&mut self, field: &'static str) -> Result<String, DecodeError> {
        let len = usize::try_from(self.read_u32(field)?)
            .map_err(|_| DecodeError::LengthOverflow { field })?;
        let raw = self.take(len, field)?;
        std::str::from_utf8(raw)
            .map(str::to_owned)
            .map_err(|_| DecodeError::InvalidUtf8 { field })
    }
}

/// Decodes a UWIR v1 little-endian binary frame returned by `univer_import_bytes`.
pub fn decode_uwir_v1(frame: &[u8]) -> Result<DecodedWireOutput, DecodeError> {
    let mut cur = Cursor::new(frame);

    let magic: [u8; 4] = cur.take(4, "magic")?.try_into().unwrap();
    if &magic != UWIR_MAGIC {
        return Err(DecodeError::InvalidMagic(magic));
    }

    let version = cur.read_u32("version")?;
    if version != UWIR_VERSION {
        return Err(DecodeError::UnsupportedVersion(version));
    }

    let format = ImportFormat::from_code(cur.read_u32("format")?)?;

    let snapshot_len = cur.read_u64_usize("snapshot_json_len")?;
    let snapshot_raw = cur.take(snapshot_len, "snapshot_json")?;
    let snapshot_json = std::str::from_utf8(snapshot_raw)
        .map(str::to_owned)
        .map_err(|_| DecodeError::InvalidUtf8 {
            field: "snapshot_json",
        })?;

    let metadata_count = cur.read_u32("metadata_count")? as usize;
    let mut metadata = Vec::with_capacity(metadata_count.min(1024));
    for _ in 0..metadata_count {
        let kind = cur.read_string_u32("metadata.kind")?;
        let has_owner = cur.read_u8("metadata.has_owner")?;
        let owner_id = match has_owner {
            0 => None,
            1 => Some(cur.read_string_u32("metadata.owner_id")?),
            other => return Err(DecodeError::InvalidHasOwner(other)),
        };
        let data_len = cur.read_u64_usize("metadata.data_len")?;
        let data = cur.take(data_len, "metadata.data")?.to_vec();
        metadata.push(MetadataBuffer {
            kind,
            owner_id,
            data,
        });
    }

    let sheet_block_count = cur.read_u32("sheet_block_count")? as usize;
    let mut sheet_blocks = Vec::with_capacity(sheet_block_count.min(1024));
    for _ in 0..sheet_block_count {
        let id = cur.read_string_u32("sheet_block.id")?;
        let start_row = cur.read_i32("sheet_block.start_row")?;
        let end_row = cur.read_i32("sheet_block.end_row")?;
        let data_len = cur.read_u64_usize("sheet_block.data_len")?;
        let data = cur.take(data_len, "sheet_block.data")?.to_vec();
        sheet_blocks.push(SheetBlock {
            id,
            start_row,
            end_row,
            data,
        });
    }

    let remaining = frame.len() - cur.pos;
    if remaining != 0 {
        return Err(DecodeError::TrailingBytes(remaining));
    }

    Ok(DecodedWireOutput {
        format,
        snapshot_json,
        metadata,
        sheet_blocks,
    })
}

#[cfg(univer_import_linked)]
mod ffi {
    use super::*;

    #[repr(C)]
    pub struct UniverImportResult {
        pub status: i32,
        pub payload_ptr: *mut u8,
        pub payload_len: usize,
        pub error_ptr: *mut u8,
        pub error_len: usize,
    }

    unsafe extern "C" {
        pub fn univer_import_abi_version() -> u32;
        pub fn univer_import_bytes(
            file_name_ptr: *const u8,
            file_name_len: usize,
            data_ptr: *const u8,
            data_len: usize,
            options_ptr: *const u8,
            options_len: usize,
        ) -> UniverImportResult;
        pub fn univer_import_free(result: UniverImportResult);
    }

    struct ResultGuard(UniverImportResult);

    impl Drop for ResultGuard {
        fn drop(&mut self) {
            unsafe {
                univer_import_free(UniverImportResult {
                    status: self.0.status,
                    payload_ptr: self.0.payload_ptr,
                    payload_len: self.0.payload_len,
                    error_ptr: self.0.error_ptr,
                    error_len: self.0.error_len,
                });
            }
        }
    }

    /// Returns the C ABI version reported by the linked precompiled staticlib.
    pub fn abi_version() -> u32 {
        unsafe { univer_import_abi_version() }
    }

    /// Imports an Office document from raw bytes using the linked precompiled staticlib.
    pub fn import_bytes(
        file_name: &str,
        data: &[u8],
        options_json: Option<&str>,
    ) -> Result<DecodedWireOutput, ImportError> {
        let name_bytes = file_name.as_bytes();
        let (opt_ptr, opt_len) = match options_json {
            Some(s) if !s.is_empty() => (s.as_bytes().as_ptr(), s.len()),
            _ => (std::ptr::null(), 0),
        };
        let (data_ptr, data_len) = if data.is_empty() {
            (std::ptr::null(), 0)
        } else {
            (data.as_ptr(), data.len())
        };

        let raw = unsafe {
            univer_import_bytes(
                name_bytes.as_ptr(),
                name_bytes.len(),
                data_ptr,
                data_len,
                opt_ptr,
                opt_len,
            )
        };
        let guard = ResultGuard(raw);

        if guard.0.status == STATUS_OK {
            let payload = if guard.0.payload_ptr.is_null() || guard.0.payload_len == 0 {
                &[]
            } else {
                unsafe { std::slice::from_raw_parts(guard.0.payload_ptr, guard.0.payload_len) }
            };
            decode_uwir_v1(payload).map_err(ImportError::Decode)
        } else {
            let err_bytes = if guard.0.error_ptr.is_null() || guard.0.error_len == 0 {
                &[]
            } else {
                unsafe { std::slice::from_raw_parts(guard.0.error_ptr, guard.0.error_len) }
            };
            let error_json = String::from_utf8_lossy(err_bytes).into_owned();
            Err(ImportError::Ffi {
                status: ImportStatus::from_code(guard.0.status),
                error_json,
            })
        }
    }
}

#[cfg(univer_import_linked)]
pub use ffi::{abi_version, import_bytes};

#[cfg(test)]
mod tests {
    use super::*;

    fn encode_test_frame(
        format: u32,
        snapshot_json: &str,
        metadata: &[(&str, Option<&str>, &[u8])],
        sheet_blocks: &[(&str, i32, i32, &[u8])],
    ) -> Vec<u8> {
        let mut buf = Vec::new();
        buf.extend_from_slice(UWIR_MAGIC);
        buf.extend_from_slice(&UWIR_VERSION.to_le_bytes());
        buf.extend_from_slice(&format.to_le_bytes());
        buf.extend_from_slice(&(snapshot_json.len() as u64).to_le_bytes());
        buf.extend_from_slice(snapshot_json.as_bytes());

        buf.extend_from_slice(&(metadata.len() as u32).to_le_bytes());
        for (kind, owner, data) in metadata {
            buf.extend_from_slice(&(kind.len() as u32).to_le_bytes());
            buf.extend_from_slice(kind.as_bytes());
            match owner {
                Some(id) => {
                    buf.push(1);
                    buf.extend_from_slice(&(id.len() as u32).to_le_bytes());
                    buf.extend_from_slice(id.as_bytes());
                }
                None => buf.push(0),
            }
            buf.extend_from_slice(&(data.len() as u64).to_le_bytes());
            buf.extend_from_slice(data);
        }

        buf.extend_from_slice(&(sheet_blocks.len() as u32).to_le_bytes());
        for (id, start_row, end_row, data) in sheet_blocks {
            buf.extend_from_slice(&(id.len() as u32).to_le_bytes());
            buf.extend_from_slice(id.as_bytes());
            buf.extend_from_slice(&start_row.to_le_bytes());
            buf.extend_from_slice(&end_row.to_le_bytes());
            buf.extend_from_slice(&(data.len() as u64).to_le_bytes());
            buf.extend_from_slice(data);
        }
        buf
    }

    #[test]
    fn round_trip_uwir_v1_with_owner_and_sheet_blocks() {
        let frame = encode_test_frame(
            ImportFormat::Xlsx as u32,
            r#"{"id":"u1"}"#,
            &[
                ("workbook", None, b"meta-a"),
                ("sheet", Some("s1"), b"meta-b"),
            ],
            &[("blk-0", -1, 100, b"cells")],
        );
        let decoded = decode_uwir_v1(&frame).expect("valid UWIR v1 frame");
        assert_eq!(decoded.format, ImportFormat::Xlsx);
        assert_eq!(decoded.snapshot_json, r#"{"id":"u1"}"#);
        assert_eq!(decoded.metadata.len(), 2);
        assert_eq!(decoded.metadata[0].owner_id, None);
        assert_eq!(decoded.metadata[1].owner_id.as_deref(), Some("s1"));
        assert_eq!(decoded.sheet_blocks.len(), 1);
        assert_eq!(decoded.sheet_blocks[0].start_row, -1);
        assert_eq!(decoded.sheet_blocks[0].end_row, 100);
        assert_eq!(decoded.sheet_blocks[0].data, b"cells");
    }

    #[test]
    fn rejects_invalid_magic_and_trailing_bytes() {
        let mut frame = encode_test_frame(ImportFormat::Csv as u32, "{}", &[], &[]);
        frame.push(0xFF);
        assert_eq!(decode_uwir_v1(&frame), Err(DecodeError::TrailingBytes(1)));

        let bad = b"NOPE\x01\x00\x00\x00";
        assert_eq!(
            decode_uwir_v1(bad),
            Err(DecodeError::InvalidMagic(*b"NOPE"))
        );
    }

    #[test]
    fn rejects_invalid_has_owner_and_format() {
        let bad_fmt = encode_test_frame(99, "{}", &[], &[]);
        assert_eq!(
            decode_uwir_v1(&bad_fmt),
            Err(DecodeError::InvalidFormatCode(99))
        );

        let mut frame = encode_test_frame(0, "{}", &[("k", None, b"x")], &[]);
        // Locate has_owner byte: 4+4+4+8+2 + 4 + 4 + 1 = offset 31
        frame[31] = 2;
        assert_eq!(decode_uwir_v1(&frame), Err(DecodeError::InvalidHasOwner(2)));
    }
}

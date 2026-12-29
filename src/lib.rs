//! Safe, zero-dependency Rust wrapper for the Univer Office Import C ABI v2 staticlib.
//!
//! This wrapper crate is licensed under Apache-2.0. The precompiled closed-source static libraries
//! distributed via GitHub Releases are governed separately by `LICENSE-BINARY`.

use std::fmt;

pub const ABI_VERSION: u32 = 2;

pub const STATUS_OK: i32 = 0;
pub const STATUS_UNSUPPORTED_FORMAT: i32 = 1;
pub const STATUS_CORRUPT_FILE: i32 = 2;
pub const STATUS_FILE_TOO_LARGE: i32 = 3;
pub const STATUS_OUT_OF_MEMORY: i32 = 4;
pub const STATUS_IMPORT_FAILED: i32 = 5;
pub const STATUS_INVALID_ARG: i32 = 6;
pub const STATUS_PANIC: i32 = 7;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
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
    pub fn from_code(code: u32) -> Result<Self, ImportError> {
        match code {
            0 => Ok(Self::Xlsx),
            1 => Ok(Self::Xls),
            2 => Ok(Self::Csv),
            3 => Ok(Self::Tsv),
            4 => Ok(Self::Docx),
            5 => Ok(Self::Doc),
            6 => Ok(Self::Pptx),
            7 => Ok(Self::Ppt),
            other => Err(ImportError::InvalidFormatCode(other)),
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Xlsx => "xlsx",
            Self::Xls => "xls",
            Self::Csv => "csv",
            Self::Tsv => "tsv",
            Self::Docx => "docx",
            Self::Doc => "doc",
            Self::Pptx => "pptx",
            Self::Ppt => "ppt",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum DocxCompatibilityMode {
    #[default]
    Traditional,
    Modern,
}

impl DocxCompatibilityMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Traditional => "traditional",
            Self::Modern => "modern",
        }
    }
}

/// Strongly-typed options passed to `import_bytes`.
///
/// Unset (`None`) fields are omitted during serialization so callers that do not use newly added
/// options remain compatible across minor staticlib builds, while setting an option unsupported by
/// an older staticlib fails closed with `ImportStatus::InvalidArg`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ImportOptions {
    format: Option<ImportFormat>,
    unit_id: Option<String>,
    docx_compatibility_mode: Option<DocxCompatibilityMode>,
    min_sheet_row_count: Option<usize>,
    min_sheet_column_count: Option<usize>,
    max_file_bytes: Option<usize>,
}

impl ImportOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_format(mut self, format: ImportFormat) -> Self {
        self.format = Some(format);
        self
    }

    pub fn with_unit_id(mut self, unit_id: impl Into<String>) -> Self {
        self.unit_id = Some(unit_id.into());
        self
    }

    pub fn with_docx_compatibility_mode(mut self, mode: DocxCompatibilityMode) -> Self {
        self.docx_compatibility_mode = Some(mode);
        self
    }

    pub fn with_min_sheet_row_count(mut self, rows: usize) -> Self {
        self.min_sheet_row_count = Some(rows);
        self
    }

    pub fn with_min_sheet_column_count(mut self, cols: usize) -> Self {
        self.min_sheet_column_count = Some(cols);
        self
    }

    pub fn with_max_file_bytes(mut self, max_bytes: usize) -> Self {
        self.max_file_bytes = Some(max_bytes);
        self
    }

    pub fn format(&self) -> Option<ImportFormat> {
        self.format
    }

    pub fn unit_id(&self) -> Option<&str> {
        self.unit_id.as_deref()
    }

    pub fn docx_compatibility_mode(&self) -> Option<DocxCompatibilityMode> {
        self.docx_compatibility_mode
    }

    pub fn min_sheet_row_count(&self) -> Option<usize> {
        self.min_sheet_row_count
    }

    pub fn min_sheet_column_count(&self) -> Option<usize> {
        self.min_sheet_column_count
    }

    pub fn max_file_bytes(&self) -> Option<usize> {
        self.max_file_bytes
    }

    /// Serializes configured options to a compact UTF-8 JSON object for C ABI v2.
    /// Returns an empty string when all fields are `None`.
    pub fn to_json_string(&self) -> String {
        let mut writer = JsonWriter::new();
        if let Some(format) = self.format {
            writer.write_str_field("format", format.as_str());
        }
        if let Some(unit_id) = self.unit_id.as_deref() {
            writer.write_str_field("unitId", unit_id);
        }
        if let Some(mode) = self.docx_compatibility_mode {
            writer.write_str_field("docxCompatibilityMode", mode.as_str());
        }
        if let Some(rows) = self.min_sheet_row_count {
            writer.write_usize_field("minSheetRowCount", rows);
        }
        if let Some(cols) = self.min_sheet_column_count {
            writer.write_usize_field("minSheetColumnCount", cols);
        }
        if let Some(max_bytes) = self.max_file_bytes {
            writer.write_usize_field("maxFileBytes", max_bytes);
        }
        writer.finish()
    }
}

struct JsonWriter {
    buf: String,
    has_fields: bool,
}

impl JsonWriter {
    fn new() -> Self {
        Self {
            buf: String::new(),
            has_fields: false,
        }
    }

    fn push_key(&mut self, key: &str) {
        if self.has_fields {
            self.buf.push(',');
        } else {
            self.buf.push('{');
            self.has_fields = true;
        }
        self.push_escaped_str(key);
        self.buf.push(':');
    }

    fn push_escaped_str(&mut self, s: &str) {
        self.buf.push('"');
        for ch in s.chars() {
            match ch {
                '"' => self.buf.push_str("\\\""),
                '\\' => self.buf.push_str("\\\\"),
                '\u{08}' => self.buf.push_str("\\b"),
                '\u{0C}' => self.buf.push_str("\\f"),
                '\n' => self.buf.push_str("\\n"),
                '\r' => self.buf.push_str("\\r"),
                '\t' => self.buf.push_str("\\t"),
                c if (c as u32) < 0x20 => {
                    use std::fmt::Write as _;
                    let _ = write!(self.buf, "\\u{:04x}", c as u32);
                }
                c => self.buf.push(c),
            }
        }
        self.buf.push('"');
    }

    fn write_str_field(&mut self, key: &str, value: &str) {
        self.push_key(key);
        self.push_escaped_str(value);
    }

    fn write_usize_field(&mut self, key: &str, value: usize) {
        use std::fmt::Write as _;
        self.push_key(key);
        let _ = write!(self.buf, "{value}");
    }

    fn finish(mut self) -> String {
        if self.has_fields {
            self.buf.push('}');
        }
        self.buf
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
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
#[non_exhaustive]
pub enum ImportError {
    Ffi {
        status: ImportStatus,
        message: String,
    },
    AbiVersionMismatch {
        expected: u32,
        actual: u32,
    },
    ProtocolViolation(&'static str),
    InvalidUtf8 {
        field: &'static str,
    },
    InvalidFormatCode(u32),
}

impl fmt::Display for ImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ffi { status, message } => {
                write!(f, "univer import failed ({status:?}): {message}")
            }
            Self::AbiVersionMismatch { expected, actual } => {
                write!(
                    f,
                    "univer import C ABI version mismatch: wrapper expects v{expected}, linked staticlib reports v{actual}"
                )
            }
            Self::ProtocolViolation(detail) => {
                write!(f, "univer import C ABI protocol violation: {detail}")
            }
            Self::InvalidUtf8 { field } => {
                write!(f, "invalid UTF-8 returned by staticlib in field {field}")
            }
            Self::InvalidFormatCode(code) => {
                write!(f, "invalid format code returned by staticlib: {code}")
            }
        }
    }
}

impl std::error::Error for ImportError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MetadataView<'a> {
    pub kind: &'a str,
    pub owner_id: Option<&'a str>,
    pub data: &'a [u8],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SheetBlockView<'a> {
    pub id: &'a str,
    pub start_row: i32,
    pub end_row: i32,
    pub data: &'a [u8],
}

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
pub struct OwnedImportOutput {
    pub format: ImportFormat,
    pub snapshot_json: String,
    pub metadata: Vec<MetadataBuffer>,
    pub sheet_blocks: Vec<SheetBlock>,
}

impl OwnedImportOutput {
    pub fn metadata_view(&self, index: usize) -> Option<MetadataView<'_>> {
        let item = self.metadata.get(index)?;
        Some(MetadataView {
            kind: item.kind.as_str(),
            owner_id: item.owner_id.as_deref(),
            data: item.data.as_slice(),
        })
    }

    pub fn sheet_block_view(&self, index: usize) -> Option<SheetBlockView<'_>> {
        let block = self.sheet_blocks.get(index)?;
        Some(SheetBlockView {
            id: block.id.as_str(),
            start_row: block.start_row,
            end_row: block.end_row,
            data: block.data.as_slice(),
        })
    }
}

#[cfg(univer_import_linked)]
mod ffi {
    use std::mem::MaybeUninit;
    use std::ptr::{self, NonNull};

    use super::*;

    #[repr(C)]
    pub struct UniverImportResult {
        _private: [u8; 0],
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct UniverBytesView {
        pub ptr: *const u8,
        pub len: usize,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct UniverMetadataView {
        pub kind: UniverBytesView,
        pub owner_id: UniverBytesView,
        pub data: UniverBytesView,
        pub has_owner_id: u8,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct UniverSheetBlockView {
        pub id: UniverBytesView,
        pub start_row: i32,
        pub end_row: i32,
        pub data: UniverBytesView,
    }

    unsafe extern "C" {
        pub fn univer_import_abi_version() -> u32;
        pub fn univer_import_bytes(
            file_name_ptr: *const u8,
            file_name_len: usize,
            data_ptr: *const u8,
            data_len: usize,
            options_json_ptr: *const u8,
            options_json_len: usize,
            out_result: *mut *mut UniverImportResult,
        ) -> i32;
        pub fn univer_import_result_status(result: *const UniverImportResult) -> i32;
        pub fn univer_import_result_error_message(
            result: *const UniverImportResult,
            out_msg: *mut UniverBytesView,
        ) -> i32;
        pub fn univer_import_result_format(
            result: *const UniverImportResult,
            out_format: *mut u32,
        ) -> i32;
        pub fn univer_import_result_snapshot_json(
            result: *const UniverImportResult,
            out_json: *mut UniverBytesView,
        ) -> i32;
        pub fn univer_import_result_metadata_count(result: *const UniverImportResult) -> usize;
        pub fn univer_import_result_metadata_at(
            result: *const UniverImportResult,
            index: usize,
            out_item: *mut UniverMetadataView,
        ) -> i32;
        pub fn univer_import_result_sheet_block_count(result: *const UniverImportResult) -> usize;
        pub fn univer_import_result_sheet_block_at(
            result: *const UniverImportResult,
            index: usize,
            out_block: *mut UniverSheetBlockView,
        ) -> i32;
        pub fn univer_import_result_free(result: *mut UniverImportResult);
    }

    fn slice_from_view<'a>(
        view: UniverBytesView,
        field: &'static str,
    ) -> Result<&'a [u8], ImportError> {
        if view.len == 0 {
            return Ok(&[]);
        }
        if view.ptr.is_null() {
            return Err(ImportError::ProtocolViolation(field));
        }
        if view.len > isize::MAX as usize {
            return Err(ImportError::ProtocolViolation(field));
        }
        Ok(unsafe { std::slice::from_raw_parts(view.ptr, view.len) })
    }

    fn str_from_view<'a>(
        view: UniverBytesView,
        field: &'static str,
    ) -> Result<&'a str, ImportError> {
        let bytes = slice_from_view(view, field)?;
        std::str::from_utf8(bytes).map_err(|_| ImportError::InvalidUtf8 { field })
    }

    struct RawHandleGuard(NonNull<UniverImportResult>);

    impl Drop for RawHandleGuard {
        fn drop(&mut self) {
            unsafe { univer_import_result_free(self.0.as_ptr()) };
        }
    }

    /// Zero-copy RAII handle owning an immutable C ABI v2 `UniverImportResult`.
    ///
    /// Borrows `snapshot_json`, `metadata`, and `sheet_blocks` directly from the staticlib buffer
    /// without intermediate copies. Dropping `ImportOutput` releases the underlying native handle.
    pub struct ImportOutput {
        handle: RawHandleGuard,
        format: ImportFormat,
        snapshot_view: UniverBytesView,
        metadata_len: usize,
        sheet_block_len: usize,
    }

    // Safety: the C ABI v2 header guarantees UniverImportResult is immutable once returned
    // and safe for concurrent read-only access across threads until univer_import_result_free().
    unsafe impl Send for ImportOutput {}
    unsafe impl Sync for ImportOutput {}

    impl fmt::Debug for ImportOutput {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("ImportOutput")
                .field("format", &self.format)
                .field("snapshot_json_len", &self.snapshot_view.len)
                .field("metadata_len", &self.metadata_len)
                .field("sheet_block_len", &self.sheet_block_len)
                .finish()
        }
    }

    impl ImportOutput {
        pub fn format(&self) -> ImportFormat {
            self.format
        }

        pub fn snapshot_json(&self) -> &str {
            let bytes = if self.snapshot_view.len == 0 {
                &[]
            } else {
                unsafe {
                    std::slice::from_raw_parts(self.snapshot_view.ptr, self.snapshot_view.len)
                }
            };
            std::str::from_utf8(bytes)
                .expect("snapshot_json validated at ImportOutput construction")
        }

        pub fn metadata_len(&self) -> usize {
            self.metadata_len
        }

        pub fn metadata(&self, index: usize) -> Option<MetadataView<'_>> {
            if index >= self.metadata_len {
                return None;
            }
            let mut raw = MaybeUninit::<UniverMetadataView>::uninit();
            let status = unsafe {
                univer_import_result_metadata_at(self.handle.0.as_ptr(), index, raw.as_mut_ptr())
            };
            if status != STATUS_OK {
                return None;
            }
            let raw = unsafe { raw.assume_init() };
            let kind = str_from_view(raw.kind, "metadata.kind").ok()?;
            let owner_id = if raw.has_owner_id != 0 {
                Some(str_from_view(raw.owner_id, "metadata.owner_id").ok()?)
            } else {
                None
            };
            let data = slice_from_view(raw.data, "metadata.data").ok()?;
            Some(MetadataView {
                kind,
                owner_id,
                data,
            })
        }

        pub fn metadata_iter(&self) -> impl ExactSizeIterator<Item = MetadataView<'_>> + '_ {
            (0..self.metadata_len).map(|i| {
                self.metadata(i)
                    .expect("metadata entry validated at ImportOutput construction")
            })
        }

        pub fn sheet_block_len(&self) -> usize {
            self.sheet_block_len
        }

        pub fn sheet_block(&self, index: usize) -> Option<SheetBlockView<'_>> {
            if index >= self.sheet_block_len {
                return None;
            }
            let mut raw = MaybeUninit::<UniverSheetBlockView>::uninit();
            let status = unsafe {
                univer_import_result_sheet_block_at(self.handle.0.as_ptr(), index, raw.as_mut_ptr())
            };
            if status != STATUS_OK {
                return None;
            }
            let raw = unsafe { raw.assume_init() };
            let id = str_from_view(raw.id, "sheet_block.id").ok()?;
            let data = slice_from_view(raw.data, "sheet_block.data").ok()?;
            Some(SheetBlockView {
                id,
                start_row: raw.start_row,
                end_row: raw.end_row,
                data,
            })
        }

        pub fn sheet_blocks_iter(&self) -> impl ExactSizeIterator<Item = SheetBlockView<'_>> + '_ {
            (0..self.sheet_block_len).map(|i| {
                self.sheet_block(i)
                    .expect("sheet_block entry validated at ImportOutput construction")
            })
        }

        /// Copies all borrowed views into an independent owned structure.
        pub fn to_owned_output(&self) -> OwnedImportOutput {
            OwnedImportOutput {
                format: self.format,
                snapshot_json: self.snapshot_json().to_owned(),
                metadata: self
                    .metadata_iter()
                    .map(|m| MetadataBuffer {
                        kind: m.kind.to_owned(),
                        owner_id: m.owner_id.map(str::to_owned),
                        data: m.data.to_vec(),
                    })
                    .collect(),
                sheet_blocks: self
                    .sheet_blocks_iter()
                    .map(|b| SheetBlock {
                        id: b.id.to_owned(),
                        start_row: b.start_row,
                        end_row: b.end_row,
                        data: b.data.to_vec(),
                    })
                    .collect(),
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
        options: &ImportOptions,
    ) -> Result<ImportOutput, ImportError> {
        let actual_abi = abi_version();
        if actual_abi != ABI_VERSION {
            return Err(ImportError::AbiVersionMismatch {
                expected: ABI_VERSION,
                actual: actual_abi,
            });
        }

        let name_bytes = file_name.as_bytes();
        let (name_ptr, name_len) = if name_bytes.is_empty() {
            (ptr::null(), 0)
        } else {
            (name_bytes.as_ptr(), name_bytes.len())
        };
        let (data_ptr, data_len) = if data.is_empty() {
            (ptr::null(), 0)
        } else {
            (data.as_ptr(), data.len())
        };
        let options_json = options.to_json_string();
        let (opt_ptr, opt_len) = if options_json.is_empty() {
            (ptr::null(), 0)
        } else {
            (options_json.as_bytes().as_ptr(), options_json.len())
        };

        let mut raw_ptr: *mut UniverImportResult = ptr::null_mut();
        let status = unsafe {
            univer_import_bytes(
                name_ptr,
                name_len,
                data_ptr,
                data_len,
                opt_ptr,
                opt_len,
                &mut raw_ptr,
            )
        };

        let Some(non_null) = NonNull::new(raw_ptr) else {
            if status == STATUS_OK {
                return Err(ImportError::ProtocolViolation(
                    "univer_import_bytes returned OK with NULL result handle",
                ));
            }
            return Err(ImportError::Ffi {
                status: ImportStatus::from_code(status),
                message: "import failed without diagnostic handle".to_owned(),
            });
        };
        let handle = RawHandleGuard(non_null);

        if status != STATUS_OK {
            let mut msg_view = MaybeUninit::<UniverBytesView>::uninit();
            let msg_status = unsafe {
                univer_import_result_error_message(handle.0.as_ptr(), msg_view.as_mut_ptr())
            };
            let message = if msg_status == STATUS_OK {
                let view = unsafe { msg_view.assume_init() };
                match slice_from_view(view, "error_message") {
                    Ok(bytes) if !bytes.is_empty() => String::from_utf8_lossy(bytes).into_owned(),
                    _ => "import failed".to_owned(),
                }
            } else {
                "import failed (unable to read diagnostic message)".to_owned()
            };
            return Err(ImportError::Ffi {
                status: ImportStatus::from_code(status),
                message,
            });
        }

        let handle_status = unsafe { univer_import_result_status(handle.0.as_ptr()) };
        if handle_status != STATUS_OK {
            return Err(ImportError::ProtocolViolation(
                "univer_import_result_status disagrees with OK return status",
            ));
        }

        let mut format_code = 0u32;
        if unsafe { univer_import_result_format(handle.0.as_ptr(), &mut format_code) } != STATUS_OK
        {
            return Err(ImportError::ProtocolViolation(
                "univer_import_result_format failed on OK handle",
            ));
        }
        let format = ImportFormat::from_code(format_code)?;

        let mut snap_view = MaybeUninit::<UniverBytesView>::uninit();
        if unsafe { univer_import_result_snapshot_json(handle.0.as_ptr(), snap_view.as_mut_ptr()) }
            != STATUS_OK
        {
            return Err(ImportError::ProtocolViolation(
                "univer_import_result_snapshot_json failed on OK handle",
            ));
        }
        let snapshot_view = unsafe { snap_view.assume_init() };
        let _ = str_from_view(snapshot_view, "snapshot_json")?;

        let metadata_len = unsafe { univer_import_result_metadata_count(handle.0.as_ptr()) };
        for i in 0..metadata_len {
            let mut raw = MaybeUninit::<UniverMetadataView>::uninit();
            if unsafe { univer_import_result_metadata_at(handle.0.as_ptr(), i, raw.as_mut_ptr()) }
                != STATUS_OK
            {
                return Err(ImportError::ProtocolViolation(
                    "univer_import_result_metadata_at failed within count",
                ));
            }
            let raw = unsafe { raw.assume_init() };
            let _ = str_from_view(raw.kind, "metadata.kind")?;
            if raw.has_owner_id != 0 {
                let _ = str_from_view(raw.owner_id, "metadata.owner_id")?;
            }
            let _ = slice_from_view(raw.data, "metadata.data")?;
        }

        let sheet_block_len = unsafe { univer_import_result_sheet_block_count(handle.0.as_ptr()) };
        for i in 0..sheet_block_len {
            let mut raw = MaybeUninit::<UniverSheetBlockView>::uninit();
            if unsafe {
                univer_import_result_sheet_block_at(handle.0.as_ptr(), i, raw.as_mut_ptr())
            } != STATUS_OK
            {
                return Err(ImportError::ProtocolViolation(
                    "univer_import_result_sheet_block_at failed within count",
                ));
            }
            let raw = unsafe { raw.assume_init() };
            let _ = str_from_view(raw.id, "sheet_block.id")?;
            let _ = slice_from_view(raw.data, "sheet_block.data")?;
        }

        Ok(ImportOutput {
            handle,
            format,
            snapshot_view,
            metadata_len,
            sheet_block_len,
        })
    }
}

#[cfg(univer_import_linked)]
pub use ffi::{ImportOutput, abi_version, import_bytes};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_options_serialize_to_empty_string() {
        let opts = ImportOptions::default();
        assert_eq!(opts.to_json_string(), "");
        assert_eq!(opts.format(), None);
        assert_eq!(opts.unit_id(), None);
    }

    #[test]
    fn all_options_serialize_to_expected_camel_case_json() {
        let opts = ImportOptions::new()
            .with_format(ImportFormat::Csv)
            .with_unit_id("wb-1")
            .with_docx_compatibility_mode(DocxCompatibilityMode::Modern)
            .with_min_sheet_row_count(100)
            .with_min_sheet_column_count(20)
            .with_max_file_bytes(4096);

        assert_eq!(opts.format(), Some(ImportFormat::Csv));
        assert_eq!(opts.unit_id(), Some("wb-1"));
        assert_eq!(
            opts.docx_compatibility_mode(),
            Some(DocxCompatibilityMode::Modern)
        );
        assert_eq!(opts.min_sheet_row_count(), Some(100));
        assert_eq!(opts.min_sheet_column_count(), Some(20));
        assert_eq!(opts.max_file_bytes(), Some(4096));

        assert_eq!(
            opts.to_json_string(),
            r#"{"format":"csv","unitId":"wb-1","docxCompatibilityMode":"modern","minSheetRowCount":100,"minSheetColumnCount":20,"maxFileBytes":4096}"#
        );
    }

    #[test]
    fn json_writer_escapes_rfc8259_characters_and_preserves_zero_or_blank_values() {
        let opts = ImportOptions::new()
            .with_unit_id("a\"b\\c\nd\re\tf\u{0000}\u{001f}中文")
            .with_max_file_bytes(0);
        assert_eq!(
            opts.to_json_string(),
            r#"{"unitId":"a\"b\\c\nd\re\tf\u0000\u001f中文","maxFileBytes":0}"#
        );

        let blank = ImportOptions::new().with_unit_id("   ");
        assert_eq!(blank.to_json_string(), r#"{"unitId":"   "}"#);
    }

    #[test]
    fn owned_output_provides_zero_copy_views_without_linking() {
        let owned = OwnedImportOutput {
            format: ImportFormat::Xlsx,
            snapshot_json: r#"{"id":"u1"}"#.to_owned(),
            metadata: vec![
                MetadataBuffer {
                    kind: "workbook".to_owned(),
                    owner_id: None,
                    data: vec![1, 2],
                },
                MetadataBuffer {
                    kind: "worksheet".to_owned(),
                    owner_id: Some(String::new()),
                    data: vec![],
                },
            ],
            sheet_blocks: vec![SheetBlock {
                id: "b0".to_owned(),
                start_row: 0,
                end_row: 10,
                data: b"{}".to_vec(),
            }],
        };

        assert_eq!(
            owned.metadata_view(0),
            Some(MetadataView {
                kind: "workbook",
                owner_id: None,
                data: &[1, 2],
            })
        );
        assert_eq!(
            owned.metadata_view(1),
            Some(MetadataView {
                kind: "worksheet",
                owner_id: Some(""),
                data: &[],
            })
        );
        assert_eq!(owned.metadata_view(2), None);
        assert_eq!(
            owned.sheet_block_view(0),
            Some(SheetBlockView {
                id: "b0",
                start_row: 0,
                end_row: 10,
                data: b"{}",
            })
        );
        assert_eq!(owned.sheet_block_view(1), None);
    }

    #[test]
    fn format_status_and_error_display_cover_all_variants() {
        for (code, expected) in [
            (0, ImportFormat::Xlsx),
            (1, ImportFormat::Xls),
            (2, ImportFormat::Csv),
            (3, ImportFormat::Tsv),
            (4, ImportFormat::Docx),
            (5, ImportFormat::Doc),
            (6, ImportFormat::Pptx),
            (7, ImportFormat::Ppt),
        ] {
            assert_eq!(ImportFormat::from_code(code), Ok(expected));
        }
        assert_eq!(
            ImportFormat::from_code(99),
            Err(ImportError::InvalidFormatCode(99))
        );
        assert_eq!(ImportStatus::from_code(6), ImportStatus::InvalidArg);
        assert_eq!(ImportStatus::from_code(99), ImportStatus::Unknown(99));

        let mismatch = ImportError::AbiVersionMismatch {
            expected: 2,
            actual: 1,
        };
        assert!(mismatch.to_string().contains("v2"));
        assert!(mismatch.to_string().contains("v1"));
    }
}

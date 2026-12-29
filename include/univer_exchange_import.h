#ifndef UNIVER_EXCHANGE_IMPORT_H
#define UNIVER_EXCHANGE_IMPORT_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define UNIVER_IMPORT_ABI_VERSION 2u

#define UNIVER_IMPORT_STATUS_OK 0
#define UNIVER_IMPORT_STATUS_UNSUPPORTED_FORMAT 1
#define UNIVER_IMPORT_STATUS_CORRUPT_FILE 2
#define UNIVER_IMPORT_STATUS_FILE_TOO_LARGE 3
#define UNIVER_IMPORT_STATUS_OUT_OF_MEMORY 4
#define UNIVER_IMPORT_STATUS_IMPORT_FAILED 5
#define UNIVER_IMPORT_STATUS_INVALID_ARG 6
#define UNIVER_IMPORT_STATUS_PANIC 7

#define UNIVER_IMPORT_FORMAT_XLSX 0u
#define UNIVER_IMPORT_FORMAT_XLS 1u
#define UNIVER_IMPORT_FORMAT_CSV 2u
#define UNIVER_IMPORT_FORMAT_TSV 3u
#define UNIVER_IMPORT_FORMAT_DOCX 4u
#define UNIVER_IMPORT_FORMAT_DOC 5u
#define UNIVER_IMPORT_FORMAT_PPTX 6u
#define UNIVER_IMPORT_FORMAT_PPT 7u

/**
 * Opaque immutable import result handle.
 *
 * Thread safety and lifetime:
 * - Once returned by univer_import_bytes(), the handle is immutable.
 * - After a happens-before synchronization, concurrent read-only getter calls on
 *   the same `const UniverImportResult *` from multiple threads are safe.
 * - Calling univer_import_result_free() concurrently with any getter or calling
 *   univer_import_result_free() twice on the same non-NULL handle is undefined behavior.
 * - univer_import_result_free(NULL) is a safe no-op.
 *
 * OOM note:
 * - UNIVER_IMPORT_STATUS_OUT_OF_MEMORY covers explicit memory/allocation checks.
 * - Unchecked system-level allocator exhaustion inside underlying parsers may still
 *   abort the process under Rust's default global allocator.
 */
typedef struct UniverImportResult UniverImportResult;

/**
 * Borrowed read-only byte slice (NOT NUL-terminated).
 * - Callers MUST always read using `ptr` + `len` (never `strlen` / `%s`).
 * - Empty slices are always normalized to `{ NULL, 0 }`.
 * - Valid until univer_import_result_free() is called on the owning handle.
 */
typedef struct UniverBytesView {
    const uint8_t *ptr;
    size_t len;
} UniverBytesView;

/**
 * Borrowed metadata buffer view.
 * - `owner_id` is present iff `has_owner_id != 0` (`{ NULL, 0 }` when 0).
 * - Layout is frozen for ABI v2; any future additive fields will be exposed via
 *   sibling per-field getters.
 */
typedef struct UniverMetadataView {
    UniverBytesView kind;
    UniverBytesView owner_id;
    UniverBytesView data;
    uint8_t has_owner_id;
} UniverMetadataView;

/**
 * Borrowed chunked spreadsheet block view.
 * - Layout is frozen for ABI v2; any future additive fields will be exposed via
 *   sibling per-field getters.
 */
typedef struct UniverSheetBlockView {
    UniverBytesView id;
    int32_t start_row;
    int32_t end_row;
    UniverBytesView data;
} UniverSheetBlockView;

/** Returns the stable C ABI version (2). */
uint32_t univer_import_abi_version(void);

/**
 * Imports an Office document from raw bytes into an opaque UniverImportResult handle.
 *
 * Input slice rules (applies to file_name, data, and options_json):
 * - `(NULL, 0)` or `(non-NULL, 0)` is treated as an empty slice.
 * - `(NULL, len > 0)` or `len > PTRDIFF_MAX` fails with UNIVER_IMPORT_STATUS_INVALID_ARG.
 * - `options_json` (when non-empty) must be a strict UTF-8 JSON object; unknown fields
 *   fail closed with UNIVER_IMPORT_STATUS_INVALID_ARG.
 *
 * Output handle rules:
 * - If `out_result == NULL`, returns UNIVER_IMPORT_STATUS_INVALID_ARG without dereferencing.
 * - `out_result` MUST NOT alias any input buffer.
 * - When `out_result != NULL`, `*out_result` is set to NULL on entry before validation,
 *   then populated with an owned handle on both success and failure.
 * - Returns UNIVER_IMPORT_STATUS_* (matching univer_import_result_status(*out_result)
 *   whenever `*out_result != NULL`).
 * - Caller MUST release any non-NULL `*out_result` via univer_import_result_free().
 */
int32_t univer_import_bytes(
    const uint8_t *file_name_ptr,
    size_t file_name_len,
    const uint8_t *data_ptr,
    size_t data_len,
    const uint8_t *options_json_ptr,
    size_t options_json_len,
    UniverImportResult **out_result
);

/** Returns UNIVER_IMPORT_STATUS_* stored in `result`, or INVALID_ARG if `result == NULL`. */
int32_t univer_import_result_status(const UniverImportResult *result);

/**
 * Writes the plain UTF-8 diagnostic error message (NOT NUL-terminated) into `*out_msg`.
 * - If `out_msg != NULL`, zeroes `*out_msg` (`{ NULL, 0 }`) first.
 * - If `result == NULL` or `out_msg == NULL`, returns UNIVER_IMPORT_STATUS_INVALID_ARG.
 * - On an OK result, leaves `*out_msg = { NULL, 0 }` and returns UNIVER_IMPORT_STATUS_OK.
 * - On an error result, writes a non-empty UTF-8 diagnostic slice and returns UNIVER_IMPORT_STATUS_OK.
 */
int32_t univer_import_result_error_message(
    const UniverImportResult *result,
    UniverBytesView *out_msg
);

/**
 * Writes UNIVER_IMPORT_FORMAT_* into `*out_format`.
 * - Returns UNIVER_IMPORT_STATUS_OK only when `result` succeeded and `out_format != NULL`.
 * - On failure (`result == NULL`, failed result, or `out_format == NULL`), returns
 *   UNIVER_IMPORT_STATUS_INVALID_ARG and leaves `*out_format` unchanged.
 */
int32_t univer_import_result_format(
    const UniverImportResult *result,
    uint32_t *out_format
);

/**
 * Writes the borrowed UTF-8 Univer snapshot JSON slice (NOT NUL-terminated) into `*out_json`.
 * - If `out_json != NULL`, zeroes `*out_json` (`{ NULL, 0 }`) first.
 * - Returns UNIVER_IMPORT_STATUS_OK only when `result` succeeded and `out_json != NULL`;
 *   otherwise returns UNIVER_IMPORT_STATUS_INVALID_ARG.
 */
int32_t univer_import_result_snapshot_json(
    const UniverImportResult *result,
    UniverBytesView *out_json
);

/** Returns metadata buffer count on an OK result, or 0 if `result == NULL` or failed. */
size_t univer_import_result_metadata_count(const UniverImportResult *result);

/**
 * Writes metadata buffer `index` into `*out_item`.
 * - If `out_item != NULL`, zeroes all bytes of `*out_item` (including padding) first.
 * - Returns UNIVER_IMPORT_STATUS_OK when `result` succeeded, `out_item != NULL`, and
 *   `index < count`; otherwise returns UNIVER_IMPORT_STATUS_INVALID_ARG.
 */
int32_t univer_import_result_metadata_at(
    const UniverImportResult *result,
    size_t index,
    UniverMetadataView *out_item
);

/** Returns sheet block count on an OK result, or 0 if `result == NULL` or failed. */
size_t univer_import_result_sheet_block_count(const UniverImportResult *result);

/**
 * Writes sheet block `index` into `*out_block`.
 * - If `out_block != NULL`, zeroes all bytes of `*out_block` (including padding) first.
 * - Returns UNIVER_IMPORT_STATUS_OK when `result` succeeded, `out_block != NULL`, and
 *   `index < count`; otherwise returns UNIVER_IMPORT_STATUS_INVALID_ARG.
 */
int32_t univer_import_result_sheet_block_at(
    const UniverImportResult *result,
    size_t index,
    UniverSheetBlockView *out_block
);

/** Releases an opaque UniverImportResult handle. Safe to call with NULL. */
void univer_import_result_free(UniverImportResult *result);

#ifdef __cplusplus
}
#endif

#endif /* UNIVER_EXCHANGE_IMPORT_H */

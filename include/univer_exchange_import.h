#ifndef UNIVER_EXCHANGE_IMPORT_H
#define UNIVER_EXCHANGE_IMPORT_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define UNIVER_IMPORT_ABI_VERSION 1u
#define UNIVER_IMPORT_UWIR_VERSION 1u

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

typedef struct UniverImportResult {
    int32_t status;
    uint8_t *payload_ptr;
    size_t payload_len;
    uint8_t *error_ptr;
    size_t error_len;
} UniverImportResult;

/** Returns the stable C ABI version (1). */
uint32_t univer_import_abi_version(void);

/**
 * Imports an Office document from raw bytes into a UWIR v1 little-endian binary frame.
 * Caller MUST release the returned struct via univer_import_free().
 *
 * - file_name_ptr / file_name_len: UTF-8 filename (e.g. "report.xlsx").
 * - data_ptr / data_len: raw document bytes.
 * - options_ptr / options_len: optional UTF-8 JSON options (may be NULL with len 0).
 */
UniverImportResult univer_import_bytes(
    const uint8_t *file_name_ptr,
    size_t file_name_len,
    const uint8_t *data_ptr,
    size_t data_len,
    const uint8_t *options_ptr,
    size_t options_len
);

/** Releases buffers owned by a UniverImportResult returned from univer_import_bytes(). */
void univer_import_free(UniverImportResult result);

#ifdef __cplusplus
}
#endif

#endif /* UNIVER_EXCHANGE_IMPORT_H */

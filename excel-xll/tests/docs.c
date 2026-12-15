//! Document check: the example output and the function list of docs/excel-xll.md equal the XLL.
/* Its own translation unit; tools/gate.sh builds and lints it with harness.c and replay.c. */
#include <minwindef.h>
#include <libloaderapi.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "xll_abi.h"
int xll_docs(HMODULE dll, const char *path);
#define DOCS_MARKER "<!-- expected output of the XLL harness example -->"
#define DOCS_LINES 4
#define DOCS_WIDTH 160
typedef XLOPER12 *(WINAPI *DocsDA)(double, XLOPER12 *);
typedef XLOPER12 *(WINAPI *DocsDPQ)(double, double, double);
typedef XLOPER12 *(WINAPI *DocsR)(XLOPER12 *);
static char docs_text[65536];
static char docs_lines[DOCS_LINES][DOCS_WIDTH];
static FARPROC docs_proc(HMODULE dll, const char *name) {
    FARPROC proc = GetProcAddress(dll, name);
    if (proc == NULL) { (void)fprintf(stderr, "docs: no export %s\n", name); }
    return proc;
}
/* Writes "<formula> -> <value>" with 12 significant digits, or the Excel error text. */
static void docs_result(char *line, const char *formula, const XLOPER12 *v) {
    if (v != NULL && v->xltype == xltypeNum) { (void)snprintf(line, DOCS_WIDTH, "%s -> %.12g", formula, v->val.num); }
    else if (v != NULL && v->xltype == xltypeErr && v->val.err == xlerrNum) { (void)snprintf(line, DOCS_WIDTH, "%s -> #NUM!", formula); }
    else if (v != NULL && v->xltype == xltypeErr && v->val.err == xlerrValue) { (void)snprintf(line, DOCS_WIDTH, "%s -> #VALUE!", formula); }
    else { (void)snprintf(line, DOCS_WIDTH, "%s -> (no result)", formula); }
}
static void docs_row(XLOPER12 *list, XLOPER12 *cells, const double *values, int32_t n) {
    for (int32_t i = 0; i < n; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
    list->xltype = xltypeMulti; list->val.array.lparray = cells; list->val.array.rows = 1; list->val.array.columns = n;
}
/* Calls three UDFs of different modules (norms, pauli, unitary) and one #NUM! case. */
static int docs_example(HMODULE dll) {
    static const double matrix[8] = {1, 0, 2, 0, 2, 0, -1, 0};
    static const double phases[3] = {0, 0.5, 1.5};
    XLOPER12 cells[8]; XLOPER12 list = {0}; FARPROC proc = NULL;
    DocsDA norm = NULL; DocsDPQ depolarizing = NULL; DocsR unitary = NULL;
    proc = docs_proc(dll, "xll_trace_norm"); memcpy((void *)&norm, (const void *)&proc, sizeof(norm));
    proc = docs_proc(dll, "xll_depolarizing_diamond"); memcpy((void *)&depolarizing, (const void *)&proc, sizeof(depolarizing));
    proc = docs_proc(dll, "xll_unitary_diamond_from_phases"); memcpy((void *)&unitary, (const void *)&proc, sizeof(unitary));
    if (norm == NULL || depolarizing == NULL || unitary == NULL) { return 1; }
    docs_row(&list, cells, matrix, 8);
    docs_result(docs_lines[0], "=DIAMOND.TRACE_NORM(2, {1,0,2,0,2,0,-1,0})", norm(2, &list));
    docs_result(docs_lines[1], "=DIAMOND.DEPOLARIZING_DIAMOND(2, 0.1, 0.3)", depolarizing(2, 0.1, 0.3));
    docs_row(&list, cells, phases, 3);
    docs_result(docs_lines[2], "=DIAMOND.UNITARY_DIAMOND_FROM_PHASES({0,0.5,1.5})", unitary(&list));
    docs_row(&list, cells, matrix, 8);
    docs_result(docs_lines[3], "=DIAMOND.TRACE_NORM(1.5, {1,0,2,0,2,0,-1,0})", norm(1.5, &list));
    return 0;
}
/* Returns the next line of the document (the newline is cut), or NULL at the end. */
static char *docs_next(char **cursor) {
    char *start = *cursor;
    if (start == NULL || *start == '\0') { return NULL; }
    char *end = strchr(start, '\n');
    if (end == NULL) { *cursor = start + strlen(start); } else { *end = '\0'; *cursor = end + 1; }
    size_t n = strlen(start);
    if (n > 0 && start[n - 1] == '\r') { start[n - 1] = '\0'; }
    return start;
}
static int docs_names(void) {
    static const char *const ids[] = {
#define UDF(c, id, shape, help) "`DIAMOND." #id "`",
#include "udf_list.h"
#undef UDF
    };
    int missing = 0;
    for (size_t i = 0; i < sizeof(ids) / sizeof(ids[0]); ++i) {
        if (strstr(docs_text, ids[i]) == NULL) { ++missing; (void)fprintf(stderr, "docs: the document does not name %s\n", ids[i]); }
    }
    return missing;
}
/* Returns the count of failures: a missing file, a missing name or a differing example line. */
int xll_docs(HMODULE dll, const char *path) {
    FILE *file = fopen(path, "rb");
    if (file == NULL) { (void)fprintf(stderr, "docs: cannot open %s\n", path); return 1; }
    size_t n = fread(docs_text, 1, sizeof(docs_text) - 1, file);
    (void)fclose(file);
    docs_text[n] = '\0';
    if (n == sizeof(docs_text) - 1) { (void)fprintf(stderr, "docs: %s is too long\n", path); return 1; }
    int failed = docs_names();
    if (docs_example(dll) != 0) { return failed + 1; }
    char *cursor = docs_text; const char *line = NULL;
    do { line = docs_next(&cursor); } while (line != NULL && strcmp(line, DOCS_MARKER) != 0);
    line = docs_next(&cursor);
    if (line == NULL || strcmp(line, "```text") != 0) { (void)fprintf(stderr, "docs: no ```text block after the marker in %s\n", path); return failed + 1; }
    for (size_t i = 0; i <= DOCS_LINES; ++i) {
        line = docs_next(&cursor);
        const char *expected = i < DOCS_LINES ? docs_lines[i] : "```";
        if (line == NULL || strcmp(line, expected) != 0) {
            (void)fprintf(stderr, "docs: example line %u differs\n  document: %s\n  XLL:      %s\n", (unsigned)i + 1U, line == NULL ? "(end of file)" : line, expected);
            return failed + 1;
        }
    }
    return failed;
}

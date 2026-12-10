//! Replay of every `R` line of the results file (f64) through the registered UDFs: same bits or the mapped error.
#include <minwindef.h>
#include <libloaderapi.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "xll_abi.h"
int xll_replay(HMODULE dll, const char *path, unsigned char *valid, size_t count);
const char *xll_replay_name(size_t number);
/* Flat argument list of a function number (wasm/examples/fixture_results.rs): k scalars, then, with two
 * lists, a length prefix (unit values per count), then the lists. perm gives the item of each Excel argument. */
typedef struct { const char *name; unsigned k; unsigned m; unsigned unit; const char *perm; } Layout;
static const Layout layouts[] = {
    {"pauli_diagonal_diamond", 1, 1, 1, "01"}, {"pauli_channel_diamond", 1, 2, 1, "012"}, {"qubit_ptm_diamond", 0, 2, 1, "01"},
    {"depolarizing_diamond", 3, 0, 1, "012"}, {"unitary_diamond_from_phases", 0, 1, 1, "0"}, {"unitary_diamond_qubit", 0, 2, 2, "01"},
    {"unitary_discrimination_from_phases", 1, 1, 1, "01"}, {"unitary_discrimination_qubit", 1, 2, 2, "012"},
    {"hermitian_eigenvalues", 1, 1, 1, "01"}, {"hermitian_eigen", 1, 1, 1, "01"}, {"psd_sqrt", 1, 1, 1, "01"},
    {"trace_norm", 1, 1, 1, "01"}, {"operator_norm", 1, 1, 1, "01"}, {"helstrom_success", 2, 2, 2, "0123"},
    {"choi_from_kraus", 2, 1, 1, "012"}, {"choi_of_unitary", 1, 1, 1, "01"}, {"choi_output_trace", 2, 1, 1, "012"},
    {"diamond_bounds", 2, 1, 1, "012"}, {"diamond_distance_bounds", 2, 2, 2, "0123"}, {"diamond_lower_at", 2, 2, 2, "0123"},
    {"diamond_lower_product", 2, 2, 2, "0123"}, {"pauli_twirl", 1, 1, 1, "01"}, {"average_gate_fidelity", 1, 1, 1, "01"},
    {"schatten_norm", 2, 1, 1, "021"}, {"state_fidelity", 1, 2, 2, "012"}, {"weyl_channel_diamond", 1, 2, 1, "012"},
    {"dephasing_diamond", 3, 0, 1, "012"}, {"weyl_channel_choi", 1, 1, 1, "01"}, {"pauli_transfer_matrix", 1, 1, 1, "01"},
    {"process_fidelity", 1, 1, 1, "01"}, {"unitarity", 1, 1, 1, "01"}, {"unitary_diamond_copies_from_phases", 1, 1, 1, "10"},
    {"unitary_discrimination_copies_from_phases", 2, 1, 1, "021"}, {"copies_for_perfect_discrimination", 0, 1, 1, "0"},
    {"pauli_channel_discrimination", 2, 2, 1, "0123"}, {"depolarizing_discrimination", 4, 0, 1, "0123"},
    {"qubit_ptm_discrimination", 1, 2, 1, "012"},
};
enum { FUNCTIONS = sizeof(layouts) / sizeof(layouts[0]), VALUES = 8192 };
const char *xll_replay_name(size_t number) { return number < FUNCTIONS ? layouts[number].name : NULL; }
static double flat[VALUES];
static double out[VALUES];
static XLOPER12 list_cells[2][VALUES];
static char line[1 << 20];
static size_t hex_list(const char *text, double *v) {
    size_t n = 0;
    if (strcmp(text, "-") == 0) { return 0; }
    for (const char *p = text; *p != '\0' && n < VALUES;) {
        char *end = NULL; uint64_t bits = strtoull(p, &end, 16);
        if (end == p) { break; }
        memcpy(&v[n++], &bits, sizeof(bits)); p = *end == ',' ? end + 1 : end;
    }
    return n;
}
typedef XLOPER12 *(WINAPI *Fq)(XLOPER12 *);
typedef XLOPER12 *(WINAPI *Fqq)(XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *Fqb)(XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *Fbq)(double, XLOPER12 *);
typedef XLOPER12 *(WINAPI *Fbbq)(double, double, XLOPER12 *);
typedef XLOPER12 *(WINAPI *Fbqb)(double, XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *Fbqq)(double, XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *Fbbqq)(double, double, XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *Fbbb)(double, double, double);
typedef XLOPER12 *(WINAPI *Fbbbb)(double, double, double, double);
#define CALL(T, ...) { T f = NULL; memcpy((void *)&f, (const void *)&proc, sizeof(f)); return f(__VA_ARGS__); }
static XLOPER12 *invoke(FARPROC proc, const char *sig, const double *b, XLOPER12 **q) {
    if (strcmp(sig, "Q") == 0) CALL(Fq, q[0])
    if (strcmp(sig, "QQ") == 0) CALL(Fqq, q[0], q[1])
    if (strcmp(sig, "QB") == 0) CALL(Fqb, q[0], b[1])
    if (strcmp(sig, "BQ") == 0) CALL(Fbq, b[0], q[1])
    if (strcmp(sig, "BBQ") == 0) CALL(Fbbq, b[0], b[1], q[2])
    if (strcmp(sig, "BQB") == 0) CALL(Fbqb, b[0], q[1], b[2])
    if (strcmp(sig, "BQQ") == 0) CALL(Fbqq, b[0], q[1], q[2])
    if (strcmp(sig, "BBQQ") == 0) CALL(Fbbqq, b[0], b[1], q[2], q[3])
    if (strcmp(sig, "BBB") == 0) CALL(Fbbb, b[0], b[1], b[2])
    if (strcmp(sig, "BBBB") == 0) CALL(Fbbbb, b[0], b[1], b[2], b[3])
    return NULL;
}
static void make_list(XLOPER12 *x, XLOPER12 *cells, const double *v, size_t n) {
    memset(x, 0, sizeof(*x));
    if (n == 0) { x->xltype = xltypeMissing; return; }
    for (size_t i = 0; i < n; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = v[i]; }
    x->xltype = xltypeMulti; x->val.array.lparray = cells; x->val.array.rows = 1; x->val.array.columns = (int32_t)n;
}
/* Calls the UDF with the flat list of a line; NULL when the list does not fit the layout. */
static XLOPER12 *call_row(FARPROC proc, const Layout *l, size_t n) {
    double items[4] = {0}; XLOPER12 lists[2]; XLOPER12 *q[4] = {NULL, NULL, NULL, NULL}; double b[4] = {0}; char sig[5] = {0};
    size_t at = l->k; size_t first = n;
    if (n < l->k) { return NULL; }
    for (size_t i = 0; i < l->k; ++i) { items[i] = flat[i]; }
    if (l->m == 2) {
        if (n <= at) { return NULL; }
        if (!(flat[at] >= 0 && flat[at] <= VALUES)) { return NULL; }
        first = (size_t)flat[at] * l->unit; ++at;
        if (first > n - at) { return NULL; }
        first += at;
    }
    if (l->m >= 1) { make_list(&lists[0], list_cells[0], &flat[at], first - at); }
    if (l->m == 2) { make_list(&lists[1], list_cells[1], &flat[first], n - first); }
    size_t args = strlen(l->perm);
    for (size_t i = 0; i < args; ++i) {
        size_t item = (size_t)(l->perm[i] - '0');
        if (item < l->k) { sig[i] = 'B'; b[i] = items[item]; } else { sig[i] = 'Q'; q[i] = &lists[item - l->k]; }
    }
    return invoke(proc, sig, b, q);
}
static int same(const XLOPER12 *r, int32_t status, const double *expected, size_t n) {
    if (r == NULL) { return 0; }
    if (status != 0) {
        int32_t kind = status & 255;
        return r->xltype == xltypeErr && r->val.err == (kind == 1 || kind == 2 ? xlerrNum : xlerrValue);
    }
    uint64_t x = 0; uint64_t y = 0;
    if (r->xltype == xltypeNum) {
        if (n != 1) { return 0; }
        memcpy(&x, &r->val.num, 8); memcpy(&y, &expected[0], 8); return x == y;
    }
    if (r->xltype != xltypeMulti || (size_t)r->val.array.rows * (size_t)r->val.array.columns != n) { return 0; }
    for (size_t i = 0; i < n; ++i) {
        if (r->val.array.lparray[i].xltype != xltypeNum) { return 0; }
        memcpy(&x, &r->val.array.lparray[i].val.num, 8); memcpy(&y, &expected[i], 8);
        if (x != y) { return 0; }
    }
    return 1;
}
static size_t split(char *s, char **fields, size_t max) {
    size_t n = 0;
    while (n < max) { fields[n++] = s; s = strchr(s, '\t'); if (s == NULL) { break; } *s++ = '\0'; }
    return n;
}
enum { EQUAL, DIFFERS, WIDE, LATER, OTHER };
/* One line of the results file: equal, differs, an f32 line, a function not registered, or no R line. */
static int replay_line(HMODULE dll, unsigned char *valid, size_t count) {
    char *eol = strpbrk(line, "\r\n"); if (eol != NULL) { *eol = '\0'; }
    char *f[8] = {NULL};
    if (split(line, f, 8) != 8 || strcmp(f[0], "R") != 0) { return OTHER; }
    if (strcmp(f[1], "f64") != 0) { return WIDE; }
    size_t number = strtoul(f[2], NULL, 10); int32_t status = (int32_t)strtol(f[6], NULL, 10);
    if (number >= FUNCTIONS) { return LATER; }
    char name[64]; (void)snprintf(name, sizeof(name), "xll_%s", layouts[number].name);
    FARPROC proc = GetProcAddress(dll, name);
    if (proc == NULL) { return LATER; }
    size_t n = hex_list(f[4], flat); size_t m = hex_list(f[5], out);
    if (!same(call_row(proc, &layouts[number], n), status, out, m)) {
        (void)snprintf(name, sizeof(name), "%s", f[3]);
        (void)fprintf(stderr, "replay: %s case %s status %d differs\n", layouts[number].name, name, status); return DIFFERS;
    }
    if (status == 0 && number < count) { valid[number] = 1; }
    return EQUAL;
}
/* Returns the number of differences (the first ten are printed), or -1 when the file is missing. */
int xll_replay(HMODULE dll, const char *path, unsigned char *valid, size_t count) {
    FILE *file = fopen(path, "r");
    if (file == NULL) { (void)fprintf(stderr, "replay: no results file %s\n", path); return -1; }
    unsigned long seen[OTHER + 1] = {0};
    while (fgets(line, (int)sizeof(line), file) != NULL) {
        if (seen[DIFFERS] >= 10) { (void)freopen("NUL", "w", stderr); }
        ++seen[replay_line(dll, valid, count)];
    }
    (void)fclose(file);
    (void)printf("XLL replay: %lu equal f64 lines, %lu differences, %lu f32 lines not replayed, %lu lines of unregistered functions\n", seen[EQUAL], seen[DIFFERS], seen[WIDE], seen[LATER]);
    return seen[DIFFERS] > 10 ? 10 : (int)seen[DIFFERS];
}

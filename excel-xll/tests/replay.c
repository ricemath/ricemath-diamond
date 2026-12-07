/* Replay of the f64 `R` lines of the native results file (wasm/examples/fixture_results.rs) through the
 * UDFs of the XLL. Included by harness.c, whose callback answers xlCoerce and xlFree. */
#include <minwindef.h>
#include <libloaderapi.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "xll_abi.h"
#include "ricemath_diamond.h"
/* Function number of the results file: C name, then each argument of the flat list in order: kind (i an
 * integer, f a double, c a complex slice, r a real slice) and the zero-based Excel argument position. */
static const char *const replay_table[][2] = {
    {"pauli_diagonal_diamond", "i0r1"}, {"pauli_channel_diamond", "i0r1r2"}, {"qubit_ptm_diamond", "r0r1"},
    {"depolarizing_diamond", "i0f1f2"}, {"unitary_diamond_from_phases", "r0"}, {"unitary_diamond_qubit", "c0c1"},
    {"unitary_discrimination_from_phases", "f0r1"}, {"unitary_discrimination_qubit", "f0c1c2"},
    {"hermitian_eigenvalues", "i0c1"}, {"hermitian_eigen", "i0c1"}, {"psd_sqrt", "i0c1"}, {"trace_norm", "i0c1"},
    {"operator_norm", "i0c1"}, {"helstrom_success", "i0f1c2c3"}, {"choi_from_kraus", "i0i1c2"},
    {"choi_of_unitary", "i0c1"}, {"choi_output_trace", "i0i1c2"}, {"diamond_bounds", "i0i1c2"},
    {"diamond_distance_bounds", "i0i1c2c3"}, {"diamond_lower_at", "i0i1c2c3"}, {"diamond_lower_product", "i0i1c2c3"},
    {"pauli_twirl", "i0c1"}, {"average_gate_fidelity", "i0c1"}, {"schatten_norm", "i0f2c1"},
    {"state_fidelity", "i0c1c2"}, {"weyl_channel_diamond", "i0r1r2"}, {"dephasing_diamond", "i0f1f2"},
    {"weyl_channel_choi", "i0r1"}, {"pauli_transfer_matrix", "i0c1"}, {"process_fidelity", "i0c1"},
    {"unitarity", "i0c1"}, {"unitary_diamond_copies_from_phases", "i1r0"},
    {"unitary_discrimination_copies_from_phases", "f0i2r1"}, {"copies_for_perfect_discrimination", "r0"},
    {"pauli_channel_discrimination", "f0i1r2r3"}, {"depolarizing_discrimination", "f0i1f2f3"},
    {"qubit_ptm_discrimination", "f0r1r2"},
};
enum { REPLAY_FUNCTIONS = sizeof(replay_table) / sizeof(replay_table[0]), REPLAY_VALUES = 4096, REPLAY_CELLS = 1024 };
static char replay_line[1 << 17];
static char replay_note[96];
static double replay_args[REPLAY_VALUES];
static uint64_t replay_want[REPLAY_VALUES];
static XLOPER12 replay_cells[2][REPLAY_CELLS];
typedef XLOPER12 *(WINAPI *ReplayQ)(XLOPER12 *);
typedef XLOPER12 *(WINAPI *ReplayQQ)(XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *ReplayBQ)(double, XLOPER12 *);
typedef XLOPER12 *(WINAPI *ReplayQB)(XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *ReplayBQB)(double, XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *ReplayBQQ)(double, XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *ReplayBBQ)(double, double, XLOPER12 *);
typedef XLOPER12 *(WINAPI *ReplayBBQQ)(double, double, XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *ReplayBBB)(double, double, double);
typedef XLOPER12 *(WINAPI *ReplayBBBB)(double, double, double, double);
#define REPLAY_CALL(p, T, ...) if (strcmp(pattern, p) == 0) { T f = NULL; memcpy((void *)&f, (const void *)&proc, sizeof(f)); return f(__VA_ARGS__); }
static XLOPER12 *replay_call(FARPROC proc, const char *pattern, XLOPER12 *x) {
    REPLAY_CALL("Q", ReplayQ, &x[0])
    REPLAY_CALL("QQ", ReplayQQ, &x[0], &x[1])
    REPLAY_CALL("BQ", ReplayBQ, x[0].val.num, &x[1])
    REPLAY_CALL("QB", ReplayQB, &x[0], x[1].val.num)
    REPLAY_CALL("BQB", ReplayBQB, x[0].val.num, &x[1], x[2].val.num)
    REPLAY_CALL("BQQ", ReplayBQQ, x[0].val.num, &x[1], &x[2])
    REPLAY_CALL("BBQ", ReplayBBQ, x[0].val.num, x[1].val.num, &x[2])
    REPLAY_CALL("BBQQ", ReplayBBQQ, x[0].val.num, x[1].val.num, &x[2], &x[3])
    REPLAY_CALL("BBB", ReplayBBB, x[0].val.num, x[1].val.num, x[2].val.num)
    REPLAY_CALL("BBBB", ReplayBBBB, x[0].val.num, x[1].val.num, x[2].val.num, x[3].val.num)
    return NULL;
}
#undef REPLAY_CALL
/* A list of 16 hex digit fields separated by `,`; `-` is the empty list. Returns SIZE_MAX for a bad list. */
static size_t replay_hex(const char *text, uint64_t *out) {
    size_t n = 0;
    if (strcmp(text, "-") == 0) { return 0; }
    for (const char *p = text; *p != '\0'; ++n) {
        char *end = NULL;
        if (n == REPLAY_VALUES) { return SIZE_MAX; }
        out[n] = strtoull(p, &end, 16);
        if (end == p || (*end != ',' && *end != '\0')) { return SIZE_MAX; }
        p = *end == ',' ? end + 1 : end;
    }
    return n;
}
static void replay_slice(XLOPER12 *x, XLOPER12 *cells, const double *v, size_t n, int complex_slice) {
    for (size_t i = 0; i < n; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = v[i]; }
    int pairs = complex_slice && n % 2 == 0;
    x->xltype = xltypeMulti; x->val.array.lparray = cells;
    x->val.array.rows = (int32_t)(pairs ? n / 2 : n); x->val.array.columns = pairs ? 2 : 1;
}
/* Builds the Excel arguments of one row: the scalars, the length prefixes of every slice but the last, the slices. */
static size_t replay_scalars(const char *layout, size_t count, XLOPER12 *x, char *pattern) {
    size_t at = 0;
    for (const char *p = layout; p[0] != '\0' && p[1] != '\0'; p += 2) {
        size_t k = (size_t)(p[1] - '0'); int slice = p[0] == 'c' || p[0] == 'r';
        pattern[k] = slice ? 'Q' : 'B';
        if (slice) { continue; }
        if (at == count) { return SIZE_MAX; }
        x[k].xltype = xltypeNum; x[k].val.num = replay_args[at++];
    }
    return at;
}
static int replay_build(const char *layout, size_t count, XLOPER12 *x, char *pattern) {
    size_t slices = 0; size_t len[2] = {0, 0}; size_t pos[2] = {0, 0}; int cx[2] = {0, 0};
    size_t at = replay_scalars(layout, count, x, pattern);
    if (at == SIZE_MAX) { return 0; }
    for (const char *p = layout; p[0] != '\0' && p[1] != '\0' && slices < 2; p += 2) {
        if (p[0] == 'c' || p[0] == 'r') { pos[slices] = (size_t)(p[1] - '0'); cx[slices] = p[0] == 'c'; ++slices; }
    }
    pattern[strlen(layout) / 2] = '\0';
    for (size_t j = 0; j + 1 < slices; ++j) {
        if (at == count || !(replay_args[at] >= 0 && replay_args[at] <= REPLAY_CELLS)) { return 0; }
        len[j] = (size_t)replay_args[at++] * (cx[j] ? 2U : 1U);
    }
    for (size_t j = 0; j < slices; ++j) {
        size_t n = j + 1 == slices ? count - at : len[j];
        if (n > count - at || n > REPLAY_CELLS) { return 0; }
        replay_slice(&x[pos[j]], replay_cells[j], &replay_args[at], n, cx[j]); at += n;
    }
    return 1;
}
static int replay_same(const XLOPER12 *r, int32_t status, size_t n) {
    if (r == NULL) { return 0; }
    if (status != 0) {
        int32_t kind = rm_diamond_error_kind(status);
        return r->xltype == xltypeErr && r->val.err == (kind == 1 || kind == 2 ? xlerrNum : xlerrValue);
    }
    if (r->xltype == xltypeNum) { uint64_t b = 0; memcpy(&b, &r->val.num, sizeof(b)); return n == 1 && b == replay_want[0]; }
    if (r->xltype != xltypeMulti || (size_t)r->val.array.rows * (size_t)r->val.array.columns != n) { return 0; }
    for (size_t i = 0; i < n; ++i) {
        uint64_t b = 0; memcpy(&b, &r->val.array.lparray[i].val.num, sizeof(b));
        if (r->val.array.lparray[i].xltype != xltypeNum || b != replay_want[i]) { return 0; }
    }
    return 1;
}
/* One `R` line: 1 equal, 0 different, -1 function not registered. */
static int replay_row(HMODULE dll, char **field) {
    unsigned long number = strtoul(field[2], NULL, 10);
    if (number >= REPLAY_FUNCTIONS) { return 0; }
    char name[64]; (void)snprintf(name, sizeof(name), "xll_%s", replay_table[number][0]);
    FARPROC proc = GetProcAddress(dll, name);
    if (proc == NULL) { return -1; }
    static uint64_t raw[REPLAY_VALUES];
    size_t count = replay_hex(field[4], raw); size_t want = replay_hex(field[5], replay_want);
    if (count == SIZE_MAX || want == SIZE_MAX) { return 0; }
    for (size_t i = 0; i < count; ++i) { memcpy(&replay_args[i], &raw[i], sizeof(double)); }
    XLOPER12 x[4]; char pattern[8] = {0}; memset(x, 0, sizeof(x));
    if (!replay_build(replay_table[number][1], count, x, pattern)) { return 0; }
    const XLOPER12 *r = replay_call(proc, pattern, x);
    int same = replay_same(r, (int32_t)strtol(field[6], NULL, 10), want);
    if (!same && r != NULL) { (void)snprintf(replay_note, sizeof(replay_note), "type %u num %.17g rows %d want %lu %llx args %lu %s", r->xltype, r->val.num, r->xltype == xltypeMulti ? r->val.array.rows : 0, (unsigned long)want, (unsigned long long)replay_want[0], (unsigned long)count, pattern); }
    return same;
}
static size_t replay_fields(char **field) {
    size_t k = 0;
    for (char *p = replay_line; p != NULL && k < 8; ++k) { field[k] = p; p = strchr(p, '\t'); if (p != NULL) { *p++ = '\0'; } }
    return k;
}
static void replay_skipped(const unsigned long *skipped) {
    for (size_t i = 0; i < REPLAY_FUNCTIONS; ++i) { if (skipped[i] != 0) { (void)printf("replay: %lu rows of %s not registered yet\n", skipped[i], replay_table[i][0]); } }
}
static void replay_print(unsigned long row, unsigned long number, char *const *field) {
    const char *name = number < REPLAY_FUNCTIONS ? replay_table[number][0] : "?";
    (void)fprintf(stderr, "replay difference: row %lu function %s case %s status %s: %s\n", row, name, field[3], field[6], replay_note);
}
/* Returns the number of failures: differences, a missing file, or an END count that differs. */
static int replay(HMODULE dll, const char *path) {
    FILE *f = fopen(path, "r");
    if (f == NULL) { (void)fprintf(stderr, "replay: missing results file %s\n", path); return 1; }
    unsigned long rows = 0; unsigned long f64 = 0; unsigned long equal = 0; unsigned long differ = 0; long end = -1;
    unsigned long skipped[REPLAY_FUNCTIONS] = {0}; unsigned long unregistered = 0;
    while (fgets(replay_line, sizeof(replay_line), f) != NULL) {
        replay_line[strcspn(replay_line, "\r\n")] = '\0';
        if (strncmp(replay_line, "END ", 4) == 0) { end = strtol(replay_line + 4, NULL, 10); continue; }
        if (strncmp(replay_line, "R\t", 2) != 0) { continue; }
        ++rows;
        char *field[8] = {0}; size_t k = replay_fields(field);
        if (k < 8 || strcmp(field[1], "f64") != 0) { differ += k < 8; continue; }
        ++f64;
        int same = replay_row(dll, field);
        unsigned long number = strtoul(field[2], NULL, 10);
        if (same < 0) { ++unregistered; skipped[number < REPLAY_FUNCTIONS ? number : 0] += 1; continue; }
        if (same) { ++equal; continue; }
        if (++differ <= 10) { replay_print(rows, number, field); }
    }
    (void)fclose(f);
    replay_skipped(skipped);
    int bad_end = end < 0 || (unsigned long)end != rows;
    if (bad_end) { (void)fprintf(stderr, "replay: %lu rows, the END line says %ld\n", rows, end); }
    (void)printf("XLL replay: %lu f64 rows, %lu equal bits or mapped errors, %lu not registered, %lu differences\n", f64, equal, unregistered, differ);
    return (int)(differ > 0) + bad_end;
}

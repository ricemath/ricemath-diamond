//! Windows host substitute: registration and equal-bit UDF checks, no Excel installation.
#include <minwindef.h>
#include <libloaderapi.h>
#include <stddef.h>
#include <stdint.h>
#include <errhandlingapi.h>
#include <stringapiset.h>
#include <winnls.h>
#include <wchar.h>
#include <stdio.h>
#include <string.h>
#include "xll_abi.h"
#include "ricemath_diamond.h"
#include "replay.c" // NOLINT(bugprone-suspicious-include): the replay is one translation unit with the harness
static int failures;
enum {
#define UDF(c, id, shape, help) IDX_##c,
#include "udf_list.h"
#undef UDF
    UDF_COUNT };
static const char *const udfs[UDF_COUNT][4] = {
#define UDF(c, id, shape, help) {#c, #shape, "DIAMOND." #id, help},
#include "udf_list.h"
#undef UDF
};
static unsigned seen[UDF_COUNT];
static unsigned frees;
static int reject_coerce;
static int reject_register;
static void check(int ok) { if (!ok) { ++failures; (void)fprintf(stderr, "check failed\n"); } }
static int text_is(const XLOPER12 *v, const char *s) {
    size_t n = strlen(s);
    if (v == NULL || v->xltype != xltypeStr || v->val.str == NULL || v->val.str[0] != n) { return 0; }
    for (size_t i = 0; i < n; ++i) { if (v->val.str[i + 1] != (unsigned char)s[i]) { return 0; } }
    return 1;
}
/* Excel type text of a shape: part 1 names; else a letter per argument (B, I a double; C, R a slice). */
static void types_of(const char *shape, char *out) {
    const char *fixed = NULL;
    if (strcmp(shape, "kraus") == 0 || strcmp(shape, "trace") == 0) { fixed = "QBBQ$"; }
    if (strcmp(shape, "unitary") == 0 || strcmp(shape, "eigen") == 0) { fixed = "QBQ$"; }
    size_t n = 0;
    if (fixed != NULL) { (void)snprintf(out, 16, "%s", fixed); return; }
    out[n++] = 'Q';
    for (const char *p = shape; *p != '\0' && n < 14; ++p) { out[n++] = *p == 'B' || *p == 'I' ? 'B' : 'Q'; }
    out[n++] = '$'; out[n] = '\0';
}
static int registration(XLOPER12 **args, XLOPER12 *out) {
        unsigned matched = 0;
        for (size_t i = 0; i < UDF_COUNT; ++i) {
            char proc[64]; char types[16];
            (void)snprintf(proc, sizeof(proc), "xll_%s", udfs[i][0]);
            if (!text_is(args[1], proc)) { continue; }
            types_of(udfs[i][1], types); ++seen[i]; ++matched;
            check(text_is(args[2], types)); check(text_is(args[3], udfs[i][2])); check(text_is(args[9], udfs[i][3]));
        }
        check(matched == 1 && text_is(args[6], "ricemath diamond"));
        out->xltype = reject_register ? xltypeErr : xltypeNum; out->val.num = 1; return xlretSuccess;
}
__declspec(dllexport) int __cdecl MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *out);
int __cdecl MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *out) {
    static XCHAR name[] = {4, 't', 'e', 's', 't'};
    if (fn == xlFree) { ++frees; return xlretSuccess; }
    if (fn == xlGetName && count == 0) { out->xltype = xltypeStr; out->val.str = name; return xlretSuccess; }
    if (fn == xlCoerce && count == 2) {
        if (reject_coerce) { return 1; }
        check(args[1]->xltype == xltypeInt && args[1]->val.w == xltypeMulti);
        *out = *args[0]; return xlretSuccess;
    }
    if (fn == xlfRegister && count == 10) {
        return registration(args, out);
    }
    check(0); return 1;
}
typedef int (WINAPI *Lifecycle)(void);
typedef XLOPER12 *(WINAPI *Two)(double, XLOPER12 *);
typedef XLOPER12 *(WINAPI *Three)(double, double, XLOPER12 *);
static uint64_t bits(double x) { uint64_t b = 0; memcpy(&b, &x, sizeof(b)); return b; }
static void result_is(const XLOPER12 *v, const double *expected, size_t n) {
    check(v != NULL && v->xltype == xltypeMulti);
    if (v == NULL || v->xltype != xltypeMulti) { return; }
    check(v->val.array.rows == (int32_t)n && v->val.array.columns == 1);
    for (size_t i = 0; i < n; ++i) { check(v->val.array.lparray[i].xltype == xltypeNum && bits(v->val.array.lparray[i].val.num) == bits(expected[i])); }
}
#define VERIFY_COMPLEX(n) for (size_t k = 0; k < (n); ++k) { expected[2*k] = output[k].re; expected[2*k+1] = output[k].im; }
#define TEST_kraus(c) Three f = NULL; memcpy((void *)&f, (const void *)&proc, sizeof(f)); check(rm_diamond_##c(2, 2, a, 4, output, 16, NULL) == 0); VERIFY_COMPLEX(16) result_is(f(2, 2, &input), expected, 32); check(f(0, 2, &input)->val.err == xlerrNum)
#define TEST_trace(c) Three f = NULL; memcpy((void *)&f, (const void *)&proc, sizeof(f)); check(rm_diamond_##c(1, 2, a, 4, output, 1, NULL) == 0); VERIFY_COMPLEX(1) result_is(f(1, 2, &input), expected, 2); check(f(0, 2, &input)->val.err == xlerrNum)
#define TEST_unitary(c) Two f = NULL; memcpy((void *)&f, (const void *)&proc, sizeof(f)); check(rm_diamond_##c(2, a, 4, output, 16, NULL) == 0); VERIFY_COMPLEX(16) result_is(f(2, &input), expected, 32); check(f(0, &input)->val.err == xlerrNum)
#define TEST_eigen(c) Two f = NULL; memcpy((void *)&f, (const void *)&proc, sizeof(f)); check(rm_diamond_##c(2, a, 4, expected, 2, NULL) == 0); result_is(f(2, &input), expected, 2); check(f(0, &input)->val.err == xlerrNum); reject_coerce = 1; check(f(2, &input)->val.err == xlerrValue); reject_coerce = 0; check(f(1.5, &input)->val.err == xlerrNum); input.val.array.columns = 3; check(f(2, &input)->val.err == xlerrNum); input.val.array.columns = 4; cells[0].xltype = xltypeStr; check(f(2, &input)->val.err == xlerrValue); input.val.array.rows = 1048576; check(f(2, &input)->val.err == xlerrNum)

#define NONE(c) (void)expected; (void)input; (void)a
#define TEST_R NONE
#define TEST_RR NONE
#define TEST_CC NONE
#define TEST_IC NONE
#define TEST_IR NONE
#define TEST_BR NONE
#define TEST_RI NONE
#define TEST_ICB NONE
#define TEST_BRI NONE
#define TEST_ICC NONE
#define TEST_IRR NONE
#define TEST_BCC NONE
#define TEST_BRR NONE
#define TEST_IIC NONE
#define TEST_IICC NONE
#define TEST_IBCC NONE
#define TEST_BIRR NONE
#define TEST_IBB NONE
#define TEST_BIBB NONE
#define UDF(c, id, shape, help) static void test_##c(HMODULE dll) { \
rm_diamond_complex a[] = {{1, 0}, {0, 0}, {0, 0}, {1, 0}}; rm_diamond_complex output[256]; (void)output; \
    double expected[512] = {0}; \
    XLOPER12 cells[8] = {0}; XLOPER12 input = {0}; \
    for (size_t i = 0; i < 4; ++i) { cells[2*i].xltype = xltypeNum; cells[2*i].val.num = a[i].re; cells[2*i+1].xltype = xltypeNum; cells[2*i+1].val.num = a[i].im; } \
    input.xltype = xltypeMulti; input.val.array.lparray = cells; input.val.array.rows = 2; input.val.array.columns = 4; \
 FARPROC proc = GetProcAddress(dll, "xll_" #c); check(proc != NULL); \
 if (proc != NULL) { TEST_##shape(c); } \
}
#include "udf_list.h"
#undef UDF
/* Every C export of the header (no _f32 twin, no error or version helper) needs a UDF row. */
static void coverage(void) {
    static char line[1024]; size_t exports = 0;
    FILE *f = fopen("capi/include/ricemath_diamond.h", "r");
    check(f != NULL);
    if (f == NULL) { (void)fprintf(stderr, "coverage: capi/include/ricemath_diamond.h not found\n"); return; }
    while (fgets(line, sizeof(line), f) != NULL) {
        const char *start = strstr(line, "int32_t rm_diamond_"); const char *open = strchr(line, '(');
        if (start != line || open == NULL || strstr(line, "(*") != NULL) { continue; }
        char name[64] = {0}; size_t n = (size_t)(open - (start + 19));
        if (n == 0 || n >= sizeof(name)) { continue; }
        memcpy(name, start + 19, n);
        if ((n > 4 && strcmp(name + n - 4, "_f32") == 0) || strncmp(name, "error_", 6) == 0) { continue; }
        int found = 0; ++exports;
        for (size_t i = 0; i < UDF_COUNT; ++i) { found |= strcmp(udfs[i][0], name) == 0; }
        if (!found) { ++failures; (void)fprintf(stderr, "coverage: C export rm_diamond_%s has no UDF row\n", name); }
    }
    (void)fclose(f);
    (void)printf("XLL coverage: %lu C exports in scope, %d UDF rows\n", (unsigned long)exports, UDF_COUNT);
}
int main(int argc, char **argv) {
    check(rm_diamond_error_kind(0) == 0);
    wchar_t path[1024];
    if (argc < 2 || MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 1; }
    HMODULE dll = LoadLibraryW(path);
    if (dll == NULL) { (void)fprintf(stderr, "LoadLibrary: %lu\n", GetLastError()); return 1; }
    Lifecycle open_fn = NULL; Lifecycle close_fn = NULL;
    FARPROC proc = GetProcAddress(dll, "xlAutoOpen"); memcpy((void *)&open_fn, (const void *)&proc, sizeof(open_fn));
    proc = GetProcAddress(dll, "xlAutoClose"); memcpy((void *)&close_fn, (const void *)&proc, sizeof(close_fn));
    check(open_fn != NULL && close_fn != NULL);
    if (open_fn == NULL || close_fn == NULL) { (void)FreeLibrary(dll); return 1; }
    check(open_fn() == 1);
    for (size_t i = 0; i < UDF_COUNT; ++i) { check(seen[i] == 1); }
    coverage();
    if (argc < 3) { (void)fprintf(stderr, "replay: missing results file argument\n"); ++failures; } else { failures += replay(dll, argv[2]); }
#define UDF(c, id, shape, help) test_##c(dll);
#include "udf_list.h"
#undef UDF
    reject_register = 1; check(open_fn() == 0); check(close_fn() == 1); check(frees >= 6);
    check(FreeLibrary(dll) != 0);
    (void)printf("XLL harness: %d registrations, 4 direct equal-bit UDFs, invalid inputs: %d failures\n", UDF_COUNT, failures);
    return failures == 0 ? 0 : 1;
}

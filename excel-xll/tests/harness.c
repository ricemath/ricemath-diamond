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
static int failures;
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
/* Expected type text of each shape: B for a double or checked integer, Q for a slice and the result, $ thread safe. */
#define TYPE_kraus "QBBQ$"
#define TYPE_unitary "QBQ$"
#define TYPE_trace "QBBQ$"
#define TYPE_eigen "QBQ$"
#define TYPE_dA "QBQ$"
#define TYPE_ddAA "QBBQQ$"
#define TYPE_dpAA "QBBQQ$"
#define TYPE_dAp "QBQB$"
#define TYPE_dAA "QBQQ$"
#define TYPE_nR "QBQ$"
#define TYPE_nRR "QBQQ$"
#define TYPE_RR "QQQ$"
#define TYPE_dpq "QBBB$"
#define TYPE_R "QQ$"
#define TYPE_CC "QQQ$"
#define TYPE_pR "QBQ$"
#define TYPE_pCC "QBQQ$"
#define TYPE_Rk "QQB$"
#define TYPE_pRk "QBQB$"
#define TYPE_Rn "QQ$"
#define TYPE_pnRR "QBBQQ$"
#define TYPE_pdpq "QBBBB$"
#define TYPE_pRR "QBQQ$"
#define TYPE_bounds "QBBQ$"
#define TYPE_bounds2 "QBBQQ$"
#define TYPE_eig "QBQ$"
#define TYPE_sqrt "QBQ$"
#define TYPE_wchoi "QBQ$"
#define TYPE_twirl "QBQ$"
#define TYPE_ptm "QBQ$"
enum {
#define UDF(c, id, shape, help) INDEX_##c,
#include "udf_list.h"
#undef UDF
    UDF_COUNT
};
static unsigned seen[UDF_COUNT];
static int registration(XLOPER12 **args, XLOPER12 *out) {
        static const char *const rows[][4] = {
#define UDF(c, id, shape, help) {"xll_" #c, TYPE_##shape, "DIAMOND." #id, help},
#include "udf_list.h"
#undef UDF
        };
        unsigned matched = 0;
        for (size_t i = 0; i < UDF_COUNT; ++i) {
            if (!text_is(args[1], rows[i][0])) { continue; }
            ++seen[i]; ++matched; check(text_is(args[2], rows[i][1])); check(text_is(args[3], rows[i][2])); check(text_is(args[9], rows[i][3]));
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

/* Part 2 shapes: the equal-bit checks of valid inputs come from the replay of the results file. */
#define TEST_NONE(c) (void)input; (void)expected; (void)proc
#define TEST_dA TEST_NONE
#define TEST_ddAA TEST_NONE
#define TEST_dpAA TEST_NONE
#define TEST_dAp TEST_NONE
#define TEST_dAA TEST_NONE
#define TEST_nR TEST_NONE
#define TEST_nRR TEST_NONE
#define TEST_RR TEST_NONE
#define TEST_dpq TEST_NONE
#define TEST_R TEST_NONE
#define TEST_CC TEST_NONE
#define TEST_pR TEST_NONE
#define TEST_pCC TEST_NONE
#define TEST_Rk TEST_NONE
#define TEST_pRk TEST_NONE
#define TEST_Rn TEST_NONE
#define TEST_pnRR TEST_NONE
#define TEST_pdpq TEST_NONE
#define TEST_pRR TEST_NONE
#define TEST_bounds TEST_NONE
#define TEST_bounds2 TEST_NONE
#define TEST_eig TEST_NONE
#define TEST_sqrt TEST_NONE
#define TEST_wchoi TEST_NONE
#define TEST_twirl TEST_NONE
#define TEST_ptm TEST_NONE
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
int xll_docs(HMODULE dll, const char *path);
int xll_replay(HMODULE dll, const char *path, unsigned char *valid, size_t count);
const char *xll_replay_name(size_t number);
/* The number forms of this language come with their own task. */
static int deferred_number_form(HMODULE dll, const char *name) {
    static const char *const endings[] = {"_f32", "_ratio", "_i64"};
    size_t len = strlen(name);
    for (size_t i = 0; i < sizeof(endings) / sizeof(endings[0]); ++i) {
        size_t suffix = strlen(endings[i]);
        if (len > suffix && strcmp(name + len - suffix, endings[i]) == 0) {
            char base[96];
            if (len - suffix >= sizeof(base)) { return 0; }
            memcpy(base, name, len - suffix); base[len - suffix] = '\0';
            return GetProcAddress(dll, base) != NULL;
        }
    }
    return 0;
}
/* Every other numeric C export must have a UDF. */
static void exports_have_rows(HMODULE dll, const char *header) {
    FILE *file = fopen(header, "r"); char text[1024]; size_t n = 0;
    check(file != NULL);
    if (file == NULL) { (void)fprintf(stderr, "no header %s\n", header); return; }
    while (fgets(text, (int)sizeof(text), file) != NULL) {
        const char *p = strstr(text, " rm_diamond_"); const char *paren = p == NULL ? NULL : strchr(p, '(');
        if (strncmp(text, "int32_t rm_diamond_", 19) != 0 || paren == NULL || (size_t)(paren - p) > 80) { continue; }
        char name[96] = "xll_"; memcpy(name + 4, p + 12, (size_t)(paren - p) - 12); name[4 + (size_t)(paren - p) - 12] = '\0';
        if (strcmp(name, "xll_error_kind") == 0 || deferred_number_form(dll, name)) { continue; }
        ++n;
        if (GetProcAddress(dll, name) == NULL) { ++failures; (void)fprintf(stderr, "no UDF row for C export rm_diamond_%s\n", name + 4); }
    }
    (void)fclose(file);
    check(n == UDF_COUNT);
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
#define UDF(c, id, shape, help) test_##c(dll);
#include "udf_list.h"
#undef UDF
    exports_have_rows(dll, argc > 4 ? argv[4] : "capi/include/ricemath_diamond.h");
    unsigned char valid[64] = {0};
    check(argc > 2 && xll_replay(dll, argv[2], valid, 64) == 0);
    for (size_t i = 0; xll_replay_name(i) != NULL; ++i) {
        if (!valid[i]) { ++failures; (void)fprintf(stderr, "no equal-bit valid input for %s\n", xll_replay_name(i)); }
    }
    failures += xll_docs(dll, argc > 5 ? argv[5] : "docs/excel-xll.md");
    reject_register = 1; check(open_fn() == 0); check(close_fn() == 1); check(frees >= 6);
    check(FreeLibrary(dll) != 0);
    (void)printf("XLL harness: %d registrations, replayed UDFs, invalid inputs: %d failures\n", UDF_COUNT, failures);
    return failures == 0 ? 0 : 1;
}

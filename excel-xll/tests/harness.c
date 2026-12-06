//! Windows host substitute: registration and equal-bit UDF checks, no Excel installation.
#include <windows.h> // NOLINT(misc-include-cleaner): Windows umbrella supplies prerequisites for platform headers.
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
#include "ricemath_diamond.h" // NOLINT(misc-include-cleaner): C API declarations are consumed by X-macro tests.
static int failures;
static unsigned seen[4];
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
enum { INDEX_kraus = 0, INDEX_unitary = 1, INDEX_trace = 2, INDEX_eigen = 3 };
static int registration(XLOPER12 **args, XLOPER12 *out) {
        unsigned matched = 0;
#define UDF(c, id, shape, help) if (text_is(args[1], "xll_" #c)) { ++seen[INDEX_##shape]; ++matched; check(text_is(args[2], types)); check(text_is(args[3], "DIAMOND." #id)); check(text_is(args[9], help)); }
        const char *types = "QBBQ$";
#define TWO(c, id, shape, help) UDF(c, id, shape, help)
        TWO(choi_from_kraus, CHOI_FROM_KRAUS, kraus, "Construct the dimensionless Choi matrix from Kraus operators.")
        types = "QBQ$";
        UDF(choi_of_unitary, CHOI_OF_UNITARY, unitary, "Construct the dimensionless Choi matrix of a unitary channel.")
        types = "QBBQ$";
        UDF(choi_output_trace, CHOI_OUTPUT_TRACE, trace, "Trace out the output of a dimensionless Choi matrix.")
        types = "QBQ$";
        UDF(hermitian_eigenvalues, HERMITIAN_EIGENVALUES, eigen, "Return the ascending eigenvalues of a Hermitian matrix (units of a).")
#undef TWO
#undef UDF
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
int main(int argc, char **argv) {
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
    for (size_t i = 0; i < 4; ++i) { check(seen[i] == 1); }
#define UDF(c, id, shape, help) test_##c(dll);
#include "udf_list.h"
#undef UDF
    reject_register = 1; check(open_fn() == 0); check(close_fn() == 1); check(frees >= 6);
    check(FreeLibrary(dll) != 0);
    (void)printf("XLL harness: 4 registrations, 4 equal-bit UDFs, invalid inputs: %d failures\n", failures);
    return failures == 0 ? 0 : 1;
}

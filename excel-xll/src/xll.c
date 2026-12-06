/* Copyright (c) Kevin J. Rice. Native Excel adapter; all mathematics is in capi. */
#include <windows.h> // NOLINT(misc-include-cleaner): Windows umbrella supplies prerequisites for platform headers.
#include <minwindef.h>
#include <libloaderapi.h>
#include <stddef.h>
#include <stdint.h>
#include <math.h>
#include <string.h>
#include "xll_abi.h"
#include "ricemath_diamond.h"
#define EXPORT __declspec(dllexport)
static XllCallback callback;
static _Thread_local XLOPER12 result;
static _Thread_local XLOPER12 cells[512];
static int excel12v(int fn, XLOPER12 *out, int count, XLOPER12 **args) {
    return callback == NULL ? 32 : callback(fn, count, args, out);
}
static XLOPER12 *error(int code) { result.xltype = xltypeErr; result.val.err = code; return &result; }
static XLOPER12 *status(int32_t code) {
    int32_t kind = rm_diamond_error_kind(code);
    return error(kind == 1 || kind == 2 ? xlerrNum : xlerrValue);
}
static size_t dimension(double d) { return d >= 1 && d <= 16 && d == floor(d) ? (size_t)d : 0; }
static int input_complex(XLOPER12 *input, rm_diamond_complex *out, size_t *len) {
    XLOPER12 multi = {0}; XLOPER12 type = {0}; type.xltype = xltypeInt; type.val.w = xltypeMulti;
    XLOPER12 *args[] = {input, &type};
    if (input == NULL || excel12v(xlCoerce, &multi, 2, args) != xlretSuccess) { return xlerrValue; }
    int ok = xlerrNum;
    if ((multi.xltype & 0xfffU) == xltypeMulti && multi.val.array.lparray != NULL && multi.val.array.rows > 0 && multi.val.array.columns > 0) {
        uint64_t n = (uint64_t)multi.val.array.rows * (uint64_t)multi.val.array.columns;
        if (n <= 512 && n % 2 == 0) {
            ok = 0; *len = (size_t)n / 2;
            for (size_t i = 0; i < (size_t)n; ++i) {
                const XLOPER12 *v = &multi.val.array.lparray[i];
                if (v->xltype != xltypeNum) { ok = xlerrValue; break; }
                if (i % 2 == 0) { out[i / 2].re = v->val.num; } else { out[i / 2].im = v->val.num; }
            }
        }
    }
    XLOPER12 *free_args[] = {&multi}; (void)excel12v(xlFree, NULL, 1, free_args); return ok;
}
static XLOPER12 *run(int shape, double di, double dout, XLOPER12 *input) {
    size_t d = dimension(di); size_t e = dimension(dout); size_t len = 0; size_t n = 0;
    rm_diamond_complex a[256] = {{0}}; rm_diamond_complex b[256] = {{0}}; double values[16] = {0}; int32_t code = 0;
    if (d == 0 || e == 0 || (shape != 3 && d * e > 16)) { return error(xlerrNum); }
    int input_error = input_complex(input, a, &len); if (input_error != 0) { return error(input_error); }
    switch (shape) {
    case 0: n = d*e*d*e; code = rm_diamond_choi_from_kraus(d, e, a, len, b, n, NULL); break;
    case 1: n = d*d*d*d; code = rm_diamond_choi_of_unitary(d, a, len, b, n, NULL); break;
    case 2: n = d*d; code = rm_diamond_choi_output_trace(d, e, a, len, b, n, NULL); break;
    default: n = d; code = rm_diamond_hermitian_eigenvalues(d, a, len, values, n, NULL); break;
    }
    if (code != 0) { return status(code); }
    size_t count = shape == 3 ? n : 2*n;
    if (count > 512) { return error(xlerrValue); }
    for (size_t i = 0; i < count; ++i) {
        cells[i].xltype = xltypeNum;
        if (shape == 3) { if (i >= 16) { return error(xlerrValue); } cells[i].val.num = values[i]; }
        else { cells[i].val.num = i % 2 == 0 ? b[i/2].re : b[i/2].im; }
    }
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = (int32_t)count; result.val.array.columns = 1; return &result;
}
#define SHAPE_kraus(c) EXPORT XLOPER12 *WINAPI xll_##c(double d, double e, XLOPER12 *a); EXPORT XLOPER12 *WINAPI xll_##c(double d, double e, XLOPER12 *a) { return run(0, d, e, a); }
#define SHAPE_unitary(c) EXPORT XLOPER12 *WINAPI xll_##c(double d, XLOPER12 *a); EXPORT XLOPER12 *WINAPI xll_##c(double d, XLOPER12 *a) { return run(1, d, d, a); }
#define SHAPE_trace(c) EXPORT XLOPER12 *WINAPI xll_##c(double d, double e, XLOPER12 *a); EXPORT XLOPER12 *WINAPI xll_##c(double d, double e, XLOPER12 *a) { return run(2, d, e, a); }
#define SHAPE_eigen(c) EXPORT XLOPER12 *WINAPI xll_##c(double d, XLOPER12 *a); EXPORT XLOPER12 *WINAPI xll_##c(double d, XLOPER12 *a) { return run(3, d, 1, a); }
#define UDF(c, id, shape, help) SHAPE_##shape(c)
#include "udf_list.h"
#undef UDF
static XLOPER12 text(const char *s, XCHAR *buffer) {
    size_t n = strlen(s); if (n > 255) { n = 255; }
    buffer[0] = (XCHAR)n;
    for (size_t i = 0; i < n; ++i) { buffer[i+1] = (unsigned char)s[i]; }
    XLOPER12 v = {0}; v.xltype = xltypeStr; v.val.str = buffer; return v;
}
static int register_udf(const XLOPER12 *name, const char *proc, const char *types, const char *id, const char *help) {
    XCHAR buffers[8][256]; XLOPER12 v[10] = {0}; XLOPER12 registered = {0}; XLOPER12 *args[10];
    const char *strings[] = {proc, types, id, "", "ricemath diamond", "", "", help};
    v[0] = *name; v[5].xltype = xltypeNum; v[5].val.num = 1;
    for (size_t i = 0; i < 8; ++i) { size_t j = i < 4 ? i+1 : i+2; v[j] = text(strings[i], buffers[i]); }
    for (size_t i = 0; i < 10; ++i) { args[i] = &v[i]; }
    return excel12v(xlfRegister, &registered, 10, args) == xlretSuccess && registered.xltype == xltypeNum;
}
EXPORT int WINAPI xlAutoOpen(void);
EXPORT int WINAPI xlAutoOpen(void) {
    FARPROC proc = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12"); memcpy((void *)&callback, (const void *)&proc, sizeof(callback));
    if (callback == NULL) { return 0; }
    XLOPER12 name = {0}; if (excel12v(xlGetName, &name, 0, NULL) != xlretSuccess) { return 0; }
    int ok = 1;
#define TYPE_kraus "QBBQ$"
#define TYPE_unitary "QBQ$"
#define TYPE_trace "QBBQ$"
#define TYPE_eigen "QBQ$"
#define UDF(c, id, shape, help) if (ok) { ok = register_udf(&name, "xll_" #c, TYPE_##shape, "DIAMOND." #id, help); }
#include "udf_list.h"
#undef UDF
    XLOPER12 *args[] = {&name}; (void)excel12v(xlFree, NULL, 1, args); return ok;
}
EXPORT int WINAPI xlAutoClose(void);
EXPORT int WINAPI xlAutoClose(void) { return 1; }
EXPORT XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
EXPORT XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR buffer[256];
    if (action == NULL || !((action->xltype == xltypeNum && action->val.num == 1) || (action->xltype == xltypeInt && action->val.w == 1))) { return error(xlerrValue); }
    result = text("ricemath diamond", buffer); return &result;
}

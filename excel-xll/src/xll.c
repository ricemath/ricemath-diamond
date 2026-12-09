/* Copyright (c) Kevin J. Rice. Native Excel adapter; all mathematics is in capi. */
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
/* Part 2: two slices at most, each read row by row into lst_r (and, for complex, lst_c). */
enum { CAP = 512, OUT_CELLS = 4096 };
static _Thread_local double lst_r[2][CAP];
static _Thread_local rm_diamond_complex lst_c[2][CAP / 2];
static _Thread_local size_t lst_n[2];
static _Thread_local double out_r[OUT_CELLS];
static _Thread_local rm_diamond_complex out_c[OUT_CELLS / 2];
static _Thread_local XLOPER12 wide[OUT_CELLS];
static int read_list(XLOPER12 *input, double *out, size_t *len) {
    *len = 0;
    if (input != NULL && (input->xltype == xltypeMissing || input->xltype == xltypeNil)) { return 0; }
    XLOPER12 multi = {0}; XLOPER12 type = {0}; type.xltype = xltypeInt; type.val.w = xltypeMulti;
    XLOPER12 *args[] = {input, &type};
    if (input == NULL || excel12v(xlCoerce, &multi, 2, args) != xlretSuccess) { return xlerrValue; }
    int ok = xlerrNum;
    if ((multi.xltype & 0xfffU) == xltypeMulti && multi.val.array.lparray != NULL && multi.val.array.rows > 0 && multi.val.array.columns > 0) {
        uint64_t n = (uint64_t)multi.val.array.rows * (uint64_t)multi.val.array.columns;
        if (n <= CAP) {
            ok = 0; *len = (size_t)n;
            for (size_t i = 0; i < (size_t)n; ++i) {
                const XLOPER12 *v = &multi.val.array.lparray[i];
                if (v->xltype != xltypeNum) { ok = xlerrValue; break; }
                out[i] = v->val.num;
            }
        }
    }
    XLOPER12 *free_args[] = {&multi}; (void)excel12v(xlFree, NULL, 1, free_args); return ok;
}
/* Reads slice k; cplx makes re, im pairs (an odd count is #NUM!). */
static int slice(size_t k, XLOPER12 *input, int cplx) {
    int e = read_list(input, lst_r[k], &lst_n[k]);
    if (e != 0 || !cplx) { return e; }
    if (lst_n[k] % 2 != 0) { return xlerrNum; }
    lst_n[k] /= 2;
    for (size_t i = 0; i < lst_n[k]; ++i) { lst_c[k][i].re = lst_r[k][2*i]; lst_c[k][i].im = lst_r[k][2*i+1]; }
    return 0;
}
static int whole(double x, double max, size_t *out) {
    if (!(x >= 0 && x <= max && x == floor(x))) { return 0; }
    *out = (size_t)x; return 1;
}
static XLOPER12 *number(int32_t code, double v) {
    if (code != 0) { return status(code); }
    result.xltype = xltypeNum; result.val.num = v; return &result;
}
static XLOPER12 *cells_of(int32_t code, const double *v, size_t n, int32_t rows) {
    if (code != 0) { return status(code); }
    for (size_t i = 0; i < n; ++i) { wide[i].xltype = xltypeNum; wide[i].val.num = v[i]; }
    result.xltype = xltypeMulti; result.val.array.lparray = wide;
    result.val.array.rows = rows < 0 ? (int32_t)n : rows; result.val.array.columns = rows < 0 ? 1 : (int32_t)n; return &result;
}
static XLOPER12 *bounds(int32_t code, rm_diamond_bounds b) { const double v[2] = {b.lower, b.upper}; return cells_of(code, v, 2, 1); }
static XLOPER12 *complex_column(int32_t code, size_t offset, size_t n) {
    for (size_t i = 0; i < n && code == 0; ++i) { out_r[offset+2*i] = out_c[i].re; out_r[offset+2*i+1] = out_c[i].im; }
    return cells_of(code, out_r, offset + 2*n, -1);
}
#define FN(c, params) EXPORT XLOPER12 *WINAPI xll_##c params; EXPORT XLOPER12 *WINAPI xll_##c params
#define SIZE(x, out) if (!whole((x), 2147483647.0, (out))) { return error(xlerrNum); }
#define DIM(x, out) if (!whole((x), 16, (out))) { return error(xlerrNum); }
#define COPIES(x, out) if (!whole((x), 4294967295.0, (out))) { return error(xlerrNum); }
#define SLICE(k, x, cplx) { int e_ = slice(k, x, cplx); if (e_ != 0) { return error(e_); } }
#define C0 lst_c[0], lst_n[0]
#define C1 lst_c[1], lst_n[1]
#define R0 lst_r[0], lst_n[0]
#define R1 lst_r[1], lst_n[1]
#define SCALAR(call) double v = 0; int32_t code_ = (call); return number(code_, v)
#define SHAPE_dA(c) FN(c, (double d, XLOPER12 *a)) { size_t n = 0; SIZE(d, &n) SLICE(0, a, 1) SCALAR(rm_diamond_##c(n, C0, &v, NULL)); }
#define SHAPE_ddAA(c) FN(c, (double di, double dout, XLOPER12 *a, XLOPER12 *b)) { size_t m = 0; SIZE(di, &m) size_t n = 0; SIZE(dout, &n) SLICE(0, a, 1) SLICE(1, b, 1) SCALAR(rm_diamond_##c(m, n, C0, C1, &v, NULL)); }
#define SHAPE_dpAA(c) FN(c, (double d, double p, XLOPER12 *a, XLOPER12 *b)) { size_t n = 0; SIZE(d, &n) SLICE(0, a, 1) SLICE(1, b, 1) SCALAR(rm_diamond_##c(n, p, C0, C1, &v, NULL)); }
#define SHAPE_dAp(c) FN(c, (double d, XLOPER12 *a, double p)) { size_t n = 0; SIZE(d, &n) SLICE(0, a, 1) SCALAR(rm_diamond_##c(n, C0, p, &v, NULL)); }
#define SHAPE_dAA(c) FN(c, (double d, XLOPER12 *a, XLOPER12 *b)) { size_t n = 0; SIZE(d, &n) SLICE(0, a, 1) SLICE(1, b, 1) SCALAR(rm_diamond_##c(n, C0, C1, &v, NULL)); }
#define SHAPE_nR(c) FN(c, (double d, XLOPER12 *a)) { size_t n = 0; SIZE(d, &n) SLICE(0, a, 0) SCALAR(rm_diamond_##c(n, R0, &v, NULL)); }
#define SHAPE_nRR(c) FN(c, (double d, XLOPER12 *a, XLOPER12 *b)) { size_t n = 0; SIZE(d, &n) SLICE(0, a, 0) SLICE(1, b, 0) SCALAR(rm_diamond_##c(n, R0, R1, &v, NULL)); }
#define SHAPE_RR(c) FN(c, (XLOPER12 *a, XLOPER12 *b)) { SLICE(0, a, 0) SLICE(1, b, 0) SCALAR(rm_diamond_##c(R0, R1, &v, NULL)); }
#define SHAPE_dpq(c) FN(c, (double d, double p, double q)) { size_t n = 0; SIZE(d, &n) SCALAR(rm_diamond_##c(n, p, q, &v, NULL)); }
#define SHAPE_R(c) FN(c, (XLOPER12 *a)) { SLICE(0, a, 0) SCALAR(rm_diamond_##c(R0, &v, NULL)); }
#define SHAPE_CC(c) FN(c, (XLOPER12 *a, XLOPER12 *b)) { SLICE(0, a, 1) SLICE(1, b, 1) SCALAR(rm_diamond_##c(C0, C1, &v, NULL)); }
#define SHAPE_pR(c) FN(c, (double p, XLOPER12 *a)) { SLICE(0, a, 0) SCALAR(rm_diamond_##c(p, R0, &v, NULL)); }
#define SHAPE_pCC(c) FN(c, (double p, XLOPER12 *a, XLOPER12 *b)) { SLICE(0, a, 1) SLICE(1, b, 1) SCALAR(rm_diamond_##c(p, C0, C1, &v, NULL)); }
#define SHAPE_Rk(c) FN(c, (XLOPER12 *a, double k)) { size_t m = 0; COPIES(k, &m) SLICE(0, a, 0) SCALAR(rm_diamond_##c(R0, (uint32_t)m, &v, NULL)); }
#define SHAPE_pRk(c) FN(c, (double p, XLOPER12 *a, double k)) { size_t m = 0; COPIES(k, &m) SLICE(0, a, 0) SCALAR(rm_diamond_##c(p, R0, (uint32_t)m, &v, NULL)); }
#define SHAPE_Rn(c) FN(c, (XLOPER12 *a)) { SLICE(0, a, 0) uint32_t v = 0; int32_t code = rm_diamond_##c(R0, &v, NULL); return number(code, (double)v); }
#define SHAPE_pnRR(c) FN(c, (double p, double d, XLOPER12 *a, XLOPER12 *b)) { size_t n = 0; SIZE(d, &n) SLICE(0, a, 0) SLICE(1, b, 0) SCALAR(rm_diamond_##c(p, n, R0, R1, &v, NULL)); }
#define SHAPE_pdpq(c) FN(c, (double w, double d, double p, double q)) { size_t n = 0; SIZE(d, &n) SCALAR(rm_diamond_##c(w, n, p, q, &v, NULL)); }
#define SHAPE_pRR(c) FN(c, (double p, XLOPER12 *a, XLOPER12 *b)) { SLICE(0, a, 0) SLICE(1, b, 0) SCALAR(rm_diamond_##c(p, R0, R1, &v, NULL)); }
#define SHAPE_bounds(c) FN(c, (double di, double dout, XLOPER12 *a)) { size_t m = 0; SIZE(di, &m) size_t n = 0; SIZE(dout, &n) SLICE(0, a, 1) rm_diamond_bounds b = {0, 0}; int32_t code_ = rm_diamond_##c(m, n, C0, &b, NULL); return bounds(code_, b); }
#define SHAPE_bounds2(c) FN(c, (double di, double dout, XLOPER12 *a, XLOPER12 *x)) { size_t m = 0; SIZE(di, &m) size_t n = 0; SIZE(dout, &n) SLICE(0, a, 1) SLICE(1, x, 1) rm_diamond_bounds b = {0, 0}; int32_t code_ = rm_diamond_##c(m, n, C0, C1, &b, NULL); return bounds(code_, b); }
#define SHAPE_eig(c) FN(c, (double d, XLOPER12 *a)) { size_t n = 0; DIM(d, &n) SLICE(0, a, 1) return complex_column(rm_diamond_##c(n, C0, out_r, n, out_c, n*n, NULL), n, n*n); }
#define SHAPE_sqrt(c) FN(c, (double d, XLOPER12 *a)) { size_t n = 0; DIM(d, &n) SLICE(0, a, 1) return complex_column(rm_diamond_##c(n, C0, out_c, n*n, NULL), 0, n*n); }
#define SHAPE_wchoi(c) FN(c, (double d, XLOPER12 *a)) { size_t n = 0; DIM(d, &n) SLICE(0, a, 0) return complex_column(rm_diamond_##c(n, R0, out_c, n*n*n*n, NULL), 0, n*n*n*n); }
#define SHAPE_twirl(c) FN(c, (double d, XLOPER12 *a)) { size_t n = 0; DIM(d, &n) if (n > 4) { return error(xlerrNum); } SLICE(0, a, 1) size_t m = (size_t)1 << (2*n); return cells_of(rm_diamond_##c(n, C0, out_r, m, NULL), out_r, m, -1); }
#define SHAPE_ptm(c) FN(c, (double d, XLOPER12 *a)) { size_t n = 0; DIM(d, &n) if (n > 3) { return error(xlerrNum); } SLICE(0, a, 1) size_t m = (size_t)1 << (4*n); return cells_of(rm_diamond_##c(n, C0, out_r, m, NULL), out_r, m, -1); }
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
    static const char *const rows[][4] = {
#define UDF(c, id, shape, help) {"xll_" #c, TYPE_##shape, "DIAMOND." #id, help},
#include "udf_list.h"
#undef UDF
    };
    for (size_t i = 0; ok && i < sizeof(rows) / sizeof(rows[0]); ++i) { ok = register_udf(&name, rows[i][0], rows[i][1], rows[i][2], rows[i][3]); }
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

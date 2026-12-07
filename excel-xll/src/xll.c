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
static _Thread_local XLOPER12 cells[1024];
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
/* Shape letters in Excel order: B a double, C a complex slice (re, im pairs row by row), R a real slice. */
enum {
#define UDF(c, id, shape, help) ID_##c,
#include "udf_list.h"
#undef UDF
    CAP = 512 };
static _Thread_local double reals[2][CAP];
static _Thread_local rm_diamond_complex pairs[2][CAP / 2];
static _Thread_local double values[1024];
static _Thread_local rm_diamond_complex outs[512];
static int input_reals(XLOPER12 *input, double *out, size_t *len) {
    XLOPER12 multi = {0}; XLOPER12 type = {0}; type.xltype = xltypeInt; type.val.w = xltypeMulti;
    XLOPER12 *args[] = {input, &type};
    if (input == NULL || excel12v(xlCoerce, &multi, 2, args) != xlretSuccess) { return xlerrValue; }
    int ok = xlerrNum;
    if ((multi.xltype & 0xfffU) == xltypeMulti && multi.val.array.rows >= 0 && multi.val.array.columns >= 0) {
        uint64_t n = (uint64_t)multi.val.array.rows * (uint64_t)multi.val.array.columns;
        if (n <= CAP && (n == 0 || multi.val.array.lparray != NULL)) {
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
static int whole(double x, double max, size_t *out) {
    if (!(x >= 0 && x <= max && x == floor(x))) { return 0; }
    *out = (size_t)x; return 1;
}
static XLOPER12 *number(int32_t code, double x) {
    if (code != 0) { return status(code); }
    result.xltype = xltypeNum; result.val.num = x; return &result;
}
static XLOPER12 *fill(int32_t code, size_t nv, size_t nw, int32_t rows) {
    if (code != 0) { return status(code); }
    size_t count = nv + 2 * nw;
    if (count == 0 || count > 1024) { return error(xlerrValue); }
    for (size_t i = 0; i < count; ++i) {
        cells[i].xltype = xltypeNum;
        cells[i].val.num = i < nv ? values[i] : (i - nv) % 2 == 0 ? outs[(i - nv) / 2].re : outs[(i - nv) / 2].im;
    }
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = rows == 1 ? 1 : (int32_t)count; result.val.array.columns = rows == 1 ? (int32_t)count : 1; return &result;
}
static XLOPER12 *pair(int32_t code, rm_diamond_bounds b) { values[0] = b.lower; values[1] = b.upper; return fill(code, 2, 0, 1); }
#define INT(k, v, max) if (!whole(s[k], max, &(v))) { return error(xlerrNum); }
static XLOPER12 *go(int id, const char *shape, const double *s, XLOPER12 *q0, XLOPER12 *q1) {
    XLOPER12 *q[2] = {q0, q1}; size_t rn[2] = {0, 0}; size_t cn[2] = {0, 0}; size_t k = 0;
    for (const char *p = shape; *p != '\0' && k < 2; ++p) {
        if (*p == 'B') { continue; }
        int e = input_reals(q[k], reals[k], &rn[k]); if (e != 0) { return error(e); }
        if (*p == 'C') {
            if (rn[k] % 2 != 0) { return error(xlerrNum); }
            cn[k] = rn[k] / 2;
            for (size_t i = 0; i < cn[k]; ++i) { pairs[k][i].re = reals[k][2*i]; pairs[k][i].im = reals[k][2*i+1]; }
        }
        ++k;
    }
    const double *r0 = reals[0]; const double *r1 = reals[1]; const rm_diamond_complex *c0 = pairs[0]; const rm_diamond_complex *c1 = pairs[1];
    size_t a = 0; size_t b = 0; double x = 0; rm_diamond_bounds bd = {0, 0}; uint32_t u = 0; const double big = 2147483647.0;
    switch (id) {
    case ID_hermitian_eigen: INT(0, a, 16) return fill(rm_diamond_hermitian_eigen(a, c0, cn[0], values, a, outs, a*a, NULL), a, a*a, 0);
    case ID_psd_sqrt: INT(0, a, 16) return fill(rm_diamond_psd_sqrt(a, c0, cn[0], outs, a*a, NULL), 0, a*a, 0);
    case ID_diamond_bounds: INT(0, a, big) INT(1, b, big) return pair(rm_diamond_diamond_bounds(a, b, c0, cn[0], &bd, NULL), bd);
    case ID_diamond_distance_bounds: INT(0, a, big) INT(1, b, big) return pair(rm_diamond_diamond_distance_bounds(a, b, c0, cn[0], c1, cn[1], &bd, NULL), bd);
    case ID_trace_norm: INT(0, a, big) return number(rm_diamond_trace_norm(a, c0, cn[0], &x, NULL), x);
    case ID_operator_norm: INT(0, a, big) return number(rm_diamond_operator_norm(a, c0, cn[0], &x, NULL), x);
    case ID_helstrom_success: INT(0, a, big) return number(rm_diamond_helstrom_success(a, s[1], c0, cn[0], c1, cn[1], &x, NULL), x);
    case ID_schatten_norm: INT(0, a, big) return number(rm_diamond_schatten_norm(a, c0, cn[0], s[1], &x, NULL), x);
    case ID_state_fidelity: INT(0, a, big) return number(rm_diamond_state_fidelity(a, c0, cn[0], c1, cn[1], &x, NULL), x);
    case ID_pauli_diagonal_diamond: INT(0, a, big) return number(rm_diamond_pauli_diagonal_diamond(a, r0, rn[0], &x, NULL), x);
    case ID_pauli_channel_diamond: INT(0, a, big) return number(rm_diamond_pauli_channel_diamond(a, r0, rn[0], r1, rn[1], &x, NULL), x);
    case ID_qubit_ptm_diamond: return number(rm_diamond_qubit_ptm_diamond(r0, rn[0], r1, rn[1], &x, NULL), x);
    case ID_depolarizing_diamond: INT(0, a, big) return number(rm_diamond_depolarizing_diamond(a, s[1], s[2], &x, NULL), x);
    case ID_weyl_channel_diamond: INT(0, a, big) return number(rm_diamond_weyl_channel_diamond(a, r0, rn[0], r1, rn[1], &x, NULL), x);
    case ID_dephasing_diamond: INT(0, a, big) return number(rm_diamond_dephasing_diamond(a, s[1], s[2], &x, NULL), x);
    case ID_weyl_channel_choi: INT(0, a, 4) return fill(rm_diamond_weyl_channel_choi(a, r0, rn[0], outs, a*a*a*a, NULL), 0, a*a*a*a, 0);
    case ID_pauli_twirl: INT(0, a, big) b = (size_t)1 << (2 * (a < 2 ? a : 2)); return fill(rm_diamond_pauli_twirl(a, c0, cn[0], values, b, NULL), b, 0, 0);
    case ID_average_gate_fidelity: INT(0, a, big) return number(rm_diamond_average_gate_fidelity(a, c0, cn[0], &x, NULL), x);
    case ID_pauli_transfer_matrix: INT(0, a, big) b = (size_t)1 << (4 * (a < 2 ? a : 2)); return fill(rm_diamond_pauli_transfer_matrix(a, c0, cn[0], values, b, NULL), b, 0, 0);
    case ID_process_fidelity: INT(0, a, big) return number(rm_diamond_process_fidelity(a, c0, cn[0], &x, NULL), x);
    case ID_unitarity: INT(0, a, big) return number(rm_diamond_unitarity(a, c0, cn[0], &x, NULL), x);
    case ID_unitary_diamond_from_phases: return number(rm_diamond_unitary_diamond_from_phases(r0, rn[0], &x, NULL), x);
    case ID_unitary_diamond_qubit: return number(rm_diamond_unitary_diamond_qubit(c0, cn[0], c1, cn[1], &x, NULL), x);
    case ID_unitary_discrimination_from_phases: return number(rm_diamond_unitary_discrimination_from_phases(s[0], r0, rn[0], &x, NULL), x);
    case ID_unitary_discrimination_qubit: return number(rm_diamond_unitary_discrimination_qubit(s[0], c0, cn[0], c1, cn[1], &x, NULL), x);
    case ID_unitary_diamond_copies_from_phases: INT(0, a, 4294967295.0) return number(rm_diamond_unitary_diamond_copies_from_phases(r0, rn[0], (uint32_t)a, &x, NULL), x);
    case ID_unitary_discrimination_copies_from_phases: INT(1, a, 4294967295.0) return number(rm_diamond_unitary_discrimination_copies_from_phases(s[0], r0, rn[0], (uint32_t)a, &x, NULL), x);
    case ID_copies_for_perfect_discrimination: { int32_t code = rm_diamond_copies_for_perfect_discrimination(r0, rn[0], &u, NULL); return number(code, (double)u); }
    case ID_pauli_channel_discrimination: INT(1, a, big) return number(rm_diamond_pauli_channel_discrimination(s[0], a, r0, rn[0], r1, rn[1], &x, NULL), x);
    case ID_depolarizing_discrimination: INT(1, a, big) return number(rm_diamond_depolarizing_discrimination(s[0], a, s[2], s[3], &x, NULL), x);
    case ID_qubit_ptm_discrimination: return number(rm_diamond_qubit_ptm_discrimination(s[0], r0, rn[0], r1, rn[1], &x, NULL), x);
    case ID_diamond_lower_at: INT(0, a, big) INT(1, b, big) return number(rm_diamond_diamond_lower_at(a, b, c0, cn[0], c1, cn[1], &x, NULL), x);
    case ID_diamond_lower_product: INT(0, a, big) INT(1, b, big) return number(rm_diamond_diamond_lower_product(a, b, c0, cn[0], c1, cn[1], &x, NULL), x);
    default: return error(xlerrValue);
    }
}
#undef INT
#define DEF(c, sh, params, s0, s1, s2, s3, q0, q1) EXPORT XLOPER12 *WINAPI xll_##c params; \
    EXPORT XLOPER12 *WINAPI xll_##c params { const double s[4] = {s0, s1, s2, s3}; return go(ID_##c, sh, s, q0, q1); }
#define SHAPE_BC(c) DEF(c, "BC", (double a, XLOPER12 *x), a, 0, 0, 0, x, NULL)
#define SHAPE_BR(c) DEF(c, "BR", (double a, XLOPER12 *x), a, 0, 0, 0, x, NULL)
#define SHAPE_BBC(c) DEF(c, "BBC", (double a, double b, XLOPER12 *x), a, b, 0, 0, x, NULL)
#define SHAPE_BBCC(c) DEF(c, "BBCC", (double a, double b, XLOPER12 *x, XLOPER12 *y), a, b, 0, 0, x, y)
#define SHAPE_BBRR(c) DEF(c, "BBRR", (double a, double b, XLOPER12 *x, XLOPER12 *y), a, b, 0, 0, x, y)
#define SHAPE_BCB(c) DEF(c, "BCB", (double a, XLOPER12 *x, double b), a, b, 0, 0, x, NULL)
#define SHAPE_BRB(c) DEF(c, "BRB", (double a, XLOPER12 *x, double b), a, b, 0, 0, x, NULL)
#define SHAPE_BCC(c) DEF(c, "BCC", (double a, XLOPER12 *x, XLOPER12 *y), a, 0, 0, 0, x, y)
#define SHAPE_BRR(c) DEF(c, "BRR", (double a, XLOPER12 *x, XLOPER12 *y), a, 0, 0, 0, x, y)
#define SHAPE_RR(c) DEF(c, "RR", (XLOPER12 *x, XLOPER12 *y), 0, 0, 0, 0, x, y)
#define SHAPE_CC(c) DEF(c, "CC", (XLOPER12 *x, XLOPER12 *y), 0, 0, 0, 0, x, y)
#define SHAPE_R(c) DEF(c, "R", (XLOPER12 *x), 0, 0, 0, 0, x, NULL)
#define SHAPE_RB(c) DEF(c, "RB", (XLOPER12 *x, double a), a, 0, 0, 0, x, NULL)
#define SHAPE_BBB(c) DEF(c, "BBB", (double a, double b, double e), a, b, e, 0, NULL, NULL)
#define SHAPE_BBBB(c) DEF(c, "BBBB", (double a, double b, double e, double f), a, b, e, f, NULL, NULL)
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
#define TYPE_BC "QBQ$"
#define TYPE_BR "QBQ$"
#define TYPE_BBC "QBBQ$"
#define TYPE_BBCC "QBBQQ$"
#define TYPE_BBRR "QBBQQ$"
#define TYPE_BCB "QBQB$"
#define TYPE_BRB "QBQB$"
#define TYPE_BCC "QBQQ$"
#define TYPE_BRR "QBQQ$"
#define TYPE_RR "QQQ$"
#define TYPE_CC "QQQ$"
#define TYPE_R "QQ$"
#define TYPE_RB "QQB$"
#define TYPE_BBB "QBBB$"
#define TYPE_BBBB "QBBBB$"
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

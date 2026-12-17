/* R glue for the ricemath-diamond C library. One entry, rmd_call, runs a function by name.
 * Written from the header only. The R code checks the argument types before the call. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <string.h>
#include "ricemath_diamond.h"

typedef struct {
  size_t n, m;
  double x, y, z;
  const double *ra, *rb;
  const rm_diamond_complex *ca, *cb;
  size_t la, lb;
} Args;
typedef rm_diamond_complex Cx;
typedef rm_diamond_error_detail Det;
typedef int32_t (*Fn)(const Args *, double *, Cx *, size_t, size_t, Det *);
typedef size_t (*Sz)(const Args *);

#define N a->n
#define M a->m
#define X a->x
#define Y a->y
#define Z a->z
#define RA a->ra, a->la
#define RB a->rb, a->lb
#define CA a->ca, a->la
#define CB a->cb, a->lb
#define DEF(name, call) \
  static int32_t c_##name(const Args *a, double *od, Cx *oc, size_t odn, size_t ocn, Det *e) { \
    (void)od; (void)oc; (void)odn; (void)ocn; (void)a; (void)e; return call; }

DEF(pauli_diagonal_diamond, rm_diamond_pauli_diagonal_diamond(N, RA, od, e))
DEF(pauli_channel_diamond, rm_diamond_pauli_channel_diamond(N, RA, RB, od, e))
DEF(qubit_ptm_diamond, rm_diamond_qubit_ptm_diamond(RA, RB, od, e))
DEF(depolarizing_diamond, rm_diamond_depolarizing_diamond(N, X, Y, od, e))
DEF(unitary_diamond_from_phases, rm_diamond_unitary_diamond_from_phases(RA, od, e))
DEF(unitary_diamond_qubit, rm_diamond_unitary_diamond_qubit(CA, CB, od, e))
DEF(unitary_discrimination_from_phases, rm_diamond_unitary_discrimination_from_phases(X, RA, od, e))
DEF(unitary_discrimination_qubit, rm_diamond_unitary_discrimination_qubit(X, CA, CB, od, e))
DEF(hermitian_eigenvalues, rm_diamond_hermitian_eigenvalues(N, CA, od, odn, e))
DEF(hermitian_eigen, rm_diamond_hermitian_eigen(N, CA, od, odn, oc, ocn, e))
DEF(psd_sqrt, rm_diamond_psd_sqrt(N, CA, oc, ocn, e))
DEF(trace_norm, rm_diamond_trace_norm(N, CA, od, e))
DEF(operator_norm, rm_diamond_operator_norm(N, CA, od, e))
DEF(helstrom_success, rm_diamond_helstrom_success(N, X, CA, CB, od, e))
DEF(choi_from_kraus, rm_diamond_choi_from_kraus(N, M, CA, oc, ocn, e))
DEF(choi_of_unitary, rm_diamond_choi_of_unitary(N, CA, oc, ocn, e))
DEF(choi_output_trace, rm_diamond_choi_output_trace(N, M, CA, oc, ocn, e))
DEF(diamond_bounds, rm_diamond_diamond_bounds(N, M, CA, (rm_diamond_bounds *)od, e))
DEF(diamond_distance_bounds, rm_diamond_diamond_distance_bounds(N, M, CA, CB, (rm_diamond_bounds *)od, e))
DEF(diamond_lower_at, rm_diamond_diamond_lower_at(N, M, CA, CB, od, e))
DEF(diamond_lower_product, rm_diamond_diamond_lower_product(N, M, CA, CB, od, e))
DEF(pauli_twirl, rm_diamond_pauli_twirl(N, CA, od, odn, e))
DEF(average_gate_fidelity, rm_diamond_average_gate_fidelity(N, CA, od, e))
DEF(schatten_norm, rm_diamond_schatten_norm(N, CA, X, od, e))
DEF(state_fidelity, rm_diamond_state_fidelity(N, CA, CB, od, e))
DEF(weyl_channel_diamond, rm_diamond_weyl_channel_diamond(N, RA, RB, od, e))
DEF(dephasing_diamond, rm_diamond_dephasing_diamond(N, X, Y, od, e))
DEF(weyl_channel_choi, rm_diamond_weyl_channel_choi(N, RA, oc, ocn, e))
DEF(pauli_transfer_matrix, rm_diamond_pauli_transfer_matrix(N, CA, od, odn, e))
DEF(process_fidelity, rm_diamond_process_fidelity(N, CA, od, e))
DEF(unitarity, rm_diamond_unitarity(N, CA, od, e))
DEF(unitary_diamond_copies_from_phases, rm_diamond_unitary_diamond_copies_from_phases(RA, (uint32_t)M, od, e))
DEF(unitary_discrimination_copies_from_phases,
    rm_diamond_unitary_discrimination_copies_from_phases(X, RA, (uint32_t)M, od, e))
DEF(pauli_channel_discrimination, rm_diamond_pauli_channel_discrimination(X, N, RA, RB, od, e))
DEF(depolarizing_discrimination, rm_diamond_depolarizing_discrimination(X, N, Y, Z, od, e))
DEF(qubit_ptm_discrimination, rm_diamond_qubit_ptm_discrimination(X, RA, RB, od, e))

static int32_t c_copies_for_perfect_discrimination(const Args *a, double *od, Cx *oc, size_t odn, size_t ocn,
                                                   Det *e) {
  uint32_t k = 0;
  (void)oc; (void)odn; (void)ocn;
  int32_t s = rm_diamond_copies_for_perfect_discrimination(RA, &k, e);
  if (s == RM_DIAMOND_OK) od[0] = (double)k;
  return s;
}

static size_t s0(const Args *a) { (void)a; return 0; }
static size_t s1(const Args *a) { (void)a; return 1; }
static size_t s2(const Args *a) { (void)a; return 2; }
static size_t sn(const Args *a) { return a->n; }
static size_t snn(const Args *a) { return a->n * a->n; }
static size_t sn4(const Args *a) { return a->n * a->n * a->n * a->n; }
static size_t sjj(const Args *a) { size_t k = a->n * a->m; return k * k; }
static size_t sp4(const Args *a) { return a->n >= 1 && a->n <= 2 ? ((size_t)1 << (2 * a->n)) : 1; }
static size_t sp16(const Args *a) { return a->n >= 1 && a->n <= 2 ? ((size_t)1 << (4 * a->n)) : 1; }

typedef struct { const char *name; Fn fn; Sz od, oc; } Row;
#define ROW(name, od, oc) { #name, c_##name, od, oc }
static const Row TABLE[] = {
  ROW(pauli_diagonal_diamond, s1, s0), ROW(pauli_channel_diamond, s1, s0), ROW(qubit_ptm_diamond, s1, s0),
  ROW(depolarizing_diamond, s1, s0), ROW(unitary_diamond_from_phases, s1, s0),
  ROW(unitary_diamond_qubit, s1, s0), ROW(unitary_discrimination_from_phases, s1, s0),
  ROW(unitary_discrimination_qubit, s1, s0), ROW(hermitian_eigenvalues, sn, s0),
  ROW(hermitian_eigen, sn, snn), ROW(psd_sqrt, s0, snn), ROW(trace_norm, s1, s0), ROW(operator_norm, s1, s0),
  ROW(helstrom_success, s1, s0), ROW(choi_from_kraus, s0, sjj), ROW(choi_of_unitary, s0, sn4),
  ROW(choi_output_trace, s0, snn), ROW(diamond_bounds, s2, s0), ROW(diamond_distance_bounds, s2, s0),
  ROW(diamond_lower_at, s1, s0), ROW(diamond_lower_product, s1, s0), ROW(pauli_twirl, sp4, s0),
  ROW(average_gate_fidelity, s1, s0), ROW(schatten_norm, s1, s0), ROW(state_fidelity, s1, s0),
  ROW(weyl_channel_diamond, s1, s0), ROW(dephasing_diamond, s1, s0), ROW(weyl_channel_choi, s0, sn4),
  ROW(pauli_transfer_matrix, sp16, s0), ROW(process_fidelity, s1, s0), ROW(unitarity, s1, s0),
  ROW(unitary_diamond_copies_from_phases, s1, s0), ROW(unitary_discrimination_copies_from_phases, s1, s0),
  ROW(copies_for_perfect_discrimination, s1, s0), ROW(pauli_channel_discrimination, s1, s0),
  ROW(depolarizing_discrimination, s1, s0), ROW(qubit_ptm_discrimination, s1, s0),
};
#define ROWS (sizeof TABLE / sizeof TABLE[0])

static size_t usize(SEXP v, R_xlen_t i) {
  if (XLENGTH(v) <= i) return 0;
  int k = INTEGER(v)[i];
  return k < 0 ? 0 : (size_t)k;
}
static double dval(SEXP v, R_xlen_t i) { return XLENGTH(v) > i ? REAL(v)[i] : 0.0; }

/* rmd_call(name, ints, dbls, a, b): a and b are double or complex vectors (empty when not used).
 * Returns list(status, field, reason, values, complex_values). A rejected input gives a status. */
SEXP rmd_call(SEXP name, SEXP ints, SEXP dbls, SEXP va, SEXP vb) {
  if (TYPEOF(name) != STRSXP || XLENGTH(name) != 1 || TYPEOF(ints) != INTSXP || TYPEOF(dbls) != REALSXP)
    Rf_error("bad call");
  const char *fname = CHAR(STRING_ELT(name, 0));
  const Row *row = NULL;
  for (size_t i = 0; i < ROWS; i++)
    if (strcmp(TABLE[i].name, fname) == 0) row = &TABLE[i];
  if (row == NULL) Rf_error("unknown function");
  static const double zr = 0.0;
  static const Cx zc = {0.0, 0.0};
  Args a;
  memset(&a, 0, sizeof a);
  a.n = usize(ints, 0);
  a.m = usize(ints, 1);
  a.x = dval(dbls, 0);
  a.y = dval(dbls, 1);
  a.z = dval(dbls, 2);
  if (TYPEOF(va) == CPLXSXP) {
    a.ca = (const Cx *)COMPLEX(va);
    a.la = (size_t)XLENGTH(va);
  } else if (TYPEOF(va) == REALSXP) {
    a.ra = REAL(va);
    a.la = (size_t)XLENGTH(va);
  } else {
    Rf_error("bad argument");
  }
  if (TYPEOF(vb) == CPLXSXP) {
    a.cb = (const Cx *)COMPLEX(vb);
    a.lb = (size_t)XLENGTH(vb);
  } else if (TYPEOF(vb) == REALSXP) {
    a.rb = REAL(vb);
    a.lb = (size_t)XLENGTH(vb);
  } else {
    Rf_error("bad argument");
  }
  if (a.ra == NULL) a.ra = &zr;
  if (a.rb == NULL) a.rb = &zr;
  if (a.ca == NULL) a.ca = &zc;
  if (a.cb == NULL) a.cb = &zc;
  size_t odn = row->od(&a), ocn = row->oc(&a);
  SEXP out = PROTECT(Rf_allocVector(VECSXP, 5));
  SEXP vd = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)odn));
  SEXP vc = PROTECT(Rf_allocVector(CPLXSXP, (R_xlen_t)ocn));
  double dummy = 0.0;
  Cx cdummy = {0.0, 0.0};
  Det det;
  memset(&det, 0, sizeof det);
  int32_t st = row->fn(&a, odn ? REAL(vd) : &dummy, ocn ? (Cx *)COMPLEX(vc) : &cdummy, odn, ocn, &det);
  SET_VECTOR_ELT(out, 0, Rf_ScalarInteger((int)st));
  SET_VECTOR_ELT(out, 1, Rf_mkString(st == RM_DIAMOND_OK ? "" : det.field));
  SET_VECTOR_ELT(out, 2, Rf_mkString(st == RM_DIAMOND_OK ? "" : det.reason));
  SET_VECTOR_ELT(out, 3, vd);
  SET_VECTOR_ELT(out, 4, vc);
  UNPROTECT(3);
  return out;
}

SEXP rmd_version(void) { return Rf_mkString(rm_diamond_version()); }

SEXP rmd_kind_name(SEXP code) {
  return Rf_mkString(rm_diamond_error_kind_name((int32_t)(INTEGER(code)[0] & 255)));
}

static const R_CallMethodDef CALLS[] = {
  {"rmd_call", (DL_FUNC)&rmd_call, 5},
  {"rmd_version", (DL_FUNC)&rmd_version, 0},
  {"rmd_kind_name", (DL_FUNC)&rmd_kind_name, 1},
  {NULL, NULL, 0}
};

void R_init_ricemathdiamond(DllInfo *info) {
  R_registerRoutines(info, NULL, CALLS, NULL, NULL);
  R_useDynamicSymbols(info, FALSE);
}

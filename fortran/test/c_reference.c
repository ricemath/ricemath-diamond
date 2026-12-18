/* Results of the C library for the functions that have no fixtures. The Fortran
 * test makes the same calls with the same inputs and compares the numbers. */
#include <string.h>
#include "ricemath_diamond.h"
/* Prototypes: these functions are called from the Fortran test. */ void ref_extras(double *out, int32_t *status); void ref_extras_f32(double *out, int32_t *status);

#define REFERENCE(NAME, SUF, REAL, CPLX)                                                       \
  void NAME(double *out, int32_t *status) {                                                    \
    const CPLX rho[4] = {{0.75f, 0}, {0, 0.25f}, {0, -0.25f}, {0.25f, 0}};                     \
    const CPLX sigma[4] = {{0.5f, 0}, {0, 0}, {0, 0}, {0.5f, 0}};                              \
    const CPLX j[16] = {{0.75f, 0}, {0, 0}, {0, 0}, {0.5f, 0.125f}, {0, 0}, {0.25f, 0},        \
                        {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0.125f, 0}, {0, 0}, {0.5f, -0.125f},  \
                        {0, 0}, {0, 0}, {0.875f, 0}};                                          \
    const REAL p[4] = {0.625f, 0.125f, 0.1875f, 0.0625f}, q[4] = {0.25f, 0.25f, 0.25f, 0.25f}; \
    const REAL a[3] = {0.9f, 0.8f, 0.7f}, b[3] = {0.5f, 0.4f, 0.3f};                           \
    const REAL phases[2] = {0.1f, 1.3f};                                                       \
    REAL x, values[2], ptm[16];                                                                \
    CPLX vectors[4], choi[16];                                                                 \
    uint32_t copies = 0;                                                                       \
    int n = 0, s = 0, i;                                                                       \
    memset(vectors, 0, sizeof vectors);                                                        \
    memset(choi, 0, sizeof choi);                                                              \
    memset(ptm, 0, sizeof ptm);                                                                \
    memset(values, 0, sizeof values);                                                          \
  \
    ONE(rm_diamond_schatten_norm##SUF(2, rho, 4, 3, &x, 0));                                   \
    ONE(rm_diamond_state_fidelity##SUF(2, rho, 4, sigma, 4, &x, 0));                           \
    ONE(rm_diamond_weyl_channel_diamond##SUF(2, p, 4, q, 4, &x, 0));                           \
    ONE(rm_diamond_dephasing_diamond##SUF(3, 0.25f, 0.5f, &x, 0));                             \
    status[s++] = rm_diamond_weyl_channel_choi##SUF(2, p, 4, choi, 16, 0);                     \
    for (i = 0; i < 16; i++) { out[n++] = choi[i].re; out[n++] = choi[i].im; }                 \
    status[s++] = rm_diamond_pauli_transfer_matrix##SUF(1, j, 16, ptm, 16, 0);                 \
    for (i = 0; i < 16; i++) out[n++] = ptm[i];                                                \
    ONE(rm_diamond_process_fidelity##SUF(2, j, 16, &x, 0));                                    \
    ONE(rm_diamond_unitarity##SUF(1, j, 16, &x, 0));                                           \
    ONE(rm_diamond_unitary_diamond_copies_from_phases##SUF(phases, 2, 2, &x, 0));              \
    ONE(rm_diamond_unitary_discrimination_copies_from_phases##SUF(0.25f, phases, 2, 2, &x, 0));\
    status[s++] = rm_diamond_copies_for_perfect_discrimination##SUF(phases, 2, &copies, 0);    \
    out[n++] = copies;                                                                         \
    ONE(rm_diamond_pauli_channel_discrimination##SUF(0.25f, 1, p, 4, q, 4, &x, 0));            \
    ONE(rm_diamond_depolarizing_discrimination##SUF(0.25f, 3, 0.25f, 0.5f, &x, 0));            \
    ONE(rm_diamond_qubit_ptm_discrimination##SUF(0.25f, a, 3, b, 3, &x, 0));                   \
    status[s++] = rm_diamond_hermitian_eigen##SUF(2, rho, 4, values, 2, vectors, 4, 0);        \
    for (i = 0; i < 2; i++) out[n++] = values[i];                                              \
    for (i = 0; i < 4; i++) { out[n++] = vectors[i].re; out[n++] = vectors[i].im; }            \
  }
#define ONE(CALL) do { x = -1; status[s++] = CALL; out[n++] = x; } while (0)

REFERENCE(ref_extras, , double, rm_diamond_complex)
REFERENCE(ref_extras_f32, _f32, float, rm_diamond_complex_f32)

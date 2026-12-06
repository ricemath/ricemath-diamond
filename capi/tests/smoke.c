/* C99 ABI, linkage, layout and numerical checks for both float types. */
#include "ricemath_diamond.h"
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

static size_t checks;
static int failed;
static void check(int ok, const char *name)
{
    ++checks;
    if (!ok) { printf("FAIL: %s\n", name); failed = 1; }
}
#define CHECK(expr) check((expr), #expr)
#define FN_I(name, suffix) rm_diamond_##name##suffix
#define FN(name, suffix) FN_I(name, suffix)
#define REAL(T, S, name, ...) (out = (T)-12345.25, \
    CHECK(FN(name, S)(__VA_ARGS__, &out, NULL) == 0), CHECK(isfinite(out)))
#define TEST(T, Z, B, S, tolerance, bounds_tolerance) \
static void FN(smoke, S)(void) { \
    const double pi = acos(-1.0); const double want = 2 * sin(pi / 8); \
    const T c[4] = { (T)0.5, (T)-0.5, 0, 0 }; \
    const T p[4] = { 1, 0, 0, 0 }; const T q[4] = { 0, 1, 0, 0 }; \
    const T a[3] = { 1, 1, 1 }; const T b[3] = { 0, 0, 0 }; \
    const T phases[2] = { 0, (T)(pi / 4) }; \
    const Z identity[4] = { {1,0}, {0,0}, {0,0}, {1,0} }; \
    const Z gate[4] = { {1,0}, {0,0}, {0,0}, {(T)cos(pi / 4),(T)sin(pi / 4)} }; \
    const Z h[4] = { {2,0}, {0,-1}, {0,1}, {2,0} }; \
    const Z negative[1] = { {-3,0} }; const Z ket[2] = { {1,0}, {0,0} }; \
    const Z state[4] = { {1,0}, {0,0}, {0,0}, {0,0} }; \
    const Z oversized[257] = { {0,0} }; \
    Z j[16] = {{0,0}}; Z k[16] = {{0,0}}; Z work[4] = {{0,0}}; \
    T out = 0; T values[2] = {0,0}; T probabilities[4] = {0,0,0,0}; \
    B bounds = {0,0}; \
    CHECK(sizeof(Z) == 2 * sizeof(T)); \
    CHECK(offsetof(Z, re) == 0); \
    CHECK(offsetof(Z, im) == sizeof(T)); \
    CHECK(sizeof(((Z *)0)->im) == sizeof(T)); \
    CHECK(sizeof(B) == 2 * sizeof(T)); \
    CHECK(offsetof(B, lower) == 0); \
    CHECK(offsetof(B, upper) == sizeof(T)); \
    REAL(T, S, pauli_diagonal_diamond, 1, c, 4); CHECK(out == (T)1); \
    REAL(T, S, pauli_channel_diamond, 1, p, 4, q, 4); CHECK(out == (T)2); \
    REAL(T, S, qubit_ptm_diamond, a, 3, b, 3); CHECK(out == (T)1.5); \
    REAL(T, S, depolarizing_diamond, 2, (T)0.1, (T)0.3); \
    REAL(T, S, unitary_diamond_from_phases, phases, 2); \
    CHECK(fabs((double)out - want) <= (tolerance)); \
    REAL(T, S, unitary_diamond_qubit, identity, 4, gate, 4); \
    CHECK(fabs((double)out - want) <= (tolerance)); \
    REAL(T, S, unitary_discrimination_from_phases, (T)0.5, phases, 2); \
    REAL(T, S, unitary_discrimination_qubit, (T)0.5, identity, 4, gate, 4); \
    CHECK(FN(hermitian_eigenvalues, S)(2, h, 4, values, 2, NULL) == 0); \
    CHECK(isfinite(values[0])); CHECK(isfinite(values[1])); \
    CHECK(FN(hermitian_eigen, S)(2, h, 4, values, 2, work, 4, NULL) == 0); \
    CHECK(isfinite(values[0])); CHECK(isfinite(values[1])); \
    for (size_t i = 0; i < 4; ++i) { CHECK(isfinite(work[i].re)); CHECK(isfinite(work[i].im)); } \
    CHECK(FN(psd_sqrt, S)(2, h, 4, work, 4, NULL) == 0); \
    for (size_t i = 0; i < 4; ++i) { CHECK(isfinite(work[i].re)); CHECK(isfinite(work[i].im)); } \
    REAL(T, S, trace_norm, 1, negative, 1); CHECK(out == (T)3); \
    REAL(T, S, operator_norm, 2, h, 4); \
    REAL(T, S, helstrom_success, 2, (T)0.5, state, 4, state, 4); \
    CHECK(FN(choi_from_kraus, S)(2, 2, identity, 4, k, 16, NULL) == 0); \
    for (size_t i = 0; i < 16; ++i) { CHECK(isfinite(k[i].re)); CHECK(isfinite(k[i].im)); } \
    CHECK(FN(choi_of_unitary, S)(2, identity, 4, j, 16, NULL) == 0); \
    for (size_t i = 0; i < 16; ++i) { \
        CHECK(j[i].re == (T)((i == 0 || i == 3 || i == 12 || i == 15) ? 1 : 0)); \
        CHECK(j[i].im == (T)0); \
    } \
    CHECK(FN(choi_of_unitary, S)(2, gate, 4, k, 16, NULL) == 0); \
    for (size_t i = 0; i < 16; ++i) { CHECK(isfinite(k[i].re)); CHECK(isfinite(k[i].im)); } \
    CHECK(FN(choi_output_trace, S)(2, 2, j, 16, work, 4, NULL) == 0); \
    for (size_t i = 0; i < 4; ++i) { CHECK(isfinite(work[i].re)); CHECK(isfinite(work[i].im)); } \
    CHECK(FN(diamond_bounds, S)(2, 2, j, 16, &bounds, NULL) == 0); \
    CHECK(isfinite(bounds.lower)); CHECK(isfinite(bounds.upper)); \
    CHECK(FN(diamond_distance_bounds, S)(2, 2, j, 16, k, 16, &bounds, NULL) == 0); \
    CHECK(isfinite(bounds.lower)); CHECK(isfinite(bounds.upper)); CHECK(bounds.lower <= bounds.upper); \
    CHECK(fabs((double)bounds.lower - want) <= (bounds_tolerance)); \
    REAL(T, S, diamond_lower_at, 2, 2, j, 16, state, 4); \
    REAL(T, S, diamond_lower_product, 2, 2, j, 16, ket, 2); \
    CHECK(FN(pauli_twirl, S)(1, j, 16, probabilities, 4, NULL) == 0); \
    for (size_t i = 0; i < 4; ++i) { CHECK(isfinite(probabilities[i])); } \
    REAL(T, S, average_gate_fidelity, 2, j, 16); \
    REAL(T, S, schatten_norm, 2, h, 4, (T)2); \
    REAL(T, S, state_fidelity, 2, state, 4, state, 4); CHECK(fabs((double)out - 1.0) <= (tolerance)); \
    REAL(T, S, weyl_channel_diamond, 2, p, 4, q, 4); CHECK(out == (T)2); \
    REAL(T, S, dephasing_diamond, 2, (T)0.5, (T)0.25); CHECK(out == (T)0.25); \
    CHECK(FN(weyl_channel_choi, S)(2, p, 4, k, 16, NULL) == 0); \
    for (size_t i = 0; i < 16; ++i) { CHECK(isfinite(k[i].re)); CHECK(isfinite(k[i].im)); } \
    out = (T)-12345.25; \
    CHECK(FN(depolarizing_diamond, S)(17, 0, 0, &out, NULL) == 257); \
    CHECK(out == (T)-12345.25); \
    values[0] = (T)-12345.25; values[1] = (T)-12345.25; \
    CHECK(FN(hermitian_eigenvalues, S)(2, h, 4, values, 1, NULL) == 1025); \
    CHECK(values[0] == (T)-12345.25); CHECK(values[1] == (T)-12345.25); \
    CHECK(FN(trace_norm, S)(1, oversized, 257, &out, NULL) == 513); \
    CHECK(out == (T)-12345.25); \
    CHECK(FN(trace_norm, S)(1, negative, 1, NULL, NULL) == 1027); \
    CHECK(out == (T)-12345.25); \
}

TEST(double, rm_diamond_complex, rm_diamond_bounds, , 1e-15, 1e-12)
TEST(float, rm_diamond_complex_f32, rm_diamond_bounds_f32, _f32, 1e-6, 1e-5)

/* Additional exports have their own smoke function to keep each check group small. */
#define TEST_PART2(T, Z, S) \
static void FN(smoke_part2, S)(void) { \
    const T phases[2] = {0, (T)0.5}; \
    const T p[4] = {1,0,0,0}; const T q[4] = {0,1,0,0}; \
    const T a[3] = {1,1,1}; const T b[3] = {0,0,0}; \
    const Z j[16] = {{1,0}, {0,0}, {0,0}, {1,0}, {0,0}, {0,0}, {0,0}, {0,0}, \
                     {0,0}, {0,0}, {0,0}, {0,0}, {1,0}, {0,0}, {0,0}, {1,0}}; \
    uint32_t copies = 0; T transfer[16] = {0}; T out = 0; \
    REAL(T, S, unitary_diamond_copies_from_phases, phases, 2, 2); \
    REAL(T, S, unitary_discrimination_copies_from_phases, (T)0.5, phases, 2, 2); \
    REAL(T, S, pauli_channel_discrimination, (T)0.5, 1, p, 4, q, 4); \
    REAL(T, S, depolarizing_discrimination, (T)0.5, 2, (T)0.25, (T)0.5); \
    REAL(T, S, qubit_ptm_discrimination, (T)0.5, a, 3, b, 3); \
    REAL(T, S, process_fidelity, 2, j, 16); \
    REAL(T, S, unitarity, 1, j, 16); \
    CHECK(FN(copies_for_perfect_discrimination, S)(phases, 2, &copies, NULL) == 0); CHECK(copies > 0); \
    CHECK(FN(pauli_transfer_matrix, S)(1, j, 16, transfer, 16, NULL) == 0); \
    for (size_t i = 0; i < 16; ++i) { CHECK(isfinite(transfer[i])); } \
}
TEST_PART2(double, rm_diamond_complex, )
TEST_PART2(float, rm_diamond_complex_f32, _f32)

static void detail_checks(void)
{
    rm_diamond_error_detail d;
    const unsigned char *bytes = (const unsigned char *)&d;
    size_t nonzero = 0;
    rm_diamond_complex a[1] = { {1, 0} };
    double out = -12345.25;
    CHECK(sizeof(rm_diamond_error_detail) == 208);
    CHECK(offsetof(rm_diamond_error_detail, code) == 0);
    CHECK(offsetof(rm_diamond_error_detail, set) == 4);
    CHECK(offsetof(rm_diamond_error_detail, expected) == 8);
    CHECK(offsetof(rm_diamond_error_detail, found) == 16);
    CHECK(offsetof(rm_diamond_error_detail, index) == 24);
    CHECK(offsetof(rm_diamond_error_detail, expected_value) == 32);
    CHECK(offsetof(rm_diamond_error_detail, found_value) == 40);
    CHECK(offsetof(rm_diamond_error_detail, field) == 48);
    CHECK(offsetof(rm_diamond_error_detail, reason) == 80);
    CHECK(RM_DIAMOND_DETAIL_EXPECTED == 1 && RM_DIAMOND_DETAIL_FOUND == 2 && RM_DIAMOND_DETAIL_INDEX == 4);
    CHECK(RM_DIAMOND_DETAIL_EXPECTED_VALUE == 8 && RM_DIAMOND_DETAIL_FOUND_VALUE == 16);
    memset(&d, 0xA5, sizeof d);
    CHECK(rm_diamond_depolarizing_diamond(17, 0, 0, &out, &d) == 257);
    CHECK(d.code == 257 && d.set == 0);
    CHECK(strcmp(d.field, "d") == 0);
    CHECK(strcmp(d.reason, "must be in 1 ..= MAX_DIM") == 0);
    CHECK(rm_diamond_trace_norm(1, a, 1, NULL, &d) == 1027);
    CHECK(d.code == 1027 && strcmp(d.field, "out") == 0);
    CHECK(strcmp(d.reason, "the pointer is null") == 0);
    CHECK(rm_diamond_trace_norm(1, a, 1, &out, &d) == 0);
    for (size_t i = 0; i < sizeof d; ++i) { nonzero += (size_t)(bytes[i] != 0); }
    CHECK(nonzero == 0);
}

int main(void)
{
    const char *const names[] = { "ok", "invalid_input", "no_value", "null_pointer", "panic", "unknown_error" };
    rm_diamond_smoke();
    rm_diamond_smoke_f32();
    rm_diamond_smoke_part2();
    rm_diamond_smoke_part2_f32();
    detail_checks();
    CHECK(rm_diamond_error_kind(1 + 256 * 3) == 1);
    for (size_t i = 0; i < sizeof(names) / sizeof(names[0]); ++i) {
        CHECK(strcmp(rm_diamond_error_kind_name((int32_t)i), names[i]) == 0);
    }
    CHECK(strcmp(rm_diamond_error_kind_name(769), "invalid_input") == 0);
    CHECK(strcmp(rm_diamond_error_kind_name(99), "unknown") == 0);
    CHECK(rm_diamond_version()[0] != '\0');
    printf("%zu checks\n", checks);
    return failed;
}

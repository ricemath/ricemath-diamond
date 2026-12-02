/* Compare identity and T channels using caller-owned outputs. */
#include "ricemath_diamond.h"
#include <math.h>
#include <stdio.h>

int main(void)
{
    const double pi = acos(-1.0);
    const double phases[2] = {0, pi / 4};
    const float phases32[2] = {0, (float)(pi / 4)};
    const rm_diamond_complex identity[4] = {{1,0}, {0,0}, {0,0}, {1,0}};
    const rm_diamond_complex t[4] = {{1,0}, {0,0}, {0,0}, {cos(pi / 4),sin(pi / 4)}};
    const rm_diamond_complex h[4] = {{2,0}, {0,-1}, {0,1}, {2,0}};
    rm_diamond_complex j[16];
    rm_diamond_complex k[16];
    rm_diamond_bounds bounds;
    rm_diamond_error_detail detail;
    double out;
    double values[2];
    float out32;
    int32_t code;
    if (rm_diamond_unitary_diamond_from_phases(phases, 2, &out, NULL)) { return 1; }
    printf("phases: %.15g\n", out);
    if (rm_diamond_unitary_diamond_qubit(identity, 4, t, 4, &out, NULL)) { return 1; }
    printf("qubit: %.15g\n", out);
    if (rm_diamond_choi_of_unitary(2, identity, 4, j, 16, NULL) ||
        rm_diamond_choi_of_unitary(2, t, 4, k, 16, NULL)) { return 1; }
    if (rm_diamond_diamond_distance_bounds(2, 2, j, 16, k, 16, &bounds, NULL)) { return 1; }
    printf("bounds: %.15g %.15g\n", bounds.lower, bounds.upper);
    if (rm_diamond_depolarizing_diamond(2, 0.1, 0.3, &out, NULL)) { return 1; }
    printf("depolarizing: %.15g\n", out);
    if (rm_diamond_hermitian_eigenvalues(2, h, 4, values, 2, NULL)) { return 1; }
    printf("eigenvalues: %.15g %.15g\n", values[0], values[1]);
    if (rm_diamond_unitary_diamond_from_phases_f32(phases32, 2, &out32, NULL)) { return 1; }
    printf("f32 phases: %.6g\n", (double)out32);
    code = rm_diamond_depolarizing_diamond(17, 0, 0, &out, &detail);
    printf("error: %ld kind=%ld %s position=%ld field=%s\n", (long)code,
           (long)rm_diamond_error_kind(code), rm_diamond_error_kind_name(code),
           (long)(code / 256 - 1), detail.field);
    return 0;
}

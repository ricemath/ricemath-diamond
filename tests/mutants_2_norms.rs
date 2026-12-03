//! Tests that kill the mutants of `src/norms.rs` not caught before.

use ricemath_diamond::Complex;
use ricemath_diamond::norms::helstrom_success;

/// With d = 3 the matrix needs 9 slots; `d + d` gives only 6, so an entry at (2, 0) is lost.
#[test]
fn helstrom_uses_all_d_squared_entries_for_d3() {
    let z = Complex::real(0.0_f64);
    let mut rho = [z; 9];
    rho[0] = Complex::real(1.0);
    rho[2] = Complex::real(0.5);
    rho[6] = Complex::real(0.5);
    let sigma = [z; 9];
    // M = rho / 2 has eigenvalues (1 +- sqrt 2) / 4 and 0, so the trace norm is sqrt(2) / 2.
    let want = (2.0 + 2.0_f64.sqrt()) / 4.0;
    let got = helstrom_success(3, 0.5, &rho, &sigma).unwrap();
    assert!((got - want).abs() < 1e-12, "got {got}, want {want}");
}

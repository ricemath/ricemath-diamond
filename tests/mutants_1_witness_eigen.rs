//! Tests that kill mutants of the witness, eigen, unitary, Choi and error code: boundary values,
//! scratch sizes at `MAX_DIM`, the bits of eigenvectors and short output slices.

use ricemath_diamond::choi::{choi_from_kraus, choi_output_trace};
use ricemath_diamond::eigen::{hermitian_eigen, hermitian_eigenvalues, psd_sqrt};
use ricemath_diamond::unitary::{unitary_diamond_from_phases, unitary_diamond_qubit};
use ricemath_diamond::witness::{diamond_lower_at, diamond_lower_product};
use ricemath_diamond::{Complex, Error};

const EPS: f64 = f64::EPSILON;

fn re(x: f64) -> Complex<f64> {
    Complex::new(x, 0.0)
}

fn diag(values: &[f64]) -> Vec<Complex<f64>> {
    let n = values.len();
    let mut m = vec![Complex::zero(); n * n];
    for (i, v) in values.iter().enumerate() {
        m[i * n + i] = re(*v);
    }
    m
}

fn is_invalid(r: &Result<(), Error>, field: &str) -> bool {
    matches!(r, Err(Error::InvalidInput { name, .. }) if *name == field)
}

#[test]
fn hermitian_tolerance_scales_with_the_largest_entry() {
    // The tolerance is 64 eps m. Large m: an asymmetry of 2^-37 at m = 1024 is inside 2^-36.
    let big = [re(0.0), re(1024.0), re(1024.0 + 2.0_f64.powi(-37)), re(0.0)];
    let mut v = [0.0; 2];
    assert!(hermitian_eigenvalues(2, &big, &mut v).is_ok());
    // Small m: an asymmetry of 2^-40 at m = 2^-10 is far outside 2^-56.
    let small = [
        re(0.0),
        re(2.0_f64.powi(-10)),
        re(2.0_f64.powi(-10) + 2.0_f64.powi(-40)),
        re(0.0),
    ];
    let r = hermitian_eigenvalues(2, &small, &mut v);
    assert!(matches!(r, Err(Error::InvalidInput { name: "a", .. })));
}

#[test]
fn unitary_check_accepts_deviation_exactly_at_the_tolerance() {
    // U^dagger U - I has the off-diagonal entry 2^-12 exactly: accepted.
    let t = 2.0_f64.powi(-12);
    let u = [re(1.0), re(t), re(0.0), re(1.0)];
    let id = [re(1.0), re(0.0), re(0.0), re(1.0)];
    assert!(unitary_diamond_qubit(&u, &id).is_ok());
    let over = [re(1.0), re(t * 1.5), re(0.0), re(1.0)];
    assert!(unitary_diamond_qubit(&over, &id).is_err());
}

#[test]
fn psd_sqrt_cutoff_is_exact() {
    // d = 2, top = 1: the cutoff is 16 eps. An eigenvalue at the cutoff counts as zero.
    let mut out = [Complex::zero(); 4];
    for x in [16.0 * EPS, 12.0 * EPS, 3.0 * EPS] {
        psd_sqrt(2, &diag(&[1.0, x]), &mut out).unwrap();
        assert_eq!(out[3].re.to_bits(), 0.0_f64.to_bits());
        assert_eq!(out[0].re.to_bits(), 1.0_f64.to_bits());
    }
    // Just above the cutoff the root is kept.
    psd_sqrt(2, &diag(&[1.0, 17.0 * EPS]), &mut out).unwrap();
    assert!(out[3].re > 1e-8);
    // An eigenvalue at minus the cutoff is accepted, below it is an error.
    assert!(psd_sqrt(2, &diag(&[1.0, -16.0 * EPS]), &mut out).is_ok());
    let r = psd_sqrt(2, &diag(&[1.0, -17.0 * EPS]), &mut out);
    assert!(is_invalid(&r, "a"));
}

#[test]
fn psd_sqrt_accepts_an_output_of_exactly_d_squared() {
    let mut out = [Complex::zero(); 1];
    psd_sqrt(1, &[re(4.0)], &mut out).unwrap();
    assert_eq!(out[0].re.to_bits(), 2.0_f64.to_bits());
    let mut short = [Complex::zero(); 2];
    let r = psd_sqrt(2, &diag(&[1.0, 1.0]), &mut short);
    assert!(is_invalid(&r, "out"));
}

#[test]
fn eigen_stops_when_the_off_diagonal_part_is_below_the_tolerance() {
    // The off-diagonal part is 0.9 eps: below eps^2 times the squared Frobenius norm,
    // so no rotation happens and the diagonal comes back unchanged.
    let mut a = diag(&[0.75, 0.75, 0.75, 0.75]);
    a[1] = re(0.9 * EPS);
    a[4] = re(0.9 * EPS);
    let mut values = [0.0; 4];
    hermitian_eigenvalues(4, &a, &mut values).unwrap();
    for v in values {
        assert_eq!(v.to_bits(), 0.75_f64.to_bits());
    }
}

#[test]
fn equal_eigenvalues_keep_the_column_order() {
    let a = diag(&[2.0, 2.0]);
    let (mut values, mut vectors) = ([0.0; 2], [Complex::zero(); 4]);
    hermitian_eigen(2, &a, &mut values, &mut vectors).unwrap();
    assert_eq!(vectors[0].re.to_bits(), 1.0_f64.to_bits());
    assert_eq!(vectors[1].re.to_bits(), 0.0_f64.to_bits());
    assert_eq!(vectors[2].re.to_bits(), 0.0_f64.to_bits());
    assert_eq!(vectors[3].re.to_bits(), 1.0_f64.to_bits());
}

#[test]
fn equal_diagonal_rotation_has_a_fixed_eigenvector_sign() {
    // [[1, 1], [1, 1]]: the eigenvalue 0 has the vector (1, -1) / sqrt 2, the eigenvalue 2 has
    // (1, 1) / sqrt 2; the first column has a positive first entry.
    let a = [re(1.0), re(1.0), re(1.0), re(1.0)];
    let (mut values, mut vectors) = ([0.0; 2], [Complex::zero(); 4]);
    hermitian_eigen(2, &a, &mut values, &mut vectors).unwrap();
    let h = 0.5_f64.sqrt();
    assert!((vectors[0].re - h).abs() < 1e-15);
    assert!((vectors[2].re + h).abs() < 1e-15);
    assert!((vectors[1].re - h).abs() < 1e-15);
    assert!((vectors[3].re - h).abs() < 1e-15);
}

#[test]
fn phases_outside_the_circle_are_reduced_to_zero_exactly() {
    let reference = unitary_diamond_from_phases(&[0.0_f64, 0.1]).unwrap();
    // -1e-20 reduces to tau, which counts as 0.
    let tiny = unitary_diamond_from_phases(&[-1e-20_f64, 0.1]).unwrap();
    assert_eq!(tiny.to_bits(), reference.to_bits());
    // The remainder of this phase is slightly negative by rounding; it counts as 0.
    let rounded = unitary_diamond_from_phases(&[-125_651.139_772_977_37_f64, 0.1]).unwrap();
    assert_eq!(rounded.to_bits(), reference.to_bits());
}

#[test]
fn witness_trace_tolerance_is_inclusive() {
    let tol = 2.0_f64.powi(-12);
    let at = diamond_lower_at(1, 1, &[re(1.0)], &[re(1.0 + tol)]).unwrap();
    assert!((at - (1.0 + tol)).abs() < 1e-12);
    assert!(diamond_lower_at(1, 1, &[re(1.0)], &[re(1.0 + 2.0 * tol)]).is_err());
    // A ket with squared norm 1 + 2^-12 exactly.
    let ket = [re(1.0), re(2.0_f64.powi(-6))];
    let p = diamond_lower_product(2, 1, &diag(&[1.0, 1.0]), &ket).unwrap();
    assert!((p - (1.0 + tol)).abs() < 1e-12);
    let bad = [re(1.0), re(2.0_f64.powi(-5))];
    assert!(diamond_lower_product(2, 1, &diag(&[1.0, 1.0]), &bad).is_err());
}

#[test]
fn witness_eigenvalue_cutoff_is_exact() {
    let j = diag(&[1.0, 1.0]);
    // An eigenvalue of sigma at minus the cutoff (16 eps) is accepted and counts as zero.
    let neg = diamond_lower_at(2, 1, &j, &diag(&[1.0, -16.0 * EPS])).unwrap();
    assert_eq!(neg.to_bits(), 1.0_f64.to_bits());
    // An eigenvalue at the cutoff counts as zero.
    let at = diamond_lower_at(2, 1, &j, &diag(&[1.0, 16.0 * EPS])).unwrap();
    assert_eq!(at.to_bits(), 1.0_f64.to_bits());
    let below = diamond_lower_at(2, 1, &j, &diag(&[1.0, -17.0 * EPS]));
    assert!(matches!(
        below,
        Err(Error::InvalidInput { name: "sigma", .. })
    ));
}

#[test]
fn witness_scratch_arrays_hold_max_dim_squared_entries() {
    let n = 16;
    let sigma = diag(&vec![1.0 / 16.0; n]);
    let at = diamond_lower_at(16, 1, &diag(&vec![1.0; n]), &sigma).unwrap();
    assert!((at - 1.0).abs() < 1e-12);
    let sigma4 = diag(&[0.25; 4]);
    let mixed = diamond_lower_at(4, 4, &diag(&vec![1.0; n]), &sigma4).unwrap();
    assert!((mixed - 4.0).abs() < 1e-12);
    let product = diamond_lower_product(1, 16, &diag(&vec![1.0; n]), &[re(1.0)]).unwrap();
    assert!((product - 16.0).abs() < 1e-12);
}

#[test]
fn choi_functions_reject_a_short_output() {
    let id = [re(1.0), re(0.0), re(0.0), re(1.0)];
    let mut one = [Complex::zero(); 1];
    let r = choi_from_kraus(2, 1, &id, &mut one);
    assert!(is_invalid(&r, "out"));
    let j = diag(&[1.0, 1.0]);
    let r = choi_output_trace(2, 1, &j, &mut one);
    assert!(is_invalid(&r, "out"));
}

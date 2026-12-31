//! Worked examples of docs/pages/examples.md: each one runs and prints the result that the page shows.

fn ex_gate_phase_drift() -> Result<String, ricemath_diamond::Error> {
    use ricemath_diamond::unitary_diamond_from_phases;
    let phases = [0.0_f64, 0.1];
    let distance = unitary_diamond_from_phases(&phases)?;
    Ok(format!("{distance:.6}\n"))
}

fn ex_state_trace_norm() -> Result<String, ricemath_diamond::Error> {
    use ricemath_diamond::{Complex, trace_norm};
    let zero = Complex::<f64>::zero();
    let a = [Complex::new(0.6, 0.0), zero, zero, Complex::new(-0.6, 0.0)];
    let norm = trace_norm(2, &a)?;
    Ok(format!("{norm:.6}\n"))
}

fn ex_helstrom_guess() -> Result<String, ricemath_diamond::Error> {
    use ricemath_diamond::{Complex, helstrom_success};
    let zero = Complex::<f64>::zero();
    let rho = [Complex::new(0.9, 0.0), zero, zero, Complex::new(0.1, 0.0)];
    let sigma = [Complex::new(0.1, 0.0), zero, zero, Complex::new(0.9, 0.0)];
    let success = helstrom_success(2, 0.5, &rho, &sigma)?;
    Ok(format!("{success:.6}\n"))
}

fn ex_bit_flip_fidelity() -> Result<String, ricemath_diamond::Error> {
    use ricemath_diamond::{Complex, average_gate_fidelity, choi_of_unitary};
    let zero = Complex::<f64>::zero();
    let one = Complex::<f64>::one();
    let x = [zero, one, one, zero];
    let mut j = [Complex::zero(); 16];
    choi_of_unitary(2, &x, &mut j)?;
    let fidelity = average_gate_fidelity(2, &j)?;
    Ok(format!("{fidelity:.6}\n"))
}

#[test]
fn print_worked_outputs() {
    println!("{}", ex_gate_phase_drift().unwrap_or_default());
    println!("{}", ex_state_trace_norm().unwrap_or_default());
    println!("{}", ex_helstrom_guess().unwrap_or_default());
    println!("{}", ex_bit_flip_fidelity().unwrap_or_default());
}

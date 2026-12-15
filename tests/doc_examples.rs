//! Runnable README and guide examples, with link and guide coverage checks.

#[cfg(test)]
mod common;

// BEGIN GENERATED EXAMPLES (one function for each README example block, in README order)
fn ex_quick_start_result() -> Result<String, ricemath_diamond::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mut run = || -> Result<(), ricemath_diamond::Error> {
        use ricemath_diamond::{unitary_diamond_from_phases, unitary_discrimination_from_phases};
        // Compare the identity channel with a T gate.
        let phases = [0.0_f64, core::f64::consts::FRAC_PI_4];
        let distance = unitary_diamond_from_phases(&phases)?;
        let success = unitary_discrimination_from_phases(0.5, &phases)?;
        // Distance is the full diamond norm; the prior is an equal probability.
        let half_distance = distance / 2.0;
        assert!((0.0..=1.0).contains(&half_distance));
        assert!((success - (0.5 + half_distance * 0.5)).abs() < 1e-15);
        println!("distance {distance:.6}, success {success:.6}");
        Ok::<(), ricemath_diamond::Error>(())
    };
    run()?;
    Ok(out)
}

fn ex_quick_start_error() -> Result<String, ricemath_diamond::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mut run = || -> Result<(), ricemath_diamond::Error> {
        use ricemath_diamond::pauli_channel_diamond;
        // One qubit needs 4 probabilities, but p has 2.
        let p = [0.5_f64, 0.5];
        let q = [1.0_f64, 0.0, 0.0, 0.0];
        match pauli_channel_diamond(1, &p, &q) {
            Ok(distance) => println!("distance {distance}"),
            Err(error) => println!("error: {error}"),
        }
        Ok::<(), ricemath_diamond::Error>(())
    };
    run()?;
    Ok(out)
}

fn ex_hermitian_eigenvalues() -> Result<String, ricemath_diamond::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mut run = || -> Result<(), ricemath_diamond::Error> {
        use ricemath_diamond::{Complex, hermitian_eigenvalues};
        // The Pauli X matrix has the eigenvalues -1 and 1.
        let zero = Complex::<f64>::zero();
        let one = Complex::<f64>::one();
        let a = [zero, one, one, zero];
        let mut values = [0.0_f64; 2];
        hermitian_eigenvalues(2, &a, &mut values)?;
        println!("{values:?}");
        Ok::<(), ricemath_diamond::Error>(())
    };
    run()?;
    Ok(out)
}

fn ex_hermitian_eigen() -> Result<String, ricemath_diamond::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mut run = || -> Result<(), ricemath_diamond::Error> {
        use ricemath_diamond::{Complex, hermitian_eigen};
        let zero = Complex::<f64>::zero();
        let one = Complex::<f64>::one();
        let a = [zero, one, one, zero];
        let mut values = [0.0_f64; 2];
        let mut vectors = [Complex::zero(); 4];
        hermitian_eigen(2, &a, &mut values, &mut vectors)?;
        // Column k of the row-major matrix is the vector for values[k]. Show
        // the real parts.
        let real_parts: Vec<f64> = vectors.iter().map(|z| z.re).collect();
        println!("{values:?} {real_parts:?}");
        Ok::<(), ricemath_diamond::Error>(())
    };
    run()?;
    Ok(out)
}

fn ex_psd_sqrt() -> Result<String, ricemath_diamond::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mut run = || -> Result<(), ricemath_diamond::Error> {
        use ricemath_diamond::{Complex, psd_sqrt};
        let zero = Complex::<f64>::zero();
        let a = [Complex::new(4.0, 0.0), zero, zero, Complex::new(9.0, 0.0)];
        let mut root = [Complex::zero(); 4];
        psd_sqrt(2, &a, &mut root)?;
        let real_parts: Vec<f64> = root.iter().map(|z| z.re).collect();
        println!("{real_parts:?}");
        Ok::<(), ricemath_diamond::Error>(())
    };
    run()?;
    Ok(out)
}

fn ex_unitary_diamond_from_phases() -> Result<String, ricemath_diamond::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mut run = || -> Result<(), ricemath_diamond::Error> {
        use ricemath_diamond::unitary_diamond_from_phases;
        // The identity gate against a gate that turns the phase by a quarter
        // turn.
        let phases = [0.0_f64, core::f64::consts::FRAC_PI_2];
        let distance = unitary_diamond_from_phases(&phases)?;
        println!("{distance:.6}");
        Ok::<(), ricemath_diamond::Error>(())
    };
    run()?;
    Ok(out)
}

fn ex_unitary_diamond_qubit() -> Result<String, ricemath_diamond::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mut run = || -> Result<(), ricemath_diamond::Error> {
        use ricemath_diamond::{Complex, unitary_diamond_qubit};
        // The identity gate against the Pauli Z gate.
        let zero = Complex::<f64>::zero();
        let one = Complex::<f64>::one();
        let identity = [one, zero, zero, one];
        let z = [one, zero, zero, -one];
        let distance = unitary_diamond_qubit(&identity, &z)?;
        println!("{distance:.6}");
        Ok::<(), ricemath_diamond::Error>(())
    };
    run()?;
    Ok(out)
}

fn ex_pauli_diagonal_diamond() -> Result<String, ricemath_diamond::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mut run = || -> Result<(), ricemath_diamond::Error> {
        use ricemath_diamond::pauli_diagonal_diamond;
        // One qubit: the weights of I, X, Y and Z.
        let weights = [0.5_f64, 0.3, -0.1, 0.3];
        let norm = pauli_diagonal_diamond(1, &weights)?;
        println!("{norm:.6}");
        Ok::<(), ricemath_diamond::Error>(())
    };
    run()?;
    Ok(out)
}

fn ex_pauli_channel_diamond() -> Result<String, ricemath_diamond::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mut run = || -> Result<(), ricemath_diamond::Error> {
        use ricemath_diamond::pauli_channel_diamond;
        let p = [0.9_f64, 0.1, 0.0, 0.0];
        let q = [0.8_f64, 0.1, 0.0, 0.1];
        let distance = pauli_channel_diamond(1, &p, &q)?;
        println!("{distance:.6}");
        Ok::<(), ricemath_diamond::Error>(())
    };
    run()?;
    Ok(out)
}

fn ex_qubit_ptm_diamond() -> Result<String, ricemath_diamond::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mut run = || -> Result<(), ricemath_diamond::Error> {
        use ricemath_diamond::qubit_ptm_diamond;
        let noisy = [0.9_f64, 0.9, 0.8];
        let perfect = [1.0_f64, 1.0, 1.0];
        let distance = qubit_ptm_diamond(&noisy, &perfect)?;
        println!("{distance:.6}");
        Ok::<(), ricemath_diamond::Error>(())
    };
    run()?;
    Ok(out)
}

fn ex_depolarizing_diamond() -> Result<String, ricemath_diamond::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mut run = || -> Result<(), ricemath_diamond::Error> {
        use ricemath_diamond::depolarizing_diamond;
        let distance = depolarizing_diamond(2, 0.1_f64, 0.3)?;
        println!("{distance:.6}");
        Ok::<(), ricemath_diamond::Error>(())
    };
    run()?;
    Ok(out)
}

fn ex_trace_norm() -> Result<String, ricemath_diamond::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mut run = || -> Result<(), ricemath_diamond::Error> {
        use ricemath_diamond::{Complex, trace_norm};
        let zero = Complex::<f64>::zero();
        let a = [Complex::new(1.0, 0.0), zero, zero, Complex::new(-3.0, 0.0)];
        let norm = trace_norm(2, &a)?;
        println!("{norm}");
        Ok::<(), ricemath_diamond::Error>(())
    };
    run()?;
    Ok(out)
}

fn ex_operator_norm() -> Result<String, ricemath_diamond::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mut run = || -> Result<(), ricemath_diamond::Error> {
        use ricemath_diamond::{Complex, operator_norm};
        let zero = Complex::<f64>::zero();
        let a = [Complex::new(1.0, 0.0), zero, zero, Complex::new(-3.0, 0.0)];
        let norm = operator_norm(2, &a)?;
        println!("{norm}");
        Ok::<(), ricemath_diamond::Error>(())
    };
    run()?;
    Ok(out)
}

fn ex_helstrom_success() -> Result<String, ricemath_diamond::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mut run = || -> Result<(), ricemath_diamond::Error> {
        use ricemath_diamond::{Complex, helstrom_success};
        let zero = Complex::<f64>::zero();
        let one = Complex::<f64>::one();
        // A state that is surely 0, against a fully mixed state.
        let rho = [one, zero, zero, zero];
        let half = Complex::new(0.5, 0.0);
        let sigma = [half, zero, zero, half];
        let success = helstrom_success(2, 0.5, &rho, &sigma)?;
        println!("{success}");
        Ok::<(), ricemath_diamond::Error>(())
    };
    run()?;
    Ok(out)
}

fn ex_choi_from_kraus() -> Result<String, ricemath_diamond::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mut run = || -> Result<(), ricemath_diamond::Error> {
        use ricemath_diamond::{Complex, choi_from_kraus};
        // A bit-flip channel: keep the qubit with weight 0.9, flip it with
        // weight 0.1.
        let zero = Complex::<f64>::zero();
        let one = Complex::<f64>::one();
        let keep = one.scale(0.9_f64.sqrt());
        let flip = one.scale(0.1_f64.sqrt());
        let kraus = [keep, zero, zero, keep, zero, flip, flip, zero];
        let mut j = [Complex::zero(); 16];
        choi_from_kraus(2, 2, &kraus, &mut j)?;
        let diagonal: Vec<f64> = (0..4)
            .map(|i| j.get(i * 4 + i).map_or(0.0, |z| z.re))
            .collect();
        println!("{diagonal:?}");
        Ok::<(), ricemath_diamond::Error>(())
    };
    run()?;
    Ok(out)
}

fn ex_choi_of_unitary() -> Result<String, ricemath_diamond::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mut run = || -> Result<(), ricemath_diamond::Error> {
        use ricemath_diamond::{Complex, choi_of_unitary};
        let zero = Complex::<f64>::zero();
        let one = Complex::<f64>::one();
        let z = [one, zero, zero, -one];
        let mut j = [Complex::zero(); 16];
        choi_of_unitary(2, &z, &mut j)?;
        // The trace of the Choi matrix is d, here 2.
        let trace: f64 = (0..4).map(|i| j.get(i * 4 + i).map_or(0.0, |z| z.re)).sum();
        println!("{trace}");
        Ok::<(), ricemath_diamond::Error>(())
    };
    run()?;
    Ok(out)
}

fn ex_choi_output_trace() -> Result<String, ricemath_diamond::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mut run = || -> Result<(), ricemath_diamond::Error> {
        use ricemath_diamond::{Complex, choi_of_unitary, choi_output_trace};
        let zero = Complex::<f64>::zero();
        let one = Complex::<f64>::one();
        let z = [one, zero, zero, -one];
        let mut j = [Complex::zero(); 16];
        choi_of_unitary(2, &z, &mut j)?;
        let mut traced = [Complex::zero(); 4];
        choi_output_trace(2, 2, &j, &mut traced)?;
        // A channel that keeps the trace gives the identity matrix.
        let real_parts: Vec<f64> = traced.iter().map(|z| z.re).collect();
        println!("{real_parts:?}");
        Ok::<(), ricemath_diamond::Error>(())
    };
    run()?;
    Ok(out)
}

fn ex_diamond_bounds() -> Result<String, ricemath_diamond::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mut run = || -> Result<(), ricemath_diamond::Error> {
        use ricemath_diamond::{Complex, choi_of_unitary, diamond_bounds};
        let zero = Complex::<f64>::zero();
        let one = Complex::<f64>::one();
        let z = [one, zero, zero, -one];
        let mut j = [Complex::zero(); 16];
        choi_of_unitary(2, &z, &mut j)?;
        let bounds = diamond_bounds(2, 2, &j)?;
        println!("{bounds:?}");
        Ok::<(), ricemath_diamond::Error>(())
    };
    run()?;
    Ok(out)
}

fn ex_diamond_distance_bounds() -> Result<String, ricemath_diamond::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mut run = || -> Result<(), ricemath_diamond::Error> {
        use ricemath_diamond::{Complex, choi_of_unitary, diamond_distance_bounds};
        let zero = Complex::<f64>::zero();
        let one = Complex::<f64>::one();
        let identity = [one, zero, zero, one];
        let z = [one, zero, zero, -one];
        let mut j_identity = [Complex::zero(); 16];
        let mut j_z = [Complex::zero(); 16];
        choi_of_unitary(2, &identity, &mut j_identity)?;
        choi_of_unitary(2, &z, &mut j_z)?;
        let bounds = diamond_distance_bounds(2, 2, &j_identity, &j_z)?;
        println!("{bounds:?}");
        Ok::<(), ricemath_diamond::Error>(())
    };
    run()?;
    Ok(out)
}

fn ex_diamond_lower_at() -> Result<String, ricemath_diamond::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mut run = || -> Result<(), ricemath_diamond::Error> {
        use ricemath_diamond::{Complex, choi_of_unitary, diamond_lower_at};
        let zero = Complex::<f64>::zero();
        let one = Complex::<f64>::one();
        let identity = [one, zero, zero, one];
        let z = [one, zero, zero, -one];
        let mut j_identity = [Complex::zero(); 16];
        let mut j_z = [Complex::zero(); 16];
        choi_of_unitary(2, &identity, &mut j_identity)?;
        choi_of_unitary(2, &z, &mut j_z)?;
        let diff: Vec<Complex<f64>> = j_z.iter().zip(&j_identity).map(|(a, b)| *a - *b).collect();
        // The input state is the fully mixed state I/2.
        let half = Complex::new(0.5, 0.0);
        let sigma = [half, zero, zero, half];
        let lower = diamond_lower_at(2, 2, &diff, &sigma)?;
        println!("{lower}");
        Ok::<(), ricemath_diamond::Error>(())
    };
    run()?;
    Ok(out)
}

fn ex_diamond_lower_product() -> Result<String, ricemath_diamond::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mut run = || -> Result<(), ricemath_diamond::Error> {
        use ricemath_diamond::{Complex, choi_of_unitary, diamond_lower_product};
        let zero = Complex::<f64>::zero();
        let one = Complex::<f64>::one();
        let identity = [one, zero, zero, one];
        let z = [one, zero, zero, -one];
        let mut j_identity = [Complex::zero(); 16];
        let mut j_z = [Complex::zero(); 16];
        choi_of_unitary(2, &identity, &mut j_identity)?;
        choi_of_unitary(2, &z, &mut j_z)?;
        let diff: Vec<Complex<f64>> = j_z.iter().zip(&j_identity).map(|(a, b)| *a - *b).collect();
        // The input state is the ket (|0> + |1>) / sqrt(2).
        let amplitude = Complex::new(0.5_f64.sqrt(), 0.0);
        let ket = [amplitude, amplitude];
        let lower = diamond_lower_product(2, 2, &diff, &ket)?;
        println!("{lower}");
        Ok::<(), ricemath_diamond::Error>(())
    };
    run()?;
    Ok(out)
}

fn ex_unitary_discrimination_from_phases() -> Result<String, ricemath_diamond::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mut run = || -> Result<(), ricemath_diamond::Error> {
        use ricemath_diamond::unitary_discrimination_from_phases;
        let phases = [0.0_f64, core::f64::consts::FRAC_PI_2];
        let success = unitary_discrimination_from_phases(0.5, &phases)?;
        println!("{success:.6}");
        Ok::<(), ricemath_diamond::Error>(())
    };
    run()?;
    Ok(out)
}

fn ex_unitary_discrimination_qubit() -> Result<String, ricemath_diamond::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mut run = || -> Result<(), ricemath_diamond::Error> {
        use ricemath_diamond::{Complex, unitary_discrimination_qubit};
        // The identity gate against the S gate.
        let zero = Complex::<f64>::zero();
        let one = Complex::<f64>::one();
        let identity = [one, zero, zero, one];
        let s_gate = [one, zero, zero, Complex::new(0.0, 1.0)];
        let success = unitary_discrimination_qubit(0.5, &identity, &s_gate)?;
        println!("{success:.6}");
        Ok::<(), ricemath_diamond::Error>(())
    };
    run()?;
    Ok(out)
}

fn ex_pauli_twirl() -> Result<String, ricemath_diamond::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mut run = || -> Result<(), ricemath_diamond::Error> {
        use ricemath_diamond::{Complex, choi_from_kraus, pauli_twirl};
        // The bit-flip channel of the example of choi_from_kraus.
        let zero = Complex::<f64>::zero();
        let one = Complex::<f64>::one();
        let keep = one.scale(0.9_f64.sqrt());
        let flip = one.scale(0.1_f64.sqrt());
        let kraus = [keep, zero, zero, keep, zero, flip, flip, zero];
        let mut j = [Complex::zero(); 16];
        choi_from_kraus(2, 2, &kraus, &mut j)?;
        let mut probabilities = [0.0_f64; 4];
        pauli_twirl(1, &j, &mut probabilities)?;
        println!("{probabilities:.6?}");
        Ok::<(), ricemath_diamond::Error>(())
    };
    run()?;
    Ok(out)
}

fn ex_average_gate_fidelity() -> Result<String, ricemath_diamond::Error> {
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mut run = || -> Result<(), ricemath_diamond::Error> {
        use ricemath_diamond::{Complex, average_gate_fidelity, choi_of_unitary};
        // The Pauli Z gate against the identity.
        let zero = Complex::<f64>::zero();
        let one = Complex::<f64>::one();
        let z = [one, zero, zero, -one];
        let mut j = [Complex::zero(); 16];
        choi_of_unitary(2, &z, &mut j)?;
        let fidelity = average_gate_fidelity(2, &j)?;
        println!("{fidelity:.6}");
        Ok::<(), ricemath_diamond::Error>(())
    };
    run()?;
    Ok(out)
}

/// The outputs of all examples, in README order.
fn example_outputs() -> Vec<(&'static str, Result<String, ricemath_diamond::Error>)> {
    vec![
        ("quick_start_result", ex_quick_start_result()),
        ("quick_start_error", ex_quick_start_error()),
        ("hermitian_eigenvalues", ex_hermitian_eigenvalues()),
        ("hermitian_eigen", ex_hermitian_eigen()),
        ("psd_sqrt", ex_psd_sqrt()),
        (
            "unitary_diamond_from_phases",
            ex_unitary_diamond_from_phases(),
        ),
        ("unitary_diamond_qubit", ex_unitary_diamond_qubit()),
        ("pauli_diagonal_diamond", ex_pauli_diagonal_diamond()),
        ("pauli_channel_diamond", ex_pauli_channel_diamond()),
        ("qubit_ptm_diamond", ex_qubit_ptm_diamond()),
        ("depolarizing_diamond", ex_depolarizing_diamond()),
        ("trace_norm", ex_trace_norm()),
        ("operator_norm", ex_operator_norm()),
        ("helstrom_success", ex_helstrom_success()),
        ("choi_from_kraus", ex_choi_from_kraus()),
        ("choi_of_unitary", ex_choi_of_unitary()),
        ("choi_output_trace", ex_choi_output_trace()),
        ("diamond_bounds", ex_diamond_bounds()),
        ("diamond_distance_bounds", ex_diamond_distance_bounds()),
        ("diamond_lower_at", ex_diamond_lower_at()),
        ("diamond_lower_product", ex_diamond_lower_product()),
        (
            "unitary_discrimination_from_phases",
            ex_unitary_discrimination_from_phases(),
        ),
        (
            "unitary_discrimination_qubit",
            ex_unitary_discrimination_qubit(),
        ),
        ("pauli_twirl", ex_pauli_twirl()),
        ("average_gate_fidelity", ex_average_gate_fidelity()),
    ]
}
// END GENERATED EXAMPLES

/// Each README Rust block that is followed by a text block: the code and the printed result.
fn readme_examples() -> Vec<(String, String)> {
    let readme = include_str!("../README.md");
    let mut found = Vec::new();
    for part in readme.split("```rust\n").skip(1) {
        let (code, rest) = part.split_once("```").unwrap_or_default();
        if let Some(text) = rest.trim_start().strip_prefix("```text\n") {
            let output = text.split("```").next().unwrap_or_default();
            found.push((code.to_string(), output.to_string()));
        }
    }
    found
}

#[test]
#[ignore = "prints the results of the examples, to write them in the README"]
fn print_example_outputs() {
    for (name, output) in example_outputs() {
        println!("EXAMPLE {name:?} {:?}", output.unwrap_or_default());
    }
}

#[test]
fn readme_example_outputs_match_the_printed_results() {
    // Given each README example, when it runs, then it gives the result that the README shows.
    let readme = readme_examples();
    let outputs = example_outputs();
    assert_eq!(
        readme.len(),
        outputs.len(),
        "one runnable copy for each example"
    );
    for ((code, shown), (name, printed)) in readme.iter().zip(outputs) {
        let printed = printed.unwrap_or_else(|error| panic!("{name} gave {error}"));
        assert_eq!(shown, &printed, "printed result of {name}");
        assert_ne!(code, "");
    }
}

#[test]
fn readme_rust_blocks_match_runnable_tests() {
    // Given the README, when an example block changes, then its compiled copy must match.
    // The narrower README layout can add a trailing comma to a broken import list.
    let squeeze = |text: &str| {
        let joined: String = text.chars().filter(|c| !c.is_whitespace()).collect();
        joined.replace(",}", "}")
    };
    let tests = squeeze(include_str!("doc_examples.rs"));
    let examples = readme_examples();
    assert!(
        examples.len() >= 24,
        "quick start and one example for each function"
    );
    for (code, _) in examples {
        let body = squeeze(&code);
        assert!(
            tests.contains(&body),
            "README example differs from its test"
        );
    }
}

#[test]
fn readme_indexes_every_root_function() {
    // Given root re-exports, when the index is read, then each function has one row.
    let readme = include_str!("../README.md");
    for export in include_str!("../src/lib.rs").split("pub use ").skip(1) {
        let statement = export.split(';').next().unwrap_or_default();
        if let Some((_, names)) = statement.split_once("::{") {
            for name in names.trim_end_matches('}').split(',').map(str::trim) {
                if name.starts_with(char::is_lowercase) {
                    let row = format!("\n- [`{name}`](#{name}): returns ");
                    assert_eq!(readme.matches(&row).count(), 1, "index entry for {name}");
                }
            }
        }
    }
}

#[test]
fn guide_pages_have_required_sections_and_matching_rust_tests() {
    // Given a guide, when its Rust block changes, then its runnable test must match.
    let pages = [
        include_str!("../docs/guide/unitary-channel-diamond-distance.md"),
        include_str!("../docs/guide/pauli-depolarizing-diamond-distance.md"),
        include_str!("../docs/guide/choi-matrix-from-kraus-operators.md"),
        include_str!("../docs/guide/diamond-norm-bounds-from-choi-matrix.md"),
        include_str!("../docs/guide/hermitian-eigenvalues-and-matrix-norms.md"),
        include_str!("../docs/guide/helstrom-state-and-channel-discrimination.md"),
        include_str!("../docs/guide/pauli-twirl-and-average-gate-fidelity.md"),
    ];
    let tests: String = include_str!("doc_examples.rs")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    for page in pages {
        assert!(page.lines().count() <= 70);
        for section in [
            "## Inputs",
            "## Handle errors",
            "## Accuracy",
            "## Pitfalls",
            "## Related",
        ] {
            assert!(page.contains(section), "missing {section}");
        }
        let blocks: Vec<_> = page.split("```rust\n").skip(1).collect();
        assert_eq!(blocks.len(), 1, "each guide needs one complete example");
        for block in blocks {
            let body: String = block
                .split("```")
                .next()
                .unwrap_or_default()
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect();
            assert!(tests.contains(&body), "guide example differs from its test");
        }
    }
}

#[test]
fn unitary_channel_diamond_distance_block_1() -> Result<(), Box<dyn core::error::Error>> {
    // Given valid guide inputs, when the public API runs, then it returns the printed result.
    use ricemath_diamond::{Complex, unitary_diamond_from_phases, unitary_diamond_qubit};
    use std::io::Write;
    // Eigenphases of U^dagger V, in radians: identity versus Pauli Z.
    let phases = [0.0_f64, core::f64::consts::PI];
    let distance = unitary_diamond_from_phases(&phases)?;
    let one = Complex::<f64>::one();
    let zero = Complex::zero();
    let identity = [one, zero, zero, one];
    let z = [one, zero, zero, -one];
    let matrix_distance = unitary_diamond_qubit(&identity, &z)?;
    assert!((distance - matrix_distance).abs() <= f64::EPSILON);
    writeln!(std::io::stdout(), "Full diamond distance: {distance}")?;
    Ok(())
}

#[test]
fn pauli_depolarizing_diamond_distance_block_1() -> Result<(), Box<dyn core::error::Error>> {
    // Given valid guide inputs, when the public API runs, then it returns the printed result.
    use ricemath_diamond::{depolarizing_diamond, pauli_channel_diamond};
    use std::io::Write;
    // Dimensionless Pauli probabilities in I, X, Y, Z order; one qubit.
    let identity = [1.0_f64, 0.0, 0.0, 0.0];
    let bit_flip = [0.0, 1.0, 0.0, 0.0];
    let distance = pauli_channel_diamond(1, &identity, &bit_flip)?;
    // Dimension count 2; dimensionless depolarizing strengths.
    let depolarizing = depolarizing_diamond(2, 0.0_f64, 1.0)?;
    assert!((0.0..=2.0).contains(&distance));
    writeln!(
        std::io::stdout(),
        "Pauli: {distance}; depolarizing: {depolarizing}"
    )?;
    Ok(())
}

#[test]
fn choi_matrix_from_kraus_operators_block_1() -> Result<(), Box<dyn core::error::Error>> {
    // Given valid guide inputs, when the public API runs, then it returns the printed result.
    use ricemath_diamond::{Complex, choi_from_kraus, choi_of_unitary, choi_output_trace};
    use std::io::Write;
    // One dimensionless 2 by 2 Kraus operator: the identity channel.
    let one = Complex::<f64>::one();
    let zero = Complex::zero();
    let kraus = [one, zero, zero, one];
    let mut choi = [zero; 16];
    choi_from_kraus(2, 2, &kraus, &mut choi)?;
    let mut unitary_choi = [zero; 16];
    choi_of_unitary(2, &kraus, &mut unitary_choi)?;
    assert!(
        choi.iter()
            .zip(unitary_choi)
            .all(|(a, b)| (*a - b).abs() <= f64::EPSILON)
    );
    let mut output_trace = [zero; 4];
    choi_output_trace(2, 2, &choi, &mut output_trace)?;
    assert!(
        output_trace
            .iter()
            .zip(kraus)
            .all(|(a, b)| (*a - b).abs() <= f64::EPSILON)
    );
    writeln!(
        std::io::stdout(),
        "Choi: {choi:?}; output trace: {output_trace:?}"
    )?;
    Ok(())
}

#[test]
fn diamond_norm_bounds_from_choi_matrix_block_1() -> Result<(), Box<dyn core::error::Error>> {
    // Given valid guide inputs, when the public API runs, then it returns the printed result.
    use ricemath_diamond::{Complex, choi_of_unitary, diamond_bounds, diamond_distance_bounds};
    use std::io::Write;
    let one = Complex::<f64>::one();
    let zero = Complex::zero();
    let identity = [one, zero, zero, one];
    let x = [zero, one, one, zero];
    // Dimensionless, input-first Choi matrices for two qubit channels.
    let mut j_identity = [zero; 16];
    let mut j_x = [zero; 16];
    choi_of_unitary(2, &identity, &mut j_identity)?;
    choi_of_unitary(2, &x, &mut j_x)?;
    let norm = diamond_bounds(2, 2, &j_identity)?;
    let distance = diamond_distance_bounds(2, 2, &j_identity, &j_x)?;
    assert!(norm.lower <= norm.upper);
    assert!(distance.lower <= distance.upper);
    writeln!(std::io::stdout(), "Norm: {norm:?}; distance: {distance:?}")?;
    Ok(())
}

#[test]
fn readme_and_guide_links_resolve_inside_repository() -> Result<(), Box<dyn core::error::Error>> {
    // Given README and guides, when links are followed, then each target exists in this repo.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).canonicalize()?;
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide"))? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "md") {
            pages.push(path);
        }
    }
    for page in pages {
        let text = std::fs::read_to_string(&page)?;
        let parent = page.parent().ok_or("page has no parent")?;
        for link in text.split("](").skip(1) {
            let target = link.split(')').next().ok_or("unclosed link")?;
            let base = "https://github.com/ricemath/ricemath-diamond/blob/main/";
            if target.starts_with('#')
                || (target.starts_with("https://") && !target.starts_with(base))
            {
                continue;
            }
            let target = target.strip_prefix(base).unwrap_or(target);
            let path = target.split('#').next().ok_or("missing link path")?;
            let parent = if page == root.join("README.md") {
                root.as_path()
            } else {
                parent
            };
            let resolved = parent.join(path).canonicalize()?;
            assert!(resolved.starts_with(&root), "outside repository: {target}");
        }
    }
    Ok(())
}

#[test]
fn guide_index_covers_readme_tasks_and_questions() -> Result<(), Box<dyn core::error::Error>> {
    // Given README task groups, when the index is read, then each has a page and question map.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = std::fs::read_to_string(root.join("docs/guide/index.md"))?;
    let readme = include_str!("../README.md");
    let tasks = readme
        .split("## Functions")
        .nth(1)
        .and_then(|text| text.split("## Errors").next())
        .ok_or("missing task groups")?;
    let guide_base = "](https://github.com/ricemath/ricemath-diamond/blob/main/docs/guide/";
    assert!(
        tasks.contains(guide_base),
        "the guide links are in the README"
    );
    for link in tasks.split(guide_base).skip(1) {
        let target = link.split(')').next().ok_or("unclosed task link")?;
        if target != "index.md" {
            assert!(index.contains(target), "task missing from index: {target}");
            assert!(root.join("docs/guide").join(target).is_file());
        }
    }
    let questions = index
        .split("## Which function do I need?")
        .nth(1)
        .ok_or("missing question map")?;
    for export in include_str!("../src/lib.rs").split("pub use ").skip(1) {
        let statement = export.split(';').next().unwrap_or_default();
        if let Some((_, names)) = statement.split_once("::{") {
            for name in names.trim_end_matches('}').split(',').map(str::trim) {
                if name.starts_with(char::is_lowercase) {
                    assert!(
                        questions.contains(&format!("`{name}`")),
                        "missing function: {name}"
                    );
                }
            }
        }
    }
    Ok(())
}

#[test]
fn hermitian_eigenvalues_and_matrix_norms_block_1() -> Result<(), Box<dyn core::error::Error>> {
    // Given valid guide inputs, when the public API runs, then the example assertions hold.
    use ricemath_diamond::{
        Complex, hermitian_eigen, hermitian_eigenvalues, operator_norm, psd_sqrt, trace_norm,
    };
    use std::io::Write;
    let zero = Complex::<f64>::zero();
    let a = [Complex::real(1.0), zero, zero, Complex::real(4.0)];
    let mut values = [0.0; 2];
    let mut spectrum = [0.0; 2];
    let mut vectors = [zero; 4];
    let mut root = [zero; 4];
    hermitian_eigen(2, &a, &mut values, &mut vectors)?;
    hermitian_eigenvalues(2, &a, &mut spectrum)?;
    psd_sqrt(2, &a, &mut root)?;
    let trace = trace_norm(2, &a)?;
    let operator = operator_norm(2, &a)?;
    assert!(
        values
            .iter()
            .zip(spectrum)
            .all(|(a, b)| (*a - b).abs() <= f64::EPSILON)
    );
    assert!(trace >= operator);
    assert!(
        root.iter()
            .zip([1.0, 0.0, 0.0, 2.0])
            .all(|(a, b)| (*a - Complex::real(b)).abs() <= f64::EPSILON)
    );
    writeln!(
        std::io::stdout(),
        "Eigenvalues: {values:?}; trace norm: {trace}; operator norm: {operator}"
    )?;
    Ok(())
}

#[test]
fn helstrom_state_and_channel_discrimination_block_1() -> Result<(), Box<dyn core::error::Error>> {
    // Given valid guide inputs, when the public API runs, then the example assertions hold.
    use ricemath_diamond::{
        Complex, helstrom_success, unitary_discrimination_from_phases, unitary_discrimination_qubit,
    };
    use std::io::Write;
    let one = Complex::<f64>::one();
    let zero = Complex::zero();
    let rho = [one, zero, zero, zero];
    let sigma = [zero, zero, zero, one];
    let prior = 0.5_f64;
    let states = helstrom_success(2, prior, &rho, &sigma)?;
    let identity = [one, zero, zero, one];
    let z = [one, zero, zero, -one];
    let channels = unitary_discrimination_qubit(prior, &identity, &z)?;
    let phases = [0.0, core::f64::consts::PI];
    let from_phases = unitary_discrimination_from_phases(prior, &phases)?;
    assert!((states - 1.0).abs() <= f64::EPSILON);
    assert!((channels - from_phases).abs() <= f64::EPSILON);
    assert!((channels - 1.0).abs() <= f64::EPSILON);
    writeln!(
        std::io::stdout(),
        "State success: {states}; channel success: {channels}"
    )?;
    Ok(())
}

#[test]
fn pauli_twirl_and_average_gate_fidelity_block_1() -> Result<(), Box<dyn core::error::Error>> {
    // Given valid guide inputs, when the public API runs, then the example assertions hold.
    use ricemath_diamond::{Complex, average_gate_fidelity, choi_of_unitary, pauli_twirl};
    use std::io::Write;
    let one = Complex::<f64>::one();
    let zero = Complex::zero();
    let identity = [one, zero, zero, one];
    let mut j = [zero; 16];
    choi_of_unitary(2, &identity, &mut j)?;
    let mut probabilities = [0.0_f64; 4];
    pauli_twirl(1, &j, &mut probabilities)?;
    let fidelity = average_gate_fidelity(2, &j)?;
    assert!(
        probabilities
            .iter()
            .zip([1.0, 0.0, 0.0, 0.0])
            .all(|(a, b)| (*a - b).abs() <= f64::EPSILON)
    );
    assert!((fidelity - 1.0).abs() <= f64::EPSILON);
    writeln!(
        std::io::stdout(),
        "Pauli probabilities: {probabilities:?}; average fidelity: {fidelity}"
    )?;
    Ok(())
}

//! Part (b): the public functions of the ctypes layer, by source module, in f64 and f32 forms.
//!
//! Each function has the name and the parameter names of the ctypes function. An input converts
//! as the ctypes layer converts it: a size through `int`, a real through `float`, a sequence item
//! through `float` or `complex`. A slice input is read through the buffer protocol when it holds
//! `f64` or `f32` items, else item by item. The math runs with the GIL released.

use pyo3::buffer::PyBuffer;
use pyo3::exceptions::{PyOverflowError, PyRuntimeError};
use pyo3::prelude::*;
use pyo3::sync::PyOnceLock;
use pyo3::types::{PyComplex, PyTuple};
use pyo3::IntoPyObjectExt;
use ricemath_diamond::{Complex, DiamondBounds, Float};

/// The class `DiamondBounds` of the module, set once by the module init.
pub(crate) static BOUNDS: PyOnceLock<Py<PyAny>> = PyOnceLock::new();

/// A float type of the core with the conversions of a ctypes `c_double` or `c_float`.
pub(crate) trait Elem: Float + Send + Sync + 'static {
    /// The value of a Python float, rounded as the C cast rounds it.
    fn from_f64(x: f64) -> Self;
    /// The exact value as a Python float.
    fn to_f64(self) -> f64;
}

impl Elem for f64 {
    fn from_f64(x: f64) -> Self {
        x
    }
    fn to_f64(self) -> f64 {
        self
    }
}

impl Elem for f32 {
    #[expect(clippy::cast_possible_truncation, reason = "ctypes c_float rounds as the C cast")]
    fn from_f64(x: f64) -> Self {
        x as f32
    }
    fn to_f64(self) -> f64 {
        f64::from(self)
    }
}

/// Calls the Python builtin `name` with one argument.
fn builtin<'py>(x: &Bound<'py, PyAny>, name: &str) -> PyResult<Bound<'py, PyAny>> {
    x.py().import("builtins")?.getattr(name)?.call1((x,))
}

/// A `size_t` argument: `int(x)` masked to 64 bits, as ctypes passes it.
fn size(x: &Bound<'_, PyAny>) -> PyResult<usize> {
    let value: u64 = builtin(x, "int")?.call_method1("__and__", (u64::MAX,))?.extract()?;
    usize::try_from(value).map_err(|_| PyOverflowError::new_err("the size must fit size_t"))
}

/// A `uint32_t` argument: `int(x)`, or `OverflowError` as in the ctypes layer.
fn u32_of(name: &str, x: &Bound<'_, PyAny>) -> PyResult<u32> {
    builtin(x, "int")?
        .extract::<u32>()
        .map_err(|_| PyOverflowError::new_err(format!("{name} must fit uint32_t")))
}

/// A real argument: `float(x)`.
fn real<T: Elem>(x: &Bound<'_, PyAny>) -> PyResult<T> {
    Ok(T::from_f64(builtin(x, "float")?.extract()?))
}

/// The items of a sequence as Python objects, after `len` as the ctypes layer calls it.
fn items<'py>(x: &Bound<'py, PyAny>) -> PyResult<Vec<Bound<'py, PyAny>>> {
    x.len()?;
    builtin(x, "list")?.try_iter()?.collect()
}

/// The values of an `f64` or `f32` buffer, or `None` when `x` has no such buffer.
fn buffer(x: &Bound<'_, PyAny>) -> PyResult<Option<Vec<f64>>> {
    if let Ok(b) = PyBuffer::<f64>::get(x) {
        return b.to_vec(x.py()).map(Some);
    }
    if let Ok(b) = PyBuffer::<f32>::get(x) {
        return Ok(Some(b.to_vec(x.py())?.into_iter().map(f64::from).collect()));
    }
    Ok(None)
}

/// A real sequence: a buffer, or `float` of each item.
fn reals<T: Elem>(x: &Bound<'_, PyAny>) -> PyResult<Vec<T>> {
    if let Some(values) = buffer(x)? {
        return Ok(values.into_iter().map(T::from_f64).collect());
    }
    items(x)?.iter().map(real::<T>).collect()
}

/// A complex sequence: a real buffer, or `complex` of each item.
fn complexes<T: Elem>(x: &Bound<'_, PyAny>) -> PyResult<Vec<Complex<T>>> {
    if let Some(values) = buffer(x)? {
        let zero = T::from_f64(0.0);
        return Ok(values.into_iter().map(|v| Complex::new(T::from_f64(v), zero)).collect());
    }
    items(x)?
        .iter()
        .map(|item| {
            let z = builtin(item, "complex")?;
            let re: f64 = z.getattr("real")?.extract()?;
            let im: f64 = z.getattr("imag")?.extract()?;
            Ok(Complex::new(T::from_f64(re), T::from_f64(im)))
        })
        .collect()
}

/// Writes real results back into the caller's sequence.
fn put_reals<T: Elem>(x: &Bound<'_, PyAny>, values: &[T]) -> PyResult<()> {
    values.iter().enumerate().try_for_each(|(i, v)| x.set_item(i, v.to_f64()))
}

/// Writes complex results back into the caller's sequence.
fn put_complexes<T: Elem>(x: &Bound<'_, PyAny>, values: &[Complex<T>]) -> PyResult<()> {
    values.iter().enumerate().try_for_each(|(i, z)| {
        x.set_item(i, PyComplex::from_doubles(x.py(), z.re.to_f64(), z.im.to_f64()))
    })
}

/// A real result as a Python float.
fn give_real<T: Elem>(py: Python<'_>, value: T) -> PyResult<Py<PyAny>> {
    value.to_f64().into_py_any(py)
}

/// A count result as a Python int.
fn give_count(py: Python<'_>, value: u32) -> PyResult<Py<PyAny>> {
    value.into_py_any(py)
}

/// A bounds result as an instance of the module's `DiamondBounds`.
fn give_bounds<T: Elem>(py: Python<'_>, value: DiamondBounds<T>) -> PyResult<Py<PyAny>> {
    let class = BOUNDS
        .get(py)
        .ok_or_else(|| PyRuntimeError::new_err("the module is not initialized"))?;
    Ok(class.bind(py).call1((value.lower.to_f64(), value.upper.to_f64()))?.unbind())
}

/// The output sequences of a call: one is returned as is, two as a tuple.
fn give_outs(py: Python<'_>, outs: Vec<Bound<'_, PyAny>>) -> PyResult<Py<PyAny>> {
    if outs.len() == 1 {
        if let Some(only) = outs.into_iter().next() {
            return Ok(only.unbind());
        }
        return Err(PyRuntimeError::new_err("no output"));
    }
    Ok(PyTuple::new(py, outs)?.into_any().unbind())
}

/// Makes the f64 and the f32 Python functions of one core function.
///
/// `names` lists the C parameters in order (for the error position); inputs come first, then
/// the outputs. `$res` is `real`, `count`, `bounds` or `outs`.
macro_rules! twin {
    (
        $f64:ident, $f32:ident, $names:expr,
        ($($arg:ident: $kind:ident),*) [$($out:ident: $okind:ident),*],
        $res:ident, $m:ident::$core:ident($($e:expr),*)
    ) => {
        #[doc = concat!("`", stringify!($f64), "` of the ctypes layer (f64).")]
        #[pyfunction]
        #[pyo3(signature = ($($arg,)* $($out,)*))]
        fn $f64<'py>(
            py: Python<'py>, $($arg: &Bound<'py, PyAny>,)* $($out: &Bound<'py, PyAny>,)*
        ) -> PyResult<Py<PyAny>> {
            twin!(@body f64, py, $names, ($($arg: $kind),*) [$($out: $okind),*], $res,
                $m::$core($($e),*))
        }
        #[doc = concat!("`", stringify!($f32), "` of the ctypes layer (f32).")]
        #[pyfunction]
        #[pyo3(signature = ($($arg,)* $($out,)*))]
        fn $f32<'py>(
            py: Python<'py>, $($arg: &Bound<'py, PyAny>,)* $($out: &Bound<'py, PyAny>,)*
        ) -> PyResult<Py<PyAny>> {
            twin!(@body f32, py, $names, ($($arg: $kind),*) [$($out: $okind),*], $res,
                $m::$core($($e),*))
        }
    };
    (
        @body $t:ty, $py:ident, $names:expr,
        ($($arg:ident: $kind:ident),*) [$($out:ident: $okind:ident),*],
        $res:ident, $m:ident::$core:ident($($e:expr),*)
    ) => {{
        $(let $arg = twin!(@in $kind, $t, $arg);)*
        $(let mut $out = (twin!(@in $okind, $t, $out), $out);)*
        let result = $py.detach(|| ricemath_diamond::$m::$core::<$t>($($e),*));
        let value = result.map_err(|e| crate::error_of($py, &e, &$names))?;
        twin!(@res $res, $py, value, [$($out: $okind),*])
    }};
    (@in S, $t:ty, $x:ident) => { size($x)? };
    (@in R, $t:ty, $x:ident) => { real::<$t>($x)? };
    (@in U, $t:ty, $x:ident) => { u32_of(stringify!($x), $x)? };
    (@in IR, $t:ty, $x:ident) => { reals::<$t>($x)? };
    (@in IC, $t:ty, $x:ident) => { complexes::<$t>($x)? };
    (@in OR, $t:ty, $x:ident) => { reals::<$t>($x)? };
    (@in OC, $t:ty, $x:ident) => { complexes::<$t>($x)? };
    (@res real, $py:ident, $v:ident, []) => { give_real($py, $v) };
    (@res count, $py:ident, $v:ident, []) => { give_count($py, $v) };
    (@res bounds, $py:ident, $v:ident, []) => { give_bounds($py, $v) };
    (@res outs, $py:ident, $v:ident, [$($out:ident: $okind:ident),*]) => {{
        let () = $v;
        $(twin!(@put $okind, $out);)*
        give_outs($py, vec![$($out.1.clone()),*])
    }};
    (@put OR, $out:ident) => { put_reals($out.1, &$out.0)? };
    (@put OC, $out:ident) => { put_complexes($out.1, &$out.0)? };
}

// Source module `pauli`.
twin!(pauli_diagonal_diamond, pauli_diagonal_diamond_f32, ["n", "c", "c_len", "out"],
    (n: S, c: IR) [], real, pauli::pauli_diagonal_diamond(n, &c));
twin!(pauli_channel_diamond, pauli_channel_diamond_f32,
    ["n", "p", "p_len", "q", "q_len", "out"],
    (n: S, p: IR, q: IR) [], real, pauli::pauli_channel_diamond(n, &p, &q));
twin!(qubit_ptm_diamond, qubit_ptm_diamond_f32, ["a", "a_len", "b", "b_len", "out"],
    (a: IR, b: IR) [], real, pauli::qubit_ptm_diamond(&a, &b));
twin!(depolarizing_diamond, depolarizing_diamond_f32, ["d", "p", "q", "out"],
    (d: S, p: R, q: R) [], real, pauli::depolarizing_diamond(d, p, q));
twin!(weyl_channel_diamond, weyl_channel_diamond_f32, ["d", "p", "p_len", "q", "q_len", "out"],
    (d: S, p: IR, q: IR) [], real, pauli::weyl_channel_diamond(d, &p, &q));
twin!(dephasing_diamond, dephasing_diamond_f32, ["d", "p", "q", "out"],
    (d: S, p: R, q: R) [], real, pauli::dephasing_diamond(d, p, q));
twin!(weyl_channel_choi, weyl_channel_choi_f32, ["d", "p", "p_len", "out", "out_len"],
    (d: S, p: IR) [out: OC], outs, pauli::weyl_channel_choi(d, &p, &mut out.0));

// Source module `unitary`.
twin!(unitary_diamond_from_phases, unitary_diamond_from_phases_f32,
    ["phases", "phases_len", "out"],
    (phases: IR) [], real, unitary::unitary_diamond_from_phases(&phases));
twin!(unitary_diamond_qubit, unitary_diamond_qubit_f32, ["u", "u_len", "v", "v_len", "out"],
    (u: IC, v: IC) [], real, unitary::unitary_diamond_qubit(&u, &v));

// Source module `discrim`.
twin!(unitary_discrimination_from_phases, unitary_discrimination_from_phases_f32,
    ["prior", "phases", "phases_len", "out"],
    (prior: R, phases: IR) [], real,
    discrim::unitary_discrimination_from_phases(prior, &phases));
twin!(unitary_discrimination_qubit, unitary_discrimination_qubit_f32,
    ["prior", "u", "u_len", "v", "v_len", "out"],
    (prior: R, u: IC, v: IC) [], real, discrim::unitary_discrimination_qubit(prior, &u, &v));
twin!(unitary_diamond_copies_from_phases, unitary_diamond_copies_from_phases_f32,
    ["phases", "phases_len", "copies", "out"],
    (phases: IR, copies: U) [], real,
    discrim::unitary_diamond_copies_from_phases(&phases, copies));
twin!(unitary_discrimination_copies_from_phases, unitary_discrimination_copies_from_phases_f32,
    ["prior", "phases", "phases_len", "copies", "out"],
    (prior: R, phases: IR, copies: U) [], real,
    discrim::unitary_discrimination_copies_from_phases(prior, &phases, copies));
twin!(copies_for_perfect_discrimination, copies_for_perfect_discrimination_f32,
    ["phases", "phases_len", "out"],
    (phases: IR) [], count, discrim::copies_for_perfect_discrimination(&phases));
twin!(pauli_channel_discrimination, pauli_channel_discrimination_f32,
    ["prior", "n", "p", "p_len", "q", "q_len", "out"],
    (prior: R, n: S, p: IR, q: IR) [], real,
    discrim::pauli_channel_discrimination(prior, n, &p, &q));
twin!(depolarizing_discrimination, depolarizing_discrimination_f32,
    ["prior", "d", "p", "q", "out"],
    (prior: R, d: S, p: R, q: R) [], real, discrim::depolarizing_discrimination(prior, d, p, q));
twin!(qubit_ptm_discrimination, qubit_ptm_discrimination_f32,
    ["prior", "a", "a_len", "b", "b_len", "out"],
    (prior: R, a: IR, b: IR) [], real, discrim::qubit_ptm_discrimination(prior, &a, &b));

// Source module `eigen`.
twin!(hermitian_eigenvalues, hermitian_eigenvalues_f32,
    ["d", "a", "a_len", "values", "values_len"],
    (d: S, a: IC) [values: OR], outs, eigen::hermitian_eigenvalues(d, &a, &mut values.0));
twin!(hermitian_eigen, hermitian_eigen_f32,
    ["d", "a", "a_len", "values", "values_len", "vectors", "vectors_len"],
    (d: S, a: IC) [values: OR, vectors: OC], outs,
    eigen::hermitian_eigen(d, &a, &mut values.0, &mut vectors.0));
twin!(psd_sqrt, psd_sqrt_f32, ["d", "a", "a_len", "out", "out_len"],
    (d: S, a: IC) [out: OC], outs, eigen::psd_sqrt(d, &a, &mut out.0));

// Source module `norms`.
twin!(trace_norm, trace_norm_f32, ["d", "a", "a_len", "out"],
    (d: S, a: IC) [], real, norms::trace_norm(d, &a));
twin!(operator_norm, operator_norm_f32, ["d", "a", "a_len", "out"],
    (d: S, a: IC) [], real, norms::operator_norm(d, &a));
twin!(helstrom_success, helstrom_success_f32,
    ["d", "prior", "rho", "rho_len", "sigma", "sigma_len", "out"],
    (d: S, prior: R, rho: IC, sigma: IC) [], real,
    norms::helstrom_success(d, prior, &rho, &sigma));
twin!(schatten_norm, schatten_norm_f32, ["d", "a", "a_len", "p", "out"],
    (d: S, a: IC, p: R) [], real, norms::schatten_norm(d, &a, p));
twin!(state_fidelity, state_fidelity_f32, ["d", "rho", "rho_len", "sigma", "sigma_len", "out"],
    (d: S, rho: IC, sigma: IC) [], real, norms::state_fidelity(d, &rho, &sigma));

// Source module `choi`.
twin!(choi_from_kraus, choi_from_kraus_f32,
    ["d_in", "d_out", "kraus", "kraus_len", "out", "out_len"],
    (d_in: S, d_out: S, kraus: IC) [out: OC], outs,
    choi::choi_from_kraus(d_in, d_out, &kraus, &mut out.0));
twin!(choi_of_unitary, choi_of_unitary_f32, ["d", "u", "u_len", "out", "out_len"],
    (d: S, u: IC) [out: OC], outs, choi::choi_of_unitary(d, &u, &mut out.0));
twin!(choi_output_trace, choi_output_trace_f32,
    ["d_in", "d_out", "j", "j_len", "out", "out_len"],
    (d_in: S, d_out: S, j: IC) [out: OC], outs,
    choi::choi_output_trace(d_in, d_out, &j, &mut out.0));

// Source module `bounds`.
twin!(diamond_bounds, diamond_bounds_f32, ["d_in", "d_out", "j", "j_len", "out"],
    (d_in: S, d_out: S, j: IC) [], bounds, bounds::diamond_bounds(d_in, d_out, &j));
twin!(diamond_distance_bounds, diamond_distance_bounds_f32,
    ["d_in", "d_out", "j1", "j1_len", "j2", "j2_len", "out"],
    (d_in: S, d_out: S, j1: IC, j2: IC) [], bounds,
    bounds::diamond_distance_bounds(d_in, d_out, &j1, &j2));

// Source module `witness`.
twin!(diamond_lower_at, diamond_lower_at_f32,
    ["d_in", "d_out", "j", "j_len", "sigma", "sigma_len", "out"],
    (d_in: S, d_out: S, j: IC, sigma: IC) [], real,
    witness::diamond_lower_at(d_in, d_out, &j, &sigma));
twin!(diamond_lower_product, diamond_lower_product_f32,
    ["d_in", "d_out", "j", "j_len", "ket", "ket_len", "out"],
    (d_in: S, d_out: S, j: IC, ket: IC) [], real,
    witness::diamond_lower_product(d_in, d_out, &j, &ket));

// Source module `twirl`.
twin!(pauli_twirl, pauli_twirl_f32, ["n", "j", "j_len", "out", "out_len"],
    (n: S, j: IC) [out: OR], outs, twirl::pauli_twirl(n, &j, &mut out.0));
twin!(average_gate_fidelity, average_gate_fidelity_f32, ["d", "j", "j_len", "out"],
    (d: S, j: IC) [], real, twirl::average_gate_fidelity(d, &j));
twin!(pauli_transfer_matrix, pauli_transfer_matrix_f32, ["n", "j", "j_len", "out", "out_len"],
    (n: S, j: IC) [out: OR], outs, twirl::pauli_transfer_matrix(n, &j, &mut out.0));
twin!(process_fidelity, process_fidelity_f32, ["d", "j", "j_len", "out"],
    (d: S, j: IC) [], real, twirl::process_fidelity(d, &j));
twin!(unitarity, unitarity_f32, ["n", "j", "j_len", "out"],
    (n: S, j: IC) [], real, twirl::unitarity(n, &j));

/// Adds every public function, in the order of the ctypes prototype table, f64 form first.
pub(crate) fn add_all(m: &Bound<'_, PyModule>) -> PyResult<()> {
    macro_rules! add {
        ($($f:ident),*) => {
            $(m.add_function(wrap_pyfunction!($f, m)?)?;)*
        };
    }
    add!(
        pauli_diagonal_diamond, pauli_diagonal_diamond_f32,
        pauli_channel_diamond, pauli_channel_diamond_f32,
        qubit_ptm_diamond, qubit_ptm_diamond_f32,
        depolarizing_diamond, depolarizing_diamond_f32,
        unitary_diamond_from_phases, unitary_diamond_from_phases_f32,
        unitary_diamond_qubit, unitary_diamond_qubit_f32,
        unitary_discrimination_from_phases, unitary_discrimination_from_phases_f32,
        unitary_discrimination_qubit, unitary_discrimination_qubit_f32,
        hermitian_eigenvalues, hermitian_eigenvalues_f32,
        hermitian_eigen, hermitian_eigen_f32,
        psd_sqrt, psd_sqrt_f32,
        trace_norm, trace_norm_f32,
        operator_norm, operator_norm_f32,
        helstrom_success, helstrom_success_f32,
        choi_from_kraus, choi_from_kraus_f32,
        choi_of_unitary, choi_of_unitary_f32,
        choi_output_trace, choi_output_trace_f32,
        diamond_bounds, diamond_bounds_f32,
        diamond_distance_bounds, diamond_distance_bounds_f32,
        diamond_lower_at, diamond_lower_at_f32,
        diamond_lower_product, diamond_lower_product_f32,
        pauli_twirl, pauli_twirl_f32,
        average_gate_fidelity, average_gate_fidelity_f32,
        schatten_norm, schatten_norm_f32,
        state_fidelity, state_fidelity_f32,
        weyl_channel_diamond, weyl_channel_diamond_f32,
        dephasing_diamond, dephasing_diamond_f32,
        weyl_channel_choi, weyl_channel_choi_f32,
        pauli_transfer_matrix, pauli_transfer_matrix_f32,
        process_fidelity, process_fidelity_f32,
        unitarity, unitarity_f32,
        unitary_diamond_copies_from_phases, unitary_diamond_copies_from_phases_f32,
        unitary_discrimination_copies_from_phases, unitary_discrimination_copies_from_phases_f32,
        copies_for_perfect_discrimination, copies_for_perfect_discrimination_f32,
        pauli_channel_discrimination, pauli_channel_discrimination_f32,
        depolarizing_discrimination, depolarizing_discrimination_f32,
        qubit_ptm_discrimination, qubit_ptm_discrimination_f32
    );
    Ok(())
}

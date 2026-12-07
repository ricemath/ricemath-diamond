//! The pyo3 module `pyrmdiamond._native_pyo3` over the crate `ricemath-diamond`.
//!
//! Part (a): the error classes. The module runs the source of `python/pyrmdiamond/_errors.py`,
//! so its classes have the same names, bases, fields and status numbers as the ctypes layer, and
//! a core [`Error`] raises the class that the ctypes layer raises for the same C status.

use pyo3::exceptions::{PyRuntimeError, PyValueError};
use pyo3::prelude::*;
use pyo3::sync::PyOnceLock;
use pyo3::types::PyDict;
use ricemath_diamond::Error;

/// The source of the error classes of the ctypes layer.
const ERRORS_PY: &str = include_str!("../../pyrmdiamond/_errors.py");
/// The first status that holds a parameter position (`_FIRST_POSITION` of the ctypes layer).
const FIRST_POSITION: i64 = 256;
/// The status kind of [`Error::InvalidInput`].
const INVALID_INPUT: i64 = 1;
/// The status kind of [`Error::NoValue`].
const NO_VALUE: i64 = 2;
/// The status kind of an unknown error.
const UNKNOWN_ERROR: i64 = 5;

/// The function `check` of the module, set once by the module init.
static CHECK: PyOnceLock<Py<PyAny>> = PyOnceLock::new();

/// The C status of a core error, as `error_code` of the C library encodes it: the kind in the
/// low byte and, when the input is named, its 1-based position above it.
fn status_of(e: &Error, inputs: &[&str]) -> i64 {
    match e {
        Error::InvalidInput { name, .. } => inputs
            .iter()
            .position(|s| s == name)
            .and_then(|i| i64::try_from(i + 1).ok())
            .map_or(INVALID_INPUT, |i| INVALID_INPUT + FIRST_POSITION * i),
        Error::NoValue { .. } => NO_VALUE,
        _ => UNKNOWN_ERROR,
    }
}

/// Builds the exception that the ctypes layer raises for a status and a field and reason.
fn error_of_status(py: Python<'_>, status: i64, field: &str, reason: &str) -> PyErr {
    let raise = || -> PyResult<PyErr> {
        let values = PyDict::new(py);
        values.set_item("field", field.as_bytes())?;
        values.set_item("reason", reason.as_bytes())?;
        values.set_item("set", 0_u32)?;
        let detail = py
            .import("types")?
            .getattr("SimpleNamespace")?
            .call((), Some(&values))?;
        let check = CHECK
            .get(py)
            .ok_or_else(|| PyRuntimeError::new_err("the module is not initialized"))?;
        Ok(check
            .bind(py)
            .call1((status, detail))
            .err()
            .unwrap_or_else(|| PyRuntimeError::new_err("status 0 is no error")))
    };
    raise().unwrap_or_else(|err| err)
}

/// Builds the exception of a core error; `inputs` names the arguments in C order.
pub(crate) fn error_of(py: Python<'_>, e: &Error, inputs: &[&str]) -> PyErr {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } => ("", *reason),
        _ => ("", ""),
    };
    error_of_status(py, status_of(e, inputs), field, reason)
}

/// Test hook: raises the error of one core error kind (1 or 2) through [`error_of`].
#[pyfunction]
#[pyo3(name = "_raise_core_error")]
fn raise_core_error(py: Python<'_>, kind: i64) -> PyResult<()> {
    let e = match kind {
        INVALID_INPUT => Error::InvalidInput {
            name: "d",
            reason: "must be in 1 ..= MAX_DIM",
        },
        NO_VALUE => Error::NoValue {
            reason: "the Jacobi iteration did not converge",
        },
        _ => return Err(PyValueError::new_err("kind must be 1 or 2")),
    };
    Err(error_of(py, &e, &["rho", "d"]))
}

/// Test hook: raises the class of a C status with a field and a reason.
#[pyfunction]
#[pyo3(name = "_raise_status")]
fn raise_status(py: Python<'_>, status: i64, field: &str, reason: &str) -> PyResult<()> {
    Err(error_of_status(py, status, field, reason))
}

/// The module `pyrmdiamond._native_pyo3`.
#[pymodule(name = "_native_pyo3")]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let builtins = m.py().import("builtins")?;
    let code = builtins
        .getattr("compile")?
        .call1((ERRORS_PY, "pyrmdiamond/_errors.py", "exec"))?;
    builtins.getattr("exec")?.call1((code, m.dict()))?;
    // A second init (a subinterpreter or a reload) keeps the first function.
    let _ = CHECK.set(m.py(), m.getattr("check")?.unbind());
    m.add_function(wrap_pyfunction!(raise_core_error, m)?)?;
    m.add_function(wrap_pyfunction!(raise_status, m)?)?;
    Ok(())
}

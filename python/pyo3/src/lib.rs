//! The pyo3 module `pyrmathdiamond._native_pyo3` over the crate `ricemath-diamond`.
//!
//! Part (a): the error classes. The module runs the source of `python/pyrmathdiamond/_errors.py`,
//! so its classes have the same names, bases, fields and status numbers as the ctypes layer, and
//! a core [`Error`] raises the class that the ctypes layer raises for the same C status.
//! Part (b): the public functions, in the module `functions`.

mod functions;
mod keep;

use pyo3::exceptions::PyRuntimeError;
use pyo3::prelude::*;
use pyo3::sync::PyOnceLock;
use pyo3::types::PyDict;
use ricemath_diamond::Error;

/// The source of the error classes of the ctypes layer.
const ERRORS_PY: &str = include_str!(concat!(env!("OUT_DIR"), "/_errors.py"));
/// The source of the class `DiamondBounds` of the ctypes layer.
const BOUNDS_PY: &str = include_str!(concat!(env!("OUT_DIR"), "/_bounds.py"));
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

/// Builds the exception that the ctypes layer raises for a status and a field and reason.
fn error_of_status(py: Python<'_>, status: i64, field: &str, reason: &str) -> PyResult<PyErr> {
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
}

/// Builds the exception of a core error; `inputs` names the arguments in C order. The C status
/// is the one `error_code` of the C library makes: the kind in the low byte and, when the input
/// is named, its 1-based position above it.
pub(crate) fn error_of(py: Python<'_>, e: &Error, inputs: &[&str]) -> PyErr {
    let (status, field, reason) = match e {
        Error::InvalidInput { name, reason } => {
            let position = inputs.iter().position(|s| s == name);
            let status = position
                .and_then(|i| i64::try_from(i + 1).ok())
                .map_or(INVALID_INPUT, |i| INVALID_INPUT + FIRST_POSITION * i);
            (status, *name, *reason)
        }
        Error::NoValue { reason } => (NO_VALUE, "", *reason),
        _ => (UNKNOWN_ERROR, "", ""),
    };
    error_of_status(py, status, field, reason).unwrap_or_else(|err| err)
}

/// Test hook: a negative `code` raises the core error of kind `-code` (1 or 2) through
/// [`error_of`]; any other `code` raises the class of that C status with `field` and `reason`.
#[pyfunction]
#[pyo3(name = "_raise")]
fn raise(py: Python<'_>, code: i64, field: &str, reason: &str) -> PyResult<()> {
    let e = match -code {
        INVALID_INPUT => Error::InvalidInput {
            name: "d",
            reason: "must be in 1 ..= MAX_DIM",
        },
        NO_VALUE => Error::NoValue {
            reason: "the Jacobi iteration did not converge",
        },
        _ => return Err(error_of_status(py, code, field, reason)?),
    };
    Err(error_of(py, &e, &["rho", "d"]))
}

/// The module `pyrmathdiamond._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(feature = "free-threaded", pymodule(name = "_native_pyo3", gil_used = false))]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let builtins = m.py().import("builtins")?;
    let code = builtins
        .getattr("compile")?
        .call1((ERRORS_PY, "pyrmathdiamond/_errors.py", "exec"))?;
    builtins.getattr("exec")?.call1((code, m.dict()))?;
    let code = builtins
        .getattr("compile")?
        .call1((BOUNDS_PY, "pyrmathdiamond/_bounds.py", "exec"))?;
    builtins.getattr("exec")?.call1((code, m.dict()))?;
    let _ = functions::BOUNDS.set(m.py(), m.getattr("DiamondBounds")?.unbind());
    m.add("__version__", ricemath_diamond::VERSION)?;
    functions::add_all(m)?;
    // A second init (a subinterpreter or a reload) keeps the first function.
    let _ = CHECK.set(m.py(), m.getattr("check")?.unbind());
    m.add_function(wrap_pyfunction!(raise, m)?)?;
    Ok(())
}

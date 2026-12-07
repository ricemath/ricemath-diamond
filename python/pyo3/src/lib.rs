//! The pyo3 module `pyrmdiamond._native_pyo3` over the crate `ricemath-diamond`.
//!
//! Part (a): the error classes. They have the names, bases, fields and status numbers of
//! `python/pyrmdiamond/_errors.py`, and a core [`Error`] raises the class that the ctypes layer
//! raises for the same C status, with the same message.

use pyo3::exceptions::PyRuntimeError;
use pyo3::prelude::*;
use pyo3::sync::PyOnceLock;
use pyo3::types::{PyDict, PyTuple, PyType};
use ricemath_diamond::Error;

/// The full name of the module.
const MODULE: &str = "pyrmdiamond._native_pyo3";
/// The first status that holds a parameter position (`_FIRST_POSITION` of the ctypes layer).
const FIRST_POSITION: i64 = 256;
/// The status bit of a detail field and the name of the field.
const FLAGS: [(u32, &str); 5] = [
    (1, "expected"),
    (2, "found"),
    (4, "index"),
    (8, "expected_value"),
    (16, "found_value"),
];
/// The error kinds: name and status number (`RM_DIAMOND_*` of the C library).
const KINDS: [(&str, i64); 5] = [
    ("INVALID_INPUT", 1),
    ("NO_VALUE", 2),
    ("NULL_POINTER", 3),
    ("PANIC", 4),
    ("UNKNOWN_ERROR", 5),
];
/// The status kind of [`Error::InvalidInput`].
const INVALID_INPUT: i64 = 1;
/// The status kind of [`Error::NoValue`].
const NO_VALUE: i64 = 2;
/// The status kind of an unknown error.
const UNKNOWN_ERROR: i64 = 5;
/// The subclasses of `DiamondError`: name, extra builtin base, doc, and status number (0: none).
const CLASSES: [(&str, &str, &str, i64); 5] = [
    ("InvalidInputError", "ValueError", "An input is invalid.", 1),
    (
        "NoValueError",
        "ArithmeticError",
        "The numeric method gives no value.",
        2,
    ),
    ("NullPointerError", "", "A pointer argument is null.", 3),
    ("PanicError", "", "The library had an internal error.", 4),
    ("UnknownError", "", "A code of an unknown kind.", 0),
];

/// Decodes a bytes value as UTF-8 with replacement, as the ctypes layer does.
fn decode<'py>(value: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
    value.call_method1("decode", ("utf-8", "replace"))
}

/// `DiamondError.__init__`: copies the status and the marked fields of one detail object.
#[pyfunction]
fn diamond_error_init(
    slf: &Bound<'_, PyAny>,
    status: i64,
    detail: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let py = slf.py();
    let kind = status & 255;
    let kind_name = KINDS
        .iter()
        .find(|(_, number)| *number == kind)
        .map_or_else(|| "unknown".to_owned(), |(name, _)| name.to_lowercase());
    let name = decode(&detail.getattr("field")?)?;
    let reason = decode(&detail.getattr("reason")?)?;
    slf.setattr("status", status)?;
    slf.setattr("kind", kind)?;
    slf.setattr("kind_name", kind_name.as_str())?;
    slf.setattr("name", &name)?;
    slf.setattr("reason", &reason)?;
    if status >= FIRST_POSITION {
        slf.setattr("position", (status >> 8) - 1)?;
    } else {
        slf.setattr("position", py.None())?;
    }
    let set: u32 = detail.getattr("set")?.extract()?;
    for (flag, field) in FLAGS {
        if set & flag == 0 {
            slf.setattr(field, py.None())?;
        } else {
            slf.setattr(field, detail.getattr(field)?)?;
        }
    }
    let message = format!("{kind_name}: {name}: {reason}");
    py.get_type::<pyo3::exceptions::PyException>()
        .getattr("__init__")?
        .call1((slf, message))?;
    Ok(())
}

/// Makes one class with `type(name, bases, namespace)`.
fn make_class<'py>(
    py: Python<'py>,
    name: &str,
    bases: &Bound<'py, PyTuple>,
    doc: &str,
    init: Option<&Bound<'py, PyAny>>,
) -> PyResult<Bound<'py, PyAny>> {
    let namespace = PyDict::new(py);
    namespace.set_item("__module__", MODULE)?;
    namespace.set_item("__doc__", doc)?;
    namespace.set_item("__qualname__", name)?;
    if let Some(init) = init {
        namespace.set_item("__init__", init)?;
    }
    py.get_type::<PyType>().call1((name, bases, namespace))
}

/// A detail object with the attributes of the ctypes struct `Detail` and no number set.
fn detail<'py>(py: Python<'py>, field: &str, reason: &str) -> PyResult<Bound<'py, PyAny>> {
    let values = PyDict::new(py);
    values.set_item("field", field.as_bytes())?;
    values.set_item("reason", reason.as_bytes())?;
    values.set_item("set", 0_u32)?;
    for (_, name) in FLAGS {
        values.set_item(name, 0_u32)?;
    }
    py.import("types")?
        .getattr("SimpleNamespace")?
        .call((), Some(&values))
}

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

/// The classes of the module: `_CLASSES` (kind to class) and `UnknownError`, set once by the
/// module init, so raising never imports the package by name.
static TABLE: PyOnceLock<(Py<PyDict>, Py<PyAny>)> = PyOnceLock::new();

/// The error class of a status: the class of its kind, else `UnknownError`.
fn class_of(py: Python<'_>, status: i64) -> PyResult<Bound<'_, PyAny>> {
    let (classes, unknown) = TABLE
        .get(py)
        .ok_or_else(|| PyRuntimeError::new_err("the module is not initialized"))?;
    Ok(classes
        .bind(py)
        .get_item(status & 255)?
        .unwrap_or_else(|| unknown.bind(py).clone()))
}

/// Builds the exception that the ctypes layer raises for a status and a field and reason.
fn error_of_status(py: Python<'_>, status: i64, field: &str, reason: &str) -> PyResult<PyErr> {
    let value = class_of(py, status)?.call1((status, detail(py, field, reason)?))?;
    Ok(PyErr::from_value(value))
}

/// Builds the exception of a core error; `inputs` names the arguments in C order.
pub(crate) fn error_of(py: Python<'_>, e: &Error, inputs: &[&str]) -> PyErr {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } => ("", *reason),
        _ => ("", ""),
    };
    error_of_status(py, status_of(e, inputs), field, reason).unwrap_or_else(|err| err)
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
        _ => {
            return Err(pyo3::exceptions::PyValueError::new_err(
                "kind must be 1 or 2",
            ));
        }
    };
    Err(error_of(py, &e, &["rho", "d"]))
}

/// Test hook: raises the class of a C status with a field and a reason.
#[pyfunction]
#[pyo3(name = "_raise_status")]
fn raise_status(py: Python<'_>, status: i64, field: &str, reason: &str) -> PyResult<()> {
    Err(error_of_status(py, status, field, reason)?)
}

/// `check(code, detail)`: raises the error class of a non-zero code, as the ctypes layer does.
#[pyfunction]
fn check(py: Python<'_>, code: i64, detail: &Bound<'_, PyAny>) -> PyResult<()> {
    if code == 0 {
        return Ok(());
    }
    Err(PyErr::from_value(
        class_of(py, code)?.call1((code, detail))?,
    ))
}

/// The module `pyrmdiamond._native_pyo3`.
#[pymodule(name = "_native_pyo3")]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let builtins = py.import("builtins")?;
    let kinds: Vec<(&str, i64)> = KINDS.to_vec();
    let enum_kwargs = PyDict::new(py);
    enum_kwargs.set_item("module", MODULE)?;
    let error_kind = py
        .import("enum")?
        .getattr("IntEnum")?
        .call(("ErrorKind", kinds), Some(&enum_kwargs))?;
    error_kind.setattr(
        "__doc__",
        "Kind of an error code, the low byte of the status.",
    )?;
    m.add("ErrorKind", error_kind)?;
    let init = py
        .import("functools")?
        .getattr("partialmethod")?
        .call1((wrap_pyfunction!(diamond_error_init, m)?,))?;
    let base = make_class(
        py,
        "DiamondError",
        &PyTuple::new(py, [builtins.getattr("Exception")?])?,
        "Base class of every error of the C library.",
        Some(&init),
    )?;
    m.add("DiamondError", &base)?;
    let classes = PyDict::new(py);
    let mut unknown = py.None();
    for (name, extra, doc, number) in CLASSES {
        let bases = if extra.is_empty() {
            PyTuple::new(py, [base.clone()])?
        } else {
            PyTuple::new(py, [base.clone(), builtins.getattr(extra)?])?
        };
        let class = make_class(py, name, &bases, doc, None)?;
        if number == 0 {
            unknown = class.clone().unbind();
        } else {
            classes.set_item(number, &class)?;
        }
        m.add(name, class)?;
    }
    m.add("_CLASSES", &classes)?;
    // A second init (a subinterpreter or a reload) keeps the first table.
    let _ = TABLE.set(py, (classes.unbind(), unknown));
    m.add_function(wrap_pyfunction!(check, m)?)?;
    m.add_function(wrap_pyfunction!(raise_core_error, m)?)?;
    m.add_function(wrap_pyfunction!(raise_status, m)?)?;
    Ok(())
}

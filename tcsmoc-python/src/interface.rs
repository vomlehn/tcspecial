//! `tcsprotocol._rust.interface`: the interface, the XTCE documents every
//! packet on the link is stated in, as `tcsprotocol::interface` says it.
//!
//! A digest crosses as sixteen bytes.

use std::path::PathBuf;

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyBytes;

use tcsprotocol::graph::parameters;
use tcsprotocol::interface::InterfaceDigest;

/// Takes an interface digest from Python.
///
/// # Arguments
///
/// * `what`  - Whose digest it is, for the message if it is not one.
/// * `bytes` - The bytes Python gave.
///
/// # Returns
///
/// The digest.
///
/// # Errors
///
/// `ValueError` if `bytes` is not sixteen bytes long.
fn digest(what: &str, bytes: &[u8]) -> PyResult<InterfaceDigest> {
    bytes.try_into().map(InterfaceDigest).map_err(|_| {
        PyValueError::new_err(format!(
            "{what} interface is {} bytes, and a digest is sixteen",
            bytes.len()
        ))
    })
}

/// The interface this build speaks: `InterfaceDigest::of_this_build`.
///
/// # Arguments
///
/// * `py` - The interpreter.
///
/// # Returns
///
/// Its digest, sixteen bytes.
#[pyfunction]
fn of_this_build(py: Python<'_>) -> Bound<'_, PyBytes> {
    PyBytes::new(py, &InterfaceDigest::of_this_build().0)
}

/// The interface a set of XTCE documents state: `InterfaceDigest::of_files`.
///
/// # Arguments
///
/// * `py`    - The interpreter.
/// * `paths` - The documents, taken as one set, in any order.
///
/// # Returns
///
/// Their digest, sixteen bytes.
///
/// # Errors
///
/// `ValueError`, naming the documents, if they cannot be read or digested.
#[pyfunction]
fn of_files(
    py: Python<'_>,
    paths: Vec<PathBuf>,
) -> PyResult<Bound<'_, PyBytes>> {
    InterfaceDigest::of_files(&paths)
        .map(|digest| PyBytes::new(py, &digest.0))
        .map_err(|why| PyValueError::new_err(why.to_string()))
}

/// An interface digest as a configuration writes it:
/// `InterfaceDigest::of_hex`.
///
/// # Arguments
///
/// * `py`   - The interpreter.
/// * `said` - The digits.
///
/// # Returns
///
/// The digest, sixteen bytes, or `None` for anything that is not 32
/// lower-case hex digits.
#[pyfunction]
fn of_hex<'py>(py: Python<'py>, said: &str) -> Option<Bound<'py, PyBytes>> {
    InterfaceDigest::of_hex(said).map(|digest| PyBytes::new(py, &digest.0))
}

/// The interface a configuration's `tcspecial` section states, which must
/// be this build's: `tcsprotocol::graph::parameters::interface_of`.
///
/// # Arguments
///
/// * `py`   - The interpreter.
/// * `said` - The section's `interface`, as the file wrote it.
///
/// # Returns
///
/// The digest, sixteen bytes, which is this build's.
///
/// # Errors
///
/// `ValueError`, saying what to write, if it is not an interface digest or
/// is another interface's.
#[pyfunction]
fn of_configuration<'py>(
    py: Python<'py>,
    said: &str,
) -> PyResult<Bound<'py, PyBytes>> {
    parameters::interface_of(said)
        .map(|digest| PyBytes::new(py, &digest.0))
        .map_err(PyValueError::new_err)
}

/// Why the interface the vehicle speaks is not this station's:
/// `InterfaceDigest::differs`.
///
/// # Arguments
///
/// * `theirs` - The vehicle's interface, sixteen bytes.
/// * `ours`   - This station's, sixteen bytes.
///
/// # Returns
///
/// `None` where they are the same, and otherwise what to do.
///
/// # Errors
///
/// `ValueError` if either is not sixteen bytes.
#[pyfunction]
fn differs(theirs: &[u8], ours: &[u8]) -> PyResult<Option<String>> {
    Ok(InterfaceDigest::differs(
        digest("the vehicle's", theirs)?,
        digest("this station's", ours)?,
    ))
}

/// Makes `tcsprotocol._rust.interface`.
///
/// # Arguments
///
/// * `py` - The interpreter.
///
/// # Returns
///
/// The submodule.
///
/// # Errors
///
/// A Python error if anything cannot be added to it.
pub fn module(py: Python<'_>) -> PyResult<Bound<'_, PyModule>> {
    let module = PyModule::new(py, "interface")?;
    module.add_function(wrap_pyfunction!(of_this_build, &module)?)?;
    module.add_function(wrap_pyfunction!(of_files, &module)?)?;
    module.add_function(wrap_pyfunction!(of_hex, &module)?)?;
    module.add_function(wrap_pyfunction!(of_configuration, &module)?)?;
    module.add_function(wrap_pyfunction!(differs, &module)?)?;
    Ok(module)
}

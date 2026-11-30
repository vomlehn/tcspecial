//! `tcsprotocol._rust.count`: the count a string or bytes is sent the
//! ground after, by `tcsprotocol::link_type::counted` and `uncounted`.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyBytes;

use tcsprotocol::link_type::{self, Count, COUNT_BYTES, MOST_GROUP_BYTES};

/// The count Python asked for.
///
/// # Arguments
///
/// * `xtce` - Whether it is as XTCE encodes it, rather than in groups of
///            seven bits.
///
/// # Returns
///
/// The count.
fn count_of(xtce: bool) -> Count {
    if xtce {
        Count::Xtce
    } else {
        Count::Groups
    }
}

/// A string or bytes as it is sent the ground: the count of its bytes, and
/// them. For what stands in for the vehicle in a test.
///
/// # Arguments
///
/// * `py`   - The interpreter.
/// * `data` - The datum.
/// * `xtce` - Whether the count is as XTCE encodes it.
///
/// # Returns
///
/// The count and the datum.
///
/// # Errors
///
/// `ValueError` for a datum too long to count.
#[pyfunction]
#[pyo3(signature = (data, xtce = false))]
fn counted<'py>(
    py: Python<'py>,
    data: &[u8],
    xtce: bool,
) -> PyResult<Bound<'py, PyBytes>> {
    let mut out = Vec::new();
    link_type::counted(data, count_of(xtce), &mut out)
        .map_err(PyValueError::new_err)?;
    Ok(PyBytes::new(py, &out))
}

/// A string or bytes as the ground is sent it, without its count.
///
/// # Arguments
///
/// * `py`     - The interpreter.
/// * `packet` - What arrived.
/// * `xtce`   - Whether its count is as XTCE encodes it.
///
/// # Returns
///
/// The datum.
///
/// # Errors
///
/// `ValueError`, saying why, where there is no count, it is longer than it
/// needs, or it does not say how many bytes follow it.
#[pyfunction]
#[pyo3(signature = (packet, xtce = false))]
fn uncounted<'py>(
    py: Python<'py>,
    packet: &[u8],
    xtce: bool,
) -> PyResult<Bound<'py, PyBytes>> {
    let start = link_type::uncounted(packet, count_of(xtce))
        .map_err(PyValueError::new_err)?;
    Ok(PyBytes::new(py, &packet[start..]))
}

/// Makes `tcsprotocol._rust.count`.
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
    let module = PyModule::new(py, "count")?;
    module.add_function(wrap_pyfunction!(counted, &module)?)?;
    module.add_function(wrap_pyfunction!(uncounted, &module)?)?;
    module.add("XTCE_BYTES", COUNT_BYTES)?;
    module.add("MOST_GROUP_BYTES", MOST_GROUP_BYTES)?;
    Ok(module)
}

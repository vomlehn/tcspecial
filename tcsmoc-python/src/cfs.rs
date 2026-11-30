//! `tcsprotocol._rust.cfs`: the cFS packet around a tcspecial packet on a
//! software bus, by `tcsprotocol::cfs`.
//!
//! A ground station writes commands and reads telemetry; a test that stands
//! in for the bus reads commands and writes telemetry. Both halves are here
//! so that each is the Rust's.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyBytes;

use tcsprotocol::cfs;

/// Whether the version 2 mapping reads a message ID as a command's.
///
/// # Arguments
///
/// * `msgid` - The message ID.
///
/// # Returns
///
/// Whether its command bit is set.
#[pyfunction]
fn is_command(msgid: u16) -> bool {
    cfs::is_command(msgid)
}

/// A command, its checksum made over the rest, as `cfs::write_command`
/// writes it.
///
/// # Arguments
///
/// * `py`            - The interpreter.
/// * `msgid`         - Its message ID.
/// * `sequence`      - Its sequence count, of which 14 bits are carried.
/// * `spacecraft_id` - The spacecraft it is on.
/// * `function_code` - Its function code, below 128.
/// * `data`          - What follows the headers.
///
/// # Returns
///
/// The packet.
///
/// # Errors
///
/// `ValueError` for a command longer than a CCSDS packet.
#[pyfunction]
fn write_command<'py>(
    py: Python<'py>,
    msgid: u16,
    sequence: u16,
    spacecraft_id: u32,
    function_code: u8,
    data: &[u8],
) -> PyResult<Bound<'py, PyBytes>> {
    // Exactly the packet's room, which the Rust refuses to fill past what
    // CCSDS's length counts.
    let mut into = vec![0u8; cfs::COMMAND_HEADER_BYTES + data.len()];
    let total = cfs::write_command(
        &mut into,
        msgid,
        sequence,
        spacecraft_id,
        function_code,
        data,
    )
    .ok_or_else(|| {
        PyValueError::new_err("a command longer than a CCSDS packet")
    })?;
    Ok(PyBytes::new(py, &into[..total]))
}

/// Reads a command, as `cfs::read_command` reads it.
///
/// # Arguments
///
/// * `py`     - The interpreter.
/// * `packet` - The whole packet.
///
/// # Returns
///
/// Its message ID, its function code and what follows the headers.
///
/// # Errors
///
/// `ValueError`, in the Rust's words, for what is not one whole command.
#[pyfunction]
fn read_command<'py>(
    py: Python<'py>,
    packet: &[u8],
) -> PyResult<(u16, u8, Bound<'py, PyBytes>)> {
    let frame = cfs::read_command(packet).map_err(PyValueError::new_err)?;
    Ok((
        frame.msgid,
        frame.function_code,
        PyBytes::new(py, frame.data),
    ))
}

/// A telemetry packet, as `cfs::write_telemetry` writes it.
///
/// # Arguments
///
/// * `py`            - The interpreter.
/// * `msgid`         - Its message ID.
/// * `sequence`      - Its sequence count, of which 14 bits are carried.
/// * `spacecraft_id` - The spacecraft it is from.
/// * `time`          - Its time, cFE's six bytes.
/// * `data`          - What follows the headers.
///
/// # Returns
///
/// The packet.
///
/// # Errors
///
/// `ValueError` for a time that is not six bytes, or a packet longer than a
/// CCSDS packet.
#[pyfunction]
fn write_telemetry<'py>(
    py: Python<'py>,
    msgid: u16,
    sequence: u16,
    spacecraft_id: u32,
    time: &[u8],
    data: &[u8],
) -> PyResult<Bound<'py, PyBytes>> {
    let time: [u8; 6] = time.try_into().map_err(|_| {
        PyValueError::new_err("a cFS packet's time is six bytes")
    })?;
    let mut into = vec![0u8; cfs::TELEMETRY_HEADER_BYTES + data.len()];
    let total = cfs::write_telemetry(
        &mut into,
        msgid,
        sequence,
        spacecraft_id,
        time,
        data,
    )
    .ok_or_else(|| {
        PyValueError::new_err("a telemetry packet longer than a CCSDS packet")
    })?;
    Ok(PyBytes::new(py, &into[..total]))
}

/// Reads a telemetry packet, as `cfs::read_telemetry` reads it.
///
/// # Arguments
///
/// * `py`     - The interpreter.
/// * `packet` - The whole packet, as SBN carried it.
///
/// # Returns
///
/// Its message ID, its time as cFE's six bytes, and what follows the
/// headers.
///
/// # Errors
///
/// `ValueError`, in the Rust's words, for what is not one whole cFS
/// telemetry packet.
#[pyfunction]
fn read_telemetry<'py>(
    py: Python<'py>,
    packet: &[u8],
) -> PyResult<(u16, Bound<'py, PyBytes>, Bound<'py, PyBytes>)> {
    let frame = cfs::read_telemetry(packet).map_err(PyValueError::new_err)?;
    Ok((
        frame.msgid,
        PyBytes::new(py, &frame.time),
        PyBytes::new(py, frame.data),
    ))
}

/// Makes `tcsprotocol._rust.cfs`.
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
    let module = PyModule::new(py, "cfs")?;
    module.add_function(wrap_pyfunction!(is_command, &module)?)?;
    module.add_function(wrap_pyfunction!(write_command, &module)?)?;
    module.add_function(wrap_pyfunction!(read_command, &module)?)?;
    module.add_function(wrap_pyfunction!(write_telemetry, &module)?)?;
    module.add_function(wrap_pyfunction!(read_telemetry, &module)?)?;
    module.add("COMMAND_HEADER_BYTES", cfs::COMMAND_HEADER_BYTES)?;
    module.add("TELEMETRY_HEADER_BYTES", cfs::TELEMETRY_HEADER_BYTES)?;
    module.add("COMMAND_BIT", cfs::COMMAND_BIT)?;
    Ok(module)
}

//! `tcsprotocol._rust.ping`: what a ping and its answer say, as
//! `tcsprotocol::node::vehicle::ping` says it.
//!
//! A time crosses as whole nanoseconds since the UNIX epoch; a ping as its
//! count and when it was sent; an answer as its ping and when the vehicle
//! had it. `python/tcsprotocol/ping.py` holds the two as dataclasses.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyBytes;

use tcsprotocol::node::vehicle::ping;

use crate::time::{duration, nanoseconds};

/// A ping as Python is handed it: its count, and when the ground sent it.
type Ping = (u64, u128);

/// The time now, by `ping::now`.
///
/// # Returns
///
/// Nanoseconds since the UNIX epoch.
///
/// # Errors
///
/// `ValueError` for a clock set before 1970.
#[pyfunction]
fn now() -> PyResult<u128> {
    ping::now().map(nanoseconds).map_err(PyValueError::new_err)
}

/// A time as a ping writes it, by `ping::time`.
///
/// # Arguments
///
/// * `since_epoch` - Nanoseconds since the UNIX epoch.
///
/// # Returns
///
/// Whole seconds, a point and nine digits.
///
/// # Errors
///
/// `ValueError` if the time has more seconds than 64 bits hold.
#[pyfunction]
fn time_text(since_epoch: u128) -> PyResult<String> {
    Ok(ping::time(duration(since_epoch)?))
}

/// The ping numbered `count`, sent at `sent`, by `ping::message`.
///
/// # Arguments
///
/// * `count` - Which ping this is, from one.
/// * `sent`  - When it is sent, in nanoseconds since the UNIX epoch.
///
/// # Returns
///
/// The ping, as text.
///
/// # Errors
///
/// `ValueError` for a count of nought or a time too late to write.
#[pyfunction]
fn message(count: u64, sent: u128) -> PyResult<String> {
    ping::message(count, duration(sent)?).map_err(PyValueError::new_err)
}

/// What a ping says, by `ping::read_message`.
///
/// # Arguments
///
/// * `data` - The datagram.
///
/// # Returns
///
/// Its count and when it was sent.
///
/// # Errors
///
/// `ValueError`, saying why, if the datagram is not a ping.
#[pyfunction]
fn read_message(data: &[u8]) -> PyResult<Ping> {
    let ping = ping::read_message(data).map_err(PyValueError::new_err)?;
    Ok((ping.count, nanoseconds(ping.sent)))
}

/// The answer to a ping, had at `answered`, by `ping::reply`: the vehicle's
/// half, so that a test can play the vehicle by the vehicle's own rule.
///
/// # Arguments
///
/// * `py`       - The interpreter.
/// * `data`     - The ping.
/// * `answered` - When the vehicle had it, in nanoseconds since the UNIX
///                epoch.
///
/// # Returns
///
/// The ping, a space and the time.
///
/// # Errors
///
/// `ValueError`, saying why, if `data` is not a ping.
#[pyfunction]
fn reply<'py>(
    py: Python<'py>,
    data: &[u8],
    answered: u128,
) -> PyResult<Bound<'py, PyBytes>> {
    let reply = ping::reply(data, duration(answered)?)
        .map_err(PyValueError::new_err)?;
    Ok(PyBytes::new(py, reply.as_bytes()))
}

/// What an answer to a ping says, by `ping::read_reply`.
///
/// # Arguments
///
/// * `data` - The datagram: the ping, a space and the vehicle's time.
///
/// # Returns
///
/// The ping it answers, and when the vehicle had it.
///
/// # Errors
///
/// `ValueError`, saying why, if the datagram is not an answer to a ping.
#[pyfunction]
fn read_reply(data: &[u8]) -> PyResult<(Ping, u128)> {
    let pong = ping::read_reply(data).map_err(PyValueError::new_err)?;
    Ok((
        (pong.ping.count, nanoseconds(pong.ping.sent)),
        nanoseconds(pong.answered),
    ))
}

/// Makes `tcsprotocol._rust.ping`.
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
    let module = PyModule::new(py, "ping")?;
    module.add_function(wrap_pyfunction!(now, &module)?)?;
    module.add_function(wrap_pyfunction!(time_text, &module)?)?;
    module.add_function(wrap_pyfunction!(message, &module)?)?;
    module.add_function(wrap_pyfunction!(read_message, &module)?)?;
    module.add_function(wrap_pyfunction!(reply, &module)?)?;
    module.add_function(wrap_pyfunction!(read_reply, &module)?)?;
    module.add("PREFIX", ping::PREFIX)?;
    module.add("TIME_BYTES", ping::TIME_BYTES)?;
    module.add("MESSAGE_BYTES", ping::MESSAGE_BYTES)?;
    module.add("REPLY_BYTES", ping::REPLY_BYTES)?;
    Ok(module)
}

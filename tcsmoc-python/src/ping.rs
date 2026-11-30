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

/// The ping's and its answer's fields, as the ping node's interface document,
/// `tcsprotocol/xtce/ping.xtce`, lays them out: the code tcs-xtce generated
/// from it, which tcsprotocol compiles only into its tests, so that nothing
/// that flies carries it. Taken in here for the ground stations that hand a
/// ping to Yamcs field by field, as the document says.
#[path = "../../tcsprotocol/src/ping_packet.rs"]
mod ping_packet;

use ping_packet::{Ping as PingFields, PingReply as ReplyFields};
use tcsxtce::packet::{FixedString, Packet};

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

/// The names of a ping's fields, as `ping.xtce`'s arguments are, in order.
const PING_FIELDS: [&str; 3] = ["count", "sent_seconds", "sent_nanoseconds"];

/// The names of an answer's fields, as `ping.xtce`'s parameters are, in
/// order; its prefix and its space are constants the code writes itself.
const REPLY_FIELDS: [&str; 5] = [
    "reply_count",
    "reply_sent_seconds",
    "reply_sent_nanoseconds",
    "reply_answered_seconds",
    "reply_answered_nanoseconds",
];

/// Makes a field from its text.
///
/// # Arguments
///
/// * `name` - The field's name, for the message.
/// * `text` - Its text.
///
/// # Returns
///
/// The field.
///
/// # Errors
///
/// `ValueError` if the text is longer than the field holds.
fn field<const N: usize>(name: &str, text: &str) -> PyResult<FixedString<N>> {
    let mut field = FixedString::new();
    field.push_str(text).map_err(|_| {
        PyValueError::new_err(format!(
            "{name} is \"{text}\", longer than its {N} characters"
        ))
    })?;
    Ok(field)
}

/// A ping split into its fields, by the code generated from `ping.xtce`.
///
/// # Arguments
///
/// * `data` - The ping.
///
/// # Returns
///
/// Its fields' text, in the order [`PING_FIELDS`] names them.
///
/// # Errors
///
/// `ValueError` if it is not laid out as the document says.
#[pyfunction]
fn fields_of(data: &[u8]) -> PyResult<(String, String, String)> {
    let said = PingFields::decode(data)
        .map_err(|why| PyValueError::new_err(why.to_string()))?;
    Ok((
        said.count.as_str().to_string(),
        said.sent_seconds.as_str().to_string(),
        said.sent_nanoseconds.as_str().to_string(),
    ))
}

/// A ping put back together from its fields.
///
/// # Arguments
///
/// * `py`               - The interpreter.
/// * `count`            - Its count, as text.
/// * `sent_seconds`     - Its whole seconds, as text.
/// * `sent_nanoseconds` - Its nine digits of nanoseconds.
///
/// # Returns
///
/// The ping.
///
/// # Errors
///
/// `ValueError` for fields that do not fit the document.
#[pyfunction]
fn from_fields<'py>(
    py: Python<'py>,
    count: &str,
    sent_seconds: &str,
    sent_nanoseconds: &str,
) -> PyResult<Bound<'py, PyBytes>> {
    let said = PingFields {
        count: field("count", count)?,
        sent_seconds: field("sent_seconds", sent_seconds)?,
        sent_nanoseconds: field("sent_nanoseconds", sent_nanoseconds)?,
    };
    let bytes = said
        .to_bytes()
        .map_err(|why| PyValueError::new_err(why.to_string()))?;
    Ok(PyBytes::new(py, &bytes))
}

/// An answer split into its fields, by the code generated from `ping.xtce`.
///
/// # Arguments
///
/// * `data` - The answer.
///
/// # Returns
///
/// Its fields' text, in the order [`REPLY_FIELDS`] names them.
///
/// # Errors
///
/// `ValueError` if it is not laid out as the document says.
#[pyfunction]
fn reply_fields_of(data: &[u8]) -> PyResult<Vec<String>> {
    let said = ReplyFields::decode(data)
        .map_err(|why| PyValueError::new_err(why.to_string()))?;
    Ok([
        said.reply_count.as_str(),
        said.reply_sent_seconds.as_str(),
        said.reply_sent_nanoseconds.as_str(),
        said.reply_answered_seconds.as_str(),
        said.reply_answered_nanoseconds.as_str(),
    ]
    .map(str::to_string)
    .to_vec())
}

/// An answer put back together from its fields, as Yamcs read them.
///
/// # Arguments
///
/// * `py`     - The interpreter.
/// * `fields` - Each field's text, in the order [`REPLY_FIELDS`] names
///              them.
///
/// # Returns
///
/// The answer.
///
/// # Errors
///
/// `ValueError` for fields that do not fit the document, or the wrong
/// number of them.
#[pyfunction]
fn reply_from_fields<'py>(
    py: Python<'py>,
    fields: Vec<String>,
) -> PyResult<Bound<'py, PyBytes>> {
    let [count, sent_s, sent_ns, answered_s, answered_ns] =
        <[String; 5]>::try_from(fields).map_err(|given| {
            PyValueError::new_err(format!(
                "an answer to a ping has {} fields, and {} were given",
                REPLY_FIELDS.len(),
                given.len()
            ))
        })?;
    let said = ReplyFields {
        reply_count: field(REPLY_FIELDS[0], &count)?,
        reply_sent_seconds: field(REPLY_FIELDS[1], &sent_s)?,
        reply_sent_nanoseconds: field(REPLY_FIELDS[2], &sent_ns)?,
        reply_answered_seconds: field(REPLY_FIELDS[3], &answered_s)?,
        reply_answered_nanoseconds: field(REPLY_FIELDS[4], &answered_ns)?,
    };
    let bytes = said
        .to_bytes()
        .map_err(|why| PyValueError::new_err(why.to_string()))?;
    Ok(PyBytes::new(py, &bytes))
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
    module.add_function(wrap_pyfunction!(fields_of, &module)?)?;
    module.add_function(wrap_pyfunction!(from_fields, &module)?)?;
    module.add_function(wrap_pyfunction!(reply_fields_of, &module)?)?;
    module.add_function(wrap_pyfunction!(reply_from_fields, &module)?)?;
    module.add("PING_FIELDS", PING_FIELDS.to_vec())?;
    module.add("REPLY_FIELDS", REPLY_FIELDS.to_vec())?;
    module.add("PREFIX", ping::PREFIX)?;
    module.add("TIME_BYTES", ping::TIME_BYTES)?;
    module.add("MESSAGE_BYTES", ping::MESSAGE_BYTES)?;
    module.add("REPLY_BYTES", ping::REPLY_BYTES)?;
    Ok(module)
}

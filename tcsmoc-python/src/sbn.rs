//! `tcsprotocol._rust.sbn`: SBN, the Software Bus Network, as a ground
//! station speaks it, by `tcsprotocol::sbn`.
//!
//! A datagram's header, the ident every subscription opens with, the
//! subscriptions themselves, and the processor ID a ground station joins
//! as. Lengths of time cross as seconds, as Python's `time.monotonic`
//! counts them.

use pyo3::create_exception;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyBytes;
use std::time::{Duration, Instant};

use tcsprotocol::sbn::{self, kind, Header, SubscriptionRefusal, IDENT_BYTES};

create_exception!(
    tcsprotocol.sbn,
    IdentRefused,
    PyValueError,
    "A subscription opened with another ident: the far end was built from \
     another SBN. Its second argument is the 48 bytes it carried."
);

/// Takes an ident from Python.
///
/// # Arguments
///
/// * `ident` - The bytes Python gave.
///
/// # Returns
///
/// The ident.
///
/// # Errors
///
/// `ValueError` if it is not `IDENT_BYTES` long.
fn ident(ident: &[u8]) -> PyResult<[u8; IDENT_BYTES]> {
    ident.try_into().map_err(|_| {
        PyValueError::new_err(format!(
            "an SBN ident is {IDENT_BYTES} bytes, and this is {}",
            ident.len()
        ))
    })
}

/// Reads `sbn.release`: `sbn::release_of`.
///
/// # Arguments
///
/// * `said` - The release, as the file wrote it.
///
/// # Returns
///
/// Its name and its `SBN_PROTO_VER`.
///
/// # Errors
///
/// `ValueError`, naming the releases spoken, for one that is not.
#[pyfunction]
fn release_of(said: &str) -> PyResult<(&'static str, u8)> {
    sbn::release_of(said)
        .map(|release| (release.name, release.protocol_version))
        .map_err(PyValueError::new_err)
}

/// A header and then `message`, as one datagram: `Header::write`.
///
/// # Arguments
///
/// * `py`            - The interpreter.
/// * `kind`          - The message type.
/// * `processor_id`  - The sender's processor ID.
/// * `spacecraft_id` - The spacecraft ID.
/// * `message`       - What follows the header.
///
/// # Returns
///
/// The datagram.
///
/// # Errors
///
/// `ValueError` for a message longer than a header's length counts.
#[pyfunction]
fn write<'py>(
    py: Python<'py>,
    kind: u8,
    processor_id: u32,
    spacecraft_id: u32,
    message: &[u8],
) -> PyResult<Bound<'py, PyBytes>> {
    let mut into = vec![0u8; sbn::HEADER_BYTES + message.len()];
    let header = Header {
        kind,
        processor_id,
        spacecraft_id,
    };
    let total = header.write(&mut into, message).ok_or_else(|| {
        PyValueError::new_err("an SBN message too long to send")
    })?;
    Ok(PyBytes::new(py, &into[..total]))
}

/// Reads a datagram's header, refusing one whose length is not what follows
/// it: `Header::read`.
///
/// # Arguments
///
/// * `py`       - The interpreter.
/// * `datagram` - The whole datagram.
///
/// # Returns
///
/// Its message type, processor ID and spacecraft ID, and the message.
///
/// # Errors
///
/// `ValueError`, in the Rust's words, for one that is not a whole datagram.
#[pyfunction]
fn read<'py>(
    py: Python<'py>,
    datagram: &[u8],
) -> PyResult<((u8, u32, u32), Bound<'py, PyBytes>)> {
    let (header, message) =
        Header::read(datagram).map_err(PyValueError::new_err)?;
    Ok((
        (header.kind, header.processor_id, header.spacecraft_id),
        PyBytes::new(py, message),
    ))
}

/// `SBN_IDENT` from the hash `sbn.ident` states: `sbn::ident_of`.
///
/// # Arguments
///
/// * `py`   - The interpreter.
/// * `said` - `sbn.ident`, as the file wrote it.
///
/// # Returns
///
/// The 48 bytes.
///
/// # Errors
///
/// `ValueError` for one that is not 40 hexadecimal digits.
#[pyfunction]
fn ident_of<'py>(py: Python<'py>, said: &str) -> PyResult<Bound<'py, PyBytes>> {
    sbn::ident_of(said)
        .map(|ident| PyBytes::new(py, &ident))
        .map_err(PyValueError::new_err)
}

/// A subscription or unsubscription message: `sbn::write_subscriptions`.
///
/// # Arguments
///
/// * `py`     - The interpreter.
/// * `ident`  - The far end's `SBN_IDENT`.
/// * `msgids` - The message IDs.
///
/// # Returns
///
/// The message.
///
/// # Errors
///
/// `ValueError` for an ident that is not 48 bytes, or more message IDs than
/// one subscription holds.
#[pyfunction]
fn write_subscriptions<'py>(
    py: Python<'py>,
    ident: &[u8],
    msgids: Vec<u16>,
) -> PyResult<Bound<'py, PyBytes>> {
    let ident = self::ident(ident)?;
    let mut into =
        vec![0u8; IDENT_BYTES + 2 + sbn::SUBSCRIPTION_BYTES * msgids.len()];
    let total = sbn::write_subscriptions(&mut into, &ident, msgids.into_iter())
        .ok_or_else(|| {
            PyValueError::new_err(
                "more message IDs than one subscription holds",
            )
        })?;
    Ok(PyBytes::new(py, &into[..total]))
}

/// Reads a subscription or unsubscription message, checking its ident:
/// `sbn::read_subscriptions`.
///
/// # Arguments
///
/// * `py`      - The interpreter.
/// * `message` - The message, after the datagram's header.
/// * `ident`   - The ident it must open with.
///
/// # Returns
///
/// Its message IDs, in its order; one wider than sixteen bits as `None`.
///
/// # Errors
///
/// `IdentRefused`, carrying the ident it opened with, for another ident;
/// `ValueError` for one not laid out as a subscription is.
#[pyfunction]
fn read_subscriptions(
    py: Python<'_>,
    message: &[u8],
    ident: &[u8],
) -> PyResult<Vec<Option<u16>>> {
    let ident = self::ident(ident)?;
    match sbn::read_subscriptions(message, &ident) {
        Ok(msgids) => Ok(msgids.collect()),
        Err(SubscriptionRefusal::Malformed(why)) => {
            Err(PyValueError::new_err(why))
        }
        Err(SubscriptionRefusal::Ident(carried)) => {
            Err(IdentRefused::new_err((
                "a subscription with another ident",
                PyBytes::new(py, carried).unbind(),
            )))
        }
    }
}

/// The processor ID a ground station joins the simulated cFS end as:
/// `sbn::ground_processor_id`.
///
/// # Arguments
///
/// * `processor_id`      - `sbn.processor_id`, the vehicle's.
/// * `peer_processor_id` - `sbn.peer_processor_id`, the far end's.
///
/// # Returns
///
/// The ground station's, which is neither.
#[pyfunction]
fn ground_processor_id(processor_id: u32, peer_processor_id: u32) -> u32 {
    sbn::ground_processor_id(processor_id, peer_processor_id)
}

/// When a peer last sent and last heard, and whether it is connected:
/// `sbn::Liveness`, asked with the time so that it can be tested without
/// waiting. Python's times are seconds by a monotonic clock, which are put
/// on the Rust's `Instant` by where the first one fell: the Rust counts
/// only how far apart times are.
#[pyclass]
struct Liveness {
    /// The Rust's liveness.
    liveness: sbn::Liveness,
    /// The `Instant` the first time given is put at.
    base: Instant,
    /// That time, in Python's seconds.
    base_at: f64,
}

impl Liveness {
    /// A time Python gave, on the Rust's clock.
    ///
    /// # Arguments
    ///
    /// * `now` - The time, in seconds by Python's monotonic clock.
    ///
    /// # Returns
    ///
    /// The `Instant`: as far from the first as Python's time is; a time
    /// before the first is the first.
    fn instant(&self, now: f64) -> Instant {
        let after = Duration::try_from_secs_f64(now - self.base_at)
            .unwrap_or(Duration::ZERO);
        self.base + after
    }
}

#[pymethods]
impl Liveness {
    /// A peer that has heard nothing and is not connected.
    ///
    /// # Arguments
    ///
    /// * `now` - The time, in seconds by a monotonic clock.
    ///
    /// # Returns
    ///
    /// The liveness.
    #[new]
    fn new(now: f64) -> Self {
        let base = Instant::now();
        Liveness {
            liveness: sbn::Liveness::new(base),
            base,
            base_at: now,
        }
    }

    /// Whether the peer is connected.
    #[getter]
    fn connected(&self) -> bool {
        self.liveness.is_connected()
    }

    /// Something arrived from the far end, which connects a peer that was
    /// not.
    ///
    /// # Arguments
    ///
    /// * `now` - When it arrived.
    ///
    /// # Returns
    ///
    /// Whether this is what connected it.
    fn heard(&mut self, now: f64) -> bool {
        let at = self.instant(now);
        self.liveness.heard(at)
    }

    /// Something was sent to the far end.
    ///
    /// # Arguments
    ///
    /// * `now` - When it was sent.
    fn sent(&mut self, now: f64) {
        let at = self.instant(now);
        self.liveness.sent(at);
    }

    /// An announcement was sent.
    ///
    /// # Arguments
    ///
    /// * `now` - When it was sent.
    fn announced(&mut self, now: f64) {
        let at = self.instant(now);
        self.liveness.announced(at);
    }

    /// The peer is disconnected, and is announced to again at once.
    fn disconnect(&mut self) {
        self.liveness.disconnect();
    }

    /// What is due now.
    ///
    /// # Arguments
    ///
    /// * `now` - The time.
    ///
    /// # Returns
    ///
    /// The message type due -- `ANNOUNCE`, `HEARTBEAT` or `DISCONNECT` --
    /// or `None` for nothing.
    fn due(&self, now: f64) -> Option<u8> {
        match self.liveness.due(self.instant(now)) {
            sbn::Due::Nothing => None,
            sbn::Due::Announce => Some(kind::ANNOUNCE),
            sbn::Due::Heartbeat => Some(kind::HEARTBEAT),
            sbn::Due::Disconnect => Some(kind::DISCONNECT),
        }
    }

    /// How long until something is next due, nought where something is due
    /// already.
    ///
    /// # Arguments
    ///
    /// * `now` - The time.
    ///
    /// # Returns
    ///
    /// The length of time, in seconds.
    fn until_due(&self, now: f64) -> f64 {
        self.liveness.until_due(self.instant(now)).as_secs_f64()
    }
}

/// Makes `tcsprotocol._rust.sbn`.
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
    let module = PyModule::new(py, "sbn")?;
    module.add_function(wrap_pyfunction!(release_of, &module)?)?;
    module.add_function(wrap_pyfunction!(write, &module)?)?;
    module.add_function(wrap_pyfunction!(read, &module)?)?;
    module.add_function(wrap_pyfunction!(ident_of, &module)?)?;
    module.add_function(wrap_pyfunction!(write_subscriptions, &module)?)?;
    module.add_function(wrap_pyfunction!(read_subscriptions, &module)?)?;
    module.add_function(wrap_pyfunction!(ground_processor_id, &module)?)?;
    module.add("IdentRefused", py.get_type::<IdentRefused>())?;
    module.add_class::<Liveness>()?;
    let releases: Vec<(&str, u8)> = sbn::RELEASES
        .iter()
        .map(|release| (release.name, release.protocol_version))
        .collect();
    module.add("RELEASES", releases)?;
    module.add("HEADER_BYTES", sbn::HEADER_BYTES)?;
    module.add("IDENT_BYTES", IDENT_BYTES)?;
    module.add("SUBSCRIBE", kind::SUBSCRIBE)?;
    module.add("UNSUBSCRIBE", kind::UNSUBSCRIBE)?;
    module.add("APPLICATION", kind::APPLICATION)?;
    module.add("PROTOCOL", kind::PROTOCOL)?;
    module.add("HEARTBEAT", kind::HEARTBEAT)?;
    module.add("ANNOUNCE", kind::ANNOUNCE)?;
    module.add("DISCONNECT", kind::DISCONNECT)?;
    module.add("HEARTBEAT_AFTER", sbn::HEARTBEAT_AFTER.as_secs_f64())?;
    module.add("SILENCE", sbn::SILENCE.as_secs_f64())?;
    module.add("ANNOUNCE_EVERY", sbn::ANNOUNCE_EVERY.as_secs_f64())?;
    Ok(module)
}

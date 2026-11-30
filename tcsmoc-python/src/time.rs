//! Times as they cross to Python: whole nanoseconds since the UNIX epoch,
//! as `time.time_ns` gives them, which Rust holds as a `Duration`.

use std::time::Duration;

use pyo3::exceptions::PyValueError;
use pyo3::PyResult;

/// Nanoseconds in a second.
const NANOS: u128 = 1_000_000_000;

/// A time from Python, as Rust holds it.
///
/// # Arguments
///
/// * `nanoseconds` - Nanoseconds since the UNIX epoch.
///
/// # Returns
///
/// The time since the epoch.
///
/// # Errors
///
/// `ValueError` if the time has more whole seconds than 64 bits hold.
pub fn duration(nanoseconds: u128) -> PyResult<Duration> {
    let seconds = u64::try_from(nanoseconds / NANOS).map_err(|_| {
        PyValueError::new_err(format!(
            "{nanoseconds} nanoseconds is more seconds than {} since the UNIX \
             epoch, the most a time can say",
            u64::MAX
        ))
    })?;
    // The remainder of a division by a billion is below a billion, which
    // fits 32 bits.
    let nanos = (nanoseconds % NANOS) as u32;
    Ok(Duration::new(seconds, nanos))
}

/// A time from Rust, as Python is handed it.
///
/// # Arguments
///
/// * `since_epoch` - The time since the UNIX epoch.
///
/// # Returns
///
/// Nanoseconds since the UNIX epoch.
pub fn nanoseconds(since_epoch: Duration) -> u128 {
    since_epoch.as_nanos()
}

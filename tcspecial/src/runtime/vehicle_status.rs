//! What the vehicle says of itself beside its nodes: whether its memory is
//! locked, and its status, which QUERY_STATUS answers and a beacon's status
//! flag says is worth asking for.
//!
//! Each is set where it is found -- the lock as the child starts, segsend
//! as it is looked for and each time it is run -- and read by the beacons
//! thread and the commands thread, so each is an atomic, read and written
//! without a lock and without allocating. Nothing here stops the vehicle:
//! a lock that fails, or a segsend that is not there, is said in the log,
//! the startup summary and every beacon, and the vehicle runs on. See
//! `tcsprotocol::status`.

use std::sync::atomic::{AtomicBool, AtomicU16, Ordering};

use tcsprotocol::status::{ErrorNumber, VehicleStatus};

/// Whether the process's memory is locked into RAM.
static LOCKED: tcsos::local::Local<AtomicBool> =
    tcsos::local::Local::new(AtomicBool::new(false), || AtomicBool::new(false));

/// segsend's error number, as [`ErrorNumber::to_u16`] gives it.
static SEGSEND: tcsos::local::Local<AtomicU16> =
    tcsos::local::Local::new(AtomicU16::new(0), || AtomicU16::new(0));

/// Says whether the process's memory is locked into RAM.
///
/// # Arguments
///
/// * `locked` - Whether it is.
pub fn set_memory_locked(locked: bool) {
    LOCKED.store(locked, Ordering::Relaxed);
}

/// Whether the process's memory is locked into RAM: a beacon's memory
/// flag.
///
/// # Returns
///
/// `true` once the lock has succeeded.
pub fn memory_locked() -> bool {
    LOCKED.load(Ordering::Relaxed)
}

/// Says what was found of segsend.
///
/// # Arguments
///
/// * `number` - Its error number: [`ErrorNumber::NoError`] where it is
///              there and ran.
pub fn set_segsend(number: ErrorNumber) {
    SEGSEND.store(number.to_u16(), Ordering::Relaxed);
}

/// The vehicle's status, as it is now: what QUERY_STATUS answers.
///
/// # Returns
///
/// The status.
pub fn now() -> VehicleStatus {
    VehicleStatus {
        // Only this module stores it, and only an error number's own.
        segsend: ErrorNumber::from_u16(SEGSEND.load(Ordering::Relaxed))
            .unwrap_or_default(),
    }
}

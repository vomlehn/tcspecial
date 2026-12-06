//! One module per node type: what the simulator plays, in families.
//!
//! What goes at the far end of a node so that a configuration can be run with
//! no hardware present. The attributes come from `tcsprotocol::node` and
//! the flight side is `tcspecial::node`; the three trees carry the same names,
//! so a type is `node/device/i2c` wherever you are standing.
//!
//! See `tcsprotocol::node` for why there are three trees rather than one,
//! and for what the families are.
//!
//! Mostly `device`, and the reason is what a simulator is for. A simulation of
//! a thing is only needed where the thing is absent, and what is absent on a
//! workstation is the hardware: a computation and a log run on the workstation
//! exactly as they run aboard, and a ground link is a socket that tcs-moc is at
//! the other end of.
//!
//! The exception is `vehicle::thermostat`, which simulates a thermostat
//! node so that a zone's loop -- sensors, a decision, heaters -- can
//! be closed in the simulator alone, with no tcspecial running.
//!
//! Not every device kind has one either. A sensor's buffer is filled by the
//! sensor and an IIO node cannot be triggered, so what takes its place is the
//! kernel's dummy device rather than anything here.

/// The chips a register-mapped device is simulated as, by maker and part:
/// each part's registers and arithmetic, apart from how it is reached.
/// Only the I2C simulation reaches one, and that needs Linux's i2c-stub.
#[cfg(target_os = "linux")]
pub mod chip;
/// What the vehicle carries: simulations of hardware that is not here.
pub mod device;
/// The physical model the simulated devices measure and act on: one module
/// per component type, beside the devices that are joined to them.
pub mod physical;
/// What the vehicle computes, where the simulator simulates it.
pub mod vehicle;

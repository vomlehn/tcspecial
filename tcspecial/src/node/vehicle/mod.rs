//! What the vehicle itself runs.
//!
//! Each of these is a node type like any other: it is named in the
//! configuration, it takes what arrives and it hands something on. What tells
//! them from a device is that there is nothing bolted to the vehicle for
//! them -- they are parts of the telemetry and control system itself, which is
//! why a mission that changes what it carries does not change these.
//!
//! What a file may say about one, and what is wrong with what it says, is
//! `tcsprotocol::node::vehicle`.

// A program of the vehicle's own, taking part in the graph over the file
// interfaces `tcsapp` describes: three node types, which differ in which of
// them the program is run with.
pub mod app_all_veh;
pub mod app_device_veh;
pub mod app_gateway_veh;
pub mod cobs;
// Computation aboard: the arithmetic, the control loops, and the program a
// configuration may run.
pub mod compute;
pub mod framing;
pub mod length_framed;
// Somewhere data stops rather than being passed on.
pub mod log;
// The nodes that take one stream and drop it.
pub mod null_device;
pub mod null_gateway;
// A node that answers each ping from the ground with the vehicle's time.
pub mod ping;
// The nodes that take one stream and send it on both ways.
pub mod tee_device;
pub mod tee_gateway;

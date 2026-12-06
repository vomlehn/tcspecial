//! A simulated device reached over a socket.
//!
//! The three transports a network node may run over, each a module of its
//! own. There is no shared code between them worth factoring: what a
//! datagram socket does and what a stream socket does differ in nearly every
//! line, and the thing they have in common -- the pacing -- is in
//! `crate::device` with every other type's.
//!
//! They nest here rather than sitting beside network in node/, because the
//! configuration already treats them as one type with a protocol attribute: a
//! network node states which transport it runs over, where every other type is
//! addressed by what it is.

// The three transports this type covers. They nest here rather than sitting
// beside network in node/, because the configuration already treats them as
// one type with a protocol attribute -- a network node states which transport
// it runs over, where every other type is addressed by what it is.
pub mod tcp;
pub mod udp;
// Linux alone: a page's sockets are named by address, not by a path.
#[cfg(target_os = "linux")]
pub mod unix;
/// A Unix-domain socket's simulation, which a web page cannot make: see
/// `crate::node::device::absent`.
#[cfg(not(target_os = "linux"))]
pub mod unix {
    pub use crate::node::device::absent::run_node as run_unix_dgram_node;
    pub use crate::node::device::absent::run_node as run_unix_stream_node;
}

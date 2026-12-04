//! The node that unstuffs a device's COBS frames and stuffs what is sent it:
//! a `cobs` node.
//!
//! The arithmetic is tcsprotocol's (`tcsprotocol::node::vehicle::cobs`), so
//! that anything else that speaks to such a device stuffs as the vehicle
//! does; this is what the vehicle's framing node does with it, and
//! `super::framing` is the node, for this kind and `length-framed` alike.

use tcsprotocol::node::vehicle::cobs;

/// Says the most stuffing this much data can come to.
///
/// # Arguments
///
/// * `data` - How many bytes of data.
///
/// # Returns
///
/// The bytes, the zero that ends the frame included.
pub fn framed_most(data: usize) -> usize {
    cobs::encoded_most(data)
}

/// Unstuffs one frame.
///
/// # Arguments
///
/// * `frame` - The frame, as the device's line split it, its ending zero
///             there or not.
/// * `out`   - Where the data is written: as many bytes as the frame are
///             enough.
///
/// # Returns
///
/// How many bytes of `out` were written; nought for a frame of nothing.
///
/// # Errors
///
/// What is wrong with the frame, in its terms.
pub fn unframe(frame: &[u8], out: &mut [u8]) -> Result<usize, String> {
    cobs::decode(frame, out).map_err(|why| why.to_string())
}

/// Stuffs some data, and ends the frame with a zero.
///
/// # Arguments
///
/// * `data` - The data.
/// * `out`  - Where the frame is written: [`framed_most`] bytes are enough.
///
/// # Returns
///
/// How many bytes of `out` the frame filled.
///
/// # Errors
///
/// Why it could not be stuffed.
pub fn frame(data: &[u8], out: &mut [u8]) -> Result<usize, String> {
    cobs::encode(data, out).map_err(|why| why.to_string())
}

//! The node that takes the data out of a device's frames that start with
//! their length, and frames what is sent it: a `length-framed` node.
//!
//! The frames' rules and arithmetic are tcsprotocol's
//! (`tcsprotocol::node::vehicle::length_framed`), so that anything else that
//! speaks to such a device frames as the vehicle does; this is what the
//! vehicle's framing node does with them, and `super::framing` is the node,
//! for this kind and `cobs` alike.

use tcsprotocol::node::vehicle::length_framed::Framing;

/// Says the most a frame of this much data can be.
///
/// # Arguments
///
/// * `framing` - The frames' shape.
/// * `data`    - How many bytes of data.
///
/// # Returns
///
/// The bytes.
pub fn framed_most(framing: &Framing, data: usize) -> usize {
    data + framing.overhead()
}

/// Checks one frame, and copies its data out.
///
/// # Arguments
///
/// * `framing` - The frames' shape.
/// * `frame`   - The frame, as the device's line split it.
/// * `out`     - Where the data is written: as many bytes as the frame are
///               enough.
///
/// # Returns
///
/// How many bytes of `out` were written.
///
/// # Errors
///
/// What is wrong with the frame, in its terms.
pub fn unframe(
    framing: &Framing,
    frame: &[u8],
    out: &mut [u8],
) -> Result<usize, String> {
    let at = framing.decode(frame).map_err(|why| why.to_string())?;
    let len = at.len();
    out.get_mut(..len)
        .ok_or_else(|| "the frame's data has no room".to_string())?
        .copy_from_slice(&frame[at]);
    Ok(len)
}

/// Frames some data.
///
/// # Arguments
///
/// * `framing` - The frames' shape.
/// * `data`    - The data.
/// * `out`     - Where the frame is written: [`framed_most`] bytes are
///               enough.
///
/// # Returns
///
/// How many bytes of `out` the frame filled.
///
/// # Errors
///
/// Why it could not be framed, in the frame's terms.
pub fn frame(
    framing: &Framing,
    data: &[u8],
    out: &mut [u8],
) -> Result<usize, String> {
    framing.encode(data, out).map_err(|why| why.to_string())
}

//! The framing nodes, `cobs` and `length-framed`: what each does to the
//! frames a device sends and to what is sent it.
//!
//! A framing node stands between a device that frames what it sends and
//! everything that reads it. Frames arrive at its `world-in`, and what they
//! framed leaves by its `world-out`; what arrives at its `moc-in` is framed
//! and leaves by its `moc-out`, for the device. The two streams pass through
//! it each its own way, as through an `app_all_veh`.
//!
//! Each kind is a module of its own, `super::cobs` and
//! `super::length_framed`, over tcsprotocol's arithmetic, so that anything
//! else that speaks to such a device frames as the vehicle does; what is
//! here is only which of them a node does. None of it allocates.

use tcsprotocol::node::vehicle::length_framed::Framing;

use super::{cobs, length_framed};

/// Which kind of frame a node handles.
#[derive(Debug, Clone, PartialEq)]
pub enum Codec {
    /// Consistent Overhead Byte Stuffing, each frame ending in a zero: see
    /// [`super::cobs`].
    Cobs,
    /// Frames that start with their length, shaped as the node says: see
    /// [`super::length_framed`]. Boxed, its checksum holding a CRC's table,
    /// 4 KiB: made once, as the node is opened.
    Length(Box<Framing>),
}

impl Codec {
    /// Says the most a frame of this much data can be.
    ///
    /// # Arguments
    ///
    /// * `data` - How many bytes of data.
    ///
    /// # Returns
    ///
    /// The bytes.
    pub fn framed_most(&self, data: usize) -> usize {
        match self {
            Codec::Cobs => cobs::framed_most(data),
            Codec::Length(framing) => length_framed::framed_most(framing, data),
        }
    }

    /// Takes the data out of one frame.
    ///
    /// # Arguments
    ///
    /// * `frame` - The frame, as the device's line split it.
    /// * `out`   - Where the data is written, from the start: as many bytes
    ///             as the frame are enough.
    ///
    /// # Returns
    ///
    /// How many bytes of `out` were written; nought for a frame of nothing.
    ///
    /// # Errors
    ///
    /// What is wrong with the frame, in its terms.
    pub fn unframe(
        &self,
        frame: &[u8],
        out: &mut [u8],
    ) -> Result<usize, String> {
        match self {
            Codec::Cobs => cobs::unframe(frame, out),
            Codec::Length(framing) => {
                length_framed::unframe(framing, frame, out)
            }
        }
    }

    /// Frames some data.
    ///
    /// # Arguments
    ///
    /// * `data` - The data.
    /// * `out`  - Where the frame is written, from the start:
    ///            [`Codec::framed_most`] bytes are enough.
    ///
    /// # Returns
    ///
    /// How many bytes of `out` the frame filled.
    ///
    /// # Errors
    ///
    /// Why it could not be framed, in the frame's terms.
    pub fn frame(&self, data: &[u8], out: &mut [u8]) -> Result<usize, String> {
        match self {
            Codec::Cobs => cobs::frame(data, out),
            Codec::Length(framing) => length_framed::frame(framing, data, out),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use tcsprotocol::Scalar;

    /// What is framed is unframed again, by either kind.
    #[test]
    fn what_is_framed_comes_back() {
        let attributes: BTreeMap<String, Scalar> = [
            ("length_bytes", "2"),
            ("byte_order", "little"),
            ("checksum", "CRC-32C"),
        ]
        .iter()
        .map(|(k, v)| ((*k).to_string(), Scalar::of(*v)))
        .collect();
        let framing = tcsprotocol::node::vehicle::length_framed::params_of(
            "f",
            &attributes,
        )
        .unwrap();
        for codec in [Codec::Cobs, Codec::Length(Box::new(framing))] {
            let data = [0x00, 0x11, 0x00, 0x22];
            let mut frame = [0; 16];
            let n = codec.frame(&data, &mut frame).unwrap();
            assert!(n <= codec.framed_most(data.len()));
            let mut back = [0; 16];
            let m = codec.unframe(&frame[..n], &mut back).unwrap();
            assert_eq!(&back[..m], &data);
        }
    }
}

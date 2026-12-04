//! Consistent Overhead Byte Stuffing: what a `cobs` node says, and the
//! arithmetic of the encoding.
//!
//! A device that sends frames over a line with no other framing often stuffs
//! them with COBS: every zero byte in a frame is taken out and the distance to
//! it written in its place, so that a zero never appears inside a frame and one
//! can end it. The device's line splits its reads at that zero (`terminators:
//! '[00]'`), and a `cobs` node takes each frame and gives back what was
//! stuffed, groundward; what arrives vehicleward it stuffs, and the zero that
//! ends it is added, for the device to be written.
//!
//! The arithmetic is here rather than in tcspecial so that everything that
//! speaks to such a device -- the vehicle, and tcs-sim simulating one --
//! stuffs and unstuffs the same way. None of it allocates.

use std::collections::BTreeMap;
use std::fmt;

use crate::Scalar;

/// The node type, as a configuration spells it.
pub const NODE_TYPE: &str = "cobs";

/// The byte that ends a frame, and that never appears inside one.
pub const DELIMITER: u8 = 0;

/// The longest run of bytes one code byte can count: a code of 0xff says 254
/// bytes follow and no zero after them.
const RUN: usize = 254;

/// What is wrong with a frame or a buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CobsError {
    /// The buffer the result was to go in has fewer bytes than the result.
    TooSmall {
        /// The bytes the result needs.
        needs: usize,
        /// The bytes the buffer has.
        has: usize,
    },
    /// A zero byte inside a frame, where only its last byte may be one.
    Zero {
        /// Where in the frame it is, counting from nought.
        at: usize,
    },
    /// A code byte counts past the end of the frame: a frame cut short.
    Short {
        /// Where in the frame the code byte is.
        at: usize,
    },
}

impl fmt::Display for CobsError {
    /// Says what is wrong, in terms of the frame.
    ///
    /// # Arguments
    ///
    /// * `f` - Where it is written.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CobsError::TooSmall { needs, has } => write!(
                f,
                "the frame needs {needs} bytes and there is room for {has}"
            ),
            CobsError::Zero { at } => write!(
                f,
                "byte {at} of the frame is a zero, which ends a COBS frame \
                 and is never inside one: the frame was split in the wrong \
                 place, or is not COBS"
            ),
            CobsError::Short { at } => write!(
                f,
                "the code byte at byte {at} counts past the end of the \
                 frame: the frame was cut short"
            ),
        }
    }
}

/// Says how many bytes stuffing this many can come to, the ending zero
/// included: the size of the buffer [`encode`] needs.
///
/// # Arguments
///
/// * `bytes` - How many bytes are to be stuffed.
///
/// # Returns
///
/// One code byte for each run of up to 254, and the zero that ends the frame.
pub const fn encoded_most(bytes: usize) -> usize {
    bytes + bytes / RUN + 2
}

/// Stuffs some bytes, and ends the frame with a zero.
///
/// # Arguments
///
/// * `data` - The bytes, any of them zero.
/// * `out`  - Where the frame is written, from the start.
///
/// # Returns
///
/// How many bytes of `out` the frame filled, the ending zero included.
///
/// # Errors
///
/// [`CobsError::TooSmall`] where `out` has fewer than [`encoded_most`]
/// bytes for `data`; nothing is written then.
pub fn encode(data: &[u8], out: &mut [u8]) -> Result<usize, CobsError> {
    let needs = encoded_most(data.len());
    if out.len() < needs {
        return Err(CobsError::TooSmall {
            needs,
            has: out.len(),
        });
    }
    // Where the code byte of the run being written goes, which is known only
    // once the run has ended; the run's bytes are written after it as they
    // come.
    let mut code_at = 0;
    let mut written = 1;
    let mut code: u8 = 1;
    for &byte in data {
        if byte == 0 {
            out[code_at] = code;
            code_at = written;
            written += 1;
            code = 1;
        } else {
            out[written] = byte;
            written += 1;
            code += 1;
            // A run of 254 ends without a zero after it.
            if code == 0xff {
                out[code_at] = code;
                code_at = written;
                written += 1;
                code = 1;
            }
        }
    }
    out[code_at] = code;
    out[written] = DELIMITER;
    Ok(written + 1)
}

/// Unstuffs a frame.
///
/// The frame may end with the zero that ended it, as a line split at its
/// terminator delivers it, or not. A frame of nothing, which two zeros in a
/// row make and a sender may send to be sure the next frame starts afresh,
/// is nothing to say: nought bytes.
///
/// # Arguments
///
/// * `frame` - The frame.
/// * `out`   - Where the bytes are written, from the start: as many as the
///             frame, less one, are enough.
///
/// # Returns
///
/// How many bytes of `out` were written.
///
/// # Errors
///
/// A [`CobsError`] for a zero inside the frame, a frame cut short, or an
/// `out` too small; what was written to `out` then means nothing.
pub fn decode(frame: &[u8], out: &mut [u8]) -> Result<usize, CobsError> {
    let frame = match frame.split_last() {
        Some((&DELIMITER, body)) => body,
        _ => frame,
    };
    let needs = frame.len().saturating_sub(1);
    if out.len() < needs {
        return Err(CobsError::TooSmall {
            needs,
            has: out.len(),
        });
    }
    let mut read = 0;
    let mut written = 0;
    while read < frame.len() {
        let code = frame[read];
        if code == 0 {
            return Err(CobsError::Zero { at: read });
        }
        let at = read;
        read += 1;
        let run = usize::from(code) - 1;
        if read + run > frame.len() {
            return Err(CobsError::Short { at });
        }
        let bytes = &frame[read..read + run];
        if let Some(zero) = bytes.iter().position(|&byte| byte == 0) {
            return Err(CobsError::Zero { at: read + zero });
        }
        out[written..written + run].copy_from_slice(bytes);
        read += run;
        written += run;
        // Every run but a full one, and the last, stood for a zero.
        if code != 0xff && read < frame.len() {
            out[written] = 0;
            written += 1;
        }
    }
    Ok(written)
}

/// Checks what a `cobs` node says about itself.
///
/// COBS has nothing to choose, so the one attribute is `carries`, the type of
/// what is stuffed, which [`crate::graph::link_types`] reads.
///
/// # Arguments
///
/// * `what`       - The node's name, for the message.
/// * `attributes` - The node's attributes as the file states them.
///
/// # Returns
///
/// `Ok(())` where it says nothing else.
///
/// # Errors
///
/// A message naming the attribute that is not a `cobs` node's.
pub fn params_of(
    what: &str,
    attributes: &BTreeMap<String, Scalar>,
) -> Result<(), String> {
    super::only_these(what, NODE_TYPE, &["carries"], attributes)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Stuffs and unstuffs, checking each against what was expected.
    ///
    /// # Arguments
    ///
    /// * `data`  - The bytes.
    /// * `frame` - Their frame, the ending zero included.
    fn both_ways(data: &[u8], frame: &[u8]) {
        let mut out = vec![0; encoded_most(data.len())];
        let n = encode(data, &mut out).unwrap();
        assert_eq!(&out[..n], frame, "stuffing {data:02x?}");
        let mut back = vec![0; frame.len()];
        let m = decode(frame, &mut back).unwrap();
        assert_eq!(&back[..m], data, "unstuffing {frame:02x?}");
    }

    /// The examples of Cheshire and Baker's paper, as Wikipedia gives them.
    #[test]
    fn the_published_examples_go_both_ways() {
        both_ways(&[], &[0x01, 0x00]);
        both_ways(&[0x00], &[0x01, 0x01, 0x00]);
        both_ways(&[0x00, 0x00], &[0x01, 0x01, 0x01, 0x00]);
        both_ways(&[0x00, 0x11, 0x00], &[0x01, 0x02, 0x11, 0x01, 0x00]);
        both_ways(
            &[0x11, 0x22, 0x00, 0x33],
            &[0x03, 0x11, 0x22, 0x02, 0x33, 0x00],
        );
        both_ways(
            &[0x11, 0x22, 0x33, 0x44],
            &[0x05, 0x11, 0x22, 0x33, 0x44, 0x00],
        );
        both_ways(
            &[0x11, 0x00, 0x00, 0x00],
            &[0x02, 0x11, 0x01, 0x01, 0x01, 0x00],
        );
    }

    /// Runs of 254 and more, where a code byte stands for no zero.
    #[test]
    fn long_runs_go_both_ways() {
        let run: Vec<u8> = (1..=254).collect();
        let mut frame = vec![0xff];
        frame.extend(&run);
        frame.extend([0x01, 0x00]);
        both_ways(&run, &frame);

        let mut longer = run.clone();
        longer.push(0xff);
        let mut frame = vec![0xff];
        frame.extend(&run);
        frame.extend([0x02, 0xff, 0x00]);
        both_ways(&longer, &frame);

        // Every length up to three runs, every byte value, both ways, and
        // never more than encoded_most says.
        for len in 0..800 {
            let data: Vec<u8> = (0..len).map(|i| (i * 7 % 256) as u8).collect();
            let mut out = vec![0; encoded_most(len)];
            let n = encode(&data, &mut out).unwrap();
            assert!(!out[..n - 1].contains(&0));
            let mut back = vec![0; n];
            let m = decode(&out[..n], &mut back).unwrap();
            assert_eq!(&back[..m], &data[..]);
        }
    }

    /// A frame without its ending zero is read the same, and an empty frame
    /// is nothing.
    #[test]
    fn the_ending_zero_may_be_left_off() {
        let mut out = [0; 8];
        assert_eq!(decode(&[0x03, 0x11, 0x22], &mut out), Ok(2));
        assert_eq!(&out[..2], &[0x11, 0x22]);
        assert_eq!(decode(&[], &mut out), Ok(0));
        assert_eq!(decode(&[0x00], &mut out), Ok(0));
    }

    /// What is not a frame is refused, saying where.
    #[test]
    fn bad_frames_are_refused() {
        let mut out = [0; 16];
        assert_eq!(
            decode(&[0x03, 0x11, 0x00, 0x22, 0x00], &mut out),
            Err(CobsError::Zero { at: 2 })
        );
        assert_eq!(
            decode(&[0x05, 0x11, 0x22], &mut out),
            Err(CobsError::Short { at: 0 })
        );
        assert_eq!(
            encode(&[1, 2, 3], &mut out[..4]),
            Err(CobsError::TooSmall { needs: 5, has: 4 })
        );
    }

    /// `carries` is the one attribute.
    #[test]
    fn only_carries_is_taken() {
        let mut attributes = BTreeMap::new();
        attributes.insert("carries".to_string(), Scalar::of("bytes:64"));
        assert!(params_of("n", &attributes).is_ok());
        attributes.insert("delimiter".to_string(), Scalar::of("0"));
        let why = params_of("n", &attributes).unwrap_err();
        assert!(why.contains("\"delimiter\""), "{why}");
    }
}

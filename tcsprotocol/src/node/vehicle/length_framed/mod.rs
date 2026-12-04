//! Frames that start with their length: what a `length-framed` node says, and
//! the arithmetic of the frames.
//!
//! A device that frames what it sends by its length writes a length of 1, 2
//! or 4 bytes, the bytes it counts, and perhaps a checksum after them.
//! Devices disagree about everything else: what the length counts, what the
//! checksum covers, which byte comes first, and whether the length is off by some
//! fixed amount. Each of those is an attribute here, so that one node type
//! takes them all, and a node that says nothing of one takes the commonest:
//!
//! ```text
//! +--------+------------------+-------+
//! | length | data             | check |   the checksum only where
//! +--------+------------------+-------+   `checksum` names one
//! ```
//!
//! - `length_bytes`: 1, 2 or 4.
//! - `byte_order`: `big` or `little`, for the length and the checksum alike;
//!   needed wherever either is more than one byte, there being no order a
//!   device can be assumed to use.
//! - `length_counts`: `data` (the default), `data_and_checksum` or
//!   `whole_frame`.
//! - `length_adjust`: a whole number added to what is counted to make the
//!   length written, 0 by default: a device whose length is one less than
//!   the bytes it counts says -1.
//! - `checksum`: a CRC, by any of its names in tcscrc's catalogue, in any
//!   case -- `CRC-16/KERMIT`, `crc-16/ccitt`, `CRC32C` -- or one of tcscrc's
//!   simple checksums, `SUM-8`, `SUM-16`, `SUM-32` or `XOR-8`. None by
//!   default. It always follows the data, in as many bytes as it is wide,
//!   rounded up.
//! - `checksum_covers`: `data` (the default) or `length_and_data`.
//!
//! The arithmetic is here rather than in tcspecial so that everything that
//! speaks to such a device frames it the same way. None of it allocates.

use std::collections::BTreeMap;
use std::fmt;
use std::ops::Range;

use crate::endpoint_config::LengthPrefix;
use crate::Scalar;

/// The node type, as a configuration spells it.
pub const NODE_TYPE: &str = "length-framed";

/// The attributes a `length-framed` node takes.
const OWN: [&str; 7] = [
    "length_bytes",
    "byte_order",
    "length_counts",
    "length_adjust",
    "checksum",
    "checksum_covers",
    "carries",
];

/// What a frame's length counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Counts {
    /// The data alone.
    Data,
    /// The data and the checksum after it: every byte after the length.
    DataAndChecksum,
    /// Every byte of the frame, the length's own included.
    WholeFrame,
}

impl Counts {
    /// Every choice, in the order the documentation gives them.
    const ALL: [Counts; 3] =
        [Counts::Data, Counts::DataAndChecksum, Counts::WholeFrame];

    /// Spells this choice as a configuration does.
    ///
    /// # Returns
    ///
    /// `data`, `data_and_checksum` or `whole_frame`.
    pub fn as_str(self) -> &'static str {
        match self {
            Counts::Data => "data",
            Counts::DataAndChecksum => "data_and_checksum",
            Counts::WholeFrame => "whole_frame",
        }
    }
}

/// What a frame's checksum is computed over.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Covers {
    /// The data alone.
    Data,
    /// The length and the data: every byte before the checksum.
    LengthAndData,
}

impl Covers {
    /// Every choice, in the order the documentation gives them.
    const ALL: [Covers; 2] = [Covers::Data, Covers::LengthAndData];

    /// Spells this choice as a configuration does.
    ///
    /// # Returns
    ///
    /// `data` or `length_and_data`.
    pub fn as_str(self) -> &'static str {
        match self {
            Covers::Data => "data",
            Covers::LengthAndData => "length_and_data",
        }
    }
}

/// The shape of one node's frames, as its attributes state it.
#[derive(Debug, Clone, PartialEq)]
pub struct Framing {
    /// How many bytes the length is: 1, 2 or 4.
    pub length_bytes: usize,
    /// Which byte of the length and the checksum comes first.
    pub order: tcscrc::Order,
    /// What the length counts.
    pub counts: Counts,
    /// What is added to the count to make the length written.
    pub adjust: i64,
    /// The checksum named, a CRC's table made, where one was.
    pub checksum: Option<tcscrc::Checksum>,
    /// What the checksum is computed over; meaningless with none.
    pub covers: Covers,
}

/// What is wrong with a frame or a buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameError {
    /// The buffer the frame was to go in has fewer bytes than the frame.
    TooSmall {
        /// The bytes the frame needs.
        needs: usize,
        /// The bytes the buffer has.
        has: usize,
    },
    /// A frame shorter than its length and its checksum alone.
    Short {
        /// The bytes the frame has.
        has: usize,
        /// The fewest a frame can have.
        least: usize,
    },
    /// The length a frame gives is not the one its bytes make.
    Length {
        /// The length the frame gives.
        says: u64,
        /// The length its bytes make.
        makes: i128,
    },
    /// What is to be sent makes a length that its bytes cannot hold.
    Unwritable {
        /// The length it makes.
        makes: i128,
        /// How many bytes the length is.
        length_bytes: usize,
    },
    /// The checksum a frame carries is not the one its bytes give.
    Checksum {
        /// The checksum the frame carries.
        carried: u128,
        /// The checksum its bytes give.
        computed: u128,
    },
}

impl fmt::Display for FrameError {
    /// Says what is wrong, in terms of the frame.
    ///
    /// # Arguments
    ///
    /// * `f` - Where it is written.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameError::TooSmall { needs, has } => write!(
                f,
                "the frame needs {needs} bytes and there is room for {has}"
            ),
            FrameError::Short { has, least } => write!(
                f,
                "a frame of {has} bytes is shorter than its length and \
                 checksum alone, {least} bytes"
            ),
            FrameError::Length { says, makes } => write!(
                f,
                "the frame's length says {says} and its bytes make {makes}: \
                 the frame was split in the wrong place, or length_counts or \
                 length_adjust is not what the device does"
            ),
            FrameError::Unwritable {
                makes,
                length_bytes,
            } => write!(
                f,
                "the frame's length would be {makes}, which {length_bytes} \
                 bytes cannot hold"
            ),
            FrameError::Checksum { carried, computed } => write!(
                f,
                "the frame's checksum is {carried:#x} and its bytes give \
                 {computed:#x}: the frame was damaged, or checksum, \
                 checksum_covers or byte_order is not what the device does"
            ),
        }
    }
}

impl Framing {
    /// How many bytes the checksum is, nought where there is none.
    pub fn checksum_bytes(&self) -> usize {
        self.checksum.as_ref().map_or(0, tcscrc::Checksum::bytes)
    }

    /// How many bytes a frame adds to its data: its length and its checksum.
    pub fn overhead(&self) -> usize {
        self.length_bytes + self.checksum_bytes()
    }

    /// Says what the length of a frame of this much data counts, before it
    /// is adjusted.
    ///
    /// # Arguments
    ///
    /// * `data` - How many bytes of data.
    ///
    /// # Returns
    ///
    /// The count.
    fn counted(&self, data: usize) -> usize {
        match self.counts {
            Counts::Data => data,
            Counts::DataAndChecksum => data + self.checksum_bytes(),
            Counts::WholeFrame => data + self.overhead(),
        }
    }

    /// Says what checksum this frame's bytes give.
    ///
    /// # Arguments
    ///
    /// * `checksum` - The checksum.
    /// * `frame`    - The frame's length and data, without its checksum.
    ///
    /// # Returns
    ///
    /// The checksum of what it covers.
    fn checksum_of(&self, checksum: &tcscrc::Checksum, frame: &[u8]) -> u128 {
        match self.covers {
            Covers::Data => checksum.checksum(&frame[self.length_bytes..]),
            Covers::LengthAndData => checksum.checksum(frame),
        }
    }

    /// Frames some data.
    ///
    /// # Arguments
    ///
    /// * `data` - The data.
    /// * `out`  - Where the frame is written, from the start.
    ///
    /// # Returns
    ///
    /// How many bytes of `out` the frame filled.
    ///
    /// # Errors
    ///
    /// [`FrameError::TooSmall`] where `out` cannot hold the frame, and
    /// [`FrameError::Unwritable`] where its length will not fit in its
    /// bytes. Nothing is written then.
    pub fn encode(
        &self,
        data: &[u8],
        out: &mut [u8],
    ) -> Result<usize, FrameError> {
        let needs = data.len() + self.overhead();
        if out.len() < needs {
            return Err(FrameError::TooSmall {
                needs,
                has: out.len(),
            });
        }
        let makes = self.counted(data.len()) as i128 + i128::from(self.adjust);
        let most = (1i128 << (8 * self.length_bytes)) - 1;
        if !(0..=most).contains(&makes) {
            return Err(FrameError::Unwritable {
                makes,
                length_bytes: self.length_bytes,
            });
        }
        let ends = self.length_bytes + data.len();
        tcscrc::put(makes as u128, self.order, &mut out[..self.length_bytes]);
        out[self.length_bytes..ends].copy_from_slice(data);
        if let Some(checksum) = &self.checksum {
            let value = self.checksum_of(checksum, &out[..ends]);
            tcscrc::put(value, self.order, &mut out[ends..needs]);
        }
        Ok(needs)
    }

    /// Checks a frame, and says where its data is in it.
    ///
    /// # Arguments
    ///
    /// * `frame` - One whole frame, as the device's line split it.
    ///
    /// # Returns
    ///
    /// Where the data is in `frame`.
    ///
    /// # Errors
    ///
    /// A [`FrameError`] for a frame too short to be one, one whose length is
    /// not its bytes', or one whose checksum is not its bytes'.
    pub fn decode(&self, frame: &[u8]) -> Result<Range<usize>, FrameError> {
        let least = self.overhead();
        if frame.len() < least {
            return Err(FrameError::Short {
                has: frame.len(),
                least,
            });
        }
        let data = frame.len() - least;
        let says = tcscrc::get(self.order, &frame[..self.length_bytes]) as u64;
        let makes = self.counted(data) as i128 + i128::from(self.adjust);
        if i128::from(says) != makes {
            return Err(FrameError::Length { says, makes });
        }
        let ends = self.length_bytes + data;
        if let Some(checksum) = &self.checksum {
            let carried = tcscrc::get(self.order, &frame[ends..]);
            let computed = self.checksum_of(checksum, &frame[..ends]);
            if carried != computed {
                return Err(FrameError::Checksum { carried, computed });
            }
        }
        Ok(self.length_bytes..ends)
    }

    /// Says whether a device's line, splitting its reads by a length prefix,
    /// splits them where these frames end.
    ///
    /// A line's prefix counts every byte after it, so it agrees only where
    /// this node's length is the same bytes in the same order and counts the
    /// same bytes, unadjusted.
    ///
    /// # Arguments
    ///
    /// * `prefix` - The line's `length_prefix`.
    ///
    /// # Returns
    ///
    /// `Ok(())` where they agree.
    ///
    /// # Errors
    ///
    /// A message saying how they differ, for the node's name to be put
    /// before.
    pub fn split_by(&self, prefix: LengthPrefix) -> Result<(), String> {
        let order = match prefix {
            LengthPrefix::U8 => None,
            LengthPrefix::U16Be | LengthPrefix::U32Be => {
                Some(tcscrc::Order::Big)
            }
            LengthPrefix::U16Le | LengthPrefix::U32Le => {
                Some(tcscrc::Order::Little)
            }
        };
        let after = match self.counts {
            Counts::DataAndChecksum => true,
            Counts::Data => self.checksum.is_none(),
            Counts::WholeFrame => false,
        };
        if prefix.width() != self.length_bytes
            || order.is_some_and(|order| order != self.order)
            || !after
            || self.adjust != 0
        {
            return Err(format!(
                "the device's line splits its reads by a length_prefix of \
                 {prefix}, which counts every byte after it, and this node's \
                 frames are not split there: give the device read_timeout \
                 alone, or make length_bytes, byte_order, length_counts and \
                 length_adjust say what its length_prefix does"
            ));
        }
        Ok(())
    }
}

/// Reads one attribute that is one of a list of words.
///
/// # Arguments
///
/// * `what`       - The node's name, for the message.
/// * `attributes` - The node's attributes.
/// * `name`       - The attribute.
/// * `all`        - Every choice, with its spelling.
///
/// # Returns
///
/// The choice, or `None` where the attribute is not given.
///
/// # Errors
///
/// A message naming the attribute and its choices, for any other word.
fn one_of<T: Copy>(
    what: &str,
    attributes: &BTreeMap<String, Scalar>,
    name: &str,
    all: &[(T, &str)],
) -> Result<Option<T>, String> {
    let Some(said) = attributes.get(name) else {
        return Ok(None);
    };
    let said = said.as_str().trim();
    all.iter()
        .find(|(_, spelled)| *spelled == said)
        .map(|(choice, _)| Some(*choice))
        .ok_or_else(|| {
            let choices: Vec<&str> =
                all.iter().map(|(_, spelled)| *spelled).collect();
            format!(
                "\"{what}\": {name}: \"{said}\" is not one of {}",
                choices.join(", ")
            )
        })
}

/// Reads what a `length-framed` node says about its frames, or what is
/// wrong with it.
///
/// # Arguments
///
/// * `what`       - The node's name, for the messages.
/// * `attributes` - The node's attributes as the file states them.
///
/// # Returns
///
/// The frames' shape, with its checksum's table made.
///
/// # Errors
///
/// A message naming the node and the attribute for an attribute that is not
/// the type's, a missing `length_bytes`, a missing `byte_order` where the
/// length or the checksum is more than one byte, a checksum tcscrc has
/// none of that name for, `checksum_covers` without a `checksum`, and any
/// value that is not one of its choices.
pub fn params_of(
    what: &str,
    attributes: &BTreeMap<String, Scalar>,
) -> Result<Framing, String> {
    super::only_these(what, NODE_TYPE, &OWN, attributes)?;

    let length_bytes = one_of(
        what,
        attributes,
        "length_bytes",
        &[(1, "1"), (2, "2"), (4, "4")],
    )?
    .ok_or_else(|| {
        format!(
            "\"{what}\" is a {NODE_TYPE} node, so it needs how many bytes \
             its frames' length is: say length_bytes, 1, 2 or 4"
        )
    })?;

    let checksum = match attributes.get("checksum") {
        None => None,
        Some(said) => {
            let said = said.as_str().trim();
            Some(tcscrc::Checksum::named(said).ok_or_else(|| {
                format!(
                    "\"{what}\": checksum: there is no checksum called \
                     \"{said}\": give a CRC by any of its names in the \
                     catalogue in tcscrc's user guide, such as CRC-16/KERMIT \
                     or CRC-32, or SUM-8, SUM-16, SUM-32 or XOR-8"
                )
            })?)
        }
    };
    let checksum_bytes = checksum.as_ref().map_or(0, tcscrc::Checksum::bytes);

    let order = one_of(
        what,
        attributes,
        "byte_order",
        &[
            (tcscrc::Order::Big, "big"),
            (tcscrc::Order::Little, "little"),
        ],
    )?;
    let order = match order {
        Some(order) => order,
        // One byte has no order, and nothing of more is there.
        None if length_bytes == 1 && checksum_bytes <= 1 => tcscrc::Order::Big,
        None => {
            return Err(format!(
            "\"{what}\": its length or its checksum is more than one byte, so \
                 it needs which byte the device sends first: say byte_order, \
                 big or little"
        ))
        }
    };

    let counts = Counts::ALL.map(|c| (c, c.as_str()));
    let counts = one_of(what, attributes, "length_counts", &counts)?
        .unwrap_or(Counts::Data);

    let covers = Covers::ALL.map(|c| (c, c.as_str()));
    let covers = one_of(what, attributes, "checksum_covers", &covers)?;
    if covers.is_some() && checksum.is_none() {
        return Err(format!(
            "\"{what}\": checksum_covers says what a checksum covers, and \
             none is named: name it in checksum, or take checksum_covers out"
        ));
    }
    let covers = covers.unwrap_or(Covers::Data);

    let adjust = match attributes.get("length_adjust") {
        None => 0,
        Some(said) => said.as_str().trim().parse::<i64>().map_err(|_| {
            format!(
                "\"{what}\": length_adjust: \"{}\" is not a whole number: \
                 say what is added to what the length counts, -1 for a \
                 length one less",
                said.as_str()
            )
        })?,
    };

    Ok(Framing {
        length_bytes,
        order,
        counts,
        adjust,
        checksum,
        covers,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Makes a node's attributes.
    ///
    /// # Arguments
    ///
    /// * `pairs` - Each attribute and what it says.
    ///
    /// # Returns
    ///
    /// The attributes.
    fn attributes(pairs: &[(&str, &str)]) -> BTreeMap<String, Scalar> {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), Scalar::of(*v)))
            .collect()
    }

    /// Reads a node's frames, which must read.
    ///
    /// # Arguments
    ///
    /// * `pairs` - Each attribute and what it says.
    ///
    /// # Returns
    ///
    /// The frames' shape.
    fn framing(pairs: &[(&str, &str)]) -> Framing {
        params_of("f", &attributes(pairs)).unwrap()
    }

    /// Frames, checks the frame is the one expected, and takes it apart.
    ///
    /// # Arguments
    ///
    /// * `framing` - The frames' shape.
    /// * `data`    - The data.
    /// * `frame`   - Its frame.
    fn both_ways(framing: &Framing, data: &[u8], frame: &[u8]) {
        let mut out = [0; 64];
        let n = framing.encode(data, &mut out).unwrap();
        assert_eq!(&out[..n], frame);
        let at = framing.decode(frame).unwrap();
        assert_eq!(&frame[at], data);
    }

    /// The simplest: a byte of length, counting the data.
    #[test]
    fn a_byte_of_length_counts_the_data() {
        let f = framing(&[("length_bytes", "1")]);
        both_ways(&f, b"ABC", &[3, b'A', b'B', b'C']);
        both_ways(&f, b"", &[0]);
    }

    /// Two and four bytes, in either order, and what the length counts.
    #[test]
    fn lengths_count_what_they_say_in_either_order() {
        let f = framing(&[("length_bytes", "2"), ("byte_order", "big")]);
        both_ways(&f, b"AB", &[0, 2, b'A', b'B']);
        let f = framing(&[("length_bytes", "2"), ("byte_order", "little")]);
        both_ways(&f, b"AB", &[2, 0, b'A', b'B']);
        let f = framing(&[
            ("length_bytes", "4"),
            ("byte_order", "big"),
            ("length_counts", "whole_frame"),
        ]);
        both_ways(&f, b"AB", &[0, 0, 0, 6, b'A', b'B']);
        let f = framing(&[("length_bytes", "1"), ("length_adjust", "-1")]);
        both_ways(&f, b"AB", &[1, b'A', b'B']);
    }

    /// A CRC after the data, over what checksum_covers says, counted where
    /// length_counts says: KERMIT of "123456789" is 0x2189.
    #[test]
    fn a_crc_follows_the_data() {
        let f = framing(&[
            ("length_bytes", "1"),
            ("byte_order", "big"),
            ("checksum", "crc-16/ccitt"),
            ("length_counts", "data_and_checksum"),
        ]);
        let mut frame = vec![11];
        frame.extend(b"123456789");
        frame.extend([0x21, 0x89]);
        both_ways(&f, b"123456789", &frame);

        let f = framing(&[
            ("length_bytes", "1"),
            ("byte_order", "little"),
            ("checksum", "KERMIT"),
            ("checksum_covers", "length_and_data"),
        ]);
        let crc = tcscrc::Crc::new(tcscrc::find("KERMIT").unwrap().params);
        let mut frame = vec![2, b'A', b'B'];
        let value = crc.checksum(&frame) as u16;
        frame.extend(value.to_le_bytes());
        both_ways(&f, b"AB", &frame);
    }

    /// A simple checksum is taken as a CRC is: SUM-16 of "AB" is 0x83,
    /// and the XOR of 2, 'A' and 'B' is 0x01.
    #[test]
    fn a_simple_checksum_follows_the_data() {
        let f = framing(&[
            ("length_bytes", "1"),
            ("byte_order", "big"),
            ("checksum", "sum-16"),
        ]);
        both_ways(&f, b"AB", &[2, b'A', b'B', 0x00, 0x83]);
        let f = framing(&[
            ("length_bytes", "1"),
            ("checksum", "XOR-8"),
            ("checksum_covers", "length_and_data"),
        ]);
        both_ways(&f, b"AB", &[2, b'A', b'B', 0x01]);
    }

    /// A frame whose length or checksum is not its bytes' is refused.
    #[test]
    fn bad_frames_are_refused() {
        let f = framing(&[
            ("length_bytes", "1"),
            ("byte_order", "big"),
            ("checksum", "CRC-16/KERMIT"),
        ]);
        assert_eq!(
            f.decode(&[3, b'A', b'B', 0, 0]),
            Err(FrameError::Length { says: 3, makes: 2 })
        );
        assert!(matches!(
            f.decode(&[2, b'A', b'B', 0, 0]),
            Err(FrameError::Checksum { carried: 0, .. })
        ));
        assert_eq!(
            f.decode(&[0, 0]),
            Err(FrameError::Short { has: 2, least: 3 })
        );
        let mut out = [0; 400];
        assert_eq!(
            f.encode(&[0; 256], &mut out),
            Err(FrameError::Unwritable {
                makes: 256,
                length_bytes: 1
            })
        );
    }

    /// What a node may not say is refused, naming the attribute.
    #[test]
    fn bad_attributes_are_refused() {
        let refused = |pairs: &[(&str, &str)], word: &str| {
            let why = params_of("f", &attributes(pairs)).unwrap_err();
            assert!(why.contains(word), "{why}");
        };
        refused(&[], "length_bytes");
        refused(&[("length_bytes", "3")], "length_bytes");
        refused(&[("length_bytes", "2")], "byte_order");
        refused(&[("length_bytes", "1"), ("checksum", "CRC-99")], "CRC-99");
        refused(
            &[("length_bytes", "1"), ("checksum_covers", "data")],
            "checksum",
        );
        refused(&[("length_bytes", "1"), ("length_adjust", "x")], "adjust");
        refused(
            &[("length_bytes", "1"), ("lenght_counts", "data")],
            "lenght",
        );
        // A one-byte CRC after a one-byte length has no order to say.
        framing(&[("length_bytes", "1"), ("checksum", "CRC-8/SMBUS")]);
        framing(&[("length_bytes", "1"), ("checksum", "xor8")]);
    }

    /// A device's length prefix agrees only where it counts what the node's
    /// length does.
    #[test]
    fn a_prefix_agrees_only_where_it_splits_the_same() {
        let plain = framing(&[("length_bytes", "2"), ("byte_order", "big")]);
        assert!(plain.split_by(LengthPrefix::U16Be).is_ok());
        assert!(plain.split_by(LengthPrefix::U16Le).is_err());
        assert!(plain.split_by(LengthPrefix::U8).is_err());
        let whole =
            framing(&[("length_bytes", "1"), ("length_counts", "whole_frame")]);
        assert!(whole.split_by(LengthPrefix::U8).is_err());
        let crc = framing(&[
            ("length_bytes", "4"),
            ("byte_order", "little"),
            ("checksum", "CRC-32"),
            ("length_counts", "data_and_checksum"),
        ]);
        assert!(crc.split_by(LengthPrefix::U32Le).is_ok());
        let uncounted = framing(&[
            ("length_bytes", "4"),
            ("byte_order", "little"),
            ("checksum", "CRC-32"),
        ]);
        assert!(uncounted.split_by(LengthPrefix::U32Le).is_err());
    }
}

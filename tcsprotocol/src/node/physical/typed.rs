//! Values of the types a link carries, as the controls and displays hold
//! them: see "Controls and displays" in `docs/tcs-sim-design.rst`.
//!
//! A control or display states its `value_type`, one of [`VALUE_TYPES`],
//! and its terminals carry values of it. The world holds every terminal's
//! value in an `f64`, which cannot hold every `u64` or `i64`, so a typed
//! value is held as its bits in the `f64`'s place -- a *slot* -- and only
//! the code here reads or makes one:
//!
//! - a `boolean` is the bits 1 or 0;
//! - a whole number is its 64 bits, an unsigned one as it is and a signed
//!   one in two's complement;
//! - a float is itself, an `f32` widened to an `f64`, which is exact.
//!
//! So a slot carries any value of its type exactly, and allocates nothing.
//! Two slots are compared by their bits, never as floats: a slot's bits may
//! be a NaN's.

use crate::link_type::Basic;

/// The types a control or display may state, in the order a complaint
/// lists them: `boolean`, the whole numbers, the floats.
pub const VALUE_TYPES: [Basic; 11] = [
    Basic::Boolean,
    Basic::U8,
    Basic::U16,
    Basic::U32,
    Basic::U64,
    Basic::I8,
    Basic::I16,
    Basic::I32,
    Basic::I64,
    Basic::F32,
    Basic::F64,
];

/// The most bytes a value of one of [`VALUE_TYPES`] is.
pub const MOST_BYTES: usize = 8;

/// Reads a `value_type` as a file writes it.
///
/// # Arguments
///
/// * `said` - What the file wrote: `u16`.
///
/// # Returns
///
/// The type.
///
/// # Errors
///
/// A message naming the types for anything that is not one of them.
pub fn value_type(said: &str) -> Result<Basic, String> {
    Basic::of(said.trim())
        .filter(|basic| VALUE_TYPES.contains(basic))
        .ok_or_else(|| {
            format!(
                "value_type is \"{}\", which is not one of the types a control \
                 or display carries: write one of {}",
                said.trim(),
                names()
            )
        })
}

/// Lists the names of [`VALUE_TYPES`], for a complaint.
///
/// # Returns
///
/// The names, separated by commas.
pub fn names() -> String {
    VALUE_TYPES
        .iter()
        .map(|basic| basic.name())
        .collect::<Vec<_>>()
        .join(", ")
}

/// Says what values a type holds, for a complaint.
///
/// # Arguments
///
/// * `basic` - One of [`VALUE_TYPES`].
///
/// # Returns
///
/// The words: `0 to 255`, `true or false`, `a number`.
pub fn range(basic: Basic) -> String {
    match whole_range(basic) {
        Some((least, most)) => format!("{least} to {most}"),
        None if basic == Basic::Boolean => "true or false".to_string(),
        None => "a finite number".to_string(),
    }
}

/// The least and most a whole-number type holds.
///
/// # Arguments
///
/// * `basic` - The type.
///
/// # Returns
///
/// The two, or `None` for a type that is not a whole number.
fn whole_range(basic: Basic) -> Option<(i128, i128)> {
    let bits = basic.bits()? as i128;
    Some(if is_signed(basic) {
        (-(1i128 << (bits - 1)), (1i128 << (bits - 1)) - 1)
    } else {
        (0, (1i128 << bits) - 1)
    })
}

/// Says whether a whole-number type is signed.
///
/// # Arguments
///
/// * `basic` - The type.
///
/// # Returns
///
/// True for `i8` to `i64`.
fn is_signed(basic: Basic) -> bool {
    matches!(basic, Basic::I8 | Basic::I16 | Basic::I32 | Basic::I64)
}

/// Makes the slot of a whole number, which its type holds.
///
/// # Arguments
///
/// * `number` - The number.
///
/// # Returns
///
/// The slot: its 64 bits, two's complement where it is negative.
fn whole_slot(number: i128) -> f64 {
    f64::from_bits(number as i64 as u64)
}

/// Reads the whole number a slot holds.
///
/// # Arguments
///
/// * `basic` - Its type, a whole number.
/// * `slot`  - The slot.
///
/// # Returns
///
/// The number.
fn whole_of(basic: Basic, slot: f64) -> i128 {
    let bits = slot.to_bits();
    if is_signed(basic) {
        bits as i64 as i128
    } else {
        bits as i128
    }
}

/// Reads a value of a type as a file writes it, into a slot.
///
/// # Arguments
///
/// * `basic` - The type, one of [`VALUE_TYPES`].
/// * `said`  - The value: `true`, `300`, `-2.5`.
///
/// # Returns
///
/// The slot.
///
/// # Errors
///
/// A message saying what the type holds, for text that is not one of its
/// values: `300` for a `u8`, `1.5` for an `i32`, `yes` for a `boolean`, or a
/// float that is not finite.
pub fn slot_of_text(basic: Basic, said: &str) -> Result<f64, String> {
    let said = said.trim();
    let refused = || {
        format!(
            "\"{said}\" is not a {}, which is {}",
            basic.name(),
            range(basic)
        )
    };
    match basic {
        Basic::Boolean => match said {
            "true" => Ok(f64::from_bits(1)),
            "false" => Ok(f64::from_bits(0)),
            _ => Err(refused()),
        },
        Basic::F32 => {
            let number: f32 = said.parse().map_err(|_| refused())?;
            if number.is_finite() {
                Ok(f64::from(number))
            } else {
                Err(refused())
            }
        }
        Basic::F64 => {
            let number: f64 = said.parse().map_err(|_| refused())?;
            if number.is_finite() {
                Ok(number)
            } else {
                Err(refused())
            }
        }
        _ => {
            let (least, most) = whole_range(basic).ok_or_else(refused)?;
            let number: i128 = said.parse().map_err(|_| refused())?;
            if (least..=most).contains(&number) {
                Ok(whole_slot(number))
            } else {
                Err(refused())
            }
        }
    }
}

/// Writes a slot's value as a file writes it, and a window shows it.
///
/// # Arguments
///
/// * `basic` - Its type.
/// * `slot`  - The slot.
/// * `out`   - Where the text is written, after what is there.
pub fn write_text(basic: Basic, slot: f64, out: &mut impl std::fmt::Write) {
    let _ = match basic {
        Basic::Boolean => {
            out.write_str(if slot.to_bits() != 0 { "true" } else { "false" })
        }
        Basic::F32 => write!(out, "{}", slot as f32),
        Basic::F64 => write!(out, "{slot}"),
        _ => write!(out, "{}", whole_of(basic, slot)),
    };
}

/// Writes a slot's value in its type's encoding in `types.xtce`: most
/// significant byte first, a `boolean` one byte, 1 or 0, a float IEEE 754.
///
/// # Arguments
///
/// * `basic` - Its type.
/// * `slot`  - The slot.
/// * `out`   - Where the bytes are put, from its start.
///
/// # Returns
///
/// How many bytes they are.
pub fn write_bytes(
    basic: Basic,
    slot: f64,
    out: &mut [u8; MOST_BYTES],
) -> usize {
    match basic {
        Basic::Boolean => {
            out[0] = u8::from(slot.to_bits() != 0);
            1
        }
        Basic::F32 => {
            out[..4].copy_from_slice(&(slot as f32).to_be_bytes());
            4
        }
        Basic::F64 => {
            out.copy_from_slice(&slot.to_be_bytes());
            8
        }
        _ => {
            let width = basic.width().unwrap_or(MOST_BYTES);
            let bits = slot.to_bits().to_be_bytes();
            out[..width].copy_from_slice(&bits[MOST_BYTES - width..]);
            width
        }
    }
}

/// Reads a value in its type's encoding into a slot: what a simulated
/// actuator driving a display takes.
///
/// # Arguments
///
/// * `basic` - The type.
/// * `data`  - The bytes.
///
/// # Returns
///
/// The slot.
///
/// # Errors
///
/// A message for bytes of another length than the type's, or a `boolean`
/// that is neither 1 nor 0.
pub fn slot_of_bytes(basic: Basic, data: &[u8]) -> Result<f64, String> {
    let width = basic.width().unwrap_or(0);
    if data.len() != width {
        return Err(format!(
            "a {} is {width} bytes and {} arrived",
            basic.name(),
            data.len()
        ));
    }
    match basic {
        Basic::Boolean => match data[0] {
            0 | 1 => Ok(f64::from_bits(u64::from(data[0]))),
            other => Err(format!("a boolean is 1 or 0 and {other} arrived")),
        },
        Basic::F32 => {
            let mut bytes = [0u8; 4];
            bytes.copy_from_slice(data);
            Ok(f64::from(f32::from_be_bytes(bytes)))
        }
        Basic::F64 => {
            let mut bytes = [0u8; 8];
            bytes.copy_from_slice(data);
            Ok(f64::from_be_bytes(bytes))
        }
        _ => {
            let mut bytes = [0u8; MOST_BYTES];
            bytes[MOST_BYTES - width..].copy_from_slice(data);
            let raw = u64::from_be_bytes(bytes);
            let number = if is_signed(basic) {
                // Sign-extended: shifted to the top and back.
                let shift = 64 - 8 * width as u32;
                ((raw << shift) as i64 >> shift) as i128
            } else {
                raw as i128
            };
            Ok(whole_slot(number))
        }
    }
}

/// The number a slot holds, as an `f64`, for arithmetic a display does
/// with it: a bar graph's fraction filled.
///
/// # Arguments
///
/// * `basic` - Its type.
/// * `slot`  - The slot.
///
/// # Returns
///
/// The number: one or nought for a `boolean`; a whole number past 2^53
/// rounded to the nearest `f64`, which a fraction of a bar does not notice.
pub fn number(basic: Basic, slot: f64) -> f64 {
    match basic {
        Basic::Boolean => (slot.to_bits() != 0) as u8 as f64,
        Basic::F32 | Basic::F64 => slot,
        _ => whole_of(basic, slot) as f64,
    }
}

/// Orders two values of one number type, as numbers: whole numbers
/// exactly, by their own values, not as the `f64` the slot appears to be.
///
/// # Arguments
///
/// * `basic` - Their type, a number type of [`VALUE_TYPES`].
/// * `a`     - One, as a slot.
/// * `b`     - The other, as a slot.
///
/// # Returns
///
/// How `a` stands to `b`; equal where a float is not a number, which a
/// slot read by [`slot_of_text`] never is.
pub fn order(basic: Basic, a: f64, b: f64) -> std::cmp::Ordering {
    match basic {
        Basic::Boolean => a.to_bits().cmp(&b.to_bits()),
        Basic::F32 | Basic::F64 => {
            a.partial_cmp(&b).unwrap_or(std::cmp::Ordering::Equal)
        }
        _ => whole_of(basic, a).cmp(&whole_of(basic, b)),
    }
}

/// How far apart two whole numbers are, `high` less `low`.
///
/// # Arguments
///
/// * `basic` - Their type, a whole number of [`VALUE_TYPES`].
/// * `low`   - The smaller, as a slot.
/// * `high`  - The larger, as a slot.
///
/// # Returns
///
/// The width, as much as 2^64 less one; none where `high` is not the
/// larger.
pub fn whole_width(basic: Basic, low: f64, high: f64) -> u64 {
    let width = whole_of(basic, high) - whole_of(basic, low);
    u64::try_from(width.max(0)).unwrap_or(u64::MAX)
}

/// The value a part of the way from one value to another: `low` plus
/// `part` / `whole` of the way to `high`. Whole numbers are worked exactly
/// and rounded towards `low`, so that every step of a range of whole
/// numbers as wide as `whole` is a value of its own.
///
/// # Arguments
///
/// * `basic` - Their type, a number type of [`VALUE_TYPES`].
/// * `low`   - Where the way starts, as a slot.
/// * `high`  - Where it ends, as a slot.
/// * `part`  - How far along, no more than `whole`.
/// * `whole` - How many parts the way is in; more than none.
///
/// # Returns
///
/// The value, as a slot.
pub fn between(
    basic: Basic,
    low: f64,
    high: f64,
    part: u32,
    whole: u32,
) -> f64 {
    match basic {
        Basic::Boolean => {
            if u64::from(part) * 2 >= u64::from(whole) {
                high
            } else {
                low
            }
        }
        Basic::F32 => {
            let at = low + (high - low) * f64::from(part) / f64::from(whole);
            f64::from(at as f32)
        }
        Basic::F64 => low + (high - low) * f64::from(part) / f64::from(whole),
        _ => {
            let (low, high) = (whole_of(basic, low), whole_of(basic, high));
            // At most 2^64 times 2^32, well inside an i128.
            whole_slot(
                low + (high - low) * i128::from(part) / i128::from(whole),
            )
        }
    }
}

/// How many parts of `whole` a value is from `low` towards `high`, to the
/// nearest part, held between none and `whole`: [`between`] the other way
/// round.
///
/// # Arguments
///
/// * `basic` - Their type, a number type of [`VALUE_TYPES`].
/// * `low`   - Where the way starts, as a slot.
/// * `high`  - Where it ends, as a slot, not `low`.
/// * `value` - The value, as a slot.
/// * `whole` - How many parts the way is in; more than none.
///
/// # Returns
///
/// The part.
pub fn part_of(
    basic: Basic,
    low: f64,
    high: f64,
    value: f64,
    whole: u32,
) -> u32 {
    let fraction = match basic {
        Basic::Boolean | Basic::F32 | Basic::F64 => {
            let (low, high) = (number(basic, low), number(basic, high));
            (number(basic, value) - low) / (high - low)
        }
        _ => {
            let (low, high) = (whole_of(basic, low), whole_of(basic, high));
            let value = whole_of(basic, value);
            let whole = i128::from(whole);
            // Rounded to the nearest, halves away from `low`; at most
            // 2^64 times 2^33, well inside an i128.
            let part =
                ((value - low) * whole * 2 + (high - low)) / ((high - low) * 2);
            return part.clamp(0, whole) as u32;
        }
    };
    (fraction * f64::from(whole))
        .round()
        .clamp(0.0, f64::from(whole)) as u32
}

/// Says whether two slots hold one value: by their bits, so that a NaN's
/// bits are one value like any other.
///
/// # Arguments
///
/// * `a` - One.
/// * `b` - The other.
///
/// # Returns
///
/// Whether they are the same.
pub fn same(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Writes a slot's text.
    ///
    /// # Arguments
    ///
    /// * `basic` - Its type.
    /// * `slot`  - The slot.
    ///
    /// # Returns
    ///
    /// The text.
    fn text(basic: Basic, slot: f64) -> String {
        let mut out = String::new();
        write_text(basic, slot, &mut out);
        out
    }

    /// Every type reads its values as a file writes them, and writes them
    /// back the same, the largest whole numbers exactly.
    #[test]
    fn each_type_reads_and_writes_its_values() {
        for (basic, said) in [
            (Basic::Boolean, "true"),
            (Basic::Boolean, "false"),
            (Basic::U8, "255"),
            (Basic::U64, "18446744073709551615"),
            (Basic::I8, "-128"),
            (Basic::I64, "-9223372036854775808"),
            (Basic::I64, "9223372036854775807"),
            (Basic::F32, "1.5"),
            (Basic::F64, "-0.1"),
        ] {
            let slot = slot_of_text(basic, said).expect(said);
            assert_eq!(text(basic, slot), said, "{basic}");
        }
    }

    /// A value its type does not hold is refused, saying what it holds.
    #[test]
    fn a_value_the_type_does_not_hold_is_refused() {
        for (basic, said, holds) in [
            (Basic::U8, "300", "0 to 255"),
            (Basic::U16, "-1", "0 to 65535"),
            (Basic::I32, "1.5", "-2147483648 to 2147483647"),
            (Basic::Boolean, "yes", "true or false"),
            (Basic::Boolean, "1", "true or false"),
            (Basic::F32, "1e39", "a finite number"),
            (Basic::F64, "NaN", "a finite number"),
        ] {
            let why = slot_of_text(basic, said).expect_err(said);
            assert!(why.contains(holds), "{basic} {said}: {why}");
        }
        assert!(value_type("u16").is_ok());
        let why = value_type("kelvin").expect_err("a unit is no value type");
        assert!(why.contains("boolean, u8"), "{why}");
    }

    /// A value's bytes are its type's encoding in `types.xtce`, and read
    /// back as the same value.
    #[test]
    fn a_value_is_sent_in_its_types_encoding() {
        let mut out = [0u8; MOST_BYTES];
        for (basic, said, bytes) in [
            (Basic::Boolean, "true", vec![1]),
            (Basic::U16, "258", vec![1, 2]),
            (Basic::I16, "-2", vec![0xff, 0xfe]),
            (Basic::U64, "18446744073709551615", vec![0xff; 8]),
            (Basic::F32, "1.5", 1.5f32.to_be_bytes().to_vec()),
            (Basic::F64, "-0.1", (-0.1f64).to_be_bytes().to_vec()),
        ] {
            let slot = slot_of_text(basic, said).expect(said);
            let n = write_bytes(basic, slot, &mut out);
            assert_eq!(out[..n], bytes[..], "{basic} {said}");
            let back = slot_of_bytes(basic, &bytes).expect(said);
            assert!(same(back, slot), "{basic} {said}");
        }
        assert!(slot_of_bytes(Basic::U16, &[1]).is_err());
        assert!(slot_of_bytes(Basic::Boolean, &[2]).is_err());
    }

    /// The number a slot holds is its value, for arithmetic.
    #[test]
    fn a_slot_gives_its_number() {
        let slot = slot_of_text(Basic::I8, "-5").expect("a number");
        assert_eq!(number(Basic::I8, slot), -5.0);
        let slot = slot_of_text(Basic::Boolean, "true").expect("true");
        assert_eq!(number(Basic::Boolean, slot), 1.0);
    }
}

// @generated automatically by tcs-xtce from tcsprotocol/xtce/types.xtce
// (SpaceSystem 'TcsTypes').
// Any changes made to this file will be lost when it is regenerated;
// change the XTCE document instead and rerun `tcs-xtce`.
// tcs-xtce: https://github.com/vomlehn/tcs-xtce
// Runtime crate: https://crates.io/crates/tcsxtce
//! Packet codecs for the `TcsTypes` mission.
//!
//! Generated with `--dynamic-allocations false`: arrays, strings and binary
//! fields have fixed capacities, and decoding, encoding and describing a
//! packet never allocate.
#![allow(
    dead_code,
    unused_imports,
    unused_variables,
    unused_assignments,
    unused_mut,
    unreachable_code,
    unused_parens,
    clippy::all
)]

use std::fmt::{self, Write as _};
use tcsxtce::packet::{
    self as pk, BitReader, BitWriter, IntEncoding, Packet, PacketError, Result,
    StringSpec,
};

/// The functions the application supplies for the document's custom
/// algorithms: set them before decoding or encoding a packet that needs
/// them, or it fails with `NoAlgorithm`.
pub mod hooks {}

/// The alarm state of each value whose alarms depend on earlier
/// samples, which the packets' `monitor()` reads and updates: one
/// for each element of a value in an array, all made at setup.
#[derive(Debug, Clone)]
pub struct AlarmMonitor {}

impl Default for AlarmMonitor {
    fn default() -> Self {
        Self {}
    }
}

/// Sequence container `/TcsTypes/u8_packet`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct U8Packet {
    /// `/TcsTypes/u8_datum` (/TcsTypes/u8)
    pub u8_datum: u8,
}

impl U8Packet {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsTypes/u8_packet` packet's values.
    /// Alarms that depend on earlier samples count only this one (see
    /// `monitor`). Each value with an alarm, a field or a member or element of
    /// one, gives one: a value in no array always one, with no level when it is
    /// absent; an array's elements one each for those decoded, none when the
    /// array is absent. A value whose parameter's ValidityCondition doesn't
    /// hold has no level, and the monitor neither counts nor records it.
    ///
    /// # Arguments
    ///
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn alarms<const N: usize>(&self, out: &mut pk::Alarms<N>) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// Evaluates the alarms of this `/TcsTypes/u8_packet` packet's values like
    /// `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m`   - The state of the alarms that depend on earlier samples, which
    ///           the method reads and updates.
    /// * `t`   - This sample's time, in seconds.
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn monitor<const N: usize>(
        &self,
        m: &mut AlarmMonitor,
        t: f64,
        out: &mut pk::Alarms<N>,
    ) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// The number of MathAlgorithms this packet triggers.
    pub const ALGORITHMS: usize = 0;

    /// Evaluates the MathAlgorithms that a `/TcsTypes/u8_packet` packet
    /// triggers, from this one's values.
    ///
    /// # Returns
    ///
    /// The output of each, `None` when an input is absent or a custom
    /// algorithm's function isn't set or fails.
    pub fn algorithms(&self) -> pk::Outputs<0> {
        let mut o = pk::Outputs::new();
        o
    }

    /// The number of fields with a ValidityCondition.
    pub const VALIDITY: usize = 0;

    /// Evaluates the ValidityCondition of each of this `/TcsTypes/u8_packet`
    /// packet's fields that has one.
    ///
    /// # Returns
    ///
    /// Whether each holds, `None` when the field or a value the condition reads
    /// is absent.
    pub fn validity(&self) -> pk::Validities<0> {
        let mut v = pk::Validities::new();
        v
    }
}

impl Packet for U8Packet {
    const NAME: &'static str = "/TcsTypes/u8_packet";
    const MAX_BYTES: usize = 1;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v1 = r.be(8, "u8_datum")? as u8;
        Ok((U8Packet { u8_datum: v1 }, r.used()))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(8, pk::from_unsigned(self.u8_datum as u64, 8, "u8_datum")?)?;
        Ok(())
    }
}

impl fmt::Display for U8Packet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("U8Packet{")?;
        f.write_str("u8_datum=")?;
        write!(f, "{}", self.u8_datum)?;
        f.write_char('}')
    }
}

/// Sequence container `/TcsTypes/u16_packet`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct U16Packet {
    /// `/TcsTypes/u16_datum` (/TcsTypes/u16)
    pub u16_datum: u16,
}

impl U16Packet {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsTypes/u16_packet` packet's values.
    /// Alarms that depend on earlier samples count only this one (see
    /// `monitor`). Each value with an alarm, a field or a member or element of
    /// one, gives one: a value in no array always one, with no level when it is
    /// absent; an array's elements one each for those decoded, none when the
    /// array is absent. A value whose parameter's ValidityCondition doesn't
    /// hold has no level, and the monitor neither counts nor records it.
    ///
    /// # Arguments
    ///
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn alarms<const N: usize>(&self, out: &mut pk::Alarms<N>) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// Evaluates the alarms of this `/TcsTypes/u16_packet` packet's values like
    /// `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m`   - The state of the alarms that depend on earlier samples, which
    ///           the method reads and updates.
    /// * `t`   - This sample's time, in seconds.
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn monitor<const N: usize>(
        &self,
        m: &mut AlarmMonitor,
        t: f64,
        out: &mut pk::Alarms<N>,
    ) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// The number of MathAlgorithms this packet triggers.
    pub const ALGORITHMS: usize = 0;

    /// Evaluates the MathAlgorithms that a `/TcsTypes/u16_packet` packet
    /// triggers, from this one's values.
    ///
    /// # Returns
    ///
    /// The output of each, `None` when an input is absent or a custom
    /// algorithm's function isn't set or fails.
    pub fn algorithms(&self) -> pk::Outputs<0> {
        let mut o = pk::Outputs::new();
        o
    }

    /// The number of fields with a ValidityCondition.
    pub const VALIDITY: usize = 0;

    /// Evaluates the ValidityCondition of each of this `/TcsTypes/u16_packet`
    /// packet's fields that has one.
    ///
    /// # Returns
    ///
    /// Whether each holds, `None` when the field or a value the condition reads
    /// is absent.
    pub fn validity(&self) -> pk::Validities<0> {
        let mut v = pk::Validities::new();
        v
    }
}

impl Packet for U16Packet {
    const NAME: &'static str = "/TcsTypes/u16_packet";
    const MAX_BYTES: usize = 2;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v2 = r.be(16, "u16_datum")? as u16;
        Ok((U16Packet { u16_datum: v2 }, r.used()))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(
            16,
            pk::from_unsigned(self.u16_datum as u64, 16, "u16_datum")?,
        )?;
        Ok(())
    }
}

impl fmt::Display for U16Packet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("U16Packet{")?;
        f.write_str("u16_datum=")?;
        write!(f, "{}", self.u16_datum)?;
        f.write_char('}')
    }
}

/// Sequence container `/TcsTypes/u32_packet`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct U32Packet {
    /// `/TcsTypes/u32_datum` (/TcsTypes/u32)
    pub u32_datum: u32,
}

impl U32Packet {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsTypes/u32_packet` packet's values.
    /// Alarms that depend on earlier samples count only this one (see
    /// `monitor`). Each value with an alarm, a field or a member or element of
    /// one, gives one: a value in no array always one, with no level when it is
    /// absent; an array's elements one each for those decoded, none when the
    /// array is absent. A value whose parameter's ValidityCondition doesn't
    /// hold has no level, and the monitor neither counts nor records it.
    ///
    /// # Arguments
    ///
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn alarms<const N: usize>(&self, out: &mut pk::Alarms<N>) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// Evaluates the alarms of this `/TcsTypes/u32_packet` packet's values like
    /// `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m`   - The state of the alarms that depend on earlier samples, which
    ///           the method reads and updates.
    /// * `t`   - This sample's time, in seconds.
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn monitor<const N: usize>(
        &self,
        m: &mut AlarmMonitor,
        t: f64,
        out: &mut pk::Alarms<N>,
    ) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// The number of MathAlgorithms this packet triggers.
    pub const ALGORITHMS: usize = 0;

    /// Evaluates the MathAlgorithms that a `/TcsTypes/u32_packet` packet
    /// triggers, from this one's values.
    ///
    /// # Returns
    ///
    /// The output of each, `None` when an input is absent or a custom
    /// algorithm's function isn't set or fails.
    pub fn algorithms(&self) -> pk::Outputs<0> {
        let mut o = pk::Outputs::new();
        o
    }

    /// The number of fields with a ValidityCondition.
    pub const VALIDITY: usize = 0;

    /// Evaluates the ValidityCondition of each of this `/TcsTypes/u32_packet`
    /// packet's fields that has one.
    ///
    /// # Returns
    ///
    /// Whether each holds, `None` when the field or a value the condition reads
    /// is absent.
    pub fn validity(&self) -> pk::Validities<0> {
        let mut v = pk::Validities::new();
        v
    }
}

impl Packet for U32Packet {
    const NAME: &'static str = "/TcsTypes/u32_packet";
    const MAX_BYTES: usize = 4;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v3 = r.be(32, "u32_datum")? as u32;
        Ok((U32Packet { u32_datum: v3 }, r.used()))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(
            32,
            pk::from_unsigned(self.u32_datum as u64, 32, "u32_datum")?,
        )?;
        Ok(())
    }
}

impl fmt::Display for U32Packet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("U32Packet{")?;
        f.write_str("u32_datum=")?;
        write!(f, "{}", self.u32_datum)?;
        f.write_char('}')
    }
}

/// Sequence container `/TcsTypes/u64_packet`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct U64Packet {
    /// `/TcsTypes/u64_datum` (/TcsTypes/u64)
    pub u64_datum: u64,
}

impl U64Packet {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsTypes/u64_packet` packet's values.
    /// Alarms that depend on earlier samples count only this one (see
    /// `monitor`). Each value with an alarm, a field or a member or element of
    /// one, gives one: a value in no array always one, with no level when it is
    /// absent; an array's elements one each for those decoded, none when the
    /// array is absent. A value whose parameter's ValidityCondition doesn't
    /// hold has no level, and the monitor neither counts nor records it.
    ///
    /// # Arguments
    ///
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn alarms<const N: usize>(&self, out: &mut pk::Alarms<N>) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// Evaluates the alarms of this `/TcsTypes/u64_packet` packet's values like
    /// `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m`   - The state of the alarms that depend on earlier samples, which
    ///           the method reads and updates.
    /// * `t`   - This sample's time, in seconds.
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn monitor<const N: usize>(
        &self,
        m: &mut AlarmMonitor,
        t: f64,
        out: &mut pk::Alarms<N>,
    ) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// The number of MathAlgorithms this packet triggers.
    pub const ALGORITHMS: usize = 0;

    /// Evaluates the MathAlgorithms that a `/TcsTypes/u64_packet` packet
    /// triggers, from this one's values.
    ///
    /// # Returns
    ///
    /// The output of each, `None` when an input is absent or a custom
    /// algorithm's function isn't set or fails.
    pub fn algorithms(&self) -> pk::Outputs<0> {
        let mut o = pk::Outputs::new();
        o
    }

    /// The number of fields with a ValidityCondition.
    pub const VALIDITY: usize = 0;

    /// Evaluates the ValidityCondition of each of this `/TcsTypes/u64_packet`
    /// packet's fields that has one.
    ///
    /// # Returns
    ///
    /// Whether each holds, `None` when the field or a value the condition reads
    /// is absent.
    pub fn validity(&self) -> pk::Validities<0> {
        let mut v = pk::Validities::new();
        v
    }
}

impl Packet for U64Packet {
    const NAME: &'static str = "/TcsTypes/u64_packet";
    const MAX_BYTES: usize = 8;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v4 = r.be(64, "u64_datum")? as u64;
        Ok((U64Packet { u64_datum: v4 }, r.used()))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(
            64,
            pk::from_unsigned(self.u64_datum as u64, 64, "u64_datum")?,
        )?;
        Ok(())
    }
}

impl fmt::Display for U64Packet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("U64Packet{")?;
        f.write_str("u64_datum=")?;
        write!(f, "{}", self.u64_datum)?;
        f.write_char('}')
    }
}

/// Sequence container `/TcsTypes/i8_packet`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct I8Packet {
    /// `/TcsTypes/i8_datum` (/TcsTypes/i8)
    pub i8_datum: i8,
}

impl I8Packet {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsTypes/i8_packet` packet's values.
    /// Alarms that depend on earlier samples count only this one (see
    /// `monitor`). Each value with an alarm, a field or a member or element of
    /// one, gives one: a value in no array always one, with no level when it is
    /// absent; an array's elements one each for those decoded, none when the
    /// array is absent. A value whose parameter's ValidityCondition doesn't
    /// hold has no level, and the monitor neither counts nor records it.
    ///
    /// # Arguments
    ///
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn alarms<const N: usize>(&self, out: &mut pk::Alarms<N>) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// Evaluates the alarms of this `/TcsTypes/i8_packet` packet's values like
    /// `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m`   - The state of the alarms that depend on earlier samples, which
    ///           the method reads and updates.
    /// * `t`   - This sample's time, in seconds.
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn monitor<const N: usize>(
        &self,
        m: &mut AlarmMonitor,
        t: f64,
        out: &mut pk::Alarms<N>,
    ) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// The number of MathAlgorithms this packet triggers.
    pub const ALGORITHMS: usize = 0;

    /// Evaluates the MathAlgorithms that a `/TcsTypes/i8_packet` packet
    /// triggers, from this one's values.
    ///
    /// # Returns
    ///
    /// The output of each, `None` when an input is absent or a custom
    /// algorithm's function isn't set or fails.
    pub fn algorithms(&self) -> pk::Outputs<0> {
        let mut o = pk::Outputs::new();
        o
    }

    /// The number of fields with a ValidityCondition.
    pub const VALIDITY: usize = 0;

    /// Evaluates the ValidityCondition of each of this `/TcsTypes/i8_packet`
    /// packet's fields that has one.
    ///
    /// # Returns
    ///
    /// Whether each holds, `None` when the field or a value the condition reads
    /// is absent.
    pub fn validity(&self) -> pk::Validities<0> {
        let mut v = pk::Validities::new();
        v
    }
}

impl Packet for I8Packet {
    const NAME: &'static str = "/TcsTypes/i8_packet";
    const MAX_BYTES: usize = 1;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v5 =
            pk::to_signed(r.be(8, "i8_datum")?, 8, IntEncoding::TwosComplement)
                as i8;
        Ok((I8Packet { i8_datum: v5 }, r.used()))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(
            8,
            pk::from_signed(
                self.i8_datum as i64,
                8,
                IntEncoding::TwosComplement,
                "i8_datum",
            )?,
        )?;
        Ok(())
    }
}

impl fmt::Display for I8Packet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("I8Packet{")?;
        f.write_str("i8_datum=")?;
        write!(f, "{}", self.i8_datum)?;
        f.write_char('}')
    }
}

/// Sequence container `/TcsTypes/i16_packet`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct I16Packet {
    /// `/TcsTypes/i16_datum` (/TcsTypes/i16)
    pub i16_datum: i16,
}

impl I16Packet {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsTypes/i16_packet` packet's values.
    /// Alarms that depend on earlier samples count only this one (see
    /// `monitor`). Each value with an alarm, a field or a member or element of
    /// one, gives one: a value in no array always one, with no level when it is
    /// absent; an array's elements one each for those decoded, none when the
    /// array is absent. A value whose parameter's ValidityCondition doesn't
    /// hold has no level, and the monitor neither counts nor records it.
    ///
    /// # Arguments
    ///
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn alarms<const N: usize>(&self, out: &mut pk::Alarms<N>) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// Evaluates the alarms of this `/TcsTypes/i16_packet` packet's values like
    /// `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m`   - The state of the alarms that depend on earlier samples, which
    ///           the method reads and updates.
    /// * `t`   - This sample's time, in seconds.
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn monitor<const N: usize>(
        &self,
        m: &mut AlarmMonitor,
        t: f64,
        out: &mut pk::Alarms<N>,
    ) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// The number of MathAlgorithms this packet triggers.
    pub const ALGORITHMS: usize = 0;

    /// Evaluates the MathAlgorithms that a `/TcsTypes/i16_packet` packet
    /// triggers, from this one's values.
    ///
    /// # Returns
    ///
    /// The output of each, `None` when an input is absent or a custom
    /// algorithm's function isn't set or fails.
    pub fn algorithms(&self) -> pk::Outputs<0> {
        let mut o = pk::Outputs::new();
        o
    }

    /// The number of fields with a ValidityCondition.
    pub const VALIDITY: usize = 0;

    /// Evaluates the ValidityCondition of each of this `/TcsTypes/i16_packet`
    /// packet's fields that has one.
    ///
    /// # Returns
    ///
    /// Whether each holds, `None` when the field or a value the condition reads
    /// is absent.
    pub fn validity(&self) -> pk::Validities<0> {
        let mut v = pk::Validities::new();
        v
    }
}

impl Packet for I16Packet {
    const NAME: &'static str = "/TcsTypes/i16_packet";
    const MAX_BYTES: usize = 2;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v6 = pk::to_signed(
            r.be(16, "i16_datum")?,
            16,
            IntEncoding::TwosComplement,
        ) as i16;
        Ok((I16Packet { i16_datum: v6 }, r.used()))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(
            16,
            pk::from_signed(
                self.i16_datum as i64,
                16,
                IntEncoding::TwosComplement,
                "i16_datum",
            )?,
        )?;
        Ok(())
    }
}

impl fmt::Display for I16Packet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("I16Packet{")?;
        f.write_str("i16_datum=")?;
        write!(f, "{}", self.i16_datum)?;
        f.write_char('}')
    }
}

/// Sequence container `/TcsTypes/i32_packet`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct I32Packet {
    /// `/TcsTypes/i32_datum` (/TcsTypes/i32)
    pub i32_datum: i32,
}

impl I32Packet {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsTypes/i32_packet` packet's values.
    /// Alarms that depend on earlier samples count only this one (see
    /// `monitor`). Each value with an alarm, a field or a member or element of
    /// one, gives one: a value in no array always one, with no level when it is
    /// absent; an array's elements one each for those decoded, none when the
    /// array is absent. A value whose parameter's ValidityCondition doesn't
    /// hold has no level, and the monitor neither counts nor records it.
    ///
    /// # Arguments
    ///
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn alarms<const N: usize>(&self, out: &mut pk::Alarms<N>) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// Evaluates the alarms of this `/TcsTypes/i32_packet` packet's values like
    /// `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m`   - The state of the alarms that depend on earlier samples, which
    ///           the method reads and updates.
    /// * `t`   - This sample's time, in seconds.
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn monitor<const N: usize>(
        &self,
        m: &mut AlarmMonitor,
        t: f64,
        out: &mut pk::Alarms<N>,
    ) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// The number of MathAlgorithms this packet triggers.
    pub const ALGORITHMS: usize = 0;

    /// Evaluates the MathAlgorithms that a `/TcsTypes/i32_packet` packet
    /// triggers, from this one's values.
    ///
    /// # Returns
    ///
    /// The output of each, `None` when an input is absent or a custom
    /// algorithm's function isn't set or fails.
    pub fn algorithms(&self) -> pk::Outputs<0> {
        let mut o = pk::Outputs::new();
        o
    }

    /// The number of fields with a ValidityCondition.
    pub const VALIDITY: usize = 0;

    /// Evaluates the ValidityCondition of each of this `/TcsTypes/i32_packet`
    /// packet's fields that has one.
    ///
    /// # Returns
    ///
    /// Whether each holds, `None` when the field or a value the condition reads
    /// is absent.
    pub fn validity(&self) -> pk::Validities<0> {
        let mut v = pk::Validities::new();
        v
    }
}

impl Packet for I32Packet {
    const NAME: &'static str = "/TcsTypes/i32_packet";
    const MAX_BYTES: usize = 4;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v7 = pk::to_signed(
            r.be(32, "i32_datum")?,
            32,
            IntEncoding::TwosComplement,
        ) as i32;
        Ok((I32Packet { i32_datum: v7 }, r.used()))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(
            32,
            pk::from_signed(
                self.i32_datum as i64,
                32,
                IntEncoding::TwosComplement,
                "i32_datum",
            )?,
        )?;
        Ok(())
    }
}

impl fmt::Display for I32Packet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("I32Packet{")?;
        f.write_str("i32_datum=")?;
        write!(f, "{}", self.i32_datum)?;
        f.write_char('}')
    }
}

/// Sequence container `/TcsTypes/i64_packet`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct I64Packet {
    /// `/TcsTypes/i64_datum` (/TcsTypes/i64)
    pub i64_datum: i64,
}

impl I64Packet {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsTypes/i64_packet` packet's values.
    /// Alarms that depend on earlier samples count only this one (see
    /// `monitor`). Each value with an alarm, a field or a member or element of
    /// one, gives one: a value in no array always one, with no level when it is
    /// absent; an array's elements one each for those decoded, none when the
    /// array is absent. A value whose parameter's ValidityCondition doesn't
    /// hold has no level, and the monitor neither counts nor records it.
    ///
    /// # Arguments
    ///
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn alarms<const N: usize>(&self, out: &mut pk::Alarms<N>) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// Evaluates the alarms of this `/TcsTypes/i64_packet` packet's values like
    /// `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m`   - The state of the alarms that depend on earlier samples, which
    ///           the method reads and updates.
    /// * `t`   - This sample's time, in seconds.
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn monitor<const N: usize>(
        &self,
        m: &mut AlarmMonitor,
        t: f64,
        out: &mut pk::Alarms<N>,
    ) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// The number of MathAlgorithms this packet triggers.
    pub const ALGORITHMS: usize = 0;

    /// Evaluates the MathAlgorithms that a `/TcsTypes/i64_packet` packet
    /// triggers, from this one's values.
    ///
    /// # Returns
    ///
    /// The output of each, `None` when an input is absent or a custom
    /// algorithm's function isn't set or fails.
    pub fn algorithms(&self) -> pk::Outputs<0> {
        let mut o = pk::Outputs::new();
        o
    }

    /// The number of fields with a ValidityCondition.
    pub const VALIDITY: usize = 0;

    /// Evaluates the ValidityCondition of each of this `/TcsTypes/i64_packet`
    /// packet's fields that has one.
    ///
    /// # Returns
    ///
    /// Whether each holds, `None` when the field or a value the condition reads
    /// is absent.
    pub fn validity(&self) -> pk::Validities<0> {
        let mut v = pk::Validities::new();
        v
    }
}

impl Packet for I64Packet {
    const NAME: &'static str = "/TcsTypes/i64_packet";
    const MAX_BYTES: usize = 8;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v8 = pk::to_signed(
            r.be(64, "i64_datum")?,
            64,
            IntEncoding::TwosComplement,
        ) as i64;
        Ok((I64Packet { i64_datum: v8 }, r.used()))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(
            64,
            pk::from_signed(
                self.i64_datum as i64,
                64,
                IntEncoding::TwosComplement,
                "i64_datum",
            )?,
        )?;
        Ok(())
    }
}

impl fmt::Display for I64Packet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("I64Packet{")?;
        f.write_str("i64_datum=")?;
        write!(f, "{}", self.i64_datum)?;
        f.write_char('}')
    }
}

/// Sequence container `/TcsTypes/boolean_packet`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BooleanPacket {
    /// `/TcsTypes/boolean_datum` (/TcsTypes/boolean)
    pub boolean_datum: bool,
}

impl BooleanPacket {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsTypes/boolean_packet` packet's values.
    /// Alarms that depend on earlier samples count only this one (see
    /// `monitor`). Each value with an alarm, a field or a member or element of
    /// one, gives one: a value in no array always one, with no level when it is
    /// absent; an array's elements one each for those decoded, none when the
    /// array is absent. A value whose parameter's ValidityCondition doesn't
    /// hold has no level, and the monitor neither counts nor records it.
    ///
    /// # Arguments
    ///
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn alarms<const N: usize>(&self, out: &mut pk::Alarms<N>) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// Evaluates the alarms of this `/TcsTypes/boolean_packet` packet's values
    /// like `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m`   - The state of the alarms that depend on earlier samples, which
    ///           the method reads and updates.
    /// * `t`   - This sample's time, in seconds.
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn monitor<const N: usize>(
        &self,
        m: &mut AlarmMonitor,
        t: f64,
        out: &mut pk::Alarms<N>,
    ) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// The number of MathAlgorithms this packet triggers.
    pub const ALGORITHMS: usize = 0;

    /// Evaluates the MathAlgorithms that a `/TcsTypes/boolean_packet` packet
    /// triggers, from this one's values.
    ///
    /// # Returns
    ///
    /// The output of each, `None` when an input is absent or a custom
    /// algorithm's function isn't set or fails.
    pub fn algorithms(&self) -> pk::Outputs<0> {
        let mut o = pk::Outputs::new();
        o
    }

    /// The number of fields with a ValidityCondition.
    pub const VALIDITY: usize = 0;

    /// Evaluates the ValidityCondition of each of this
    /// `/TcsTypes/boolean_packet` packet's fields that has one.
    ///
    /// # Returns
    ///
    /// Whether each holds, `None` when the field or a value the condition reads
    /// is absent.
    pub fn validity(&self) -> pk::Validities<0> {
        let mut v = pk::Validities::new();
        v
    }
}

impl Packet for BooleanPacket {
    const NAME: &'static str = "/TcsTypes/boolean_packet";
    const MAX_BYTES: usize = 1;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v9 = r.be(8, "boolean_datum")? != 0;
        Ok((BooleanPacket { boolean_datum: v9 }, r.used()))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(8, self.boolean_datum as u64)?;
        Ok(())
    }
}

impl fmt::Display for BooleanPacket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BooleanPacket{")?;
        f.write_str("boolean_datum=")?;
        write!(f, "{}", self.boolean_datum)?;
        f.write_char('}')
    }
}

/// Sequence container `/TcsTypes/f32_packet`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct F32Packet {
    /// `/TcsTypes/f32_datum` (/TcsTypes/f32)
    pub f32_datum: f64,
}

impl F32Packet {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsTypes/f32_packet` packet's values.
    /// Alarms that depend on earlier samples count only this one (see
    /// `monitor`). Each value with an alarm, a field or a member or element of
    /// one, gives one: a value in no array always one, with no level when it is
    /// absent; an array's elements one each for those decoded, none when the
    /// array is absent. A value whose parameter's ValidityCondition doesn't
    /// hold has no level, and the monitor neither counts nor records it.
    ///
    /// # Arguments
    ///
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn alarms<const N: usize>(&self, out: &mut pk::Alarms<N>) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// Evaluates the alarms of this `/TcsTypes/f32_packet` packet's values like
    /// `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m`   - The state of the alarms that depend on earlier samples, which
    ///           the method reads and updates.
    /// * `t`   - This sample's time, in seconds.
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn monitor<const N: usize>(
        &self,
        m: &mut AlarmMonitor,
        t: f64,
        out: &mut pk::Alarms<N>,
    ) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// The number of MathAlgorithms this packet triggers.
    pub const ALGORITHMS: usize = 0;

    /// Evaluates the MathAlgorithms that a `/TcsTypes/f32_packet` packet
    /// triggers, from this one's values.
    ///
    /// # Returns
    ///
    /// The output of each, `None` when an input is absent or a custom
    /// algorithm's function isn't set or fails.
    pub fn algorithms(&self) -> pk::Outputs<0> {
        let mut o = pk::Outputs::new();
        o
    }

    /// The number of fields with a ValidityCondition.
    pub const VALIDITY: usize = 0;

    /// Evaluates the ValidityCondition of each of this `/TcsTypes/f32_packet`
    /// packet's fields that has one.
    ///
    /// # Returns
    ///
    /// Whether each holds, `None` when the field or a value the condition reads
    /// is absent.
    pub fn validity(&self) -> pk::Validities<0> {
        let mut v = pk::Validities::new();
        v
    }
}

impl Packet for F32Packet {
    const NAME: &'static str = "/TcsTypes/f32_packet";
    const MAX_BYTES: usize = 4;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v10 = pk::float_from_raw(r.be(32, "f32_datum")?, 32);
        Ok((F32Packet { f32_datum: v10 }, r.used()))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(32, pk::float_to_raw(self.f32_datum, 32))?;
        Ok(())
    }
}

impl fmt::Display for F32Packet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("F32Packet{")?;
        f.write_str("f32_datum=")?;
        pk::describe_f64(self.f32_datum, f)?;
        f.write_char('}')
    }
}

/// Sequence container `/TcsTypes/f64_packet`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct F64Packet {
    /// `/TcsTypes/f64_datum` (/TcsTypes/f64)
    pub f64_datum: f64,
}

impl F64Packet {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsTypes/f64_packet` packet's values.
    /// Alarms that depend on earlier samples count only this one (see
    /// `monitor`). Each value with an alarm, a field or a member or element of
    /// one, gives one: a value in no array always one, with no level when it is
    /// absent; an array's elements one each for those decoded, none when the
    /// array is absent. A value whose parameter's ValidityCondition doesn't
    /// hold has no level, and the monitor neither counts nor records it.
    ///
    /// # Arguments
    ///
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn alarms<const N: usize>(&self, out: &mut pk::Alarms<N>) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// Evaluates the alarms of this `/TcsTypes/f64_packet` packet's values like
    /// `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m`   - The state of the alarms that depend on earlier samples, which
    ///           the method reads and updates.
    /// * `t`   - This sample's time, in seconds.
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn monitor<const N: usize>(
        &self,
        m: &mut AlarmMonitor,
        t: f64,
        out: &mut pk::Alarms<N>,
    ) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// The number of MathAlgorithms this packet triggers.
    pub const ALGORITHMS: usize = 0;

    /// Evaluates the MathAlgorithms that a `/TcsTypes/f64_packet` packet
    /// triggers, from this one's values.
    ///
    /// # Returns
    ///
    /// The output of each, `None` when an input is absent or a custom
    /// algorithm's function isn't set or fails.
    pub fn algorithms(&self) -> pk::Outputs<0> {
        let mut o = pk::Outputs::new();
        o
    }

    /// The number of fields with a ValidityCondition.
    pub const VALIDITY: usize = 0;

    /// Evaluates the ValidityCondition of each of this `/TcsTypes/f64_packet`
    /// packet's fields that has one.
    ///
    /// # Returns
    ///
    /// Whether each holds, `None` when the field or a value the condition reads
    /// is absent.
    pub fn validity(&self) -> pk::Validities<0> {
        let mut v = pk::Validities::new();
        v
    }
}

impl Packet for F64Packet {
    const NAME: &'static str = "/TcsTypes/f64_packet";
    const MAX_BYTES: usize = 8;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v11 = pk::float_from_raw(r.be(64, "f64_datum")?, 64);
        Ok((F64Packet { f64_datum: v11 }, r.used()))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(64, pk::float_to_raw(self.f64_datum, 64))?;
        Ok(())
    }
}

impl fmt::Display for F64Packet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("F64Packet{")?;
        f.write_str("f64_datum=")?;
        pk::describe_f64(self.f64_datum, f)?;
        f.write_char('}')
    }
}

/// Sequence container `/TcsTypes/kelvin_packet`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct KelvinPacket {
    /// `/TcsTypes/kelvin_datum` (/TcsTypes/kelvin)
    pub kelvin_datum: f64,
}

impl KelvinPacket {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsTypes/kelvin_packet` packet's values.
    /// Alarms that depend on earlier samples count only this one (see
    /// `monitor`). Each value with an alarm, a field or a member or element of
    /// one, gives one: a value in no array always one, with no level when it is
    /// absent; an array's elements one each for those decoded, none when the
    /// array is absent. A value whose parameter's ValidityCondition doesn't
    /// hold has no level, and the monitor neither counts nor records it.
    ///
    /// # Arguments
    ///
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn alarms<const N: usize>(&self, out: &mut pk::Alarms<N>) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// Evaluates the alarms of this `/TcsTypes/kelvin_packet` packet's values
    /// like `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m`   - The state of the alarms that depend on earlier samples, which
    ///           the method reads and updates.
    /// * `t`   - This sample's time, in seconds.
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn monitor<const N: usize>(
        &self,
        m: &mut AlarmMonitor,
        t: f64,
        out: &mut pk::Alarms<N>,
    ) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// The number of MathAlgorithms this packet triggers.
    pub const ALGORITHMS: usize = 0;

    /// Evaluates the MathAlgorithms that a `/TcsTypes/kelvin_packet` packet
    /// triggers, from this one's values.
    ///
    /// # Returns
    ///
    /// The output of each, `None` when an input is absent or a custom
    /// algorithm's function isn't set or fails.
    pub fn algorithms(&self) -> pk::Outputs<0> {
        let mut o = pk::Outputs::new();
        o
    }

    /// The number of fields with a ValidityCondition.
    pub const VALIDITY: usize = 0;

    /// Evaluates the ValidityCondition of each of this
    /// `/TcsTypes/kelvin_packet` packet's fields that has one.
    ///
    /// # Returns
    ///
    /// Whether each holds, `None` when the field or a value the condition reads
    /// is absent.
    pub fn validity(&self) -> pk::Validities<0> {
        let mut v = pk::Validities::new();
        v
    }
}

impl Packet for KelvinPacket {
    const NAME: &'static str = "/TcsTypes/kelvin_packet";
    const MAX_BYTES: usize = 4;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v12 = pk::polynomial(
            pk::int_to_f64(
                r.be(32, "kelvin_datum")?,
                32,
                IntEncoding::TwosComplement,
            ),
            &[(1e-06, 1)],
        );
        Ok((KelvinPacket { kelvin_datum: v12 }, r.used()))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(
            32,
            pk::f64_to_int(
                pk::polynomial_inverse(self.kelvin_datum, 0.0, 1e-06),
                32,
                IntEncoding::TwosComplement,
                "kelvin_datum",
                pk::Rounding::HalfUp,
            )?,
        )?;
        Ok(())
    }
}

impl fmt::Display for KelvinPacket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("KelvinPacket{")?;
        f.write_str("kelvin_datum=")?;
        pk::describe_f64(self.kelvin_datum, f)?;
        f.write_char('}')
    }
}

/// Sequence container `/TcsTypes/volt_packet`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct VoltPacket {
    /// `/TcsTypes/volt_datum` (/TcsTypes/volt)
    pub volt_datum: f64,
}

impl VoltPacket {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsTypes/volt_packet` packet's values.
    /// Alarms that depend on earlier samples count only this one (see
    /// `monitor`). Each value with an alarm, a field or a member or element of
    /// one, gives one: a value in no array always one, with no level when it is
    /// absent; an array's elements one each for those decoded, none when the
    /// array is absent. A value whose parameter's ValidityCondition doesn't
    /// hold has no level, and the monitor neither counts nor records it.
    ///
    /// # Arguments
    ///
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn alarms<const N: usize>(&self, out: &mut pk::Alarms<N>) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// Evaluates the alarms of this `/TcsTypes/volt_packet` packet's values
    /// like `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m`   - The state of the alarms that depend on earlier samples, which
    ///           the method reads and updates.
    /// * `t`   - This sample's time, in seconds.
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn monitor<const N: usize>(
        &self,
        m: &mut AlarmMonitor,
        t: f64,
        out: &mut pk::Alarms<N>,
    ) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// The number of MathAlgorithms this packet triggers.
    pub const ALGORITHMS: usize = 0;

    /// Evaluates the MathAlgorithms that a `/TcsTypes/volt_packet` packet
    /// triggers, from this one's values.
    ///
    /// # Returns
    ///
    /// The output of each, `None` when an input is absent or a custom
    /// algorithm's function isn't set or fails.
    pub fn algorithms(&self) -> pk::Outputs<0> {
        let mut o = pk::Outputs::new();
        o
    }

    /// The number of fields with a ValidityCondition.
    pub const VALIDITY: usize = 0;

    /// Evaluates the ValidityCondition of each of this `/TcsTypes/volt_packet`
    /// packet's fields that has one.
    ///
    /// # Returns
    ///
    /// Whether each holds, `None` when the field or a value the condition reads
    /// is absent.
    pub fn validity(&self) -> pk::Validities<0> {
        let mut v = pk::Validities::new();
        v
    }
}

impl Packet for VoltPacket {
    const NAME: &'static str = "/TcsTypes/volt_packet";
    const MAX_BYTES: usize = 4;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v13 = pk::polynomial(
            pk::int_to_f64(
                r.be(32, "volt_datum")?,
                32,
                IntEncoding::TwosComplement,
            ),
            &[(1e-06, 1)],
        );
        Ok((VoltPacket { volt_datum: v13 }, r.used()))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(
            32,
            pk::f64_to_int(
                pk::polynomial_inverse(self.volt_datum, 0.0, 1e-06),
                32,
                IntEncoding::TwosComplement,
                "volt_datum",
                pk::Rounding::HalfUp,
            )?,
        )?;
        Ok(())
    }
}

impl fmt::Display for VoltPacket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("VoltPacket{")?;
        f.write_str("volt_datum=")?;
        pk::describe_f64(self.volt_datum, f)?;
        f.write_char('}')
    }
}

/// Sequence container `/TcsTypes/ampere_packet`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AmperePacket {
    /// `/TcsTypes/ampere_datum` (/TcsTypes/ampere)
    pub ampere_datum: f64,
}

impl AmperePacket {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsTypes/ampere_packet` packet's values.
    /// Alarms that depend on earlier samples count only this one (see
    /// `monitor`). Each value with an alarm, a field or a member or element of
    /// one, gives one: a value in no array always one, with no level when it is
    /// absent; an array's elements one each for those decoded, none when the
    /// array is absent. A value whose parameter's ValidityCondition doesn't
    /// hold has no level, and the monitor neither counts nor records it.
    ///
    /// # Arguments
    ///
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn alarms<const N: usize>(&self, out: &mut pk::Alarms<N>) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// Evaluates the alarms of this `/TcsTypes/ampere_packet` packet's values
    /// like `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m`   - The state of the alarms that depend on earlier samples, which
    ///           the method reads and updates.
    /// * `t`   - This sample's time, in seconds.
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn monitor<const N: usize>(
        &self,
        m: &mut AlarmMonitor,
        t: f64,
        out: &mut pk::Alarms<N>,
    ) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// The number of MathAlgorithms this packet triggers.
    pub const ALGORITHMS: usize = 0;

    /// Evaluates the MathAlgorithms that a `/TcsTypes/ampere_packet` packet
    /// triggers, from this one's values.
    ///
    /// # Returns
    ///
    /// The output of each, `None` when an input is absent or a custom
    /// algorithm's function isn't set or fails.
    pub fn algorithms(&self) -> pk::Outputs<0> {
        let mut o = pk::Outputs::new();
        o
    }

    /// The number of fields with a ValidityCondition.
    pub const VALIDITY: usize = 0;

    /// Evaluates the ValidityCondition of each of this
    /// `/TcsTypes/ampere_packet` packet's fields that has one.
    ///
    /// # Returns
    ///
    /// Whether each holds, `None` when the field or a value the condition reads
    /// is absent.
    pub fn validity(&self) -> pk::Validities<0> {
        let mut v = pk::Validities::new();
        v
    }
}

impl Packet for AmperePacket {
    const NAME: &'static str = "/TcsTypes/ampere_packet";
    const MAX_BYTES: usize = 4;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v14 = pk::polynomial(
            pk::int_to_f64(
                r.be(32, "ampere_datum")?,
                32,
                IntEncoding::TwosComplement,
            ),
            &[(1e-06, 1)],
        );
        Ok((AmperePacket { ampere_datum: v14 }, r.used()))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(
            32,
            pk::f64_to_int(
                pk::polynomial_inverse(self.ampere_datum, 0.0, 1e-06),
                32,
                IntEncoding::TwosComplement,
                "ampere_datum",
                pk::Rounding::HalfUp,
            )?,
        )?;
        Ok(())
    }
}

impl fmt::Display for AmperePacket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AmperePacket{")?;
        f.write_str("ampere_datum=")?;
        pk::describe_f64(self.ampere_datum, f)?;
        f.write_char('}')
    }
}

/// Sequence container `/TcsTypes/watt_packet`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WattPacket {
    /// `/TcsTypes/watt_datum` (/TcsTypes/watt)
    pub watt_datum: f64,
}

impl WattPacket {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsTypes/watt_packet` packet's values.
    /// Alarms that depend on earlier samples count only this one (see
    /// `monitor`). Each value with an alarm, a field or a member or element of
    /// one, gives one: a value in no array always one, with no level when it is
    /// absent; an array's elements one each for those decoded, none when the
    /// array is absent. A value whose parameter's ValidityCondition doesn't
    /// hold has no level, and the monitor neither counts nor records it.
    ///
    /// # Arguments
    ///
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn alarms<const N: usize>(&self, out: &mut pk::Alarms<N>) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// Evaluates the alarms of this `/TcsTypes/watt_packet` packet's values
    /// like `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m`   - The state of the alarms that depend on earlier samples, which
    ///           the method reads and updates.
    /// * `t`   - This sample's time, in seconds.
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn monitor<const N: usize>(
        &self,
        m: &mut AlarmMonitor,
        t: f64,
        out: &mut pk::Alarms<N>,
    ) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// The number of MathAlgorithms this packet triggers.
    pub const ALGORITHMS: usize = 0;

    /// Evaluates the MathAlgorithms that a `/TcsTypes/watt_packet` packet
    /// triggers, from this one's values.
    ///
    /// # Returns
    ///
    /// The output of each, `None` when an input is absent or a custom
    /// algorithm's function isn't set or fails.
    pub fn algorithms(&self) -> pk::Outputs<0> {
        let mut o = pk::Outputs::new();
        o
    }

    /// The number of fields with a ValidityCondition.
    pub const VALIDITY: usize = 0;

    /// Evaluates the ValidityCondition of each of this `/TcsTypes/watt_packet`
    /// packet's fields that has one.
    ///
    /// # Returns
    ///
    /// Whether each holds, `None` when the field or a value the condition reads
    /// is absent.
    pub fn validity(&self) -> pk::Validities<0> {
        let mut v = pk::Validities::new();
        v
    }
}

impl Packet for WattPacket {
    const NAME: &'static str = "/TcsTypes/watt_packet";
    const MAX_BYTES: usize = 4;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v15 = pk::polynomial(
            pk::int_to_f64(
                r.be(32, "watt_datum")?,
                32,
                IntEncoding::TwosComplement,
            ),
            &[(0.001, 1)],
        );
        Ok((WattPacket { watt_datum: v15 }, r.used()))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(
            32,
            pk::f64_to_int(
                pk::polynomial_inverse(self.watt_datum, 0.0, 0.001),
                32,
                IntEncoding::TwosComplement,
                "watt_datum",
                pk::Rounding::HalfUp,
            )?,
        )?;
        Ok(())
    }
}

impl fmt::Display for WattPacket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WattPacket{")?;
        f.write_str("watt_datum=")?;
        pk::describe_f64(self.watt_datum, f)?;
        f.write_char('}')
    }
}

/// Sequence container `/TcsTypes/metre_packet`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MetrePacket {
    /// `/TcsTypes/metre_datum` (/TcsTypes/metre)
    pub metre_datum: f64,
}

impl MetrePacket {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsTypes/metre_packet` packet's values.
    /// Alarms that depend on earlier samples count only this one (see
    /// `monitor`). Each value with an alarm, a field or a member or element of
    /// one, gives one: a value in no array always one, with no level when it is
    /// absent; an array's elements one each for those decoded, none when the
    /// array is absent. A value whose parameter's ValidityCondition doesn't
    /// hold has no level, and the monitor neither counts nor records it.
    ///
    /// # Arguments
    ///
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn alarms<const N: usize>(&self, out: &mut pk::Alarms<N>) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// Evaluates the alarms of this `/TcsTypes/metre_packet` packet's values
    /// like `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m`   - The state of the alarms that depend on earlier samples, which
    ///           the method reads and updates.
    /// * `t`   - This sample's time, in seconds.
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn monitor<const N: usize>(
        &self,
        m: &mut AlarmMonitor,
        t: f64,
        out: &mut pk::Alarms<N>,
    ) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// The number of MathAlgorithms this packet triggers.
    pub const ALGORITHMS: usize = 0;

    /// Evaluates the MathAlgorithms that a `/TcsTypes/metre_packet` packet
    /// triggers, from this one's values.
    ///
    /// # Returns
    ///
    /// The output of each, `None` when an input is absent or a custom
    /// algorithm's function isn't set or fails.
    pub fn algorithms(&self) -> pk::Outputs<0> {
        let mut o = pk::Outputs::new();
        o
    }

    /// The number of fields with a ValidityCondition.
    pub const VALIDITY: usize = 0;

    /// Evaluates the ValidityCondition of each of this `/TcsTypes/metre_packet`
    /// packet's fields that has one.
    ///
    /// # Returns
    ///
    /// Whether each holds, `None` when the field or a value the condition reads
    /// is absent.
    pub fn validity(&self) -> pk::Validities<0> {
        let mut v = pk::Validities::new();
        v
    }
}

impl Packet for MetrePacket {
    const NAME: &'static str = "/TcsTypes/metre_packet";
    const MAX_BYTES: usize = 4;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v16 = pk::polynomial(
            pk::int_to_f64(
                r.be(32, "metre_datum")?,
                32,
                IntEncoding::TwosComplement,
            ),
            &[(0.001, 1)],
        );
        Ok((MetrePacket { metre_datum: v16 }, r.used()))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(
            32,
            pk::f64_to_int(
                pk::polynomial_inverse(self.metre_datum, 0.0, 0.001),
                32,
                IntEncoding::TwosComplement,
                "metre_datum",
                pk::Rounding::HalfUp,
            )?,
        )?;
        Ok(())
    }
}

impl fmt::Display for MetrePacket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MetrePacket{")?;
        f.write_str("metre_datum=")?;
        pk::describe_f64(self.metre_datum, f)?;
        f.write_char('}')
    }
}

/// Sequence container `/TcsTypes/metre_per_second_packet`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MetrePerSecondPacket {
    /// `/TcsTypes/metre_per_second_datum` (/TcsTypes/metre_per_second)
    pub metre_per_second_datum: f64,
}

impl MetrePerSecondPacket {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsTypes/metre_per_second_packet`
    /// packet's values. Alarms that depend on earlier samples count only this
    /// one (see `monitor`). Each value with an alarm, a field or a member or
    /// element of one, gives one: a value in no array always one, with no level
    /// when it is absent; an array's elements one each for those decoded, none
    /// when the array is absent. A value whose parameter's ValidityCondition
    /// doesn't hold has no level, and the monitor neither counts nor records
    /// it.
    ///
    /// # Arguments
    ///
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn alarms<const N: usize>(&self, out: &mut pk::Alarms<N>) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// Evaluates the alarms of this `/TcsTypes/metre_per_second_packet`
    /// packet's values like `alarms()`, counting the earlier samples for change
    /// ranges, minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m`   - The state of the alarms that depend on earlier samples, which
    ///           the method reads and updates.
    /// * `t`   - This sample's time, in seconds.
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn monitor<const N: usize>(
        &self,
        m: &mut AlarmMonitor,
        t: f64,
        out: &mut pk::Alarms<N>,
    ) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// The number of MathAlgorithms this packet triggers.
    pub const ALGORITHMS: usize = 0;

    /// Evaluates the MathAlgorithms that a `/TcsTypes/metre_per_second_packet`
    /// packet triggers, from this one's values.
    ///
    /// # Returns
    ///
    /// The output of each, `None` when an input is absent or a custom
    /// algorithm's function isn't set or fails.
    pub fn algorithms(&self) -> pk::Outputs<0> {
        let mut o = pk::Outputs::new();
        o
    }

    /// The number of fields with a ValidityCondition.
    pub const VALIDITY: usize = 0;

    /// Evaluates the ValidityCondition of each of this
    /// `/TcsTypes/metre_per_second_packet` packet's fields that has one.
    ///
    /// # Returns
    ///
    /// Whether each holds, `None` when the field or a value the condition reads
    /// is absent.
    pub fn validity(&self) -> pk::Validities<0> {
        let mut v = pk::Validities::new();
        v
    }
}

impl Packet for MetrePerSecondPacket {
    const NAME: &'static str = "/TcsTypes/metre_per_second_packet";
    const MAX_BYTES: usize = 4;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v17 = pk::polynomial(
            pk::int_to_f64(
                r.be(32, "metre_per_second_datum")?,
                32,
                IntEncoding::TwosComplement,
            ),
            &[(1e-06, 1)],
        );
        Ok((
            MetrePerSecondPacket {
                metre_per_second_datum: v17,
            },
            r.used(),
        ))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(
            32,
            pk::f64_to_int(
                pk::polynomial_inverse(self.metre_per_second_datum, 0.0, 1e-06),
                32,
                IntEncoding::TwosComplement,
                "metre_per_second_datum",
                pk::Rounding::HalfUp,
            )?,
        )?;
        Ok(())
    }
}

impl fmt::Display for MetrePerSecondPacket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MetrePerSecondPacket{")?;
        f.write_str("metre_per_second_datum=")?;
        pk::describe_f64(self.metre_per_second_datum, f)?;
        f.write_char('}')
    }
}

/// Sequence container `/TcsTypes/newton_packet`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct NewtonPacket {
    /// `/TcsTypes/newton_datum` (/TcsTypes/newton)
    pub newton_datum: f64,
}

impl NewtonPacket {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsTypes/newton_packet` packet's values.
    /// Alarms that depend on earlier samples count only this one (see
    /// `monitor`). Each value with an alarm, a field or a member or element of
    /// one, gives one: a value in no array always one, with no level when it is
    /// absent; an array's elements one each for those decoded, none when the
    /// array is absent. A value whose parameter's ValidityCondition doesn't
    /// hold has no level, and the monitor neither counts nor records it.
    ///
    /// # Arguments
    ///
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn alarms<const N: usize>(&self, out: &mut pk::Alarms<N>) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// Evaluates the alarms of this `/TcsTypes/newton_packet` packet's values
    /// like `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m`   - The state of the alarms that depend on earlier samples, which
    ///           the method reads and updates.
    /// * `t`   - This sample's time, in seconds.
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn monitor<const N: usize>(
        &self,
        m: &mut AlarmMonitor,
        t: f64,
        out: &mut pk::Alarms<N>,
    ) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// The number of MathAlgorithms this packet triggers.
    pub const ALGORITHMS: usize = 0;

    /// Evaluates the MathAlgorithms that a `/TcsTypes/newton_packet` packet
    /// triggers, from this one's values.
    ///
    /// # Returns
    ///
    /// The output of each, `None` when an input is absent or a custom
    /// algorithm's function isn't set or fails.
    pub fn algorithms(&self) -> pk::Outputs<0> {
        let mut o = pk::Outputs::new();
        o
    }

    /// The number of fields with a ValidityCondition.
    pub const VALIDITY: usize = 0;

    /// Evaluates the ValidityCondition of each of this
    /// `/TcsTypes/newton_packet` packet's fields that has one.
    ///
    /// # Returns
    ///
    /// Whether each holds, `None` when the field or a value the condition reads
    /// is absent.
    pub fn validity(&self) -> pk::Validities<0> {
        let mut v = pk::Validities::new();
        v
    }
}

impl Packet for NewtonPacket {
    const NAME: &'static str = "/TcsTypes/newton_packet";
    const MAX_BYTES: usize = 4;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v18 = pk::polynomial(
            pk::int_to_f64(
                r.be(32, "newton_datum")?,
                32,
                IntEncoding::TwosComplement,
            ),
            &[(0.001, 1)],
        );
        Ok((NewtonPacket { newton_datum: v18 }, r.used()))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(
            32,
            pk::f64_to_int(
                pk::polynomial_inverse(self.newton_datum, 0.0, 0.001),
                32,
                IntEncoding::TwosComplement,
                "newton_datum",
                pk::Rounding::HalfUp,
            )?,
        )?;
        Ok(())
    }
}

impl fmt::Display for NewtonPacket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NewtonPacket{")?;
        f.write_str("newton_datum=")?;
        pk::describe_f64(self.newton_datum, f)?;
        f.write_char('}')
    }
}

/// Sequence container `/TcsTypes/kilogram_per_second_packet`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct KilogramPerSecondPacket {
    /// `/TcsTypes/kilogram_per_second_datum` (/TcsTypes/kilogram_per_second)
    pub kilogram_per_second_datum: f64,
}

impl KilogramPerSecondPacket {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsTypes/kilogram_per_second_packet`
    /// packet's values. Alarms that depend on earlier samples count only this
    /// one (see `monitor`). Each value with an alarm, a field or a member or
    /// element of one, gives one: a value in no array always one, with no level
    /// when it is absent; an array's elements one each for those decoded, none
    /// when the array is absent. A value whose parameter's ValidityCondition
    /// doesn't hold has no level, and the monitor neither counts nor records
    /// it.
    ///
    /// # Arguments
    ///
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn alarms<const N: usize>(&self, out: &mut pk::Alarms<N>) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// Evaluates the alarms of this `/TcsTypes/kilogram_per_second_packet`
    /// packet's values like `alarms()`, counting the earlier samples for change
    /// ranges, minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m`   - The state of the alarms that depend on earlier samples, which
    ///           the method reads and updates.
    /// * `t`   - This sample's time, in seconds.
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn monitor<const N: usize>(
        &self,
        m: &mut AlarmMonitor,
        t: f64,
        out: &mut pk::Alarms<N>,
    ) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// The number of MathAlgorithms this packet triggers.
    pub const ALGORITHMS: usize = 0;

    /// Evaluates the MathAlgorithms that a
    /// `/TcsTypes/kilogram_per_second_packet` packet triggers, from this one's
    /// values.
    ///
    /// # Returns
    ///
    /// The output of each, `None` when an input is absent or a custom
    /// algorithm's function isn't set or fails.
    pub fn algorithms(&self) -> pk::Outputs<0> {
        let mut o = pk::Outputs::new();
        o
    }

    /// The number of fields with a ValidityCondition.
    pub const VALIDITY: usize = 0;

    /// Evaluates the ValidityCondition of each of this
    /// `/TcsTypes/kilogram_per_second_packet` packet's fields that has one.
    ///
    /// # Returns
    ///
    /// Whether each holds, `None` when the field or a value the condition reads
    /// is absent.
    pub fn validity(&self) -> pk::Validities<0> {
        let mut v = pk::Validities::new();
        v
    }
}

impl Packet for KilogramPerSecondPacket {
    const NAME: &'static str = "/TcsTypes/kilogram_per_second_packet";
    const MAX_BYTES: usize = 4;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v19 = pk::polynomial(
            pk::int_to_f64(
                r.be(32, "kilogram_per_second_datum")?,
                32,
                IntEncoding::TwosComplement,
            ),
            &[(1e-06, 1)],
        );
        Ok((
            KilogramPerSecondPacket {
                kilogram_per_second_datum: v19,
            },
            r.used(),
        ))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(
            32,
            pk::f64_to_int(
                pk::polynomial_inverse(
                    self.kilogram_per_second_datum,
                    0.0,
                    1e-06,
                ),
                32,
                IntEncoding::TwosComplement,
                "kilogram_per_second_datum",
                pk::Rounding::HalfUp,
            )?,
        )?;
        Ok(())
    }
}

impl fmt::Display for KilogramPerSecondPacket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("KilogramPerSecondPacket{")?;
        f.write_str("kilogram_per_second_datum=")?;
        pk::describe_f64(self.kilogram_per_second_datum, f)?;
        f.write_char('}')
    }
}

/// Sequence container `/TcsTypes/ratio_packet`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RatioPacket {
    /// `/TcsTypes/ratio_datum` (/TcsTypes/ratio)
    pub ratio_datum: f64,
}

impl RatioPacket {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsTypes/ratio_packet` packet's values.
    /// Alarms that depend on earlier samples count only this one (see
    /// `monitor`). Each value with an alarm, a field or a member or element of
    /// one, gives one: a value in no array always one, with no level when it is
    /// absent; an array's elements one each for those decoded, none when the
    /// array is absent. A value whose parameter's ValidityCondition doesn't
    /// hold has no level, and the monitor neither counts nor records it.
    ///
    /// # Arguments
    ///
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn alarms<const N: usize>(&self, out: &mut pk::Alarms<N>) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// Evaluates the alarms of this `/TcsTypes/ratio_packet` packet's values
    /// like `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m`   - The state of the alarms that depend on earlier samples, which
    ///           the method reads and updates.
    /// * `t`   - This sample's time, in seconds.
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn monitor<const N: usize>(
        &self,
        m: &mut AlarmMonitor,
        t: f64,
        out: &mut pk::Alarms<N>,
    ) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// The number of MathAlgorithms this packet triggers.
    pub const ALGORITHMS: usize = 0;

    /// Evaluates the MathAlgorithms that a `/TcsTypes/ratio_packet` packet
    /// triggers, from this one's values.
    ///
    /// # Returns
    ///
    /// The output of each, `None` when an input is absent or a custom
    /// algorithm's function isn't set or fails.
    pub fn algorithms(&self) -> pk::Outputs<0> {
        let mut o = pk::Outputs::new();
        o
    }

    /// The number of fields with a ValidityCondition.
    pub const VALIDITY: usize = 0;

    /// Evaluates the ValidityCondition of each of this `/TcsTypes/ratio_packet`
    /// packet's fields that has one.
    ///
    /// # Returns
    ///
    /// Whether each holds, `None` when the field or a value the condition reads
    /// is absent.
    pub fn validity(&self) -> pk::Validities<0> {
        let mut v = pk::Validities::new();
        v
    }
}

impl Packet for RatioPacket {
    const NAME: &'static str = "/TcsTypes/ratio_packet";
    const MAX_BYTES: usize = 4;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v20 = pk::polynomial(
            pk::int_to_f64(
                r.be(32, "ratio_datum")?,
                32,
                IntEncoding::TwosComplement,
            ),
            &[(1e-06, 1)],
        );
        Ok((RatioPacket { ratio_datum: v20 }, r.used()))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(
            32,
            pk::f64_to_int(
                pk::polynomial_inverse(self.ratio_datum, 0.0, 1e-06),
                32,
                IntEncoding::TwosComplement,
                "ratio_datum",
                pk::Rounding::HalfUp,
            )?,
        )?;
        Ok(())
    }
}

impl fmt::Display for RatioPacket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RatioPacket{")?;
        f.write_str("ratio_datum=")?;
        pk::describe_f64(self.ratio_datum, f)?;
        f.write_char('}')
    }
}

/// Sequence container `/TcsTypes/string_packet`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StringPacket {
    /// `/TcsTypes/string_datum` (/TcsTypes/string)
    pub string_datum: pk::FixedString<4096>,
}

impl StringPacket {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsTypes/string_packet` packet's values.
    /// Alarms that depend on earlier samples count only this one (see
    /// `monitor`). Each value with an alarm, a field or a member or element of
    /// one, gives one: a value in no array always one, with no level when it is
    /// absent; an array's elements one each for those decoded, none when the
    /// array is absent. A value whose parameter's ValidityCondition doesn't
    /// hold has no level, and the monitor neither counts nor records it.
    ///
    /// # Arguments
    ///
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn alarms<const N: usize>(&self, out: &mut pk::Alarms<N>) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// Evaluates the alarms of this `/TcsTypes/string_packet` packet's values
    /// like `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m`   - The state of the alarms that depend on earlier samples, which
    ///           the method reads and updates.
    /// * `t`   - This sample's time, in seconds.
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn monitor<const N: usize>(
        &self,
        m: &mut AlarmMonitor,
        t: f64,
        out: &mut pk::Alarms<N>,
    ) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// The number of MathAlgorithms this packet triggers.
    pub const ALGORITHMS: usize = 0;

    /// Evaluates the MathAlgorithms that a `/TcsTypes/string_packet` packet
    /// triggers, from this one's values.
    ///
    /// # Returns
    ///
    /// The output of each, `None` when an input is absent or a custom
    /// algorithm's function isn't set or fails.
    pub fn algorithms(&self) -> pk::Outputs<0> {
        let mut o = pk::Outputs::new();
        o
    }

    /// The number of fields with a ValidityCondition.
    pub const VALIDITY: usize = 0;

    /// Evaluates the ValidityCondition of each of this
    /// `/TcsTypes/string_packet` packet's fields that has one.
    ///
    /// # Returns
    ///
    /// Whether each holds, `None` when the field or a value the condition reads
    /// is absent.
    pub fn validity(&self) -> pk::Validities<0> {
        let mut v = pk::Validities::new();
        v
    }
}

impl Packet for StringPacket {
    const NAME: &'static str = "/TcsTypes/string_packet";
    const MAX_BYTES: usize = 4100;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v21 = pk::read_fixed_string::<4096, 4100>(
            &mut r,
            &StringSpec {
                fixed_bits: None,
                max_bits: 32800,
                terminator: None,
                size_tag_bits: 32,
                charset: pk::Charset::Utf8,
            },
            "string_datum",
        )?;
        Ok((StringPacket { string_datum: v21 }, r.used()))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        pk::write_string(
            w,
            &StringSpec {
                fixed_bits: None,
                max_bits: 32800,
                terminator: None,
                size_tag_bits: 32,
                charset: pk::Charset::Utf8,
            },
            &self.string_datum,
            "string_datum",
        )?;
        Ok(())
    }
}

impl fmt::Display for StringPacket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StringPacket{")?;
        f.write_str("string_datum=")?;
        pk::describe_str(&self.string_datum, f)?;
        f.write_char('}')
    }
}

/// Sequence container `/TcsTypes/bytes_packet`.
///
/// `bytes_length` gives the size of `bytes_datum`: computed from its length
/// when encoding.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BytesPacket {
    /// `/TcsTypes/bytes_datum` (/TcsTypes/bytes)
    pub bytes_datum: pk::FixedBytes<4096>,
}

impl BytesPacket {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsTypes/bytes_packet` packet's values.
    /// Alarms that depend on earlier samples count only this one (see
    /// `monitor`). Each value with an alarm, a field or a member or element of
    /// one, gives one: a value in no array always one, with no level when it is
    /// absent; an array's elements one each for those decoded, none when the
    /// array is absent. A value whose parameter's ValidityCondition doesn't
    /// hold has no level, and the monitor neither counts nor records it.
    ///
    /// # Arguments
    ///
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn alarms<const N: usize>(&self, out: &mut pk::Alarms<N>) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// Evaluates the alarms of this `/TcsTypes/bytes_packet` packet's values
    /// like `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m`   - The state of the alarms that depend on earlier samples, which
    ///           the method reads and updates.
    /// * `t`   - This sample's time, in seconds.
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn monitor<const N: usize>(
        &self,
        m: &mut AlarmMonitor,
        t: f64,
        out: &mut pk::Alarms<N>,
    ) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// The number of MathAlgorithms this packet triggers.
    pub const ALGORITHMS: usize = 0;

    /// Evaluates the MathAlgorithms that a `/TcsTypes/bytes_packet` packet
    /// triggers, from this one's values.
    ///
    /// # Returns
    ///
    /// The output of each, `None` when an input is absent or a custom
    /// algorithm's function isn't set or fails.
    pub fn algorithms(&self) -> pk::Outputs<0> {
        let mut o = pk::Outputs::new();
        o
    }

    /// The number of fields with a ValidityCondition.
    pub const VALIDITY: usize = 0;

    /// Evaluates the ValidityCondition of each of this `/TcsTypes/bytes_packet`
    /// packet's fields that has one.
    ///
    /// # Returns
    ///
    /// Whether each holds, `None` when the field or a value the condition reads
    /// is absent.
    pub fn validity(&self) -> pk::Validities<0> {
        let mut v = pk::Validities::new();
        v
    }
}

impl Packet for BytesPacket {
    const NAME: &'static str = "/TcsTypes/bytes_packet";
    const MAX_BYTES: usize = 4100;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v22 = {
            let v = r.be(32, "bytes_length")? as u32;
            if !(v as i128 <= 4096i128) {
                return Err(PacketError::OutOfRange {
                    field: "bytes_length",
                });
            }
            v
        };
        let v23 = r.fixed_bytes::<4096>(
            pk::dynamic_size(v22 as f64, 8.0, 0.0, 8, 4096, "bytes_datum")?,
            "bytes_datum",
        )?;
        Ok((BytesPacket { bytes_datum: v23 }, r.used()))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        let d22 = u32::try_from(pk::size_source(
            self.bytes_datum.len(),
            8.0,
            0.0,
            8,
            1,
            "bytes_datum",
        )?)
        .map_err(|_| PacketError::OutOfRange {
            field: "bytes_length",
        })?;
        w.be(32, pk::from_unsigned(d22 as u64, 32, "bytes_length")?)?;
        {
            let n =
                pk::dynamic_size(d22 as f64, 8.0, 0.0, 8, 4096, "bytes_datum")?;
            if self.bytes_datum.len() != n {
                return Err(PacketError::BadSize {
                    field: "bytes_datum",
                });
            }
            w.bytes(&self.bytes_datum)?;
        }
        Ok(())
    }
}

impl fmt::Display for BytesPacket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BytesPacket{")?;
        f.write_str("bytes_datum=")?;
        pk::describe_bytes(&self.bytes_datum, f)?;
        f.write_char('}')
    }
}

// Every type here can be sent to another thread and shared between threads.
const _: () = {
    tcsxtce::assert_send_sync::<AlarmMonitor>();
    tcsxtce::assert_send_sync::<U8Packet>();
    tcsxtce::assert_send_sync::<U16Packet>();
    tcsxtce::assert_send_sync::<U32Packet>();
    tcsxtce::assert_send_sync::<U64Packet>();
    tcsxtce::assert_send_sync::<I8Packet>();
    tcsxtce::assert_send_sync::<I16Packet>();
    tcsxtce::assert_send_sync::<I32Packet>();
    tcsxtce::assert_send_sync::<I64Packet>();
    tcsxtce::assert_send_sync::<BooleanPacket>();
    tcsxtce::assert_send_sync::<F32Packet>();
    tcsxtce::assert_send_sync::<F64Packet>();
    tcsxtce::assert_send_sync::<KelvinPacket>();
    tcsxtce::assert_send_sync::<VoltPacket>();
    tcsxtce::assert_send_sync::<AmperePacket>();
    tcsxtce::assert_send_sync::<WattPacket>();
    tcsxtce::assert_send_sync::<MetrePacket>();
    tcsxtce::assert_send_sync::<MetrePerSecondPacket>();
    tcsxtce::assert_send_sync::<NewtonPacket>();
    tcsxtce::assert_send_sync::<KilogramPerSecondPacket>();
    tcsxtce::assert_send_sync::<RatioPacket>();
    tcsxtce::assert_send_sync::<StringPacket>();
    tcsxtce::assert_send_sync::<BytesPacket>();
};

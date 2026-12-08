// @generated automatically by tcs-xtce from tcsprotocol/xtce/fixed.xtce
// (SpaceSystem 'TcsFixed').
// Any changes made to this file will be lost when it is regenerated;
// change the XTCE document instead and rerun `tcs-xtce`.
// tcs-xtce: https://github.com/vomlehn/tcs-xtce
// Runtime crate: https://crates.io/crates/tcsxtce
// Open XTCE issues resolved with --resolve-open=unlisted-enum:accept
//! Packet codecs for the `TcsFixed` mission.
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

/// Enumeration `/TcsFixed/StatusType`; holds the raw value, which only
/// `--resolve-open unlisted-enum:accept` lets be one no label lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct StatusType(pub i64);

impl StatusType {
    pub const SUCCESS: Self = Self(0);
    pub const FAILURE: Self = Self(1);
    pub const INVALID_COMMAND: Self = Self(2);
    pub const INVALID_PARAMETER: Self = Self(3);
    pub const NOT_ARMED: Self = Self(4);
    pub const NOT_FOUND: Self = Self(5);
    pub const STALE: Self = Self(9);
    pub const UNMATCHED: Self = Self(10);

    /// Names this value of enumeration `/TcsFixed/StatusType`.
    ///
    /// # Returns
    ///
    /// The value's label, or `None` if the enumeration doesn't list it.
    pub fn label(self) -> Option<&'static str> {
        match self.0 {
            0 => Some("Success"),
            1 => Some("Failure"),
            2 => Some("InvalidCommand"),
            3 => Some("InvalidParameter"),
            4 => Some("NotArmed"),
            5 => Some("NotFound"),
            9 => Some("Stale"),
            10 => Some("Unmatched"),
            _ => None,
        }
    }
}

impl fmt::Display for StatusType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.label() {
            Some(l) => f.write_str(l),
            None => write!(f, "{}", self.0),
        }
    }
}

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

/// Sequence container `/TcsFixed/RestartArmAnswer`.
///
/// Fixed by its inheritance: `Opcode` = 2.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RestartArmAnswer {
    /// `/TcsFixed/Sequence` (/TcsFixed/U32Type)
    pub sequence: u32,
    /// `/TcsFixed/Status` (/TcsFixed/StatusType)
    pub status: StatusType,
    /// `/TcsFixed/Timestamp` (/TcsFixed/U64Type)
    pub timestamp: u64,
}

impl RestartArmAnswer {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsFixed/RestartArmAnswer` packet's
    /// values. Alarms that depend on earlier samples count only this one (see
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

    /// Evaluates the alarms of this `/TcsFixed/RestartArmAnswer` packet's
    /// values like `alarms()`, counting the earlier samples for change ranges,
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

    /// Evaluates the MathAlgorithms that a `/TcsFixed/RestartArmAnswer` packet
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
    /// `/TcsFixed/RestartArmAnswer` packet's fields that has one.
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

impl Packet for RestartArmAnswer {
    const NAME: &'static str = "/TcsFixed/RestartArmAnswer";
    const MAX_BYTES: usize = 14;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v1 = r.be(8, "Opcode")? as u8;
        let v2 = r.be(32, "Sequence")? as u32;
        let v3 = StatusType(r.be(8, "Status")? as i64);
        let v4 = r.be(64, "Timestamp")? as u64;
        if !((v1 as i128) == 2) {
            return Err(PacketError::Mismatch {
                container: "/TcsFixed/RestartArmAnswer",
                criterion: "/TcsFixed/Opcode == 2",
            });
        }
        Ok((
            RestartArmAnswer {
                sequence: v2,
                status: v3,
                timestamp: v4,
            },
            r.used(),
        ))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(8, pk::from_unsigned(2 as u64, 8, "Opcode")?)?;
        w.be(32, pk::from_unsigned(self.sequence as u64, 32, "Sequence")?)?;
        w.be(
            8,
            pk::from_signed(self.status.0, 8, IntEncoding::Unsigned, "Status")?,
        )?;
        w.be(
            64,
            pk::from_unsigned(self.timestamp as u64, 64, "Timestamp")?,
        )?;
        Ok(())
    }
}

impl fmt::Display for RestartArmAnswer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RestartArmAnswer{")?;
        f.write_str("sequence=")?;
        write!(f, "{}", self.sequence)?;
        f.write_str(", status=")?;
        write!(f, "{}", self.status)?;
        f.write_str(", timestamp=")?;
        write!(f, "{}", self.timestamp)?;
        f.write_char('}')
    }
}

/// Sequence container `/TcsFixed/RestartAnswer`.
///
/// Fixed by its inheritance: `Opcode` = 3.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RestartAnswer {
    /// `/TcsFixed/Sequence` (/TcsFixed/U32Type)
    pub sequence: u32,
    /// `/TcsFixed/Status` (/TcsFixed/StatusType)
    pub status: StatusType,
    /// `/TcsFixed/Timestamp` (/TcsFixed/U64Type)
    pub timestamp: u64,
}

impl RestartAnswer {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsFixed/RestartAnswer` packet's values.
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

    /// Evaluates the alarms of this `/TcsFixed/RestartAnswer` packet's values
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

    /// Evaluates the MathAlgorithms that a `/TcsFixed/RestartAnswer` packet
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
    /// `/TcsFixed/RestartAnswer` packet's fields that has one.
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

impl Packet for RestartAnswer {
    const NAME: &'static str = "/TcsFixed/RestartAnswer";
    const MAX_BYTES: usize = 14;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v1 = r.be(8, "Opcode")? as u8;
        let v2 = r.be(32, "Sequence")? as u32;
        let v3 = StatusType(r.be(8, "Status")? as i64);
        let v4 = r.be(64, "Timestamp")? as u64;
        if !((v1 as i128) == 3) {
            return Err(PacketError::Mismatch {
                container: "/TcsFixed/RestartAnswer",
                criterion: "/TcsFixed/Opcode == 3",
            });
        }
        Ok((
            RestartAnswer {
                sequence: v2,
                status: v3,
                timestamp: v4,
            },
            r.used(),
        ))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(8, pk::from_unsigned(3 as u64, 8, "Opcode")?)?;
        w.be(32, pk::from_unsigned(self.sequence as u64, 32, "Sequence")?)?;
        w.be(
            8,
            pk::from_signed(self.status.0, 8, IntEncoding::Unsigned, "Status")?,
        )?;
        w.be(
            64,
            pk::from_unsigned(self.timestamp as u64, 64, "Timestamp")?,
        )?;
        Ok(())
    }
}

impl fmt::Display for RestartAnswer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RestartAnswer{")?;
        f.write_str("sequence=")?;
        write!(f, "{}", self.sequence)?;
        f.write_str(", status=")?;
        write!(f, "{}", self.status)?;
        f.write_str(", timestamp=")?;
        write!(f, "{}", self.timestamp)?;
        f.write_char('}')
    }
}

/// Sequence container `/TcsFixed/ConnectAnswer`.
///
/// Fixed by its inheritance: `Opcode` = 4.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ConnectAnswer {
    /// `/TcsFixed/Sequence` (/TcsFixed/U32Type)
    pub sequence: u32,
    /// `/TcsFixed/Status` (/TcsFixed/StatusType)
    pub status: StatusType,
    /// `/TcsFixed/Timestamp` (/TcsFixed/U64Type)
    pub timestamp: u64,
    /// `/TcsFixed/Running` (/TcsFixed/ChecksumType)
    pub running: pk::FixedBytes<16>,
    /// `/TcsFixed/Major` (/TcsFixed/U8Type)
    pub major: u8,
    /// `/TcsFixed/Minor` (/TcsFixed/U8Type)
    pub minor: u8,
    /// `/TcsFixed/Patch` (/TcsFixed/U8Type)
    pub patch: u8,
    /// `/TcsFixed/NewestTaken` (/TcsFixed/U32Type)
    pub newest_taken: u32,
}

impl ConnectAnswer {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsFixed/ConnectAnswer` packet's values.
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

    /// Evaluates the alarms of this `/TcsFixed/ConnectAnswer` packet's values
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

    /// Evaluates the MathAlgorithms that a `/TcsFixed/ConnectAnswer` packet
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
    /// `/TcsFixed/ConnectAnswer` packet's fields that has one.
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

impl Packet for ConnectAnswer {
    const NAME: &'static str = "/TcsFixed/ConnectAnswer";
    const MAX_BYTES: usize = 37;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v1 = r.be(8, "Opcode")? as u8;
        let v2 = r.be(32, "Sequence")? as u32;
        let v3 = StatusType(r.be(8, "Status")? as i64);
        let v4 = r.be(64, "Timestamp")? as u64;
        if !((v1 as i128) == 4) {
            return Err(PacketError::Mismatch {
                container: "/TcsFixed/ConnectAnswer",
                criterion: "/TcsFixed/Opcode == 4",
            });
        }
        let v5 = r.fixed_bytes::<16>(16, "Running")?;
        let v6 = r.be(8, "Major")? as u8;
        let v7 = r.be(8, "Minor")? as u8;
        let v8 = r.be(8, "Patch")? as u8;
        let v9 = r.be(32, "NewestTaken")? as u32;
        Ok((
            ConnectAnswer {
                sequence: v2,
                status: v3,
                timestamp: v4,
                running: v5,
                major: v6,
                minor: v7,
                patch: v8,
                newest_taken: v9,
            },
            r.used(),
        ))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(8, pk::from_unsigned(4 as u64, 8, "Opcode")?)?;
        w.be(32, pk::from_unsigned(self.sequence as u64, 32, "Sequence")?)?;
        w.be(
            8,
            pk::from_signed(self.status.0, 8, IntEncoding::Unsigned, "Status")?,
        )?;
        w.be(
            64,
            pk::from_unsigned(self.timestamp as u64, 64, "Timestamp")?,
        )?;
        pk::write_binary(w, &self.running, 16, "Running")?;
        w.be(8, pk::from_unsigned(self.major as u64, 8, "Major")?)?;
        w.be(8, pk::from_unsigned(self.minor as u64, 8, "Minor")?)?;
        w.be(8, pk::from_unsigned(self.patch as u64, 8, "Patch")?)?;
        w.be(
            32,
            pk::from_unsigned(self.newest_taken as u64, 32, "NewestTaken")?,
        )?;
        Ok(())
    }
}

impl fmt::Display for ConnectAnswer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ConnectAnswer{")?;
        f.write_str("sequence=")?;
        write!(f, "{}", self.sequence)?;
        f.write_str(", status=")?;
        write!(f, "{}", self.status)?;
        f.write_str(", timestamp=")?;
        write!(f, "{}", self.timestamp)?;
        f.write_str(", running=")?;
        pk::describe_bytes(&self.running, f)?;
        f.write_str(", major=")?;
        write!(f, "{}", self.major)?;
        f.write_str(", minor=")?;
        write!(f, "{}", self.minor)?;
        f.write_str(", patch=")?;
        write!(f, "{}", self.patch)?;
        f.write_str(", newest_taken=")?;
        write!(f, "{}", self.newest_taken)?;
        f.write_char('}')
    }
}

/// Meta-command `/TcsFixed/RestartArm`.
///
/// Fixed by its inheritance: `Opcode` = 2.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RestartArm {
    /// `/TcsFixed/FixedCommand#Sequence` (/TcsFixed/U32Arg)
    pub sequence: u32,
    /// `/TcsFixed/RestartArm#ArmKey` (/TcsFixed/U64Arg)
    pub arm_key: u64,
    /// `/TcsFixed/RestartArm#Target` (/TcsFixed/ChecksumArg)
    pub target: pk::FixedBytes<16>,
}

impl RestartArm {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsFixed/RestartArm` packet's values.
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

    /// Evaluates the alarms of this `/TcsFixed/RestartArm` packet's values like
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

    /// Evaluates the MathAlgorithms that a `/TcsFixed/RestartArm` packet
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

    /// Evaluates the ValidityCondition of each of this `/TcsFixed/RestartArm`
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

impl Packet for RestartArm {
    const NAME: &'static str = "/TcsFixed/RestartArm";
    const MAX_BYTES: usize = 29;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v10 = r.be(8, "Opcode")? as u8;
        let v11 = r.be(32, "Sequence")? as u32;
        if !((v10 as i128) == 2) {
            return Err(PacketError::Mismatch {
                container: "/TcsFixed/RestartArm",
                criterion: "Opcode = 2",
            });
        }
        let v12 = r.be(64, "ArmKey")? as u64;
        let v13 = r.fixed_bytes::<16>(16, "Target")?;
        Ok((
            RestartArm {
                sequence: v11,
                arm_key: v12,
                target: v13,
            },
            r.used(),
        ))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(8, pk::from_unsigned(2 as u64, 8, "Opcode")?)?;
        w.be(32, pk::from_unsigned(self.sequence as u64, 32, "Sequence")?)?;
        w.be(64, pk::from_unsigned(self.arm_key as u64, 64, "ArmKey")?)?;
        pk::write_binary(w, &self.target, 16, "Target")?;
        Ok(())
    }
}

impl fmt::Display for RestartArm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RestartArm{")?;
        f.write_str("sequence=")?;
        write!(f, "{}", self.sequence)?;
        f.write_str(", arm_key=")?;
        write!(f, "{}", self.arm_key)?;
        f.write_str(", target=")?;
        pk::describe_bytes(&self.target, f)?;
        f.write_char('}')
    }
}

/// Meta-command `/TcsFixed/Restart`.
///
/// Fixed by its inheritance: `Opcode` = 3.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Restart {
    /// `/TcsFixed/FixedCommand#Sequence` (/TcsFixed/U32Arg)
    pub sequence: u32,
    /// `/TcsFixed/Restart#ArmKey` (/TcsFixed/U64Arg)
    pub arm_key: u64,
    /// `/TcsFixed/Restart#Target` (/TcsFixed/ChecksumArg)
    pub target: pk::FixedBytes<16>,
}

impl Restart {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsFixed/Restart` packet's values. Alarms
    /// that depend on earlier samples count only this one (see `monitor`). Each
    /// value with an alarm, a field or a member or element of one, gives one: a
    /// value in no array always one, with no level when it is absent; an
    /// array's elements one each for those decoded, none when the array is
    /// absent. A value whose parameter's ValidityCondition doesn't hold has no
    /// level, and the monitor neither counts nor records it.
    ///
    /// # Arguments
    ///
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn alarms<const N: usize>(&self, out: &mut pk::Alarms<N>) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// Evaluates the alarms of this `/TcsFixed/Restart` packet's values like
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

    /// Evaluates the MathAlgorithms that a `/TcsFixed/Restart` packet triggers,
    /// from this one's values.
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

    /// Evaluates the ValidityCondition of each of this `/TcsFixed/Restart`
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

impl Packet for Restart {
    const NAME: &'static str = "/TcsFixed/Restart";
    const MAX_BYTES: usize = 29;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v10 = r.be(8, "Opcode")? as u8;
        let v11 = r.be(32, "Sequence")? as u32;
        if !((v10 as i128) == 3) {
            return Err(PacketError::Mismatch {
                container: "/TcsFixed/Restart",
                criterion: "Opcode = 3",
            });
        }
        let v14 = r.be(64, "ArmKey")? as u64;
        let v15 = r.fixed_bytes::<16>(16, "Target")?;
        Ok((
            Restart {
                sequence: v11,
                arm_key: v14,
                target: v15,
            },
            r.used(),
        ))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(8, pk::from_unsigned(3 as u64, 8, "Opcode")?)?;
        w.be(32, pk::from_unsigned(self.sequence as u64, 32, "Sequence")?)?;
        w.be(64, pk::from_unsigned(self.arm_key as u64, 64, "ArmKey")?)?;
        pk::write_binary(w, &self.target, 16, "Target")?;
        Ok(())
    }
}

impl fmt::Display for Restart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Restart{")?;
        f.write_str("sequence=")?;
        write!(f, "{}", self.sequence)?;
        f.write_str(", arm_key=")?;
        write!(f, "{}", self.arm_key)?;
        f.write_str(", target=")?;
        pk::describe_bytes(&self.target, f)?;
        f.write_char('}')
    }
}

/// Meta-command `/TcsFixed/Connect`.
///
/// Fixed by its inheritance: `Opcode` = 4.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Connect {
    /// `/TcsFixed/FixedCommand#Sequence` (/TcsFixed/U32Arg)
    pub sequence: u32,
    /// `/TcsFixed/Connect#Checksum` (/TcsFixed/ChecksumArg)
    pub checksum: pk::FixedBytes<16>,
}

impl Connect {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsFixed/Connect` packet's values. Alarms
    /// that depend on earlier samples count only this one (see `monitor`). Each
    /// value with an alarm, a field or a member or element of one, gives one: a
    /// value in no array always one, with no level when it is absent; an
    /// array's elements one each for those decoded, none when the array is
    /// absent. A value whose parameter's ValidityCondition doesn't hold has no
    /// level, and the monitor neither counts nor records it.
    ///
    /// # Arguments
    ///
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn alarms<const N: usize>(&self, out: &mut pk::Alarms<N>) {
        let () = pk::Room::<N, 0>::CHECK;
        out.clear();
    }

    /// Evaluates the alarms of this `/TcsFixed/Connect` packet's values like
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

    /// Evaluates the MathAlgorithms that a `/TcsFixed/Connect` packet triggers,
    /// from this one's values.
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

    /// Evaluates the ValidityCondition of each of this `/TcsFixed/Connect`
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

impl Packet for Connect {
    const NAME: &'static str = "/TcsFixed/Connect";
    const MAX_BYTES: usize = 21;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v10 = r.be(8, "Opcode")? as u8;
        let v11 = r.be(32, "Sequence")? as u32;
        if !((v10 as i128) == 4) {
            return Err(PacketError::Mismatch {
                container: "/TcsFixed/Connect",
                criterion: "Opcode = 4",
            });
        }
        let v16 = r.fixed_bytes::<16>(16, "Checksum")?;
        Ok((
            Connect {
                sequence: v11,
                checksum: v16,
            },
            r.used(),
        ))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(8, pk::from_unsigned(4 as u64, 8, "Opcode")?)?;
        w.be(32, pk::from_unsigned(self.sequence as u64, 32, "Sequence")?)?;
        pk::write_binary(w, &self.checksum, 16, "Checksum")?;
        Ok(())
    }
}

impl fmt::Display for Connect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Connect{")?;
        f.write_str("sequence=")?;
        write!(f, "{}", self.sequence)?;
        f.write_str(", checksum=")?;
        pk::describe_bytes(&self.checksum, f)?;
        f.write_char('}')
    }
}

/// Every concrete packet derived from `/TcsFixed/FixedAnswer`.
#[derive(Debug, Clone, PartialEq)]
pub enum FixedAnswerKind {
    RestartArmAnswer(RestartArmAnswer),
    RestartAnswer(RestartAnswer),
    ConnectAnswer(ConnectAnswer),
}

impl Packet for FixedAnswerKind {
    const NAME: &'static str = "/TcsFixed/FixedAnswer";
    const MAX_BYTES: usize = 37;

    /// Decodes the root's entries, then picks the first child (in
    /// document order) whose criteria match, recursively.
    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v1 = r.be(8, "Opcode")? as u8;
        let v2 = r.be(32, "Sequence")? as u32;
        let v3 = StatusType(r.be(8, "Status")? as i64);
        let v4 = r.be(64, "Timestamp")? as u64;
        if (v1 as i128) == 2 {
            return Ok((
                Self::RestartArmAnswer(RestartArmAnswer {
                    sequence: v2,
                    status: v3,
                    timestamp: v4,
                }),
                r.used(),
            ));
        }
        if (v1 as i128) == 3 {
            return Ok((
                Self::RestartAnswer(RestartAnswer {
                    sequence: v2,
                    status: v3,
                    timestamp: v4,
                }),
                r.used(),
            ));
        }
        if (v1 as i128) == 4 {
            let v5 = r.fixed_bytes::<16>(16, "Running")?;
            let v6 = r.be(8, "Major")? as u8;
            let v7 = r.be(8, "Minor")? as u8;
            let v8 = r.be(8, "Patch")? as u8;
            let v9 = r.be(32, "NewestTaken")? as u32;
            return Ok((
                Self::ConnectAnswer(ConnectAnswer {
                    sequence: v2,
                    status: v3,
                    timestamp: v4,
                    running: v5,
                    major: v6,
                    minor: v7,
                    patch: v8,
                    newest_taken: v9,
                }),
                r.used(),
            ));
        }
        return Err(PacketError::NoMatch {
            container: "/TcsFixed/FixedAnswer",
        });
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        match self {
            Self::RestartArmAnswer(p) => p.encode_into(w),
            Self::RestartAnswer(p) => p.encode_into(w),
            Self::ConnectAnswer(p) => p.encode_into(w),
        }
    }
}

impl fmt::Display for FixedAnswerKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RestartArmAnswer(p) => p.fmt(f),
            Self::RestartAnswer(p) => p.fmt(f),
            Self::ConnectAnswer(p) => p.fmt(f),
        }
    }
}

impl FixedAnswerKind {
    /// The most alarms that a member gives.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of the values of this packet derived from
    /// `/TcsFixed/FixedAnswer`, as its own `alarms()` does.
    ///
    /// # Arguments
    ///
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn alarms<const N: usize>(&self, out: &mut pk::Alarms<N>) {
        let () = pk::Room::<N, 0>::CHECK;
        match self {
            Self::RestartArmAnswer(p) => p.alarms(out),
            Self::RestartAnswer(p) => p.alarms(out),
            Self::ConnectAnswer(p) => p.alarms(out),
        }
    }

    /// The most MathAlgorithms that a member triggers.
    pub const ALGORITHMS: usize = 0;

    /// Evaluates the MathAlgorithms that this packet derived from
    /// `/TcsFixed/FixedAnswer` triggers, as its own `algorithms()` does.
    ///
    /// # Returns
    ///
    /// The output of each, `None` when it can't be computed.
    pub fn algorithms(&self) -> pk::Outputs<0> {
        let mut out = pk::Outputs::new();
        match self {
            Self::RestartArmAnswer(p) => {
                for o in p.algorithms().as_slice() {
                    out.push(o.name, o.value);
                }
            }
            Self::RestartAnswer(p) => {
                for o in p.algorithms().as_slice() {
                    out.push(o.name, o.value);
                }
            }
            Self::ConnectAnswer(p) => {
                for o in p.algorithms().as_slice() {
                    out.push(o.name, o.value);
                }
            }
        }
        out
    }

    /// The most fields with a ValidityCondition that a member has.
    pub const VALIDITY: usize = 0;

    /// Evaluates the ValidityConditions of the fields of this packet derived
    /// from `/TcsFixed/FixedAnswer`, as its own `validity()` does.
    ///
    /// # Returns
    ///
    /// Whether each holds, `None` when the field or a value the condition reads
    /// is absent.
    pub fn validity(&self) -> pk::Validities<0> {
        let mut out = pk::Validities::new();
        match self {
            Self::RestartArmAnswer(p) => {
                for v in p.validity().as_slice() {
                    out.push(v.field, v.valid);
                }
            }
            Self::RestartAnswer(p) => {
                for v in p.validity().as_slice() {
                    out.push(v.field, v.valid);
                }
            }
            Self::ConnectAnswer(p) => {
                for v in p.validity().as_slice() {
                    out.push(v.field, v.valid);
                }
            }
        }
        out
    }

    /// Evaluates the alarms of the values of this packet derived from
    /// `/TcsFixed/FixedAnswer`, as its own `monitor()` does.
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
        match self {
            Self::RestartArmAnswer(p) => p.monitor(m, t, out),
            Self::RestartAnswer(p) => p.monitor(m, t, out),
            Self::ConnectAnswer(p) => p.monitor(m, t, out),
        }
    }
}

impl From<RestartArmAnswer> for FixedAnswerKind {
    fn from(p: RestartArmAnswer) -> Self {
        Self::RestartArmAnswer(p)
    }
}

impl From<RestartAnswer> for FixedAnswerKind {
    fn from(p: RestartAnswer) -> Self {
        Self::RestartAnswer(p)
    }
}

impl From<ConnectAnswer> for FixedAnswerKind {
    fn from(p: ConnectAnswer) -> Self {
        Self::ConnectAnswer(p)
    }
}

/// Every concrete packet derived from `/TcsFixed/FixedCommand`.
#[derive(Debug, Clone, PartialEq)]
pub enum FixedCommandKind {
    RestartArm(RestartArm),
    Restart(Restart),
    Connect(Connect),
}

impl Packet for FixedCommandKind {
    const NAME: &'static str = "/TcsFixed/FixedCommand";
    const MAX_BYTES: usize = 29;

    /// Decodes the root's entries, then picks the first child (in
    /// document order) whose criteria match, recursively.
    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v10 = r.be(8, "Opcode")? as u8;
        let v11 = r.be(32, "Sequence")? as u32;
        if (v10 as i128) == 2 {
            let v12 = r.be(64, "ArmKey")? as u64;
            let v13 = r.fixed_bytes::<16>(16, "Target")?;
            return Ok((
                Self::RestartArm(RestartArm {
                    sequence: v11,
                    arm_key: v12,
                    target: v13,
                }),
                r.used(),
            ));
        }
        if (v10 as i128) == 3 {
            let v14 = r.be(64, "ArmKey")? as u64;
            let v15 = r.fixed_bytes::<16>(16, "Target")?;
            return Ok((
                Self::Restart(Restart {
                    sequence: v11,
                    arm_key: v14,
                    target: v15,
                }),
                r.used(),
            ));
        }
        if (v10 as i128) == 4 {
            let v16 = r.fixed_bytes::<16>(16, "Checksum")?;
            return Ok((
                Self::Connect(Connect {
                    sequence: v11,
                    checksum: v16,
                }),
                r.used(),
            ));
        }
        return Err(PacketError::NoMatch {
            container: "/TcsFixed/FixedCommand",
        });
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        match self {
            Self::RestartArm(p) => p.encode_into(w),
            Self::Restart(p) => p.encode_into(w),
            Self::Connect(p) => p.encode_into(w),
        }
    }
}

impl fmt::Display for FixedCommandKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RestartArm(p) => p.fmt(f),
            Self::Restart(p) => p.fmt(f),
            Self::Connect(p) => p.fmt(f),
        }
    }
}

impl FixedCommandKind {
    /// The most alarms that a member gives.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of the values of this packet derived from
    /// `/TcsFixed/FixedCommand`, as its own `alarms()` does.
    ///
    /// # Arguments
    ///
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn alarms<const N: usize>(&self, out: &mut pk::Alarms<N>) {
        let () = pk::Room::<N, 0>::CHECK;
        match self {
            Self::RestartArm(p) => p.alarms(out),
            Self::Restart(p) => p.alarms(out),
            Self::Connect(p) => p.alarms(out),
        }
    }

    /// The most MathAlgorithms that a member triggers.
    pub const ALGORITHMS: usize = 0;

    /// Evaluates the MathAlgorithms that this packet derived from
    /// `/TcsFixed/FixedCommand` triggers, as its own `algorithms()` does.
    ///
    /// # Returns
    ///
    /// The output of each, `None` when it can't be computed.
    pub fn algorithms(&self) -> pk::Outputs<0> {
        let mut out = pk::Outputs::new();
        match self {
            Self::RestartArm(p) => {
                for o in p.algorithms().as_slice() {
                    out.push(o.name, o.value);
                }
            }
            Self::Restart(p) => {
                for o in p.algorithms().as_slice() {
                    out.push(o.name, o.value);
                }
            }
            Self::Connect(p) => {
                for o in p.algorithms().as_slice() {
                    out.push(o.name, o.value);
                }
            }
        }
        out
    }

    /// The most fields with a ValidityCondition that a member has.
    pub const VALIDITY: usize = 0;

    /// Evaluates the ValidityConditions of the fields of this packet derived
    /// from `/TcsFixed/FixedCommand`, as its own `validity()` does.
    ///
    /// # Returns
    ///
    /// Whether each holds, `None` when the field or a value the condition reads
    /// is absent.
    pub fn validity(&self) -> pk::Validities<0> {
        let mut out = pk::Validities::new();
        match self {
            Self::RestartArm(p) => {
                for v in p.validity().as_slice() {
                    out.push(v.field, v.valid);
                }
            }
            Self::Restart(p) => {
                for v in p.validity().as_slice() {
                    out.push(v.field, v.valid);
                }
            }
            Self::Connect(p) => {
                for v in p.validity().as_slice() {
                    out.push(v.field, v.valid);
                }
            }
        }
        out
    }

    /// Evaluates the alarms of the values of this packet derived from
    /// `/TcsFixed/FixedCommand`, as its own `monitor()` does.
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
        match self {
            Self::RestartArm(p) => p.monitor(m, t, out),
            Self::Restart(p) => p.monitor(m, t, out),
            Self::Connect(p) => p.monitor(m, t, out),
        }
    }
}

impl From<RestartArm> for FixedCommandKind {
    fn from(p: RestartArm) -> Self {
        Self::RestartArm(p)
    }
}

impl From<Restart> for FixedCommandKind {
    fn from(p: Restart) -> Self {
        Self::Restart(p)
    }
}

impl From<Connect> for FixedCommandKind {
    fn from(p: Connect) -> Self {
        Self::Connect(p)
    }
}

// Every type here can be sent to another thread and shared between threads.
const _: () = {
    tcsxtce::assert_send_sync::<StatusType>();
    tcsxtce::assert_send_sync::<AlarmMonitor>();
    tcsxtce::assert_send_sync::<RestartArmAnswer>();
    tcsxtce::assert_send_sync::<RestartAnswer>();
    tcsxtce::assert_send_sync::<ConnectAnswer>();
    tcsxtce::assert_send_sync::<RestartArm>();
    tcsxtce::assert_send_sync::<Restart>();
    tcsxtce::assert_send_sync::<Connect>();
    tcsxtce::assert_send_sync::<FixedAnswerKind>();
    tcsxtce::assert_send_sync::<FixedCommandKind>();
};

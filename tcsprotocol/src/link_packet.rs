// @generated automatically by tcs-xtce from tcsprotocol/xtce/link.xtce
// (SpaceSystem 'TcsLink').
// Any changes made to this file will be lost when it is regenerated;
// change the XTCE document instead and rerun `tcs-xtce`.
// tcs-xtce: https://github.com/vomlehn/tcs-xtce
// Runtime crate: https://crates.io/crates/tcsxtce
// Open XTCE issues resolved with --resolve-open=unlisted-enum:accept
//! Packet codecs for the `TcsLink` mission.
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

/// Enumeration `/TcsLink/StatusType`; holds the raw value, which only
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
    pub const ALREADY_EXISTS: Self = Self(6);
    pub const TIMEOUT: Self = Self(7);
    pub const STALE: Self = Self(9);
    pub const UNMATCHED: Self = Self(10);

    /// Names this value of enumeration `/TcsLink/StatusType`.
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
            6 => Some("AlreadyExists"),
            7 => Some("Timeout"),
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

/// Enumeration `/TcsLink/ErrorNumberType`; holds the raw value, which only
/// `--resolve-open unlisted-enum:accept` lets be one no label lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ErrorNumberType(pub i64);

impl ErrorNumberType {
    pub const NO_ERROR: Self = Self(0);
    pub const NOT_FOUND: Self = Self(1);
    pub const NOT_EXECUTABLE: Self = Self(2);
    pub const NOT_STARTED: Self = Self(3);
    pub const STOPPED: Self = Self(4);
    pub const NO_THREAD: Self = Self(5);

    /// Names this value of enumeration `/TcsLink/ErrorNumberType`.
    ///
    /// # Returns
    ///
    /// The value's label, or `None` if the enumeration doesn't list it.
    pub fn label(self) -> Option<&'static str> {
        match self.0 {
            0 => Some("NoError"),
            1 => Some("NotFound"),
            2 => Some("NotExecutable"),
            3 => Some("NotStarted"),
            4 => Some("Stopped"),
            5 => Some("NoThread"),
            _ => None,
        }
    }
}

impl fmt::Display for ErrorNumberType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.label() {
            Some(l) => f.write_str(l),
            None => write!(f, "{}", self.0),
        }
    }
}

/// Enumeration `/TcsLink/ThreadRoleType`; holds the raw value, which only
/// `--resolve-open unlisted-enum:accept` lets be one no label lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ThreadRoleType(pub i64);

impl ThreadRoleType {
    pub const MAIN: Self = Self(0);
    pub const SIGNALS: Self = Self(1);
    pub const COMMANDS: Self = Self(2);
    pub const BEACONS: Self = Self(3);
    pub const SEGSEND: Self = Self(4);
    pub const NODE: Self = Self(5);
    pub const GROUND_LINK: Self = Self(6);

    /// Names this value of enumeration `/TcsLink/ThreadRoleType`.
    ///
    /// # Returns
    ///
    /// The value's label, or `None` if the enumeration doesn't list it.
    pub fn label(self) -> Option<&'static str> {
        match self.0 {
            0 => Some("Main"),
            1 => Some("Signals"),
            2 => Some("Commands"),
            3 => Some("Beacons"),
            4 => Some("Segsend"),
            5 => Some("Node"),
            6 => Some("GroundLink"),
            _ => None,
        }
    }
}

impl fmt::Display for ThreadRoleType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.label() {
            Some(l) => f.write_str(l),
            None => write!(f, "{}", self.0),
        }
    }
}

/// Aggregate `/TcsLink/ThreadType`; its members are encoded in this order.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ThreadType {
    /// `Role` (/TcsLink/ThreadRoleType)
    pub role: ThreadRoleType,
    /// `Node` (/TcsLink/U32Type)
    pub node: u32,
    /// `StackBytes` (/TcsLink/U32Type)
    pub stack_bytes: u32,
    /// `DeepestBytes` (/TcsLink/U32Type)
    pub deepest_bytes: u32,
    /// `BuiltBytes` (/TcsLink/U32Type)
    pub built_bytes: u32,
}

/// Aggregate `/TcsLink/InputCountsType`; its members are encoded in this order.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct InputCountsType {
    /// `TimesHeld` (/TcsLink/U64Type)
    pub times_held: u64,
    /// `TimesNone` (/TcsLink/U64Type)
    pub times_none: u64,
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

/// Sequence container `/TcsLink/PingAnswer`.
///
/// Fixed by its inheritance: `Opcode` = 1.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PingAnswer {
    /// `/TcsLink/Sequence` (/TcsLink/U32Type)
    pub sequence: u32,
    /// `/TcsLink/Status` (/TcsLink/StatusType)
    pub status: StatusType,
    /// `/TcsLink/Timestamp` (/TcsLink/U64Type)
    pub timestamp: u64,
}

impl PingAnswer {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsLink/PingAnswer` packet's values.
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

    /// Evaluates the alarms of this `/TcsLink/PingAnswer` packet's values like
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

    /// Evaluates the MathAlgorithms that a `/TcsLink/PingAnswer` packet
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

    /// Evaluates the ValidityCondition of each of this `/TcsLink/PingAnswer`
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

impl Packet for PingAnswer {
    const NAME: &'static str = "/TcsLink/PingAnswer";
    const MAX_BYTES: usize = 14;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v1 = r.be(8, "Opcode")? as u8;
        let v2 = r.be(32, "Sequence")? as u32;
        let v3 = StatusType(r.be(8, "Status")? as i64);
        let v4 = r.be(64, "Timestamp")? as u64;
        if !((v1 as i128) == 1) {
            return Err(PacketError::Mismatch {
                container: "/TcsLink/PingAnswer",
                criterion: "/TcsLink/Opcode == 1",
            });
        }
        Ok((
            PingAnswer {
                sequence: v2,
                status: v3,
                timestamp: v4,
            },
            r.used(),
        ))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(8, pk::from_unsigned(1 as u64, 8, "Opcode")?)?;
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

impl fmt::Display for PingAnswer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PingAnswer{")?;
        f.write_str("sequence=")?;
        write!(f, "{}", self.sequence)?;
        f.write_str(", status=")?;
        write!(f, "{}", self.status)?;
        f.write_str(", timestamp=")?;
        write!(f, "{}", self.timestamp)?;
        f.write_char('}')
    }
}

/// Sequence container `/TcsLink/StartNodeAnswer`.
///
/// Fixed by its inheritance: `Opcode` = 48.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StartNodeAnswer {
    /// `/TcsLink/Sequence` (/TcsLink/U32Type)
    pub sequence: u32,
    /// `/TcsLink/Status` (/TcsLink/StatusType)
    pub status: StatusType,
    /// `/TcsLink/Timestamp` (/TcsLink/U64Type)
    pub timestamp: u64,
    /// `/TcsLink/Node` (/TcsLink/U32Type)
    pub node: u32,
}

impl StartNodeAnswer {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsLink/StartNodeAnswer` packet's values.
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

    /// Evaluates the alarms of this `/TcsLink/StartNodeAnswer` packet's values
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

    /// Evaluates the MathAlgorithms that a `/TcsLink/StartNodeAnswer` packet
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
    /// `/TcsLink/StartNodeAnswer` packet's fields that has one.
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

impl Packet for StartNodeAnswer {
    const NAME: &'static str = "/TcsLink/StartNodeAnswer";
    const MAX_BYTES: usize = 18;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v1 = r.be(8, "Opcode")? as u8;
        let v2 = r.be(32, "Sequence")? as u32;
        let v3 = StatusType(r.be(8, "Status")? as i64);
        let v4 = r.be(64, "Timestamp")? as u64;
        if !((v1 as i128) == 48) {
            return Err(PacketError::Mismatch {
                container: "/TcsLink/StartNodeAnswer",
                criterion: "/TcsLink/Opcode == 48",
            });
        }
        let v5 = r.be(32, "Node")? as u32;
        Ok((
            StartNodeAnswer {
                sequence: v2,
                status: v3,
                timestamp: v4,
                node: v5,
            },
            r.used(),
        ))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(8, pk::from_unsigned(48 as u64, 8, "Opcode")?)?;
        w.be(32, pk::from_unsigned(self.sequence as u64, 32, "Sequence")?)?;
        w.be(
            8,
            pk::from_signed(self.status.0, 8, IntEncoding::Unsigned, "Status")?,
        )?;
        w.be(
            64,
            pk::from_unsigned(self.timestamp as u64, 64, "Timestamp")?,
        )?;
        w.be(32, pk::from_unsigned(self.node as u64, 32, "Node")?)?;
        Ok(())
    }
}

impl fmt::Display for StartNodeAnswer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StartNodeAnswer{")?;
        f.write_str("sequence=")?;
        write!(f, "{}", self.sequence)?;
        f.write_str(", status=")?;
        write!(f, "{}", self.status)?;
        f.write_str(", timestamp=")?;
        write!(f, "{}", self.timestamp)?;
        f.write_str(", node=")?;
        write!(f, "{}", self.node)?;
        f.write_char('}')
    }
}

/// Sequence container `/TcsLink/StopNodeAnswer`.
///
/// Fixed by its inheritance: `Opcode` = 49.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StopNodeAnswer {
    /// `/TcsLink/Sequence` (/TcsLink/U32Type)
    pub sequence: u32,
    /// `/TcsLink/Status` (/TcsLink/StatusType)
    pub status: StatusType,
    /// `/TcsLink/Timestamp` (/TcsLink/U64Type)
    pub timestamp: u64,
    /// `/TcsLink/Node` (/TcsLink/U32Type)
    pub node: u32,
}

impl StopNodeAnswer {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsLink/StopNodeAnswer` packet's values.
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

    /// Evaluates the alarms of this `/TcsLink/StopNodeAnswer` packet's values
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

    /// Evaluates the MathAlgorithms that a `/TcsLink/StopNodeAnswer` packet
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
    /// `/TcsLink/StopNodeAnswer` packet's fields that has one.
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

impl Packet for StopNodeAnswer {
    const NAME: &'static str = "/TcsLink/StopNodeAnswer";
    const MAX_BYTES: usize = 18;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v1 = r.be(8, "Opcode")? as u8;
        let v2 = r.be(32, "Sequence")? as u32;
        let v3 = StatusType(r.be(8, "Status")? as i64);
        let v4 = r.be(64, "Timestamp")? as u64;
        if !((v1 as i128) == 49) {
            return Err(PacketError::Mismatch {
                container: "/TcsLink/StopNodeAnswer",
                criterion: "/TcsLink/Opcode == 49",
            });
        }
        let v6 = r.be(32, "Node")? as u32;
        Ok((
            StopNodeAnswer {
                sequence: v2,
                status: v3,
                timestamp: v4,
                node: v6,
            },
            r.used(),
        ))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(8, pk::from_unsigned(49 as u64, 8, "Opcode")?)?;
        w.be(32, pk::from_unsigned(self.sequence as u64, 32, "Sequence")?)?;
        w.be(
            8,
            pk::from_signed(self.status.0, 8, IntEncoding::Unsigned, "Status")?,
        )?;
        w.be(
            64,
            pk::from_unsigned(self.timestamp as u64, 64, "Timestamp")?,
        )?;
        w.be(32, pk::from_unsigned(self.node as u64, 32, "Node")?)?;
        Ok(())
    }
}

impl fmt::Display for StopNodeAnswer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StopNodeAnswer{")?;
        f.write_str("sequence=")?;
        write!(f, "{}", self.sequence)?;
        f.write_str(", status=")?;
        write!(f, "{}", self.status)?;
        f.write_str(", timestamp=")?;
        write!(f, "{}", self.timestamp)?;
        f.write_str(", node=")?;
        write!(f, "{}", self.node)?;
        f.write_char('}')
    }
}

/// Sequence container `/TcsLink/SetNodeAnswer`.
///
/// Fixed by its inheritance: `Opcode` = 50.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SetNodeAnswer {
    /// `/TcsLink/Sequence` (/TcsLink/U32Type)
    pub sequence: u32,
    /// `/TcsLink/Status` (/TcsLink/StatusType)
    pub status: StatusType,
    /// `/TcsLink/Timestamp` (/TcsLink/U64Type)
    pub timestamp: u64,
    /// `/TcsLink/Node` (/TcsLink/U32Type)
    pub node: u32,
    /// `/TcsLink/Reason` (/TcsLink/ReasonType)
    pub reason: pk::FixedString<160>,
}

impl SetNodeAnswer {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsLink/SetNodeAnswer` packet's values.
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

    /// Evaluates the alarms of this `/TcsLink/SetNodeAnswer` packet's values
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

    /// Evaluates the MathAlgorithms that a `/TcsLink/SetNodeAnswer` packet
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

    /// Evaluates the ValidityCondition of each of this `/TcsLink/SetNodeAnswer`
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

impl Packet for SetNodeAnswer {
    const NAME: &'static str = "/TcsLink/SetNodeAnswer";
    const MAX_BYTES: usize = 179;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v1 = r.be(8, "Opcode")? as u8;
        let v2 = r.be(32, "Sequence")? as u32;
        let v3 = StatusType(r.be(8, "Status")? as i64);
        let v4 = r.be(64, "Timestamp")? as u64;
        if !((v1 as i128) == 50) {
            return Err(PacketError::Mismatch {
                container: "/TcsLink/SetNodeAnswer",
                criterion: "/TcsLink/Opcode == 50",
            });
        }
        let v7 = r.be(32, "Node")? as u32;
        let v8 = pk::read_fixed_string::<160, 161>(
            &mut r,
            &StringSpec {
                fixed_bits: None,
                max_bits: 1288,
                terminator: None,
                size_tag_bits: 8,
                charset: pk::Charset::Utf8,
            },
            "Reason",
        )?;
        Ok((
            SetNodeAnswer {
                sequence: v2,
                status: v3,
                timestamp: v4,
                node: v7,
                reason: v8,
            },
            r.used(),
        ))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(8, pk::from_unsigned(50 as u64, 8, "Opcode")?)?;
        w.be(32, pk::from_unsigned(self.sequence as u64, 32, "Sequence")?)?;
        w.be(
            8,
            pk::from_signed(self.status.0, 8, IntEncoding::Unsigned, "Status")?,
        )?;
        w.be(
            64,
            pk::from_unsigned(self.timestamp as u64, 64, "Timestamp")?,
        )?;
        w.be(32, pk::from_unsigned(self.node as u64, 32, "Node")?)?;
        pk::write_string(
            w,
            &StringSpec {
                fixed_bits: None,
                max_bits: 1288,
                terminator: None,
                size_tag_bits: 8,
                charset: pk::Charset::Utf8,
            },
            &self.reason,
            "Reason",
        )?;
        Ok(())
    }
}

impl fmt::Display for SetNodeAnswer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SetNodeAnswer{")?;
        f.write_str("sequence=")?;
        write!(f, "{}", self.sequence)?;
        f.write_str(", status=")?;
        write!(f, "{}", self.status)?;
        f.write_str(", timestamp=")?;
        write!(f, "{}", self.timestamp)?;
        f.write_str(", node=")?;
        write!(f, "{}", self.node)?;
        f.write_str(", reason=")?;
        pk::describe_str(&self.reason, f)?;
        f.write_char('}')
    }
}

/// Sequence container `/TcsLink/QueryNodeAnswer`.
///
/// Fixed by its inheritance: `Opcode` = 51.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct QueryNodeAnswer {
    /// `/TcsLink/Sequence` (/TcsLink/U32Type)
    pub sequence: u32,
    /// `/TcsLink/Status` (/TcsLink/StatusType)
    pub status: StatusType,
    /// `/TcsLink/Timestamp` (/TcsLink/U64Type)
    pub timestamp: u64,
    /// `/TcsLink/Node` (/TcsLink/U32Type)
    pub node: u32,
    /// `/TcsLink/Enabled` (/TcsLink/FlagType)
    pub enabled: bool,
    /// `/TcsLink/TakenBytes` (/TcsLink/U64Type)
    pub taken_bytes: u64,
    /// `/TcsLink/Reads` (/TcsLink/U64Type)
    pub reads: u64,
    /// `/TcsLink/ReadsFailed` (/TcsLink/U64Type)
    pub reads_failed: u64,
    /// `/TcsLink/GivenBytes` (/TcsLink/U64Type)
    pub given_bytes: u64,
    /// `/TcsLink/Writes` (/TcsLink/U64Type)
    pub writes: u64,
    /// `/TcsLink/WritesFailed` (/TcsLink/U64Type)
    pub writes_failed: u64,
    /// `/TcsLink/Dropped` (/TcsLink/U64Type)
    pub dropped: u64,
    /// `/TcsLink/Asks` (/TcsLink/U64Type)
    pub asks: u64,
    /// `/TcsLink/AsksFailed` (/TcsLink/U64Type)
    pub asks_failed: u64,
    /// `/TcsLink/Strangers` (/TcsLink/U64Type)
    pub strangers: u64,
    /// `/TcsLink/MovedKnown` (/TcsLink/FlagType)
    pub moved_known: bool,
    /// `/TcsLink/LastMoved` (/TcsLink/U64Type)
    pub last_moved: u64,
    /// `/TcsLink/Thread` (/TcsLink/ErrorNumberType)
    pub thread: ErrorNumberType,
}

impl QueryNodeAnswer {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsLink/QueryNodeAnswer` packet's values.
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

    /// Evaluates the alarms of this `/TcsLink/QueryNodeAnswer` packet's values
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

    /// Evaluates the MathAlgorithms that a `/TcsLink/QueryNodeAnswer` packet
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
    /// `/TcsLink/QueryNodeAnswer` packet's fields that has one.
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

impl Packet for QueryNodeAnswer {
    const NAME: &'static str = "/TcsLink/QueryNodeAnswer";
    const MAX_BYTES: usize = 110;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v1 = r.be(8, "Opcode")? as u8;
        let v2 = r.be(32, "Sequence")? as u32;
        let v3 = StatusType(r.be(8, "Status")? as i64);
        let v4 = r.be(64, "Timestamp")? as u64;
        if !((v1 as i128) == 51) {
            return Err(PacketError::Mismatch {
                container: "/TcsLink/QueryNodeAnswer",
                criterion: "/TcsLink/Opcode == 51",
            });
        }
        let v9 = r.be(32, "Node")? as u32;
        let v10 = r.be(8, "Enabled")? != 0;
        let v11 = r.be(64, "TakenBytes")? as u64;
        let v12 = r.be(64, "Reads")? as u64;
        let v13 = r.be(64, "ReadsFailed")? as u64;
        let v14 = r.be(64, "GivenBytes")? as u64;
        let v15 = r.be(64, "Writes")? as u64;
        let v16 = r.be(64, "WritesFailed")? as u64;
        let v17 = r.be(64, "Dropped")? as u64;
        let v18 = r.be(64, "Asks")? as u64;
        let v19 = r.be(64, "AsksFailed")? as u64;
        let v20 = r.be(64, "Strangers")? as u64;
        let v21 = r.be(8, "MovedKnown")? != 0;
        let v22 = r.be(64, "LastMoved")? as u64;
        let v23 = ErrorNumberType(r.be(16, "Thread")? as i64);
        Ok((
            QueryNodeAnswer {
                sequence: v2,
                status: v3,
                timestamp: v4,
                node: v9,
                enabled: v10,
                taken_bytes: v11,
                reads: v12,
                reads_failed: v13,
                given_bytes: v14,
                writes: v15,
                writes_failed: v16,
                dropped: v17,
                asks: v18,
                asks_failed: v19,
                strangers: v20,
                moved_known: v21,
                last_moved: v22,
                thread: v23,
            },
            r.used(),
        ))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(8, pk::from_unsigned(51 as u64, 8, "Opcode")?)?;
        w.be(32, pk::from_unsigned(self.sequence as u64, 32, "Sequence")?)?;
        w.be(
            8,
            pk::from_signed(self.status.0, 8, IntEncoding::Unsigned, "Status")?,
        )?;
        w.be(
            64,
            pk::from_unsigned(self.timestamp as u64, 64, "Timestamp")?,
        )?;
        w.be(32, pk::from_unsigned(self.node as u64, 32, "Node")?)?;
        w.be(8, self.enabled as u64)?;
        w.be(
            64,
            pk::from_unsigned(self.taken_bytes as u64, 64, "TakenBytes")?,
        )?;
        w.be(64, pk::from_unsigned(self.reads as u64, 64, "Reads")?)?;
        w.be(
            64,
            pk::from_unsigned(self.reads_failed as u64, 64, "ReadsFailed")?,
        )?;
        w.be(
            64,
            pk::from_unsigned(self.given_bytes as u64, 64, "GivenBytes")?,
        )?;
        w.be(64, pk::from_unsigned(self.writes as u64, 64, "Writes")?)?;
        w.be(
            64,
            pk::from_unsigned(self.writes_failed as u64, 64, "WritesFailed")?,
        )?;
        w.be(64, pk::from_unsigned(self.dropped as u64, 64, "Dropped")?)?;
        w.be(64, pk::from_unsigned(self.asks as u64, 64, "Asks")?)?;
        w.be(
            64,
            pk::from_unsigned(self.asks_failed as u64, 64, "AsksFailed")?,
        )?;
        w.be(
            64,
            pk::from_unsigned(self.strangers as u64, 64, "Strangers")?,
        )?;
        w.be(8, self.moved_known as u64)?;
        w.be(
            64,
            pk::from_unsigned(self.last_moved as u64, 64, "LastMoved")?,
        )?;
        w.be(
            16,
            pk::from_signed(
                self.thread.0,
                16,
                IntEncoding::Unsigned,
                "Thread",
            )?,
        )?;
        Ok(())
    }
}

impl fmt::Display for QueryNodeAnswer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QueryNodeAnswer{")?;
        f.write_str("sequence=")?;
        write!(f, "{}", self.sequence)?;
        f.write_str(", status=")?;
        write!(f, "{}", self.status)?;
        f.write_str(", timestamp=")?;
        write!(f, "{}", self.timestamp)?;
        f.write_str(", node=")?;
        write!(f, "{}", self.node)?;
        f.write_str(", enabled=")?;
        write!(f, "{}", self.enabled)?;
        f.write_str(", taken_bytes=")?;
        write!(f, "{}", self.taken_bytes)?;
        f.write_str(", reads=")?;
        write!(f, "{}", self.reads)?;
        f.write_str(", reads_failed=")?;
        write!(f, "{}", self.reads_failed)?;
        f.write_str(", given_bytes=")?;
        write!(f, "{}", self.given_bytes)?;
        f.write_str(", writes=")?;
        write!(f, "{}", self.writes)?;
        f.write_str(", writes_failed=")?;
        write!(f, "{}", self.writes_failed)?;
        f.write_str(", dropped=")?;
        write!(f, "{}", self.dropped)?;
        f.write_str(", asks=")?;
        write!(f, "{}", self.asks)?;
        f.write_str(", asks_failed=")?;
        write!(f, "{}", self.asks_failed)?;
        f.write_str(", strangers=")?;
        write!(f, "{}", self.strangers)?;
        f.write_str(", moved_known=")?;
        write!(f, "{}", self.moved_known)?;
        f.write_str(", last_moved=")?;
        write!(f, "{}", self.last_moved)?;
        f.write_str(", thread=")?;
        write!(f, "{}", self.thread)?;
        f.write_char('}')
    }
}

/// Sequence container `/TcsLink/QueryNodeSampleAnswer`.
///
/// Fixed by its inheritance: `Opcode` = 52.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct QueryNodeSampleAnswer {
    /// `/TcsLink/Sequence` (/TcsLink/U32Type)
    pub sequence: u32,
    /// `/TcsLink/Status` (/TcsLink/StatusType)
    pub status: StatusType,
    /// `/TcsLink/Timestamp` (/TcsLink/U64Type)
    pub timestamp: u64,
    /// `/TcsLink/Node` (/TcsLink/U32Type)
    pub node: u32,
    /// `/TcsLink/TakenKnown` (/TcsLink/FlagType)
    pub taken_known: bool,
    /// `/TcsLink/TakenTime` (/TcsLink/U64Type)
    pub taken_time: u64,
    /// `/TcsLink/TakenLength` (/TcsLink/U8Type)
    pub taken_length: u8,
    /// `/TcsLink/TakenTotal` (/TcsLink/U32Type)
    pub taken_total: u32,
    /// `/TcsLink/TakenBytesShown` (/TcsLink/SampleBytesType)
    pub taken_bytes_shown: pk::FixedBytes<8>,
    /// `/TcsLink/GivenKnown` (/TcsLink/FlagType)
    pub given_known: bool,
    /// `/TcsLink/GivenTime` (/TcsLink/U64Type)
    pub given_time: u64,
    /// `/TcsLink/GivenLength` (/TcsLink/U8Type)
    pub given_length: u8,
    /// `/TcsLink/GivenTotal` (/TcsLink/U32Type)
    pub given_total: u32,
    /// `/TcsLink/GivenBytesShown` (/TcsLink/SampleBytesType)
    pub given_bytes_shown: pk::FixedBytes<8>,
}

impl QueryNodeSampleAnswer {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsLink/QueryNodeSampleAnswer` packet's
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

    /// Evaluates the alarms of this `/TcsLink/QueryNodeSampleAnswer` packet's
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

    /// Evaluates the MathAlgorithms that a `/TcsLink/QueryNodeSampleAnswer`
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
    /// `/TcsLink/QueryNodeSampleAnswer` packet's fields that has one.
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

impl Packet for QueryNodeSampleAnswer {
    const NAME: &'static str = "/TcsLink/QueryNodeSampleAnswer";
    const MAX_BYTES: usize = 62;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v1 = r.be(8, "Opcode")? as u8;
        let v2 = r.be(32, "Sequence")? as u32;
        let v3 = StatusType(r.be(8, "Status")? as i64);
        let v4 = r.be(64, "Timestamp")? as u64;
        if !((v1 as i128) == 52) {
            return Err(PacketError::Mismatch {
                container: "/TcsLink/QueryNodeSampleAnswer",
                criterion: "/TcsLink/Opcode == 52",
            });
        }
        let v24 = r.be(32, "Node")? as u32;
        let v25 = r.be(8, "TakenKnown")? != 0;
        let v26 = r.be(64, "TakenTime")? as u64;
        let v27 = r.be(8, "TakenLength")? as u8;
        let v28 = r.be(32, "TakenTotal")? as u32;
        let v29 = r.fixed_bytes::<8>(8, "TakenBytesShown")?;
        let v30 = r.be(8, "GivenKnown")? != 0;
        let v31 = r.be(64, "GivenTime")? as u64;
        let v32 = r.be(8, "GivenLength")? as u8;
        let v33 = r.be(32, "GivenTotal")? as u32;
        let v34 = r.fixed_bytes::<8>(8, "GivenBytesShown")?;
        Ok((
            QueryNodeSampleAnswer {
                sequence: v2,
                status: v3,
                timestamp: v4,
                node: v24,
                taken_known: v25,
                taken_time: v26,
                taken_length: v27,
                taken_total: v28,
                taken_bytes_shown: v29,
                given_known: v30,
                given_time: v31,
                given_length: v32,
                given_total: v33,
                given_bytes_shown: v34,
            },
            r.used(),
        ))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(8, pk::from_unsigned(52 as u64, 8, "Opcode")?)?;
        w.be(32, pk::from_unsigned(self.sequence as u64, 32, "Sequence")?)?;
        w.be(
            8,
            pk::from_signed(self.status.0, 8, IntEncoding::Unsigned, "Status")?,
        )?;
        w.be(
            64,
            pk::from_unsigned(self.timestamp as u64, 64, "Timestamp")?,
        )?;
        w.be(32, pk::from_unsigned(self.node as u64, 32, "Node")?)?;
        w.be(8, self.taken_known as u64)?;
        w.be(
            64,
            pk::from_unsigned(self.taken_time as u64, 64, "TakenTime")?,
        )?;
        w.be(
            8,
            pk::from_unsigned(self.taken_length as u64, 8, "TakenLength")?,
        )?;
        w.be(
            32,
            pk::from_unsigned(self.taken_total as u64, 32, "TakenTotal")?,
        )?;
        pk::write_binary(w, &self.taken_bytes_shown, 8, "TakenBytesShown")?;
        w.be(8, self.given_known as u64)?;
        w.be(
            64,
            pk::from_unsigned(self.given_time as u64, 64, "GivenTime")?,
        )?;
        w.be(
            8,
            pk::from_unsigned(self.given_length as u64, 8, "GivenLength")?,
        )?;
        w.be(
            32,
            pk::from_unsigned(self.given_total as u64, 32, "GivenTotal")?,
        )?;
        pk::write_binary(w, &self.given_bytes_shown, 8, "GivenBytesShown")?;
        Ok(())
    }
}

impl fmt::Display for QueryNodeSampleAnswer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QueryNodeSampleAnswer{")?;
        f.write_str("sequence=")?;
        write!(f, "{}", self.sequence)?;
        f.write_str(", status=")?;
        write!(f, "{}", self.status)?;
        f.write_str(", timestamp=")?;
        write!(f, "{}", self.timestamp)?;
        f.write_str(", node=")?;
        write!(f, "{}", self.node)?;
        f.write_str(", taken_known=")?;
        write!(f, "{}", self.taken_known)?;
        f.write_str(", taken_time=")?;
        write!(f, "{}", self.taken_time)?;
        f.write_str(", taken_length=")?;
        write!(f, "{}", self.taken_length)?;
        f.write_str(", taken_total=")?;
        write!(f, "{}", self.taken_total)?;
        f.write_str(", taken_bytes_shown=")?;
        pk::describe_bytes(&self.taken_bytes_shown, f)?;
        f.write_str(", given_known=")?;
        write!(f, "{}", self.given_known)?;
        f.write_str(", given_time=")?;
        write!(f, "{}", self.given_time)?;
        f.write_str(", given_length=")?;
        write!(f, "{}", self.given_length)?;
        f.write_str(", given_total=")?;
        write!(f, "{}", self.given_total)?;
        f.write_str(", given_bytes_shown=")?;
        pk::describe_bytes(&self.given_bytes_shown, f)?;
        f.write_char('}')
    }
}

/// Sequence container `/TcsLink/QueryThreadsAnswer`.
///
/// Fixed by its inheritance: `Opcode` = 53.
///
/// `ThreadsTold` gives the size of `Threads`: computed from its length when
/// encoding.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct QueryThreadsAnswer {
    /// `/TcsLink/Sequence` (/TcsLink/U32Type)
    pub sequence: u32,
    /// `/TcsLink/Status` (/TcsLink/StatusType)
    pub status: StatusType,
    /// `/TcsLink/Timestamp` (/TcsLink/U64Type)
    pub timestamp: u64,
    /// `/TcsLink/MappedBytes` (/TcsLink/U64Type)
    pub mapped_bytes: u64,
    /// `/TcsLink/ResidentBytes` (/TcsLink/U64Type)
    pub resident_bytes: u64,
    /// `/TcsLink/LockedBytes` (/TcsLink/U64Type)
    pub locked_bytes: u64,
    /// `/TcsLink/LockLimitBytes` (/TcsLink/U64Type)
    pub lock_limit_bytes: u64,
    /// `/TcsLink/CodeBytes` (/TcsLink/U64Type)
    pub code_bytes: u64,
    /// `/TcsLink/LibraryBytes` (/TcsLink/U64Type)
    pub library_bytes: u64,
    /// `/TcsLink/MainStackBytes` (/TcsLink/U64Type)
    pub main_stack_bytes: u64,
    /// `/TcsLink/HeapInUseBytes` (/TcsLink/U64Type)
    pub heap_in_use_bytes: u64,
    /// `/TcsLink/HeapFreeBytes` (/TcsLink/U64Type)
    pub heap_free_bytes: u64,
    /// `/TcsLink/LargeBlockBytes` (/TcsLink/U64Type)
    pub large_block_bytes: u64,
    /// `/TcsLink/FirstThread` (/TcsLink/U32Type)
    pub first_thread: u32,
    /// `/TcsLink/ThreadTotal` (/TcsLink/U32Type)
    pub thread_total: u32,
    /// `/TcsLink/Threads` (/TcsLink/ThreadsType)
    pub threads: pk::FixedVec<ThreadType, 32>,
}

impl QueryThreadsAnswer {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsLink/QueryThreadsAnswer` packet's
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

    /// Evaluates the alarms of this `/TcsLink/QueryThreadsAnswer` packet's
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

    /// Evaluates the MathAlgorithms that a `/TcsLink/QueryThreadsAnswer` packet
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
    /// `/TcsLink/QueryThreadsAnswer` packet's fields that has one.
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

impl Packet for QueryThreadsAnswer {
    const NAME: &'static str = "/TcsLink/QueryThreadsAnswer";
    const MAX_BYTES: usize = 647;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v1 = r.be(8, "Opcode")? as u8;
        let v2 = r.be(32, "Sequence")? as u32;
        let v3 = StatusType(r.be(8, "Status")? as i64);
        let v4 = r.be(64, "Timestamp")? as u64;
        if !((v1 as i128) == 53) {
            return Err(PacketError::Mismatch {
                container: "/TcsLink/QueryThreadsAnswer",
                criterion: "/TcsLink/Opcode == 53",
            });
        }
        let v35 = r.be(64, "MappedBytes")? as u64;
        let v36 = r.be(64, "ResidentBytes")? as u64;
        let v37 = r.be(64, "LockedBytes")? as u64;
        let v38 = r.be(64, "LockLimitBytes")? as u64;
        let v39 = r.be(64, "CodeBytes")? as u64;
        let v40 = r.be(64, "LibraryBytes")? as u64;
        let v41 = r.be(64, "MainStackBytes")? as u64;
        let v42 = r.be(64, "HeapInUseBytes")? as u64;
        let v43 = r.be(64, "HeapFreeBytes")? as u64;
        let v44 = r.be(64, "LargeBlockBytes")? as u64;
        let v45 = r.be(32, "FirstThread")? as u32;
        let v46 = r.be(32, "ThreadTotal")? as u32;
        let v47 = {
            let v = r.be(8, "ThreadsTold")? as u8;
            if !(v as i128 <= 32i128) {
                return Err(PacketError::OutOfRange {
                    field: "ThreadsTold",
                });
            }
            v
        };
        let v48 = {
            let n = pk::dynamic_size(v47 as f64, 1.0, 0.0, 1, 32, "Threads")?;
            let mut a = pk::FixedVec::<ThreadType, 32>::new();
            for i in 0..n {
                if a.push(ThreadType {
                    role: ThreadRoleType(r.be(8, "Threads")? as i64),
                    node: r.be(32, "Threads")? as u32,
                    stack_bytes: r.be(32, "Threads")? as u32,
                    deepest_bytes: r.be(32, "Threads")? as u32,
                    built_bytes: r.be(32, "Threads")? as u32,
                })
                .is_err()
                {
                    return Err(PacketError::BadSize { field: "Threads" });
                }
            }
            a
        };
        Ok((
            QueryThreadsAnswer {
                sequence: v2,
                status: v3,
                timestamp: v4,
                mapped_bytes: v35,
                resident_bytes: v36,
                locked_bytes: v37,
                lock_limit_bytes: v38,
                code_bytes: v39,
                library_bytes: v40,
                main_stack_bytes: v41,
                heap_in_use_bytes: v42,
                heap_free_bytes: v43,
                large_block_bytes: v44,
                first_thread: v45,
                thread_total: v46,
                threads: v48,
            },
            r.used(),
        ))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        let d47 = u8::try_from(pk::size_source(
            self.threads.len(),
            1.0,
            0.0,
            1,
            1,
            "Threads",
        )?)
        .map_err(|_| PacketError::OutOfRange {
            field: "ThreadsTold",
        })?;
        w.be(8, pk::from_unsigned(53 as u64, 8, "Opcode")?)?;
        w.be(32, pk::from_unsigned(self.sequence as u64, 32, "Sequence")?)?;
        w.be(
            8,
            pk::from_signed(self.status.0, 8, IntEncoding::Unsigned, "Status")?,
        )?;
        w.be(
            64,
            pk::from_unsigned(self.timestamp as u64, 64, "Timestamp")?,
        )?;
        w.be(
            64,
            pk::from_unsigned(self.mapped_bytes as u64, 64, "MappedBytes")?,
        )?;
        w.be(
            64,
            pk::from_unsigned(self.resident_bytes as u64, 64, "ResidentBytes")?,
        )?;
        w.be(
            64,
            pk::from_unsigned(self.locked_bytes as u64, 64, "LockedBytes")?,
        )?;
        w.be(
            64,
            pk::from_unsigned(
                self.lock_limit_bytes as u64,
                64,
                "LockLimitBytes",
            )?,
        )?;
        w.be(
            64,
            pk::from_unsigned(self.code_bytes as u64, 64, "CodeBytes")?,
        )?;
        w.be(
            64,
            pk::from_unsigned(self.library_bytes as u64, 64, "LibraryBytes")?,
        )?;
        w.be(
            64,
            pk::from_unsigned(
                self.main_stack_bytes as u64,
                64,
                "MainStackBytes",
            )?,
        )?;
        w.be(
            64,
            pk::from_unsigned(
                self.heap_in_use_bytes as u64,
                64,
                "HeapInUseBytes",
            )?,
        )?;
        w.be(
            64,
            pk::from_unsigned(
                self.heap_free_bytes as u64,
                64,
                "HeapFreeBytes",
            )?,
        )?;
        w.be(
            64,
            pk::from_unsigned(
                self.large_block_bytes as u64,
                64,
                "LargeBlockBytes",
            )?,
        )?;
        w.be(
            32,
            pk::from_unsigned(self.first_thread as u64, 32, "FirstThread")?,
        )?;
        w.be(
            32,
            pk::from_unsigned(self.thread_total as u64, 32, "ThreadTotal")?,
        )?;
        w.be(8, pk::from_unsigned(d47 as u64, 8, "ThreadsTold")?)?;
        {
            let n = pk::dynamic_size(d47 as f64, 1.0, 0.0, 1, 32, "Threads")?;
            if self.threads.len() != n {
                return Err(PacketError::BadSize { field: "Threads" });
            }
            for (i, e) in self.threads.iter().enumerate() {
                {
                    w.be(
                        8,
                        pk::from_signed(
                            e.role.0,
                            8,
                            IntEncoding::Unsigned,
                            "Threads",
                        )?,
                    )?;
                    w.be(32, pk::from_unsigned(e.node as u64, 32, "Threads")?)?;
                    w.be(
                        32,
                        pk::from_unsigned(e.stack_bytes as u64, 32, "Threads")?,
                    )?;
                    w.be(
                        32,
                        pk::from_unsigned(
                            e.deepest_bytes as u64,
                            32,
                            "Threads",
                        )?,
                    )?;
                    w.be(
                        32,
                        pk::from_unsigned(e.built_bytes as u64, 32, "Threads")?,
                    )?;
                }
            }
        }
        Ok(())
    }
}

impl fmt::Display for QueryThreadsAnswer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QueryThreadsAnswer{")?;
        f.write_str("sequence=")?;
        write!(f, "{}", self.sequence)?;
        f.write_str(", status=")?;
        write!(f, "{}", self.status)?;
        f.write_str(", timestamp=")?;
        write!(f, "{}", self.timestamp)?;
        f.write_str(", mapped_bytes=")?;
        write!(f, "{}", self.mapped_bytes)?;
        f.write_str(", resident_bytes=")?;
        write!(f, "{}", self.resident_bytes)?;
        f.write_str(", locked_bytes=")?;
        write!(f, "{}", self.locked_bytes)?;
        f.write_str(", lock_limit_bytes=")?;
        write!(f, "{}", self.lock_limit_bytes)?;
        f.write_str(", code_bytes=")?;
        write!(f, "{}", self.code_bytes)?;
        f.write_str(", library_bytes=")?;
        write!(f, "{}", self.library_bytes)?;
        f.write_str(", main_stack_bytes=")?;
        write!(f, "{}", self.main_stack_bytes)?;
        f.write_str(", heap_in_use_bytes=")?;
        write!(f, "{}", self.heap_in_use_bytes)?;
        f.write_str(", heap_free_bytes=")?;
        write!(f, "{}", self.heap_free_bytes)?;
        f.write_str(", large_block_bytes=")?;
        write!(f, "{}", self.large_block_bytes)?;
        f.write_str(", first_thread=")?;
        write!(f, "{}", self.first_thread)?;
        f.write_str(", thread_total=")?;
        write!(f, "{}", self.thread_total)?;
        f.write_str(", threads=")?;
        {
            f.write_char('[')?;
            for (i, e) in (self.threads).iter().enumerate() {
                if i > 0 {
                    f.write_str(", ")?;
                }
                {
                    f.write_char('{')?;
                    f.write_str("role=")?;
                    write!(f, "{}", (e).role)?;
                    f.write_str(", node=")?;
                    write!(f, "{}", (e).node)?;
                    f.write_str(", stack_bytes=")?;
                    write!(f, "{}", (e).stack_bytes)?;
                    f.write_str(", deepest_bytes=")?;
                    write!(f, "{}", (e).deepest_bytes)?;
                    f.write_str(", built_bytes=")?;
                    write!(f, "{}", (e).built_bytes)?;
                    f.write_char('}')?
                };
            }
            f.write_char(']')?
        };
        f.write_char('}')
    }
}

/// Sequence container `/TcsLink/QueryConsolidatorAnswer`.
///
/// Fixed by its inheritance: `Opcode` = 54.
///
/// `InputsTold` gives the size of `Inputs`: computed from its length when
/// encoding.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct QueryConsolidatorAnswer {
    /// `/TcsLink/Sequence` (/TcsLink/U32Type)
    pub sequence: u32,
    /// `/TcsLink/Status` (/TcsLink/StatusType)
    pub status: StatusType,
    /// `/TcsLink/Timestamp` (/TcsLink/U64Type)
    pub timestamp: u64,
    /// `/TcsLink/Node` (/TcsLink/U32Type)
    pub node: u32,
    /// `/TcsLink/Sent` (/TcsLink/U64Type)
    pub sent: u64,
    /// `/TcsLink/SentAllNew` (/TcsLink/U64Type)
    pub sent_all_new: u64,
    /// `/TcsLink/SentInterval` (/TcsLink/U64Type)
    pub sent_interval: u64,
    /// `/TcsLink/SentMoc` (/TcsLink/U64Type)
    pub sent_moc: u64,
    /// `/TcsLink/Refused` (/TcsLink/U64Type)
    pub refused: u64,
    /// `/TcsLink/FirstInput` (/TcsLink/U32Type)
    pub first_input: u32,
    /// `/TcsLink/InputTotal` (/TcsLink/U32Type)
    pub input_total: u32,
    /// `/TcsLink/Inputs` (/TcsLink/InputsCountsType)
    pub inputs: pk::FixedVec<InputCountsType, 32>,
}

impl QueryConsolidatorAnswer {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsLink/QueryConsolidatorAnswer` packet's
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

    /// Evaluates the alarms of this `/TcsLink/QueryConsolidatorAnswer` packet's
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

    /// Evaluates the MathAlgorithms that a `/TcsLink/QueryConsolidatorAnswer`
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
    /// `/TcsLink/QueryConsolidatorAnswer` packet's fields that has one.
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

impl Packet for QueryConsolidatorAnswer {
    const NAME: &'static str = "/TcsLink/QueryConsolidatorAnswer";
    const MAX_BYTES: usize = 579;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v1 = r.be(8, "Opcode")? as u8;
        let v2 = r.be(32, "Sequence")? as u32;
        let v3 = StatusType(r.be(8, "Status")? as i64);
        let v4 = r.be(64, "Timestamp")? as u64;
        if !((v1 as i128) == 54) {
            return Err(PacketError::Mismatch {
                container: "/TcsLink/QueryConsolidatorAnswer",
                criterion: "/TcsLink/Opcode == 54",
            });
        }
        let v49 = r.be(32, "Node")? as u32;
        let v50 = r.be(64, "Sent")? as u64;
        let v51 = r.be(64, "SentAllNew")? as u64;
        let v52 = r.be(64, "SentInterval")? as u64;
        let v53 = r.be(64, "SentMoc")? as u64;
        let v54 = r.be(64, "Refused")? as u64;
        let v55 = r.be(32, "FirstInput")? as u32;
        let v56 = r.be(32, "InputTotal")? as u32;
        let v57 = {
            let v = r.be(8, "InputsTold")? as u8;
            if !(v as i128 <= 32i128) {
                return Err(PacketError::OutOfRange {
                    field: "InputsTold",
                });
            }
            v
        };
        let v58 = {
            let n = pk::dynamic_size(v57 as f64, 1.0, 0.0, 1, 32, "Inputs")?;
            let mut a = pk::FixedVec::<InputCountsType, 32>::new();
            for i in 0..n {
                if a.push(InputCountsType {
                    times_held: r.be(64, "Inputs")? as u64,
                    times_none: r.be(64, "Inputs")? as u64,
                })
                .is_err()
                {
                    return Err(PacketError::BadSize { field: "Inputs" });
                }
            }
            a
        };
        Ok((
            QueryConsolidatorAnswer {
                sequence: v2,
                status: v3,
                timestamp: v4,
                node: v49,
                sent: v50,
                sent_all_new: v51,
                sent_interval: v52,
                sent_moc: v53,
                refused: v54,
                first_input: v55,
                input_total: v56,
                inputs: v58,
            },
            r.used(),
        ))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        let d57 = u8::try_from(pk::size_source(
            self.inputs.len(),
            1.0,
            0.0,
            1,
            1,
            "Inputs",
        )?)
        .map_err(|_| PacketError::OutOfRange {
            field: "InputsTold",
        })?;
        w.be(8, pk::from_unsigned(54 as u64, 8, "Opcode")?)?;
        w.be(32, pk::from_unsigned(self.sequence as u64, 32, "Sequence")?)?;
        w.be(
            8,
            pk::from_signed(self.status.0, 8, IntEncoding::Unsigned, "Status")?,
        )?;
        w.be(
            64,
            pk::from_unsigned(self.timestamp as u64, 64, "Timestamp")?,
        )?;
        w.be(32, pk::from_unsigned(self.node as u64, 32, "Node")?)?;
        w.be(64, pk::from_unsigned(self.sent as u64, 64, "Sent")?)?;
        w.be(
            64,
            pk::from_unsigned(self.sent_all_new as u64, 64, "SentAllNew")?,
        )?;
        w.be(
            64,
            pk::from_unsigned(self.sent_interval as u64, 64, "SentInterval")?,
        )?;
        w.be(64, pk::from_unsigned(self.sent_moc as u64, 64, "SentMoc")?)?;
        w.be(64, pk::from_unsigned(self.refused as u64, 64, "Refused")?)?;
        w.be(
            32,
            pk::from_unsigned(self.first_input as u64, 32, "FirstInput")?,
        )?;
        w.be(
            32,
            pk::from_unsigned(self.input_total as u64, 32, "InputTotal")?,
        )?;
        w.be(8, pk::from_unsigned(d57 as u64, 8, "InputsTold")?)?;
        {
            let n = pk::dynamic_size(d57 as f64, 1.0, 0.0, 1, 32, "Inputs")?;
            if self.inputs.len() != n {
                return Err(PacketError::BadSize { field: "Inputs" });
            }
            for (i, e) in self.inputs.iter().enumerate() {
                {
                    w.be(
                        64,
                        pk::from_unsigned(e.times_held as u64, 64, "Inputs")?,
                    )?;
                    w.be(
                        64,
                        pk::from_unsigned(e.times_none as u64, 64, "Inputs")?,
                    )?;
                }
            }
        }
        Ok(())
    }
}

impl fmt::Display for QueryConsolidatorAnswer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QueryConsolidatorAnswer{")?;
        f.write_str("sequence=")?;
        write!(f, "{}", self.sequence)?;
        f.write_str(", status=")?;
        write!(f, "{}", self.status)?;
        f.write_str(", timestamp=")?;
        write!(f, "{}", self.timestamp)?;
        f.write_str(", node=")?;
        write!(f, "{}", self.node)?;
        f.write_str(", sent=")?;
        write!(f, "{}", self.sent)?;
        f.write_str(", sent_all_new=")?;
        write!(f, "{}", self.sent_all_new)?;
        f.write_str(", sent_interval=")?;
        write!(f, "{}", self.sent_interval)?;
        f.write_str(", sent_moc=")?;
        write!(f, "{}", self.sent_moc)?;
        f.write_str(", refused=")?;
        write!(f, "{}", self.refused)?;
        f.write_str(", first_input=")?;
        write!(f, "{}", self.first_input)?;
        f.write_str(", input_total=")?;
        write!(f, "{}", self.input_total)?;
        f.write_str(", inputs=")?;
        {
            f.write_char('[')?;
            for (i, e) in (self.inputs).iter().enumerate() {
                if i > 0 {
                    f.write_str(", ")?;
                }
                {
                    f.write_char('{')?;
                    f.write_str("times_held=")?;
                    write!(f, "{}", (e).times_held)?;
                    f.write_str(", times_none=")?;
                    write!(f, "{}", (e).times_none)?;
                    f.write_char('}')?
                };
            }
            f.write_char(']')?
        };
        f.write_char('}')
    }
}

/// Sequence container `/TcsLink/QueryStatusAnswer`.
///
/// Fixed by its inheritance: `Opcode` = 55.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct QueryStatusAnswer {
    /// `/TcsLink/Sequence` (/TcsLink/U32Type)
    pub sequence: u32,
    /// `/TcsLink/Status` (/TcsLink/StatusType)
    pub status: StatusType,
    /// `/TcsLink/Timestamp` (/TcsLink/U64Type)
    pub timestamp: u64,
    /// `/TcsLink/Segsend` (/TcsLink/ErrorNumberType)
    pub segsend: ErrorNumberType,
    /// `/TcsLink/Signals` (/TcsLink/ErrorNumberType)
    pub signals: ErrorNumberType,
    /// `/TcsLink/Nodes` (/TcsLink/ErrorNumberType)
    pub nodes: ErrorNumberType,
}

impl QueryStatusAnswer {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsLink/QueryStatusAnswer` packet's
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

    /// Evaluates the alarms of this `/TcsLink/QueryStatusAnswer` packet's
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

    /// Evaluates the MathAlgorithms that a `/TcsLink/QueryStatusAnswer` packet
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
    /// `/TcsLink/QueryStatusAnswer` packet's fields that has one.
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

impl Packet for QueryStatusAnswer {
    const NAME: &'static str = "/TcsLink/QueryStatusAnswer";
    const MAX_BYTES: usize = 20;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v1 = r.be(8, "Opcode")? as u8;
        let v2 = r.be(32, "Sequence")? as u32;
        let v3 = StatusType(r.be(8, "Status")? as i64);
        let v4 = r.be(64, "Timestamp")? as u64;
        if !((v1 as i128) == 55) {
            return Err(PacketError::Mismatch {
                container: "/TcsLink/QueryStatusAnswer",
                criterion: "/TcsLink/Opcode == 55",
            });
        }
        let v59 = ErrorNumberType(r.be(16, "Segsend")? as i64);
        let v60 = ErrorNumberType(r.be(16, "Signals")? as i64);
        let v61 = ErrorNumberType(r.be(16, "Nodes")? as i64);
        Ok((
            QueryStatusAnswer {
                sequence: v2,
                status: v3,
                timestamp: v4,
                segsend: v59,
                signals: v60,
                nodes: v61,
            },
            r.used(),
        ))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(8, pk::from_unsigned(55 as u64, 8, "Opcode")?)?;
        w.be(32, pk::from_unsigned(self.sequence as u64, 32, "Sequence")?)?;
        w.be(
            8,
            pk::from_signed(self.status.0, 8, IntEncoding::Unsigned, "Status")?,
        )?;
        w.be(
            64,
            pk::from_unsigned(self.timestamp as u64, 64, "Timestamp")?,
        )?;
        w.be(
            16,
            pk::from_signed(
                self.segsend.0,
                16,
                IntEncoding::Unsigned,
                "Segsend",
            )?,
        )?;
        w.be(
            16,
            pk::from_signed(
                self.signals.0,
                16,
                IntEncoding::Unsigned,
                "Signals",
            )?,
        )?;
        w.be(
            16,
            pk::from_signed(self.nodes.0, 16, IntEncoding::Unsigned, "Nodes")?,
        )?;
        Ok(())
    }
}

impl fmt::Display for QueryStatusAnswer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QueryStatusAnswer{")?;
        f.write_str("sequence=")?;
        write!(f, "{}", self.sequence)?;
        f.write_str(", status=")?;
        write!(f, "{}", self.status)?;
        f.write_str(", timestamp=")?;
        write!(f, "{}", self.timestamp)?;
        f.write_str(", segsend=")?;
        write!(f, "{}", self.segsend)?;
        f.write_str(", signals=")?;
        write!(f, "{}", self.signals)?;
        f.write_str(", nodes=")?;
        write!(f, "{}", self.nodes)?;
        f.write_char('}')
    }
}

/// Meta-command `/TcsLink/Ping`.
///
/// Fixed by its inheritance: `Opcode` = 1.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Ping {
    /// `/TcsLink/TcsCommand#Sequence` (/TcsLink/U32Arg)
    pub sequence: u32,
}

impl Ping {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsLink/Ping` packet's values. Alarms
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

    /// Evaluates the alarms of this `/TcsLink/Ping` packet's values like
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

    /// Evaluates the MathAlgorithms that a `/TcsLink/Ping` packet triggers,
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

    /// Evaluates the ValidityCondition of each of this `/TcsLink/Ping` packet's
    /// fields that has one.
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

impl Packet for Ping {
    const NAME: &'static str = "/TcsLink/Ping";
    const MAX_BYTES: usize = 5;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v62 = r.be(8, "Opcode")? as u8;
        let v63 = r.be(32, "Sequence")? as u32;
        if !((v62 as i128) == 1) {
            return Err(PacketError::Mismatch {
                container: "/TcsLink/Ping",
                criterion: "Opcode = 1",
            });
        }
        Ok((Ping { sequence: v63 }, r.used()))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(8, pk::from_unsigned(1 as u64, 8, "Opcode")?)?;
        w.be(32, pk::from_unsigned(self.sequence as u64, 32, "Sequence")?)?;
        Ok(())
    }
}

impl fmt::Display for Ping {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Ping{")?;
        f.write_str("sequence=")?;
        write!(f, "{}", self.sequence)?;
        f.write_char('}')
    }
}

/// Meta-command `/TcsLink/StartNode`.
///
/// Fixed by its inheritance: `Opcode` = 48.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StartNode {
    /// `/TcsLink/TcsCommand#Sequence` (/TcsLink/U32Arg)
    pub sequence: u32,
    /// `/TcsLink/StartNode#Node` (/TcsLink/U32Arg)
    pub node: u32,
}

impl StartNode {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsLink/StartNode` packet's values.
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

    /// Evaluates the alarms of this `/TcsLink/StartNode` packet's values like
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

    /// Evaluates the MathAlgorithms that a `/TcsLink/StartNode` packet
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

    /// Evaluates the ValidityCondition of each of this `/TcsLink/StartNode`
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

impl Packet for StartNode {
    const NAME: &'static str = "/TcsLink/StartNode";
    const MAX_BYTES: usize = 9;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v62 = r.be(8, "Opcode")? as u8;
        let v63 = r.be(32, "Sequence")? as u32;
        if !((v62 as i128) == 48) {
            return Err(PacketError::Mismatch {
                container: "/TcsLink/StartNode",
                criterion: "Opcode = 48",
            });
        }
        let v64 = r.be(32, "Node")? as u32;
        Ok((
            StartNode {
                sequence: v63,
                node: v64,
            },
            r.used(),
        ))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(8, pk::from_unsigned(48 as u64, 8, "Opcode")?)?;
        w.be(32, pk::from_unsigned(self.sequence as u64, 32, "Sequence")?)?;
        w.be(32, pk::from_unsigned(self.node as u64, 32, "Node")?)?;
        Ok(())
    }
}

impl fmt::Display for StartNode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StartNode{")?;
        f.write_str("sequence=")?;
        write!(f, "{}", self.sequence)?;
        f.write_str(", node=")?;
        write!(f, "{}", self.node)?;
        f.write_char('}')
    }
}

/// Meta-command `/TcsLink/StopNode`.
///
/// Fixed by its inheritance: `Opcode` = 49.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StopNode {
    /// `/TcsLink/TcsCommand#Sequence` (/TcsLink/U32Arg)
    pub sequence: u32,
    /// `/TcsLink/StopNode#Node` (/TcsLink/U32Arg)
    pub node: u32,
}

impl StopNode {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsLink/StopNode` packet's values. Alarms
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

    /// Evaluates the alarms of this `/TcsLink/StopNode` packet's values like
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

    /// Evaluates the MathAlgorithms that a `/TcsLink/StopNode` packet triggers,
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

    /// Evaluates the ValidityCondition of each of this `/TcsLink/StopNode`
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

impl Packet for StopNode {
    const NAME: &'static str = "/TcsLink/StopNode";
    const MAX_BYTES: usize = 9;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v62 = r.be(8, "Opcode")? as u8;
        let v63 = r.be(32, "Sequence")? as u32;
        if !((v62 as i128) == 49) {
            return Err(PacketError::Mismatch {
                container: "/TcsLink/StopNode",
                criterion: "Opcode = 49",
            });
        }
        let v65 = r.be(32, "Node")? as u32;
        Ok((
            StopNode {
                sequence: v63,
                node: v65,
            },
            r.used(),
        ))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(8, pk::from_unsigned(49 as u64, 8, "Opcode")?)?;
        w.be(32, pk::from_unsigned(self.sequence as u64, 32, "Sequence")?)?;
        w.be(32, pk::from_unsigned(self.node as u64, 32, "Node")?)?;
        Ok(())
    }
}

impl fmt::Display for StopNode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StopNode{")?;
        f.write_str("sequence=")?;
        write!(f, "{}", self.sequence)?;
        f.write_str(", node=")?;
        write!(f, "{}", self.node)?;
        f.write_char('}')
    }
}

/// Meta-command `/TcsLink/SetNode`.
///
/// Fixed by its inheritance: `Opcode` = 50.
///
/// `ValueLength` gives the size of `Value`: computed from its length when
/// encoding.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SetNode {
    /// `/TcsLink/TcsCommand#Sequence` (/TcsLink/U32Arg)
    pub sequence: u32,
    /// `/TcsLink/SetNode#Node` (/TcsLink/U32Arg)
    pub node: u32,
    /// `/TcsLink/SetNode#Attribute` (/TcsLink/AttributeArg)
    pub attribute: pk::FixedString<64>,
    /// `/TcsLink/SetNode#Value` (/TcsLink/ValueArg)
    pub value_: pk::FixedBytes<256>,
}

impl SetNode {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsLink/SetNode` packet's values. Alarms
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

    /// Evaluates the alarms of this `/TcsLink/SetNode` packet's values like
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

    /// Evaluates the MathAlgorithms that a `/TcsLink/SetNode` packet triggers,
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

    /// Evaluates the ValidityCondition of each of this `/TcsLink/SetNode`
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

impl Packet for SetNode {
    const NAME: &'static str = "/TcsLink/SetNode";
    const MAX_BYTES: usize = 332;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v62 = r.be(8, "Opcode")? as u8;
        let v63 = r.be(32, "Sequence")? as u32;
        if !((v62 as i128) == 50) {
            return Err(PacketError::Mismatch {
                container: "/TcsLink/SetNode",
                criterion: "Opcode = 50",
            });
        }
        let v66 = r.be(32, "Node")? as u32;
        let v67 = pk::read_fixed_string::<64, 65>(
            &mut r,
            &StringSpec {
                fixed_bits: None,
                max_bits: 520,
                terminator: None,
                size_tag_bits: 8,
                charset: pk::Charset::Utf8,
            },
            "Attribute",
        )?;
        let v68 = {
            let v = r.be(16, "ValueLength")? as u16;
            if !(v as i128 <= 256i128) {
                return Err(PacketError::OutOfRange {
                    field: "ValueLength",
                });
            }
            v
        };
        let v69 = r.fixed_bytes::<256>(
            pk::dynamic_size(v68 as f64, 8.0, 0.0, 8, 256, "Value")?,
            "Value",
        )?;
        Ok((
            SetNode {
                sequence: v63,
                node: v66,
                attribute: v67,
                value_: v69,
            },
            r.used(),
        ))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        let d68 = u16::try_from(pk::size_source(
            self.value_.len(),
            8.0,
            0.0,
            8,
            1,
            "Value",
        )?)
        .map_err(|_| PacketError::OutOfRange {
            field: "ValueLength",
        })?;
        w.be(8, pk::from_unsigned(50 as u64, 8, "Opcode")?)?;
        w.be(32, pk::from_unsigned(self.sequence as u64, 32, "Sequence")?)?;
        w.be(32, pk::from_unsigned(self.node as u64, 32, "Node")?)?;
        pk::write_string(
            w,
            &StringSpec {
                fixed_bits: None,
                max_bits: 520,
                terminator: None,
                size_tag_bits: 8,
                charset: pk::Charset::Utf8,
            },
            &self.attribute,
            "Attribute",
        )?;
        w.be(16, pk::from_unsigned(d68 as u64, 16, "ValueLength")?)?;
        {
            let n = pk::dynamic_size(d68 as f64, 8.0, 0.0, 8, 256, "Value")?;
            if self.value_.len() != n {
                return Err(PacketError::BadSize { field: "Value" });
            }
            w.bytes(&self.value_)?;
        }
        Ok(())
    }
}

impl fmt::Display for SetNode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SetNode{")?;
        f.write_str("sequence=")?;
        write!(f, "{}", self.sequence)?;
        f.write_str(", node=")?;
        write!(f, "{}", self.node)?;
        f.write_str(", attribute=")?;
        pk::describe_str(&self.attribute, f)?;
        f.write_str(", value_=")?;
        pk::describe_bytes(&self.value_, f)?;
        f.write_char('}')
    }
}

/// Meta-command `/TcsLink/QueryNode`.
///
/// Fixed by its inheritance: `Opcode` = 51.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct QueryNode {
    /// `/TcsLink/TcsCommand#Sequence` (/TcsLink/U32Arg)
    pub sequence: u32,
    /// `/TcsLink/QueryNode#Node` (/TcsLink/U32Arg)
    pub node: u32,
}

impl QueryNode {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsLink/QueryNode` packet's values.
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

    /// Evaluates the alarms of this `/TcsLink/QueryNode` packet's values like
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

    /// Evaluates the MathAlgorithms that a `/TcsLink/QueryNode` packet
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

    /// Evaluates the ValidityCondition of each of this `/TcsLink/QueryNode`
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

impl Packet for QueryNode {
    const NAME: &'static str = "/TcsLink/QueryNode";
    const MAX_BYTES: usize = 9;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v62 = r.be(8, "Opcode")? as u8;
        let v63 = r.be(32, "Sequence")? as u32;
        if !((v62 as i128) == 51) {
            return Err(PacketError::Mismatch {
                container: "/TcsLink/QueryNode",
                criterion: "Opcode = 51",
            });
        }
        let v70 = r.be(32, "Node")? as u32;
        Ok((
            QueryNode {
                sequence: v63,
                node: v70,
            },
            r.used(),
        ))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(8, pk::from_unsigned(51 as u64, 8, "Opcode")?)?;
        w.be(32, pk::from_unsigned(self.sequence as u64, 32, "Sequence")?)?;
        w.be(32, pk::from_unsigned(self.node as u64, 32, "Node")?)?;
        Ok(())
    }
}

impl fmt::Display for QueryNode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QueryNode{")?;
        f.write_str("sequence=")?;
        write!(f, "{}", self.sequence)?;
        f.write_str(", node=")?;
        write!(f, "{}", self.node)?;
        f.write_char('}')
    }
}

/// Meta-command `/TcsLink/QueryNodeSample`.
///
/// Fixed by its inheritance: `Opcode` = 52.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct QueryNodeSample {
    /// `/TcsLink/TcsCommand#Sequence` (/TcsLink/U32Arg)
    pub sequence: u32,
    /// `/TcsLink/QueryNodeSample#Node` (/TcsLink/U32Arg)
    pub node: u32,
}

impl QueryNodeSample {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsLink/QueryNodeSample` packet's values.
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

    /// Evaluates the alarms of this `/TcsLink/QueryNodeSample` packet's values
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

    /// Evaluates the MathAlgorithms that a `/TcsLink/QueryNodeSample` packet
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
    /// `/TcsLink/QueryNodeSample` packet's fields that has one.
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

impl Packet for QueryNodeSample {
    const NAME: &'static str = "/TcsLink/QueryNodeSample";
    const MAX_BYTES: usize = 9;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v62 = r.be(8, "Opcode")? as u8;
        let v63 = r.be(32, "Sequence")? as u32;
        if !((v62 as i128) == 52) {
            return Err(PacketError::Mismatch {
                container: "/TcsLink/QueryNodeSample",
                criterion: "Opcode = 52",
            });
        }
        let v71 = r.be(32, "Node")? as u32;
        Ok((
            QueryNodeSample {
                sequence: v63,
                node: v71,
            },
            r.used(),
        ))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(8, pk::from_unsigned(52 as u64, 8, "Opcode")?)?;
        w.be(32, pk::from_unsigned(self.sequence as u64, 32, "Sequence")?)?;
        w.be(32, pk::from_unsigned(self.node as u64, 32, "Node")?)?;
        Ok(())
    }
}

impl fmt::Display for QueryNodeSample {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QueryNodeSample{")?;
        f.write_str("sequence=")?;
        write!(f, "{}", self.sequence)?;
        f.write_str(", node=")?;
        write!(f, "{}", self.node)?;
        f.write_char('}')
    }
}

/// Meta-command `/TcsLink/QueryThreads`.
///
/// Fixed by its inheritance: `Opcode` = 53.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct QueryThreads {
    /// `/TcsLink/TcsCommand#Sequence` (/TcsLink/U32Arg)
    pub sequence: u32,
    /// `/TcsLink/QueryThreads#First` (/TcsLink/U32Arg)
    pub first: u32,
}

impl QueryThreads {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsLink/QueryThreads` packet's values.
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

    /// Evaluates the alarms of this `/TcsLink/QueryThreads` packet's values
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

    /// Evaluates the MathAlgorithms that a `/TcsLink/QueryThreads` packet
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

    /// Evaluates the ValidityCondition of each of this `/TcsLink/QueryThreads`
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

impl Packet for QueryThreads {
    const NAME: &'static str = "/TcsLink/QueryThreads";
    const MAX_BYTES: usize = 9;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v62 = r.be(8, "Opcode")? as u8;
        let v63 = r.be(32, "Sequence")? as u32;
        if !((v62 as i128) == 53) {
            return Err(PacketError::Mismatch {
                container: "/TcsLink/QueryThreads",
                criterion: "Opcode = 53",
            });
        }
        let v72 = r.be(32, "First")? as u32;
        Ok((
            QueryThreads {
                sequence: v63,
                first: v72,
            },
            r.used(),
        ))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(8, pk::from_unsigned(53 as u64, 8, "Opcode")?)?;
        w.be(32, pk::from_unsigned(self.sequence as u64, 32, "Sequence")?)?;
        w.be(32, pk::from_unsigned(self.first as u64, 32, "First")?)?;
        Ok(())
    }
}

impl fmt::Display for QueryThreads {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QueryThreads{")?;
        f.write_str("sequence=")?;
        write!(f, "{}", self.sequence)?;
        f.write_str(", first=")?;
        write!(f, "{}", self.first)?;
        f.write_char('}')
    }
}

/// Meta-command `/TcsLink/QueryConsolidator`.
///
/// Fixed by its inheritance: `Opcode` = 54.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct QueryConsolidator {
    /// `/TcsLink/TcsCommand#Sequence` (/TcsLink/U32Arg)
    pub sequence: u32,
    /// `/TcsLink/QueryConsolidator#Node` (/TcsLink/U32Arg)
    pub node: u32,
    /// `/TcsLink/QueryConsolidator#First` (/TcsLink/U32Arg)
    pub first: u32,
}

impl QueryConsolidator {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsLink/QueryConsolidator` packet's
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

    /// Evaluates the alarms of this `/TcsLink/QueryConsolidator` packet's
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

    /// Evaluates the MathAlgorithms that a `/TcsLink/QueryConsolidator` packet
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
    /// `/TcsLink/QueryConsolidator` packet's fields that has one.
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

impl Packet for QueryConsolidator {
    const NAME: &'static str = "/TcsLink/QueryConsolidator";
    const MAX_BYTES: usize = 13;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v62 = r.be(8, "Opcode")? as u8;
        let v63 = r.be(32, "Sequence")? as u32;
        if !((v62 as i128) == 54) {
            return Err(PacketError::Mismatch {
                container: "/TcsLink/QueryConsolidator",
                criterion: "Opcode = 54",
            });
        }
        let v73 = r.be(32, "Node")? as u32;
        let v74 = r.be(32, "First")? as u32;
        Ok((
            QueryConsolidator {
                sequence: v63,
                node: v73,
                first: v74,
            },
            r.used(),
        ))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(8, pk::from_unsigned(54 as u64, 8, "Opcode")?)?;
        w.be(32, pk::from_unsigned(self.sequence as u64, 32, "Sequence")?)?;
        w.be(32, pk::from_unsigned(self.node as u64, 32, "Node")?)?;
        w.be(32, pk::from_unsigned(self.first as u64, 32, "First")?)?;
        Ok(())
    }
}

impl fmt::Display for QueryConsolidator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QueryConsolidator{")?;
        f.write_str("sequence=")?;
        write!(f, "{}", self.sequence)?;
        f.write_str(", node=")?;
        write!(f, "{}", self.node)?;
        f.write_str(", first=")?;
        write!(f, "{}", self.first)?;
        f.write_char('}')
    }
}

/// Meta-command `/TcsLink/QueryStatus`.
///
/// Fixed by its inheritance: `Opcode` = 55.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct QueryStatus {
    /// `/TcsLink/TcsCommand#Sequence` (/TcsLink/U32Arg)
    pub sequence: u32,
}

impl QueryStatus {
    /// The most alarms the packet gives: one for each value with an
    /// alarm in no array, and the largest count of each array's
    /// elements with one.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsLink/QueryStatus` packet's values.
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

    /// Evaluates the alarms of this `/TcsLink/QueryStatus` packet's values like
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

    /// Evaluates the MathAlgorithms that a `/TcsLink/QueryStatus` packet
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

    /// Evaluates the ValidityCondition of each of this `/TcsLink/QueryStatus`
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

impl Packet for QueryStatus {
    const NAME: &'static str = "/TcsLink/QueryStatus";
    const MAX_BYTES: usize = 5;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v62 = r.be(8, "Opcode")? as u8;
        let v63 = r.be(32, "Sequence")? as u32;
        if !((v62 as i128) == 55) {
            return Err(PacketError::Mismatch {
                container: "/TcsLink/QueryStatus",
                criterion: "Opcode = 55",
            });
        }
        Ok((QueryStatus { sequence: v63 }, r.used()))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.be(8, pk::from_unsigned(55 as u64, 8, "Opcode")?)?;
        w.be(32, pk::from_unsigned(self.sequence as u64, 32, "Sequence")?)?;
        Ok(())
    }
}

impl fmt::Display for QueryStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QueryStatus{")?;
        f.write_str("sequence=")?;
        write!(f, "{}", self.sequence)?;
        f.write_char('}')
    }
}

/// Every concrete packet derived from `/TcsLink/AnswerLayout`.
#[derive(Debug, Clone, PartialEq)]
pub enum AnswerLayoutKind {
    PingAnswer(PingAnswer),
    StartNodeAnswer(StartNodeAnswer),
    StopNodeAnswer(StopNodeAnswer),
    SetNodeAnswer(SetNodeAnswer),
    QueryNodeAnswer(QueryNodeAnswer),
    QueryNodeSampleAnswer(QueryNodeSampleAnswer),
    QueryThreadsAnswer(QueryThreadsAnswer),
    QueryConsolidatorAnswer(QueryConsolidatorAnswer),
    QueryStatusAnswer(QueryStatusAnswer),
}

impl Packet for AnswerLayoutKind {
    const NAME: &'static str = "/TcsLink/AnswerLayout";
    const MAX_BYTES: usize = 647;

    /// Decodes the root's entries, then picks the first child (in
    /// document order) whose criteria match, recursively.
    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v1 = r.be(8, "Opcode")? as u8;
        let v2 = r.be(32, "Sequence")? as u32;
        let v3 = StatusType(r.be(8, "Status")? as i64);
        let v4 = r.be(64, "Timestamp")? as u64;
        if (v1 as i128) == 1 {
            return Ok((
                Self::PingAnswer(PingAnswer {
                    sequence: v2,
                    status: v3,
                    timestamp: v4,
                }),
                r.used(),
            ));
        }
        if (v1 as i128) == 48 {
            let v5 = r.be(32, "Node")? as u32;
            return Ok((
                Self::StartNodeAnswer(StartNodeAnswer {
                    sequence: v2,
                    status: v3,
                    timestamp: v4,
                    node: v5,
                }),
                r.used(),
            ));
        }
        if (v1 as i128) == 49 {
            let v6 = r.be(32, "Node")? as u32;
            return Ok((
                Self::StopNodeAnswer(StopNodeAnswer {
                    sequence: v2,
                    status: v3,
                    timestamp: v4,
                    node: v6,
                }),
                r.used(),
            ));
        }
        if (v1 as i128) == 50 {
            let v7 = r.be(32, "Node")? as u32;
            let v8 = pk::read_fixed_string::<160, 161>(
                &mut r,
                &StringSpec {
                    fixed_bits: None,
                    max_bits: 1288,
                    terminator: None,
                    size_tag_bits: 8,
                    charset: pk::Charset::Utf8,
                },
                "Reason",
            )?;
            return Ok((
                Self::SetNodeAnswer(SetNodeAnswer {
                    sequence: v2,
                    status: v3,
                    timestamp: v4,
                    node: v7,
                    reason: v8,
                }),
                r.used(),
            ));
        }
        if (v1 as i128) == 51 {
            let v9 = r.be(32, "Node")? as u32;
            let v10 = r.be(8, "Enabled")? != 0;
            let v11 = r.be(64, "TakenBytes")? as u64;
            let v12 = r.be(64, "Reads")? as u64;
            let v13 = r.be(64, "ReadsFailed")? as u64;
            let v14 = r.be(64, "GivenBytes")? as u64;
            let v15 = r.be(64, "Writes")? as u64;
            let v16 = r.be(64, "WritesFailed")? as u64;
            let v17 = r.be(64, "Dropped")? as u64;
            let v18 = r.be(64, "Asks")? as u64;
            let v19 = r.be(64, "AsksFailed")? as u64;
            let v20 = r.be(64, "Strangers")? as u64;
            let v21 = r.be(8, "MovedKnown")? != 0;
            let v22 = r.be(64, "LastMoved")? as u64;
            let v23 = ErrorNumberType(r.be(16, "Thread")? as i64);
            return Ok((
                Self::QueryNodeAnswer(QueryNodeAnswer {
                    sequence: v2,
                    status: v3,
                    timestamp: v4,
                    node: v9,
                    enabled: v10,
                    taken_bytes: v11,
                    reads: v12,
                    reads_failed: v13,
                    given_bytes: v14,
                    writes: v15,
                    writes_failed: v16,
                    dropped: v17,
                    asks: v18,
                    asks_failed: v19,
                    strangers: v20,
                    moved_known: v21,
                    last_moved: v22,
                    thread: v23,
                }),
                r.used(),
            ));
        }
        if (v1 as i128) == 52 {
            let v24 = r.be(32, "Node")? as u32;
            let v25 = r.be(8, "TakenKnown")? != 0;
            let v26 = r.be(64, "TakenTime")? as u64;
            let v27 = r.be(8, "TakenLength")? as u8;
            let v28 = r.be(32, "TakenTotal")? as u32;
            let v29 = r.fixed_bytes::<8>(8, "TakenBytesShown")?;
            let v30 = r.be(8, "GivenKnown")? != 0;
            let v31 = r.be(64, "GivenTime")? as u64;
            let v32 = r.be(8, "GivenLength")? as u8;
            let v33 = r.be(32, "GivenTotal")? as u32;
            let v34 = r.fixed_bytes::<8>(8, "GivenBytesShown")?;
            return Ok((
                Self::QueryNodeSampleAnswer(QueryNodeSampleAnswer {
                    sequence: v2,
                    status: v3,
                    timestamp: v4,
                    node: v24,
                    taken_known: v25,
                    taken_time: v26,
                    taken_length: v27,
                    taken_total: v28,
                    taken_bytes_shown: v29,
                    given_known: v30,
                    given_time: v31,
                    given_length: v32,
                    given_total: v33,
                    given_bytes_shown: v34,
                }),
                r.used(),
            ));
        }
        if (v1 as i128) == 53 {
            let v35 = r.be(64, "MappedBytes")? as u64;
            let v36 = r.be(64, "ResidentBytes")? as u64;
            let v37 = r.be(64, "LockedBytes")? as u64;
            let v38 = r.be(64, "LockLimitBytes")? as u64;
            let v39 = r.be(64, "CodeBytes")? as u64;
            let v40 = r.be(64, "LibraryBytes")? as u64;
            let v41 = r.be(64, "MainStackBytes")? as u64;
            let v42 = r.be(64, "HeapInUseBytes")? as u64;
            let v43 = r.be(64, "HeapFreeBytes")? as u64;
            let v44 = r.be(64, "LargeBlockBytes")? as u64;
            let v45 = r.be(32, "FirstThread")? as u32;
            let v46 = r.be(32, "ThreadTotal")? as u32;
            let v47 = {
                let v = r.be(8, "ThreadsTold")? as u8;
                if !(v as i128 <= 32i128) {
                    return Err(PacketError::OutOfRange {
                        field: "ThreadsTold",
                    });
                }
                v
            };
            let v48 = {
                let n =
                    pk::dynamic_size(v47 as f64, 1.0, 0.0, 1, 32, "Threads")?;
                let mut a = pk::FixedVec::<ThreadType, 32>::new();
                for i in 0..n {
                    if a.push(ThreadType {
                        role: ThreadRoleType(r.be(8, "Threads")? as i64),
                        node: r.be(32, "Threads")? as u32,
                        stack_bytes: r.be(32, "Threads")? as u32,
                        deepest_bytes: r.be(32, "Threads")? as u32,
                        built_bytes: r.be(32, "Threads")? as u32,
                    })
                    .is_err()
                    {
                        return Err(PacketError::BadSize { field: "Threads" });
                    }
                }
                a
            };
            return Ok((
                Self::QueryThreadsAnswer(QueryThreadsAnswer {
                    sequence: v2,
                    status: v3,
                    timestamp: v4,
                    mapped_bytes: v35,
                    resident_bytes: v36,
                    locked_bytes: v37,
                    lock_limit_bytes: v38,
                    code_bytes: v39,
                    library_bytes: v40,
                    main_stack_bytes: v41,
                    heap_in_use_bytes: v42,
                    heap_free_bytes: v43,
                    large_block_bytes: v44,
                    first_thread: v45,
                    thread_total: v46,
                    threads: v48,
                }),
                r.used(),
            ));
        }
        if (v1 as i128) == 54 {
            let v49 = r.be(32, "Node")? as u32;
            let v50 = r.be(64, "Sent")? as u64;
            let v51 = r.be(64, "SentAllNew")? as u64;
            let v52 = r.be(64, "SentInterval")? as u64;
            let v53 = r.be(64, "SentMoc")? as u64;
            let v54 = r.be(64, "Refused")? as u64;
            let v55 = r.be(32, "FirstInput")? as u32;
            let v56 = r.be(32, "InputTotal")? as u32;
            let v57 = {
                let v = r.be(8, "InputsTold")? as u8;
                if !(v as i128 <= 32i128) {
                    return Err(PacketError::OutOfRange {
                        field: "InputsTold",
                    });
                }
                v
            };
            let v58 = {
                let n =
                    pk::dynamic_size(v57 as f64, 1.0, 0.0, 1, 32, "Inputs")?;
                let mut a = pk::FixedVec::<InputCountsType, 32>::new();
                for i in 0..n {
                    if a.push(InputCountsType {
                        times_held: r.be(64, "Inputs")? as u64,
                        times_none: r.be(64, "Inputs")? as u64,
                    })
                    .is_err()
                    {
                        return Err(PacketError::BadSize { field: "Inputs" });
                    }
                }
                a
            };
            return Ok((
                Self::QueryConsolidatorAnswer(QueryConsolidatorAnswer {
                    sequence: v2,
                    status: v3,
                    timestamp: v4,
                    node: v49,
                    sent: v50,
                    sent_all_new: v51,
                    sent_interval: v52,
                    sent_moc: v53,
                    refused: v54,
                    first_input: v55,
                    input_total: v56,
                    inputs: v58,
                }),
                r.used(),
            ));
        }
        if (v1 as i128) == 55 {
            let v59 = ErrorNumberType(r.be(16, "Segsend")? as i64);
            let v60 = ErrorNumberType(r.be(16, "Signals")? as i64);
            let v61 = ErrorNumberType(r.be(16, "Nodes")? as i64);
            return Ok((
                Self::QueryStatusAnswer(QueryStatusAnswer {
                    sequence: v2,
                    status: v3,
                    timestamp: v4,
                    segsend: v59,
                    signals: v60,
                    nodes: v61,
                }),
                r.used(),
            ));
        }
        return Err(PacketError::NoMatch {
            container: "/TcsLink/AnswerLayout",
        });
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        match self {
            Self::PingAnswer(p) => p.encode_into(w),
            Self::StartNodeAnswer(p) => p.encode_into(w),
            Self::StopNodeAnswer(p) => p.encode_into(w),
            Self::SetNodeAnswer(p) => p.encode_into(w),
            Self::QueryNodeAnswer(p) => p.encode_into(w),
            Self::QueryNodeSampleAnswer(p) => p.encode_into(w),
            Self::QueryThreadsAnswer(p) => p.encode_into(w),
            Self::QueryConsolidatorAnswer(p) => p.encode_into(w),
            Self::QueryStatusAnswer(p) => p.encode_into(w),
        }
    }
}

impl fmt::Display for AnswerLayoutKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PingAnswer(p) => p.fmt(f),
            Self::StartNodeAnswer(p) => p.fmt(f),
            Self::StopNodeAnswer(p) => p.fmt(f),
            Self::SetNodeAnswer(p) => p.fmt(f),
            Self::QueryNodeAnswer(p) => p.fmt(f),
            Self::QueryNodeSampleAnswer(p) => p.fmt(f),
            Self::QueryThreadsAnswer(p) => p.fmt(f),
            Self::QueryConsolidatorAnswer(p) => p.fmt(f),
            Self::QueryStatusAnswer(p) => p.fmt(f),
        }
    }
}

impl AnswerLayoutKind {
    /// The most alarms that a member gives.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of the values of this packet derived from
    /// `/TcsLink/AnswerLayout`, as its own `alarms()` does.
    ///
    /// # Arguments
    ///
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn alarms<const N: usize>(&self, out: &mut pk::Alarms<N>) {
        let () = pk::Room::<N, 0>::CHECK;
        match self {
            Self::PingAnswer(p) => p.alarms(out),
            Self::StartNodeAnswer(p) => p.alarms(out),
            Self::StopNodeAnswer(p) => p.alarms(out),
            Self::SetNodeAnswer(p) => p.alarms(out),
            Self::QueryNodeAnswer(p) => p.alarms(out),
            Self::QueryNodeSampleAnswer(p) => p.alarms(out),
            Self::QueryThreadsAnswer(p) => p.alarms(out),
            Self::QueryConsolidatorAnswer(p) => p.alarms(out),
            Self::QueryStatusAnswer(p) => p.alarms(out),
        }
    }

    /// The most MathAlgorithms that a member triggers.
    pub const ALGORITHMS: usize = 0;

    /// Evaluates the MathAlgorithms that this packet derived from
    /// `/TcsLink/AnswerLayout` triggers, as its own `algorithms()` does.
    ///
    /// # Returns
    ///
    /// The output of each, `None` when it can't be computed.
    pub fn algorithms(&self) -> pk::Outputs<0> {
        let mut out = pk::Outputs::new();
        match self {
            Self::PingAnswer(p) => {
                for o in p.algorithms().as_slice() {
                    out.push(o.name, o.value);
                }
            }
            Self::StartNodeAnswer(p) => {
                for o in p.algorithms().as_slice() {
                    out.push(o.name, o.value);
                }
            }
            Self::StopNodeAnswer(p) => {
                for o in p.algorithms().as_slice() {
                    out.push(o.name, o.value);
                }
            }
            Self::SetNodeAnswer(p) => {
                for o in p.algorithms().as_slice() {
                    out.push(o.name, o.value);
                }
            }
            Self::QueryNodeAnswer(p) => {
                for o in p.algorithms().as_slice() {
                    out.push(o.name, o.value);
                }
            }
            Self::QueryNodeSampleAnswer(p) => {
                for o in p.algorithms().as_slice() {
                    out.push(o.name, o.value);
                }
            }
            Self::QueryThreadsAnswer(p) => {
                for o in p.algorithms().as_slice() {
                    out.push(o.name, o.value);
                }
            }
            Self::QueryConsolidatorAnswer(p) => {
                for o in p.algorithms().as_slice() {
                    out.push(o.name, o.value);
                }
            }
            Self::QueryStatusAnswer(p) => {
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
    /// from `/TcsLink/AnswerLayout`, as its own `validity()` does.
    ///
    /// # Returns
    ///
    /// Whether each holds, `None` when the field or a value the condition reads
    /// is absent.
    pub fn validity(&self) -> pk::Validities<0> {
        let mut out = pk::Validities::new();
        match self {
            Self::PingAnswer(p) => {
                for v in p.validity().as_slice() {
                    out.push(v.field, v.valid);
                }
            }
            Self::StartNodeAnswer(p) => {
                for v in p.validity().as_slice() {
                    out.push(v.field, v.valid);
                }
            }
            Self::StopNodeAnswer(p) => {
                for v in p.validity().as_slice() {
                    out.push(v.field, v.valid);
                }
            }
            Self::SetNodeAnswer(p) => {
                for v in p.validity().as_slice() {
                    out.push(v.field, v.valid);
                }
            }
            Self::QueryNodeAnswer(p) => {
                for v in p.validity().as_slice() {
                    out.push(v.field, v.valid);
                }
            }
            Self::QueryNodeSampleAnswer(p) => {
                for v in p.validity().as_slice() {
                    out.push(v.field, v.valid);
                }
            }
            Self::QueryThreadsAnswer(p) => {
                for v in p.validity().as_slice() {
                    out.push(v.field, v.valid);
                }
            }
            Self::QueryConsolidatorAnswer(p) => {
                for v in p.validity().as_slice() {
                    out.push(v.field, v.valid);
                }
            }
            Self::QueryStatusAnswer(p) => {
                for v in p.validity().as_slice() {
                    out.push(v.field, v.valid);
                }
            }
        }
        out
    }

    /// Evaluates the alarms of the values of this packet derived from
    /// `/TcsLink/AnswerLayout`, as its own `monitor()` does.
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
            Self::PingAnswer(p) => p.monitor(m, t, out),
            Self::StartNodeAnswer(p) => p.monitor(m, t, out),
            Self::StopNodeAnswer(p) => p.monitor(m, t, out),
            Self::SetNodeAnswer(p) => p.monitor(m, t, out),
            Self::QueryNodeAnswer(p) => p.monitor(m, t, out),
            Self::QueryNodeSampleAnswer(p) => p.monitor(m, t, out),
            Self::QueryThreadsAnswer(p) => p.monitor(m, t, out),
            Self::QueryConsolidatorAnswer(p) => p.monitor(m, t, out),
            Self::QueryStatusAnswer(p) => p.monitor(m, t, out),
        }
    }
}

impl From<PingAnswer> for AnswerLayoutKind {
    fn from(p: PingAnswer) -> Self {
        Self::PingAnswer(p)
    }
}

impl From<StartNodeAnswer> for AnswerLayoutKind {
    fn from(p: StartNodeAnswer) -> Self {
        Self::StartNodeAnswer(p)
    }
}

impl From<StopNodeAnswer> for AnswerLayoutKind {
    fn from(p: StopNodeAnswer) -> Self {
        Self::StopNodeAnswer(p)
    }
}

impl From<SetNodeAnswer> for AnswerLayoutKind {
    fn from(p: SetNodeAnswer) -> Self {
        Self::SetNodeAnswer(p)
    }
}

impl From<QueryNodeAnswer> for AnswerLayoutKind {
    fn from(p: QueryNodeAnswer) -> Self {
        Self::QueryNodeAnswer(p)
    }
}

impl From<QueryNodeSampleAnswer> for AnswerLayoutKind {
    fn from(p: QueryNodeSampleAnswer) -> Self {
        Self::QueryNodeSampleAnswer(p)
    }
}

impl From<QueryThreadsAnswer> for AnswerLayoutKind {
    fn from(p: QueryThreadsAnswer) -> Self {
        Self::QueryThreadsAnswer(p)
    }
}

impl From<QueryConsolidatorAnswer> for AnswerLayoutKind {
    fn from(p: QueryConsolidatorAnswer) -> Self {
        Self::QueryConsolidatorAnswer(p)
    }
}

impl From<QueryStatusAnswer> for AnswerLayoutKind {
    fn from(p: QueryStatusAnswer) -> Self {
        Self::QueryStatusAnswer(p)
    }
}

/// Every concrete packet derived from `/TcsLink/TcsCommand`.
#[derive(Debug, Clone, PartialEq)]
pub enum TcsCommandKind {
    Ping(Ping),
    StartNode(StartNode),
    StopNode(StopNode),
    SetNode(SetNode),
    QueryNode(QueryNode),
    QueryNodeSample(QueryNodeSample),
    QueryThreads(QueryThreads),
    QueryConsolidator(QueryConsolidator),
    QueryStatus(QueryStatus),
}

impl Packet for TcsCommandKind {
    const NAME: &'static str = "/TcsLink/TcsCommand";
    const MAX_BYTES: usize = 332;

    /// Decodes the root's entries, then picks the first child (in
    /// document order) whose criteria match, recursively.
    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v62 = r.be(8, "Opcode")? as u8;
        let v63 = r.be(32, "Sequence")? as u32;
        if (v62 as i128) == 1 {
            return Ok((Self::Ping(Ping { sequence: v63 }), r.used()));
        }
        if (v62 as i128) == 48 {
            let v64 = r.be(32, "Node")? as u32;
            return Ok((
                Self::StartNode(StartNode {
                    sequence: v63,
                    node: v64,
                }),
                r.used(),
            ));
        }
        if (v62 as i128) == 49 {
            let v65 = r.be(32, "Node")? as u32;
            return Ok((
                Self::StopNode(StopNode {
                    sequence: v63,
                    node: v65,
                }),
                r.used(),
            ));
        }
        if (v62 as i128) == 50 {
            let v66 = r.be(32, "Node")? as u32;
            let v67 = pk::read_fixed_string::<64, 65>(
                &mut r,
                &StringSpec {
                    fixed_bits: None,
                    max_bits: 520,
                    terminator: None,
                    size_tag_bits: 8,
                    charset: pk::Charset::Utf8,
                },
                "Attribute",
            )?;
            let v68 = {
                let v = r.be(16, "ValueLength")? as u16;
                if !(v as i128 <= 256i128) {
                    return Err(PacketError::OutOfRange {
                        field: "ValueLength",
                    });
                }
                v
            };
            let v69 = r.fixed_bytes::<256>(
                pk::dynamic_size(v68 as f64, 8.0, 0.0, 8, 256, "Value")?,
                "Value",
            )?;
            return Ok((
                Self::SetNode(SetNode {
                    sequence: v63,
                    node: v66,
                    attribute: v67,
                    value_: v69,
                }),
                r.used(),
            ));
        }
        if (v62 as i128) == 51 {
            let v70 = r.be(32, "Node")? as u32;
            return Ok((
                Self::QueryNode(QueryNode {
                    sequence: v63,
                    node: v70,
                }),
                r.used(),
            ));
        }
        if (v62 as i128) == 52 {
            let v71 = r.be(32, "Node")? as u32;
            return Ok((
                Self::QueryNodeSample(QueryNodeSample {
                    sequence: v63,
                    node: v71,
                }),
                r.used(),
            ));
        }
        if (v62 as i128) == 53 {
            let v72 = r.be(32, "First")? as u32;
            return Ok((
                Self::QueryThreads(QueryThreads {
                    sequence: v63,
                    first: v72,
                }),
                r.used(),
            ));
        }
        if (v62 as i128) == 54 {
            let v73 = r.be(32, "Node")? as u32;
            let v74 = r.be(32, "First")? as u32;
            return Ok((
                Self::QueryConsolidator(QueryConsolidator {
                    sequence: v63,
                    node: v73,
                    first: v74,
                }),
                r.used(),
            ));
        }
        if (v62 as i128) == 55 {
            return Ok((
                Self::QueryStatus(QueryStatus { sequence: v63 }),
                r.used(),
            ));
        }
        return Err(PacketError::NoMatch {
            container: "/TcsLink/TcsCommand",
        });
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        match self {
            Self::Ping(p) => p.encode_into(w),
            Self::StartNode(p) => p.encode_into(w),
            Self::StopNode(p) => p.encode_into(w),
            Self::SetNode(p) => p.encode_into(w),
            Self::QueryNode(p) => p.encode_into(w),
            Self::QueryNodeSample(p) => p.encode_into(w),
            Self::QueryThreads(p) => p.encode_into(w),
            Self::QueryConsolidator(p) => p.encode_into(w),
            Self::QueryStatus(p) => p.encode_into(w),
        }
    }
}

impl fmt::Display for TcsCommandKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ping(p) => p.fmt(f),
            Self::StartNode(p) => p.fmt(f),
            Self::StopNode(p) => p.fmt(f),
            Self::SetNode(p) => p.fmt(f),
            Self::QueryNode(p) => p.fmt(f),
            Self::QueryNodeSample(p) => p.fmt(f),
            Self::QueryThreads(p) => p.fmt(f),
            Self::QueryConsolidator(p) => p.fmt(f),
            Self::QueryStatus(p) => p.fmt(f),
        }
    }
}

impl TcsCommandKind {
    /// The most alarms that a member gives.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of the values of this packet derived from
    /// `/TcsLink/TcsCommand`, as its own `alarms()` does.
    ///
    /// # Arguments
    ///
    /// * `out` - Emptied, then given the alarms: room for at least `ALARMS`,
    ///           which compiling checks.
    pub fn alarms<const N: usize>(&self, out: &mut pk::Alarms<N>) {
        let () = pk::Room::<N, 0>::CHECK;
        match self {
            Self::Ping(p) => p.alarms(out),
            Self::StartNode(p) => p.alarms(out),
            Self::StopNode(p) => p.alarms(out),
            Self::SetNode(p) => p.alarms(out),
            Self::QueryNode(p) => p.alarms(out),
            Self::QueryNodeSample(p) => p.alarms(out),
            Self::QueryThreads(p) => p.alarms(out),
            Self::QueryConsolidator(p) => p.alarms(out),
            Self::QueryStatus(p) => p.alarms(out),
        }
    }

    /// The most MathAlgorithms that a member triggers.
    pub const ALGORITHMS: usize = 0;

    /// Evaluates the MathAlgorithms that this packet derived from
    /// `/TcsLink/TcsCommand` triggers, as its own `algorithms()` does.
    ///
    /// # Returns
    ///
    /// The output of each, `None` when it can't be computed.
    pub fn algorithms(&self) -> pk::Outputs<0> {
        let mut out = pk::Outputs::new();
        match self {
            Self::Ping(p) => {
                for o in p.algorithms().as_slice() {
                    out.push(o.name, o.value);
                }
            }
            Self::StartNode(p) => {
                for o in p.algorithms().as_slice() {
                    out.push(o.name, o.value);
                }
            }
            Self::StopNode(p) => {
                for o in p.algorithms().as_slice() {
                    out.push(o.name, o.value);
                }
            }
            Self::SetNode(p) => {
                for o in p.algorithms().as_slice() {
                    out.push(o.name, o.value);
                }
            }
            Self::QueryNode(p) => {
                for o in p.algorithms().as_slice() {
                    out.push(o.name, o.value);
                }
            }
            Self::QueryNodeSample(p) => {
                for o in p.algorithms().as_slice() {
                    out.push(o.name, o.value);
                }
            }
            Self::QueryThreads(p) => {
                for o in p.algorithms().as_slice() {
                    out.push(o.name, o.value);
                }
            }
            Self::QueryConsolidator(p) => {
                for o in p.algorithms().as_slice() {
                    out.push(o.name, o.value);
                }
            }
            Self::QueryStatus(p) => {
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
    /// from `/TcsLink/TcsCommand`, as its own `validity()` does.
    ///
    /// # Returns
    ///
    /// Whether each holds, `None` when the field or a value the condition reads
    /// is absent.
    pub fn validity(&self) -> pk::Validities<0> {
        let mut out = pk::Validities::new();
        match self {
            Self::Ping(p) => {
                for v in p.validity().as_slice() {
                    out.push(v.field, v.valid);
                }
            }
            Self::StartNode(p) => {
                for v in p.validity().as_slice() {
                    out.push(v.field, v.valid);
                }
            }
            Self::StopNode(p) => {
                for v in p.validity().as_slice() {
                    out.push(v.field, v.valid);
                }
            }
            Self::SetNode(p) => {
                for v in p.validity().as_slice() {
                    out.push(v.field, v.valid);
                }
            }
            Self::QueryNode(p) => {
                for v in p.validity().as_slice() {
                    out.push(v.field, v.valid);
                }
            }
            Self::QueryNodeSample(p) => {
                for v in p.validity().as_slice() {
                    out.push(v.field, v.valid);
                }
            }
            Self::QueryThreads(p) => {
                for v in p.validity().as_slice() {
                    out.push(v.field, v.valid);
                }
            }
            Self::QueryConsolidator(p) => {
                for v in p.validity().as_slice() {
                    out.push(v.field, v.valid);
                }
            }
            Self::QueryStatus(p) => {
                for v in p.validity().as_slice() {
                    out.push(v.field, v.valid);
                }
            }
        }
        out
    }

    /// Evaluates the alarms of the values of this packet derived from
    /// `/TcsLink/TcsCommand`, as its own `monitor()` does.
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
            Self::Ping(p) => p.monitor(m, t, out),
            Self::StartNode(p) => p.monitor(m, t, out),
            Self::StopNode(p) => p.monitor(m, t, out),
            Self::SetNode(p) => p.monitor(m, t, out),
            Self::QueryNode(p) => p.monitor(m, t, out),
            Self::QueryNodeSample(p) => p.monitor(m, t, out),
            Self::QueryThreads(p) => p.monitor(m, t, out),
            Self::QueryConsolidator(p) => p.monitor(m, t, out),
            Self::QueryStatus(p) => p.monitor(m, t, out),
        }
    }
}

impl From<Ping> for TcsCommandKind {
    fn from(p: Ping) -> Self {
        Self::Ping(p)
    }
}

impl From<StartNode> for TcsCommandKind {
    fn from(p: StartNode) -> Self {
        Self::StartNode(p)
    }
}

impl From<StopNode> for TcsCommandKind {
    fn from(p: StopNode) -> Self {
        Self::StopNode(p)
    }
}

impl From<SetNode> for TcsCommandKind {
    fn from(p: SetNode) -> Self {
        Self::SetNode(p)
    }
}

impl From<QueryNode> for TcsCommandKind {
    fn from(p: QueryNode) -> Self {
        Self::QueryNode(p)
    }
}

impl From<QueryNodeSample> for TcsCommandKind {
    fn from(p: QueryNodeSample) -> Self {
        Self::QueryNodeSample(p)
    }
}

impl From<QueryThreads> for TcsCommandKind {
    fn from(p: QueryThreads) -> Self {
        Self::QueryThreads(p)
    }
}

impl From<QueryConsolidator> for TcsCommandKind {
    fn from(p: QueryConsolidator) -> Self {
        Self::QueryConsolidator(p)
    }
}

impl From<QueryStatus> for TcsCommandKind {
    fn from(p: QueryStatus) -> Self {
        Self::QueryStatus(p)
    }
}

// Every type here can be sent to another thread and shared between threads.
const _: () = {
    tcsxtce::assert_send_sync::<StatusType>();
    tcsxtce::assert_send_sync::<ErrorNumberType>();
    tcsxtce::assert_send_sync::<ThreadRoleType>();
    tcsxtce::assert_send_sync::<ThreadType>();
    tcsxtce::assert_send_sync::<InputCountsType>();
    tcsxtce::assert_send_sync::<AlarmMonitor>();
    tcsxtce::assert_send_sync::<PingAnswer>();
    tcsxtce::assert_send_sync::<StartNodeAnswer>();
    tcsxtce::assert_send_sync::<StopNodeAnswer>();
    tcsxtce::assert_send_sync::<SetNodeAnswer>();
    tcsxtce::assert_send_sync::<QueryNodeAnswer>();
    tcsxtce::assert_send_sync::<QueryNodeSampleAnswer>();
    tcsxtce::assert_send_sync::<QueryThreadsAnswer>();
    tcsxtce::assert_send_sync::<QueryConsolidatorAnswer>();
    tcsxtce::assert_send_sync::<QueryStatusAnswer>();
    tcsxtce::assert_send_sync::<Ping>();
    tcsxtce::assert_send_sync::<StartNode>();
    tcsxtce::assert_send_sync::<StopNode>();
    tcsxtce::assert_send_sync::<SetNode>();
    tcsxtce::assert_send_sync::<QueryNode>();
    tcsxtce::assert_send_sync::<QueryNodeSample>();
    tcsxtce::assert_send_sync::<QueryThreads>();
    tcsxtce::assert_send_sync::<QueryConsolidator>();
    tcsxtce::assert_send_sync::<QueryStatus>();
    tcsxtce::assert_send_sync::<AnswerLayoutKind>();
    tcsxtce::assert_send_sync::<TcsCommandKind>();
};

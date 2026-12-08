// @generated automatically by tcs-xtce from tcsprotocol/xtce/link.xtce
// (SpaceSystem 'TcsLink').
// Any changes made to this file will be lost when it is regenerated;
// change the XTCE document instead and rerun `python3 -m tcs_xtce`.
// tcs-xtce: https://github.com/vomlehn/tcs-xtce
// Runtime crate: https://crates.io/crates/tcsxtce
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

/// Enumeration `/TcsLink/StatusType`; holds the raw value so unlisted values
/// survive decoding.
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

/// Enumeration `/TcsLink/ThreadRoleType`; holds the raw value so unlisted
/// values survive decoding.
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

/// Enumeration `/TcsLink/ErrorNumberType`; holds the raw value so unlisted
/// values survive decoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ErrorNumberType(pub i64);

impl ErrorNumberType {
    pub const NO_ERROR: Self = Self(0);
    pub const NOT_FOUND: Self = Self(1);
    pub const NOT_EXECUTABLE: Self = Self(2);
    pub const NOT_STARTED: Self = Self(3);
    pub const STOPPED: Self = Self(4);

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

/// The alarm state of each parameter whose alarms depend on earlier
/// samples, which the packets' `monitor()` reads and updates.
#[derive(Debug, Clone, Default)]
pub struct AlarmMonitor {}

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
    /// The number of fields with an alarm.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsLink/PingAnswer` packet's fields.
    /// Alarms that depend on earlier samples count only this one (see
    /// `monitor`).
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn alarms(&self) -> pk::Alarms<0> {
        let mut a = pk::Alarms::new();
        a
    }

    /// Evaluates the alarms of this `/TcsLink/PingAnswer` packet's fields like
    /// `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m` - The state of the alarms that depend on earlier samples, which
    ///         the method reads and updates.
    /// * `t` - This sample's time, in seconds.
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn monitor(&self, m: &mut AlarmMonitor, t: f64) -> pk::Alarms<0> {
        let mut a = pk::Alarms::new();
        a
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
}

impl Packet for PingAnswer {
    const NAME: &'static str = "/TcsLink/PingAnswer";
    const MAX_BYTES: usize = 14;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v1 = r.uint_order(8, false, "Opcode")? as u8;
        let v2 = r.uint_order(32, false, "Sequence")? as u32;
        let v3 = StatusType(r.uint_order(8, false, "Status")? as i64);
        let v4 = r.uint_order(64, false, "Timestamp")? as u64;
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
        w.uint_order(8, false, pk::from_unsigned(1 as u64, 8, "Opcode")?);
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.sequence as u64, 32, "Sequence")?,
        );
        w.uint_order(
            8,
            false,
            pk::from_signed(self.status.0, 8, IntEncoding::Unsigned, "Status")?,
        );
        w.uint_order(
            64,
            false,
            pk::from_unsigned(self.timestamp as u64, 64, "Timestamp")?,
        );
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
    /// The number of fields with an alarm.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsLink/StartNodeAnswer` packet's fields.
    /// Alarms that depend on earlier samples count only this one (see
    /// `monitor`).
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn alarms(&self) -> pk::Alarms<0> {
        let mut a = pk::Alarms::new();
        a
    }

    /// Evaluates the alarms of this `/TcsLink/StartNodeAnswer` packet's fields
    /// like `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m` - The state of the alarms that depend on earlier samples, which
    ///         the method reads and updates.
    /// * `t` - This sample's time, in seconds.
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn monitor(&self, m: &mut AlarmMonitor, t: f64) -> pk::Alarms<0> {
        let mut a = pk::Alarms::new();
        a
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
}

impl Packet for StartNodeAnswer {
    const NAME: &'static str = "/TcsLink/StartNodeAnswer";
    const MAX_BYTES: usize = 18;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v1 = r.uint_order(8, false, "Opcode")? as u8;
        let v2 = r.uint_order(32, false, "Sequence")? as u32;
        let v3 = StatusType(r.uint_order(8, false, "Status")? as i64);
        let v4 = r.uint_order(64, false, "Timestamp")? as u64;
        if !((v1 as i128) == 48) {
            return Err(PacketError::Mismatch {
                container: "/TcsLink/StartNodeAnswer",
                criterion: "/TcsLink/Opcode == 48",
            });
        }
        let v5 = r.uint_order(32, false, "Node")? as u32;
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
        w.uint_order(8, false, pk::from_unsigned(48 as u64, 8, "Opcode")?);
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.sequence as u64, 32, "Sequence")?,
        );
        w.uint_order(
            8,
            false,
            pk::from_signed(self.status.0, 8, IntEncoding::Unsigned, "Status")?,
        );
        w.uint_order(
            64,
            false,
            pk::from_unsigned(self.timestamp as u64, 64, "Timestamp")?,
        );
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.node as u64, 32, "Node")?,
        );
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
    /// The number of fields with an alarm.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsLink/StopNodeAnswer` packet's fields.
    /// Alarms that depend on earlier samples count only this one (see
    /// `monitor`).
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn alarms(&self) -> pk::Alarms<0> {
        let mut a = pk::Alarms::new();
        a
    }

    /// Evaluates the alarms of this `/TcsLink/StopNodeAnswer` packet's fields
    /// like `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m` - The state of the alarms that depend on earlier samples, which
    ///         the method reads and updates.
    /// * `t` - This sample's time, in seconds.
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn monitor(&self, m: &mut AlarmMonitor, t: f64) -> pk::Alarms<0> {
        let mut a = pk::Alarms::new();
        a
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
}

impl Packet for StopNodeAnswer {
    const NAME: &'static str = "/TcsLink/StopNodeAnswer";
    const MAX_BYTES: usize = 18;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v1 = r.uint_order(8, false, "Opcode")? as u8;
        let v2 = r.uint_order(32, false, "Sequence")? as u32;
        let v3 = StatusType(r.uint_order(8, false, "Status")? as i64);
        let v4 = r.uint_order(64, false, "Timestamp")? as u64;
        if !((v1 as i128) == 49) {
            return Err(PacketError::Mismatch {
                container: "/TcsLink/StopNodeAnswer",
                criterion: "/TcsLink/Opcode == 49",
            });
        }
        let v6 = r.uint_order(32, false, "Node")? as u32;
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
        w.uint_order(8, false, pk::from_unsigned(49 as u64, 8, "Opcode")?);
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.sequence as u64, 32, "Sequence")?,
        );
        w.uint_order(
            8,
            false,
            pk::from_signed(self.status.0, 8, IntEncoding::Unsigned, "Status")?,
        );
        w.uint_order(
            64,
            false,
            pk::from_unsigned(self.timestamp as u64, 64, "Timestamp")?,
        );
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.node as u64, 32, "Node")?,
        );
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
    /// The number of fields with an alarm.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsLink/SetNodeAnswer` packet's fields.
    /// Alarms that depend on earlier samples count only this one (see
    /// `monitor`).
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn alarms(&self) -> pk::Alarms<0> {
        let mut a = pk::Alarms::new();
        a
    }

    /// Evaluates the alarms of this `/TcsLink/SetNodeAnswer` packet's fields
    /// like `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m` - The state of the alarms that depend on earlier samples, which
    ///         the method reads and updates.
    /// * `t` - This sample's time, in seconds.
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn monitor(&self, m: &mut AlarmMonitor, t: f64) -> pk::Alarms<0> {
        let mut a = pk::Alarms::new();
        a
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
}

impl Packet for SetNodeAnswer {
    const NAME: &'static str = "/TcsLink/SetNodeAnswer";
    const MAX_BYTES: usize = 179;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v1 = r.uint_order(8, false, "Opcode")? as u8;
        let v2 = r.uint_order(32, false, "Sequence")? as u32;
        let v3 = StatusType(r.uint_order(8, false, "Status")? as i64);
        let v4 = r.uint_order(64, false, "Timestamp")? as u64;
        if !((v1 as i128) == 50) {
            return Err(PacketError::Mismatch {
                container: "/TcsLink/SetNodeAnswer",
                criterion: "/TcsLink/Opcode == 50",
            });
        }
        let v7 = r.uint_order(32, false, "Node")? as u32;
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
        w.uint_order(8, false, pk::from_unsigned(50 as u64, 8, "Opcode")?);
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.sequence as u64, 32, "Sequence")?,
        );
        w.uint_order(
            8,
            false,
            pk::from_signed(self.status.0, 8, IntEncoding::Unsigned, "Status")?,
        );
        w.uint_order(
            64,
            false,
            pk::from_unsigned(self.timestamp as u64, 64, "Timestamp")?,
        );
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.node as u64, 32, "Node")?,
        );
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
}

impl QueryNodeAnswer {
    /// The number of fields with an alarm.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsLink/QueryNodeAnswer` packet's fields.
    /// Alarms that depend on earlier samples count only this one (see
    /// `monitor`).
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn alarms(&self) -> pk::Alarms<0> {
        let mut a = pk::Alarms::new();
        a
    }

    /// Evaluates the alarms of this `/TcsLink/QueryNodeAnswer` packet's fields
    /// like `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m` - The state of the alarms that depend on earlier samples, which
    ///         the method reads and updates.
    /// * `t` - This sample's time, in seconds.
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn monitor(&self, m: &mut AlarmMonitor, t: f64) -> pk::Alarms<0> {
        let mut a = pk::Alarms::new();
        a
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
}

impl Packet for QueryNodeAnswer {
    const NAME: &'static str = "/TcsLink/QueryNodeAnswer";
    const MAX_BYTES: usize = 108;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v1 = r.uint_order(8, false, "Opcode")? as u8;
        let v2 = r.uint_order(32, false, "Sequence")? as u32;
        let v3 = StatusType(r.uint_order(8, false, "Status")? as i64);
        let v4 = r.uint_order(64, false, "Timestamp")? as u64;
        if !((v1 as i128) == 51) {
            return Err(PacketError::Mismatch {
                container: "/TcsLink/QueryNodeAnswer",
                criterion: "/TcsLink/Opcode == 51",
            });
        }
        let v9 = r.uint_order(32, false, "Node")? as u32;
        let v10 = r.uint_order(8, false, "Enabled")? != 0;
        let v11 = r.uint_order(64, false, "TakenBytes")? as u64;
        let v12 = r.uint_order(64, false, "Reads")? as u64;
        let v13 = r.uint_order(64, false, "ReadsFailed")? as u64;
        let v14 = r.uint_order(64, false, "GivenBytes")? as u64;
        let v15 = r.uint_order(64, false, "Writes")? as u64;
        let v16 = r.uint_order(64, false, "WritesFailed")? as u64;
        let v17 = r.uint_order(64, false, "Dropped")? as u64;
        let v18 = r.uint_order(64, false, "Asks")? as u64;
        let v19 = r.uint_order(64, false, "AsksFailed")? as u64;
        let v20 = r.uint_order(64, false, "Strangers")? as u64;
        let v21 = r.uint_order(8, false, "MovedKnown")? != 0;
        let v22 = r.uint_order(64, false, "LastMoved")? as u64;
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
            },
            r.used(),
        ))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.uint_order(8, false, pk::from_unsigned(51 as u64, 8, "Opcode")?);
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.sequence as u64, 32, "Sequence")?,
        );
        w.uint_order(
            8,
            false,
            pk::from_signed(self.status.0, 8, IntEncoding::Unsigned, "Status")?,
        );
        w.uint_order(
            64,
            false,
            pk::from_unsigned(self.timestamp as u64, 64, "Timestamp")?,
        );
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.node as u64, 32, "Node")?,
        );
        w.uint_order(8, false, self.enabled as u64);
        w.uint_order(
            64,
            false,
            pk::from_unsigned(self.taken_bytes as u64, 64, "TakenBytes")?,
        );
        w.uint_order(
            64,
            false,
            pk::from_unsigned(self.reads as u64, 64, "Reads")?,
        );
        w.uint_order(
            64,
            false,
            pk::from_unsigned(self.reads_failed as u64, 64, "ReadsFailed")?,
        );
        w.uint_order(
            64,
            false,
            pk::from_unsigned(self.given_bytes as u64, 64, "GivenBytes")?,
        );
        w.uint_order(
            64,
            false,
            pk::from_unsigned(self.writes as u64, 64, "Writes")?,
        );
        w.uint_order(
            64,
            false,
            pk::from_unsigned(self.writes_failed as u64, 64, "WritesFailed")?,
        );
        w.uint_order(
            64,
            false,
            pk::from_unsigned(self.dropped as u64, 64, "Dropped")?,
        );
        w.uint_order(
            64,
            false,
            pk::from_unsigned(self.asks as u64, 64, "Asks")?,
        );
        w.uint_order(
            64,
            false,
            pk::from_unsigned(self.asks_failed as u64, 64, "AsksFailed")?,
        );
        w.uint_order(
            64,
            false,
            pk::from_unsigned(self.strangers as u64, 64, "Strangers")?,
        );
        w.uint_order(8, false, self.moved_known as u64);
        w.uint_order(
            64,
            false,
            pk::from_unsigned(self.last_moved as u64, 64, "LastMoved")?,
        );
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
    /// The number of fields with an alarm.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsLink/QueryNodeSampleAnswer` packet's
    /// fields. Alarms that depend on earlier samples count only this one (see
    /// `monitor`).
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn alarms(&self) -> pk::Alarms<0> {
        let mut a = pk::Alarms::new();
        a
    }

    /// Evaluates the alarms of this `/TcsLink/QueryNodeSampleAnswer` packet's
    /// fields like `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m` - The state of the alarms that depend on earlier samples, which
    ///         the method reads and updates.
    /// * `t` - This sample's time, in seconds.
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn monitor(&self, m: &mut AlarmMonitor, t: f64) -> pk::Alarms<0> {
        let mut a = pk::Alarms::new();
        a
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
}

impl Packet for QueryNodeSampleAnswer {
    const NAME: &'static str = "/TcsLink/QueryNodeSampleAnswer";
    const MAX_BYTES: usize = 62;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v1 = r.uint_order(8, false, "Opcode")? as u8;
        let v2 = r.uint_order(32, false, "Sequence")? as u32;
        let v3 = StatusType(r.uint_order(8, false, "Status")? as i64);
        let v4 = r.uint_order(64, false, "Timestamp")? as u64;
        if !((v1 as i128) == 52) {
            return Err(PacketError::Mismatch {
                container: "/TcsLink/QueryNodeSampleAnswer",
                criterion: "/TcsLink/Opcode == 52",
            });
        }
        let v23 = r.uint_order(32, false, "Node")? as u32;
        let v24 = r.uint_order(8, false, "TakenKnown")? != 0;
        let v25 = r.uint_order(64, false, "TakenTime")? as u64;
        let v26 = r.uint_order(8, false, "TakenLength")? as u8;
        let v27 = r.uint_order(32, false, "TakenTotal")? as u32;
        let v28 = r.fixed_bytes::<8>(8, "TakenBytesShown")?;
        let v29 = r.uint_order(8, false, "GivenKnown")? != 0;
        let v30 = r.uint_order(64, false, "GivenTime")? as u64;
        let v31 = r.uint_order(8, false, "GivenLength")? as u8;
        let v32 = r.uint_order(32, false, "GivenTotal")? as u32;
        let v33 = r.fixed_bytes::<8>(8, "GivenBytesShown")?;
        Ok((
            QueryNodeSampleAnswer {
                sequence: v2,
                status: v3,
                timestamp: v4,
                node: v23,
                taken_known: v24,
                taken_time: v25,
                taken_length: v26,
                taken_total: v27,
                taken_bytes_shown: v28,
                given_known: v29,
                given_time: v30,
                given_length: v31,
                given_total: v32,
                given_bytes_shown: v33,
            },
            r.used(),
        ))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.uint_order(8, false, pk::from_unsigned(52 as u64, 8, "Opcode")?);
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.sequence as u64, 32, "Sequence")?,
        );
        w.uint_order(
            8,
            false,
            pk::from_signed(self.status.0, 8, IntEncoding::Unsigned, "Status")?,
        );
        w.uint_order(
            64,
            false,
            pk::from_unsigned(self.timestamp as u64, 64, "Timestamp")?,
        );
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.node as u64, 32, "Node")?,
        );
        w.uint_order(8, false, self.taken_known as u64);
        w.uint_order(
            64,
            false,
            pk::from_unsigned(self.taken_time as u64, 64, "TakenTime")?,
        );
        w.uint_order(
            8,
            false,
            pk::from_unsigned(self.taken_length as u64, 8, "TakenLength")?,
        );
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.taken_total as u64, 32, "TakenTotal")?,
        );
        pk::write_binary(w, &self.taken_bytes_shown, 8, "TakenBytesShown")?;
        w.uint_order(8, false, self.given_known as u64);
        w.uint_order(
            64,
            false,
            pk::from_unsigned(self.given_time as u64, 64, "GivenTime")?,
        );
        w.uint_order(
            8,
            false,
            pk::from_unsigned(self.given_length as u64, 8, "GivenLength")?,
        );
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.given_total as u64, 32, "GivenTotal")?,
        );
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
    /// The number of fields with an alarm.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsLink/QueryThreadsAnswer` packet's
    /// fields. Alarms that depend on earlier samples count only this one (see
    /// `monitor`).
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn alarms(&self) -> pk::Alarms<0> {
        let mut a = pk::Alarms::new();
        a
    }

    /// Evaluates the alarms of this `/TcsLink/QueryThreadsAnswer` packet's
    /// fields like `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m` - The state of the alarms that depend on earlier samples, which
    ///         the method reads and updates.
    /// * `t` - This sample's time, in seconds.
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn monitor(&self, m: &mut AlarmMonitor, t: f64) -> pk::Alarms<0> {
        let mut a = pk::Alarms::new();
        a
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
}

impl Packet for QueryThreadsAnswer {
    const NAME: &'static str = "/TcsLink/QueryThreadsAnswer";
    const MAX_BYTES: usize = 647;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v1 = r.uint_order(8, false, "Opcode")? as u8;
        let v2 = r.uint_order(32, false, "Sequence")? as u32;
        let v3 = StatusType(r.uint_order(8, false, "Status")? as i64);
        let v4 = r.uint_order(64, false, "Timestamp")? as u64;
        if !((v1 as i128) == 53) {
            return Err(PacketError::Mismatch {
                container: "/TcsLink/QueryThreadsAnswer",
                criterion: "/TcsLink/Opcode == 53",
            });
        }
        let v34 = r.uint_order(64, false, "MappedBytes")? as u64;
        let v35 = r.uint_order(64, false, "ResidentBytes")? as u64;
        let v36 = r.uint_order(64, false, "LockedBytes")? as u64;
        let v37 = r.uint_order(64, false, "LockLimitBytes")? as u64;
        let v38 = r.uint_order(64, false, "CodeBytes")? as u64;
        let v39 = r.uint_order(64, false, "LibraryBytes")? as u64;
        let v40 = r.uint_order(64, false, "MainStackBytes")? as u64;
        let v41 = r.uint_order(64, false, "HeapInUseBytes")? as u64;
        let v42 = r.uint_order(64, false, "HeapFreeBytes")? as u64;
        let v43 = r.uint_order(64, false, "LargeBlockBytes")? as u64;
        let v44 = r.uint_order(32, false, "FirstThread")? as u32;
        let v45 = r.uint_order(32, false, "ThreadTotal")? as u32;
        let v46 = r.uint_order(8, false, "ThreadsTold")? as u8;
        let v47 = {
            let n = pk::dynamic_size(v46 as f64, 1.0, 0.0, 1, 32, "Threads")?;
            let mut a = pk::FixedVec::<ThreadType, 32>::new();
            for i in 0..n {
                if a.push(ThreadType {
                    role: ThreadRoleType(
                        r.uint_order(8, false, "Threads")? as i64
                    ),
                    node: r.uint_order(32, false, "Threads")? as u32,
                    stack_bytes: r.uint_order(32, false, "Threads")? as u32,
                    deepest_bytes: r.uint_order(32, false, "Threads")? as u32,
                    built_bytes: r.uint_order(32, false, "Threads")? as u32,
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
                mapped_bytes: v34,
                resident_bytes: v35,
                locked_bytes: v36,
                lock_limit_bytes: v37,
                code_bytes: v38,
                library_bytes: v39,
                main_stack_bytes: v40,
                heap_in_use_bytes: v41,
                heap_free_bytes: v42,
                large_block_bytes: v43,
                first_thread: v44,
                thread_total: v45,
                threads: v47,
            },
            r.used(),
        ))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        let d46 = u8::try_from(pk::size_source(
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
        w.uint_order(8, false, pk::from_unsigned(53 as u64, 8, "Opcode")?);
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.sequence as u64, 32, "Sequence")?,
        );
        w.uint_order(
            8,
            false,
            pk::from_signed(self.status.0, 8, IntEncoding::Unsigned, "Status")?,
        );
        w.uint_order(
            64,
            false,
            pk::from_unsigned(self.timestamp as u64, 64, "Timestamp")?,
        );
        w.uint_order(
            64,
            false,
            pk::from_unsigned(self.mapped_bytes as u64, 64, "MappedBytes")?,
        );
        w.uint_order(
            64,
            false,
            pk::from_unsigned(self.resident_bytes as u64, 64, "ResidentBytes")?,
        );
        w.uint_order(
            64,
            false,
            pk::from_unsigned(self.locked_bytes as u64, 64, "LockedBytes")?,
        );
        w.uint_order(
            64,
            false,
            pk::from_unsigned(
                self.lock_limit_bytes as u64,
                64,
                "LockLimitBytes",
            )?,
        );
        w.uint_order(
            64,
            false,
            pk::from_unsigned(self.code_bytes as u64, 64, "CodeBytes")?,
        );
        w.uint_order(
            64,
            false,
            pk::from_unsigned(self.library_bytes as u64, 64, "LibraryBytes")?,
        );
        w.uint_order(
            64,
            false,
            pk::from_unsigned(
                self.main_stack_bytes as u64,
                64,
                "MainStackBytes",
            )?,
        );
        w.uint_order(
            64,
            false,
            pk::from_unsigned(
                self.heap_in_use_bytes as u64,
                64,
                "HeapInUseBytes",
            )?,
        );
        w.uint_order(
            64,
            false,
            pk::from_unsigned(
                self.heap_free_bytes as u64,
                64,
                "HeapFreeBytes",
            )?,
        );
        w.uint_order(
            64,
            false,
            pk::from_unsigned(
                self.large_block_bytes as u64,
                64,
                "LargeBlockBytes",
            )?,
        );
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.first_thread as u64, 32, "FirstThread")?,
        );
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.thread_total as u64, 32, "ThreadTotal")?,
        );
        w.uint_order(
            8,
            false,
            pk::from_unsigned(d46 as u64, 8, "ThreadsTold")?,
        );
        {
            let n = pk::dynamic_size(d46 as f64, 1.0, 0.0, 1, 32, "Threads")?;
            if self.threads.len() != n {
                return Err(PacketError::BadSize { field: "Threads" });
            }
            for (i, e) in self.threads.iter().enumerate() {
                {
                    w.uint_order(
                        8,
                        false,
                        pk::from_signed(
                            e.role.0,
                            8,
                            IntEncoding::Unsigned,
                            "Threads",
                        )?,
                    );
                    w.uint_order(
                        32,
                        false,
                        pk::from_unsigned(e.node as u64, 32, "Threads")?,
                    );
                    w.uint_order(
                        32,
                        false,
                        pk::from_unsigned(e.stack_bytes as u64, 32, "Threads")?,
                    );
                    w.uint_order(
                        32,
                        false,
                        pk::from_unsigned(
                            e.deepest_bytes as u64,
                            32,
                            "Threads",
                        )?,
                    );
                    w.uint_order(
                        32,
                        false,
                        pk::from_unsigned(e.built_bytes as u64, 32, "Threads")?,
                    );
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
    /// The number of fields with an alarm.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsLink/QueryConsolidatorAnswer` packet's
    /// fields. Alarms that depend on earlier samples count only this one (see
    /// `monitor`).
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn alarms(&self) -> pk::Alarms<0> {
        let mut a = pk::Alarms::new();
        a
    }

    /// Evaluates the alarms of this `/TcsLink/QueryConsolidatorAnswer` packet's
    /// fields like `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m` - The state of the alarms that depend on earlier samples, which
    ///         the method reads and updates.
    /// * `t` - This sample's time, in seconds.
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn monitor(&self, m: &mut AlarmMonitor, t: f64) -> pk::Alarms<0> {
        let mut a = pk::Alarms::new();
        a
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
}

impl Packet for QueryConsolidatorAnswer {
    const NAME: &'static str = "/TcsLink/QueryConsolidatorAnswer";
    const MAX_BYTES: usize = 579;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v1 = r.uint_order(8, false, "Opcode")? as u8;
        let v2 = r.uint_order(32, false, "Sequence")? as u32;
        let v3 = StatusType(r.uint_order(8, false, "Status")? as i64);
        let v4 = r.uint_order(64, false, "Timestamp")? as u64;
        if !((v1 as i128) == 54) {
            return Err(PacketError::Mismatch {
                container: "/TcsLink/QueryConsolidatorAnswer",
                criterion: "/TcsLink/Opcode == 54",
            });
        }
        let v48 = r.uint_order(32, false, "Node")? as u32;
        let v49 = r.uint_order(64, false, "Sent")? as u64;
        let v50 = r.uint_order(64, false, "SentAllNew")? as u64;
        let v51 = r.uint_order(64, false, "SentInterval")? as u64;
        let v52 = r.uint_order(64, false, "SentMoc")? as u64;
        let v53 = r.uint_order(64, false, "Refused")? as u64;
        let v54 = r.uint_order(32, false, "FirstInput")? as u32;
        let v55 = r.uint_order(32, false, "InputTotal")? as u32;
        let v56 = r.uint_order(8, false, "InputsTold")? as u8;
        let v57 = {
            let n = pk::dynamic_size(v56 as f64, 1.0, 0.0, 1, 32, "Inputs")?;
            let mut a = pk::FixedVec::<InputCountsType, 32>::new();
            for i in 0..n {
                if a.push(InputCountsType {
                    times_held: r.uint_order(64, false, "Inputs")? as u64,
                    times_none: r.uint_order(64, false, "Inputs")? as u64,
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
                node: v48,
                sent: v49,
                sent_all_new: v50,
                sent_interval: v51,
                sent_moc: v52,
                refused: v53,
                first_input: v54,
                input_total: v55,
                inputs: v57,
            },
            r.used(),
        ))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        let d56 = u8::try_from(pk::size_source(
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
        w.uint_order(8, false, pk::from_unsigned(54 as u64, 8, "Opcode")?);
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.sequence as u64, 32, "Sequence")?,
        );
        w.uint_order(
            8,
            false,
            pk::from_signed(self.status.0, 8, IntEncoding::Unsigned, "Status")?,
        );
        w.uint_order(
            64,
            false,
            pk::from_unsigned(self.timestamp as u64, 64, "Timestamp")?,
        );
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.node as u64, 32, "Node")?,
        );
        w.uint_order(
            64,
            false,
            pk::from_unsigned(self.sent as u64, 64, "Sent")?,
        );
        w.uint_order(
            64,
            false,
            pk::from_unsigned(self.sent_all_new as u64, 64, "SentAllNew")?,
        );
        w.uint_order(
            64,
            false,
            pk::from_unsigned(self.sent_interval as u64, 64, "SentInterval")?,
        );
        w.uint_order(
            64,
            false,
            pk::from_unsigned(self.sent_moc as u64, 64, "SentMoc")?,
        );
        w.uint_order(
            64,
            false,
            pk::from_unsigned(self.refused as u64, 64, "Refused")?,
        );
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.first_input as u64, 32, "FirstInput")?,
        );
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.input_total as u64, 32, "InputTotal")?,
        );
        w.uint_order(8, false, pk::from_unsigned(d56 as u64, 8, "InputsTold")?);
        {
            let n = pk::dynamic_size(d56 as f64, 1.0, 0.0, 1, 32, "Inputs")?;
            if self.inputs.len() != n {
                return Err(PacketError::BadSize { field: "Inputs" });
            }
            for (i, e) in self.inputs.iter().enumerate() {
                {
                    w.uint_order(
                        64,
                        false,
                        pk::from_unsigned(e.times_held as u64, 64, "Inputs")?,
                    );
                    w.uint_order(
                        64,
                        false,
                        pk::from_unsigned(e.times_none as u64, 64, "Inputs")?,
                    );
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
}

impl QueryStatusAnswer {
    /// The number of fields with an alarm.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsLink/QueryStatusAnswer` packet's
    /// fields. Alarms that depend on earlier samples count only this one (see
    /// `monitor`).
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn alarms(&self) -> pk::Alarms<0> {
        let mut a = pk::Alarms::new();
        a
    }

    /// Evaluates the alarms of this `/TcsLink/QueryStatusAnswer` packet's
    /// fields like `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m` - The state of the alarms that depend on earlier samples, which
    ///         the method reads and updates.
    /// * `t` - This sample's time, in seconds.
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn monitor(&self, m: &mut AlarmMonitor, t: f64) -> pk::Alarms<0> {
        let mut a = pk::Alarms::new();
        a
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
}

impl Packet for QueryStatusAnswer {
    const NAME: &'static str = "/TcsLink/QueryStatusAnswer";
    const MAX_BYTES: usize = 16;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v1 = r.uint_order(8, false, "Opcode")? as u8;
        let v2 = r.uint_order(32, false, "Sequence")? as u32;
        let v3 = StatusType(r.uint_order(8, false, "Status")? as i64);
        let v4 = r.uint_order(64, false, "Timestamp")? as u64;
        if !((v1 as i128) == 55) {
            return Err(PacketError::Mismatch {
                container: "/TcsLink/QueryStatusAnswer",
                criterion: "/TcsLink/Opcode == 55",
            });
        }
        let v58 = ErrorNumberType(r.uint_order(16, false, "Segsend")? as i64);
        Ok((
            QueryStatusAnswer {
                sequence: v2,
                status: v3,
                timestamp: v4,
                segsend: v58,
            },
            r.used(),
        ))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.uint_order(8, false, pk::from_unsigned(55 as u64, 8, "Opcode")?);
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.sequence as u64, 32, "Sequence")?,
        );
        w.uint_order(
            8,
            false,
            pk::from_signed(self.status.0, 8, IntEncoding::Unsigned, "Status")?,
        );
        w.uint_order(
            64,
            false,
            pk::from_unsigned(self.timestamp as u64, 64, "Timestamp")?,
        );
        w.uint_order(
            16,
            false,
            pk::from_signed(
                self.segsend.0,
                16,
                IntEncoding::Unsigned,
                "Segsend",
            )?,
        );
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
    /// The number of fields with an alarm.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsLink/Ping` packet's fields. Alarms
    /// that depend on earlier samples count only this one (see `monitor`).
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn alarms(&self) -> pk::Alarms<0> {
        let mut a = pk::Alarms::new();
        a
    }

    /// Evaluates the alarms of this `/TcsLink/Ping` packet's fields like
    /// `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m` - The state of the alarms that depend on earlier samples, which
    ///         the method reads and updates.
    /// * `t` - This sample's time, in seconds.
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn monitor(&self, m: &mut AlarmMonitor, t: f64) -> pk::Alarms<0> {
        let mut a = pk::Alarms::new();
        a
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
}

impl Packet for Ping {
    const NAME: &'static str = "/TcsLink/Ping";
    const MAX_BYTES: usize = 5;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v59 = r.uint_order(8, false, "Opcode")? as u8;
        let v60 = r.uint_order(32, false, "Sequence")? as u32;
        if !((v59 as i128) == 1) {
            return Err(PacketError::Mismatch {
                container: "/TcsLink/Ping",
                criterion: "Opcode = 1",
            });
        }
        Ok((Ping { sequence: v60 }, r.used()))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.uint_order(8, false, pk::from_unsigned(1 as u64, 8, "Opcode")?);
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.sequence as u64, 32, "Sequence")?,
        );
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
    /// The number of fields with an alarm.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsLink/StartNode` packet's fields.
    /// Alarms that depend on earlier samples count only this one (see
    /// `monitor`).
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn alarms(&self) -> pk::Alarms<0> {
        let mut a = pk::Alarms::new();
        a
    }

    /// Evaluates the alarms of this `/TcsLink/StartNode` packet's fields like
    /// `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m` - The state of the alarms that depend on earlier samples, which
    ///         the method reads and updates.
    /// * `t` - This sample's time, in seconds.
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn monitor(&self, m: &mut AlarmMonitor, t: f64) -> pk::Alarms<0> {
        let mut a = pk::Alarms::new();
        a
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
}

impl Packet for StartNode {
    const NAME: &'static str = "/TcsLink/StartNode";
    const MAX_BYTES: usize = 9;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v59 = r.uint_order(8, false, "Opcode")? as u8;
        let v60 = r.uint_order(32, false, "Sequence")? as u32;
        if !((v59 as i128) == 48) {
            return Err(PacketError::Mismatch {
                container: "/TcsLink/StartNode",
                criterion: "Opcode = 48",
            });
        }
        let v61 = r.uint_order(32, false, "Node")? as u32;
        Ok((
            StartNode {
                sequence: v60,
                node: v61,
            },
            r.used(),
        ))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.uint_order(8, false, pk::from_unsigned(48 as u64, 8, "Opcode")?);
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.sequence as u64, 32, "Sequence")?,
        );
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.node as u64, 32, "Node")?,
        );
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
    /// The number of fields with an alarm.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsLink/StopNode` packet's fields. Alarms
    /// that depend on earlier samples count only this one (see `monitor`).
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn alarms(&self) -> pk::Alarms<0> {
        let mut a = pk::Alarms::new();
        a
    }

    /// Evaluates the alarms of this `/TcsLink/StopNode` packet's fields like
    /// `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m` - The state of the alarms that depend on earlier samples, which
    ///         the method reads and updates.
    /// * `t` - This sample's time, in seconds.
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn monitor(&self, m: &mut AlarmMonitor, t: f64) -> pk::Alarms<0> {
        let mut a = pk::Alarms::new();
        a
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
}

impl Packet for StopNode {
    const NAME: &'static str = "/TcsLink/StopNode";
    const MAX_BYTES: usize = 9;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v59 = r.uint_order(8, false, "Opcode")? as u8;
        let v60 = r.uint_order(32, false, "Sequence")? as u32;
        if !((v59 as i128) == 49) {
            return Err(PacketError::Mismatch {
                container: "/TcsLink/StopNode",
                criterion: "Opcode = 49",
            });
        }
        let v62 = r.uint_order(32, false, "Node")? as u32;
        Ok((
            StopNode {
                sequence: v60,
                node: v62,
            },
            r.used(),
        ))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.uint_order(8, false, pk::from_unsigned(49 as u64, 8, "Opcode")?);
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.sequence as u64, 32, "Sequence")?,
        );
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.node as u64, 32, "Node")?,
        );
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
    /// The number of fields with an alarm.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsLink/SetNode` packet's fields. Alarms
    /// that depend on earlier samples count only this one (see `monitor`).
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn alarms(&self) -> pk::Alarms<0> {
        let mut a = pk::Alarms::new();
        a
    }

    /// Evaluates the alarms of this `/TcsLink/SetNode` packet's fields like
    /// `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m` - The state of the alarms that depend on earlier samples, which
    ///         the method reads and updates.
    /// * `t` - This sample's time, in seconds.
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn monitor(&self, m: &mut AlarmMonitor, t: f64) -> pk::Alarms<0> {
        let mut a = pk::Alarms::new();
        a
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
}

impl Packet for SetNode {
    const NAME: &'static str = "/TcsLink/SetNode";
    const MAX_BYTES: usize = 332;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v59 = r.uint_order(8, false, "Opcode")? as u8;
        let v60 = r.uint_order(32, false, "Sequence")? as u32;
        if !((v59 as i128) == 50) {
            return Err(PacketError::Mismatch {
                container: "/TcsLink/SetNode",
                criterion: "Opcode = 50",
            });
        }
        let v63 = r.uint_order(32, false, "Node")? as u32;
        let v64 = pk::read_fixed_string::<64, 65>(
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
        let v65 = r.uint_order(16, false, "ValueLength")? as u16;
        let v66 = r.fixed_bytes::<256>(
            pk::dynamic_size(v65 as f64, 8.0, 0.0, 8, 256, "Value")?,
            "Value",
        )?;
        Ok((
            SetNode {
                sequence: v60,
                node: v63,
                attribute: v64,
                value_: v66,
            },
            r.used(),
        ))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        let d65 = u16::try_from(pk::size_source(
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
        w.uint_order(8, false, pk::from_unsigned(50 as u64, 8, "Opcode")?);
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.sequence as u64, 32, "Sequence")?,
        );
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.node as u64, 32, "Node")?,
        );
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
        w.uint_order(
            16,
            false,
            pk::from_unsigned(d65 as u64, 16, "ValueLength")?,
        );
        {
            let n = pk::dynamic_size(d65 as f64, 8.0, 0.0, 8, 256, "Value")?;
            if self.value_.len() != n {
                return Err(PacketError::BadSize { field: "Value" });
            }
            w.bytes(&self.value_);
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
    /// The number of fields with an alarm.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsLink/QueryNode` packet's fields.
    /// Alarms that depend on earlier samples count only this one (see
    /// `monitor`).
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn alarms(&self) -> pk::Alarms<0> {
        let mut a = pk::Alarms::new();
        a
    }

    /// Evaluates the alarms of this `/TcsLink/QueryNode` packet's fields like
    /// `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m` - The state of the alarms that depend on earlier samples, which
    ///         the method reads and updates.
    /// * `t` - This sample's time, in seconds.
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn monitor(&self, m: &mut AlarmMonitor, t: f64) -> pk::Alarms<0> {
        let mut a = pk::Alarms::new();
        a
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
}

impl Packet for QueryNode {
    const NAME: &'static str = "/TcsLink/QueryNode";
    const MAX_BYTES: usize = 9;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v59 = r.uint_order(8, false, "Opcode")? as u8;
        let v60 = r.uint_order(32, false, "Sequence")? as u32;
        if !((v59 as i128) == 51) {
            return Err(PacketError::Mismatch {
                container: "/TcsLink/QueryNode",
                criterion: "Opcode = 51",
            });
        }
        let v67 = r.uint_order(32, false, "Node")? as u32;
        Ok((
            QueryNode {
                sequence: v60,
                node: v67,
            },
            r.used(),
        ))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.uint_order(8, false, pk::from_unsigned(51 as u64, 8, "Opcode")?);
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.sequence as u64, 32, "Sequence")?,
        );
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.node as u64, 32, "Node")?,
        );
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
    /// The number of fields with an alarm.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsLink/QueryNodeSample` packet's fields.
    /// Alarms that depend on earlier samples count only this one (see
    /// `monitor`).
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn alarms(&self) -> pk::Alarms<0> {
        let mut a = pk::Alarms::new();
        a
    }

    /// Evaluates the alarms of this `/TcsLink/QueryNodeSample` packet's fields
    /// like `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m` - The state of the alarms that depend on earlier samples, which
    ///         the method reads and updates.
    /// * `t` - This sample's time, in seconds.
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn monitor(&self, m: &mut AlarmMonitor, t: f64) -> pk::Alarms<0> {
        let mut a = pk::Alarms::new();
        a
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
}

impl Packet for QueryNodeSample {
    const NAME: &'static str = "/TcsLink/QueryNodeSample";
    const MAX_BYTES: usize = 9;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v59 = r.uint_order(8, false, "Opcode")? as u8;
        let v60 = r.uint_order(32, false, "Sequence")? as u32;
        if !((v59 as i128) == 52) {
            return Err(PacketError::Mismatch {
                container: "/TcsLink/QueryNodeSample",
                criterion: "Opcode = 52",
            });
        }
        let v68 = r.uint_order(32, false, "Node")? as u32;
        Ok((
            QueryNodeSample {
                sequence: v60,
                node: v68,
            },
            r.used(),
        ))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.uint_order(8, false, pk::from_unsigned(52 as u64, 8, "Opcode")?);
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.sequence as u64, 32, "Sequence")?,
        );
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.node as u64, 32, "Node")?,
        );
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
    /// The number of fields with an alarm.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsLink/QueryThreads` packet's fields.
    /// Alarms that depend on earlier samples count only this one (see
    /// `monitor`).
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn alarms(&self) -> pk::Alarms<0> {
        let mut a = pk::Alarms::new();
        a
    }

    /// Evaluates the alarms of this `/TcsLink/QueryThreads` packet's fields
    /// like `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m` - The state of the alarms that depend on earlier samples, which
    ///         the method reads and updates.
    /// * `t` - This sample's time, in seconds.
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn monitor(&self, m: &mut AlarmMonitor, t: f64) -> pk::Alarms<0> {
        let mut a = pk::Alarms::new();
        a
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
}

impl Packet for QueryThreads {
    const NAME: &'static str = "/TcsLink/QueryThreads";
    const MAX_BYTES: usize = 9;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v59 = r.uint_order(8, false, "Opcode")? as u8;
        let v60 = r.uint_order(32, false, "Sequence")? as u32;
        if !((v59 as i128) == 53) {
            return Err(PacketError::Mismatch {
                container: "/TcsLink/QueryThreads",
                criterion: "Opcode = 53",
            });
        }
        let v69 = r.uint_order(32, false, "First")? as u32;
        Ok((
            QueryThreads {
                sequence: v60,
                first: v69,
            },
            r.used(),
        ))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.uint_order(8, false, pk::from_unsigned(53 as u64, 8, "Opcode")?);
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.sequence as u64, 32, "Sequence")?,
        );
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.first as u64, 32, "First")?,
        );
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
    /// The number of fields with an alarm.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsLink/QueryConsolidator` packet's
    /// fields. Alarms that depend on earlier samples count only this one (see
    /// `monitor`).
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn alarms(&self) -> pk::Alarms<0> {
        let mut a = pk::Alarms::new();
        a
    }

    /// Evaluates the alarms of this `/TcsLink/QueryConsolidator` packet's
    /// fields like `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m` - The state of the alarms that depend on earlier samples, which
    ///         the method reads and updates.
    /// * `t` - This sample's time, in seconds.
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn monitor(&self, m: &mut AlarmMonitor, t: f64) -> pk::Alarms<0> {
        let mut a = pk::Alarms::new();
        a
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
}

impl Packet for QueryConsolidator {
    const NAME: &'static str = "/TcsLink/QueryConsolidator";
    const MAX_BYTES: usize = 13;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v59 = r.uint_order(8, false, "Opcode")? as u8;
        let v60 = r.uint_order(32, false, "Sequence")? as u32;
        if !((v59 as i128) == 54) {
            return Err(PacketError::Mismatch {
                container: "/TcsLink/QueryConsolidator",
                criterion: "Opcode = 54",
            });
        }
        let v70 = r.uint_order(32, false, "Node")? as u32;
        let v71 = r.uint_order(32, false, "First")? as u32;
        Ok((
            QueryConsolidator {
                sequence: v60,
                node: v70,
                first: v71,
            },
            r.used(),
        ))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.uint_order(8, false, pk::from_unsigned(54 as u64, 8, "Opcode")?);
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.sequence as u64, 32, "Sequence")?,
        );
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.node as u64, 32, "Node")?,
        );
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.first as u64, 32, "First")?,
        );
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
    /// The number of fields with an alarm.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of this `/TcsLink/QueryStatus` packet's fields.
    /// Alarms that depend on earlier samples count only this one (see
    /// `monitor`).
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn alarms(&self) -> pk::Alarms<0> {
        let mut a = pk::Alarms::new();
        a
    }

    /// Evaluates the alarms of this `/TcsLink/QueryStatus` packet's fields like
    /// `alarms()`, counting the earlier samples for change ranges,
    /// minViolations and minConformance.
    ///
    /// # Arguments
    ///
    /// * `m` - The state of the alarms that depend on earlier samples, which
    ///         the method reads and updates.
    /// * `t` - This sample's time, in seconds.
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn monitor(&self, m: &mut AlarmMonitor, t: f64) -> pk::Alarms<0> {
        let mut a = pk::Alarms::new();
        a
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
}

impl Packet for QueryStatus {
    const NAME: &'static str = "/TcsLink/QueryStatus";
    const MAX_BYTES: usize = 5;

    fn decode_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = BitReader::new(data);
        let v59 = r.uint_order(8, false, "Opcode")? as u8;
        let v60 = r.uint_order(32, false, "Sequence")? as u32;
        if !((v59 as i128) == 55) {
            return Err(PacketError::Mismatch {
                container: "/TcsLink/QueryStatus",
                criterion: "Opcode = 55",
            });
        }
        Ok((QueryStatus { sequence: v60 }, r.used()))
    }

    fn encode_into(&self, w: &mut BitWriter<'_>) -> Result<()> {
        w.uint_order(8, false, pk::from_unsigned(55 as u64, 8, "Opcode")?);
        w.uint_order(
            32,
            false,
            pk::from_unsigned(self.sequence as u64, 32, "Sequence")?,
        );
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
        let v1 = r.uint_order(8, false, "Opcode")? as u8;
        let v2 = r.uint_order(32, false, "Sequence")? as u32;
        let v3 = StatusType(r.uint_order(8, false, "Status")? as i64);
        let v4 = r.uint_order(64, false, "Timestamp")? as u64;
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
            let v5 = r.uint_order(32, false, "Node")? as u32;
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
            let v6 = r.uint_order(32, false, "Node")? as u32;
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
            let v7 = r.uint_order(32, false, "Node")? as u32;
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
            let v9 = r.uint_order(32, false, "Node")? as u32;
            let v10 = r.uint_order(8, false, "Enabled")? != 0;
            let v11 = r.uint_order(64, false, "TakenBytes")? as u64;
            let v12 = r.uint_order(64, false, "Reads")? as u64;
            let v13 = r.uint_order(64, false, "ReadsFailed")? as u64;
            let v14 = r.uint_order(64, false, "GivenBytes")? as u64;
            let v15 = r.uint_order(64, false, "Writes")? as u64;
            let v16 = r.uint_order(64, false, "WritesFailed")? as u64;
            let v17 = r.uint_order(64, false, "Dropped")? as u64;
            let v18 = r.uint_order(64, false, "Asks")? as u64;
            let v19 = r.uint_order(64, false, "AsksFailed")? as u64;
            let v20 = r.uint_order(64, false, "Strangers")? as u64;
            let v21 = r.uint_order(8, false, "MovedKnown")? != 0;
            let v22 = r.uint_order(64, false, "LastMoved")? as u64;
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
                }),
                r.used(),
            ));
        }
        if (v1 as i128) == 52 {
            let v23 = r.uint_order(32, false, "Node")? as u32;
            let v24 = r.uint_order(8, false, "TakenKnown")? != 0;
            let v25 = r.uint_order(64, false, "TakenTime")? as u64;
            let v26 = r.uint_order(8, false, "TakenLength")? as u8;
            let v27 = r.uint_order(32, false, "TakenTotal")? as u32;
            let v28 = r.fixed_bytes::<8>(8, "TakenBytesShown")?;
            let v29 = r.uint_order(8, false, "GivenKnown")? != 0;
            let v30 = r.uint_order(64, false, "GivenTime")? as u64;
            let v31 = r.uint_order(8, false, "GivenLength")? as u8;
            let v32 = r.uint_order(32, false, "GivenTotal")? as u32;
            let v33 = r.fixed_bytes::<8>(8, "GivenBytesShown")?;
            return Ok((
                Self::QueryNodeSampleAnswer(QueryNodeSampleAnswer {
                    sequence: v2,
                    status: v3,
                    timestamp: v4,
                    node: v23,
                    taken_known: v24,
                    taken_time: v25,
                    taken_length: v26,
                    taken_total: v27,
                    taken_bytes_shown: v28,
                    given_known: v29,
                    given_time: v30,
                    given_length: v31,
                    given_total: v32,
                    given_bytes_shown: v33,
                }),
                r.used(),
            ));
        }
        if (v1 as i128) == 53 {
            let v34 = r.uint_order(64, false, "MappedBytes")? as u64;
            let v35 = r.uint_order(64, false, "ResidentBytes")? as u64;
            let v36 = r.uint_order(64, false, "LockedBytes")? as u64;
            let v37 = r.uint_order(64, false, "LockLimitBytes")? as u64;
            let v38 = r.uint_order(64, false, "CodeBytes")? as u64;
            let v39 = r.uint_order(64, false, "LibraryBytes")? as u64;
            let v40 = r.uint_order(64, false, "MainStackBytes")? as u64;
            let v41 = r.uint_order(64, false, "HeapInUseBytes")? as u64;
            let v42 = r.uint_order(64, false, "HeapFreeBytes")? as u64;
            let v43 = r.uint_order(64, false, "LargeBlockBytes")? as u64;
            let v44 = r.uint_order(32, false, "FirstThread")? as u32;
            let v45 = r.uint_order(32, false, "ThreadTotal")? as u32;
            let v46 = r.uint_order(8, false, "ThreadsTold")? as u8;
            let v47 = {
                let n =
                    pk::dynamic_size(v46 as f64, 1.0, 0.0, 1, 32, "Threads")?;
                let mut a = pk::FixedVec::<ThreadType, 32>::new();
                for i in 0..n {
                    if a.push(ThreadType {
                        role: ThreadRoleType(
                            r.uint_order(8, false, "Threads")? as i64,
                        ),
                        node: r.uint_order(32, false, "Threads")? as u32,
                        stack_bytes: r.uint_order(32, false, "Threads")? as u32,
                        deepest_bytes: r.uint_order(32, false, "Threads")?
                            as u32,
                        built_bytes: r.uint_order(32, false, "Threads")? as u32,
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
                    mapped_bytes: v34,
                    resident_bytes: v35,
                    locked_bytes: v36,
                    lock_limit_bytes: v37,
                    code_bytes: v38,
                    library_bytes: v39,
                    main_stack_bytes: v40,
                    heap_in_use_bytes: v41,
                    heap_free_bytes: v42,
                    large_block_bytes: v43,
                    first_thread: v44,
                    thread_total: v45,
                    threads: v47,
                }),
                r.used(),
            ));
        }
        if (v1 as i128) == 54 {
            let v48 = r.uint_order(32, false, "Node")? as u32;
            let v49 = r.uint_order(64, false, "Sent")? as u64;
            let v50 = r.uint_order(64, false, "SentAllNew")? as u64;
            let v51 = r.uint_order(64, false, "SentInterval")? as u64;
            let v52 = r.uint_order(64, false, "SentMoc")? as u64;
            let v53 = r.uint_order(64, false, "Refused")? as u64;
            let v54 = r.uint_order(32, false, "FirstInput")? as u32;
            let v55 = r.uint_order(32, false, "InputTotal")? as u32;
            let v56 = r.uint_order(8, false, "InputsTold")? as u8;
            let v57 = {
                let n =
                    pk::dynamic_size(v56 as f64, 1.0, 0.0, 1, 32, "Inputs")?;
                let mut a = pk::FixedVec::<InputCountsType, 32>::new();
                for i in 0..n {
                    if a.push(InputCountsType {
                        times_held: r.uint_order(64, false, "Inputs")? as u64,
                        times_none: r.uint_order(64, false, "Inputs")? as u64,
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
                    node: v48,
                    sent: v49,
                    sent_all_new: v50,
                    sent_interval: v51,
                    sent_moc: v52,
                    refused: v53,
                    first_input: v54,
                    input_total: v55,
                    inputs: v57,
                }),
                r.used(),
            ));
        }
        if (v1 as i128) == 55 {
            let v58 =
                ErrorNumberType(r.uint_order(16, false, "Segsend")? as i64);
            return Ok((
                Self::QueryStatusAnswer(QueryStatusAnswer {
                    sequence: v2,
                    status: v3,
                    timestamp: v4,
                    segsend: v58,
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
    /// The most fields with an alarm that a member has.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of the fields of this packet derived from
    /// `/TcsLink/AnswerLayout`, as its own `alarms()` does.
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn alarms(&self) -> pk::Alarms<0> {
        let mut out = pk::Alarms::new();
        match self {
            Self::PingAnswer(p) => {
                for a in p.alarms().as_slice() {
                    out.push(a.field, a.level);
                }
            }
            Self::StartNodeAnswer(p) => {
                for a in p.alarms().as_slice() {
                    out.push(a.field, a.level);
                }
            }
            Self::StopNodeAnswer(p) => {
                for a in p.alarms().as_slice() {
                    out.push(a.field, a.level);
                }
            }
            Self::SetNodeAnswer(p) => {
                for a in p.alarms().as_slice() {
                    out.push(a.field, a.level);
                }
            }
            Self::QueryNodeAnswer(p) => {
                for a in p.alarms().as_slice() {
                    out.push(a.field, a.level);
                }
            }
            Self::QueryNodeSampleAnswer(p) => {
                for a in p.alarms().as_slice() {
                    out.push(a.field, a.level);
                }
            }
            Self::QueryThreadsAnswer(p) => {
                for a in p.alarms().as_slice() {
                    out.push(a.field, a.level);
                }
            }
            Self::QueryConsolidatorAnswer(p) => {
                for a in p.alarms().as_slice() {
                    out.push(a.field, a.level);
                }
            }
            Self::QueryStatusAnswer(p) => {
                for a in p.alarms().as_slice() {
                    out.push(a.field, a.level);
                }
            }
        }
        out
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

    /// Evaluates the alarms of the fields of this packet derived from
    /// `/TcsLink/AnswerLayout`, as its own `monitor()` does.
    ///
    /// # Arguments
    ///
    /// * `m` - The state of the alarms that depend on earlier samples, which
    ///         the method reads and updates.
    /// * `t` - This sample's time, in seconds.
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn monitor(&self, m: &mut AlarmMonitor, t: f64) -> pk::Alarms<0> {
        let mut out = pk::Alarms::new();
        match self {
            Self::PingAnswer(p) => {
                for a in p.monitor(m, t).as_slice() {
                    out.push(a.field, a.level);
                }
            }
            Self::StartNodeAnswer(p) => {
                for a in p.monitor(m, t).as_slice() {
                    out.push(a.field, a.level);
                }
            }
            Self::StopNodeAnswer(p) => {
                for a in p.monitor(m, t).as_slice() {
                    out.push(a.field, a.level);
                }
            }
            Self::SetNodeAnswer(p) => {
                for a in p.monitor(m, t).as_slice() {
                    out.push(a.field, a.level);
                }
            }
            Self::QueryNodeAnswer(p) => {
                for a in p.monitor(m, t).as_slice() {
                    out.push(a.field, a.level);
                }
            }
            Self::QueryNodeSampleAnswer(p) => {
                for a in p.monitor(m, t).as_slice() {
                    out.push(a.field, a.level);
                }
            }
            Self::QueryThreadsAnswer(p) => {
                for a in p.monitor(m, t).as_slice() {
                    out.push(a.field, a.level);
                }
            }
            Self::QueryConsolidatorAnswer(p) => {
                for a in p.monitor(m, t).as_slice() {
                    out.push(a.field, a.level);
                }
            }
            Self::QueryStatusAnswer(p) => {
                for a in p.monitor(m, t).as_slice() {
                    out.push(a.field, a.level);
                }
            }
        }
        out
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
        let v59 = r.uint_order(8, false, "Opcode")? as u8;
        let v60 = r.uint_order(32, false, "Sequence")? as u32;
        if (v59 as i128) == 1 {
            return Ok((Self::Ping(Ping { sequence: v60 }), r.used()));
        }
        if (v59 as i128) == 48 {
            let v61 = r.uint_order(32, false, "Node")? as u32;
            return Ok((
                Self::StartNode(StartNode {
                    sequence: v60,
                    node: v61,
                }),
                r.used(),
            ));
        }
        if (v59 as i128) == 49 {
            let v62 = r.uint_order(32, false, "Node")? as u32;
            return Ok((
                Self::StopNode(StopNode {
                    sequence: v60,
                    node: v62,
                }),
                r.used(),
            ));
        }
        if (v59 as i128) == 50 {
            let v63 = r.uint_order(32, false, "Node")? as u32;
            let v64 = pk::read_fixed_string::<64, 65>(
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
            let v65 = r.uint_order(16, false, "ValueLength")? as u16;
            let v66 = r.fixed_bytes::<256>(
                pk::dynamic_size(v65 as f64, 8.0, 0.0, 8, 256, "Value")?,
                "Value",
            )?;
            return Ok((
                Self::SetNode(SetNode {
                    sequence: v60,
                    node: v63,
                    attribute: v64,
                    value_: v66,
                }),
                r.used(),
            ));
        }
        if (v59 as i128) == 51 {
            let v67 = r.uint_order(32, false, "Node")? as u32;
            return Ok((
                Self::QueryNode(QueryNode {
                    sequence: v60,
                    node: v67,
                }),
                r.used(),
            ));
        }
        if (v59 as i128) == 52 {
            let v68 = r.uint_order(32, false, "Node")? as u32;
            return Ok((
                Self::QueryNodeSample(QueryNodeSample {
                    sequence: v60,
                    node: v68,
                }),
                r.used(),
            ));
        }
        if (v59 as i128) == 53 {
            let v69 = r.uint_order(32, false, "First")? as u32;
            return Ok((
                Self::QueryThreads(QueryThreads {
                    sequence: v60,
                    first: v69,
                }),
                r.used(),
            ));
        }
        if (v59 as i128) == 54 {
            let v70 = r.uint_order(32, false, "Node")? as u32;
            let v71 = r.uint_order(32, false, "First")? as u32;
            return Ok((
                Self::QueryConsolidator(QueryConsolidator {
                    sequence: v60,
                    node: v70,
                    first: v71,
                }),
                r.used(),
            ));
        }
        if (v59 as i128) == 55 {
            return Ok((
                Self::QueryStatus(QueryStatus { sequence: v60 }),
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
    /// The most fields with an alarm that a member has.
    pub const ALARMS: usize = 0;

    /// Evaluates the alarms of the fields of this packet derived from
    /// `/TcsLink/TcsCommand`, as its own `alarms()` does.
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn alarms(&self) -> pk::Alarms<0> {
        let mut out = pk::Alarms::new();
        match self {
            Self::Ping(p) => {
                for a in p.alarms().as_slice() {
                    out.push(a.field, a.level);
                }
            }
            Self::StartNode(p) => {
                for a in p.alarms().as_slice() {
                    out.push(a.field, a.level);
                }
            }
            Self::StopNode(p) => {
                for a in p.alarms().as_slice() {
                    out.push(a.field, a.level);
                }
            }
            Self::SetNode(p) => {
                for a in p.alarms().as_slice() {
                    out.push(a.field, a.level);
                }
            }
            Self::QueryNode(p) => {
                for a in p.alarms().as_slice() {
                    out.push(a.field, a.level);
                }
            }
            Self::QueryNodeSample(p) => {
                for a in p.alarms().as_slice() {
                    out.push(a.field, a.level);
                }
            }
            Self::QueryThreads(p) => {
                for a in p.alarms().as_slice() {
                    out.push(a.field, a.level);
                }
            }
            Self::QueryConsolidator(p) => {
                for a in p.alarms().as_slice() {
                    out.push(a.field, a.level);
                }
            }
            Self::QueryStatus(p) => {
                for a in p.alarms().as_slice() {
                    out.push(a.field, a.level);
                }
            }
        }
        out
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

    /// Evaluates the alarms of the fields of this packet derived from
    /// `/TcsLink/TcsCommand`, as its own `monitor()` does.
    ///
    /// # Arguments
    ///
    /// * `m` - The state of the alarms that depend on earlier samples, which
    ///         the method reads and updates.
    /// * `t` - This sample's time, in seconds.
    ///
    /// # Returns
    ///
    /// The alarm level of each field with an alarm, `None` when the field is
    /// absent.
    pub fn monitor(&self, m: &mut AlarmMonitor, t: f64) -> pk::Alarms<0> {
        let mut out = pk::Alarms::new();
        match self {
            Self::Ping(p) => {
                for a in p.monitor(m, t).as_slice() {
                    out.push(a.field, a.level);
                }
            }
            Self::StartNode(p) => {
                for a in p.monitor(m, t).as_slice() {
                    out.push(a.field, a.level);
                }
            }
            Self::StopNode(p) => {
                for a in p.monitor(m, t).as_slice() {
                    out.push(a.field, a.level);
                }
            }
            Self::SetNode(p) => {
                for a in p.monitor(m, t).as_slice() {
                    out.push(a.field, a.level);
                }
            }
            Self::QueryNode(p) => {
                for a in p.monitor(m, t).as_slice() {
                    out.push(a.field, a.level);
                }
            }
            Self::QueryNodeSample(p) => {
                for a in p.monitor(m, t).as_slice() {
                    out.push(a.field, a.level);
                }
            }
            Self::QueryThreads(p) => {
                for a in p.monitor(m, t).as_slice() {
                    out.push(a.field, a.level);
                }
            }
            Self::QueryConsolidator(p) => {
                for a in p.monitor(m, t).as_slice() {
                    out.push(a.field, a.level);
                }
            }
            Self::QueryStatus(p) => {
                for a in p.monitor(m, t).as_slice() {
                    out.push(a.field, a.level);
                }
            }
        }
        out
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

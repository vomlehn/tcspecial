//! The simulator's own configuration file
//!
//! A tcspecial configuration file describes payloads: which data handlers
//! exist, how tcspecial reaches each one, and how big its packets are. None of
//! that is enough to simulate one. How fast a payload produces packets, and how
//! the simulator divides a packet into segments, are properties of the
//! simulation rather than of the payload, so they are carried here instead.
//!
//! The two files are joined by name. A simulated payload names the data handler
//! it simulates, and may name a group to take its settings from:
//!
//! ```yaml
//! simulated_payload_groups:
//!   - group: steady_1hz
//!     packet_interval: 1 s
//!     segment_interval: 1 s
//!
//! simulated_payloads:
//!   - type network:
//!       - payload: DH0
//!         protocol: udp
//!         group: steady_1hz
//!       - payload: DH3
//!         protocol: tcp
//!         packet_interval: 500 ms
//! ```
//!
//! The simulated payloads are grouped by type, as a configuration's nodes
//! are, and a group is named by the word `group`: see [`crate::sim_handler`].
//! The kind and the transport are the payload configuration's, not this
//! file's: they are stated here only so that a simulator file paired with the
//! wrong tcspecial configuration is an error rather than a run that produces
//! nothing. Nothing in the file is in an order that means anything: its
//! payloads and its groups are held in name order.
//!
//! A group carries what several simulated payloads have in common; a payload
//! overrides any of it for itself. The format is chosen from the file
//! extension by [`ConfigFormat::from_data_path`], so the same configuration
//! can be written in YAML or XML; a simulator file keeps its language's
//! extension, `.yaml`, where a tcspecial configuration's is `.ytcs`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::Path;
use tcsos::time::Duration;

use crate::node::physical::setting::{
    quantity, size_of, time_of, wander_of, Wander,
};
use crate::node::physical::terminal::{At, Direction, Kind, Terminal};
use crate::node::physical::{Model, PhysicalProblem, WorldSection};
use crate::simulate::Mode;
use crate::verify::About;
use crate::{
    one_host, ConfigFormat, DHConfig, DHType, EndpointConfig, NetworkProtocol,
    TcsError, TcsResult,
};
use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};

/// What can be wrong with a simulator configuration, once it has parsed.
///
/// Every one of these is a file that would otherwise simulate the wrong thing
/// quietly: a payload nobody drives, a name that matches nothing, or a rate
/// that was never stated.
#[derive(Debug, PartialEq, Eq)]
pub enum SimConfigError {
    /// Two groups, or two simulated payloads, share a name.
    Duplicate { what: &'static str, name: String },
    /// A simulated payload names a group the file does not define.
    UnknownGroup { payload: String, group: String },
    /// A simulated payload names no data handler of the tcspecial
    /// configuration.
    UnknownPayload { payload: String },
    /// A data handler has no simulated payload to drive it.
    Unsimulated { handler: String },
    /// A simulated payload with no `simulate`, from itself or its group.
    SimulateUnstated { payload: String },
    /// A simulated payload that states `simulate` and names a group that
    /// states it too.
    SimulateTwice { payload: String, group: String },
    /// Something wrong with the physical model, or with how the simulated
    /// payloads are joined to it: a component whose figures cannot be read,
    /// that nothing is joined to, or whose input is driven twice.
    BadPhysical(PhysicalProblem),
    /// A payload whose connection to the physical model is not one.
    BadAttachment { payload: String, why: String },
    /// A group is defined that no simulated payload names.
    ///
    /// Reported in the wording the endpoint and payload configuration formats
    /// use for the same rule, so that one rule reads as one rule wherever it
    /// is met.
    UnusedGroup { group: String },
    /// Neither a simulated payload nor its group states a packet interval.
    NoPacketInterval { payload: String },
    /// A triggered payload was given a packet interval, which it has nothing
    /// to do with: it sends when it is asked.
    IntervalForATriggeredPayload {
        payload: String,
        setting: &'static str,
    },
    /// A payload that is only driven was given a packet interval, which it
    /// has nothing to do with: it sends nothing.
    IntervalForADrivenPayload {
        payload: String,
        setting: &'static str,
    },
    /// A segment larger than the packet it is a piece of.
    SegmentLargerThanPacket {
        payload: String,
        segment: u32,
        packet: usize,
    },
    /// A setting that is a length of time and does not read as one.
    NotAnInterval {
        payload: String,
        setting: &'static str,
        why: String,
    },
    /// A percentage outside nought to a hundred.
    NotAPercentage {
        payload: String,
        setting: &'static str,
        given: u32,
    },
    /// A fault a payload of this kind cannot have.
    FaultForTheWrongPayload {
        payload: String,
        fault: &'static str,
        why: &'static str,
    },
    /// A simulated payload that does not say what kind of payload it is.
    NoKind { payload: String, actually: DHType },
    /// A word that names no kind of payload.
    NoSuchKind { payload: String, given: String },
    /// The two files disagree about what kind of payload this is.
    KindMismatch {
        payload: String,
        in_payload_file: DHType,
        in_sim_file: DHType,
    },
    /// A device's payload under another maker or part than its node is
    /// under in the configuration, or under none where it is under one.
    PartMismatch {
        payload: String,
        in_payload_file: Option<crate::graph::PartOf>,
        in_sim_file: Option<crate::graph::PartOf>,
    },
    /// A network payload that does not say which transport.
    NoProtocol {
        payload: String,
        actually: NetworkProtocol,
    },
    /// A word that names no transport.
    NoSuchProtocol { payload: String, given: String },
    /// The two files disagree about the transport.
    ProtocolMismatch {
        payload: String,
        in_payload_file: NetworkProtocol,
        in_sim_file: NetworkProtocol,
    },
    /// A setting that belongs to a network payload, stated by a payload of
    /// some other kind.
    NotForThisKind {
        payload: String,
        kind: DHType,
        setting: &'static str,
    },
    /// An address of its own, stated for a payload that has none to bind.
    NoAddressOfItsOwn {
        payload: String,
        setting: &'static str,
        why: &'static str,
    },
    /// A payload asked to bind the very socket its handler binds.
    OneSocketForBothEnds { payload: String, what: String },
    /// A `payload_address` that is not `host:port`, a host, or a path.
    BadOwnAddress { payload: String, why: String },
    /// Where the payload is, written here, where it is not decided.
    TheOtherFilesBusiness {
        what: &'static str,
        name: String,
        given: &'static str,
    },
    /// A setting there was before a simulated payload was joined to the
    /// physical model by a terminal, told what it is now.
    MovedSetting {
        what: &'static str,
        name: String,
        given: &'static str,
    },
    /// A word that is not a setting at all, which is what a misspelled
    /// setting looks like.
    NoSuchSetting {
        what: &'static str,
        name: String,
        given: String,
    },
    /// A payload the simulator has no way to simulate.
    ///
    /// A rule about the simulator rather than about either file, and asked
    /// here all the same: tcs-sim refuses such a payload as it starts, and a
    /// pair of files `tcs-verify` passed would otherwise be a pair tcs-sim will
    /// not run. `why` is the whole sentence, from [`simulable`].
    CannotSimulate { payload: String, why: String },
}

impl fmt::Display for SimConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SimConfigError::Duplicate { what, name } => {
                write!(f, "{} \"{}\" is defined more than once", what, name)
            }
            SimConfigError::UnknownGroup { payload, group } => write!(
                f,
                "simulated payload \"{}\" names group \"{}\", which is not \
                 defined",
                payload, group
            ),
            SimConfigError::UnknownPayload { payload } => write!(
                f,
                "\"{}\" is simulated, but the payload configuration has no \
                 data handler of that name",
                payload
            ),
            SimConfigError::SimulateUnstated { payload } => write!(
                f,
                "\"{payload}\" says nowhere whether it is simulated: give it \
                 simulate: true for tcs-sim to simulate it, or simulate: \
                 false for the real device, or give it to a group that says"
            ),
            SimConfigError::SimulateTwice { payload, group } => write!(
                f,
                "\"{payload}\" states simulate, and so does its group \"\
                 {group}\": a payload does not override its group's simulate, \
                 so take it out of one of the two -- out of the payload, or \
                 out of the group and into each payload in it"
            ),
            SimConfigError::Unsimulated { handler } => write!(
                f,
                "data handler \"{}\" has no simulated payload: add one naming \
                 it, or remove the handler",
                handler
            ),
            SimConfigError::UnusedGroup { group } => write!(
                f,
                "simulated payload group \"{}\" is named by no simulated \
                 payload: name it from one, or remove the group",
                group
            ),
            SimConfigError::NotAnInterval {
                payload,
                setting,
                why,
            } => write!(f, "simulated payload \"{payload}\": {setting}: {why}"),
            SimConfigError::IntervalForADrivenPayload { payload, setting } => {
                write!(
                f,
                "simulated payload \"{payload}\" is only driven -- the vehicle \
                 writes to it and reads nothing from it -- so it sends \
                 nothing, and {setting} governs nothing: take it out"
            )
            }
            SimConfigError::SegmentLargerThanPacket {
                payload,
                segment,
                packet,
            } => write!(
                f,
                "simulated payload \"{payload}\": segment_size is {segment} \
                 bytes, and a segment is a piece of a packet, which is \
                 {packet}: make segment_size {packet} or less, or leave it \
                 out for one segment a packet"
            ),
            SimConfigError::NoPacketInterval { payload } => write!(
                f,
                "simulated payload \"{}\" has no packet interval: state one \
                 for it or in the group it names",
                payload
            ),
            SimConfigError::NotAPercentage {
                payload,
                setting,
                given,
            } => write!(
                f,
                "simulated payload \"{}\" gives {} as {}, which is a \
                 percentage: nought to a hundred",
                payload, given, setting
            ),
            SimConfigError::FaultForTheWrongPayload {
                payload,
                fault,
                why,
            } => write!(
                f,
                "simulated payload \"{}\" asks for {}, which it cannot have: \
                 {}",
                payload, fault, why
            ),
            SimConfigError::NoSuchSetting { what, name, given } => write!(
                f,
                "{} \"{}\" states \"{}\", which is not a setting. A word this \
                 file does not know is refused rather than ignored: a \
                 misspelled setting that was ignored would have the simulator \
                 do something other than what the file asked for, and say \
                 nothing",
                what, name, given
            ),
            SimConfigError::NoKind { payload, actually } => write!(
                f,
                "simulated payload \"{}\" does not say what kind of payload it \
                 simulates: write it under type {}, as the payload \
                 configuration does. It is stated in both files so that the \
                 two can be checked against each other, which is the only \
                 thing that catches a simulator file paired with the wrong \
                 tcspecial configuration",
                payload,
                actually.spelling()
            ),
            SimConfigError::NoSuchKind { payload, given } => write!(
                f,
                "simulated payload \"{}\" is a \"{}\" payload, which is not a \
                 kind: expected {}",
                payload,
                given,
                DHType::spellings()
            ),
            SimConfigError::KindMismatch {
                payload,
                in_payload_file,
                in_sim_file,
            } => write!(
                f,
                "simulated payload \"{}\" is written under type {} here and \
                 under type {} in the payload configuration. Both files \
                 describe the one payload, so they cannot disagree about its \
                 kind: either this is not the tcspecial configuration these \
                 settings were written for, or one of the two has been changed \
                 and the other has not",
                payload,
                in_sim_file.spelling(),
                in_payload_file.spelling()
            ),
            SimConfigError::PartMismatch {
                payload,
                in_payload_file,
                in_sim_file,
            } => {
                let said = |part: &Option<crate::graph::PartOf>| match part {
                    Some(part) => format!(
                        "under manufacturer {} and part {}",
                        part.manufacturer, part.part
                    ),
                    None => "under no maker".to_string(),
                };
                write!(
                    f,
                    "simulated payload \"{payload}\" is written {} here and \
                     {} in the payload configuration. Both files describe \
                     the one payload, so they cannot disagree about what \
                     part it is: write it under the same maker and part in \
                     both",
                    said(in_sim_file),
                    said(in_payload_file)
                )
            }
            SimConfigError::NoProtocol { payload, actually } => write!(
                f,
                "simulated payload \"{}\" is a network payload and does not \
                 say which transport: state protocol: {}, as the payload \
                 configuration does. Which transport it is decides what the \
                 payload can be made to do -- only a stream can be hung up on, \
                 and only a stream can be triggered -- so a network payload \
                 states it in both files",
                payload,
                actually.spelling()
            ),
            SimConfigError::NoSuchProtocol { payload, given } => write!(
                f,
                "simulated payload \"{}\" speaks \"{}\", which is not a \
                 protocol: expected {}",
                payload,
                given,
                NetworkProtocol::spellings()
            ),
            SimConfigError::ProtocolMismatch {
                payload,
                in_payload_file,
                in_sim_file,
            } => write!(
                f,
                "simulated payload \"{}\" speaks {} here and {} in the payload \
                 configuration. The transport decides how the payload is \
                 reached and what it can be asked to do, so the two files \
                 cannot disagree about it",
                payload,
                in_sim_file.spelling(),
                in_payload_file.spelling()
            ),
            SimConfigError::NotForThisKind {
                payload,
                kind,
                setting,
            } => write!(
                f,
                "simulated payload \"{}\" is a {} payload and states {}, which \
                 only a network payload has",
                payload,
                kind.spelling(),
                setting
            ),
            SimConfigError::NoAddressOfItsOwn {
                payload,
                setting,
                why,
            } => write!(
                f,
                "simulated payload \"{}\" states {}, which it has no use for: \
                 {}",
                payload, setting, why
            ),
            SimConfigError::BadOwnAddress { payload, why } => write!(
                f,
                "simulated payload \"{payload}\": payload_address: {why}"
            ),
            SimConfigError::OneSocketForBothEnds { payload, what } => write!(
                f,
                "simulated payload \"{}\" would bind {}, which is the \
                 handler's own end of the link: a socket cannot be bound \
                 twice, and the two ends of a link are two sockets",
                payload, what
            ),
            SimConfigError::TheOtherFilesBusiness { what, name, given } => {
                write!(
                    f,
                    "{} \"{}\" states {}, which belongs in the tcspecial \
                     configuration file: the simulator takes where a payload \
                     is from there. What this file may say is where the \
                     payload answers from -- payload_address, the payload's \
                     own end of the link -- which nothing else states",
                    what, name, given
                )
            }
            SimConfigError::CannotSimulate { why, .. } => write!(f, "{why}"),
            SimConfigError::BadPhysical(problem) => write!(f, "{problem}"),
            SimConfigError::MovedSetting { what, name, given } => write!(
                f,
                "{what} \"{name}\" states {given}, which is no longer a \
                 setting: {MOVED_ATTACHMENT}"
            ),
            SimConfigError::BadAttachment { payload, why } => {
                write!(f, "simulated payload \"{payload}\": {why}")
            }
            SimConfigError::IntervalForATriggeredPayload {
                payload,
                setting,
            } => write!(
                f,
                "simulated payload \"{}\" is triggered, so it sends when \
                 tcspecial asks and has no timing of its own: {} belongs to a \
                 payload that sends on its own, and the rate a triggered one \
                 is asked at is trigger_interval in the payload configuration",
                payload, setting
            ),
        }
    }
}

impl SimConfigError {
    /// Which entry of the file this is about, which is how `tcs-verify` finds
    /// the line it belongs to. See [`crate::verify`].
    ///
    /// A handler nothing simulates is the one that is about no entry: there
    /// is nothing in the file to point at, the mistake being that an entry is
    /// missing, so it is reported against the section the entry belongs in.
    ///
    /// # Returns
    ///
    /// The payload, group or section of the simulator file the problem is
    /// about.
    pub fn about(&self) -> About {
        // Two of these name a payload or a group according to what they were
        // asked about, the rule being the same for both.
        let either = |what: &str, name: &str| {
            if what.contains("group") {
                About::SimGroup(name.to_string())
            } else {
                About::SimPayload(name.to_string())
            }
        };

        match self {
            SimConfigError::Duplicate { what, name } => either(what, name),
            SimConfigError::TheOtherFilesBusiness { what, name, .. } => {
                either(what, name)
            }
            SimConfigError::NoSuchSetting { what, name, .. }
            | SimConfigError::MovedSetting { what, name, .. } => {
                either(what, name)
            }

            SimConfigError::UnusedGroup { group } => {
                About::SimGroup(group.clone())
            }

            SimConfigError::Unsimulated { .. } => {
                About::Section("simulated_payloads")
            }

            SimConfigError::UnknownGroup { payload, .. }
            | SimConfigError::UnknownPayload { payload }
            | SimConfigError::SimulateUnstated { payload }
            | SimConfigError::SimulateTwice { payload, .. }
            | SimConfigError::NoPacketInterval { payload }
            | SimConfigError::NotAnInterval { payload, .. }
            | SimConfigError::SegmentLargerThanPacket { payload, .. }
            | SimConfigError::IntervalForATriggeredPayload {
                payload, ..
            }
            | SimConfigError::IntervalForADrivenPayload { payload, .. }
            | SimConfigError::NotAPercentage { payload, .. }
            | SimConfigError::FaultForTheWrongPayload { payload, .. }
            | SimConfigError::NoKind { payload, .. }
            | SimConfigError::NoSuchKind { payload, .. }
            | SimConfigError::KindMismatch { payload, .. }
            | SimConfigError::PartMismatch { payload, .. }
            | SimConfigError::NoProtocol { payload, .. }
            | SimConfigError::NoSuchProtocol { payload, .. }
            | SimConfigError::ProtocolMismatch { payload, .. }
            | SimConfigError::NotForThisKind { payload, .. }
            | SimConfigError::NoAddressOfItsOwn { payload, .. }
            | SimConfigError::OneSocketForBothEnds { payload, .. }
            | SimConfigError::BadOwnAddress { payload, .. }
            | SimConfigError::CannotSimulate { payload, .. }
            | SimConfigError::BadAttachment { payload, .. } => {
                About::SimPayload(payload.clone())
            }
            // A component is not a payload and not a group: it is in the
            // physical model, which is where a reader should be sent.
            SimConfigError::BadPhysical(problem) => problem.about(),
        }
    }
}

impl std::error::Error for SimConfigError {}

/// What a simulated payload says for "as fast as it can be driven".
///
/// A word rather than a length of time, because the length of time it would be
/// is nought, and nought is no interval at all: every other reader of a length
/// of time in these files refuses it -- see [`crate::graph::parse_interval`] --
/// and a value that means "the fastest thing this software does" here and is
/// refused everywhere else is one a file can arrive at by accident. An
/// interval computed to nothing, or a field cleared to a zero, then asks for
/// packets without pause and reads as though somebody chose it.
///
/// Said of how often a packet is produced and how often the segments of one
/// are, those being the two settings where it means anything.
pub const CONTINUOUS: &str = "continuous";

/// A nought where a length of time may not be one, told what to write.
///
/// The grammar's complaint says what is wrong -- nought is no interval -- and
/// this adds what the file probably meant, which depends on the setting: the
/// word for a payload driven as fast as it can be, and nothing at all for a
/// fault that is no fault.
///
/// # Arguments
///
/// * `e`       - The complaint about the setting.
/// * `instead` - What the file probably meant, for a nought.
///
/// # Returns
///
/// `e` with `instead` added, if it is a complaint about a nought interval;
/// `e` as it was otherwise.
fn nought_says(e: SimConfigError, instead: &str) -> SimConfigError {
    match e {
        SimConfigError::NotAnInterval {
            payload,
            setting,
            why,
        } if why.contains("no interval at all") => {
            SimConfigError::NotAnInterval {
                payload,
                setting,
                why: format!("{why}: {instead}"),
            }
        }
        other => other,
    }
}

/// A percentage, or the complaint that it is not one.
///
/// # Arguments
///
/// * `payload` - The payload's name, for the complaint.
/// * `setting` - The setting's name, for the complaint.
/// * `given`   - The percentage, if the file stated one.
///
/// # Returns
///
/// The percentage, or 0 where none was stated.
///
/// # Errors
///
/// [`SimConfigError::NotAPercentage`] if it is more than 100.
fn a_percentage(
    payload: &str,
    setting: &'static str,
    given: Option<u32>,
) -> Result<u32, SimConfigError> {
    match given {
        None => Ok(0),
        Some(percent) if percent <= 100 => Ok(percent),
        Some(given) => Err(SimConfigError::NotAPercentage {
            payload: payload.to_string(),
            setting,
            given,
        }),
    }
}

/// Whether the simulator has a way to simulate this payload, and what to say
/// where it has not.
///
/// Here rather than in tcs-sim, which is the program that cannot do it, so
/// that the one rule is asked by everything that reads the pair: tcs-sim as it
/// starts, and `tcs-verify` and tcs-moc through [`SimConfigFile::problems`].
/// A pair the verifier passed and the simulator refused would be a verifier
/// nobody could trust.
///
/// # Arguments
///
/// * `dh` - The payload's data handler, as the tcspecial configuration has it.
///
/// # Returns
///
/// `Ok(())` if the simulator can simulate it.
///
/// # Errors
///
/// What to say, if it is on a synchronous line with no `sim_address`, on a raw
/// socket, too large a packet, or triggered on a device file or an I2C bus.
pub fn simulable(dh: &DHConfig) -> Result<(), String> {
    // The one type nothing here can simulate at its own endpoint. Every other
    // has a dummy device in the kernel or a simulated one tcs-sim makes: vcan
    // for a CAN bus, i2c-stub for a bus device, gpio-sim for discrete lines, a
    // pty for a line or a buffer. A synchronous line has none -- there is no
    // virtual HDLC interface -- so what is said is that, rather than a payload
    // that looks simulated and is not.
    //
    // Unless its node gives a sim_address: then tcspecial reaches it over UDP
    // when the run simulates, and the simulator answers there.
    if let EndpointConfig::Hdlc(hdlc) = &dh.endpoint {
        if dh.sim_address.is_none() {
            return Err(format!(
                "simulated payload \"{}\" is on a synchronous line ({}), and \
                 the kernel has no dummy device for one: give its node a \
                 sim_address, such as 127.0.0.1:7950, for tcspecial to reach \
                 it over UDP when it is simulated, or leave it to a card \
                 -- a wanxl, a pci200syn, a pc300too or a FarSync -- with \
                 simulate: false",
                dh.name.0, hdlc.interface
            ));
        }
    }

    // Nor a raw socket's. One cannot be opened without CAP_NET_RAW, and on one
    // host every raw socket of a protocol hears every datagram of it -- the
    // vehicle's own included -- so a simulated one beside tcspecial would be
    // each end reading its own words back. A raw payload is reached on the
    // network it is really on.
    if let EndpointConfig::Network(net) = &dh.endpoint {
        if let NetworkProtocol::Raw(protocol) = net.protocol {
            return Err(format!(
                "simulated payload \"{}\" is reached on a raw socket (IP \
                 protocol {protocol} from {}), which nothing here can \
                 simulate: a raw socket needs CAP_NET_RAW, and on one host \
                 every raw socket of a protocol hears every datagram of it, \
                 its own included. Take it out of the simulator file; \
                 tcspecial reaches it directly",
                dh.name.0, net.address
            ));
        }
    }

    if u32::try_from(dh.packet_size).is_err() {
        return Err(format!(
            "{} has a packet size too large to simulate",
            dh.name.0
        ));
    }

    // A payload that answers requests has to be able to hear one. Two kinds
    // cannot: tcspecial opens a device and reads it, so there is nothing for
    // the simulator to be written to, and an I2C master's read is the trigger
    // itself, which a second master on the bus cannot see. Refused rather
    // than simulated as a payload that answers nothing, which would look
    // exactly like a handler whose polling had stopped working.
    if dh.mode.polling().is_some() {
        let cannot = match &dh.endpoint {
            EndpointConfig::DeviceFile(_) => {
                Some("a device, which tcspecial reads directly")
            }
            EndpointConfig::I2c(_) => {
                Some("a bus, where the master's own read is the trigger")
            }
            // A sensor on a thermal mass is one too, unless it is reached at
            // its sim_address, where the simulator hears what it is sent.
            EndpointConfig::I2cTmass(_) if dh.sim_address.is_none() => {
                Some("a bus, where the master's own read is the trigger")
            }
            _ => None,
        };
        if let Some(cannot) = cannot {
            return Err(format!(
                "{} is triggered, but the simulator cannot simulate a \
                 triggered payload on {cannot}",
                dh.name.0
            ));
        }
    }

    Ok(())
}

/// Whether a payload of this kind has a connection it could close.
///
/// A stream has one: the handler connects and the payload may hang up. A
/// datagram socket has none, and the kinds the handler opens rather than
/// connects to -- a device, a bus, a line -- have nothing to hang up either.
///
/// # Arguments
///
/// * `endpoint` - The payload's endpoint.
///
/// # Returns
///
/// Whether it is a TCP or Unix stream socket.
fn has_a_connection(endpoint: &EndpointConfig) -> bool {
    matches!(
        endpoint,
        EndpointConfig::Network(net)
            if matches!(
                net.protocol,
                NetworkProtocol::Tcp | NetworkProtocol::UnixStream
            )
    )
}

/// Refuse a word that is not a setting.
///
/// The settings are flattened into the group and the payload that carry them,
/// and serde cannot refuse an unknown field of a flattened structure, so what
/// is left over is collected and reported here instead.
///
/// # Arguments
///
/// * `what`    - What the entry is, for the complaint: "simulated payload" or
///               "simulated payload group".
/// * `name`    - The entry's name.
/// * `unknown` - The words the entry states that serde left over.
///
/// # Returns
///
/// `Ok(())` if there are none.
///
/// # Errors
///
/// [`SimConfigError::TheOtherFilesBusiness`] for the first if it belongs to
/// another file, and [`SimConfigError::NoSuchSetting`] if it is no setting.
fn nothing_unknown(
    what: &'static str,
    name: &str,
    unknown: &BTreeMap<String, IgnoredAny>,
) -> Result<(), SimConfigError> {
    let Some(given) = unknown.keys().next() else {
        return Ok(());
    };

    // What the payload configuration states. Someone writing a simulator
    // file beside one, or copying from it, writes them the way that file does
    // -- so they are named here and answered with the file they belong in,
    // rather than reported as words nothing knows.
    if let Some(given) = ["address", "port", "payload_interface"]
        .iter()
        .find(|plain| *plain == given)
    {
        return Err(SimConfigError::TheOtherFilesBusiness {
            what,
            name: name.to_string(),
            given,
        });
    }

    // What a simulated payload said to be joined to a thermal mass, before the
    // model was made of parts: told what it says now.
    if let Some(given) = MOVED_SETTINGS.iter().find(|moved| *moved == given) {
        return Err(SimConfigError::MovedSetting {
            what,
            name: name.to_string(),
            given,
        });
    }

    Err(SimConfigError::NoSuchSetting {
        what,
        name: name.to_string(),
        given: given.clone(),
    })
}

/// The settings that joined a simulated payload to a thermal mass, which a file
/// still saying is told [`MOVED_ATTACHMENT`].
const MOVED_SETTINGS: &[&str] = &[
    "reads",
    "output",
    "heats",
    "input",
    "rate",
    "ripple",
    "ripple_time",
];

/// What a simulated payload still joined to a thermal mass the old way is told.
pub const MOVED_ATTACHMENT: &str = "a simulated payload is joined to the \
    physical model by the terminal it is connected to, connects: \
    zone.temperature for a sensor or connects: heater_1.on for a heater, and a \
    heater's power and ripple are the heater component's, in the physical \
    model";

/// Check this entry against the payload it names.
///
/// The kind always, and the transport for a network payload. Everything else
/// in a simulator file is a property of the simulation and so is this file's
/// to decide; these two are the payload's own and are stated here only to be
/// compared, which is why a disagreement is an error rather than an override.
///
/// # Arguments
///
/// * `name`       - The payload's name.
/// * `settings`   - What this file says of it, laid over its group's.
/// * `endpoint`   - Its endpoint, from the tcspecial configuration.
/// * `triggered`  - Whether it is a payload that is asked.
/// * `sends_from` - Its node's `sends_from`, if it states one.
///
/// # Returns
///
/// `Ok(())` if the entry agrees with the payload.
///
/// # Errors
///
/// A [`SimConfigError`] if the entry states no kind, a kind that is not one
/// or not the payload's, a transport or address for a kind that has none, a
/// transport that is not the payload's, or an address of its own where the
/// payload is the end that waits or its node states `sends_from`.
fn what_it_is(
    name: &str,
    settings: &SimSettings,
    endpoint: &EndpointConfig,
    triggered: bool,
    sends_from: Option<&crate::SendsFrom>,
) -> Result<(), SimConfigError> {
    let actually = endpoint.kind();

    let stated = match settings.dh_type.as_deref() {
        Some(text) => DHType::from_spelling(text).ok_or_else(|| {
            SimConfigError::NoSuchKind {
                payload: name.to_string(),
                given: text.to_string(),
            }
        })?,
        None => {
            return Err(SimConfigError::NoKind {
                payload: name.to_string(),
                actually,
            })
        }
    };

    if stated != actually {
        return Err(SimConfigError::KindMismatch {
            payload: name.to_string(),
            in_payload_file: actually,
            in_sim_file: stated,
        });
    }

    // A transport and an address belong to a network payload and to no other
    // kind, so for every other kind the question is whether any of them was
    // stated at all.
    let EndpointConfig::Network(network) = endpoint else {
        let foreign = [
            ("a protocol", settings.protocol.is_some()),
            ("payload_address", settings.payload_address.is_some()),
        ];
        return match foreign.iter().find(|(_, stated)| *stated) {
            Some((setting, _)) => Err(SimConfigError::NotForThisKind {
                payload: name.to_string(),
                kind: actually,
                setting,
            }),
            None => Ok(()),
        };
    };

    // Nothing simulates a raw socket's payload -- see `simulable`, which is
    // asked next and says so -- so there is nothing here to compare.
    if let NetworkProtocol::Raw(_) = network.protocol {
        return Ok(());
    }

    let stated = match settings.protocol.as_deref() {
        Some(text) => {
            NetworkProtocol::from_spelling(text).ok_or_else(|| {
                SimConfigError::NoSuchProtocol {
                    payload: name.to_string(),
                    given: text.to_string(),
                }
            })?
        }
        None => {
            return Err(SimConfigError::NoProtocol {
                payload: name.to_string(),
                actually: network.protocol,
            })
        }
    };

    if stated != network.protocol {
        return Err(SimConfigError::ProtocolMismatch {
            payload: name.to_string(),
            in_payload_file: network.protocol,
            in_sim_file: stated,
        });
    }

    // Where the payload is. Stated or not, as the file likes: a kind and a
    // transport are what tell two payload sets apart whatever else they
    // share, where an address is commonly the same in both and so would be
    // duplication asked for and nothing caught. Stated, it is compared.
    let named_by_a_path = matches!(
        network.protocol,
        NetworkProtocol::UnixStream | NetworkProtocol::UnixDgram
    );

    // And the socket this payload binds for itself, which only the kinds
    // that reach out to a waiting handler have: a stream payload is the end
    // that waits, so it binds the address the payload configuration gives and
    // another stated here would be two answers to where it is.
    let datagram = matches!(
        network.protocol,
        NetworkProtocol::Udp | NetworkProtocol::UnixDgram
    );
    if !datagram && settings.payload_address.is_some() {
        return Err(SimConfigError::NoAddressOfItsOwn {
            payload: name.to_string(),
            setting: "payload_address",
            why: "a stream payload is the end that waits, so it binds \
                  the address the payload configuration gives it",
        });
    }

    // A datagram payload that is asked waits too: tcspecial speaks first,
    // sending its trigger to the address the payload configuration gives, so
    // the payload binds that and answers whoever asked.
    if datagram
        && !crate::graph::interface::speaks_first(true, triggered)
        && settings.payload_address.is_some()
    {
        return Err(SimConfigError::NoAddressOfItsOwn {
            payload: name.to_string(),
            setting: "payload_address",
            why: "a triggered payload is the end that waits: tcspecial \
                  sends its trigger to the address the payload \
                  configuration gives, so it binds that address",
        });
    }

    // And a payload whose node says where it sends from sends from there: the
    // vehicle reads nothing else, so a simulated payload told another address
    // here would be a payload the vehicle turned away. Said once, in the
    // tcspecial configuration, which is the file both ends read it from.
    if sends_from.is_some() && settings.payload_address.is_some() {
        return Err(SimConfigError::NoAddressOfItsOwn {
            payload: name.to_string(),
            setting: "payload_address",
            why: "its node in the tcspecial configuration states \
                  sends_from, which is where it sends from and the one \
                  address the vehicle reads it from",
        });
    }

    // And neither end may be the other. Two sockets cannot be one, and a
    // payload told to bind its handler's address would fail at the bind with
    // nothing to say about which file was wrong.
    if named_by_a_path {
        if settings.payload_address.as_deref() == Some(network.address.as_str())
        {
            return Err(SimConfigError::OneSocketForBothEnds {
                payload: name.to_string(),
                what: network.address.clone(),
            });
        }
    } else if let Some(said) = settings.payload_address.as_deref() {
        let (host, port) = own_end(name, said, false)?;
        if port == Some(network.port)
            && one_host(&host) == one_host(&network.address)
        {
            return Err(SimConfigError::OneSocketForBothEnds {
                payload: name.to_string(),
                what: format!("{}:{}", network.address, network.port),
            });
        }
    }

    Ok(())
}

/// Reads where a simulated payload binds its own end, as its
/// `payload_address` states it.
///
/// For a UDP payload, the host and the port together, `host:port`, as every
/// address is written; the host alone for any port it is given; and
/// `0.0.0.0:<port>` for that port on any interface. For a Unix datagram
/// payload, a path, which has no port.
///
/// # Arguments
///
/// * `payload` - The payload's name, for the message.
/// * `said`    - Its `payload_address`.
/// * `by_path` - Whether its socket is named by a path.
///
/// # Returns
///
/// The host or path, and the port, `None` for any.
///
/// # Errors
///
/// [`SimConfigError::BadOwnAddress`] for a port that is not a port.
fn own_end(
    payload: &str,
    said: &str,
    by_path: bool,
) -> Result<(String, Option<u16>), SimConfigError> {
    let said = said.trim();
    if by_path {
        return Ok((said.to_string(), None));
    }
    // A host alone: an address, IPv4 or IPv6 in brackets or not, or a name,
    // which has no colon.
    let bare = said.trim_start_matches('[').trim_end_matches(']');
    if bare.parse::<tcsos::net::IpAddr>().is_ok() || !said.contains(':') {
        return Ok((bare.to_string(), None));
    }
    let at =
        crate::types::sender_of("payload_address", said).map_err(|why| {
            SimConfigError::BadOwnAddress {
                payload: payload.to_string(),
                why,
            }
        })?;
    let host = at.address.trim_start_matches('[').trim_end_matches(']');
    Ok((host.to_string(), (at.port != 0).then_some(at.port)))
}

/// Settings a group or a simulated payload may state.
///
/// Every one is optional in the file: a payload states what it does not take
/// from its group, and a group states what its payloads share.
///
/// Serialised as well as read, for one test: it is how the names this struct
/// has are asked for, so that a setting added here and not to [`SETTINGS`] is
/// found rather than being a field no window offers.
#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct SimSettings {
    /// Whether the payload is simulated: `true` for tcs-sim to simulate it,
    /// `false` for the real device.
    ///
    /// Required of every simulated payload, from itself or from its group
    /// and never from both: see [`SimConfigFile::simulate_of`]. Not taken over
    /// a group's by [`SimSettings::over`], as every other setting is, because
    /// a payload may not override its group's.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub simulate: Option<bool>,
    /// Whether the simulated payload starts enabled, as though its panel's
    /// Enable button had been pressed: `enable: true` in YAML,
    /// `<enable value="true"/>` in XML. Left out, or false, it starts
    /// disabled, as every payload did before this, and is enabled from its
    /// panel or by tcs-sim's `--sending`. A payload's own overrides its
    /// group's.
    #[serde(default, deserialize_with = "enable_of")]
    pub enable: Option<bool>,
    // What payload this is, said again. Neither of these is a setting of the
    // simulation: the payload configuration decides both, and a simulator
    // file that disagreed with it would be simulating something else. They
    // are stated here so that the disagreement can be found -- the two files
    // are joined by name alone, and a name is exactly what a payload set
    // copied from another one keeps.
    /// What kind of payload this is, in the payload configuration's own word
    /// for it: network, device-file, serial, i2c, spi and so on.
    ///
    /// Not a setting a file writes beside the others: it is the type the
    /// payload is written under, set by [`crate::sim_handler`] as the file is
    /// read, and a group has none.
    #[serde(skip)]
    pub dh_type: Option<String>,
    /// The maker and part a device's payload is written under, as the
    /// configuration writes its node: see [`crate::graph::PartOf`]. Set by
    /// [`crate::sim_handler`] as the file is read, as `dh_type` is, and
    /// never a group's.
    #[serde(skip)]
    pub part: Option<crate::graph::PartOf>,
    /// Which transport, for a network payload, and refused for every other
    /// kind.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub protocol: Option<String>,
    /// The terminal of the physical model this simulated payload is joined to,
    /// as the component's name and the terminal's: `zone.temperature`.
    ///
    /// What makes a simulated payload a part of the vehicle rather than a
    /// source of noise. Joined to an output, it reports it -- a sensor
    /// sends what the zone's temperature is, in the encoding the payload
    /// configuration says its readings are in -- and joined to an input, it
    /// drives it: what the vehicle writes to a heater switches the heater.
    /// Which it is, is the terminal's direction, which the model's component
    /// type fixes: see [`crate::node::physical::terminal`].
    ///
    /// Three sensors joined to one zone report one temperature, each in its
    /// own encoding, which is what lets a configuration's voting be
    /// exercised: nothing else in a simulator makes two payloads agree.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub connects: Option<String>,
    /// How far the place a reporting simulated payload is on sits from what its
    /// terminal says, in the terminal's unit: `"+0.2 K"`. A body warmed in one
    /// place is not one temperature throughout. Unstated is none.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub offset: Option<String>,
    /// A sensor's random error on each reading: the standard deviation of
    /// the normally distributed noise its electronics add, in its
    /// terminal's unit, as a part's datasheet gives it. Unstated is none.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub noise: Option<String>,
    /// A sensor's calibration: the most it reads off by, in its terminal's
    /// unit, as a datasheet's accuracy gives it. A fixed error is drawn once
    /// a run, as a normal one with a third of this as its standard deviation
    /// and never past it, so that sensors of one zone disagree steadily as
    /// real ones do. Unstated is none.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub accuracy: Option<String>,
    /// How far a sensor's error wanders, slowly: the standard deviation, in
    /// its terminal's unit, of an error drawn back towards nought with
    /// `drift_time` as its time constant. Unstated is none.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub drift: Option<String>,
    /// How slowly a sensor's drift wanders, as a length of time. Required
    /// with `drift` and refused without it.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub drift_time: Option<String>,
    /// A sensor's own time constant, as a length of time: a sensor is a
    /// small body of its own, and follows what it is on that much behind.
    /// Unstated is none.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub lag: Option<String>,
    /// The resistance of the shunt a simulated current monitor measures
    /// across, with its unit: `"2 mohm"` or `"0.002 ohm"`. Required of a
    /// chip whose part has it, such as an INA226, and refused of any other
    /// payload: see `crate::node::chip::Part::settings`.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub shunt: Option<String>,
    // The socket the simulated payload binds for itself.
    //
    // Not where the payload is -- the tcspecial configuration file says that,
    // and the simulator takes it from there -- but the other end of the same
    // link: where this payload answers from, which nothing else states at
    // all.
    /// The address the simulated payload binds for itself, and the path for a
    /// Unix datagram socket.
    ///
    /// Only the kinds where the payload has an address of its own to bind: a
    /// datagram payload reaches out to a handler that is waiting, so its own
    /// address is its own business and is otherwise whatever the system gives
    /// it. A stream payload is the end that waits, so it binds the address
    /// the payload configuration already gives, and stating another here
    /// would be two answers to where it is.
    ///
    /// Absent is what every simulator file asked for before this existed: any
    /// interface, and a port the system chooses.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub payload_address: Option<String>,

    /// How long between packets, as a length of time: `1 s`, `500 ms`.
    ///
    /// Every length of time in a configuration is written this way -- see
    /// `crate::graph::parse_interval` -- and this was `packet_interval_ms`, a
    /// bare number of milliseconds. Kept as written and read where it is
    /// resolved, as the graph's attributes are.
    ///
    /// Or [`CONTINUOUS`], for a payload driven as fast as it can be: the one
    /// thing a length of time cannot say, nought being no interval at all.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub packet_interval: Option<String>,
    /// How long between the segments of one packet, [`CONTINUOUS`] included.
    /// Defaults to the packet interval.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub segment_interval: Option<String>,
    /// Bytes in one segment. Defaults to the whole packet, which is the packet
    /// size the payload configuration gives the data handler.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub segment_size: Option<u32>,

    // What the payload does wrong, which is the whole reason a simulator is
    // better than the hardware for some of what it is used for. None of this
    // has any business in a payload configuration: a tcspecial configuration
    // describing a payload that drops packets would be describing hardware
    // nobody would fly. Every one of them is off when it is absent, so a file
    // that says nothing about faults describes a payload that works.
    /// Packets in a hundred that are not sent at all.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub drop_percent: Option<u32>,
    /// Packets in a hundred that go out with a byte of them altered.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub corrupt_percent: Option<u32>,
    /// Packets in a hundred that go out short of their packet size.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub truncate_percent: Option<u32>,
    /// How much later than it should a packet may be, as a length of time.
    ///
    /// Late and never early: a packet sent before the interval the file asked
    /// for would be the simulator disobeying its own configuration. For a
    /// payload that answers requests this is the delay before an answer
    /// rather than an addition to an interval, there being no interval.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub jitter: Option<String>,
    /// Packets after which the payload stops sending, while staying
    /// connected.
    ///
    /// A payload that has gone quiet without going away, which is what a
    /// wedged instrument looks like from the handler's end and is harder to
    /// notice than one that has closed.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub silent_after: Option<u64>,
    /// Packets after which the payload closes the link.
    ///
    /// Only for the kinds that have a connection to close.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub close_after: Option<u64>,
    /// Requests in a hundred that a triggered payload does not answer.
    ///
    /// What exercises a handler's own waiting: a trigger sent and nothing
    /// returned is the case a response timeout exists for.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub ignore_trigger_percent: Option<u32>,
}

/// A setting written empty is a setting not stated.
///
/// `packet_interval_ms: ""` and no `packet_interval_ms` at all mean the same
/// thing here, which is the rule the editor states for every field it offers:
/// absent and empty are one thing to the checking, and a cleared field is not
/// an answer. It matters for the files written as forms -- every setting of
/// every payload, empty until somebody fills it in -- by hand, or by the
/// editor before it wrote only what holds a value: a form that nothing could
/// load would be a file written to be rejected.
///
/// The value is taken as the text a file wrote, number or string alike, and
/// parsed from that: see [`crate::Scalar`]. A value that is not empty and not
/// what the setting takes is refused here, as it was before.
///
/// # Arguments
///
/// * `d` - The deserializer the setting is read from.
///
/// # Returns
///
/// The setting's value, or `None` where it is absent or empty.
///
/// # Errors
///
/// `d`'s error, or one naming the text if it does not parse as a `T`.
pub(crate) fn blank_is_unstated<'de, D, T>(d: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: std::str::FromStr,
    T::Err: std::fmt::Display,
{
    let said = Option::<crate::Scalar>::deserialize(d)?;
    let Some(said) = said else { return Ok(None) };
    let text = said.as_str();
    if text.is_empty() {
        return Ok(None);
    }

    // The value in the message, which the parse error alone does not carry:
    // "invalid digit found in string" says nothing about which string, and a
    // file has fourteen settings it could have been.
    text.parse::<T>().map(Some).map_err(|e| {
        serde::de::Error::custom(format!("\"{text}\" cannot be read here: {e}"))
    })
}

/// Reads `enable`, which YAML writes as a scalar, `enable: true`, and XML as
/// an element with the value in an attribute, `<enable value="true"/>`.
///
/// One setting in two spellings, as every setting is: the XML reader hands
/// an attribute over as a field named with an `@`, so the element arrives as
/// a map of one. An element with the value as its text, `<enable>true
/// </enable>`, is taken too, being what every other setting is written as.
///
/// # Arguments
///
/// * `d` - The deserializer, at the setting.
///
/// # Returns
///
/// Whether the payload starts enabled; `None` for a setting left out or
/// blank.
///
/// # Errors
///
/// A message for a value that is neither `true` nor `false`, saying what
/// to write.
fn enable_of<'de, D>(d: D) -> Result<Option<bool>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Said {
        Valued {
            #[serde(rename = "@value")]
            value: crate::Scalar,
        },
        Plain(crate::Scalar),
    }
    let Some(said) = Option::<Said>::deserialize(d)? else {
        return Ok(None);
    };
    let text = match &said {
        Said::Valued { value } | Said::Plain(value) => value.as_str(),
    };
    match text.trim() {
        "" => Ok(None),
        "true" => Ok(Some(true)),
        "false" => Ok(Some(false)),
        other => Err(serde::de::Error::custom(format!(
            "enable is \"{other}\", which is neither true nor false: write \
             enable: true, or <enable value=\"true\"/> in XML, for a payload \
             that starts enabled, and leave it out for one that does not"
        ))),
    }
}

/// Reads a list of node names written as one text, separated by commas:
/// `fore,aft`.
///
/// # Arguments
///
/// * `d` - The deserializer, at the text.
///
/// # Returns
///
/// The names, in the order written; none for a value left out or blank.
///
/// # Errors
///
/// An error naming the text if a name between its commas is blank, or a
/// name is written twice: neither is a list of nodes anybody meant.
fn node_names<'de, D>(d: D) -> Result<Vec<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let said = Option::<crate::Scalar>::deserialize(d)?;
    let Some(said) = said else {
        return Ok(Vec::new());
    };
    let text = said.as_str().trim();
    if text.is_empty() {
        return Ok(Vec::new());
    }
    let mut names: Vec<String> = Vec::new();
    for name in text.split(',').map(str::trim) {
        if name.is_empty() {
            return Err(serde::de::Error::custom(format!(
                "\"{text}\": a blank name between its commas, and each is \
                 the name of a node"
            )));
        }
        if names.iter().any(|named| named == name) {
            return Err(serde::de::Error::custom(format!(
                "\"{text}\": {name} is named twice"
            )));
        }
        names.push(name.to_string());
    }
    Ok(names)
}

/// Every setting a group or a simulated payload may state, by the name a file
/// writes.
///
/// The one list of them. The simulator reads a file into [`SimSettings`] and
/// the editor builds a window from this, so a setting added to the struct and
/// not to this list is one nobody can type -- which the test below is what
/// stops.
///
/// In the order the manual introduces them: what the payload is, where it
/// answers from, how fast it sends, what it does wrong, and what it is
/// attached to. A payload's type is not among them: it is the type the
/// payload is written under.
pub const SETTINGS: &[&str] = &[
    "simulate",
    "enable",
    "protocol",
    "payload_address",
    "packet_interval",
    "segment_interval",
    "segment_size",
    "drop_percent",
    "corrupt_percent",
    "truncate_percent",
    "jitter",
    "silent_after",
    "close_after",
    "ignore_trigger_percent",
    "connects",
    "offset",
    "noise",
    "accuracy",
    "drift",
    "drift_time",
    "lag",
    "shunt",
];

impl SimSettings {
    /// This settings' values, falling back to `base` for whatever it does not
    /// state. Used to lay a simulated payload over the group it names.
    ///
    /// # Arguments
    ///
    /// * `base` - The group's settings.
    ///
    /// # Returns
    ///
    /// The settings laid over `base`.
    fn over(&self, base: &SimSettings) -> SimSettings {
        SimSettings {
            // From one of the two and never both, which is checked where
            // it is asked: see `SimConfigFile::simulate_of`.
            simulate: self.simulate.or(base.simulate),
            enable: self.enable.or(base.enable),
            dh_type: self.dh_type.clone().or_else(|| base.dh_type.clone()),
            part: self.part.clone(),
            protocol: self.protocol.clone().or_else(|| base.protocol.clone()),
            payload_address: self
                .payload_address
                .clone()
                .or_else(|| base.payload_address.clone()),
            // A group may join every payload in it to one terminal, which
            // is what a trio of sensors read together is: the group says
            // the terminal once and the three entries say nothing.
            connects: self.connects.clone().or_else(|| base.connects.clone()),
            offset: self.offset.clone().or_else(|| base.offset.clone()),
            noise: self.noise.clone().or_else(|| base.noise.clone()),
            accuracy: self.accuracy.clone().or_else(|| base.accuracy.clone()),
            drift: self.drift.clone().or_else(|| base.drift.clone()),
            drift_time: self
                .drift_time
                .clone()
                .or_else(|| base.drift_time.clone()),
            lag: self.lag.clone().or_else(|| base.lag.clone()),
            shunt: self.shunt.clone().or_else(|| base.shunt.clone()),
            packet_interval: self
                .packet_interval
                .clone()
                .or_else(|| base.packet_interval.clone()),
            segment_interval: self
                .segment_interval
                .clone()
                .or_else(|| base.segment_interval.clone()),
            segment_size: self.segment_size.or(base.segment_size),
            drop_percent: self.drop_percent.or(base.drop_percent),
            corrupt_percent: self.corrupt_percent.or(base.corrupt_percent),
            truncate_percent: self.truncate_percent.or(base.truncate_percent),
            jitter: self.jitter.clone().or_else(|| base.jitter.clone()),
            silent_after: self.silent_after.or(base.silent_after),
            close_after: self.close_after.or(base.close_after),
            ignore_trigger_percent: self
                .ignore_trigger_percent
                .or(base.ignore_trigger_percent),
        }
    }
}

/// A named group of settings that several simulated payloads share.
#[derive(Debug, Clone, Deserialize)]
pub struct SimGroup {
    /// Its name, written `group: <name>`: see [`crate::sim_handler`], which
    /// refuses one that is not there.
    #[serde(default)]
    pub name: String,
    #[serde(flatten)]
    pub settings: SimSettings,
    /// Whatever the file wrote here that is not a setting.
    ///
    /// Kept by name rather than discarded so that it can be reported. A
    /// misspelled setting is otherwise the worst kind of silence: the file
    /// says what was wanted, nothing complains, and the run does something
    /// else -- a payload asked to drop a tenth of its packets drops none, and
    /// looks exactly like one that was never asked.
    #[serde(flatten)]
    pub unknown: BTreeMap<String, IgnoredAny>,
}

/// One simulated payload: the data handler it simulates, the group it takes its
/// settings from, and whatever it states for itself.
#[derive(Debug, Clone, Deserialize)]
pub struct SimPayload {
    /// Name of the data handler this payload simulates, written `payload:
    /// <name>`: see [`crate::sim_handler`], which refuses one that is not
    /// there.
    #[serde(default)]
    pub name: String,
    /// Name of the group supplying settings this payload does not state.
    #[serde(default)]
    pub group: Option<String>,
    /// Which configuration the payload is a payload of, where the file is
    /// shared by several configurations simulated together: the
    /// configuration file's name without its extension, `lander-a`. A
    /// reader of the file with one configuration takes the payloads of no
    /// other's: see [`SimConfigFile::for_configuration`]. Unstated, the
    /// payload is any configuration's that has it, as in a file used by
    /// one configuration, or by several with the same payloads.
    #[serde(default)]
    pub configuration: Option<String>,
    #[serde(flatten)]
    pub settings: SimSettings,
    /// Whatever the file wrote here that is not a setting; see
    /// [`SimGroup::unknown`].
    #[serde(flatten)]
    pub unknown: BTreeMap<String, IgnoredAny>,
}

/// The name a configuration goes by in a simulator file it shares: its
/// file's name without its extension.
///
/// # Arguments
///
/// * `path` - The configuration file.
///
/// # Returns
///
/// The name: `lander-a` for `examples/lander-a/lander-a.ytcs`.
pub fn configuration_name(path: &std::path::Path) -> String {
    path.file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// A simulator configuration file, as it reads: see [`crate::sim_handler`],
/// whose tree this is.
#[derive(Debug, Clone)]
pub struct SimConfigFile {
    /// What the file says it is for.
    pub description: Option<String>,
    /// What the run's programs -- tcspecial, tcs-sim, tcs-moc and the
    /// ground's -- are told of the run: its simulation mode. Unstated is
    /// the flight setting, `none`. See [`SimTcspecial`].
    pub tcspecial: Option<SimTcspecial>,
    /// What tcs-sim itself is configured with: where it answers whether it is
    /// ready. Optional as the file parses, so that the editor and tcs-verify
    /// read a file without one, and required by everything that uses it --
    /// tcs-sim to start, and a harness to wait: see [`SimConfigFile::ready`].
    pub tcs_sim: Option<SimTcsSim>,
    /// Bit errors on the link to the ground, for a test of a ground station
    /// or a vehicle against a link that loses packets: simulated by the
    /// ground -- tcs-moc, lander-station, `tcs-relay` -- and refused there
    /// in a flight run; tcspecial never reads it. Unstated is a link that
    /// loses nothing. See [`SimGateway`].
    pub gateway: Option<SimGateway>,
    /// The groups of settings, in name order.
    pub simulated_payload_groups: Vec<SimGroup>,
    /// The world the payloads are joined to: the vehicle's physical model, its
    /// components and the connections between them, which the simulated
    /// payloads measure and act on, and the ambient temperature its zones'
    /// surroundings are about. Unstated is a set whose simulated payloads are
    /// joined to nothing.
    ///
    /// The model is not a payload. It is what the payloads are joined by:
    /// the sensors report a zone's temperature and the heaters warm it, so
    /// what the vehicle reads is a consequence of what it drove. See
    /// [`crate::node::physical`].
    pub world: Option<WorldSection>,
    /// The simulated payloads, of every type, in name order.
    pub simulated_payloads: Vec<SimPayload>,
    /// What the editor arranged: where each physical component was drawn.
    ///
    /// Here, and not in a configuration's own `tcs-cfge` section, because the
    /// physical is this file's: two configurations that share one simulator
    /// file share its world, and should be shown one drawing of it. Last in
    /// the file for the reason a configuration's is, being about a screen
    /// and not the vehicle. See [`SimTcsCfge`].
    pub tcs_cfge: Option<SimTcsCfge>,
}

/// The simulator file's `tcspecial` section: what every program of a run
/// is told of it.
#[derive(Debug, Clone, Copy, Default, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SimTcspecial {
    /// The run's simulation mode, `none`, `some` or `all`: see
    /// [`crate::simulate`]. Unstated, or blank, is `none`, the flight
    /// setting.
    #[serde(default, deserialize_with = "simulation_mode")]
    pub simulate: Option<Mode>,
}

impl SimConfigFile {
    /// The run's simulation mode, as the file's `tcspecial` section states
    /// it.
    ///
    /// # Returns
    ///
    /// The mode; [`Mode::None`], the flight setting, where the file states
    /// none.
    pub fn mode(&self) -> Mode {
        self.tcspecial
            .and_then(|section| section.simulate)
            .unwrap_or(Mode::None)
    }
}

/// Reads a simulation mode: `none`, `some`, `all`, or nothing.
///
/// # Arguments
///
/// * `d` - The deserializer, at the setting.
///
/// # Returns
///
/// The mode; `None` for a setting left out or blank.
///
/// # Errors
///
/// A message for any other word, naming the three modes.
fn simulation_mode<'de, D>(d: D) -> Result<Option<Mode>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let said = Option::<crate::Scalar>::deserialize(d)?;
    let Some(said) = said else { return Ok(None) };
    let text = said.as_str();
    if text.is_empty() {
        return Ok(None);
    }
    Mode::from_name(text).map(Some).ok_or_else(|| {
        serde::de::Error::custom(format!(
            "simulate: {text} is not a simulation mode: give one of {}, or \
             nothing for none, the flight setting",
            Mode::NAMES.join(", ")
        ))
    })
}

/// The simulator file's `tcs-cfge` section.
///
/// A component named here and nowhere else is a position left behind by a
/// component somebody deleted: kept rather than refused, as a
/// configuration's are, because it says nothing about the vehicle and the
/// editor writes the section again from the components it has. A component
/// named nowhere here is laid out by the editor, down the Physical pane by
/// name.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SimTcsCfge {
    /// Where each component was drawn, by name, written as a
    /// configuration's nodes are: `- { node: zone, x: -160, y: 34 }`.
    pub nodes: Vec<crate::graph::Placed>,
    /// Which subdiagram's page each component is drawn on, by the
    /// subdiagram's name: `thermostat-common: [zone]`. A component named
    /// under none is drawn on the top page.
    ///
    /// A list beside `nodes` rather than a key in each of its entries, whose
    /// shape is a configuration's own `tcs-cfge` section's and read by the one
    /// reader of both: a page is something only a component has.
    pub pages: std::collections::BTreeMap<String, Vec<String>>,
}

/// The simulator file's `tcs-sim` section.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SimTcsSim {
    /// The UDP address, as `address:port`, at which tcs-sim answers whether it
    /// has made its simulated devices: see `crate::ready`.
    pub ready: String,
    /// The thermostat nodes of the configuration tcs-sim simulates, in the
    /// order written, none if the file states none: tcs-sim then reads the
    /// sensors that feed each and switches the heaters each drives itself, with
    /// each node's setpoint and band, so that a zone's loop closes with no
    /// tcspecial running. A file writes them under `thermostat`, one name or
    /// several separated by commas, as a vehicle of several zones, or a staged
    /// thermostat, has several thermostat nodes.
    ///
    /// Unstated for a run with tcspecial, whose own thermostats would
    /// otherwise be switching the same heaters.
    #[serde(default, rename = "thermostat", deserialize_with = "node_names")]
    pub thermostats: Vec<String>,
    /// What the simulation's random numbers start from, so that a run's
    /// noise can be had again. Unstated is a seed of tcs-sim's choosing,
    /// which it reports as it starts.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub seed: Option<u64>,
}

/// The simulator file's `gateway` section: bit errors on the link to the
/// ground.
///
/// Every packet that crosses the link, up or down, is lost whole with the
/// chance that at least one of its bits flips: `1 - (1 - p)^bits` for a
/// packet of `bits` bits at `bit_error_rate` `p`. The ground applies it, as
/// simulation of its own, under `simulate: some` or `all`: see
/// `tcsmoc::loss`, and "Simulation Done by the Ground" in
/// `docs/tcspecial-design.rst`.
#[derive(Debug, Clone, Copy, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SimGateway {
    /// Flips per bit, from 0 to 1. Unstated, or blank, is none.
    #[serde(default, deserialize_with = "probability")]
    pub bit_error_rate: Option<f64>,
    /// What the bit errors' random numbers start from: unstated, or blank,
    /// is [`DEFAULT_BIT_ERROR_SEED`], so that a run's losses can be had again
    /// packet for packet without saying how; a number is that number; and
    /// `random` is a seed drawn from a source of randomness, which tcspecial
    /// reports as it starts. See [`GatewaySeed`].
    #[serde(default, deserialize_with = "gateway_seed")]
    pub seed: Option<GatewaySeed>,
}

/// The seed the bit errors start from where the simulator file states none:
/// every such run loses the same packets.
pub const DEFAULT_BIT_ERROR_SEED: u64 = 1;

/// What the simulator file says the bit errors' seed is, where it says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GatewaySeed {
    /// This number.
    Given(u64),
    /// One drawn from a source of randomness as tcspecial starts: `random`.
    Random,
}

impl GatewaySeed {
    /// The word a file writes for a seed drawn from a source of randomness.
    pub const RANDOM: &'static str = "random";
}

impl std::fmt::Display for GatewaySeed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GatewaySeed::Given(seed) => write!(f, "{seed}"),
            GatewaySeed::Random => f.write_str(GatewaySeed::RANDOM),
        }
    }
}

/// Reads the bit errors' seed: a number, `random`, or nothing.
///
/// # Arguments
///
/// * `d` - The deserializer, at the setting.
///
/// # Returns
///
/// The seed; `None` for a setting left out or blank, which is
/// [`DEFAULT_BIT_ERROR_SEED`].
///
/// # Errors
///
/// A message for a value that is neither a number nor `random`, saying what
/// to write.
fn gateway_seed<'de, D>(d: D) -> Result<Option<GatewaySeed>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let said = Option::<crate::Scalar>::deserialize(d)?;
    let Some(said) = said else { return Ok(None) };
    let text = said.as_str();
    if text.is_empty() {
        return Ok(None);
    }
    if text == GatewaySeed::RANDOM {
        return Ok(Some(GatewaySeed::Random));
    }
    text.parse()
        .map(|seed| Some(GatewaySeed::Given(seed)))
        .map_err(|_| {
            serde::de::Error::custom(format!(
                "a seed of \"{text}\" is neither a number nor random: give a \
             whole number from 0 up, random for one drawn from a source of \
             randomness, or nothing for the default, \
             {DEFAULT_BIT_ERROR_SEED}"
            ))
        })
}

/// Reads a probability: a number from 0 to 1, or nothing.
///
/// # Arguments
///
/// * `d` - The deserializer, at the setting.
///
/// # Returns
///
/// The number; `None` for a setting left out or blank.
///
/// # Errors
///
/// A message for a value that is not a number from 0 to 1, saying what to
/// write.
fn probability<'de, D>(d: D) -> Result<Option<f64>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let said: Option<f64> = blank_is_unstated(d)?;
    match said {
        Some(p) if !(0.0..=1.0).contains(&p) => {
            Err(serde::de::Error::custom(format!(
                "a bit error rate of {p} is not a probability: give flips \
                 per bit from 0 to 1, such as 1e-6"
            )))
        }
        said => Ok(said),
    }
}

/// What a payload is to the physical model.
#[derive(Debug, Clone, PartialEq)]
pub enum Attached {
    /// It reports this output, a value in this unit, from a place this far
    /// from what the output says, with these errors.
    Reports {
        at: At,
        unit: crate::unit::Unit,
        offset: f64,
        sensor: SensorErrors,
    },
    /// It reports this output, a decision, as the text `1` or `0`: at
    /// once when it changes, and again every packet interval.
    Signals { at: At },
    /// It drives this input to what the vehicle sends it: a decision, or a
    /// value in the input's unit.
    Drives { at: At, kind: Kind },
    /// It pulls each of a GPIO payload's lines, in the order its node names
    /// them, to one of these decision outputs: a line sensing a heater,
    /// pulled high while the heater is heating.
    Pulls { at: Vec<At> },
    /// It sends this output's records, a few whole ones to a packet, round
    /// and round until they are quenched: a lander's sky.
    Streams { at: At },
    /// It is a chip that measures each of these value outputs, by the name
    /// its part gives the measurement, in the output's unit: an INA226's
    /// `bus_voltage` and `current`.
    Measures {
        at: Vec<(String, At, crate::unit::Unit)>,
    },
}

/// What a payload simulated as a chip is, beyond what it is joined to.
#[derive(Debug, Clone, PartialEq)]
pub struct ChipSim {
    /// Its maker and part.
    pub part: crate::graph::PartOf,
    /// The resistance of its shunt, in ohms, for a part that has one.
    pub shunt: Option<f64>,
}

/// A `connects` written as a mapping, a terminal for each thing a chip
/// measures, as the payload holds it: `bus_voltage=battery.voltage,
/// current=load.current`, in the order written. The readers make it of
/// the mapping, and [`measured_of`] takes it apart.
///
/// # Arguments
///
/// * `pairs` - Each measurement and the terminal it is joined to.
///
/// # Returns
///
/// The text.
///
/// # Errors
///
/// A message for an empty mapping, a measurement named twice, or a name
/// or a terminal that is empty or holds a comma, an `=` or a space.
pub fn measured_text(pairs: &[(String, String)]) -> Result<String, String> {
    if pairs.is_empty() {
        return Err("connects is an empty mapping: name the terminal each \
                    measurement is joined to, such as { bus_voltage: \
                    battery.voltage, current: load.current }"
            .to_string());
    }
    let mut said = Vec::new();
    for (at, (measured, terminal)) in pairs.iter().enumerate() {
        let (measured, terminal) = (measured.trim(), terminal.trim());
        if pairs[..at].iter().any(|(m, _)| m.trim() == measured) {
            return Err(format!(
                "connects names {measured} twice: join it to one terminal"
            ));
        }
        for word in [measured, terminal] {
            if word.is_empty()
                || word
                    .contains(|c: char| c.is_whitespace() || ",=".contains(c))
            {
                return Err(format!(
                    "connects: {measured:?} joined to {terminal:?} is not a \
                     measurement and a terminal: write each as a word, such \
                     as bus_voltage: battery.voltage"
                ));
            }
        }
        said.push(format!("{measured}={terminal}"));
    }
    Ok(said.join(", "))
}

/// A `connects` written as a mapping, taken apart: see [`measured_text`].
///
/// # Arguments
///
/// * `said` - What `connects` holds.
///
/// # Returns
///
/// Each measurement and its terminal, in order, or `None` where `connects`
/// names terminals alone.
pub fn measured_of(said: &str) -> Option<Vec<(&str, &str)>> {
    if !said.contains('=') {
        return None;
    }
    Some(
        terminals_of(said)
            .map(|pair| pair.split_once('=').unwrap_or((pair, "")))
            .map(|(measured, at)| (measured.trim(), at.trim()))
            .collect(),
    )
}

/// The terminals a simulated payload's `connects` names: one, or one for each
/// line of a GPIO payload, separated by commas.
///
/// # Arguments
///
/// * `said` - What `connects` says.
///
/// # Returns
///
/// Each terminal as written, trimmed.
pub fn terminals_of(said: &str) -> impl Iterator<Item = &str> {
    said.split(',').map(str::trim)
}

/// What a simulated payload is to the physical model, now that its node is
/// known.
///
/// A GPIO payload that watches lines is the one simulated payload with several
/// places to be: each of its lines is pulled to a decision, in the order its
/// node names the lines, so a line sensing a heater reads what the heater is
/// doing. One terminal and one line is that too, so it is pulled rather than
/// signalled. A list of terminals anywhere else, or a count that is not the
/// lines', is refused: a line nothing pulls, or a decision no line reads, is a
/// sensor wired to nothing.
///
/// # Arguments
///
/// * `payload`  - The payload's name, for the complaint.
/// * `attached` - What [`SimConfig::attachment`] made of its `connects`.
/// * `endpoint` - Its node's endpoint.
///
/// # Returns
///
/// What it is to the model.
///
/// # Errors
///
/// [`SimConfigError::BadAttachment`] for a list of terminals on a payload
/// that is not lines being watched, or one whose count is not the lines'.
fn lined(
    payload: &str,
    attached: Option<Attached>,
    endpoint: &EndpointConfig,
) -> Result<Option<Attached>, SimConfigError> {
    let bad = |why: String| SimConfigError::BadAttachment {
        payload: payload.to_string(),
        why,
    };
    let watched = match endpoint {
        EndpointConfig::Gpio(gpio) if !gpio.inputs.is_empty() => {
            Some(gpio.inputs.len())
        }
        _ => None,
    };
    match (attached, watched) {
        (Some(Attached::Signals { at }), Some(_)) => {
            lined(payload, Some(Attached::Pulls { at: vec![at] }), endpoint)
        }
        (Some(Attached::Pulls { at }), Some(lines)) => {
            if at.len() != lines {
                return Err(bad(format!(
                    "connects names {} terminals and the node watches {lines} \
                     lines: name one decision for each line, in the order \
                     the node's lines are",
                    at.len()
                )));
            }
            Ok(Some(Attached::Pulls { at }))
        }
        (Some(Attached::Pulls { .. }), None) => Err(bad(
            "connects names several terminals, which only a GPIO payload \
             watching lines may, one for each line: name one terminal"
                .to_string(),
        )),
        (Some(Attached::Measures { .. }), Some(_)) => Err(bad(
            "a GPIO payload's watched lines are pulled to decisions, and \
             connects names measurements, which only a chip has: connect \
             each line to a decision output, such as heater_1.heating"
                .to_string(),
        )),
        (
            Some(
                Attached::Reports { at, .. }
                | Attached::Drives { at, .. }
                | Attached::Streams { at },
            ),
            Some(_),
        ) => Err(bad(format!(
            "a GPIO payload's watched lines are pulled to decisions, and \
                 {at} is not a decision output: connect each line to one, \
                 such as heater_1.heating"
        ))),
        (attached, _) => Ok(attached),
    }
}

/// What a simulated payload is as a chip, now that its node is known.
///
/// A register-mapped I2C payload is simulated as its part, which tcs-sim
/// must have a model of: one under a part it has none of, an `unk-` part
/// among them, is refused, told which it can simulate, since there is
/// nothing to answer as. Its `connects` joins each thing the part
/// measures, and nothing else, to a terminal in the measurement's unit, and
/// it gives each of the part's settings. A payload that is not one gives
/// neither a measurement nor a chip's setting.
///
/// # Arguments
///
/// * `payload`  - The payload's name, for the complaint.
/// * `attached` - What it is joined to.
/// * `settings` - Its settings, laid over its group's.
/// * `dh`       - Its node.
///
/// # Returns
///
/// What it is as a chip, or `None` for a payload that is not one.
///
/// # Errors
///
/// [`SimConfigError::BadAttachment`] for each of the above.
fn chipped(
    payload: &str,
    attached: Option<&Attached>,
    settings: &SimSettings,
    dh: &DHConfig,
) -> Result<Option<ChipSim>, SimConfigError> {
    use crate::node::chip;
    let bad = |why: String| SimConfigError::BadAttachment {
        payload: payload.to_string(),
        why,
    };
    let mapped = matches!(
        &dh.endpoint,
        EndpointConfig::I2c(bus) if bus.register_mapped()
    );
    let part = dh.part.as_ref();
    let known = part
        .and_then(|p| chip::known(&p.manufacturer, &p.part))
        .filter(|known| !known.measures.is_empty());
    let (Some(part), Some(known), true) = (part, known, mapped) else {
        if mapped {
            let under = part.map_or("no part".to_string(), |p| {
                format!("{} {}", p.manufacturer, p.part)
            });
            return Err(bad(format!(
                "its node is read register by register, under {under}, and \
                 tcs-sim simulates such a payload as its part, which it has \
                 no model of: it can simulate {}",
                chip::simulated_chips()
            )));
        }
        if let Some(Attached::Measures { .. }) = attached {
            return Err(bad(
                "connects names measurements, which only a payload \
                 simulated as a chip has: name the one terminal it reports \
                 or drives"
                    .to_string(),
            ));
        }
        if settings.shunt.is_some() {
            return Err(bad(
                "shunt is a current monitor's, and this payload is not one \
                 tcs-sim simulates as a chip: take it out"
                    .to_string(),
            ));
        }
        return Ok(None);
    };
    let named = |m: &chip::Measured| m.name;
    let wanted: Vec<&str> = known.measures.iter().map(named).collect();
    let Some(Attached::Measures { at }) = attached else {
        return Err(bad(format!(
            "the {} measures {}: join each to a terminal, connects: {{ {} }}",
            known.number,
            wanted.join(" and "),
            wanted
                .iter()
                .map(|m| format!("{m}: ..."))
                .collect::<Vec<_>>()
                .join(", ")
        )));
    };
    for (name, one, unit) in at {
        let Some(measured) = known.measures.iter().find(|m| m.name == name)
        else {
            return Err(bad(format!(
                "connects joins {name}, and the {} measures {}",
                known.number,
                wanted.join(" and ")
            )));
        };
        if *unit != measured.unit {
            return Err(bad(format!(
                "connects joins {name} to {one}, which is in {}, and the \
                 {}'s {name} is in {}",
                unit.symbol(),
                known.number,
                measured.unit.symbol()
            )));
        }
    }
    if let Some(left) = wanted
        .iter()
        .find(|m| !at.iter().any(|(name, ..)| name == *m))
    {
        return Err(bad(format!(
            "the {} measures {left}, and connects joins it to nothing: join \
             it to a terminal",
            known.number
        )));
    }
    let shunt = match (&settings.shunt, known.settings.contains(&"shunt")) {
        (Some(said), true) => Some(resistance_of(said).map_err(bad)?),
        (None, true) => {
            return Err(bad(format!(
                "the {} measures current across a shunt, and this one gives \
                 none: give its resistance, such as shunt: \"2 mohm\"",
                known.number
            )))
        }
        (Some(_), false) => {
            return Err(bad(format!(
                "the {} has no shunt: take shunt out",
                known.number
            )))
        }
        (None, false) => None,
    };
    Ok(Some(ChipSim {
        part: part.clone(),
        shunt,
    }))
}

/// Reads a resistance: ohms, `"0.002 ohm"`, or milliohms, `"2 mohm"`.
///
/// # Arguments
///
/// * `said` - The resistance, with its unit.
///
/// # Returns
///
/// It, in ohms.
///
/// # Errors
///
/// A message for one that is not a number with one of those units, or is
/// not more than nought.
fn resistance_of(said: &str) -> Result<f64, String> {
    let ohms = match said.trim().strip_suffix("mohm") {
        Some(_) => quantity("shunt", said, Some("mohm"))? / 1000.0,
        None => quantity("shunt", said, Some("ohm"))?,
    };
    if ohms.is_nan() || ohms <= 0.0 {
        return Err(format!(
            "shunt: \"{said}\" is not more than nought, and a shunt's \
             resistance is"
        ));
    }
    Ok(ohms)
}

/// Whether a simulated payload may be joined to this terminal of a component.
///
/// What [`lined`] holds a file to, put as the editor asks it when a line is
/// drawn between a payload and a component: a payload watching GPIO lines
/// is pulled to decisions, so only a decision output; any other may report
/// a value, signal a decision or drive an input.
///
/// # Arguments
///
/// * `watches_lines` - Whether the payload is a GPIO node watching lines,
///                     rather than driving them.
/// * `terminal`      - The terminal.
///
/// # Returns
///
/// Whether the two may be joined.
pub fn may_join(
    watches_lines: bool,
    terminal: &crate::node::physical::terminal::Terminal,
) -> bool {
    !watches_lines
        || (terminal.direction == Direction::Out
            && terminal.kind == Kind::Decision)
}

/// What a sensor gets wrong, as a datasheet would say it, in the unit of
/// what it reports.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SensorErrors {
    /// The standard deviation of the noise on each reading.
    pub noise: f64,
    /// The most its fixed calibration error may be.
    pub accuracy: f64,
    /// Its slow drift.
    pub drift: Wander,
    /// Its own time constant; zero follows the body at once.
    pub lag: Duration,
}

/// What simulating one data handler takes, with every value settled.
///
/// This is what a [`SimConfigFile`] and a payload configuration produce
/// together: no optional values are left, because a payload that reached this
/// point has a rate and a segmentation whether its own entry stated them, its
/// group stated them, or they follow from the handler's packet size.
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedSim {
    /// Milliseconds between packets, for a payload that sends on its own.
    ///
    /// Zero for a triggered payload, which sends when it is asked and at no
    /// rate of its own: there is nothing for an interval to mean, which is
    /// why stating one in this file for such a payload is an error rather
    /// than a setting that happens not to be used.
    pub packet_interval: Duration,
    pub segment_interval: Duration,
    pub segment_size: u32,
    /// Whether this payload answers requests rather than sending on its own,
    /// which the payload configuration decides and this file may not.
    pub triggered: bool,
    /// What this payload does wrong. All zero for one that works.
    pub faults: Faults,
    /// The address the simulated payload binds for itself, where the file
    /// states one: a host for a UDP payload and a path for a Unix datagram
    /// one. `None` is any interface, or a path beside the handler's.
    pub payload_address: Option<String>,
    /// The port it binds, where the file states one. `None` is whichever the
    /// system gives.
    pub payload_port: Option<u16>,
    /// What this payload is to the physical model, where it is joined to
    /// it.
    pub attached: Option<Attached>,
    /// What it is as a chip, for a register-mapped payload tcs-sim
    /// simulates as its part: see [`chipped`].
    pub chip: Option<ChipSim>,
    /// Whether it starts enabled: see [`SimSettings::enable`].
    pub enabled: bool,
}

/// The ways a simulated payload is asked to misbehave.
///
/// Zero is off throughout, so the default is a payload that works: a file
/// that says nothing about faults gets none, which is what every simulator
/// configuration written before these existed asked for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Faults {
    pub drop_percent: u32,
    pub corrupt_percent: u32,
    pub truncate_percent: u32,
    pub jitter: Duration,
    pub silent_after: u64,
    pub close_after: u64,
    pub ignore_trigger_percent: u32,
}

impl Faults {
    /// Whether anything at all is being injected, which is worth one line of
    /// log when a payload starts: a run whose payload was dropping a tenth of
    /// its packets should not have to be guessed at afterwards.
    pub fn any(&self) -> bool {
        *self != Faults::default()
    }
}

/// What a simulator file with a `thermal_mass` section is told: where the
/// masses are written now.
pub const MOVED_THERMAL_MASS: &str = "a simulator file no longer declares \
    thermal masses: they are the vehicle's physical, and are written in its \
    world section, made of parts: a thermal_mass for each mass and a heater \
    for each heater, listed under world: physical: components: and joined \
    under world: physical: connections:, with the temperature a mass's \
    surroundings were as the world's ambient_temp, as \
    examples/thermostat-common/thermostat-sim.yaml writes them";

impl SimConfigFile {
    /// The file as one configuration of those sharing it reads it: every
    /// payload that names another configuration, by its `configuration`,
    /// left out.
    ///
    /// What a reader with one configuration -- tcs-verify, tcs-moc, tcs-sim
    /// given one -- reads a shared file as, so that the other
    /// configurations' payloads are not taken for payloads of this one that
    /// it lacks.
    ///
    /// # Arguments
    ///
    /// * `name` - The configuration's name: its file's name without its
    ///            extension, as [`configuration_name`] gives it.
    ///
    /// # Returns
    ///
    /// The file, with this configuration's payloads and those that name no
    /// configuration.
    pub fn for_configuration(&self, name: &str) -> SimConfigFile {
        let mut file = self.clone();
        file.simulated_payloads.retain(|payload| {
            payload
                .configuration
                .as_deref()
                .is_none_or(|said| said == name)
        });
        file
    }

    /// Read a simulator configuration file.
    ///
    /// # Arguments
    ///
    /// * `path` - The simulator file.
    ///
    /// # Returns
    ///
    /// The file, with its physical model.
    ///
    /// # Errors
    ///
    /// `TcsError::Config` where the file cannot be named for its language
    /// or read, and what [`SimConfigFile::parse`] refuses.
    pub fn load<P: AsRef<Path>>(path: P) -> TcsResult<Self> {
        let path = path.as_ref();
        let format = ConfigFormat::from_data_path(path).ok_or_else(|| {
            TcsError::Config(format!(
                "{}: a simulator file is named .yaml, .yml or .xml, and this \
                 is none of those",
                path.display()
            ))
        })?;
        let text = tcsos::fs::read_to_string(path)?;
        SimConfigFile::parse(&text, format)
    }

    /// Reads a simulator file from its text.
    ///
    /// # Arguments
    ///
    /// * `text`   - The file's text.
    /// * `format` - What it is written in.
    ///
    /// # Returns
    ///
    /// The file.
    ///
    /// # Errors
    ///
    /// A file in a shape it had before -- its payloads not grouped by type,
    /// or its physical model in a file of its own -- or with a section by its
    /// old name, at its line, and whatever the reader refuses: see
    /// [`crate::sim_handler`], which refuses a `thermal_mass` section with
    /// [`MOVED_THERMAL_MASS`].
    pub fn parse(text: &str, format: ConfigFormat) -> TcsResult<Self> {
        if let Some(why) = Self::superseded(text, format) {
            return Err(TcsError::Config(why));
        }
        crate::sim_handler::parse(format, text)
    }

    /// What is wrong with a simulator file's text written as simulator
    /// files once were, if anything: in a shape it had before, or with a
    /// section by its old name. Each is refused by its line and told what
    /// to write now; whatever reads a simulator file asks this first,
    /// [`SimConfigFile::parse`] and libtcsmoc-c's readers alike.
    ///
    /// # Arguments
    ///
    /// * `text`   - The file's text.
    /// * `format` - What it is written in.
    ///
    /// # Returns
    ///
    /// The refusal, or `None` for a file written as files are now.
    pub fn superseded(text: &str, format: ConfigFormat) -> Option<String> {
        crate::sim_reshaped::sim_refused(text, format).or_else(|| {
            crate::graph::renamed::refused_in_simulator(text, format)
        })
    }

    /// Where tcs-sim answers whether it is ready: the `tcs-sim` section's
    /// `ready`, as a UDP address.
    ///
    /// Required, and with no default, so that the harness and the simulator
    /// read it from the one place and cannot each assume a different one.
    ///
    /// # Returns
    ///
    /// The address tcs-sim answers at.
    ///
    /// # Errors
    ///
    /// A message if there is no `tcs-sim` section, or its `ready` is not an
    /// `address:port`.
    pub fn ready(&self) -> Result<tcsos::net::SocketAddr, String> {
        let wanted = "the simulator file needs a tcs-sim section saying where \
                      tcs-sim answers whether it is ready, as an address:port \
                      no other run uses -- tcs-sim: \
                      { ready: \"127.0.0.1:7900\" }";
        let Some(section) = self.tcs_sim.as_ref() else {
            return Err(wanted.to_string());
        };
        let said = section.ready.trim();
        said.parse().map_err(|_| {
            format!(
                "tcs-sim.ready is \"{said}\", which is not an address:port \
                 such as 127.0.0.1:7900: give the address and port tcs-sim \
                 answers at"
            )
        })
    }

    /// The physical model this file holds, with its figures read and the
    /// simulated payloads' joins to it checked.
    ///
    /// The model alone is checked by [`WorldSection::problems`]. What only this
    /// file can say is how the simulated payloads join it, and these are
    /// refused here:
    ///
    /// * a component nothing is joined to -- no connection and no simulated
    ///   payload -- which is arithmetic running for no reason, and likeliest a
    ///   misspelled `connects`, which is the fault it would hide;
    /// * an input driven by two simulated payloads, or by one and a connection
    ///   too: each would switch it over the other, and which was in force would
    ///   depend on which was driven last;
    /// * an input that must be joined -- a heater's `on` -- and is not,
    ///   which is a part nothing can switch.
    ///
    /// # Returns
    ///
    /// The model, or `None` for a file that names none.
    ///
    /// # Errors
    ///
    /// [`SimConfigError::BadPhysical`] for the first problem.
    pub fn physical(&self) -> Result<Option<Model>, SimConfigError> {
        let Some(file) = &self.world else {
            return Ok(None);
        };
        let model = file.resolve().map_err(SimConfigError::BadPhysical)?;
        let bad = |component: &str, why: String| {
            SimConfigError::BadPhysical(PhysicalProblem::of(component, why))
        };

        // What each simulated payload is joined to, where it names a terminal
        // there is: one that does not is refused with the payload, by
        // `attachment`, which is the entry to point at.
        let mut driven: BTreeMap<crate::node::physical::Place, String> =
            BTreeMap::new();
        let mut joined: BTreeSet<usize> = BTreeSet::new();
        for payload in &self.simulated_payloads {
            let settings = self.settings_of(payload);
            let Some(said) = settings.connects.as_deref() else {
                continue;
            };
            for said in terminals_of(said) {
                let Ok(at) = At::parse("connects", said) else {
                    continue;
                };
                let Ok((place, terminal)) = model.find(&at) else {
                    continue;
                };
                joined.insert(place.component);
                if terminal.direction != Direction::In {
                    continue;
                }
                if let Some(other) = driven.insert(place, payload.name.clone())
                {
                    return Err(bad(
                        &at.component,
                        format!(
                            "{other} and {} both drive {at}, and an input is \
                         driven by one",
                            payload.name
                        ),
                    ));
                }
                if let Some(why) = model.components[place.component]
                    .what
                    .joined_wrongly(&at.terminal)
                {
                    return Err(bad(&at.component, why));
                }
                if model.connections.iter().any(|c| c.to == place) {
                    return Err(bad(
                        &at.component,
                        format!(
                        "{} drives {at}, which a connection joins too, and an \
                         input is driven by one",
                        payload.name
                    ),
                    ));
                }
            }
        }
        for connection in &model.connections {
            joined.insert(connection.from.component);
            joined.insert(connection.to.component);
            let to = &model.components[connection.to.component];
            let terminal = to.what.terminals()[connection.to.terminal].name;
            if let Some(why) = to.what.joined_wrongly(terminal) {
                return Err(bad(&to.name, why));
            }
        }

        for (n, component) in model.components.iter().enumerate() {
            if !joined.contains(&n) {
                return Err(bad(
                    &component.name,
                    "nothing is joined to it: a component no connection and no \
                     simulated payload names is a model nobody looks at, and \
                     the likeliest cause is a connects that names something \
                     else"
                        .to_string(),
                ));
            }
            for (t, terminal) in component.what.terminals().iter().enumerate() {
                let place = crate::node::physical::Place {
                    component: n,
                    terminal: t,
                };
                let joined = driven.contains_key(&place)
                    || model.connections.iter().any(|c| c.to == place);
                if terminal.required && !joined {
                    let at = format!("{}.{}", component.name, terminal.name);
                    let how = match terminal.kind {
                        Kind::Decision => format!(
                            "a {} is switched there, so connect a simulated \
                             payload the vehicle drives to it with connects: \
                             {at}",
                            component.what.type_name()
                        ),
                        Kind::Value(unit) => format!(
                            "a {} has nothing to go on without it, so join \
                             an output in {} to it under connections",
                            component.what.type_name(),
                            unit.name()
                        ),
                        Kind::Records => format!(
                            "a {}'s records go nowhere without it, so \
                             connect a simulated payload to it with \
                             connects: {at}",
                            component.what.type_name()
                        ),
                    };
                    return Err(bad(
                        &component.name,
                        format!("{at} is joined to nothing: {how}"),
                    ));
                }
            }
        }
        Ok(Some(model))
    }

    /// Whether `payload` is simulated, from the one place it says: itself or
    /// the group it names.
    ///
    /// Neither is refused, because whether a device is simulated is not left
    /// to a default; both is refused, whether or not they agree, because a
    /// payload does not override its group's `simulate` -- the group says it
    /// for every payload in it, and a reader of the group has read the answer.
    ///
    /// # Arguments
    ///
    /// * `payload` - The payload's entry.
    ///
    /// # Returns
    ///
    /// Whether it is simulated.
    ///
    /// # Errors
    ///
    /// [`SimConfigError::SimulateTwice`] if it and its group both say,
    /// [`SimConfigError::UnknownGroup`] if it names a group not declared, and
    /// [`SimConfigError::SimulateUnstated`] if neither says.
    pub fn simulate_of(
        &self,
        payload: &SimPayload,
    ) -> Result<bool, SimConfigError> {
        let group = payload.group.as_ref().and_then(|name| {
            self.simulated_payload_groups
                .iter()
                .find(|group| &group.name == name)
        });
        match (payload.settings.simulate, group) {
            (Some(_), Some(group)) if group.settings.simulate.is_some() => {
                Err(SimConfigError::SimulateTwice {
                    payload: payload.name.clone(),
                    group: group.name.clone(),
                })
            }
            (Some(simulate), _) => Ok(simulate),
            // A group that is not there is that mistake, and not a second
            // one about simulate: one mistake, one problem.
            (None, None) if payload.group.is_some() => {
                Err(SimConfigError::UnknownGroup {
                    payload: payload.name.clone(),
                    group: payload.group.clone().unwrap_or_default(),
                })
            }
            (None, Some(group)) => group.settings.simulate.ok_or_else(|| {
                SimConfigError::SimulateUnstated {
                    payload: payload.name.clone(),
                }
            }),
            (None, None) => Err(SimConfigError::SimulateUnstated {
                payload: payload.name.clone(),
            }),
        }
    }

    /// Whether the payload called `name` is one this file has tcs-sim stand
    /// in for: named, with `simulate` true. A payload whose `simulate` is
    /// missing or stated twice is not, the problem being reported where the
    /// file is checked.
    pub fn simulates(&self, name: &str) -> bool {
        self.simulated_payloads.iter().any(|payload| {
            payload.name == name && self.simulate_of(payload) == Ok(true)
        })
    }

    /// The terminal of the physical model the payload called `name` is
    /// joined to, where it is joined to one, so that a ground station
    /// showing what the payload sent can say it as the simulator does:
    /// see `crate::node::physical::terminal::Terminal::said`.
    ///
    /// # Arguments
    ///
    /// * `name` - The payload's name.
    ///
    /// # Returns
    ///
    /// The terminal; or `None` for a payload this file does not name, one
    /// joined to nothing or to several terminals (a GPIO payload's lines),
    /// and a file whose model does not resolve, which is reported where the
    /// file is checked.
    pub fn terminal_joined(&self, name: &str) -> Option<Terminal> {
        let payload =
            self.simulated_payloads.iter().find(|p| p.name == name)?;
        let connects = self.settings_of(payload).connects?;
        let mut terminals = terminals_of(&connects);
        let (Some(only), None) = (terminals.next(), terminals.next()) else {
            return None;
        };
        let at = At::parse("connects", only).ok()?;
        let model = self.physical().ok()??;
        model.find(&at).ok().map(|(_, terminal)| terminal)
    }

    /// One payload's settings laid over its group's, where it names one.
    ///
    /// # Arguments
    ///
    /// * `payload` - The payload's entry.
    ///
    /// # Returns
    ///
    /// Its settings, laid over its group's where it names a declared one.
    pub fn settings_of(&self, payload: &SimPayload) -> SimSettings {
        match payload.group.as_ref().and_then(|name| {
            self.simulated_payload_groups
                .iter()
                .find(|g| &g.name == name)
        }) {
            Some(group) => payload.settings.over(&group.settings),
            None => payload.settings.clone(),
        }
    }

    /// What this payload is to the physical model, or what is wrong with
    /// what it says.
    ///
    /// # Arguments
    ///
    /// * `payload`  - The payload's name, for the complaint.
    /// * `settings` - Its settings, laid over its group's.
    /// * `model`    - The physical model, if the file has one.
    ///
    /// # Returns
    ///
    /// Whether it reports a value, signals a decision or drives an input,
    /// and which, or `None` if it is joined to nothing.
    ///
    /// # Errors
    ///
    /// [`SimConfigError::BadAttachment`] if it connects to a terminal with
    /// no model named, or to one the model has not; or states a sensor's
    /// errors in another unit than its terminal's, or where it drives, reports
    /// a decision, or connects to nothing.
    fn attachment(
        &self,
        payload: &str,
        settings: &SimSettings,
        model: Option<&Model>,
    ) -> Result<Option<Attached>, SimConfigError> {
        let bad = |why: String| SimConfigError::BadAttachment {
            payload: payload.to_string(),
            why,
        };
        let errors = [
            ("offset", &settings.offset),
            ("noise", &settings.noise),
            ("accuracy", &settings.accuracy),
            ("drift", &settings.drift),
            ("drift_time", &settings.drift_time),
            ("lag", &settings.lag),
        ];

        let Some(said) = settings.connects.as_deref() else {
            if let Some((what, _)) = errors.iter().find(|(_, s)| s.is_some()) {
                return Err(bad(format!(
                    "{what} says what a simulated payload gets wrong about \
                     the terminal it reports, and this one connects to none"
                )));
            }
            return Ok(None);
        };
        let Some(model) = model else {
            return Err(bad(format!(
                "connects: {said}, and this file has no physical model for it \
                 to be in: write one under world: physical:"
            )));
        };
        // A terminal for each thing a chip measures, each a value output:
        // whether they are its part's measurements is `chipped`'s question,
        // which knows its node.
        if let Some(measured) = measured_of(said) {
            if let Some((what, _)) = errors.iter().find(|(_, s)| s.is_some()) {
                return Err(bad(format!(
                    "{what} says what a sensor gets wrong about the one \
                     terminal it reports, and connects names a terminal for \
                     each thing a chip measures, which the chip's own \
                     arithmetic reads"
                )));
            }
            let mut at = Vec::with_capacity(measured.len());
            for (name, terminal) in measured {
                let one = At::parse("connects", terminal).map_err(bad)?;
                let (_, found) = model.find(&one).map_err(bad)?;
                let Kind::Value(unit) = found.kind else {
                    return Err(bad(format!(
                        "connects joins {name} to {one}, which is not a \
                         value: a chip measures a value output"
                    )));
                };
                if found.direction != Direction::Out {
                    return Err(bad(format!(
                        "connects joins {name} to {one}, which is an input: \
                         a chip measures a value output"
                    )));
                }
                at.push((name.to_string(), one, unit));
            }
            return Ok(Some(Attached::Measures { at }));
        }
        // Several terminals, one for each of a GPIO payload's lines, each a
        // decision the line is pulled to: whether the payload has that many
        // lines is `lined`'s question, which knows its node.
        let listed: Vec<&str> = terminals_of(said).collect();
        if listed.len() > 1 {
            if let Some((what, _)) = errors.iter().find(|(_, s)| s.is_some()) {
                return Err(bad(format!(
                    "{what} says what a sensor gets wrong about a value, and \
                     connects: {said} names lines' decisions, which are on or \
                     off"
                )));
            }
            let mut at = Vec::with_capacity(listed.len());
            for said in listed {
                let one = At::parse("connects", said).map_err(bad)?;
                let (_, terminal) = model.find(&one).map_err(bad)?;
                if (terminal.direction, terminal.kind)
                    != (Direction::Out, Kind::Decision)
                {
                    return Err(bad(format!(
                        "connects names a terminal for each line, and each \
                         line is pulled to a decision: {one} is not a \
                         decision output -- name one such as heater_1.heating"
                    )));
                }
                at.push(one);
            }
            return Ok(Some(Attached::Pulls { at }));
        }
        let at = At::parse("connects", said).map_err(bad)?;
        let (_, terminal) = model.find(&at).map_err(bad)?;

        match (terminal.direction, terminal.kind) {
            (Direction::Out, Kind::Value(unit)) => {
                let symbol = Some(unit.symbol());
                let sensor = SensorErrors {
                    noise: size_of("noise", &settings.noise, symbol)
                        .map_err(bad)?,
                    accuracy: size_of("accuracy", &settings.accuracy, symbol)
                        .map_err(bad)?,
                    drift: wander_of(
                        "drift",
                        "drift_time",
                        &settings.drift,
                        &settings.drift_time,
                        symbol,
                    )
                    .map_err(bad)?,
                    lag: match &settings.lag {
                        None => Duration::ZERO,
                        Some(said) => time_of("lag", said).map_err(bad)?,
                    },
                };
                let offset = match &settings.offset {
                    None => 0.0,
                    Some(said) => {
                        quantity("offset", said, symbol).map_err(bad)?
                    }
                };
                Ok(Some(Attached::Reports {
                    at,
                    unit,
                    offset,
                    sensor,
                }))
            }
            (Direction::In, kind) => {
                if let Some((what, _)) =
                    errors.iter().find(|(_, s)| s.is_some())
                {
                    return Err(bad(format!(
                        "{what} says what a simulated payload gets wrong \
                         about the terminal it reports, and this one drives \
                         {at}"
                    )));
                }
                Ok(Some(Attached::Drives { at, kind }))
            }
            (Direction::Out, Kind::Decision) => {
                if let Some((what, _)) =
                    errors.iter().find(|(_, s)| s.is_some())
                {
                    return Err(bad(format!(
                        "{what} says what a sensor gets wrong about a value, \
                         and {at} is a decision, which is on or off"
                    )));
                }
                Ok(Some(Attached::Signals { at }))
            }
            (Direction::Out, Kind::Records) => {
                if let Some((what, _)) =
                    errors.iter().find(|(_, s)| s.is_some())
                {
                    return Err(bad(format!(
                        "{what} says what a sensor gets wrong about a value, \
                         and {at} is records, which are sent as they are"
                    )));
                }
                Ok(Some(Attached::Streams { at }))
            }
        }
    }

    /// Settle every data handler's simulation settings.
    ///
    /// The handlers come from the tcspecial configuration file and this file
    /// adds to them, so the result has one entry per handler, in the order the
    /// tcspecial configuration gave them. Both directions of the join are
    /// checked: a handler nothing simulates is as much an error as a simulated
    /// payload naming no handler.
    ///
    /// # Arguments
    ///
    /// * `handlers` - The data handlers of the tcspecial configuration.
    ///
    /// # Returns
    ///
    /// Each handler's settled simulation settings, in their order.
    ///
    /// # Errors
    ///
    /// The first problem [`Self::problems`] would report.
    pub fn resolve(
        &self,
        handlers: &[DHConfig],
    ) -> Result<Vec<ResolvedSim>, SimConfigError> {
        let (resolved, problems) = self.check(handlers);
        if let Some(problem) = problems.into_iter().next() {
            return Err(problem);
        }
        // And the model, with how the simulated payloads join it, which a
        // reader checking the file is told at the model's own lines: see
        // [`Self::physical`].
        self.physical()?;
        Ok(resolved)
    }

    /// Every handler's settled settings, with the model's own check and how the
    /// simulated payloads join it left out: what [`Self::resolve`] gives, for a
    /// reader that reports those at the model's lines and still wants to ask
    /// more of each payload.
    ///
    /// # Arguments
    ///
    /// * `handlers` - The data handlers of the tcspecial configuration.
    ///
    /// # Returns
    ///
    /// Each handler's settings, in their order, or `None` where any
    /// payload's do not settle.
    pub fn settled(&self, handlers: &[DHConfig]) -> Option<Vec<ResolvedSim>> {
        let (resolved, problems) = self.check(handlers);
        problems.is_empty().then_some(resolved)
    }

    /// Everything wrong with this file against those handlers.
    ///
    /// The same rules [`Self::resolve`] asks, asked for all of their answers
    /// rather than the first: for a reader checking a file rather than a
    /// program running one. See [`crate::verify`].
    pub fn problems(&self, handlers: &[DHConfig]) -> Vec<SimConfigError> {
        self.check(handlers).1
    }

    /// Every handler's settled simulation settings, and everything wrong.
    ///
    /// The settings are the ones that settled, so a file with a problem still
    /// yields the payloads that have none.
    ///
    /// # Arguments
    ///
    /// * `handlers` - The data handlers of the tcspecial configuration.
    ///
    /// # Returns
    ///
    /// The settings of every handler that settled, and every problem found.
    fn check(
        &self,
        handlers: &[DHConfig],
    ) -> (Vec<ResolvedSim>, Vec<SimConfigError>) {
        let names: Vec<&str> =
            handlers.iter().map(|dh| dh.name.0.as_str()).collect();
        let mut problems: Vec<SimConfigError> = Vec::new();
        let (groups, payloads) = self.entries(&names, &mut problems);
        // The model as it stands alone, for the simulated payloads to be joined
        // to. One that does not read is reported by `physical`, at its own
        // lines, and the joins to it are not judged: each would be refused as
        // naming a terminal of nothing, which is the wrong fault.
        let model = self.world.as_ref().map(WorldSection::resolve);

        // One handler at a time, because one payload's settings are its own:
        // a reader is told what is wrong with each rather than what is wrong
        // with the first.
        let settle = |dh: &DHConfig| -> Result<ResolvedSim, SimConfigError> {
            let payload =
                payloads.get(dh.name.0.as_str()).ok_or_else(|| {
                    SimConfigError::Unsimulated {
                        handler: dh.name.0.clone(),
                    }
                })?;

            let settings = match &payload.group {
                Some(group) => {
                    let base = groups.get(group.as_str()).ok_or_else(|| {
                        SimConfigError::UnknownGroup {
                            payload: payload.name.clone(),
                            group: group.clone(),
                        }
                    })?;
                    payload.settings.over(base)
                }
                None => payload.settings.clone(),
            };

            // What payload this is, before anything this entry says
            // about it is believed. The files are joined by name, and a
            // payload set copied from another keeps the names -- so the
            // kind is what tells a simulator file paired with the wrong
            // tcspecial configuration from one paired with the right one.
            what_it_is(
                &payload.name,
                &settings,
                &dh.endpoint,
                dh.mode.polling().is_some(),
                dh.sends_from.as_ref(),
            )?;
            // And which part it is, which a device's payload says by where
            // it is written, as its node does.
            if payload.settings.part != dh.part {
                return Err(SimConfigError::PartMismatch {
                    payload: payload.name.clone(),
                    in_payload_file: dh.part.clone(),
                    in_sim_file: payload.settings.part.clone(),
                });
            }

            // And whether there is anything to be it at all.
            simulable(dh).map_err(|why| SimConfigError::CannotSimulate {
                payload: payload.name.clone(),
                why,
            })?;

            // Which kind of payload this is was settled by the payload
            // configuration, and decides whether an interval here means
            // anything. A triggered payload sends when it is asked: an
            // interval for one is a setting with nothing to govern, and
            // the file that gave it has not understood which kind of
            // payload it is simulating.
            let triggered = dh.mode.polling().is_some();
            // Neither interval belongs to a payload that answers
            // requests: it sends when it is asked, so a rate here would
            // govern nothing, and the segments of one answer go as fast
            // as they can.
            if triggered {
                for (setting, stated) in [
                    ("packet_interval", settings.packet_interval.is_some()),
                    ("segment_interval", settings.segment_interval.is_some()),
                ] {
                    if stated {
                        return Err(
                            SimConfigError::IntervalForATriggeredPayload {
                                payload: payload.name.clone(),
                                setting,
                            },
                        );
                    }
                }
            }

            // A length of time, kept as one: what the simulator does
            // with these is wait, and the one grammar for a length of
            // time is `graph::parse_interval`.
            let length_of_time =
                |setting: &'static str,
                 said: &str|
                 -> Result<Duration, SimConfigError> {
                    crate::graph::parse_interval(said).map_err(|why| {
                        SimConfigError::NotAnInterval {
                            payload: payload.name.clone(),
                            setting,
                            why,
                        }
                    })
                };

            // How often a simulated payload produces something: a length of
            // time, or `CONTINUOUS` for as fast as the payload can be driven.
            let how_often =
                |setting: &'static str,
                 said: &Option<String>|
                 -> Result<Option<Duration>, SimConfigError> {
                    let Some(said) = said else { return Ok(None) };
                    let said = said.trim();
                    if said == CONTINUOUS {
                        return Ok(Some(Duration::ZERO));
                    }
                    length_of_time(setting, said).map(Some).map_err(|e| {
                        nought_says(
                            e,
                            &format!(
                                "a payload driven as fast as it can be is \
                                 {CONTINUOUS}"
                            ),
                        )
                    })
                };

            // And how late a packet may be, which is a length of time and
            // nothing else: a payload cannot be late continuously, and a
            // jitter of nought is no jitter -- which is what leaving the
            // setting out says.
            let how_late =
                |setting: &'static str,
                 said: &Option<String>|
                 -> Result<Option<Duration>, SimConfigError> {
                    let Some(said) = said else { return Ok(None) };
                    let said = said.trim();
                    if said == CONTINUOUS {
                        return Err(SimConfigError::NotAnInterval {
                            payload: payload.name.clone(),
                            setting,
                            why: format!(
                            "\"{CONTINUOUS}\" is how often a payload sends and \
                             not how late a packet may be: leave this out for \
                             no jitter"
                        ),
                        });
                    }
                    length_of_time(setting, said).map(Some).map_err(|e| {
                        nought_says(e, "no jitter is this setting left out")
                    })
                };

            // A payload that is only driven sends nothing, so it has no
            // interval either, and one stated for it governs nothing.
            if dh.driven {
                for (setting, stated) in [
                    ("packet_interval", settings.packet_interval.is_some()),
                    ("segment_interval", settings.segment_interval.is_some()),
                ] {
                    if stated {
                        return Err(
                            SimConfigError::IntervalForADrivenPayload {
                                payload: payload.name.clone(),
                                setting,
                            },
                        );
                    }
                }
            }
            let packet_interval = match (
                triggered || dh.driven,
                how_often("packet_interval", &settings.packet_interval)?,
            ) {
                (true, Some(_)) => {
                    return Err(SimConfigError::IntervalForATriggeredPayload {
                        payload: payload.name.clone(),
                        setting: "packet_interval",
                    })
                }
                (true, None) => Duration::ZERO,
                (false, Some(interval)) => interval,
                (false, None) => {
                    return Err(SimConfigError::NoPacketInterval {
                        payload: payload.name.clone(),
                    })
                }
            };

            // A packet is one segment unless the file divides it, and
            // segments arrive at the packet rate unless it says otherwise.
            let segment_size = settings.segment_size.unwrap_or_else(|| {
                u32::try_from(dh.packet_size).unwrap_or(u32::MAX)
            });
            if segment_size as usize > dh.packet_size {
                return Err(SimConfigError::SegmentLargerThanPacket {
                    payload: payload.name.clone(),
                    segment: segment_size,
                    packet: dh.packet_size,
                });
            }

            // What this payload is asked to do wrong, and whether it is
            // a payload that could do it. A percentage above a hundred is
            // a misunderstanding rather than a severe fault, and a fault
            // a kind cannot have is a setting that would govern nothing.
            let faults = Faults {
                drop_percent: a_percentage(
                    &payload.name,
                    "drop_percent",
                    settings.drop_percent,
                )?,
                corrupt_percent: a_percentage(
                    &payload.name,
                    "corrupt_percent",
                    settings.corrupt_percent,
                )?,
                truncate_percent: a_percentage(
                    &payload.name,
                    "truncate_percent",
                    settings.truncate_percent,
                )?,
                jitter: how_late("jitter", &settings.jitter)?
                    .unwrap_or_default(),
                silent_after: settings.silent_after.unwrap_or(0),
                close_after: settings.close_after.unwrap_or(0),
                ignore_trigger_percent: a_percentage(
                    &payload.name,
                    "ignore_trigger_percent",
                    settings.ignore_trigger_percent,
                )?,
            };

            // A payload that is not asked for anything has no requests to
            // ignore, and the setting would sit there looking as though
            // it did something.
            if faults.ignore_trigger_percent > 0 && !triggered {
                return Err(SimConfigError::FaultForTheWrongPayload {
                    payload: payload.name.clone(),
                    fault: "ignore_trigger_percent",
                    why: "this payload sends on its own, so it is never asked \
                              for anything to ignore",
                });
            }

            // And closing a link needs a link that can be closed. A
            // datagram socket has none, and a device, a bus or a
            // pseudo-terminal is opened by the handler rather than
            // connected to.
            if faults.close_after > 0 && !has_a_connection(&dh.endpoint) {
                return Err(SimConfigError::FaultForTheWrongPayload {
                    payload: payload.name.clone(),
                    fault: "close_after",
                    why: "this payload has no connection to close: only a \
                          stream has one, where the handler connects and the \
                          payload may hang up",
                });
            }

            // What this payload is to the physical model. Refused here and
            // not ignored: a sensor joined to a terminal nothing declares
            // would send noise while looking as though it reported a
            // temperature, which is the hardest kind of simulator fault
            // to notice.
            let attached = match &model {
                None => self.attachment(&payload.name, &settings, None)?,
                Some(Ok(model)) => {
                    self.attachment(&payload.name, &settings, Some(model))?
                }
                Some(Err(_)) => None,
            };
            let attached = lined(&payload.name, attached, &dh.endpoint)?;
            let chip =
                chipped(&payload.name, attached.as_ref(), &settings, dh)?;

            // Its own end, as payload_address says it, read once here.
            let by_path = matches!(
                &dh.endpoint,
                EndpointConfig::Network(network) if matches!(
                    network.protocol,
                    NetworkProtocol::UnixStream | NetworkProtocol::UnixDgram
                )
            );
            let own = settings
                .payload_address
                .as_deref()
                .map(|said| own_end(&payload.name, said, by_path))
                .transpose()?;

            Ok(ResolvedSim {
                attached,
                chip,
                enabled: settings.enable.unwrap_or(false),
                // Where its node says it sends from, if it says: the file
                // may not say both, which `what_it_is` has refused.
                payload_address: match &dh.sends_from {
                    Some(crate::SendsFrom::Socket(at)) => {
                        Some(at.ip().to_string())
                    }
                    Some(crate::SendsFrom::Path(path)) => Some(path.clone()),
                    None => own.as_ref().map(|(host, _)| host.clone()),
                },
                payload_port: match &dh.sends_from {
                    Some(crate::SendsFrom::Socket(at)) => Some(at.port()),
                    _ => own.as_ref().and_then(|(_, port)| *port),
                },
                packet_interval,
                segment_interval: how_often(
                    "segment_interval",
                    &settings.segment_interval,
                )?
                .unwrap_or(packet_interval),
                segment_size,
                triggered,
                faults,
            })
        };

        let mut resolved: Vec<ResolvedSim> = Vec::new();
        for dh in handlers {
            match settle(dh) {
                Ok(settings) => resolved.push(settings),
                Err(e) => problems.push(e),
            }
        }

        self.unused_groups(&mut problems);

        (resolved, problems)
    }

    /// Everything wrong with this file that can be said from the names of
    /// the payloads it is joined to.
    ///
    /// A configuration's payloads are nodes of a graph, and what a node is
    /// settled into aboard is not a [`DHConfig`], so the rules that need one
    /// -- the kind, the transport, the intervals a triggered payload may not
    /// have -- have nothing to be asked of. What is left is every rule about
    /// names, which are the whole of how the two files are joined: an entry
    /// for a payload the configuration does not have, a group nobody declared
    /// or nobody uses, two entries of one name, a setting that is not one.
    ///
    /// A payload with no entry is not one of them. A graph's simulator file
    /// says which of its payloads are simulated -- the one a bench has for
    /// real is left out on purpose.
    ///
    /// # Arguments
    ///
    /// * `payloads` - The names of the configuration's payloads.
    ///
    /// # Returns
    ///
    /// Every problem found, in the order the file meets them.
    pub fn problems_by_name(&self, payloads: &[&str]) -> Vec<SimConfigError> {
        let mut problems: Vec<SimConfigError> = Vec::new();
        let (groups, entries) = self.entries(payloads, &mut problems);
        for payload in entries.values() {
            if let Some(group) = &payload.group {
                if !groups.contains_key(group.as_str()) {
                    problems.push(SimConfigError::UnknownGroup {
                        payload: payload.name.clone(),
                        group: group.clone(),
                    });
                }
            }
        }
        self.unused_groups(&mut problems);
        problems
    }

    /// The groups and the simulated payloads by name, and what is wrong with
    /// the entries themselves: a setting that is not one, a name
    /// used twice, and a payload `names` does not hold.
    ///
    /// # Arguments
    ///
    /// * `names`    - The names of the configuration's payloads.
    /// * `problems` - Where the problems with the entries are added.
    ///
    /// # Returns
    ///
    /// The groups' settings and the simulated payloads, each by name.
    fn entries(
        &self,
        names: &[&str],
        problems: &mut Vec<SimConfigError>,
    ) -> (BTreeMap<&str, &SimSettings>, BTreeMap<&str, &SimPayload>) {
        let mut groups: BTreeMap<&str, &SimSettings> = BTreeMap::new();
        for group in &self.simulated_payload_groups {
            if let Err(e) = nothing_unknown(
                "simulated payload group",
                &group.name,
                &group.unknown,
            ) {
                problems.push(e);
            }
            // Kept even when something is wrong with it, so that the payloads
            // naming it are not also reported as naming a group that is not
            // there. One mistake, one problem.
            if groups
                .insert(group.name.as_str(), &group.settings)
                .is_some()
            {
                problems.push(SimConfigError::Duplicate {
                    what: "simulated payload group",
                    name: group.name.clone(),
                });
            }
        }

        let mut payloads: BTreeMap<&str, &SimPayload> = BTreeMap::new();
        for payload in &self.simulated_payloads {
            if let Err(e) = nothing_unknown(
                "simulated payload",
                &payload.name,
                &payload.unknown,
            ) {
                problems.push(e);
            }
            if payloads.insert(payload.name.as_str(), payload).is_some() {
                problems.push(SimConfigError::Duplicate {
                    what: "simulated payload",
                    name: payload.name.clone(),
                });
            }
        }

        // Whether each is simulated, from the one place it says. Asked of
        // every entry, the real ones too: an entry that says neither is as
        // wrong as one that says both, whatever it would have said.
        for payload in payloads.values() {
            match self.simulate_of(payload) {
                // Said where the payload's settings are settled.
                Err(SimConfigError::UnknownGroup { .. }) | Ok(_) => {}
                Err(e) => problems.push(e),
            }
        }

        // A name here that no data handler has would otherwise be a line with
        // no effect, which is what a misspelled handler name looks like. Not
        // asked of a payload that is not simulated: it has no data handler
        // here, the handlers being the payloads tcs-sim simulates, and whether
        // its name is a payload's is asked where the configuration is -- see
        // `crate::graph::simulated::handlers`.
        for (name, payload) in &payloads {
            if self.simulate_of(payload).is_ok_and(|simulated| !simulated) {
                continue;
            }
            if !names.contains(name) {
                problems.push(SimConfigError::UnknownPayload {
                    payload: (*name).to_string(),
                });
            }
        }

        (groups, payloads)
    }

    /// A group no payload names has no effect on the simulation, which is
    /// exactly what a group whose name a payload misspelled looks like.
    /// Asked after the payloads, so that a reader following the problems in
    /// order meets the misspelling at the payload's end first, where the name
    /// actually is.
    ///
    /// # Arguments
    ///
    /// * `problems` - Where a [`SimConfigError::UnusedGroup`] is added for
    ///                each.
    fn unused_groups(&self, problems: &mut Vec<SimConfigError>) {
        let named: BTreeSet<&str> = self
            .simulated_payloads
            .iter()
            .filter_map(|payload| payload.group.as_deref())
            .collect();
        for unused in self
            .simulated_payload_groups
            .iter()
            .filter(|group| !named.contains(group.name.as_str()))
        {
            problems.push(SimConfigError::UnusedGroup {
                group: unused.name.clone(),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        DHMode, DHName, DeviceFileConfig, EndpointConfig, NetworkConfig,
        NetworkProtocol,
    };

    /// A periodic UDP handler at `localhost:5000`.
    ///
    /// # Arguments
    ///
    /// * `name`        - The handler's name.
    /// * `packet_size` - Its packet size, in bytes.
    ///
    /// # Returns
    ///
    /// The handler.
    fn handler(name: &str, packet_size: usize) -> DHConfig {
        DHConfig {
            part: None,
            name: DHName::new(name),
            endpoint: EndpointConfig::Network(NetworkConfig {
                protocol: NetworkProtocol::Udp,
                address: "localhost".to_string(),
                port: 5000,
            }),
            packet_size,
            oc: None,
            ground: None,
            mode: Default::default(),
            stale_interval: None,
            sends_from: None,
            sim_address: None,
            driven: false,
        }
    }

    /// A device's simulated payload is under the maker and part its node is
    /// under in the configuration, and one under another is refused, naming
    /// both; and the layers are read as the configuration's are, in either
    /// language.
    #[test]
    fn a_payload_is_under_the_part_its_node_is_under() {
        let dir = tempfile::tempdir().expect("a directory");
        let configuration = dir.path().join("v.ytcs");
        tcsos::fs::write(
            &configuration,
            "payloads:\n  - type serial:\n      - manufacturer unknown:\n          \
             - part unk-1:\n              - payload: line\n                \
             path: /tmp/tcs-test-line\n                byte_length: \"8\"\n                \
             datarate: \"9600\"\n                max_length: \"64\"\n                \
             read_timeout: \"none\"\n                stop_bits: \"1\"\n",
        )
        .expect("written");
        let graph = crate::graph::Graph::load(&configuration).expect("reads");
        let sim = |part: &str| {
            parse(&format!(
                "simulated_payloads:\n  - type serial:\n      - manufacturer \
                 unknown:\n          - part {part}:\n              - payload: \
                 line\n                simulate: true\n                \
                 packet_interval: 1 s\n"
            ))
        };
        let agrees = sim("unk-1");
        let handlers = crate::graph::simulated::handlers_in(&graph, &agrees)
            .expect("handlers");
        assert_eq!(handlers[0].part, graph.parts.get("line").cloned());
        assert!(
            !agrees
                .problems(&handlers)
                .iter()
                .any(|p| matches!(p, SimConfigError::PartMismatch { .. })),
            "{:?}",
            agrees.problems(&handlers)
        );
        let other = sim("unk-2");
        let said = other.problems(&handlers);
        let mismatch = said
            .iter()
            .find(|p| matches!(p, SimConfigError::PartMismatch { .. }))
            .expect("another part");
        assert!(mismatch.to_string().contains("unk-2"), "{mismatch}");
        assert!(mismatch.to_string().contains("unk-1"), "{mismatch}");

        // The layers' own refusals, in both languages.
        for (text, says) in [
            (
                "simulated_payloads:\n  - type serial:\n      - payload: line\n",
                "under the maker and part",
            ),
            (
                "simulated_payloads:\n  - type serial:\n      \
                 - manufacturer ti:\n",
                "has no parts",
            ),
            (
                "simulated_payloads:\n  - type spi:\n      \
                 - manufacturer te:\n          - part tmp101:\n              \
                 - payload: a\n",
                "manufacturer ti",
            ),
        ] {
            let e = read_as(crate::ConfigFormat::Yaml, text)
                .expect_err(text)
                .to_string();
            assert!(e.contains(says), "{text}: {e}");
        }
        let xml = "<simulator><simulated_payloads><type name=\"serial\">\
                   <manufacturer name=\"unknown\"><part name=\"unk-1\">\
                   <payload name=\"line\"><simulate>true</simulate>\
                   </payload></part></manufacturer></type>\
                   </simulated_payloads></simulator>";
        let read = read_as(crate::ConfigFormat::Xml, xml).expect("XML reads");
        assert_eq!(
            read.simulated_payloads[0].settings.part,
            graph.parts.get("line").cloned()
        );
        let e = read_as(
            crate::ConfigFormat::Xml,
            "<simulator><simulated_payloads><type name=\"serial\">\
             <payload name=\"line\"/></type></simulated_payloads></simulator>",
        )
        .expect_err("not under a part")
        .to_string();
        assert!(e.contains("inside the maker and part"), "{e}");
    }

    /// Reads a simulator file's text in a language with the reader alone,
    /// and not the refusals of older shapes that come before it.
    ///
    /// # Arguments
    ///
    /// * `format` - The language.
    /// * `text`   - The text.
    ///
    /// # Returns
    ///
    /// What [`crate::sim_handler::parse`] gives.
    fn read_as(
        format: crate::ConfigFormat,
        text: &str,
    ) -> TcsResult<SimConfigFile> {
        crate::sim_handler::parse(format, text)
    }

    /// Parse YAML the way a loaded file is parsed, so these tests exercise
    /// the same deserialization a real file goes through.
    fn parse(text: &str) -> SimConfigFile {
        SimConfigFile::parse(text, crate::ConfigFormat::Yaml).expect("parses")
    }

    /// Every setting the list names is a setting the file reader knows.
    ///
    /// Two statements of what a simulated payload may say -- the struct the
    /// simulator reads and the list the editor builds a window from -- and two
    /// statements of one fact drift. What that would look like is a field
    /// somebody fills in that the simulator reports as a name belonging to
    /// nothing, or a setting nobody can type because the window has no field
    /// for it.
    #[test]
    fn every_setting_in_the_list_is_one_the_reader_knows() {
        // One of each, written as a file writes them, with values of the
        // right shape for the kinds that have one.
        let said: Vec<String> = SETTINGS
            .iter()
            .map(|name| {
                let value = match *name {
                    "protocol" => "udp",
                    "payload_address" => "127.0.0.1",
                    "connects" => "zone.temperature",
                    "simulate" | "enable" => "true",
                    _ => "1",
                };
                format!("{name}: {value}")
            })
            .collect();
        let text = format!(
            "simulated_payloads:\n  - type network:\n      - payload: DH0\n\
             {}\n",
            said.iter()
                .map(|line| format!("        {line}"))
                .collect::<Vec<_>>()
                .join("\n")
        );

        let file = parse(&text);
        let payload = &file.simulated_payloads[0];
        assert!(
            payload.unknown.is_empty(),
            "the reader does not know: {:?}",
            payload.unknown.keys().collect::<Vec<_>>()
        );

        // A group states the same settings as a payload.
        let text = format!(
            "simulated_payload_groups:\n  - group: g\n{}\n",
            said.iter()
                .map(|line| format!("    {line}"))
                .collect::<Vec<_>>()
                .join("\n")
        );
        assert!(parse(&text).simulated_payload_groups[0].unknown.is_empty());

        // And the other way about: every setting the reader knows is a
        // setting the list names. Asked of serde rather than counted by hand,
        // because serde is what decides which names a file may use -- and it
        // is the direction the check above cannot make, every line of that
        // file having come from the list.
        //
        // A setting the struct has and the list does not is a setting nobody
        // can type: the window is built from this list, so the field would
        // not be there to fill in.
        let known = SimSettings::default();
        let mut missing: Vec<String> = Vec::new();
        for name in serde_json::to_value(&known)
            .expect("the settings are serialisable")
            .as_object()
            .expect("an object")
            .keys()
        {
            if !SETTINGS.contains(&name.as_str()) {
                missing.push(name.clone());
            }
        }
        assert!(
            missing.is_empty(),
            "the reader knows settings the list does not name: {missing:?}"
        );
    }

    #[test]
    fn a_payload_takes_its_groups_settings() {
        let file = parse(
            "
simulated_payload_groups:
  - group: steady_1hz
    packet_interval: 1 s
    segment_interval: 250 ms
    simulate: true
simulated_payloads:
  - type network:
      - payload: DH0
        group: steady_1hz
        protocol: udp
",
        );

        let resolved = file.resolve(&[handler("DH0", 12)]).unwrap();
        assert_eq!(
            resolved[0],
            ResolvedSim {
                attached: None,
                chip: None,
                packet_interval: Duration::from_millis(1000),
                segment_interval: Duration::from_millis(250),
                // Unstated, so a packet is one segment.
                segment_size: 12,
                triggered: false,
                faults: Default::default(),
                // Nothing stated, so the payload answers from whatever the
                // system gives it.
                payload_address: None,
                payload_port: None,
                enabled: false,
            }
        );
    }

    #[test]
    fn a_payload_overrides_its_group() {
        let file = parse(
            "
simulated_payload_groups:
  - group: steady_1hz
    packet_interval: 1 s
    segment_interval: 1 s
    simulate: true
simulated_payloads:
  - type network:
      - payload: DH0
        group: steady_1hz
        packet_interval: 500 ms
        protocol: udp
        segment_size: 4
",
        );

        let resolved = file.resolve(&[handler("DH0", 12)]).unwrap();
        assert_eq!(resolved[0].packet_interval, Duration::from_millis(500));
        assert_eq!(resolved[0].segment_size, 4);
        // Not overridden, so still the group's.
        assert_eq!(resolved[0].segment_interval, Duration::from_millis(1000));
    }

    /// A payload starts enabled where `enable` says true, its own or its
    /// group's, a payload's own overriding the group's; left out, it starts
    /// disabled. The XML spells it with the value in an attribute, and says
    /// the same; a value that is neither true nor false is refused, told
    /// what to write.
    #[test]
    fn a_payload_starts_enabled_where_enable_says_so() {
        let yaml = parse(
            "
simulated_payload_groups:
  - group: g
    enable: true
    packet_interval: 1 s
    simulate: true
simulated_payloads:
  - type network:
      - payload: DH0
        group: g
        protocol: udp
      - payload: DH1
        enable: false
        group: g
        protocol: udp
      - payload: DH2
        packet_interval: 1 s
        protocol: udp
        simulate: true
",
        );
        let handlers =
            [handler("DH0", 4), handler("DH1", 4), handler("DH2", 4)];
        let enabled = |file: &SimConfigFile| -> Vec<bool> {
            file.resolve(&handlers)
                .expect("it fits")
                .iter()
                .map(|sim| sim.enabled)
                .collect()
        };
        assert_eq!(enabled(&yaml), [true, false, false]);

        let xml = read_as(
            crate::ConfigFormat::Xml,
            "<simulator>\
                 <simulated_payload_groups><group name=\"g\">\
                 <enable value=\"true\"/>\
                 <simulate>true</simulate>\
                 <packet_interval>1 s</packet_interval></group>\
                 </simulated_payload_groups>\
                 <simulated_payloads><type name=\"network\">\
                 <payload name=\"DH0\"><protocol>udp</protocol>\
                 <group>g</group></payload>\
                 <payload name=\"DH1\"><enable value=\"false\"/>\
                 <protocol>udp</protocol><group>g</group></payload>\
                 <payload name=\"DH2\"><protocol>udp</protocol>\
                 <packet_interval>1 s</packet_interval>\
                 <simulate>true</simulate></payload>\
                 </type></simulated_payloads></simulator>",
        )
        .expect("parses");
        assert_eq!(enabled(&xml), enabled(&yaml));

        let refused = read_as(
            crate::ConfigFormat::Yaml,
            "simulated_payloads:\n  - type network:\n      \
                 - payload: DH0\n        enable: yes please\n",
        )
        .expect_err("neither true nor false")
        .to_string();
        assert!(
            refused.contains("neither true nor false")
                && refused.contains("enable: true"),
            "{refused}"
        );
    }

    #[test]
    fn a_payload_needs_no_group() {
        let file = parse(
            "
simulated_payloads:
  - type network:
      - payload: DH0
        packet_interval: 500 ms
        protocol: udp
        simulate: true
",
        );

        let resolved = file.resolve(&[handler("DH0", 8)]).unwrap();
        // The segment interval follows the packet interval when unstated.
        assert_eq!(resolved[0].segment_interval, Duration::from_millis(500));
        assert_eq!(resolved[0].segment_size, 8);
    }

    #[test]
    fn settings_are_matched_to_handlers_by_name_not_by_order() {
        let file = parse(
            "
simulated_payloads:
  - type network:
      - payload: DH0
        packet_interval: continuous
        protocol: udp
        simulate: true
      - payload: DH1
        packet_interval: 1 ms
        protocol: udp
        simulate: true
",
        );

        let resolved = file
            .resolve(&[handler("DH0", 1), handler("DH1", 2)])
            .unwrap();
        // Resolved in handler order, with each handler's own settings.
        assert_eq!(resolved[0].packet_interval, Duration::from_millis(0));
        assert_eq!(resolved[1].packet_interval, Duration::from_millis(1));
    }

    #[test]
    fn a_handler_nothing_simulates_is_an_error() {
        let file = parse(
            "
simulated_payloads:
  - type network:
      - payload: DH0
        packet_interval: continuous
        protocol: udp
        simulate: true
",
        );

        assert_eq!(
            file.resolve(&[handler("DH0", 1), handler("DH1", 1)]),
            Err(SimConfigError::Unsimulated {
                handler: "DH1".to_string()
            })
        );
    }

    #[test]
    fn a_name_matching_no_handler_is_an_error() {
        let file = parse(
            "
simulated_payloads:
  - type network:
      - payload: DH0
        packet_interval: continuous
        protocol: udp
        simulate: true
      - payload: DH7
        packet_interval: continuous
        protocol: udp
        simulate: true
",
        );

        assert_eq!(
            file.resolve(&[handler("DH0", 1)]),
            Err(SimConfigError::UnknownPayload {
                payload: "DH7".to_string()
            })
        );
    }

    #[test]
    fn an_undefined_group_is_an_error() {
        let file = parse(
            "
simulated_payloads:
  - type network:
      - payload: DH0
        group: nonesuch
        protocol: udp
",
        );

        assert_eq!(
            file.resolve(&[handler("DH0", 1)]),
            Err(SimConfigError::UnknownGroup {
                payload: "DH0".to_string(),
                group: "nonesuch".to_string(),
            })
        );
    }

    /// Whether a payload is simulated is said once: by the payload or by its
    /// group. Neither is refused, and so is both, even where they agree.
    #[test]
    fn simulate_is_said_once_by_the_payload_or_by_its_group() {
        let neither = parse(
            "
simulated_payloads:
  - type network:
      - payload: DH0
        packet_interval: 1 s
        protocol: udp
",
        );
        assert_eq!(
            neither.resolve(&[handler("DH0", 1)]),
            Err(SimConfigError::SimulateUnstated {
                payload: "DH0".to_string()
            })
        );

        let both = parse(
            "
simulated_payload_groups:
  - group: g
    packet_interval: 1 s
    simulate: true
simulated_payloads:
  - type network:
      - payload: DH0
        group: g
        protocol: udp
        simulate: true
",
        );
        assert_eq!(
            both.resolve(&[handler("DH0", 1)]),
            Err(SimConfigError::SimulateTwice {
                payload: "DH0".to_string(),
                group: "g".to_string()
            })
        );

        let from_the_group = parse(
            "
simulated_payload_groups:
  - group: g
    simulate: false
simulated_payloads:
  - type network:
      - payload: DH0
        group: g
",
        );
        assert_eq!(
            from_the_group.simulate_of(&from_the_group.simulated_payloads[0]),
            Ok(false)
        );
        assert!(!from_the_group.simulates("DH0"));
    }

    /// A payload that is only driven sends nothing, so it needs no interval,
    /// and one given it governs nothing and is refused.
    #[test]
    fn a_driven_payload_takes_no_interval() {
        let mut heater = handler("heater", 1);
        heater.driven = true;
        let quiet = parse(
            "
simulated_payloads:
  - type network:
      - payload: heater
        protocol: udp
        simulate: true
",
        );
        assert!(quiet.resolve(std::slice::from_ref(&heater)).is_ok());

        let timed = parse(
            "
simulated_payloads:
  - type network:
      - payload: heater
        packet_interval: 1 s
        protocol: udp
        simulate: true
",
        );
        assert_eq!(
            timed.resolve(&[heater]),
            Err(SimConfigError::IntervalForADrivenPayload {
                payload: "heater".to_string(),
                setting: "packet_interval",
            })
        );
    }

    /// A segment is a piece of a packet, so one larger than the packet is
    /// refused as the file is read, and one as large is the ordinary case.
    #[test]
    fn a_segment_larger_than_its_packet_is_refused() {
        let sensor = handler("sensor", 12);
        let with = |segment: usize| {
            parse(&format!(
                "
simulated_payloads:
  - type network:
      - payload: sensor
        packet_interval: 1 s
        segment_size: {segment}
        protocol: udp
        simulate: true
"
            ))
        };
        let packet = sensor.packet_size;
        assert!(with(packet).resolve(std::slice::from_ref(&sensor)).is_ok());
        let error = with(packet + 1)
            .resolve(std::slice::from_ref(&sensor))
            .expect_err("a segment larger than its packet");
        assert_eq!(
            error,
            SimConfigError::SegmentLargerThanPacket {
                payload: "sensor".to_string(),
                segment: u32::try_from(packet + 1).unwrap(),
                packet,
            }
        );
        assert!(error.to_string().contains("segment_size"), "{error}");
    }

    /// A payload that is not simulated has no data handler here, the handlers
    /// being the payloads tcs-sim simulates, and is not reported as naming
    /// none.
    #[test]
    fn a_payload_that_is_not_simulated_needs_no_handler() {
        let file = parse(
            "
simulated_payloads:
  - type network:
      - payload: DH0
        packet_interval: 1 s
        protocol: udp
        simulate: true
      - payload: heater
        simulate: false
",
        );
        assert!(file.simulates("DH0"));
        assert!(!file.simulates("heater"));
        assert!(file.resolve(&[handler("DH0", 1)]).is_ok());
    }

    /// A device handler, for the tests that need a kind that is not network.
    ///
    /// # Arguments
    ///
    /// * `name` - The handler's name.
    ///
    /// # Returns
    ///
    /// A periodic handler of `/dev/urandom`, with four-byte packets.
    fn device(name: &str) -> DHConfig {
        let mut dh = handler(name, 4);
        dh.endpoint = EndpointConfig::DeviceFile(DeviceFileConfig {
            path: "/dev/urandom".to_string(),
        });
        dh
    }

    /// A setting written empty is a setting not stated.
    ///
    /// Which is what lets the editor write a new simulator configuration as a
    /// form -- every setting of every payload, empty until somebody fills one
    /// in -- and have the file load all the same. Before this an empty
    /// numeric setting was a type error, so a form was a file written to be
    /// rejected.
    #[test]
    fn a_setting_written_empty_is_a_setting_not_stated() {
        let file = parse(
            "simulated_payloads:\n  \
             - type network:\n      \
             - payload: DH0\n        \
             drop_percent: \"\"\n        \
             packet_interval: \"\"\n        \
             protocol: \"\"\n        \
             silent_after: \"\"\n        \
             simulate: true\n",
        );
        let said = &file.simulated_payloads[0].settings;
        assert_eq!(said.dh_type.as_deref(), Some("network"), "its type's");
        assert_eq!(said.protocol, None);
        assert_eq!(said.packet_interval, None);
        assert_eq!(said.drop_percent, None);
        assert_eq!(said.silent_after, None);

        // And a value that is there and wrong is still refused, which is the
        // half of this that must not have moved. A length of time is kept as
        // written and read where it is resolved -- as a graph's attributes are
        // -- so the refusal is there and names the value and the setting.
        let said = format!(
            "{}",
            parse(
                "simulated_payloads:\n  \
                 - type network:\n      \
                 - payload: DH0\n        \
                 packet_interval: often\n        \
                 protocol: udp\n        \
                 simulate: true\n"
            )
            .resolve(&[handler("DH0", 12)])
            .expect_err("\"often\" is not a length of time")
        );
        assert!(said.contains("often"), "{said}");
        assert!(said.contains("packet_interval"), "{said}");
    }

    /// The payload configuration's `address` and `port`, written here, are
    /// answered with the file they belong in.
    ///
    /// They are the two attributes someone writing a simulator file beside a
    /// tcspecial configuration is likeliest to copy across, and the simulator
    /// takes where a payload is from that file -- so such a line is not so much
    /// a mistake as a statement in the wrong file, and is answered as one. The
    /// answer also names what this file may say instead, the two being easy to
    /// confuse.
    #[test]
    fn where_the_payload_is_belongs_in_the_other_file() {
        for plain in [
            "address: localhost",
            "port: 5000",
            // What the payload configuration spells it now, which is the one
            // likeliest of all to be copied across.
            "payload_interface: localhost:5000",
        ] {
            let file = parse(&format!(
                "simulated_payloads:\n  - type network:\n      \
                 - payload: DH0\n        simulate: true\n        \
                 protocol: udp\n        \
                 packet_interval: 100 ms\n        {plain}\n"
            ));
            let said =
                format!("{}", file.resolve(&[handler("DH0", 4)]).unwrap_err());
            assert!(
                said.contains("tcspecial configuration file")
                    && said.contains("DH0"),
                "writing {plain} should name the file it belongs in: {said}"
            );
            assert!(
                said.contains("payload_address"),
                "and what this file may say instead: {said}"
            );
        }

        // A group is read the same way.
        let file = parse(
            "simulated_payload_groups:\n  \
             - group: g\n    \
             packet_interval: 100 ms\n    \
             port: 5000\n    \
             simulate: true\n\
             simulated_payloads:\n  \
             - type network:\n      \
             - payload: DH0\n        \
             group: g\n        \
             protocol: udp\n",
        );
        let said =
            format!("{}", file.resolve(&[handler("DH0", 4)]).unwrap_err());
        assert!(
            said.contains("tcspecial configuration file")
                && said.contains("\"g\""),
            "the error should name the group: {said}"
        );
    }

    /// A datagram payload may be given the socket it answers from.
    ///
    /// The other end of the link from the one the tcspecial configuration
    /// states: a datagram payload reaches out to a handler that is waiting, so
    /// its own address is otherwise whatever the system gives it, and nothing
    /// else says what it should be.
    #[test]
    fn a_datagram_payload_may_be_told_what_to_bind() {
        let settled = |extra: &str, dh: &DHConfig| {
            parse(&format!(
                "simulated_payloads:\n  - type network:\n      \
                 - payload: DH0\n        simulate: true\n        \
                 protocol: udp\n        \
                 packet_interval: 100 ms\n{extra}"
            ))
            .resolve(std::slice::from_ref(dh))
        };
        let udp = handler("DH0", 4);

        // Nothing stated, which is what every simulator file asked for before
        // this existed: any interface, and a port the system chooses.
        let plain = settled("", &udp).expect("resolves");
        assert_eq!(
            (plain[0].payload_address.as_deref(), plain[0].payload_port),
            (None, None)
        );

        let told = settled("        payload_address: 127.0.0.1:7000\n", &udp)
            .expect("resolves");
        assert_eq!(told[0].payload_address.as_deref(), Some("127.0.0.1"));
        assert_eq!(told[0].payload_port, Some(7000));

        // A port on any interface is the common case, and a host alone
        // leaves the port to the system.
        let any = settled("        payload_address: 0.0.0.0:7000\n", &udp)
            .expect("resolves");
        assert_eq!(any[0].payload_address.as_deref(), Some("0.0.0.0"));
        assert_eq!(any[0].payload_port, Some(7000));
        let host = settled("        payload_address: 127.0.0.1\n", &udp)
            .expect("resolves");
        assert_eq!(host[0].payload_port, None);

        // A port that is not one is refused, naming the setting.
        let said = format!(
            "{}",
            settled("        payload_address: 127.0.0.1:seven\n", &udp)
                .unwrap_err()
        );
        assert!(
            said.contains("payload_address") && said.contains("seven"),
            "{said}"
        );

        // But not the handler's own socket: two sockets cannot be one, and a
        // payload told to bind it would fail at the bind with nothing to say
        // about which file was wrong.
        let said = format!(
            "{}",
            settled("        payload_address: localhost:5000\n", &udp)
                .unwrap_err()
        );
        assert!(
            said.contains("the handler's own end") && said.contains("5000"),
            "{said}"
        );
    }

    /// A payload whose node says where it sends from is simulated from there,
    /// and a simulator file that says so again is refused: the vehicle reads
    /// that address and no other, so a second statement could only be the same
    /// or a simulated payload the vehicle turned away.
    #[test]
    fn a_payload_that_says_where_it_sends_from_is_simulated_from_there() {
        let mut sending = handler("DH0", 4);
        sending.sends_from =
            Some(crate::SendsFrom::Socket("127.0.0.1:7001".parse().unwrap()));
        let file = |extra: &str| {
            parse(&format!(
                "simulated_payloads:\n  - type network:\n      \
                 - payload: DH0\n        simulate: true\n        \
                 protocol: udp\n        \
                 packet_interval: 100 ms\n{extra}"
            ))
        };

        let resolved = file("")
            .resolve(std::slice::from_ref(&sending))
            .expect("resolves");
        assert_eq!(
            (
                resolved[0].payload_address.as_deref(),
                resolved[0].payload_port
            ),
            (Some("127.0.0.1"), Some(7001))
        );

        for stated in [
            "payload_address: 127.0.0.1",
            "payload_address: 127.0.0.1:7001",
        ] {
            let said = format!(
                "{}",
                file(&format!("        {stated}\n"))
                    .resolve(std::slice::from_ref(&sending))
                    .unwrap_err()
            );
            assert!(said.contains("sends_from"), "{stated}: {said}");
        }
    }

    /// But a triggered one may not: it is the end that waits, at the address
    /// the tcspecial configuration gives, because the trigger is the first
    /// word and tcspecial sends it there. An address of its own would be a
    /// setting nothing reads.
    #[test]
    fn a_triggered_datagram_payload_has_no_address_of_its_own() {
        let mut asked = handler("DH0", 4);
        asked.mode = DHMode::Triggered {
            trigger: b"READ".to_vec(),
            interval: Duration::from_millis(500),
        };
        let file = |extra: &str| {
            parse(&format!(
                "simulated_payloads:\n  - type network:\n      \
                 - payload: DH0\n        simulate: true\n        \
                 protocol: udp\n{extra}"
            ))
        };

        file("")
            .resolve(std::slice::from_ref(&asked))
            .expect("one that states nothing resolves");
        for stated in [
            "payload_address: 127.0.0.1",
            "payload_address: 0.0.0.0:7000",
        ] {
            let said = format!(
                "{}",
                file(&format!("        {stated}\n"))
                    .resolve(std::slice::from_ref(&asked))
                    .unwrap_err()
            );
            let setting = stated.split(':').next().unwrap();
            assert!(
                said.contains(setting) && said.contains("triggered"),
                "{stated}: {said}"
            );
        }
    }

    /// Only a payload with an address of its own to bind may be told what to
    /// bind.
    #[test]
    fn only_a_datagram_payload_binds_an_address_of_its_own() {
        // A stream payload is the end that waits, so it binds the address the
        // payload configuration gives it; another stated here would be two
        // answers to where it is.
        let mut stream = handler("DH0", 4);
        stream.endpoint = EndpointConfig::Network(NetworkConfig {
            protocol: NetworkProtocol::Tcp,
            address: "localhost".to_string(),
            port: 5000,
        });
        let file = parse(
            "simulated_payloads:\n  \
             - type network:\n      \
             - payload: DH0\n        \
             packet_interval: 100 ms\n        \
             payload_address: 0.0.0.0:7000\n        \
             protocol: tcp\n        \
             simulate: true\n",
        );
        let said = format!("{}", file.resolve(&[stream]).unwrap_err());
        assert!(
            said.contains("payload_address")
                && said.contains("the end that waits"),
            "{said}"
        );

        // A Unix datagram payload answers from a path, so its address is
        // one.
        let mut socket = handler("DH0", 4);
        socket.endpoint = EndpointConfig::Network(NetworkConfig {
            protocol: NetworkProtocol::UnixDgram,
            address: "/tmp/dh.sock".to_string(),
            port: 0,
        });
        let path = |extra: &str| {
            parse(&format!(
                "simulated_payloads:\n  - type network:\n      \
                 - payload: DH0\n        simulate: true\n        \
                 protocol: unix_dgram\n        \
                 packet_interval: 100 ms\n{extra}"
            ))
            .resolve(std::slice::from_ref(&socket))
        };
        let own = "        payload_address: /tmp/dh-payload.sock\n";
        assert!(path(own).is_ok());

        // And not the handler's own path.
        let said = format!(
            "{}",
            path("        payload_address: /tmp/dh.sock\n").unwrap_err()
        );
        assert!(said.contains("/tmp/dh.sock"), "{said}");

        // A device has no address at all.
        let file = parse(
            "simulated_payloads:\n  \
             - type device-file:\n      \
             - payload: DH0\n        \
             packet_interval: continuous\n        \
             payload_address: 0.0.0.0:7000\n        \
             simulate: true\n",
        );
        let said = format!("{}", file.resolve(&[device("DH0")]).unwrap_err());
        assert!(
            said.contains("device") && said.contains("network"),
            "{said}"
        );
    }

    /// A simulator file names the payloads of its own set, and two sets may
    /// name theirs alike.
    ///
    /// The rule that a name is defined once reaches no further than the file.
    /// Each simulator file is resolved against the tcspecial configuration
    /// beside it, so two sets using the same names are two sets, not a clash --
    /// and the shipped sets rely on it.
    #[test]
    fn two_simulator_files_may_name_their_payloads_alike() {
        let a_set = |interval: &str| {
            parse(&format!(
                "simulated_payload_groups:\n  - group: steady\n    simulate: \
                 true\n    \
                 packet_interval: {interval}\n\
                 simulated_payloads:\n  - type network:\n      \
                 - payload: DH0\n        protocol: udp\n        \
                 group: steady\n"
            ))
        };

        // One name and one group name, in two files that know nothing of each
        // other, each resolved against its own tcspecial configuration.
        let first = a_set("1 s")
            .resolve(&[handler("DH0", 12)])
            .expect("the first set");
        let second = a_set("250 ms")
            .resolve(&[handler("DH0", 8)])
            .expect("the second set");

        assert_eq!(first[0].packet_interval, Duration::from_secs(1));
        assert_eq!(
            second[0].packet_interval,
            Duration::from_millis(250),
            "the two sets simulate different payloads under the one name"
        );
    }

    /// A misspelled setting is refused, not ignored.
    ///
    /// The worst silence in either file: it says what was wanted, nothing
    /// complains, and the run does something else. A payload asked to drop a
    /// tenth of its packets through a misspelling drops none, and looks
    /// exactly like one that was never asked.
    #[test]
    fn a_word_that_is_not_a_setting_is_refused() {
        let file = parse(
            "simulated_payloads:\n  \
             - type network:\n      \
             - payload: DH0\n        \
             drop_percnt: 10\n        \
             packet_interval: 100 ms\n        \
             protocol: udp\n        \
             simulate: true\n",
        );
        let said =
            format!("{}", file.resolve(&[handler("DH0", 4)]).unwrap_err());
        assert!(
            said.contains("drop_percnt") && said.contains("not a setting"),
            "the error should name the word it does not know: {said}"
        );

        // A group's settings are read the same way, and a group is where a
        // misspelling hides best: it is read once and applies to every
        // payload that names it.
        let file = parse(
            "simulated_payload_groups:\n  \
             - group: slow\n    \
             packet_intervl_ms: 100\n    \
             simulate: true\n\
             simulated_payloads:\n  \
             - type network:\n      \
             - payload: DH0\n        \
             group: slow\n        \
             protocol: udp\n",
        );
        let said =
            format!("{}", file.resolve(&[handler("DH0", 4)]).unwrap_err());
        assert!(
            said.contains("packet_intervl_ms") && said.contains("slow"),
            "the error should name the group and the word: {said}"
        );
    }

    /// And the sections of the file itself, for the same reason.
    #[test]
    fn a_section_that_is_not_a_section_is_refused() {
        let text =
            "simulated_payload:\n  - name: DH0\n    simulate: true\n    \
             packet_interval: 100 ms\n";
        let e = read_as(crate::ConfigFormat::Yaml, text).expect_err(
            "a file whose one section is misspelled describes nothing",
        );
        let said = format!("{e}");
        assert!(
            said.contains("simulated_payload"),
            "the error should name the section: {said}"
        );
    }

    /// A simulator file paired with the wrong tcspecial configuration is
    /// caught.
    ///
    /// This is what the kind and the transport are stated twice for. Two
    /// payload sets that differ only in how their payload is reached have the
    /// same handler names -- one is commonly a copy of the other -- and the
    /// two files are joined by name alone, so nothing else in either file
    /// would notice the mismatch. The simulator would bind a datagram socket
    /// for a handler that is going to connect to a stream, and the run would
    /// look like a payload that never sends.
    #[test]
    fn a_simulator_file_paired_with_the_wrong_payload_file_is_caught() {
        // The simulator file of the datagram set, against the tcspecial
        // configuration of the stream set.
        let file = parse(
            "simulated_payloads:\n  \
             - type network:\n      \
             - payload: DH0\n        \
             packet_interval: 1 s\n        \
             protocol: udp\n        \
             simulate: true\n",
        );

        let mut stream = handler("DH0", 4);
        stream.endpoint = EndpointConfig::Network(NetworkConfig {
            protocol: NetworkProtocol::Tcp,
            address: "localhost".to_string(),
            port: 5000,
        });

        let said = format!("{}", file.resolve(&[stream]).unwrap_err());
        assert!(
            said.contains("udp")
                && said.contains("tcp")
                && said.contains("DH0"),
            "the error should name the payload and both transports: {said}"
        );

        // And the same file against the payload it was written for.
        let datagram = handler("DH0", 4);
        file.resolve(&[datagram])
            .expect("the file its tcspecial configuration was written for");
    }

    /// A disagreement about the kind itself, which is the same mistake one
    /// step larger.
    #[test]
    fn the_two_files_cannot_disagree_about_the_kind() {
        let file = parse(
            "simulated_payloads:\n  \
             - type device-file:\n      \
             - payload: DH0\n        \
             packet_interval: 1 s\n        \
             simulate: true\n",
        );
        let said =
            format!("{}", file.resolve(&[handler("DH0", 4)]).unwrap_err());
        assert!(
            said.contains("device") && said.contains("network"),
            "the error should name the kind each file gives: {said}"
        );
    }

    /// Saying nothing is not agreement.
    ///
    /// A payload that stated no kind could not be checked against anything,
    /// so a simulated payload is written under its type, and one that is not
    /// is refused as the file is read, shown how one is written.
    #[test]
    fn a_simulated_payload_says_what_it_stands_in_for() {
        let e = read_as(
            crate::ConfigFormat::Yaml,
            "simulated_payloads:\n  - payload: DH0\n    \
                 simulate: true\n    packet_interval: 1 s\n",
        )
        .expect_err("a payload under no type");
        assert!(
            e.to_string().contains("`- type network:`"),
            "the error should say what to write: {e}"
        );

        // A network payload says which transport, too, for the same reason:
        // the kind alone would not have caught the pairing above.
        let file = parse(
            "simulated_payloads:\n  \
             - type network:\n      \
             - payload: DH0\n        \
             packet_interval: 1 s\n        \
             simulate: true\n",
        );
        let said =
            format!("{}", file.resolve(&[handler("DH0", 4)]).unwrap_err());
        assert!(
            said.contains("protocol: udp"),
            "the error should say which transport to write: {said}"
        );
    }

    /// A transport belongs to a network payload and to no other kind.
    #[test]
    fn only_a_network_payload_has_a_transport() {
        let file = parse(
            "simulated_payloads:\n  \
             - type device-file:\n      \
             - payload: DH0\n        \
             packet_interval: continuous\n        \
             protocol: udp\n        \
             simulate: true\n",
        );
        let said = format!("{}", file.resolve(&[device("DH0")]).unwrap_err());
        assert!(
            said.contains("device") && said.contains("protocol"),
            "{said}"
        );

        // And a device that states none resolves, which is the whole of what
        // a device has to say about how it is reached.
        let file = parse(
            "simulated_payloads:\n  \
             - type device-file:\n      \
             - payload: DH0\n        \
             packet_interval: continuous\n        \
             simulate: true\n",
        );
        file.resolve(&[device("DH0")])
            .expect("a device needs no transport");
    }

    /// A word that names no kind, or no transport, is refused with the words
    /// that would have worked.
    #[test]
    fn a_kind_or_a_transport_that_is_neither_is_refused() {
        let said = read_as(
            crate::ConfigFormat::Yaml,
            "simulated_payloads:\n  \
                 - type netwrok:\n      \
                 - payload: DH0\n        \
                 packet_interval: 1 s\n        \
                 simulate: true\n",
        )
        .expect_err("no kind of payload")
        .to_string();
        assert!(
            said.contains("netwrok")
                && said.contains("network")
                && said.contains("i2c"),
            "the error should list the kinds: {said}"
        );

        let file = parse(
            "simulated_payloads:\n  \
             - type network:\n      \
             - payload: DH0\n        \
             packet_interval: 1 s\n        \
             protocol: udb\n        \
             simulate: true\n",
        );
        let said =
            format!("{}", file.resolve(&[handler("DH0", 4)]).unwrap_err());
        assert!(
            said.contains("udb") && said.contains("unix_dgram"),
            "the error should list the transports: {said}"
        );
    }

    /// How a payload is reached may come from its group, like everything
    /// else a payload does not state but its type.
    #[test]
    fn a_group_may_carry_what_simulating_its_payloads_takes() {
        let file = parse(
            "simulated_payload_groups:\n  \
             - group: datagrams\n    \
             packet_interval: 1 s\n    \
             protocol: udp\n    \
             simulate: true\n\
             simulated_payloads:\n  \
             - type network:\n      \
             - payload: DH0\n        \
             group: datagrams\n      \
             - payload: DH1\n        \
             group: datagrams\n",
        );
        file.resolve(&[handler("DH0", 4), handler("DH1", 4)])
            .expect("a group of payloads reached the same way");
    }

    /// A type is said by the entry a payload is written under and nowhere
    /// else: a group says none, and a payload none of its own; and an entry
    /// is named by its word, and not by `name`.
    #[test]
    fn a_type_is_the_one_a_payload_is_written_under() {
        for (text, says) in [
            (
                "simulated_payload_groups:\n  - group: g\n    type: network\n",
                "says no type",
            ),
            (
                "simulated_payloads:\n  - type network:\n      \
                 - payload: DH0\n        type: network\n",
                "no type of its own",
            ),
            (
                "simulated_payloads:\n  - type network:\n      \
                 - name: DH0\n",
                "`- payload: <name>`",
            ),
            (
                "simulated_payload_groups:\n  - name: g\n",
                "`- group: <name>`",
            ),
            (
                "simulated_payloads:\n  - type network:\n      \
                 - payload: a\n  - type network:\n      - payload: b\n",
                "written twice",
            ),
            ("simulated_payloads:\n  - type spi:\n", "no payloads"),
            (
                "simulated_payloads:\n  - type device-file:\n      - simulate: true\n",
                "no name",
            ),
        ] {
            let e = read_as(crate::ConfigFormat::Yaml, text)
                .expect_err(text)
                .to_string();
            assert!(e.contains(says), "{text}: {e}");
            assert!(e.contains("line"), "{text}: {e}");
        }
    }

    /// The XML spelling is grouped as the YAML is, a payload named by the
    /// name attribute of its element, and reads the same; and either is
    /// held in name order, whatever order it is written in.
    #[test]
    fn the_xml_spelling_is_grouped_as_the_yaml_is() {
        let xml = read_as(
            crate::ConfigFormat::Xml,
            "<simulator>\
                 <simulated_payload_groups><group name=\"g\">\
                 <simulate>true</simulate>\
                 <packet_interval>1 s</packet_interval></group>\
                 </simulated_payload_groups>\
                 <simulated_payloads><type name=\"network\">\
                 <payload name=\"DH1\"><protocol>udp</protocol>\
                 <group>g</group></payload>\
                 <payload name=\"DH0\"><protocol>udp</protocol>\
                 <group>g</group></payload>\
                 </type></simulated_payloads></simulator>",
        )
        .expect("parses");
        let yaml = parse(
            "simulated_payloads:\n  - type network:\n      \
             - payload: DH0\n        protocol: udp\n        group: g\n      \
             - payload: DH1\n        protocol: udp\n        group: g\n\
             simulated_payload_groups:\n  - group: g\n    simulate: true\n    \
             packet_interval: 1 s\n",
        );
        let names = |file: &SimConfigFile| -> Vec<String> {
            file.simulated_payloads
                .iter()
                .map(|p| p.name.clone())
                .collect()
        };
        assert_eq!(names(&xml), ["DH0", "DH1"]);
        assert_eq!(names(&xml), names(&yaml));
        let handlers = [handler("DH0", 4), handler("DH1", 4)];
        assert_eq!(xml.resolve(&handlers), yaml.resolve(&handlers));
        assert!(xml.resolve(&handlers).is_ok());

        let e = read_as(
            crate::ConfigFormat::Xml,
            "<simulator><simulated_payloads><type name=\"network\">\
                 <payload name=\"a\" type=\"network\"/>\
                 </type></simulated_payloads></simulator>",
        )
        .expect_err("a type of its own")
        .to_string();
        assert!(e.contains("no type of its own"), "{e}");
    }

    /// The faults are the simulator's alone, and are checked for being
    /// possible before a run is started on them.
    #[test]
    fn a_fault_is_checked_before_a_run_is_started_on_it() {
        // A percentage is nought to a hundred. Anything else is a
        // misunderstanding rather than a severe fault.
        let file = parse(
            "simulated_payloads:\n  \
             - type network:\n      \
             - payload: DH0\n        \
             drop_percent: 150\n        \
             packet_interval: 100 ms\n        \
             protocol: udp\n        \
             simulate: true\n",
        );
        let e = file.resolve(&[handler("DH0", 4)]).unwrap_err();
        let said = format!("{e}");
        assert!(
            said.contains("percentage") && said.contains("150"),
            "{said}"
        );

        // A payload that sends on its own is never asked for anything, so it
        // has no request to ignore.
        let file = parse(
            "simulated_payloads:\n  \
             - type network:\n      \
             - payload: DH0\n        \
             ignore_trigger_percent: 50\n        \
             packet_interval: 100 ms\n        \
             protocol: udp\n        \
             simulate: true\n",
        );
        let e = file.resolve(&[handler("DH0", 4)]).unwrap_err();
        let said = format!("{e}");
        assert!(
            said.contains("ignore_trigger_percent")
                && said.contains("sends on its own"),
            "{said}"
        );

        // And hanging up needs a link to hang up. handler() makes a UDP
        // payload, which has none.
        let file = parse(
            "simulated_payloads:\n  \
             - type network:\n      \
             - payload: DH0\n        \
             close_after: 10\n        \
             packet_interval: 100 ms\n        \
             protocol: udp\n        \
             simulate: true\n",
        );
        let e = file.resolve(&[handler("DH0", 4)]).unwrap_err();
        let said = format!("{e}");
        assert!(
            said.contains("close_after")
                && said.contains("no connection to close"),
            "{said}"
        );
    }

    /// The faults a file states reach the payload, and a group carries them
    /// for the payloads that share them.
    #[test]
    fn the_faults_reach_the_payload_through_its_group() {
        let stream = |name: &str| DHConfig {
            part: None,
            name: DHName::new(name),
            endpoint: EndpointConfig::Network(NetworkConfig {
                protocol: NetworkProtocol::Tcp,
                address: "localhost".to_string(),
                port: 5000,
            }),
            packet_size: 4,
            oc: None,
            ground: None,
            mode: DHMode::Periodic,
            stale_interval: None,
            sends_from: None,
            sim_address: None,
            driven: false,
        };

        let file = parse(
            "simulated_payload_groups:\n  \
             - group: flaky\n    \
             drop_percent: 10\n    \
             jitter: 25 ms\n    \
             packet_interval: 100 ms\n    \
             simulate: true\n\
             simulated_payloads:\n  \
             - type network:\n      \
             - payload: DH0\n        \
             close_after: 7\n        \
             group: flaky\n        \
             protocol: tcp\n",
        );

        let resolved = file.resolve(&[stream("DH0")]).expect("resolves");
        assert_eq!(
            resolved[0].faults,
            Faults {
                drop_percent: 10,
                jitter: Duration::from_millis(25),
                close_after: 7,
                ..Faults::default()
            },
            "a payload takes its group's faults and states its own beside them"
        );
        assert!(resolved[0].faults.any());
    }

    /// A file that says nothing about faults asks for a payload that works,
    /// which is what every simulator configuration written before these
    /// existed asked for.
    #[test]
    fn a_file_with_no_faults_asks_for_a_payload_that_works() {
        let file = parse(
            "simulated_payloads:\n  \
             - type network:\n      \
             - payload: DH0\n        \
             packet_interval: 100 ms\n        \
             protocol: udp\n        \
             simulate: true\n",
        );
        let resolved = file.resolve(&[handler("DH0", 4)]).expect("resolves");
        assert_eq!(resolved[0].faults, Faults::default());
        assert!(!resolved[0].faults.any());
    }

    /// Neither interval belongs to a triggered payload here.
    ///
    /// It sends when it is asked, so a packet interval would govern nothing,
    /// and the segments of one answer go as fast as they can. The rate such a
    /// payload is asked at is the payload configuration's packet interval,
    /// which is the whole of the division: one name, in whichever file the
    /// payload's kind puts it.
    #[test]
    fn a_triggered_payload_has_no_timing_here_at_all() {
        let triggered = |name: &str| DHConfig {
            part: None,
            name: DHName::new(name),
            endpoint: EndpointConfig::Network(NetworkConfig {
                protocol: NetworkProtocol::Tcp,
                address: "localhost".to_string(),
                port: 5000,
            }),
            packet_size: 4,
            oc: None,
            ground: None,
            mode: DHMode::Triggered {
                trigger: b"READ\r".to_vec(),
                interval: Duration::from_millis(500),
            },
            stale_interval: None,
            sends_from: None,
            sim_address: None,
            driven: false,
        };

        for stated in ["packet_interval: 1 s", "segment_interval: 1 s"] {
            let named = stated.split(':').next().unwrap();

            // Stated by the payload itself.
            let file = parse(&format!(
                "simulated_payloads:\n  - type network:\n      \
                 - payload: DH0\n        simulate: true\n        \
                 protocol: tcp\n        {stated}\n"
            ));
            let said =
                format!("{}", file.resolve(&[triggered("DH0")]).unwrap_err());
            assert!(
                said.contains(named)
                    && said.contains("trigger_interval in the payload"),
                "{stated}: {said}"
            );

            // And taken from the group it names, which reaches the payload
            // exactly as its own would: a payload that inherited a rate it
            // may not state would be governed by a group it
            // only joined for the settings it may.
            let file = parse(&format!(
                "simulated_payload_groups:\n  - group: driven\n    simulate: \
                 true\n    {stated}\n\
                 simulated_payloads:\n  - type network:\n      \
                 - payload: DH0\n        protocol: tcp\n        \
                 group: driven\n"
            ));
            let said =
                format!("{}", file.resolve(&[triggered("DH0")]).unwrap_err());
            assert!(
                said.contains(named)
                    && said.contains("trigger_interval in the payload"),
                "{stated}, inherited: {said}"
            );
        }

        // What such a payload may still say is how it divides an answer:
        // that is its own business, however it was prompted.
        let file = parse(
            "simulated_payloads:\n  \
             - type network:\n      \
             - payload: DH0\n        \
             protocol: tcp\n        \
             segment_size: 2\n        \
             simulate: true\n",
        );
        let resolved = file
            .resolve(&[triggered("DH0")])
            .expect("a segment size is not a rate");
        assert_eq!(resolved[0].segment_size, 2);
        assert_eq!(
            resolved[0].packet_interval,
            Duration::ZERO,
            "it sends when it is asked"
        );
        assert_eq!(
            resolved[0].segment_interval,
            Duration::ZERO,
            "and its segments as fast as they can"
        );
    }

    /// A triggered payload takes no interval here, and a periodic one must
    /// have one. Which kind it is, this file does not decide.
    ///
    /// The division is the point: how fast tcspecial polls a payload is
    /// flight behaviour and is written in the payload configuration, while
    /// how fast a simulated payload produces data of its own is a choice
    /// about the simulation and is written here. A file that stated an
    /// interval for a triggered payload would be making a choice it does not
    /// have, and the setting would govern nothing.
    #[test]
    fn a_triggered_payload_takes_no_interval_here() {
        let triggered = |name: &str| DHConfig {
            part: None,
            name: DHName::new(name),
            // A stream, which is a kind the simulator can simulate a triggered
            // payload on: see `simulable`.
            endpoint: EndpointConfig::Network(NetworkConfig {
                protocol: NetworkProtocol::Tcp,
                address: "localhost".to_string(),
                port: 5000,
            }),
            packet_size: 4,
            oc: None,
            ground: None,
            mode: DHMode::Triggered {
                trigger: b"READ".to_vec(),
                interval: Duration::from_millis(500),
            },
            stale_interval: None,
            sends_from: None,
            sim_address: None,
            driven: false,
        };

        // Stated, and refused in terms of where it belongs.
        let file = parse(
            "simulated_payloads:\n  \
             - type network:\n      \
             - payload: DH0\n        \
             packet_interval: 1 s\n        \
             protocol: tcp\n        \
             simulate: true\n",
        );
        let e = file.resolve(&[triggered("DH0")]).unwrap_err();
        let said = format!("{e}");
        assert!(
            said.contains("payload configuration")
                && said.contains("triggered"),
            "{said}"
        );

        // Not stated, which is what a triggered payload's settings look like:
        // the segment settings still apply, since how a payload divides an
        // answer is its own business.
        let file = parse(
            "simulated_payloads:\n  \
             - type network:\n      \
             - payload: DH0\n        \
             protocol: tcp\n        \
             segment_size: 2\n        \
             simulate: true\n",
        );
        let resolved = file
            .resolve(&[triggered("DH0")])
            .expect("a triggered payload needs no interval");
        assert!(resolved[0].triggered);
        assert_eq!(
            resolved[0].packet_interval,
            Duration::ZERO,
            "it sends when it is asked"
        );
        assert_eq!(resolved[0].segment_size, 2);
    }

    /// A payload the simulator has nothing to be is refused by the file's own
    /// rules, so that `tcs-verify` says what tcs-sim will.
    #[test]
    fn a_payload_nothing_can_simulate_is_refused() {
        let device = DHConfig {
            part: None,
            name: DHName::new("DH0"),
            endpoint: EndpointConfig::DeviceFile(DeviceFileConfig {
                path: "/dev/urandom".to_string(),
            }),
            packet_size: 4,
            oc: None,
            ground: None,
            mode: DHMode::Triggered {
                trigger: b"READ".to_vec(),
                interval: Duration::from_millis(500),
            },
            stale_interval: None,
            sends_from: None,
            sim_address: None,
            driven: false,
        };
        let file = parse(
            "simulated_payloads:\n  \
             - type device-file:\n      \
             - payload: DH0\n        \
             simulate: true\n",
        );
        let problems = file.problems(&[device]);
        assert!(
            matches!(
                problems.as_slice(),
                [SimConfigError::CannotSimulate { payload, .. }]
                    if payload == "DH0"
            ),
            "{problems:?}"
        );
        assert!(
            format!("{}", problems[0]).contains("triggered"),
            "{}",
            problems[0]
        );
    }

    #[test]
    fn a_payload_with_no_interval_anywhere_is_an_error() {
        let file = parse(
            "
simulated_payload_groups:
  - group: sizes_only
    segment_size: 4
    simulate: true
simulated_payloads:
  - type network:
      - payload: DH0
        group: sizes_only
        protocol: udp
",
        );

        assert_eq!(
            file.resolve(&[handler("DH0", 8)]),
            Err(SimConfigError::NoPacketInterval {
                payload: "DH0".to_string()
            })
        );
    }

    /// As fast as the payload can be driven is a word, and a nought is told
    /// that word.
    ///
    /// The one value a length of time cannot be is nought -- every other
    /// reader of one refuses it -- so the exception this file needs is a word
    /// rather than a value that means something here and nowhere else. A file
    /// that arrives at `0 s` by accident asks for the fastest thing the
    /// simulator does, which is why it is refused and told what to write.
    #[test]
    fn as_fast_as_it_can_be_driven_is_a_word() {
        let file = parse(
            "
simulated_payloads:
  - type network:
      - payload: DH0
        packet_interval: continuous
        protocol: udp
        simulate: true
",
        );
        let resolved = file
            .resolve(&[handler("DH0", 8)])
            .expect("the word is read");
        assert_eq!(resolved[0].packet_interval, Duration::from_millis(0));
        // And the segments of one packet, which is the other setting it means
        // anything in.
        let file = parse(
            "
simulated_payloads:
  - type network:
      - payload: DH0
        packet_interval: 1 s
        protocol: udp
        segment_interval: continuous
        simulate: true
",
        );
        let resolved = file
            .resolve(&[handler("DH0", 8)])
            .expect("the word is read");
        assert_eq!(
            (resolved[0].packet_interval, resolved[0].segment_interval),
            (Duration::from_secs(1), Duration::ZERO)
        );

        // A nought says nothing this file reads, and is told the word.
        for nought in ["0 s", "0 ms", "0.0 s"] {
            let file = parse(&format!(
                "
simulated_payloads:
  - type network:
      - payload: DH0
        packet_interval: {nought}
        protocol: udp
        simulate: true
"
            ));
            let why = file
                .resolve(&[handler("DH0", 8)])
                .expect_err(&format!("{nought} should be refused"))
                .to_string();
            assert!(why.contains("packet_interval"), "{why}");
            assert!(why.contains(CONTINUOUS), "{nought}: {why}");
        }

        // And the word is only for how often something is produced: a packet
        // cannot be late continuously, and no jitter is the setting left out.
        let file = parse(
            "
simulated_payloads:
  - type network:
      - payload: DH0
        jitter: continuous
        packet_interval: 1 s
        protocol: udp
        simulate: true
",
        );
        let why = file
            .resolve(&[handler("DH0", 8)])
            .expect_err("jitter is a length of time")
            .to_string();
        assert!(why.contains("jitter") && why.contains("no jitter"), "{why}");
    }

    #[test]
    fn a_group_no_payload_names_is_an_error() {
        let file = parse(
            "
simulated_payload_groups:
  - group: continuous
    packet_interval: continuous
    simulate: true
  - group: steady_1hz
    packet_interval: 1 s
    simulate: true
simulated_payloads:
  - type network:
      - payload: DH0
        group: steady_1hz
        protocol: udp
",
        );

        assert_eq!(
            file.resolve(&[handler("DH0", 12)]),
            Err(SimConfigError::UnusedGroup {
                group: "continuous".to_string()
            })
        );
    }

    #[test]
    fn a_misspelled_group_is_reported_from_the_payload_not_the_group() {
        // The typo leaves the group unnamed and the name undefined at once;
        // the payload's end is where the misspelling actually is.
        let file = parse(
            "
simulated_payload_groups:
  - group: steady_1hz
    packet_interval: 1 s
    simulate: true
simulated_payloads:
  - type network:
      - payload: DH0
        group: steady_1hx
        protocol: udp
",
        );

        assert_eq!(
            file.resolve(&[handler("DH0", 12)]),
            Err(SimConfigError::UnknownGroup {
                payload: "DH0".to_string(),
                group: "steady_1hx".to_string(),
            })
        );
    }

    #[test]
    fn a_repeated_name_is_an_error() {
        let groups = parse(
            "
simulated_payload_groups:
  - group: g
    packet_interval: 1 ms
    simulate: true
  - group: g
    packet_interval: 2 ms
    simulate: true
simulated_payloads:
  - type network:
      - payload: DH0
        group: g
        protocol: udp
",
        );
        assert_eq!(
            groups.resolve(&[handler("DH0", 1)]),
            Err(SimConfigError::Duplicate {
                what: "simulated payload group",
                name: "g".to_string()
            })
        );

        let payloads = parse(
            "
simulated_payloads:
  - type network:
      - payload: DH0
        packet_interval: 1 ms
        protocol: udp
        simulate: true
      - payload: DH0
        packet_interval: 2 ms
        protocol: udp
        simulate: true
",
        );
        assert_eq!(
            payloads.resolve(&[handler("DH0", 1)]),
            Err(SimConfigError::Duplicate {
                what: "simulated payload",
                name: "DH0".to_string()
            })
        );
    }

    #[test]
    fn a_device_handlers_packet_size_still_sizes_its_segments() {
        let file = parse(
            "
simulated_payloads:
  - type device-file:
      - payload: DEV
        packet_interval: continuous
        simulate: true
",
        );

        let mut dh = handler("DEV", 1);
        dh.endpoint = EndpointConfig::DeviceFile(DeviceFileConfig {
            path: "/dev/urandom".to_string(),
        });

        let resolved = file.resolve(&[dh]).unwrap();
        assert_eq!(resolved[0].segment_size, 1);
    }

    /// A payload on a raw socket is refused by the simulator, saying why,
    /// rather than run as one that looks simulated and is not.
    #[test]
    fn a_raw_payload_is_not_simulated() {
        let dh = DHConfig {
            endpoint: EndpointConfig::Network(crate::NetworkConfig {
                protocol: NetworkProtocol::Raw(
                    crate::IpProtocol::of(253).expect("a number"),
                ),
                address: "10.0.0.7".to_string(),
                port: 0,
            }),
            ..handler("sounder", 64)
        };
        let said = simulable(&dh).expect_err("nothing can simulate it");
        assert!(
            said.contains("raw socket") && said.contains("CAP_NET_RAW"),
            "{said}"
        );
    }

    /// A register-mapped INA226 is simulated as its part: its connects
    /// joins each thing it measures to a terminal in that measurement's
    /// unit, and it gives its shunt. Each way of getting that wrong is
    /// refused, saying what to write; a payload under a part tcs-sim has no
    /// model of is refused, told which it can simulate; and a payload that
    /// is not a chip gives no shunt.
    #[test]
    fn a_register_mapped_payload_is_simulated_as_its_part() {
        use crate::graph::PartOf;
        let monitor = |part: &str| DHConfig {
            part: Some(PartOf {
                manufacturer: "ti".to_string(),
                part: part.to_string(),
            }),
            endpoint: EndpointConfig::I2c(crate::I2cConfig {
                bus: "/dev/i2c-1".to_string(),
                address: 0x40,
                ten_bit: false,
                pec: false,
                setup: Vec::new(),
                reads: vec![crate::RegisterRead {
                    register: 2,
                    bytes: 2,
                }],
            }),
            ..handler("eps", 2)
        };
        let file = |part: &str, lines: &str| {
            parse(&format!(
                "world:\n  ambient_temp: \"283.15 K\"\n  physical:\n    \
                 components:\n      - type battery:\n          - component: \
                 battery\n            capacity: \"0.2 Ah\"\n            charge: \
                 \"0.6\"\n            empty: \"24 V\"\n            full: \
                 \"33.2 V\"\n            resistance: \"0.05 ohm\"\n      \
                 - type load:\n          - component: camera\n            \
                 current: \"2 A\"\n    connections:\n      - from: \
                 camera.current\n        to: battery.offered\n\
                 simulated_payloads:\n  - type i2c:\n      - manufacturer ti:\n\
                 \x20         - part {part}:\n              - payload: eps\n\
                 \x20               simulate: true\n\
                 \x20               packet_interval: 100 ms\n{lines}"
            ))
        };
        let line = |text: &str| format!("                {text}\n");
        let connects = line(
            "connects: { bus_voltage: battery.voltage, current: camera.current }",
        );
        let shunt = line("shunt: \"2 mohm\"");

        let resolved = file("ina226", &(connects.clone() + &shunt))
            .resolve(&[monitor("ina226")])
            .expect("it is simulated");
        assert_eq!(
            resolved[0].chip,
            Some(ChipSim {
                part: PartOf {
                    manufacturer: "ti".to_string(),
                    part: "ina226".to_string(),
                },
                shunt: Some(0.002),
            })
        );
        assert!(matches!(
            &resolved[0].attached,
            Some(Attached::Measures { at }) if at.len() == 2
        ));

        for (lines, words) in [
            (connects.clone(), "gives none: give its resistance"),
            (
                line("connects: battery.voltage") + &shunt,
                "measures bus_voltage and current: join each",
            ),
            (
                line("connects: { bus_voltage: battery.voltage }") + &shunt,
                "measures current, and connects joins it to nothing",
            ),
            (
                line(
                    "connects: { bus_voltage: battery.voltage, current: \
                     battery.voltage }",
                ) + &shunt,
                "which is in V",
            ),
            (
                line(
                    "connects: { bus_voltage: battery.voltage, power: \
                     camera.current }",
                ) + &shunt,
                "joins power, and the ina226 measures",
            ),
            (connects.clone() + &line("shunt: \"2 mV\""), "is in mV"),
        ] {
            let why = file("ina226", &lines)
                .resolve(&[monitor("ina226")])
                .expect_err(words)
                .to_string();
            assert!(why.contains(words), "{words:?} not in {why}");
        }

        let why = file("unk-1", &(connects.clone() + &shunt))
            .resolve(&[DHConfig {
                part: Some(PartOf {
                    manufacturer: "ti".to_string(),
                    part: "unk-1".to_string(),
                }),
                ..monitor("unk-1")
            }])
            .expect_err("no model")
            .to_string();
        assert!(why.contains("it can simulate ti ina226"), "{why}");

        let why = parse(
            "simulated_payloads:\n  - type network:\n      - payload: DH0\n\
             \x20       simulate: true\n        protocol: udp\n\
             \x20       packet_interval: 1 s\n\
             \x20       shunt: \"2 mohm\"\n",
        )
        .resolve(&[handler("DH0", 12)])
        .expect_err("not a chip")
        .to_string();
        assert!(why.contains("shunt is a current monitor's"), "{why}");
    }

    /// The physical model the attachment tests join to: two heaters warming
    /// one zone, as the thermostat example's does.
    const MODEL: &str = "ambient_temp: \"283.15 K\"
physical:
  components:
    - type heater:
        - component: heater_1
          power: \"60 W\"
          voltage: \"28 V\"
        - component: heater_2
          power: \"60 W\"
          voltage: \"28 V\"
    - type thermal_mass:
        - component: zone
          capacity: \"20 J/K\"
          time_constant: 50 s
  connections:
    - from: heater_1.heat
      to: zone.heat
    - from: heater_2.heat
      to: zone.heat
";

    /// A simulator file joined to [`MODEL`], with a sensor DH0, a heater
    /// DH1 and a heater DH2, each with what `sensor`, `heater` and `other`
    /// say of it.
    ///
    /// # Arguments
    ///
    /// * `sensor` - The sensor's settings, one per line.
    /// * `heater` - The first heater's.
    /// * `other`  - The second heater's.
    ///
    /// # Returns
    ///
    /// The file, parsed, with the model as its physical section.
    fn joined(sensor: &str, heater: &str, other: &str) -> SimConfigFile {
        let indent = |lines: &str| {
            lines
                .lines()
                .map(|line| format!("        {line}\n"))
                .collect::<String>()
        };
        let entry = |name: &str, lines: &str| {
            format!(
                "      - payload: {name}\n        simulate: true\n        \
                 protocol: udp\n        packet_interval: 100 ms\n{}",
                indent(lines)
            )
        };
        let mut file = parse(&format!(
            "simulated_payloads:\n  - type network:\n{}{}{}",
            entry("DH0", sensor),
            entry("DH1", heater),
            entry("DH2", other)
        ));
        file.world =
            Some(WorldSection::parse(MODEL).expect("the model parses"));
        file
    }

    /// The three handlers [`joined`] simulates.
    ///
    /// # Returns
    ///
    /// DH0, of two bytes, and DH1 and DH2, of one.
    fn handlers() -> [DHConfig; 3] {
        [handler("DH0", 2), handler("DH1", 1), handler("DH2", 1)]
    }

    /// What a well-joined file's simulated payloads are.
    const SENSOR: &str = "connects: zone.temperature";
    const HEATER_1: &str = "connects: heater_1.on";
    const HEATER_2: &str = "connects: heater_2.on";

    /// A payload joined straight to one of a zone's own heaters is refused
    /// while the zone states no power for that heater, told what to write,
    /// and is taken once it does.
    #[test]
    fn a_zones_own_heater_joined_needs_its_power() {
        let mut file = joined(SENSOR, "connects: zone.heater_1", HEATER_2);
        let err = file.physical().unwrap_err().to_string();
        assert!(
            err.contains("heater_1 is joined")
                && err.contains("heater_1_power: \"4 W\""),
            "{err}"
        );

        let powered = MODEL.replace(
            "time_constant: 50 s",
            "time_constant: 50 s\n          heater_1_power: \"4 W\"",
        );
        file.world =
            Some(WorldSection::parse(&powered).expect("the model parses"));
        let said = match file.physical() {
            Ok(_) => String::new(),
            Err(err) => err.to_string(),
        };
        assert!(!said.contains("heater_1_power"), "{said}");
    }

    /// A simulator file that still declares its masses itself is refused,
    /// told where they go now; one naming a model in a file of its own is
    /// refused, told to move it in; and one with its model in its world
    /// section reads it.
    #[test]
    fn the_model_is_the_worlds() {
        let dir = tempfile::tempdir().expect("a directory");
        let sim = dir.path().join("set-sim.yaml");
        tcsos::fs::write(
            &sim,
            "thermal_mass:\n  - name: basic\n    environment: \"1\"\n    \
             time_constant: 1 s\n",
        )
        .expect("written");
        let why = SimConfigFile::load(&sim).expect_err("moved").to_string();
        assert!(why.contains("world section"), "{why}");

        tcsos::fs::write(&sim, "physics: set-physics.yaml\n").expect("written");
        let why = SimConfigFile::load(&sim).expect_err("named").to_string();
        assert!(why.contains("set-physics.yaml"), "{why}");
        assert!(why.contains("components:"), "{why}");

        let inline: String =
            MODEL.lines().map(|line| format!("  {line}\n")).collect();
        tcsos::fs::write(&sim, format!("world:\n{inline}")).expect("written");
        let file = SimConfigFile::load(&sim).expect("it reads its model");
        let world = file.world.expect("a model");
        assert_eq!(world.physical.components.len(), 3);
        assert_eq!(world.ambient_temp.as_deref(), Some("283.15 K"));
    }

    /// What the editor offers a payload watching lines is what a file may
    /// join it to: a decision output and nothing else; any other payload
    /// may be joined to any terminal.
    #[test]
    fn a_payload_watching_lines_joins_only_decisions() {
        let heater =
            crate::node::physical::terminals_of("heater").expect("a type");
        let joins = |watches: bool| -> Vec<&str> {
            heater
                .iter()
                .filter(|t| may_join(watches, t))
                .map(|t| t.name)
                .collect()
        };
        assert_eq!(joins(true), ["heating"]);
        assert_eq!(joins(false), ["on", "heat", "current", "heating"]);
    }

    /// Which subdiagram's page each component is drawn on is read from the
    /// `tcs-cfge` section, by page; none is no page.
    #[test]
    fn the_physical_pages_are_read_from_the_tcs_cfge_section() {
        let file = parse(
            "tcs-cfge:\n  nodes:\n    - { node: zone, x: -160, y: 34 }\n  \
             pages:\n    thermostat-common: [zone, heater_1]\n",
        );
        let pages = file.tcs_cfge.expect("a tcs-cfge section").pages;
        assert_eq!(pages["thermostat-common"], ["zone", "heater_1"]);
        let file = parse("tcs-cfge:\n  nodes: []\n");
        assert!(file.tcs_cfge.expect("a tcs-cfge section").pages.is_empty());
    }

    /// Where the editor drew each physical component is read from the
    /// `tcs-cfge` section, a position for a component the world has not is
    /// kept, and a position that is not two whole numbers is refused, named.
    #[test]
    fn the_physical_positions_are_read_from_the_tcs_cfge_section() {
        let file = parse(
            "tcs-cfge:\n  nodes:\n    - { node: zone, x: -160, y: 34 }\n    \
             - { node: gone, x: -160, y: 98 }\n",
        );
        let placed = file.tcs_cfge.expect("a tcs-cfge section").nodes;
        assert_eq!(placed.len(), 2);
        assert_eq!(
            (placed[0].name.as_str(), placed[0].x, placed[0].y),
            ("zone", -160, 34)
        );
        assert!(parse("description: none\n").tcs_cfge.is_none());

        let why = SimConfigFile::parse(
            "tcs-cfge:\n  nodes:\n    - { node: zone, x: left, y: 34 }\n",
            ConfigFormat::Yaml,
        )
        .expect_err("not a number")
        .to_string();
        assert!(why.contains("zone") && why.contains("left"), "{why}");
        let why = SimConfigFile::parse(
            "tcs-cfge:\n  places: []\n",
            ConfigFormat::Yaml,
        )
        .expect_err("not a key the section has")
        .to_string();
        assert!(why.contains("places"), "{why}");
    }

    /// The gateway section reads a bit error rate and a seed, blank is
    /// unstated, and a rate that is no probability is refused as the file
    /// is read.
    #[test]
    fn the_gateway_section_reads_a_bit_error_rate_from_nought_to_one() {
        let file = parse("gateway:\n  bit_error_rate: 1e-6\n  seed: 42\n");
        assert_eq!(
            file.gateway,
            Some(SimGateway {
                bit_error_rate: Some(1e-6),
                seed: Some(GatewaySeed::Given(42)),
            })
        );
        let random =
            parse("gateway:\n  bit_error_rate: 1e-6\n  seed: random\n");
        assert_eq!(
            random.gateway.and_then(|g| g.seed),
            Some(GatewaySeed::Random)
        );
        let why = SimConfigFile::parse(
            "gateway:\n  bit_error_rate: 1e-6\n  seed: lucky\n",
            ConfigFormat::Yaml,
        )
        .expect_err("neither a number nor random")
        .to_string();
        assert!(why.contains("lucky") && why.contains("random"), "{why}");
        let blank = parse("gateway:\n  bit_error_rate:\n  seed:\n");
        assert_eq!(blank.gateway, Some(SimGateway::default()));
        assert!(parse("description: none\n").gateway.is_none());
        for bad in ["1.5", "-1e-6", "lots"] {
            let why = SimConfigFile::parse(
                &format!("gateway:\n  bit_error_rate: {bad}\n"),
                ConfigFormat::Yaml,
            )
            .expect_err("not a probability")
            .to_string();
            assert!(
                why.contains("not a probability") || why.contains(bad),
                "{why}"
            );
        }
        let why = SimConfigFile::parse(
            "gateway:\n  error_rate: 1e-6\n",
            ConfigFormat::Yaml,
        )
        .expect_err("not a key the section has")
        .to_string();
        assert!(why.contains("error_rate"), "{why}");
    }

    /// A sensor joined to an output reports it, in its unit, and a heater
    /// joined to an input drives it.
    #[test]
    fn a_simulated_payload_reports_an_output_or_drives_an_input() {
        let file = joined(SENSOR, HEATER_1, HEATER_2);
        let resolved = file.resolve(&handlers()).unwrap();
        assert_eq!(
            resolved[0].attached,
            Some(Attached::Reports {
                at: At::parse("t", "zone.temperature").unwrap(),
                unit: crate::unit::Unit::Kelvin,
                offset: 0.0,
                sensor: SensorErrors::default(),
            })
        );
        assert_eq!(
            resolved[1].attached,
            Some(Attached::Drives {
                at: At::parse("t", "heater_1.on").unwrap(),
                kind: Kind::Decision,
            })
        );
        assert!(file.physical().unwrap().is_some());
    }

    /// A GPIO payload watching lines is pulled to a decision for each line,
    /// one terminal a line; a count that is not the lines', or a list of
    /// terminals on anything else, is refused, and one terminal on one line
    /// is a pull too.
    #[test]
    fn gpio_lines_are_pulled_one_terminal_a_line() {
        let at = |said: &str| At::parse("connects", said).expect("a terminal");
        let gpio = |lines: Vec<u32>| {
            EndpointConfig::Gpio(crate::GpioConfig {
                kind: crate::node::payload::gpio::Kind::In,
                path: "/dev/gpiochip1".to_string(),
                inputs: lines,
                outputs: Vec::new(),
                bias: crate::Bias::None,
                debounce: None,
                state_interval: Some(Duration::from_secs(1)),
                sim_address: None,
            })
        };
        let two = Attached::Pulls {
            at: vec![at("heater_1.heating"), at("heater_2.heating")],
        };
        assert!(matches!(
            lined("p", Some(two.clone()), &gpio(vec![2, 3])),
            Ok(Some(Attached::Pulls { at })) if at.len() == 2
        ));
        let why = lined("p", Some(two.clone()), &gpio(vec![2]))
            .expect_err("two terminals and one line");
        assert!(why.to_string().contains("2 terminals"), "{why}");
        let why = lined(
            "p",
            Some(two),
            &EndpointConfig::Network(crate::NetworkConfig {
                protocol: crate::NetworkProtocol::Udp,
                address: "127.0.0.1".to_string(),
                port: 5204,
            }),
        )
        .expect_err("a list off a GPIO payload");
        assert!(why.to_string().contains("only a GPIO payload"), "{why}");
        let one = Attached::Signals {
            at: at("heater_1.heating"),
        };
        assert!(matches!(
            lined("p", Some(one), &gpio(vec![2])),
            Ok(Some(Attached::Pulls { at })) if at.len() == 1
        ));
    }

    /// A connection that names nothing, or a terminal no simulated payload can
    /// be joined to, is refused, saying which.
    #[test]
    fn a_wrong_connects_is_refused() {
        for (sensor, said) in [
            ("connects: zone", "joined by a dot"),
            ("connects: zone.colour", "no terminal \"colour\""),
            ("connects: room.temperature", "no component \"room\""),
            ("connects: zone.heat", "which a connection joins too"),
            ("noise: \"0.1 K\"", "connects to none"),
        ] {
            let err = joined(sensor, HEATER_1, HEATER_2)
                .resolve(&handlers())
                .unwrap_err()
                .to_string();
            assert!(err.contains(said), "{said:?} not in: {err}");
        }

        // And one with no model to be in.
        let mut file = joined(SENSOR, HEATER_1, HEATER_2);
        file.world = None;
        let err = file.resolve(&handlers()).unwrap_err().to_string();
        assert!(err.contains("has no physical model"), "{err}");
    }

    /// A simulated payload drives an engine's throttle, a value, and another
    /// reports a body's contact, a decision, which takes no sensor's errors.
    #[test]
    fn a_simulated_payload_drives_a_value_and_signals_a_decision() {
        let mut file = joined(
            "connects: lander.contact",
            "connects: engine.throttle",
            "connects: lander.altitude",
        );
        file.world = Some(
            WorldSection::parse(
                "physical:
  components:
    - type body:
        - component: lander
          altitude: \"500 m\"
          gravity: \"1.62 m/s2\"
          mass: \"1500 kg\"
          velocity: \"-20 m/s\"
    - type engine:
        - component: engine
          fuel: \"800 kg\"
          isp: 311 s
          thrust: \"16000 N\"
  connections:
    - { from: engine.force, to: lander.force }
    - { from: engine.flow, to: lander.flow }
",
            )
            .expect("the model parses"),
        );
        let resolved = file.resolve(&handlers()).expect("it resolves");
        assert_eq!(
            resolved[0].attached,
            Some(Attached::Signals {
                at: At::parse("t", "lander.contact").unwrap(),
            })
        );
        assert_eq!(
            resolved[1].attached,
            Some(Attached::Drives {
                at: At::parse("t", "engine.throttle").unwrap(),
                kind: Kind::Value(crate::unit::Unit::Ratio),
            })
        );

        file.simulated_payloads[0].settings.noise = Some("0.1 m".to_string());
        let err = file.resolve(&handlers()).unwrap_err().to_string();
        assert!(err.contains("is a decision"), "{err}");
    }

    /// What the old settings said is refused, told what says it now.
    #[test]
    fn the_old_settings_are_told_what_they_are_now() {
        for old in ["reads: basic", "heats: basic", "rate: \"3.0\""] {
            let err = joined(&format!("{SENSOR}\n{old}"), HEATER_1, HEATER_2)
                .resolve(&handlers())
                .unwrap_err()
                .to_string();
            assert!(err.contains("connects: zone.temperature"), "{err}");
        }
    }

    /// An input driven twice, or driven and connected too, or a heater's
    /// on joined to nothing, or a component nothing is joined to, is
    /// refused at its component.
    #[test]
    fn inputs_are_driven_once_and_components_are_joined() {
        let err = joined(SENSOR, HEATER_1, HEATER_1).physical().unwrap_err();
        assert!(err.to_string().contains("both drive heater_1.on"), "{err}");
        assert_eq!(err.about(), About::PhysicalComponent("heater_1".into()));

        let err = joined(SENSOR, HEATER_1, "").physical().unwrap_err();
        assert!(err.to_string().contains("heater_2.on is joined"), "{err}");

        let mut file = joined(SENSOR, HEATER_1, HEATER_2);
        let model = file.world.as_mut().expect("a model");
        model.physical.components.push(
            crate::node::physical::Component::ThermalMass(
                crate::node::physical::thermal_mass::ThermalMass {
                    name: "spare".to_string(),
                    moved_environment: None,
                    time_constant: "50 s".to_string(),
                    capacity: "20 J/K".to_string(),
                    swing: None,
                    period: None,
                    wander: None,
                    wander_time: None,
                    start: None,
                    heater_1_power: None,
                    heater_2_power: None,
                },
            ),
        );
        let err = file.physical().unwrap_err().to_string();
        assert!(err.contains("\"spare\": nothing is joined"), "{err}");
    }

    /// The tcs-sim section may name the thermostat tcs-sim simulates.
    #[test]
    fn the_tcs_sim_section_names_a_thermostat() {
        let file = parse(
            "tcs-sim:
  ready: \"127.0.0.1:7999\"
  thermostat: thermostat
",
        );
        assert_eq!(
            file.tcs_sim.map(|t| t.thermostats),
            Some(vec!["thermostat".to_string()])
        );
    }

    /// It may name several, separated by commas; and none is none.
    #[test]
    fn the_tcs_sim_section_names_several_thermostats() {
        let file = parse(
            "tcs-sim:
  ready: \"127.0.0.1:7999\"
  thermostat: \"fore, aft\"
",
        );
        assert_eq!(
            file.tcs_sim.map(|t| t.thermostats),
            Some(vec!["fore".to_string(), "aft".to_string()])
        );
        let file = parse("tcs-sim:\n  ready: \"127.0.0.1:7999\"\n");
        assert_eq!(file.tcs_sim.map(|t| t.thermostats), Some(Vec::new()));
    }

    /// A blank name between commas, or one named twice, is refused.
    #[test]
    fn a_blank_or_repeated_thermostat_is_refused() {
        for (names, why) in
            [("fore,,aft", "blank name"), ("fore,fore", "named twice")]
        {
            let text = format!(
                "tcs-sim:\n  ready: \"127.0.0.1:7999\"\n  thermostat: \
                 \"{names}\"\n"
            );
            let err = read_as(crate::ConfigFormat::Yaml, &text)
                .expect_err("refused")
                .to_string();
            assert!(err.contains(why), "{err}");
        }
    }

    /// A sensor's errors and offset resolve in its terminal's unit.
    #[test]
    fn errors_resolve_in_the_terminals_unit() {
        let file = joined(
            "connects: zone.temperature\noffset: \"-0.3 K\"\n\
             noise: \"0.05 K\"\naccuracy: \"0.5 K\"\ndrift: \"0.1 K\"\n\
             drift_time: 10 min\nlag: 3 s",
            HEATER_1,
            HEATER_2,
        );
        let resolved = file.resolve(&handlers()).unwrap();
        assert_eq!(
            resolved[0].attached,
            Some(Attached::Reports {
                at: At::parse("t", "zone.temperature").unwrap(),
                unit: crate::unit::Unit::Kelvin,
                offset: -0.3,
                sensor: SensorErrors {
                    noise: 0.05,
                    accuracy: 0.5,
                    drift: Wander {
                        size: 0.1,
                        time: Duration::from_secs(600),
                    },
                    lag: Duration::from_secs(3),
                },
            })
        );
    }

    /// A sensor's error on a heater, an error in another unit, a size
    /// without its time constant or the other way round, and a negative
    /// size are refused.
    #[test]
    fn misplaced_errors_are_refused() {
        for (sensor, heater, said) in [
            (
                SENSOR,
                "connects: heater_1.on\nnoise: \"1 K\"",
                "this one drives heater_1.on",
            ),
            (
                "connects: zone.temperature\nnoise: \"0.1 V\"",
                HEATER_1,
                "is in V, and noise is in K",
            ),
            (
                "connects: zone.temperature\nnoise: \"0.1\"",
                HEATER_1,
                "has no unit",
            ),
            (
                "connects: zone.temperature\ndrift: \"0.1 K\"",
                HEATER_1,
                "drift_time is not set",
            ),
            (
                "connects: zone.temperature\ndrift_time: 1 s",
                HEATER_1,
                "drift is not set",
            ),
            (
                "connects: zone.temperature\nnoise: \"-1 K\"",
                HEATER_1,
                "less than nought",
            ),
            (
                "connects: zone.temperature\nlag: 0 s",
                HEATER_1,
                "no interval at all",
            ),
        ] {
            let err = joined(sensor, heater, HEATER_2)
                .resolve(&handlers())
                .unwrap_err()
                .to_string();
            assert!(err.contains(said), "{said:?} not in: {err}");
        }
    }
}

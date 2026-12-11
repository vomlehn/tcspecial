//! Computation aboard: what a compute node runs.
//!
//! A compute node takes what arrives, works something out, may remember
//! something between arrivals, and hands on a result. The three in the
//! thermostat are the shape of it: one converts a sensor's raw counts to
//! kelvin, one averages three of those, and one compares the average against a
//! setpoint and decides whether the heaters should be on.
//!
//! # What a value looks like on a link
//!
//! Decimal text. A reading leaves `to_kelvin` as `293.15` and arrives at the
//! mean as the same five characters.
//!
//! This is a choice and the alternatives are real -- eight bytes of IEEE
//! double would be smaller and quicker -- so the reasons are worth writing
//! down, in the order this project ranks things.
//!
//! *Reliability.* Text has no endianness to get wrong between a vehicle and a
//! ground station, and no alignment. A value that is not a number is
//! detectable: `29x.15` fails to parse and is reported, where four bytes
//! misread as a float are a plausible temperature nobody questions.
//!
//! *Ease of use.* The telemetry log holds what happened in a form a person can
//! read without a decoder, which is what somebody reconstructing a control
//! loop at three in the morning actually has. A number in a log is worth more
//! than a byte saved on a link.
//!
//! The cost is a few bytes per reading and a parse per arrival, which for a
//! control loop running every three seconds is nothing worth having the other
//! properties for.
//!
//! # What a function may assume
//!
//! Nothing about order, and nothing about completeness. Arrivals come as the
//! devices produce them, so a function over several inputs is handed one at a
//! time and says for itself when it has enough -- which is why [`Function`]
//! hands back an `Option` rather than a value. A vote over three sensors emits
//! once all three have arrived and not before, so a reading is never averaged
//! against a stale one from the pass before.

// Several readings sent to the ground as one datum: a port of its own, not
// a `Function`, since it sends at the end of a pass.
pub mod consolidator;
// Linux alone: it runs a program with pipes, which a page cannot.
#[cfg(target_os = "linux")]
pub mod process;
pub mod rectangular_wave;
pub mod thermostat;
pub mod to_kelvin;
pub mod to_value;
pub mod vote;

use crate::runtime::node_state::Abandon;
use tcsprotocol::graph::Node;
use tcsprotocol::node::vehicle::compute::{self, Computation};
use tcsprotocol::unit::Unit;

/// The most a computation hands on at once.
///
/// A built-in's result is a value -- four bytes, see
/// `tcsprotocol::node::vehicle::compute::VALUE_BYTES` -- or a decision of
/// at most eight; a program's may be a structure, at most sixteen fields of at
/// most eight bytes each, which is this.
pub const OUT_BYTES: usize = 128;

/// What a computation hands on: a few bytes, held in place.
///
/// Not a `Vec`, so that working something out allocates nothing once the
/// vehicle is running: a result is made, copied into the node's queue and
/// taken out of it without anything being made on the way.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Out {
    bytes: [u8; OUT_BYTES],
    len: usize,
}

impl Out {
    /// Makes a value, as every computation's result over values is: see
    /// `tcsprotocol::node::vehicle::compute::as_value`.
    ///
    /// # Arguments
    ///
    /// * `number` - The number to carry.
    /// * `unit`   - What it is a number of.
    ///
    /// # Returns
    ///
    /// The value, in the form it takes on a link.
    ///
    /// # Errors
    ///
    /// A message saying so if `number` is outside the range a value in
    /// `unit` can carry.
    pub fn value(number: f64, unit: Unit) -> Result<Out, String> {
        let value = value_bytes(number, unit)?;
        let mut bytes = [0u8; OUT_BYTES];
        bytes[..value.len()].copy_from_slice(&value);
        Ok(Out {
            bytes,
            len: value.len(),
        })
    }

    /// These bytes, a datum of a computation's type: a structure is at
    /// most sixteen fields of at most eight bytes each.
    ///
    /// # Arguments
    ///
    /// * `data` - The datum, at most [`OUT_BYTES`].
    ///
    /// # Returns
    ///
    /// The datum.
    pub fn of_bytes(data: &[u8]) -> Out {
        let mut bytes = [0u8; OUT_BYTES];
        bytes[..data.len()].copy_from_slice(data);
        Out {
            bytes,
            len: data.len(),
        }
    }

    /// One byte.
    pub const fn byte(byte: u8) -> Out {
        let mut bytes = [0u8; OUT_BYTES];
        bytes[0] = byte;
        Out { bytes, len: 1 }
    }

    /// A decision, as the type a computation sends it as: 1 when asserted
    /// and 0 when not, a `boolean` as one byte and a whole number as wide as
    /// its type, most significant byte first.
    ///
    /// # Arguments
    ///
    /// * `asserted` - The decision.
    /// * `sends`    - The type it is sent as.
    ///
    /// # Returns
    ///
    /// The decision, in the form it takes on a link.
    pub fn decision(
        asserted: bool,
        sends: tcsprotocol::link_type::Basic,
    ) -> Out {
        let width = sends.width().unwrap_or(1);
        let mut bytes = [0u8; OUT_BYTES];
        bytes[width - 1] = u8::from(asserted);
        Out { bytes, len: width }
    }
}

impl std::ops::Deref for Out {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        &self.bytes[..self.len]
    }
}

impl std::fmt::Debug for Out {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Out({:?})", &**self)
    }
}

impl PartialEq<[u8]> for Out {
    fn eq(&self, other: &[u8]) -> bool {
        **self == *other
    }
}

impl PartialEq<Vec<u8>> for Out {
    fn eq(&self, other: &Vec<u8>) -> bool {
        **self == **other
    }
}

/// Something a compute node runs.
///
/// Given what arrived and told which input it arrived at; hands back what to
/// send on, if anything is ready to send.
pub trait Function: Send {
    /// Takes one arrival.
    ///
    /// # Arguments
    ///
    /// * `input` - The input it arrived at, by name, or `None` where the
    ///             node's link names none.
    /// * `data`  - What arrived.
    ///
    /// # Returns
    ///
    /// What to send on, or `None`, meaning "nothing to send yet", which is
    /// the ordinary answer from a function waiting for the rest of its
    /// inputs, and from one that decided nothing needs to change.
    ///
    /// # Errors
    ///
    /// A message saying why `data` is a datum the function cannot use,
    /// which is reported rather than guessed at.
    fn give(
        &mut self,
        input: Option<&str>,
        data: &[u8],
    ) -> Result<Option<Out>, String>;

    /// Sets one of this function's parameters, as a command from the ground
    /// does.
    ///
    /// A setpoint arrives this way, and the value is text as everything on a
    /// link is. Most functions take none: a vote has nothing to set, and a
    /// conversion's scale is a property of the part rather than something the
    /// ground changes -- so the default refuses, naming the function, and a
    /// function that does take settings says which.
    ///
    /// What a command may set is in the configuration as a binding, and the
    /// checking refuses one naming an attribute its node will not accept. This
    /// is where that promise is kept: an attribute no function accepts is
    /// refused here however it was reached.
    ///
    /// # Arguments
    ///
    /// * `attribute` - The parameter's name.
    /// * `_value`    - Its new value, as text.
    ///
    /// # Returns
    ///
    /// Nothing, once the parameter is set.
    ///
    /// # Errors
    ///
    /// A message naming the function and `attribute` if the function has
    /// no such parameter, or saying why `_value` is not one it can take.
    fn set(&mut self, attribute: &str, _value: &[u8]) -> Result<(), String> {
        Err(format!(
            "{} has nothing called \"{attribute}\" to set, and takes no \
             settings from the ground at all",
            self.name()
        ))
    }

    /// What an actuator this function drives should be held at, where it
    /// drives one.
    ///
    /// Asked on every arrival that produced nothing new, and sent again to
    /// the actuators alone: see [`crate::runtime::fabric::Fabric::deliver_on`].
    /// A thermostat answers with the decision it last made, because a relay
    /// is held at what it was last told and a decision that went missing on
    /// the way to it would otherwise stand for ever -- the vehicle believing
    /// it had switched the heaters off, the mass climbing, and the decision
    /// that would correct it being the one the vehicle thinks it has already
    /// sent.
    ///
    /// `None` is every other function, and means what it says: there is
    /// nothing an actuator should be held at between results. A conversion
    /// and a vote answer that way because what they produce is a measurement
    /// -- a reading nobody took is not a reading, where a decision nobody has
    /// changed is still the decision.
    fn held(&self) -> Option<Out> {
        None
    }

    /// Names this function, for a complaint to name.
    ///
    /// # Returns
    ///
    /// The function's name.
    fn name(&self) -> &'static str;
}

/// Builds the function a node's configuration asks for.
///
/// # Arguments
///
/// * `node`    - The compute node, whose attributes say which function.
/// * `inputs`  - What the routing found bound to this node, which a function
///               over several of them needs: a vote cannot know it is
///               waiting for three until something tells it how many links
///               arrive.
/// * `unit`    - What the values arriving at it are in, for a computation
///               that reads values: see `tcsprotocol::graph::units`.
/// * `abandon` - The node's own wakeup, which a `process` gives up its wait
///               for an answer on when the node is disabled.
///
/// # Returns
///
/// The function, a `process`'s program already started.
///
/// # Errors
///
/// A message naming the node if its attributes are wrong, a vote's
/// declared inputs are not the ones bound to it, a computation that reads
/// values has none arriving in one unit, or a `process`'s program cannot be
/// started.
pub fn make(
    node: &Node,
    inputs: &[&str],
    unit: Option<Unit>,
    abandon: &Abandon,
) -> Result<Box<dyn Function>, String> {
    // What the node says, by the rules the ground tool checks it against: see
    // tcsprotocol::node::vehicle::compute. Every complaint from there
    // already names the node and the computation.
    let what = compute::params_of(&node.name, &node.attributes)?;

    // What a vote, a thermostat or a program reads is values in one unit,
    // which `Graph::check` has held the configuration to. Asked again here
    // because what is built decodes every arrival by it.
    let reads = || {
        unit.ok_or_else(|| {
            format!(
                "\"{}\" ({}) reads values, and nothing sends it values in \
                 one unit",
                node.name,
                what.function()
            )
        })
    };

    match &what {
        Computation::ToKelvin(params) | Computation::ToValue(params) => {
            Ok(Box::new(to_value::ToValue::of(*params, what.function())))
        }
        Computation::Vote(params) => {
            // The declared inputs and the bound ones are checked against each
            // other by `Graph::check`, so a vote that reaches here is one
            // whose links are the inputs it says. Checked again all the same,
            // because what this builds is the thing that waits for the first
            // reading from each: a vote waiting on an input nothing delivers
            // would never produce anything, and nothing in the telemetry
            // would say why.
            let mut bound: Vec<&str> = inputs.to_vec();
            let mut declared: Vec<&str> =
                params.inputs.iter().map(String::as_str).collect();
            bound.sort();
            declared.sort();
            if bound != declared {
                return Err(format!(
                    "\"{}\" (vote) is over {declared:?} and the links bind \
                     {bound:?}",
                    node.name
                ));
            }

            Ok(Box::new(vote::Vote::of(params.clone(), reads()?)))
        }
        // Not a function: a port of its own, which `runtime::system::open`
        // makes from the routing's layout of its datum. Reached only by a
        // caller that skipped that, which is refused rather than built as
        // something it is not.
        Computation::Consolidator(_) => Err(format!(
            "\"{}\" (consolidator) is a port of its own, made with its \
             datum's layout: see node::vehicle::compute::consolidator",
            node.name
        )),
        // Not a function either: a port of its own, read by the clock, which
        // `runtime::system::open` makes. Refused here for the same reason.
        Computation::RectangularWave(_) => Err(format!(
            "\"{}\" (rectangular_wave) is a port of its own, read by the \
             clock: see runtime::port::RectangularWavePort",
            node.name
        )),
        Computation::Thermostat(params) => {
            Ok(Box::new(thermostat::Thermostat::of(*params, reads()?)))
        }
        // Started here, as the configuration is loaded: a program that
        // cannot be executed is a fault found on the ground rather than three
        // days into a mission. See node::vehicle::compute::process.
        #[cfg(target_os = "linux")]
        Computation::Process(params) => {
            // The node's own wakeup, so that disabling the node gives up the
            // wait for an answer rather than waiting out a deadline that may
            // be seconds long.
            let mut program = process::Process::of(params.clone())
                .abandoned_for(abandon.clone());
            program
                .start()
                .map_err(|why| format!("\"{}\" (process): {why}", node.name))?;
            Ok(Box::new(program))
        }
        #[cfg(not(target_os = "linux"))]
        Computation::Process(_) => {
            let _ = abandon;
            Err(format!(
                "\"{}\" (process): a process computation runs a program of \
                 its own, which a web page cannot",
                node.name
            ))
        }
    }
}

// The form a value takes on a link is `tcsprotocol`'s, with the range it
// can carry: it is one fact the vehicle writes and the ground reads back, and
// the range is also a rule about what a configuration may say, which
// `tcs-verify` checks on a desk. Named here because every computation in this
// tree calls these by their short names, and because this is where a reader of
// the arithmetic looks for them.
pub(crate) use tcsprotocol::node::vehicle::compute::{from_value, value_bytes};
// What the vehicle no longer makes as it runs -- a value as a `Vec` -- and the
// tests still compare against.
#[cfg(test)]
pub(crate) use tcsprotocol::node::vehicle::compute::as_value;

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    /// The thermostat, end to end, from counts to a heater decision.
    ///
    /// The three built-ins joined as the shipped example joins them, because
    /// each of them being right is not the same as the three of them agreeing:
    /// the vote has to accept what to_kelvin produces, and the thermostat has
    /// to accept what the vote produces. A representation change in one of
    /// them would pass that one's own tests and fail here.
    #[test]
    fn the_thermostat_runs_from_counts_to_a_decision() {
        let sensor = |scale: f64, offset: f64| {
            to_value::ToValue::of(
                tcsprotocol::node::vehicle::compute::ToValueParams {
                    format: tcsprotocol::node::vehicle::compute::Format::I16Be,
                    scale,
                    offset,
                    unit: tcsprotocol::unit::Unit::Kelvin,
                },
                "to_kelvin",
            )
        };

        use tcsprotocol::node::vehicle::compute::{Algorithm, VoteParams};

        // Three sensors of one make, for simplicity: a sixteenth of a degree
        // a count, above freezing.
        let mut converters = [
            sensor(0.0625, 273.15),
            sensor(0.0625, 273.15),
            sensor(0.0625, 273.15),
        ];
        let mut voted = vote::Vote::of(
            VoteParams {
                inputs: vec![
                    "in0".to_string(),
                    "in1".to_string(),
                    "in2".to_string(),
                ],
                algorithm: Algorithm::Median,
                age: None,
            },
            tcsprotocol::unit::Unit::Kelvin,
        );

        let mut thermostat = thermostat::Thermostat::of(
            tcsprotocol::node::vehicle::compute::ThermostatParams {
                setpoint: 293.15,
                half_band: 2.0,
                sends: tcsprotocol::link_type::Basic::U8,
            },
            tcsprotocol::unit::Unit::Kelvin,
        );

        /// Runs one pass: three readings in, a decision out if there is one.
        ///
        /// # Arguments
        ///
        /// * `converters` - The three sensors' conversions.
        /// * `voted`      - The vote over them.
        /// * `thermostat` - The thermostat the vote feeds.
        /// * `counts`     - The three sensors' raw counts.
        ///
        /// # Returns
        ///
        /// The thermostat's decision, or `None` if it made none.
        fn pass(
            converters: &mut [to_value::ToValue; 3],
            voted: &mut vote::Vote,
            thermostat: &mut thermostat::Thermostat,
            counts: [i16; 3],
        ) -> Option<Out> {
            let mut averaged = None;
            for (n, count) in counts.iter().enumerate() {
                let kelvin = converters[n]
                    .give(None, &count.to_be_bytes())
                    .expect("a conversion")
                    .expect("a value");
                let input = ["in0", "in1", "in2"][n];
                if let Some(out) =
                    voted.give(Some(input), &kelvin).expect("the mean")
                {
                    averaged = Some(out);
                }
            }
            let averaged = averaged.expect("three readings make a mean");
            thermostat.give(None, &averaged).expect("a decision")
        }

        // A cold zone: 280 counts is about 290.6 K, more than two under.
        let decision = pass(
            &mut converters,
            &mut voted,
            &mut thermostat,
            [280, 280, 280],
        );
        assert_eq!(
            decision,
            Some(Out::byte(1)),
            "a cold zone should assert the heater lines"
        );

        // Warming through the band: nothing to say.
        let decision = pass(
            &mut converters,
            &mut voted,
            &mut thermostat,
            [320, 320, 320],
        );
        assert_eq!(decision, None, "inside the band nothing should change");

        // Over the top: the heaters go off, once.
        let decision = pass(
            &mut converters,
            &mut voted,
            &mut thermostat,
            [360, 360, 360],
        );
        assert_eq!(decision, Some(Out::byte(0)));
        let decision = pass(
            &mut converters,
            &mut voted,
            &mut thermostat,
            [365, 365, 365],
        );
        assert_eq!(decision, None, "the same decision should not be repeated");

        // And the ground asks for a warmer zone, which the next pass acts on.
        thermostat.set_setpoint(300.0);
        let decision = pass(
            &mut converters,
            &mut voted,
            &mut thermostat,
            [365, 365, 365],
        );
        assert_eq!(
            decision,
            Some(Out::byte(1)),
            "a higher setpoint should call for the heaters again"
        );
    }

    /// Three different sensors averaged give one temperature.
    ///
    /// The example's actual arrangement: two parts of one make and a third of
    /// another, each with its own conversion, averaged into one number.
    #[test]
    fn three_unlike_sensors_average_to_one_temperature() {
        use tcsprotocol::node::vehicle::compute::{
            Algorithm, Format, ToValueParams, VoteParams,
        };

        let part = |format: Format, scale: f64| {
            to_value::ToValue::of(
                ToValueParams {
                    format,
                    scale,
                    offset: 273.15,
                    unit: tcsprotocol::unit::Unit::Kelvin,
                },
                "to_kelvin",
            )
        };
        let mut fore = part(Format::I16Be, 0.0625);
        let mut aft = part(Format::I16Be, 0.0625);
        // A different part: three bytes, and a different scale.
        let mut bay = part(Format::U24Be, 0.001);

        let mut voted = vote::Vote::of(
            VoteParams {
                inputs: vec![
                    "in0".to_string(),
                    "in1".to_string(),
                    "in2".to_string(),
                ],
                algorithm: Algorithm::Median,
                age: None,
            },
            tcsprotocol::unit::Unit::Kelvin,
        );

        // All three sitting at 20 above freezing, in their own units.
        let a = fore.give(None, &320i16.to_be_bytes()).unwrap().unwrap();
        let b = aft.give(None, &320i16.to_be_bytes()).unwrap().unwrap();
        let c = bay.give(None, &[0x00, 0x4e, 0x20]).unwrap().unwrap();

        // One reading is no majority; two are, and three are again.
        assert_eq!(voted.give(Some("in0"), &a).unwrap(), None);
        assert!(voted.give(Some("in1"), &b).unwrap().is_some());
        let out = voted.give(Some("in2"), &c).unwrap().expect("a vote");

        let averaged =
            from_value(&out, tcsprotocol::unit::Unit::Kelvin, "the mean")
                .unwrap();
        assert!(
            (averaged - 293.15).abs() < 0.01,
            "three sensors at one temperature averaged to {averaged}"
        );
    }

    /// A node that names no function is refused, and told what there is.
    #[test]
    fn a_compute_node_must_say_what_it_computes() {
        let node = Node {
            name: "mystery".to_string(),
            node_type: "compute".to_string(),
            group: None,
            attributes: BTreeMap::new(),
        };
        let said = match make(&node, &[], None, &Abandon::nothing()) {
            Err(said) => said,
            Ok(f) => panic!("a node with no function became {}", f.name()),
        };
        assert!(said.contains("mystery"), "{said}");
        assert!(
            said.contains("to_kelvin"),
            "it should say what there is: {said}"
        );
    }

    /// A function nobody has written is refused by name.
    #[test]
    fn an_unknown_function_is_refused() {
        let mut attributes = BTreeMap::new();
        attributes
            .insert("function".to_string(), tcsprotocol::Scalar::of("sorcery"));
        let node = Node {
            name: "n".to_string(),
            node_type: "compute".to_string(),
            group: None,
            attributes,
        };
        let said = match make(&node, &[], None, &Abandon::nothing()) {
            Err(said) => said,
            Ok(f) => panic!("sorcery became {}", f.name()),
        };
        assert!(said.contains("sorcery"), "{said}");
        assert!(said.contains("built-in"), "{said}");
    }

    /// A node whose computation is wrong is refused by the one set of rules.
    ///
    /// Which is in `tcsprotocol::node::vehicle::compute` now, so the ground
    /// tool applies it too: what this holds is that `make` goes through those
    /// rules rather than having a second set of its own.
    #[test]
    fn a_parameter_with_no_sensible_default_is_required() {
        let mut attributes = BTreeMap::new();
        attributes.insert(
            "function".to_string(),
            tcsprotocol::Scalar::of("to_kelvin"),
        );
        attributes
            .insert("format".to_string(), tcsprotocol::Scalar::of("i16_be"));
        attributes
            .insert("offset".to_string(), tcsprotocol::Scalar::of("273.15"));
        let node = Node {
            name: "k_1".to_string(),
            node_type: "compute".to_string(),
            group: None,
            attributes,
        };

        let said = match make(&node, &[], None, &Abandon::nothing()) {
            Err(said) => said,
            Ok(f) => panic!("a conversion with no scale became {}", f.name()),
        };
        assert!(said.contains("k_1") && said.contains("scale"), "{said}");
    }
}

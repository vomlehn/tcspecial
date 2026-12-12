//! A slider: a control a person slides by hand in tcs-sim's window, giving
//! a value between its `min` and its `max` at `world-out`, for a simulated
//! sensor to read, as a panel's slide potentiometer gives its ADC a
//! reading. Nothing in the model or the vehicle moves it, and it takes no
//! input: the voltage across a real one, which nobody simulates, is taken
//! to be steady. See "Controls and displays" in `docs/tcs-sim-design.rst`.
//! The arithmetic is tcs-sim's `physical::slider`.
//!
//! It moves in steps, which tcs-sim's window counts its position in: of
//! its `step` where it states one, which the range must be a whole number
//! of; otherwise one for each whole number from `min` to `max`, as many as
//! [`MOST_STEPS`], and [`FLOAT_STEPS`] across the range for a float. It
//! lies as its `orientation` says, `horizontal` or `vertical`.

use serde::{Deserialize, Serialize};

use super::terminal::{self, Kind, Side, Terminal};
use super::typed;
use crate::link_type::Basic;
use crate::sim_config::blank_is_unstated;

/// Where `world-out` is among its terminals.
pub const OUT: usize = 0;

/// How many steps a float's range is in: fine enough to set by eye, coarse
/// enough that the wheel and the arrow keys move it visibly.
pub const FLOAT_STEPS: u32 = 100;

/// The most steps a whole number's range is in: past it, a step is more
/// than one. As many as fit a position in 32 bits.
pub const MOST_STEPS: u32 = u32::MAX;

/// Its terminals, for its type alone: their kind is the one its
/// components state, [`Kind::Stated`]; a component's are [`terminals`].
pub const TERMINALS: &[Terminal] = &just(Kind::Stated);

/// Makes its terminals, carrying one kind.
///
/// # Arguments
///
/// * `kind` - What `world-out` carries.
///
/// # Returns
///
/// `world-out`.
const fn just(kind: Kind) -> [Terminal; 1] {
    [Terminal::output("world-out", kind).on(Side::World)]
}

terminal::typed_terminals!(just, 1);

/// Everything it states, by the name a file writes, the `component` naming
/// it apart: the one list, from which an editor builds its form.
pub const SETTINGS: &[&str] =
    &["value_type", "min", "max", "step", "start", "orientation"];

/// How far a float range may be from a whole number of its steps, as a
/// fraction of a step, and still be one: the rounding of a decimal
/// written in a file, `0.1` being no binary fraction, and no more.
const FLOAT_SLACK: f64 = 1e-9;

/// A slider, as a physical model states it.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Slider {
    /// What it is called, which is how a connection, a simulated device or
    /// tcs-sim's Controls and displays pane names it.
    #[serde(rename = "component")]
    pub name: String,
    /// The type `world-out` carries: `u8` to `u64`, `i8` to `i64`, `f32` or
    /// `f64`. Not `boolean`: a true or false set by hand is a toggle
    /// switch.
    pub value_type: String,
    /// What it gives slid all the way left, a value of its type.
    pub min: String,
    /// What it gives slid all the way right, a value of its type, more
    /// than `min`.
    pub max: String,
    /// How far it moves at a time, a value of its type more than none,
    /// which the range from `min` to `max` is a whole number of. Where it
    /// is not stated: one for a whole number, a hundredth of the range for
    /// a float.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub step: Option<String>,
    /// Where it starts, a value of its type from `min` to `max`, and on a
    /// step where `step` is stated; `min` where it is not stated.
    /// Otherwise it starts on the step nearest.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub start: Option<String>,
    /// How it lies: `horizontal`, `min` at the left, or `vertical`, `min`
    /// at the bottom; `horizontal` where it is not stated.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub orientation: Option<String>,
}

/// A slider with its figures read.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Resolved {
    /// The type it carries.
    pub value_type: Basic,
    /// What it gives all the way left, as a slot: see [`typed`].
    pub min: f64,
    /// What it gives all the way right, as a slot.
    pub max: f64,
    /// How many steps it moves in from `min` to `max`.
    pub steps: u32,
    /// The step it starts on, from none to `steps`.
    pub start: u32,
    /// Whether it lies vertically.
    pub vertical: bool,
}

impl Resolved {
    /// What it gives at a step.
    ///
    /// # Arguments
    ///
    /// * `step` - The step, from none to `steps`; past it is `steps`.
    ///
    /// # Returns
    ///
    /// The value, as a slot.
    pub fn value_at(&self, step: u32) -> f64 {
        // The range is a whole number of steps, so this is `min` plus
        // that many steps, worked without adding a step's rounding up.
        typed::between(
            self.value_type,
            self.min,
            self.max,
            step.min(self.steps),
            self.steps,
        )
    }
}

impl Slider {
    /// Reads its figures.
    ///
    /// # Returns
    ///
    /// Them.
    ///
    /// # Errors
    ///
    /// What is wrong with the first that does not read, naming it.
    pub fn resolve(&self) -> Result<Resolved, String> {
        let value_type = typed::value_type(&self.value_type)?;
        if value_type == Basic::Boolean {
            return Err("value_type is boolean, and a slider gives a \
                        number: u8 to u64, i8 to i64, f32 or f64. For a \
                        true or false set by hand, use a toggle_switch"
                .to_string());
        }
        let min = typed::slot_of_text(value_type, &self.min)
            .map_err(|why| format!("min: {why}"))?;
        let max = typed::slot_of_text(value_type, &self.max)
            .map_err(|why| format!("max: {why}"))?;
        if typed::order(value_type, min, max).is_ge() {
            return Err(format!(
                "max is {}, which is not more than min, {}: a slider gives \
                 min all the way left and max all the way right, so give \
                 max the larger",
                self.max.trim(),
                self.min.trim()
            ));
        }
        let steps = match &self.step {
            None if value_type.is_float() => FLOAT_STEPS,
            // One a whole number, as many as the range has, up to the most.
            None => u32::try_from(typed::whole_width(value_type, min, max))
                .unwrap_or(MOST_STEPS),
            Some(said) => self.steps_of(value_type, min, max, said)?,
        };
        let start = match &self.start {
            None => 0,
            Some(said) => {
                let start = typed::slot_of_text(value_type, said)
                    .map_err(|why| format!("start: {why}"))?;
                if typed::order(value_type, start, min).is_lt()
                    || typed::order(value_type, start, max).is_gt()
                {
                    return Err(format!(
                        "start is {}, outside min {} to max {}: give a \
                         start between them, or none to start at min",
                        said.trim(),
                        self.min.trim(),
                        self.max.trim()
                    ));
                }
                let part = typed::part_of(value_type, min, max, start, steps);
                // A stated step is meant: a start between two is a slip.
                let at = typed::between(value_type, min, max, part, steps);
                let off = (typed::number(value_type, at)
                    - typed::number(value_type, start))
                .abs();
                let step = (typed::number(value_type, max)
                    - typed::number(value_type, min))
                    / f64::from(steps);
                if self.step.is_some() && off > step * FLOAT_SLACK {
                    let mut near = String::new();
                    typed::write_text(value_type, at, &mut near);
                    return Err(format!(
                        "start is {}, which is not min {} plus a whole \
                         number of steps of {}: give a start on a step, \
                         such as {near}",
                        said.trim(),
                        self.min.trim(),
                        self.step.as_deref().unwrap_or("").trim()
                    ));
                }
                part
            }
        };
        let vertical = read_orientation(self.orientation.as_deref())?;
        Ok(Resolved {
            value_type,
            min,
            max,
            steps,
            start,
            vertical,
        })
    }
}

impl Slider {
    /// Reads a stated `step` and counts the steps from `min` to `max`.
    ///
    /// # Arguments
    ///
    /// * `basic` - Its type, a number type.
    /// * `min`   - Its least, as a slot.
    /// * `max`   - Its most, as a slot, more than `min`.
    /// * `said`  - The `step`, as the file writes it.
    ///
    /// # Returns
    ///
    /// How many steps of it the range is.
    ///
    /// # Errors
    ///
    /// A message naming `step`, for a step that is not a value of its
    /// type, not more than none, does not divide the range into a whole
    /// number of steps, or divides it into more than [`MOST_STEPS`].
    fn steps_of(
        &self,
        basic: Basic,
        min: f64,
        max: f64,
        said: &str,
    ) -> Result<u32, String> {
        let step = typed::slot_of_text(basic, said)
            .map_err(|why| format!("step: {why}"))?;
        let none = typed::slot_of_text(basic, "0")
            .map_err(|why| format!("step: {why}"))?;
        if typed::order(basic, step, none).is_le() {
            return Err(format!(
                "step is {}, and a slider moves by a step more than none",
                said.trim()
            ));
        }
        let uneven = || {
            format!(
                "step is {}, and the range from min {} to max {} is not a \
                 whole number of steps of it: give a step the range divides \
                 into exactly, or a max that is min plus a whole number of \
                 steps",
                said.trim(),
                self.min.trim(),
                self.max.trim()
            )
        };
        let count: u64 = if basic.is_float() {
            let count = (typed::number(basic, max) - typed::number(basic, min))
                / typed::number(basic, step);
            let whole = count.round();
            if whole < 1.0 || (count - whole).abs() > FLOAT_SLACK * whole {
                return Err(uneven());
            }
            // Past u64 is past the most too, which the check below says.
            whole.min(u64::MAX as f64) as u64
        } else {
            let width = typed::whole_width(basic, min, max);
            let step = typed::whole_width(basic, none, step);
            if !width.is_multiple_of(step) {
                return Err(uneven());
            }
            width / step
        };
        u32::try_from(count).map_err(|_| {
            format!(
                "step is {}, which divides the range from min {} to max {} \
                 into {count} steps, more than the {MOST_STEPS} a slider \
                 may have: give a larger step",
                said.trim(),
                self.min.trim(),
                self.max.trim()
            )
        })
    }
}

/// Reads how a slider or a bar graph lies.
///
/// # Arguments
///
/// * `said` - Its `orientation`, if stated.
///
/// # Returns
///
/// Whether it lies vertically: `horizontal` where it is not stated.
///
/// # Errors
///
/// A message naming the two, for anything else.
pub fn read_orientation(said: Option<&str>) -> Result<bool, String> {
    match said.map(str::trim) {
        None | Some("horizontal") => Ok(false),
        Some("vertical") => Ok(true),
        Some(other) => Err(format!(
            "orientation is \"{other}\": write horizontal or vertical"
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Makes a slider as a file states it.
    ///
    /// # Arguments
    ///
    /// * `value_type` - Its type.
    /// * `min`        - Its least.
    /// * `max`        - Its most.
    /// * `start`      - Where it starts, if stated.
    ///
    /// # Returns
    ///
    /// The slider.
    fn slider(
        value_type: &str,
        min: &str,
        max: &str,
        start: Option<&str>,
    ) -> Slider {
        Slider {
            name: "s".to_string(),
            value_type: value_type.to_string(),
            min: min.to_string(),
            max: max.to_string(),
            step: None,
            start: start.map(str::to_string),
            orientation: None,
        }
    }

    /// Writes a slot as its type does.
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
        typed::write_text(basic, slot, &mut out);
        out
    }

    /// A whole number's slider has a step for every value from min to max,
    /// and gives each exactly; it starts where it is told.
    #[test]
    fn a_whole_numbers_slider_steps_by_one() {
        let read = slider("i16", "-10", "20", Some("5"))
            .resolve()
            .expect("a slider");
        assert_eq!(read.steps, 30);
        assert_eq!(read.start, 15);
        assert_eq!(text(Basic::I16, read.value_at(0)), "-10");
        assert_eq!(text(Basic::I16, read.value_at(15)), "5");
        assert_eq!(text(Basic::I16, read.value_at(30)), "20");
        assert_eq!(text(Basic::I16, read.value_at(31)), "20");
        let unstated = slider("u8", "3", "9", None).resolve().expect("u8");
        assert_eq!(unstated.start, 0);
    }

    /// A range of whole numbers too wide for a step each is divided into
    /// the most steps, and its ends are still its min and max exactly.
    #[test]
    fn a_wide_range_has_the_most_steps_and_exact_ends() {
        let read = slider("u64", "0", "18446744073709551615", None)
            .resolve()
            .expect("a u64 slider");
        assert_eq!(read.steps, MOST_STEPS);
        assert_eq!(text(Basic::U64, read.value_at(0)), "0");
        assert_eq!(
            text(Basic::U64, read.value_at(MOST_STEPS)),
            "18446744073709551615"
        );
        let read =
            slider("i64", "-9223372036854775808", "9223372036854775807", None)
                .resolve()
                .expect("an i64 slider");
        assert_eq!(text(Basic::I64, read.value_at(0)), "-9223372036854775808");
        assert_eq!(
            text(Basic::I64, read.value_at(MOST_STEPS)),
            "9223372036854775807"
        );
    }

    /// A float's slider moves in a hundredth of its range.
    #[test]
    fn a_floats_slider_moves_in_hundredths() {
        let read = slider("f32", "15", "30", Some("22.5"))
            .resolve()
            .expect("an f32 slider");
        assert_eq!(read.steps, FLOAT_STEPS);
        assert_eq!(read.start, 50);
        assert_eq!(text(Basic::F32, read.value_at(50)), "22.5");
        assert_eq!(text(Basic::F32, read.value_at(100)), "30");
    }

    /// Each wrong figure is refused, naming it.
    #[test]
    fn wrong_figures_are_refused() {
        let why = slider("boolean", "false", "true", None)
            .resolve()
            .expect_err("boolean");
        assert!(why.contains("toggle_switch"), "{why}");
        let why = slider("u8", "-1", "9", None).resolve().expect_err("u8");
        assert!(why.starts_with("min:"), "{why}");
        let why = slider("u8", "1", "900", None).resolve().expect_err("u8");
        assert!(why.starts_with("max:"), "{why}");
        let why = slider("i8", "5", "5", None).resolve().expect_err("equal");
        assert!(why.contains("not more than min"), "{why}");
        let why = slider("f64", "2", "1", None).resolve().expect_err("down");
        assert!(why.contains("not more than min"), "{why}");
        let why = slider("u8", "1", "9", Some("10"))
            .resolve()
            .expect_err("past max");
        assert!(why.starts_with("start is 10, outside"), "{why}");
        let why = slider("u8", "1", "9", Some("x"))
            .resolve()
            .expect_err("not a number");
        assert!(why.starts_with("start:"), "{why}");
    }

    /// A stated step moves it by that much, from min to max, and the
    /// range must be a whole number of steps of it.
    #[test]
    fn a_stated_step_divides_the_range() {
        let stepped = |t: &str, min: &str, max: &str, step: &str, start| {
            Slider {
                step: Some(step.to_string()),
                ..slider(t, min, max, start)
            }
            .resolve()
        };
        let read = stepped("f32", "15", "30", "0.5", Some("22.5")).unwrap();
        assert_eq!(read.steps, 30);
        assert_eq!(read.start, 15);
        assert_eq!(text(Basic::F32, read.value_at(1)), "15.5");
        let read = stepped("f64", "0", "1", "0.1", None).unwrap();
        assert_eq!(read.steps, 10, "0.1 is no binary fraction, but ten fit");
        let read = stepped("u16", "0", "84", "4", Some("8")).unwrap();
        assert_eq!(read.steps, 21);
        assert_eq!(text(Basic::U16, read.value_at(2)), "8");

        let why = stepped("u16", "0", "83", "4", None).unwrap_err();
        assert!(why.contains("not a whole number of steps"), "{why}");
        let why = stepped("f32", "0", "1", "0.3", None).unwrap_err();
        assert!(why.contains("not a whole number of steps"), "{why}");
        let why = stepped("i8", "0", "10", "0", None).unwrap_err();
        assert!(why.contains("more than none"), "{why}");
        let why = stepped("i8", "0", "10", "-2", None).unwrap_err();
        assert!(why.contains("more than none"), "{why}");
        let why = stepped("u8", "0", "10", "1.5", None).unwrap_err();
        assert!(why.starts_with("step:"), "{why}");
        let why = stepped("f32", "15", "30", "0.5", Some("22.3")).unwrap_err();
        assert!(why.contains("such as 22.5"), "{why}");
        let why =
            stepped("u64", "0", "18446744073709551615", "1", None).unwrap_err();
        assert!(why.contains("larger step"), "{why}");
    }

    /// It lies as its orientation says, horizontal where unstated.
    #[test]
    fn it_lies_as_its_orientation_says() {
        let lying = |said: Option<&str>| {
            Slider {
                orientation: said.map(str::to_string),
                ..slider("u8", "0", "9", None)
            }
            .resolve()
        };
        assert!(!lying(None).unwrap().vertical);
        assert!(!lying(Some("horizontal")).unwrap().vertical);
        assert!(lying(Some("vertical")).unwrap().vertical);
        let why = lying(Some("diagonal")).unwrap_err();
        assert!(why.contains("horizontal or vertical"), "{why}");
    }

    /// Its one terminal is `world-out`, on the world side, of its type.
    #[test]
    fn its_terminal_is_world_out_of_its_type() {
        for basic in typed::VALUE_TYPES {
            let found = terminals(basic);
            assert_eq!(found.len(), 1);
            assert_eq!(found[OUT].name, "world-out");
            assert_eq!(found[OUT].side, Some(Side::World));
            assert_eq!(found[OUT].kind, Kind::Typed(basic));
        }
    }
}

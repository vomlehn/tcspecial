//! A supply taken afresh at fixed steps: what a heater's or a load's
//! current follows, held between, as a staircase.
//!
//! A load's current follows the battery's voltage, and the voltage the
//! current, so neither moves in a straight line and the two have no closed
//! form together. Held from one reading of the world to the next, the
//! answer would depend on how often it was read; so the supply is taken
//! afresh only at moments the run fixes, every
//! [`tcsprotocol::node::physical::SUPPLY_STEP`], foreseen as events, and at
//! each the battery and its loads are given their inputs again until they
//! agree. See "Devices the model can stop" in `docs/tcs-sim-design.rst`.

use tcsprotocol::node::physical::SUPPLY_STEP;

/// How near the supply taken must be to the one there before it is taken
/// again while the battery and its loads settle, as a fraction of it: what
/// stops a settling that has come as near as floating point allows from
/// going on for ever.
const SETTLED: f64 = 1e-9;

/// A supply, as one heater or load takes it.
#[derive(Debug, Clone, Copy)]
pub struct Stepped {
    /// The voltage it took at the last step, in volts.
    taken: f64,
    /// The voltage last at its supply, in volts: what a step takes, the
    /// world giving inputs again only where they have changed.
    held: f64,
    /// Whether it is at a step, and takes what it is given.
    taking: bool,
    /// When it last took a step, in simulated seconds.
    last: f64,
}

impl Default for Stepped {
    fn default() -> Stepped {
        Stepped {
            taken: 0.0,
            held: 0.0,
            // At the start of the run, which is a step.
            taking: true,
            last: 0.0,
        }
    }
}

impl Stepped {
    /// Takes what is at the supply, at a step.
    ///
    /// # Arguments
    ///
    /// * `volts` - What is at the supply now.
    pub fn hold(&mut self, volts: f64) {
        self.held = volts;
        if self.taking
            && (volts - self.taken).abs() > SETTLED * self.taken.abs()
        {
            self.taken = volts;
        }
    }

    /// Lets time pass: the step is over.
    ///
    /// # Arguments
    ///
    /// * `from` - Where it was, in simulated seconds.
    /// * `to`   - Where it is.
    pub fn advance(&mut self, from: f64, to: f64) {
        if to > from {
            self.taking = false;
        }
    }

    /// Says when the next step is.
    ///
    /// # Arguments
    ///
    /// * `now` - Where it is, in simulated seconds.
    ///
    /// # Returns
    ///
    /// The first multiple of the step from now that it has not taken: now
    /// itself, where another component's event at the same moment has the
    /// world ask before this one's has happened.
    pub fn next_event(&self, now: f64) -> f64 {
        let next = (now / SUPPLY_STEP).ceil() * SUPPLY_STEP;
        if next <= self.last {
            next + SUPPLY_STEP
        } else {
            next
        }
    }

    /// Begins a step.
    ///
    /// # Arguments
    ///
    /// * `at` - When, in simulated seconds.
    pub fn event(&mut self, at: f64) {
        self.taking = true;
        self.last = at;
        self.taken = self.held;
    }

    /// The voltage taken at the last step.
    ///
    /// # Returns
    ///
    /// Volts.
    pub fn volts(&self) -> f64 {
        self.taken
    }
}

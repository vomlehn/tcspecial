//! A load: a current drawn while it is on, nothing while it is shed.
//!
//! Its terminals are `tcsprotocol::node::physical::load`'s: `shed`, a
//! decision, and `current`, in amperes.

use tcsprotocol::node::physical::load::{Law, Resolved};

use super::component::Component;
use super::supply::Stepped;

/// Its terminals' places, in
/// `tcsprotocol::node::physical::load::TERMINALS`'s order, which a test
/// holds this to.
const SHED: usize = 0;
const CURRENT: usize = 1;
const SUPPLY: usize = 2;
const HEAT: usize = 3;

/// A load of the world.
#[derive(Debug)]
pub struct Load {
    figures: Resolved,
    /// Whether it is shed, as last held.
    shed: bool,
    /// The voltage at its supply, and how fast it is changing, as last
    /// held: what its heat is worked out from.
    supply: (f64, f64),
    /// Its supply as its current follows it, for a law but steady.
    stepped: Stepped,
}

impl Load {
    /// Makes a load, on.
    ///
    /// # Arguments
    ///
    /// * `figures` - What the model says of it.
    ///
    /// # Returns
    ///
    /// The load.
    pub fn new(figures: Resolved) -> Load {
        Load {
            figures,
            shed: false,
            supply: (0.0, 0.0),
            stepped: Stepped::default(),
        }
    }

    /// What it draws now, by its law, from its supply at the last step.
    ///
    /// # Returns
    ///
    /// Amperes: nought while shed, and for a regulated load with no
    /// voltage, which cannot draw its power from none.
    fn drawn(&self) -> f64 {
        let figures = &self.figures;
        let volts = self.stepped.volts();
        match figures.law {
            _ if self.shed => 0.0,
            Law::Steady => figures.current,
            Law::Resistive => figures.current * volts / figures.voltage,
            Law::Regulated if volts > 0.0 => {
                figures.current * figures.voltage / volts
            }
            Law::Regulated => 0.0,
        }
    }
}

impl Component for Load {
    fn hold(&mut self, inputs: &[f64]) {
        self.shed = inputs[SHED] > 0.5;
        self.supply.0 = inputs[SUPPLY];
        self.stepped.hold(inputs[SUPPLY]);
    }

    fn hold_rates(&mut self, rates: &[f64]) {
        self.supply.1 = rates[SUPPLY];
    }

    fn advance(&mut self, from: f64, to: f64) {
        self.stepped.advance(from, to);
    }

    fn next_event(&self, now: f64) -> Option<f64> {
        (self.figures.law != Law::Steady).then(|| self.stepped.next_event(now))
    }

    fn event(&mut self, at: f64) {
        self.stepped.event(at);
    }

    fn output(&self, terminal: usize) -> f64 {
        match terminal {
            CURRENT => self.drawn(),
            // All it draws becomes heat where it is.
            HEAT => self.drawn() * self.supply.0,
            _ => 0.0,
        }
    }

    fn rate(&self, terminal: usize) -> f64 {
        match terminal {
            HEAT => self.drawn() * self.supply.1,
            _ => 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tcsprotocol::node::physical::load::TERMINALS;

    /// The places here are the type's; it draws its current until it is
    /// shed.
    #[test]
    fn it_draws_until_it_is_shed() {
        assert_eq!(TERMINALS[SHED].name, "shed");
        assert_eq!(TERMINALS[CURRENT].name, "current");
        assert_eq!(TERMINALS[SUPPLY].name, "supply");
        assert_eq!(TERMINALS[HEAT].name, "heat");
        let mut load = Load::new(Resolved {
            current: 2.0,
            ..Default::default()
        });
        assert_eq!(load.output(CURRENT), 2.0);
        load.hold(&[1.0, 0.0, 0.0, 0.0]);
        assert_eq!(load.output(CURRENT), 0.0);
        load.hold(&[0.0, 0.0, 0.0, 0.0]);
        assert_eq!(load.output(CURRENT), 2.0);
    }
}

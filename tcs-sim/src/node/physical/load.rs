//! A load: a current drawn while it is on, nothing while it is shed.
//!
//! Its terminals are `tcsprotocol::node::physical::load`'s: `shed`, a
//! decision, and `current`, in amperes.

use tcsprotocol::node::physical::load::Resolved;

use super::component::Component;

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
        }
    }
}

impl Component for Load {
    fn hold(&mut self, inputs: &[f64]) {
        self.shed = inputs[SHED] > 0.5;
        self.supply.0 = inputs[SUPPLY];
    }

    fn hold_rates(&mut self, rates: &[f64]) {
        self.supply.1 = rates[SUPPLY];
    }

    fn advance(&mut self, _from: f64, _to: f64) {}

    fn output(&self, terminal: usize) -> f64 {
        match terminal {
            CURRENT if !self.shed => self.figures.current,
            // All it draws becomes heat where it is.
            HEAT if !self.shed => self.figures.current * self.supply.0,
            _ => 0.0,
        }
    }

    fn rate(&self, terminal: usize) -> f64 {
        match terminal {
            HEAT if !self.shed => self.figures.current * self.supply.1,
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
        let mut load = Load::new(Resolved { current: 2.0 });
        assert_eq!(load.output(CURRENT), 2.0);
        load.hold(&[1.0, 0.0, 0.0, 0.0]);
        assert_eq!(load.output(CURRENT), 0.0);
        load.hold(&[0.0, 0.0, 0.0, 0.0]);
        assert_eq!(load.output(CURRENT), 2.0);
    }
}

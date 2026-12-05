//! A solar array: current in proportion to the light on it.
//!
//! Its terminals are `tcsprotocol::node::physical::solar_array`'s: `light`,
//! a ratio, and `current`, in amperes, its full-sun current times the light.

use tcsprotocol::node::physical::solar_array::Resolved;

use super::component::Component;

/// Its terminals' places, in
/// `tcsprotocol::node::physical::solar_array::TERMINALS`'s order, which a
/// test holds this to.
const LIGHT: usize = 0;
const CURRENT: usize = 1;
const SUPPLY: usize = 2;
const HEAT: usize = 3;

/// A solar array of the world.
#[derive(Debug)]
pub struct SolarArray {
    figures: Resolved,
    /// The light on it, as last held.
    light: f64,
    /// The voltage at its supply, and how fast it is changing, as last
    /// held: what the power it carries away is worked out from.
    supply: (f64, f64),
}

impl SolarArray {
    /// Makes an array in the dark.
    ///
    /// # Arguments
    ///
    /// * `figures` - What the model says of it.
    ///
    /// # Returns
    ///
    /// The array.
    pub fn new(figures: Resolved) -> SolarArray {
        SolarArray {
            figures,
            light: 0.0,
            supply: (0.0, 0.0),
        }
    }
}

impl Component for SolarArray {
    fn hold(&mut self, inputs: &[f64]) {
        self.light = inputs[LIGHT];
        self.supply.0 = inputs[SUPPLY];
    }

    fn hold_rates(&mut self, rates: &[f64]) {
        self.supply.1 = rates[SUPPLY];
    }

    fn advance(&mut self, _from: f64, _to: f64) {}

    fn output(&self, terminal: usize) -> f64 {
        match terminal {
            CURRENT => self.figures.current * self.light,
            // The power it gives out leaves as current, not as heat, so it
            // is taken from the mass it is on: as though all it gives were
            // drawn, which a shunted array's is not.
            HEAT => -self.figures.current * self.light * self.supply.0,
            _ => 0.0,
        }
    }

    fn rate(&self, terminal: usize) -> f64 {
        match terminal {
            HEAT => -self.figures.current * self.light * self.supply.1,
            _ => 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tcsprotocol::node::physical::solar_array::TERMINALS;

    /// The places here are the type's, and its current goes with its light.
    #[test]
    fn its_current_goes_with_its_light() {
        assert_eq!(TERMINALS[LIGHT].name, "light");
        assert_eq!(TERMINALS[CURRENT].name, "current");
        assert_eq!(TERMINALS[SUPPLY].name, "supply");
        assert_eq!(TERMINALS[HEAT].name, "heat");
        let mut array = SolarArray::new(Resolved { current: 7.0 });
        assert_eq!(array.output(CURRENT), 0.0);
        array.hold(&[1.0, 0.0, 0.0, 0.0]);
        assert_eq!(array.output(CURRENT), 7.0);
        array.hold(&[0.5, 0.0, 0.0, 0.0]);
        assert_eq!(array.output(CURRENT), 3.5);
    }
}

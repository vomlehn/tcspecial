//! A constant: gives one fixed value at `moc-out` and `world-out`, of the type it states, as a
//! slot (see `tcsprotocol::node::physical::typed`), for as long as the
//! world runs.

use super::component::Component;
use tcsprotocol::node::physical::constant::{Resolved, MOC_OUT, WORLD_OUT};

/// A constant of the world.
#[derive(Debug)]
pub struct Constant {
    /// Its figures: its type and its value.
    figures: Resolved,
}

impl Constant {
    /// Makes a constant as its figures say.
    ///
    /// # Arguments
    ///
    /// * `figures` - Its figures.
    ///
    /// # Returns
    ///
    /// The constant.
    pub fn new(figures: Resolved) -> Constant {
        Constant { figures }
    }
}

impl Component for Constant {
    fn hold(&mut self, _inputs: &[f64]) {}

    fn advance(&mut self, _from: f64, _to: f64) {}

    fn output(&self, terminal: usize) -> f64 {
        if terminal == MOC_OUT || terminal == WORLD_OUT {
            self.figures.value
        } else {
            0.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tcsprotocol::link_type::Basic;

    /// It gives its value, always.
    #[test]
    fn it_gives_its_value() {
        let constant = Constant::new(Resolved {
            value_type: Basic::F64,
            value: -0.25,
        });
        assert_eq!(constant.output(MOC_OUT), -0.25);
        assert_eq!(constant.output(WORLD_OUT), -0.25);
    }
}

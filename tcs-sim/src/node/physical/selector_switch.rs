//! A selector switch: turned by hand in tcs-sim's Controls and displays
//! pane, passing `in` to the output of the position chosen and giving every
//! other position's output its off value.
//!
//! Its terminals are `tcsprotocol::node::physical::selector_switch`'s: `in`,
//! then an output for each position. Its values are slots of the type it
//! states (see `tcsprotocol::node::physical::typed`), passed through
//! untouched, so a `u64` passes exactly.

use super::component::Component;
use tcsprotocol::node::physical::selector_switch::{Resolved, IN};

/// A selector switch of the world.
#[derive(Debug)]
pub struct SelectorSwitch {
    /// Its figures: its type and its positions.
    figures: Resolved,
    /// The index of the position chosen, as a person last turned it.
    chosen: usize,
    /// What is at `in`, as last held, as a slot.
    input: f64,
}

impl SelectorSwitch {
    /// Makes a switch as its figures say, where it starts.
    ///
    /// # Arguments
    ///
    /// * `figures` - Its figures.
    ///
    /// # Returns
    ///
    /// The switch.
    pub fn new(figures: Resolved) -> SelectorSwitch {
        SelectorSwitch {
            chosen: figures.start,
            figures,
            input: 0.0,
        }
    }
}

impl Component for SelectorSwitch {
    fn hold(&mut self, inputs: &[f64]) {
        self.input = inputs[IN];
    }

    fn advance(&mut self, _from: f64, _to: f64) {}

    /// The output of a position: `in` for the one chosen, and its own off
    /// value for every other. The terminal after `in` is the first
    /// position's.
    fn output(&self, terminal: usize) -> f64 {
        let Some(index) = terminal.checked_sub(IN + 1) else {
            return 0.0;
        };
        match self.figures.positions.get(index) {
            Some(_) if index == self.chosen => self.input,
            Some(position) => position.off_value,
            None => 0.0,
        }
    }

    fn by_hand(&mut self, position: usize) {
        if position < self.figures.positions.len() {
            self.chosen = position;
        }
    }

    fn position(&self) -> usize {
        self.chosen
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tcsprotocol::node::physical::selector_switch::SelectorSwitch as Said;
    use tcsprotocol::node::physical::typed;

    /// The chosen position's output is `in`; every other is its own off
    /// value; a hand turns it, and a place it has not is ignored.
    #[test]
    fn the_chosen_position_passes_its_input() {
        let figures = Said {
            name: "s".to_string(),
            value_type: "i16".to_string(),
            positions: "a=-1, b=-2, c=-3".to_string(),
            start: Some("b".to_string()),
        }
        .resolve()
        .expect("a switch");
        let slot = |n: i64| f64::from_bits(n as u64);
        let mut switch = SelectorSwitch::new(figures);
        switch.hold(&[slot(42)]);
        let outputs = |s: &SelectorSwitch| -> Vec<f64> {
            (1..=3).map(|t| s.output(t)).collect()
        };
        let all_same = |got: Vec<f64>, want: [i64; 3]| {
            got.iter().zip(want).all(|(g, w)| typed::same(*g, slot(w)))
        };
        assert_eq!(switch.position(), 1);
        assert!(all_same(outputs(&switch), [-1, 42, -3]));
        switch.by_hand(2);
        assert!(all_same(outputs(&switch), [-1, -2, 42]));
        switch.by_hand(3);
        assert_eq!(switch.position(), 2);
    }
}

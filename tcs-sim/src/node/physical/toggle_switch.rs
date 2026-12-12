//! A toggle switch: thrown by hand in tcs-sim's Panel, passing `in` to
//! `out` while on and giving its off value while off.
//!
//! Its terminals are `tcsprotocol::node::physical::toggle_switch`'s, and
//! its values are slots of the type it states: see
//! `tcsprotocol::node::physical::typed`. It does no arithmetic on them, so
//! a `u64` passes through exactly.

use super::component::Component;
use tcsprotocol::node::physical::toggle_switch::{Resolved, IN, OUT};

/// A toggle switch of the world.
#[derive(Debug)]
pub struct ToggleSwitch {
    /// Its figures: its type, its off value.
    figures: Resolved,
    /// Whether it is on, as a person last threw it.
    on: bool,
    /// What is at `in`, as last held, as a slot.
    input: f64,
}

impl ToggleSwitch {
    /// Makes a switch as its figures say, where it starts.
    ///
    /// # Arguments
    ///
    /// * `figures` - Its figures.
    ///
    /// # Returns
    ///
    /// The switch.
    pub fn new(figures: Resolved) -> ToggleSwitch {
        ToggleSwitch {
            figures,
            on: figures.on,
            input: 0.0,
        }
    }
}

impl Component for ToggleSwitch {
    fn hold(&mut self, inputs: &[f64]) {
        self.input = inputs[IN];
    }

    fn advance(&mut self, _from: f64, _to: f64) {}

    fn output(&self, terminal: usize) -> f64 {
        match (terminal, self.on) {
            (OUT, true) => self.input,
            (OUT, false) => self.figures.off_value,
            _ => 0.0,
        }
    }

    fn by_hand(&mut self, position: usize) {
        self.on = position != 0;
    }

    fn position(&self) -> usize {
        usize::from(self.on)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tcsprotocol::link_type::Basic;
    use tcsprotocol::node::physical::typed;

    /// On, it passes what is at its input, exactly, the largest `u64`
    /// too; off, it gives its off value; and a hand throws it.
    #[test]
    fn it_passes_its_input_while_on_and_its_off_value_while_off() {
        let big = typed::slot_of_text(Basic::U64, "18446744073709551615")
            .expect("a u64");
        let off = typed::slot_of_text(Basic::U64, "7").expect("a u64");
        let mut switch = ToggleSwitch::new(Resolved {
            value_type: Basic::U64,
            off_value: off,
            on: false,
        });
        switch.hold(&[big, 0.0]);
        assert!(typed::same(switch.output(OUT), off));
        assert_eq!(switch.position(), 0);
        switch.by_hand(1);
        assert!(typed::same(switch.output(OUT), big));
        assert_eq!(switch.position(), 1);
    }
}

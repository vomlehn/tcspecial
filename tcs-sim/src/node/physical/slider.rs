//! A slider: slid by hand in tcs-sim's Controls and displays pane, giving
//! at `world-out` the value of the step it is on, between its `min` and its
//! `max`, as a slot of the type it states (see
//! `tcsprotocol::node::physical::typed`).

use super::component::Component;
use tcsprotocol::node::physical::slider::{Resolved, OUT};

/// A slider of the world.
#[derive(Debug)]
pub struct Slider {
    /// Its figures: its type, its range and its steps.
    figures: Resolved,
    /// The step it is on, as a person last slid it.
    step: u32,
    /// What it gives on that step, worked out once when it moves.
    value: f64,
}

impl Slider {
    /// Makes a slider as its figures say, where it starts.
    ///
    /// # Arguments
    ///
    /// * `figures` - Its figures.
    ///
    /// # Returns
    ///
    /// The slider.
    pub fn new(figures: Resolved) -> Slider {
        Slider {
            figures,
            step: figures.start,
            value: figures.value_at(figures.start),
        }
    }
}

impl Component for Slider {
    fn hold(&mut self, _inputs: &[f64]) {}

    fn advance(&mut self, _from: f64, _to: f64) {}

    fn output(&self, terminal: usize) -> f64 {
        if terminal == OUT {
            self.value
        } else {
            0.0
        }
    }

    fn by_hand(&mut self, position: usize) {
        // A step past the last is the last: a hand cannot slide it off the
        // end of its track.
        let step = u32::try_from(position)
            .unwrap_or(u32::MAX)
            .min(self.figures.steps);
        self.step = step;
        self.value = self.figures.value_at(step);
    }

    fn position(&self) -> usize {
        self.step as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tcsprotocol::link_type::Basic;
    use tcsprotocol::node::physical::slider::Slider as Stated;
    use tcsprotocol::node::physical::typed;

    /// It gives its start's value, then each step's as a hand slides it,
    /// and a step past its last is its last.
    #[test]
    fn it_gives_the_value_of_the_step_it_is_slid_to() {
        let figures = Stated {
            name: "s".to_string(),
            value_type: "u8".to_string(),
            min: "10".to_string(),
            max: "20".to_string(),
            start: Some("12".to_string()),
            step: None,
            orientation: None,
        }
        .resolve()
        .expect("a slider");
        let slot = |text: &str| typed::slot_of_text(Basic::U8, text).unwrap();
        let mut slider = Slider::new(figures);
        assert_eq!(slider.position(), 2);
        assert!(typed::same(slider.output(OUT), slot("12")));
        slider.by_hand(7);
        assert!(typed::same(slider.output(OUT), slot("17")));
        slider.by_hand(99);
        assert_eq!(slider.position(), 10);
        assert!(typed::same(slider.output(OUT), slot("20")));
    }
}

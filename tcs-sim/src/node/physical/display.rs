//! A display: an indicator light or a bar graph, which a person reads in
//! tcs-sim's Controls and displays pane. It gives nothing and does no
//! arithmetic: the world holds what is at its `moc-in`, as it holds every
//! input, and the pane reads it from there. So both types are this one
//! component; what each shows is the pane's.

use super::component::Component;

/// A display of the world.
#[derive(Debug, Default)]
pub struct Display;

impl Component for Display {
    fn hold(&mut self, _inputs: &[f64]) {}

    fn advance(&mut self, _from: f64, _to: f64) {}

    fn output(&self, _terminal: usize) -> f64 {
        0.0
    }
}

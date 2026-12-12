//! What every component of the world does, whatever its type.
//!
//! A component is a part simulated alone: it knows its own state and its
//! own arithmetic, and nothing of what it is joined to. The world joins
//! them: it gives each component what is at its inputs, advances them all
//! together, and reads their outputs for whatever they are joined to. So a
//! heater is written once, knowing only that it is switched and gives out
//! heat, and warms a zone, a tank or a battery by being joined to it.
//!
//! # How a component is advanced
//!
//! The world holds each component's inputs steady from one moment to the next
//! -- from one event, or one question a simulated device asks, to the next --
//! and a component advances across the interval as exactly as its arithmetic
//! allows: by a closed form where there is one, which is what makes the answer
//! independent of how often the world is looked at. Where a component's
//! behaviour changes within an interval -- a threshold crossed -- it says when,
//! as its next event, and the world stops there.

/// The most terminals a component type has: the room each component's inputs
/// are given, which is fixed so that holding them allocates nothing. The
/// lander's nineteen are the most, with one to spare.
pub const MOST_TERMINALS: usize = 20;

/// A component of the world.
///
/// Its terminals are its type's, in the order its type in
/// `tcsprotocol::node::physical` lists them; every slice of values here is
/// indexed by them, an output's place holding nothing a component reads.
pub trait Component: Send + std::fmt::Debug {
    /// Takes what is at its inputs, which holds until it is given them
    /// again.
    ///
    /// # Arguments
    ///
    /// * `inputs` - One value for each of its type's terminals: what is at
    ///              each input, nought for an output. A value is a number
    ///              in its terminal's unit; a decision is one for on and
    ///              nought for off.
    fn hold(&mut self, inputs: &[f64]);

    /// Advances it across an interval, with the inputs it holds.
    ///
    /// # Arguments
    ///
    /// * `from` - Where it is, in simulated seconds.
    /// * `to`   - Where to bring it, no earlier than `from`.
    fn advance(&mut self, from: f64, to: f64);

    /// Says what one of its outputs is.
    ///
    /// # Arguments
    ///
    /// * `terminal` - Which, by its place among its type's terminals.
    ///
    /// # Returns
    ///
    /// Its value in its terminal's unit, as of the last advance and the
    /// inputs last held; nought for a terminal that is not an output.
    fn output(&self, terminal: usize) -> f64;

    /// Says how fast one of its outputs is changing, with the inputs and
    /// rates it holds: what a component whose output moves in a straight
    /// line between events -- a battery's voltage -- gives, so that what is
    /// joined to it can follow the line exactly and not only where it was
    /// when the world last held its inputs.
    ///
    /// # Arguments
    ///
    /// * `terminal` - Which, by its place among its type's terminals.
    ///
    /// # Returns
    ///
    /// Its rate, in its terminal's unit a second; nought for an output
    /// that stands still between events, which is most.
    fn rate(&self, terminal: usize) -> f64 {
        let _ = terminal;
        0.0
    }

    /// Takes how fast what is at its inputs is changing, which holds until
    /// it is given them again, as [`Component::hold`] takes the values.
    ///
    /// # Arguments
    ///
    /// * `rates` - One rate for each of its type's terminals, in its unit a
    ///             second: nought for an output and for an input standing
    ///             still. Most components take no notice.
    fn hold_rates(&mut self, rates: &[f64]) {
        let _ = rates;
    }

    /// Says when its behaviour next changes in a way an advance cannot step
    /// across, with the inputs it holds.
    ///
    /// # Arguments
    ///
    /// * `now` - Where it is, in simulated seconds.
    ///
    /// # Returns
    ///
    /// When, in simulated seconds, or `None` for nothing it can foresee.
    /// Most components have none: their arithmetic is one closed form
    /// whatever their state.
    fn next_event(&self, now: f64) -> Option<f64> {
        let _ = now;
        None
    }

    /// Lets the event it foresaw happen, having been advanced to it.
    ///
    /// # Arguments
    ///
    /// * `at` - When, in simulated seconds.
    fn event(&mut self, at: f64) {
        let _ = at;
    }

    /// Moves a control a person works by hand in tcs-sim's Controls and
    /// displays pane: a switch thrown, a selector turned, a slider dragged.
    /// Nothing in the model or the vehicle calls it, which is what makes it
    /// a control.
    ///
    /// # Arguments
    ///
    /// * `position` - Where it is moved to: nought for off and one for on,
    ///                for a toggle switch; the index of its position, for a
    ///                selector switch. A place it has not is ignored.
    fn by_hand(&mut self, position: usize) {
        let _ = position;
    }
    /// Says where a control a person works by hand is, as
    /// [`Component::by_hand`] takes it.
    ///
    /// # Returns
    ///
    /// Its position: nought for anything that is not a control.
    fn position(&self) -> usize {
        0
    }
    /// Some of the records an output of the records kind sends, as the
    /// inputs it holds have it: a lander's sky.
    ///
    /// # Arguments
    ///
    /// * `terminal` - Which, by its place among its type's terminals.
    /// * `from`     - The first record wanted, counting round: the one after
    ///                the last is the first again.
    /// * `most`     - How many are wanted at most.
    /// * `out`      - Where their bytes are put, after what is there.
    ///
    /// # Returns
    ///
    /// How many records it has in all, nought where it has none to send:
    /// none at all, or none while they are quenched. Most components have
    /// no records.
    fn records(
        &self,
        terminal: usize,
        from: usize,
        most: usize,
        out: &mut Vec<u8>,
    ) -> usize {
        let _ = (terminal, from, most, out);
        0
    }
}

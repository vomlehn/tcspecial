//! What a ground station's plot draws behind a thermostat's readings, and the
//! scale it draws them on: the rules, said once here, that tcs-moc's plot
//! window and the Python ground stations' (through `tcsprotocol._rust.band`)
//! both draw by.
//!
//! A thermostat holds a reading within `half_band` H of its `setpoint` S. Its
//! band is drawn as five regions: within H of S, where it is held; a further
//! H either side, high and low; and beyond, too high and too low. The edges
//! between them are [`edges`].
//!
//! The ground may send a thermostat a new setpoint or half band. Its band is
//! drawn about each [`Setting`] from when the MOC sent it, so that what was
//! drawn before stays as it was: a [`Settings`] keeps them, and
//! [`Settings::pieces`] says which stretch of time each held for. What is
//! drawn is what the MOC sent, not what the vehicle took: the readings say
//! whether it holds them to it. Nothing is drawn past now.
//!
//! Times are generic, so that tcs-moc can give `Instant`s and Python whole
//! nanoseconds.

use std::collections::VecDeque;

use tcsprotocol::graph::units::input_unit;
use tcsprotocol::graph::Graph;
use tcsprotocol::node::vehicle::compute::{params_of, Computation};
use tcsprotocol::unit::Unit;

/// How many settings a thermostat keeps: what it was configured with and the
/// changes the ground has sent since. Past that the oldest is let go, and
/// the one after it is drawn from the left edge, which is only wrong for a
/// span reaching back past that many changes. Fixed, so that keeping them
/// allocates nothing once a plot is set up.
pub const SETTINGS: usize = 32;

/// What a thermostat holds a reading to from a moment on: its setpoint and
/// half band, as configured or as the ground last sent them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Setting<T> {
    /// When the ground sent it, or `None` for the configured one, which
    /// holds from before anything was heard.
    pub from: Option<T>,
    /// The setpoint.
    pub setpoint: f64,
    /// The half band, more than nought.
    pub half: f64,
}

impl<T: Copy> Setting<T> {
    /// The band's edges while it holds: see [`edges`].
    ///
    /// # Returns
    ///
    /// The four edges.
    pub fn edges(&self) -> [f64; 4] {
        edges(self.setpoint, self.half)
    }

    /// This setting with one attribute changed, as the ground sent it.
    ///
    /// # Arguments
    ///
    /// * `at`        - When it was sent.
    /// * `attribute` - What was set: `setpoint` or `half_band`.
    /// * `value`     - Its new value, in the unit the thermostat reads.
    ///
    /// # Returns
    ///
    /// The setting from `at`, or `None` where nothing that is drawn
    /// changed: another attribute, a value that is not finite, or a half
    /// band of nought or less, which cannot be drawn and which the vehicle
    /// refuses.
    pub fn changed(
        &self,
        at: T,
        attribute: &str,
        value: f64,
    ) -> Option<Setting<T>> {
        let mut now = Setting {
            from: Some(at),
            ..*self
        };
        match attribute {
            "setpoint" if value.is_finite() => now.setpoint = value,
            "half_band" if value.is_finite() && value > 0.0 => now.half = value,
            _ => return None,
        }
        Some(now)
    }
}

/// A band's edges, from the top down: S + 2H, where too high begins; S + H,
/// where high begins; S - H, where low begins; and S - 2H, where too low
/// begins.
///
/// # Arguments
///
/// * `setpoint` - S.
/// * `half`     - H.
///
/// # Returns
///
/// The four edges.
pub fn edges(setpoint: f64, half: f64) -> [f64; 4] {
    let (s, h) = (setpoint, half);
    [s + 2.0 * h, s + h, s - h, s - 2.0 * h]
}

/// A thermostat's settings over time, oldest first, never empty, at most
/// [`SETTINGS`].
#[derive(Debug, Clone)]
pub struct Settings<T> {
    /// The settings, the configured one first until it is let go.
    kept: VecDeque<Setting<T>>,
}

impl<T: Copy + Ord> Settings<T> {
    /// A thermostat's settings as it was configured.
    ///
    /// # Arguments
    ///
    /// * `setpoint` - Its configured setpoint.
    /// * `half`     - Its configured half band.
    ///
    /// # Returns
    ///
    /// The settings, the configured one alone.
    pub fn of(setpoint: f64, half: f64) -> Settings<T> {
        let mut kept = VecDeque::with_capacity(SETTINGS);
        kept.push_back(Setting {
            from: None,
            setpoint,
            half,
        });
        Settings { kept }
    }

    /// Settings kept elsewhere, such as in Python, taken back: the last
    /// [`SETTINGS`] of them, the first of those drawn from the left edge.
    ///
    /// # Arguments
    ///
    /// * `settings` - The settings, oldest first.
    ///
    /// # Returns
    ///
    /// The settings, or `None` for none.
    pub fn from_kept(
        settings: impl IntoIterator<Item = Setting<T>>,
    ) -> Option<Settings<T>> {
        let mut kept: VecDeque<Setting<T>> = VecDeque::with_capacity(SETTINGS);
        for setting in settings {
            kept.push_back(setting);
            if kept.len() > SETTINGS {
                kept.pop_front();
            }
        }
        kept.front_mut()?.from = None;
        Some(Settings { kept })
    }

    /// The settings, oldest first.
    ///
    /// # Returns
    ///
    /// Each.
    pub fn iter(&self) -> impl Iterator<Item = &Setting<T>> {
        self.kept.iter()
    }

    /// The setting it holds to now: the last the ground sent, or the one it
    /// was configured with.
    ///
    /// # Returns
    ///
    /// The setting.
    pub fn latest(&self) -> Setting<T> {
        // Never empty: made with one, and one is let go only as another is
        // kept.
        self.kept.back().copied().unwrap_or(Setting {
            from: None,
            setpoint: f64::NAN,
            half: f64::NAN,
        })
    }

    /// Takes a setting the ground sent: see [`Setting::changed`].
    ///
    /// # Arguments
    ///
    /// * `at`        - When it was sent.
    /// * `attribute` - What was set.
    /// * `value`     - Its new value.
    ///
    /// # Returns
    ///
    /// Whether it was kept: false where nothing drawn changed.
    pub fn record(&mut self, at: T, attribute: &str, value: f64) -> bool {
        let Some(now) = self.latest().changed(at, attribute, value) else {
            return false;
        };
        if self.kept.len() == SETTINGS {
            self.kept.pop_front();
            if let Some(oldest) = self.kept.front_mut() {
                oldest.from = None;
            }
        }
        self.kept.push_back(now);
        true
    }

    /// Hands each setting to be drawn, with the stretch of time it held for
    /// within a plot: from when it was sent, or the left edge, to the next,
    /// or now. A stretch the plot does not show is left out.
    ///
    /// # Arguments
    ///
    /// * `left`  - The plot's left edge.
    /// * `now`   - The time it is drawn at: nothing is drawn past it.
    /// * `visit` - Called with each stretch's start, its end and the
    ///             setting.
    pub fn pieces(
        &self,
        left: T,
        now: T,
        mut visit: impl FnMut(T, T, &Setting<T>),
    ) {
        let mut settings = self.kept.iter().peekable();
        while let Some(setting) = settings.next() {
            let start = setting.from.map_or(left, |from| from.max(left));
            let end = settings
                .peek()
                .and_then(|next| next.from)
                .map_or(now, |next| next.min(now));
            if end > start {
                visit(start, end, setting);
            }
        }
    }
}

/// A thermostat a configuration has, as its plot draws it.
#[derive(Debug, Clone, PartialEq)]
pub struct Thermostat {
    /// The node's name.
    pub name: String,
    /// The unit of the values it reads, which its setpoint is in.
    pub unit: Unit,
    /// Its configured setpoint.
    pub setpoint: f64,
    /// Its configured half band, more than nought.
    pub half: f64,
}

/// Every thermostat a configuration has whose readings' unit is settled, in
/// order of name. One the checking refuses is refused before a plot is made;
/// one not settled here is not drawn.
///
/// # Arguments
///
/// * `graph` - The configuration.
///
/// # Returns
///
/// The thermostats.
pub fn thermostats(graph: &Graph) -> Vec<Thermostat> {
    let mut found: Vec<Thermostat> = graph
        .nodes
        .iter()
        .filter(|node| node.node_type == "compute")
        .filter_map(|node| {
            let Ok(Computation::Thermostat(params)) =
                params_of(&node.name, &node.attributes)
            else {
                return None;
            };
            Some(Thermostat {
                name: node.name.clone(),
                unit: input_unit(graph, &node.name)?,
                setpoint: params.setpoint,
                half: params.half_band,
            })
        })
        .collect();
    found.sort_by(|a, b| a.name.cmp(&b.name));
    found
}

/// The band drawn behind a plot's panel: that of the thermostat with the
/// highest setpoint among those that read values in the panel's unit. With
/// staged heating that is the first stage, whose band is the comfort band;
/// a later stage, set lower, comes on only when the first cannot hold it.
/// Of two with one setpoint, the first.
///
/// # Arguments
///
/// * `setpoints` - Each thermostat reading the unit, by its place among the
///                 plot's thermostats, with its setpoint.
///
/// # Returns
///
/// The chosen thermostat's place, or `None` for none.
pub fn chosen(
    setpoints: impl IntoIterator<Item = (usize, f64)>,
) -> Option<usize> {
    let mut chosen: Option<(usize, f64)> = None;
    for (i, setpoint) in setpoints {
        if chosen.is_none_or(|(_, was)| setpoint > was) {
            chosen = Some((i, setpoint));
        }
    }
    chosen.map(|(i, _)| i)
}

/// A panel's scale: its top and bottom, and the step between its ticks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scale {
    /// The value at the top of the panel, a tick.
    pub top: f64,
    /// The value at the bottom, a tick.
    pub bottom: f64,
    /// Between ticks: one, two or five of a power of ten.
    pub step: f64,
}

impl Scale {
    /// The scale that shows everything from `low` to `high` with a little
    /// room either side, its ends on ticks one, two or five of a power of
    /// ten apart, as many as there is room for up to `steps`: fewer and the
    /// rounding out to the next tick can leave half the panel empty.
    ///
    /// # Arguments
    ///
    /// * `low`   - The lowest value it must show.
    /// * `high`  - The highest.
    /// * `steps` - The most steps between ticks there is room for, one at
    ///             least.
    ///
    /// # Returns
    ///
    /// The scale.
    pub fn of(low: f64, high: f64, steps: usize) -> Scale {
        // One value alone is shown with a tenth of itself either side, or a
        // whole one either side of nought.
        let (low, high) = if high - low > f64::EPSILON * high.abs().max(1.0) {
            (low, high)
        } else {
            let pad = if low == 0.0 { 1.0 } else { low.abs() * 0.1 };
            (low - pad, high + pad)
        };
        let room = (high - low) * 0.05;
        // Two at least: values either side of nought are a tick below it
        // and a tick above, however big the step.
        let steps = steps.max(2) as f64;
        let mut step = nice((high - low + 2.0 * room) / steps);
        let mut scale = Scale::around(low, high, room, step);
        // Rounding out to a tick at each end can add a step at each; where
        // that is more than there is room for, the next step up. Each try
        // at least doubles the step, so a few dozen reach any range a
        // double holds, and the tries are bounded all the same.
        for _ in 0..64 {
            if ((scale.top - scale.bottom) / step).round() <= steps {
                break;
            }
            step = nice(step * 1.01);
            scale = Scale::around(low, high, room, step);
        }
        scale
    }

    /// The scale with ticks `step` apart whose ends are the ticks beyond
    /// `low` and `high` with `room` either side.
    ///
    /// # Arguments
    ///
    /// * `low`  - The lowest value it must show.
    /// * `high` - The highest.
    /// * `room` - How much more it shows either side.
    /// * `step` - Between ticks.
    ///
    /// # Returns
    ///
    /// The scale.
    fn around(low: f64, high: f64, room: f64, step: f64) -> Scale {
        Scale {
            top: ((high + room) / step).ceil() * step,
            bottom: ((low - room) / step).floor() * step,
            step,
        }
    }

    /// How many steps there are between its top and its bottom.
    ///
    /// # Returns
    ///
    /// The count; there is a tick more than it.
    pub fn steps(&self) -> usize {
        ((self.top - self.bottom) / self.step).round() as usize
    }

    /// The value of a tick, counted from the top, never minus nought.
    ///
    /// # Arguments
    ///
    /// * `k` - The tick, nought at the top.
    ///
    /// # Returns
    ///
    /// Its value.
    pub fn tick(&self, k: usize) -> f64 {
        let value = self.top - k as f64 * self.step;
        if value.abs() < self.step * 1e-6 {
            0.0
        } else {
            value
        }
    }

    /// How many decimal places a tick is written with: as many as the step
    /// needs, and no more.
    ///
    /// # Returns
    ///
    /// The places.
    pub fn places(&self) -> usize {
        (-self.step.log10().floor()).max(0.0) as usize
    }
}

/// The step of one, two or five of a power of ten at least as big as `x`.
///
/// # Arguments
///
/// * `x` - The least the step may be, more than nought.
///
/// # Returns
///
/// The step.
pub fn nice(x: f64) -> f64 {
    let power = 10f64.powf(x.log10().floor());
    [1.0, 2.0, 5.0]
        .into_iter()
        .map(|m| m * power)
        .find(|&step| step >= x)
        .unwrap_or(10.0 * power)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A band's edges are the setpoint plus and minus one and two half
    /// bands, from the top down.
    #[test]
    fn a_band_has_four_edges() {
        assert_eq!(edges(293.0, 2.0), [297.0, 295.0, 291.0, 289.0]);
    }

    /// Each setting is drawn from when it was sent, or the left edge, to
    /// the next or now; a stretch wholly before the left edge, or one that
    /// has not begun, is not drawn.
    #[test]
    fn each_setting_is_drawn_for_its_stretch() {
        let mut settings = Settings::<u64>::of(293.0, 2.0);
        assert!(settings.record(20, "setpoint", 300.0));
        assert!(settings.record(30, "half_band", 3.0));
        let mut drawn = Vec::new();
        settings.pieces(10, 40, |start, end, s| {
            drawn.push((start, end, s.setpoint, s.half))
        });
        assert_eq!(
            drawn,
            vec![
                (10, 20, 293.0, 2.0),
                (20, 30, 300.0, 2.0),
                (30, 40, 300.0, 3.0)
            ]
        );
        drawn.clear();
        settings.pieces(25, 28, |start, end, s| {
            drawn.push((start, end, s.setpoint, s.half))
        });
        assert_eq!(drawn, vec![(25, 28, 300.0, 2.0)]);
    }

    /// A setting of another attribute, of a value that is not finite, or of
    /// a half band of nought, changes nothing.
    #[test]
    fn only_a_drawable_setting_is_kept() {
        let mut settings = Settings::<u64>::of(293.0, 2.0);
        assert!(!settings.record(1, "colour", 5.0));
        assert!(!settings.record(1, "setpoint", f64::NAN));
        assert!(!settings.record(1, "half_band", 0.0));
        assert!(!settings.record(1, "half_band", -1.0));
        assert_eq!(settings.iter().count(), 1);
    }

    /// Past [`SETTINGS`], the oldest is let go and the next drawn from the
    /// left edge.
    #[test]
    fn the_last_settings_are_kept() {
        let mut settings = Settings::<u64>::of(290.0, 2.0);
        for i in 1..=SETTINGS as u64 + 4 {
            settings.record(i, "setpoint", 290.0 + i as f64);
        }
        assert_eq!(settings.iter().count(), SETTINGS);
        assert_eq!(settings.iter().next().map(|s| s.from), Some(None));
        assert_eq!(settings.latest().setpoint, 290.0 + (SETTINGS + 4) as f64);
        let again = Settings::from_kept(
            settings.iter().copied().chain(settings.iter().copied()),
        )
        .expect("settings");
        assert_eq!(again.iter().count(), SETTINGS);
        assert_eq!(again.iter().next().map(|s| s.from), Some(None));
    }

    /// The band chosen is the highest setpoint's, the first of two equal.
    #[test]
    fn the_highest_setpoint_is_chosen() {
        assert_eq!(chosen([(0, 290.0), (1, 293.0), (2, 293.0)]), Some(1));
        assert_eq!(chosen([]), None);
    }

    /// A scale's ends are ticks a nice step apart about what it shows, and
    /// one value alone is shown with room either side.
    #[test]
    fn a_scale_is_nice() {
        let scale = Scale::of(0.0, 10.0, 5);
        assert_eq!(
            scale,
            Scale {
                top: 15.0,
                bottom: -5.0,
                step: 5.0
            }
        );
        assert_eq!(scale.steps(), 4);
        assert_eq!(scale.tick(3), 0.0);
        assert_eq!(scale.places(), 0);
        assert_eq!(Scale::of(0.0, 0.1, 5).places(), 2);
        assert_eq!(nice(3.0), 5.0);
        assert_eq!(nice(0.11), 0.2);
    }
}

//! The sun: the light on the vehicle, through an orbit or a day.
//!
//! Its terminals are `tcsprotocol::node::physical::sun`'s: `light`, a
//! ratio, the sunlight on a face square to the Sun, and `overhead`, the
//! light on a level face of a body's surface.
//!
//! In orbit the light changes all at once, twice an orbit, and between the
//! two it does not change at all. So the sun is a component of events: it
//! knows when it next goes into shadow or comes out, says so as its next
//! event, and changes when the world reaches it. Nothing is stepped across,
//! and the moment of each change is exact however seldom the world is asked
//! about. Between bodies it is never in shadow, and has no events.
//!
//! # On a surface
//!
//! Experimental and provisional: see
//! `tcsprotocol::node::physical::provisional`. The Sun rises and sets, each
//! an event at its exact moment, worked out from the latitude and the
//! season. Between the two its elevation climbs and falls, and `overhead`
//! with it, which is a curve and not a step: it is held as a staircase, a
//! step each [`STEPS`]th of a day, at its value half way through the step.
//! The steps fall at moments fixed by the day, not by when the world is
//! asked, so what a sensor reads is the same however often it reads.

use std::f64::consts::TAU;

use tcsprotocol::node::physical::sun::{Resolved, Surface};

use super::component::Component;

/// Its terminals' places, in `tcsprotocol::node::physical::sun::TERMINALS`'s
/// order, which a test holds this to.
pub const LIGHT: usize = 0;
pub const OVERHEAD: usize = 1;

/// How many steps `overhead` takes in a day: a degree of the Sun's turn
/// each, four minutes of an Earth day and two hours of the Moon's.
pub const STEPS: f64 = 360.0;

/// The sun of the world.
#[derive(Debug)]
pub struct Sun {
    /// The light on a face square to the Sun, out of shadow, as a ratio.
    bright: f64,
    /// How long the sunlit part of an orbit lasts, in seconds.
    sunlit: f64,
    /// How long the shadowed part lasts, in seconds; nought for an orbit
    /// always in sunlight, which has no events.
    shadowed: f64,
    /// Where it stands, on a surface; `None` in orbit or between bodies.
    surface: Option<Day>,
    /// Whether it is in sunlight.
    lit: bool,
    /// The light on a level face, held for this step.
    overhead: f64,
    /// When, in simulated seconds, it next changes.
    next: f64,
}

/// A day on a surface, as the sun works it out.
#[derive(Debug, Clone, Copy)]
struct Day {
    figures: Surface,
    /// The fraction of the day from midnight at simulated time nought.
    start: f64,
    /// The hour angle the Sun rises and sets at, in radians, after and
    /// before noon; `None` on a day it never sets or never rises.
    horizon: Option<f64>,
}

impl Day {
    /// The Sun's hour angle at a moment: nought at noon.
    ///
    /// # Arguments
    ///
    /// * `t` - Simulated seconds.
    ///
    /// # Returns
    ///
    /// Radians, from nought up to a whole turn.
    fn hour_angle(&self, t: f64) -> f64 {
        (TAU * (t / self.figures.day + self.start - 0.5)).rem_euclid(TAU)
    }

    /// The sine of the Sun's elevation at a moment.
    ///
    /// # Arguments
    ///
    /// * `t` - Simulated seconds.
    ///
    /// # Returns
    ///
    /// Above nought by day.
    fn elevation(&self, t: f64) -> f64 {
        let (phi, delta) = (self.figures.latitude, self.figures.declination);
        phi.sin() * delta.sin()
            + phi.cos() * delta.cos() * self.hour_angle(t).cos()
    }

    /// The next moment after one at which the light changes: the next step
    /// of the staircase, or a sunrise or a sunset before it.
    ///
    /// # Arguments
    ///
    /// * `t` - Simulated seconds.
    ///
    /// # Returns
    ///
    /// Simulated seconds, after `t`.
    fn next_after(&self, t: f64) -> f64 {
        let step = self.figures.day / STEPS;
        // Counted in whole steps, and a moment that is a step to within a
        // rounding error counted as that step: a boundary just reached,
        // divided back, can fall short of its own count, and the next step
        // would then be now, and the world would never move on.
        let mut next = ((t / step + 1e-9).floor() + 1.0) * step;
        if next <= t {
            next += step;
        }
        if let Some(h0) = self.horizon {
            let now = self.hour_angle(t);
            for at in [h0, TAU - h0] {
                let ahead = (at - now).rem_euclid(TAU) / TAU * self.figures.day;
                // A sunrise just passed, found again a rounding error after
                // itself, is not another.
                if ahead > step * 1e-9 && t + ahead < next {
                    next = t + ahead;
                }
            }
        }
        next
    }
}

impl Sun {
    /// Makes the sun, as far round its orbit or its day as its figures say
    /// it starts.
    ///
    /// # Arguments
    ///
    /// * `figures` - What the model says of it.
    ///
    /// # Returns
    ///
    /// The sun at simulated time nought.
    pub fn new(figures: Resolved) -> Sun {
        if let Some(surface) = figures.surface {
            let (phi, delta) = (surface.latitude, surface.declination);
            let cos_h0 = -phi.tan() * delta.tan();
            let day = Day {
                figures: surface,
                start: figures.start,
                horizon: (cos_h0.abs() < 1.0).then(|| cos_h0.acos()),
            };
            let mut sun = Sun {
                bright: figures.light,
                sunlit: 0.0,
                shadowed: 0.0,
                surface: Some(day),
                lit: false,
                overhead: 0.0,
                next: 0.0,
            };
            sun.on_surface_from(0.0);
            return sun;
        }
        let period = figures.period.as_secs_f64();
        let sunlit = (1.0 - figures.eclipse) * period;
        let at = figures.start * period;
        let lit = at < sunlit;
        Sun {
            bright: figures.light,
            sunlit,
            shadowed: figures.eclipse * period,
            surface: None,
            lit,
            overhead: 0.0,
            next: if lit { sunlit - at } else { period - at },
        }
    }

    /// Sets what a sun on a surface gives from a moment to its next change:
    /// its light and its overhead half way between the two, which is the
    /// staircase's step.
    ///
    /// # Arguments
    ///
    /// * `at` - Simulated seconds: now.
    fn on_surface_from(&mut self, at: f64) {
        let Some(day) = self.surface else { return };
        self.next = day.next_after(at);
        let middle = day.elevation((at + self.next) / 2.0);
        self.lit = middle > 0.0;
        self.overhead = self.bright * middle.max(0.0);
    }
}

impl Component for Sun {
    fn hold(&mut self, _inputs: &[f64]) {}

    fn advance(&mut self, _from: f64, _to: f64) {}

    fn output(&self, terminal: usize) -> f64 {
        match terminal {
            LIGHT if self.lit => self.bright,
            OVERHEAD => self.overhead,
            _ => 0.0,
        }
    }

    fn next_event(&self, _now: f64) -> Option<f64> {
        (self.surface.is_some() || self.shadowed > 0.0).then_some(self.next)
    }

    fn event(&mut self, at: f64) {
        if self.surface.is_some() {
            self.on_surface_from(at);
            return;
        }
        self.lit = !self.lit;
        self.next += if self.lit { self.sunlit } else { self.shadowed };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tcsos::time::Duration;
    use tcsprotocol::node::physical::sun::TERMINALS;

    /// The place here is the type's.
    #[test]
    fn the_terminal_is_the_types() {
        assert_eq!(TERMINALS[LIGHT].name, "light");
        assert_eq!(TERMINALS[OVERHEAD].name, "overhead");
    }

    /// A hundred second orbit, forty in shadow: lit for sixty, dark for
    /// forty, and round again, each change foreseen.
    #[test]
    fn it_goes_into_shadow_and_out_as_its_orbit_says() {
        let mut sun = Sun::new(Resolved {
            period: Duration::from_secs(100),
            eclipse: 0.4,
            start: 0.0,
            light: 1.0,
            ..Resolved::default()
        });
        let mut seen = Vec::new();
        for _ in 0..4 {
            seen.push((sun.output(LIGHT), sun.next_event(0.0)));
            let at = sun.next_event(0.0).expect("an event");
            sun.event(at);
        }
        assert_eq!(
            seen,
            [
                (1.0, Some(60.0)),
                (0.0, Some(100.0)),
                (1.0, Some(160.0)),
                (0.0, Some(200.0))
            ]
        );
    }

    /// Started in shadow, it comes out at the end of the orbit; with no
    /// eclipse, it is lit for ever and foresees nothing.
    #[test]
    fn it_starts_where_its_orbit_says() {
        let dark = Sun::new(Resolved {
            period: Duration::from_secs(100),
            eclipse: 0.4,
            start: 0.75,
            light: 1.0,
            ..Resolved::default()
        });
        assert_eq!(dark.output(LIGHT), 0.0);
        assert_eq!(dark.next_event(0.0), Some(25.0));
        let always = Sun::new(Resolved {
            period: Duration::from_secs(100),
            eclipse: 0.0,
            start: 0.0,
            light: 1.0,
            ..Resolved::default()
        });
        assert_eq!(always.output(LIGHT), 1.0);
        assert_eq!(always.next_event(0.0), None);
    }

    /// Further from the Sun, the light is less by the square of the
    /// distance, and between bodies it never changes.
    #[test]
    fn the_light_is_what_the_distance_leaves() {
        let mars = Sun::new(Resolved {
            period: Duration::from_secs(1),
            light: 0.43,
            ..Resolved::default()
        });
        assert_eq!(mars.output(LIGHT), 0.43);
        assert_eq!(mars.next_event(0.0), None);
    }

    /// At the equator at an equinox, the Sun rises at six and sets at
    /// eighteen of a twenty-four second day, each change exact, and
    /// overhead climbs and falls by steps between, highest about noon.
    #[test]
    fn on_a_surface_it_rises_and_sets_on_time() {
        let mut sun = Sun::new(Resolved {
            period: Duration::from_secs(24),
            start: 0.0,
            light: 1.0,
            surface: Some(Surface {
                day: 24.0,
                latitude: 0.0,
                declination: 0.0,
            }),
            ..Resolved::default()
        });
        assert_eq!(sun.output(LIGHT), 0.0, "midnight is dark");
        let mut changes = Vec::new();
        let mut highest = (0.0, 0.0);
        let mut at = 0.0;
        while at < 24.0 {
            let lit = sun.output(LIGHT);
            at = sun.next_event(at).expect("a day has events");
            sun.event(at);
            if sun.output(LIGHT) != lit {
                changes.push(at);
            }
            if sun.output(OVERHEAD) > highest.1 {
                highest = (at, sun.output(OVERHEAD));
            }
        }
        assert_eq!(changes.len(), 2, "{changes:?}");
        assert!((changes[0] - 6.0).abs() < 1e-9, "{changes:?}");
        assert!((changes[1] - 18.0).abs() < 1e-9, "{changes:?}");
        assert!((highest.0 - 12.0).abs() < 0.1, "{highest:?}");
        assert!(highest.1 > 0.999, "{highest:?}");
    }

    /// Near a pole in its summer, the Sun never sets, and overhead stays
    /// low and above nought all day.
    #[test]
    fn near_a_pole_in_summer_it_never_sets() {
        let mut sun = Sun::new(Resolved {
            period: Duration::from_secs(24),
            light: 1.0,
            surface: Some(Surface {
                day: 24.0,
                latitude: 85f64.to_radians(),
                declination: 20f64.to_radians(),
            }),
            ..Resolved::default()
        });
        let mut at = 0.0;
        while at < 24.0 {
            assert_eq!(sun.output(LIGHT), 1.0);
            let overhead = sun.output(OVERHEAD);
            assert!(overhead > 0.0 && overhead < 0.5, "{overhead}");
            at = sun.next_event(at).expect("steps");
            sun.event(at);
        }
    }
}

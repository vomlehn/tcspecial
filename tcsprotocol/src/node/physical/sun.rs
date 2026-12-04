//! The sun: what light falls on the vehicle, through its orbit or its day.
//!
//! It gives out `light`, a ratio: the sunlight on a face square to the Sun,
//! as a fraction of the Sun's at one astronomical unit, and nought in
//! shadow. An orbit of `period` spends `eclipse` of itself in shadow, a low
//! orbit a third or so, and the change between the two is sudden, the
//! penumbra lasting seconds of an orbit's ninety minutes. So each change is
//! an event of the world's, foreseen from the orbit: the arithmetic is
//! tcs-sim's `physical::sun`.
//!
//! It starts at the beginning of the sunlit part of its orbit, or `start`
//! of the way round from it.
//!
//! # Where the vehicle is
//!
//! Experimental and provisional -- see [`super::provisional`] -- a sun may
//! say more of where the vehicle is:
//!
//! * its `distance` from the Sun, or the `body` it is at, which gives that
//!   body's: the light is then the inverse square of the distance, 0.43 at
//!   Mars. A sun saying neither is at one astronomical unit, so a model
//!   written before gives the light it gave, one;
//! * in orbit round a body, the orbit's `altitude` and `beta` angle, from
//!   which its period and its eclipse are worked out rather than stated;
//! * on a body's surface, its `latitude`, and the Sun's `declination`, the
//!   season: the day is then the body's, or `day`, and the sun gives out
//!   `overhead` too, the light on a level face, which follows the Sun's
//!   elevation;
//! * between bodies, with no orbit and no surface, a sun that is never
//!   eclipsed.

use tcsos::time::Duration;

use serde::{Deserialize, Serialize};

use super::bodies::{self, Body};
use super::setting::{positive, quantity, time_of};
use super::terminal::{Kind, Terminal};
use crate::sim_config::blank_is_unstated;
use crate::unit::Unit;

/// Its terminals.
pub const TERMINALS: &[Terminal] = &[
    Terminal::output("light", Kind::Value(Unit::Ratio)),
    Terminal::output("overhead", Kind::Value(Unit::Ratio)),
];

/// Everything it states, by the name a file writes, the
/// `component` naming it apart: the one list, from which an editor builds
/// its form.
pub const SETTINGS: &[&str] = &[
    "period",
    "eclipse",
    "start",
    "distance",
    "body",
    "altitude",
    "beta",
    "latitude",
    "declination",
    "day",
];

/// The settings that are experimental and provisional: see
/// [`super::provisional`].
pub const PROVISIONAL: &[&str] = &[
    "distance",
    "body",
    "altitude",
    "beta",
    "latitude",
    "declination",
    "day",
];

/// The sun, as a physical model states it.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Sun {
    /// What it is called, which is how a connection or a simulated device
    /// names it.
    #[serde(rename = "component")]
    pub name: String,
    /// How long one orbit takes, as a length of time: `"90 min"`. Required
    /// in an orbit whose altitude is not stated.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub period: Option<String>,
    /// How much of an orbit is in shadow, as a fraction, written bare:
    /// `"0.35"`. Nought is an orbit always in sunlight. Required with
    /// `period`.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub eclipse: Option<String>,
    /// How far round the orbit it starts, from the start of its sunlight,
    /// or on a surface how far through the day, from midnight, as a
    /// fraction, written bare. Unstated is nought in orbit and a half,
    /// noon, on a surface.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub start: Option<String>,
    /// Its distance from the Sun, in astronomical units: `"1.52 AU"`.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub distance: Option<String>,
    /// The body it orbits or stands on: `mars`. See [`bodies::BODIES`].
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub body: Option<String>,
    /// The orbit's height above the body's surface: `"420 km"`.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub altitude: Option<String>,
    /// The angle between the orbit's plane and the direction of the Sun,
    /// in degrees: `"30 deg"`.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub beta: Option<String>,
    /// On a body's surface, how far north of its equator: `"-85 deg"`.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub latitude: Option<String>,
    /// On a surface, how far north of the equator the Sun is overhead at
    /// noon, the season, in degrees. Unstated is nought.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub declination: Option<String>,
    /// On a surface, how long a day is, noon to noon, where the body's is
    /// not the one wanted.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub day: Option<String>,
}

/// An orbit's shape, where the sun states it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Orbit {
    /// The body's radius, in metres.
    pub radius: f64,
    /// Its height above the surface, in metres.
    pub altitude: f64,
    /// The angle between its plane and the Sun, in radians.
    pub beta: f64,
}

/// Where on a body's surface, where the sun stands on one.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Surface {
    /// How long a day is, noon to noon, in seconds.
    pub day: f64,
    /// How far north of the equator, in radians.
    pub latitude: f64,
    /// How far north of the equator the Sun is, in radians.
    pub declination: f64,
}

/// The sun with its figures read.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Resolved {
    pub period: Duration,
    /// The fraction of an orbit in shadow, from nought up to but not one.
    pub eclipse: f64,
    /// The fraction of an orbit it starts at, from nought up to but not
    /// one; on a surface, the fraction of the day from midnight.
    pub start: f64,
    /// The sunlight on a face square to the Sun out of shadow, as a
    /// fraction of the Sun's at one astronomical unit.
    pub light: f64,
    /// Its distance from the Sun, in astronomical units.
    pub distance: f64,
    /// The body it is at, if it says.
    pub body: Option<&'static Body>,
    /// Its orbit's shape, where it states one.
    pub orbit: Option<Orbit>,
    /// Where it stands, on a surface.
    pub surface: Option<Surface>,
}

impl Resolved {
    /// What is wrong with joining something to one of its terminals: only a
    /// sun on a body's surface has a level face for `overhead` to light.
    ///
    /// # Arguments
    ///
    /// * `terminal` - The terminal joined, by name.
    ///
    /// # Returns
    ///
    /// What to say, or `None` where the join is one it can take.
    pub fn unlevel(&self, terminal: &str) -> Option<String> {
        (terminal == "overhead" && self.surface.is_none()).then(|| {
            "overhead is the light on a level face of a body's surface, and \
             this sun states no latitude: join light, or state latitude to \
             put the sun on a surface"
                .to_string()
        })
    }
}

impl Sun {
    /// The experimental and provisional settings it states, each in words.
    ///
    /// # Returns
    ///
    /// Them, in [`PROVISIONAL`]'s order.
    pub fn provisional(&self) -> Vec<String> {
        let said = [
            &self.distance,
            &self.body,
            &self.altitude,
            &self.beta,
            &self.latitude,
            &self.declination,
            &self.day,
        ];
        PROVISIONAL
            .iter()
            .zip(said)
            .filter(|(_, said)| said.is_some())
            .map(|(name, _)| format!("a sun's {name}"))
            .collect()
    }

    /// Reads its figures.
    ///
    /// # Returns
    ///
    /// Them.
    ///
    /// # Errors
    ///
    /// What is wrong with the first that does not read, naming it: an
    /// eclipse or a start that is not a fraction, a body TCS does not know,
    /// an orbit stated two ways, or one of an orbit's figures without the
    /// rest.
    pub fn resolve(&self) -> Result<Resolved, String> {
        let fraction = |what: &str, said: &str| {
            let value = quantity(what, said, None)?;
            if (0.0..1.0).contains(&value) {
                Ok(value)
            } else {
                Err(format!(
                    "{what}: {value} is not a fraction: it is from nought \
                     up to but not one"
                ))
            }
        };
        let degrees = |what: &str, said: &str, most: f64| {
            let value = quantity(what, said, Some("deg"))?;
            if value.abs() <= most {
                Ok(value.to_radians())
            } else {
                Err(format!(
                    "{what}: {value} deg is not between -{most} and {most} \
                     degrees"
                ))
            }
        };
        let body = self.body.as_deref().map(bodies::body).transpose()?;
        let distance = match (&self.distance, body) {
            (Some(said), _) => positive("distance", said, Some("AU"))?,
            (None, Some(body)) => body.distance,
            (None, None) => 1.0,
        };
        let start = |default: f64| match &self.start {
            None => Ok(default),
            Some(said) => fraction("start", said),
        };
        let mut resolved = Resolved {
            light: 1.0 / (distance * distance),
            distance,
            body,
            ..Resolved::default()
        };

        // On a surface.
        if let Some(latitude) = &self.latitude {
            for (name, said) in [
                ("period", &self.period),
                ("eclipse", &self.eclipse),
                ("altitude", &self.altitude),
                ("beta", &self.beta),
            ] {
                if said.is_some() {
                    return Err(format!(
                        "{name} is an orbit's, and latitude puts this sun on \
                         a body's surface: state one or the other"
                    ));
                }
            }
            let day = match (&self.day, body) {
                (Some(said), _) => time_of("day", said)?.as_secs_f64(),
                (None, Some(body)) => body.day,
                (None, None) => {
                    return Err("latitude puts this sun on a body's surface, \
                                and neither body nor day says how long its \
                                day is: state body, such as moon, or day"
                        .to_string())
                }
            };
            let declination = match &self.declination {
                Some(said) => degrees("declination", said, 90.0)?,
                None => 0.0,
            };
            resolved.surface = Some(Surface {
                day,
                latitude: degrees("latitude", latitude, 90.0)?,
                declination,
            });
            resolved.period = Duration::from_secs_f64(day);
            resolved.start = start(0.5)?;
            return Ok(resolved);
        }
        for (name, said) in
            [("declination", &self.declination), ("day", &self.day)]
        {
            if said.is_some() {
                return Err(format!(
                    "{name} is a surface's, and this sun states no latitude: \
                     state latitude to put it on a body's surface"
                ));
            }
        }

        // In an orbit whose shape it states.
        if self.altitude.is_some() || self.beta.is_some() {
            let (Some(altitude), Some(beta)) = (&self.altitude, &self.beta)
            else {
                return Err("an orbit's shape is its altitude and its beta \
                            angle together: state both"
                    .to_string());
            };
            if self.period.is_some() || self.eclipse.is_some() {
                return Err("altitude and beta say what the period and the \
                            eclipse are, and the figures could disagree: \
                            leave period and eclipse out"
                    .to_string());
            }
            let Some(body) = body else {
                return Err("altitude and beta are an orbit round a body: \
                            state body, such as earth"
                    .to_string());
            };
            let orbit = Orbit {
                radius: body.radius,
                altitude: positive("altitude", altitude, Some("km"))? * 1e3,
                beta: degrees("beta", beta, 90.0)?,
            };
            let a = orbit.radius + orbit.altitude;
            resolved.period = Duration::from_secs_f64(
                std::f64::consts::TAU * (a * a * a / body.mu).sqrt(),
            );
            resolved.eclipse = eclipse_of(&orbit);
            resolved.orbit = Some(orbit);
            resolved.start = start(0.0)?;
            return Ok(resolved);
        }

        // In an orbit stated by its period and eclipse, or between bodies.
        match (&self.period, &self.eclipse) {
            (Some(period), Some(eclipse)) => {
                resolved.period = time_of("period", period)?;
                resolved.eclipse = fraction("eclipse", eclipse)?;
                resolved.start = start(0.0)?;
                Ok(resolved)
            }
            (None, None) if self.distance.is_some() || body.is_some() => {
                // Between bodies: never eclipsed.
                resolved.period = Duration::from_secs(1);
                Ok(resolved)
            }
            (None, None) => Err("period and eclipse are not stated: a sun \
                                 states its orbit's period and the fraction \
                                 of it in shadow"
                .to_string()),
            (Some(_), None) => Err("eclipse is not stated: period says how \
                                    long an orbit takes, and eclipse how \
                                    much of it is in shadow"
                .to_string()),
            (None, Some(_)) => Err("period is not stated: eclipse is a \
                                    fraction of an orbit, and period says \
                                    how long it is"
                .to_string()),
        }
    }
}

/// The fraction of an orbit in a body's shadow, a cylinder, worked out from
/// the orbit's altitude and beta angle.
///
/// # Arguments
///
/// * `orbit` - The orbit.
///
/// # Returns
///
/// The fraction: nought where the beta angle is past the one beyond which
/// the orbit never meets the shadow.
pub fn eclipse_of(orbit: &Orbit) -> f64 {
    let (r, h) = (orbit.radius, orbit.altitude);
    let beyond = (r / (r + h)).asin();
    if orbit.beta.abs() >= beyond {
        return 0.0;
    }
    let along = (h * h + 2.0 * r * h).sqrt() / ((r + h) * orbit.beta.cos());
    along.clamp(-1.0, 1.0).acos() / std::f64::consts::PI
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reads a sun from its settings, given as `name: value` lines.
    ///
    /// # Arguments
    ///
    /// * `settings` - Each setting's name and value.
    ///
    /// # Returns
    ///
    /// The sun as it reads.
    ///
    /// # Errors
    ///
    /// Why it does not read, as [`Sun::resolve`] says.
    fn sun(settings: &[(&str, &str)]) -> Result<Resolved, String> {
        let said = |name: &str| {
            settings
                .iter()
                .find(|(n, _)| *n == name)
                .map(|(_, v)| v.to_string())
        };
        Sun {
            name: "sun".into(),
            period: said("period"),
            eclipse: said("eclipse"),
            start: said("start"),
            distance: said("distance"),
            body: said("body"),
            altitude: said("altitude"),
            beta: said("beta"),
            latitude: said("latitude"),
            declination: said("declination"),
            day: said("day"),
        }
        .resolve()
    }

    /// A sun written before it could say where it is reads as it did, its
    /// light one, and states nothing provisional.
    #[test]
    fn a_sun_of_period_and_eclipse_reads_as_before() {
        let read = sun(&[("period", "90 min"), ("eclipse", "0.35")])
            .expect("it reads");
        assert_eq!(read.period, Duration::from_secs(5400));
        assert_eq!((read.eclipse, read.start, read.light), (0.35, 0.0, 1.0));
        assert!(read.orbit.is_none() && read.surface.is_none());
    }

    /// The International Space Station's orbit, 420 km up with the Sun in
    /// its plane, is about 92 minutes, 0.39 of it in shadow; at a beta past
    /// about 70 degrees it is never in shadow.
    #[test]
    fn an_orbits_period_and_eclipse_are_worked_out() {
        let iss = sun(&[
            ("body", "earth"),
            ("altitude", "420 km"),
            ("beta", "0 deg"),
        ])
        .expect("it reads");
        let minutes = iss.period.as_secs_f64() / 60.0;
        assert!((minutes - 92.8).abs() < 0.5, "{minutes}");
        assert!((iss.eclipse - 0.387).abs() < 0.005, "{}", iss.eclipse);
        let high = sun(&[
            ("body", "earth"),
            ("altitude", "420 km"),
            ("beta", "75 deg"),
        ])
        .expect("it reads");
        assert_eq!(high.eclipse, 0.0);
    }

    /// The light falls as the inverse square of the distance, given or the
    /// body's.
    #[test]
    fn the_light_falls_with_the_distance() {
        let mars = sun(&[("body", "mars")]).expect("it reads");
        assert!((mars.light - 0.4305).abs() < 0.001, "{}", mars.light);
        assert_eq!(mars.eclipse, 0.0, "between bodies, never in shadow");
        let given = sun(&[("distance", "2 AU")]).expect("it reads");
        assert_eq!(given.light, 0.25);
    }

    /// On a surface, the day is the body's or the one stated, and noon
    /// unless a start says otherwise.
    #[test]
    fn a_sun_on_a_surface_has_the_bodys_day() {
        let moon = sun(&[("body", "moon"), ("latitude", "-85 deg")])
            .expect("it reads");
        let surface = moon.surface.expect("on a surface");
        assert!((surface.day / 86_400.0 - 29.53).abs() < 0.01);
        assert_eq!(moon.start, 0.5);
        let own =
            sun(&[("day", "10 h"), ("latitude", "0 deg")]).expect("it reads");
        assert_eq!(own.surface.expect("on one").day, 36_000.0);
    }

    /// Overhead may be joined only on a surface, where there is a level
    /// face; light anywhere.
    #[test]
    fn overhead_is_a_surfaces() {
        let orbit =
            sun(&[("period", "90 min"), ("eclipse", "0.3")]).expect("it reads");
        let why = orbit.unlevel("overhead").expect("refused");
        assert!(why.contains("states no latitude"), "{why}");
        assert_eq!(orbit.unlevel("light"), None);
        let moon = sun(&[("body", "moon"), ("latitude", "-85 deg")])
            .expect("it reads");
        assert_eq!(moon.unlevel("overhead"), None);
    }

    /// Each way of saying an orbit or a surface wrongly is refused, saying
    /// which.
    #[test]
    fn a_sun_said_two_ways_is_refused() {
        for (settings, says) in [
            (
                &[("body", "earth"), ("altitude", "400 km")][..],
                "state both",
            ),
            (
                &[
                    ("body", "earth"),
                    ("altitude", "400 km"),
                    ("beta", "0 deg"),
                    ("period", "90 min"),
                    ("eclipse", "0.3"),
                ],
                "leave period and eclipse out",
            ),
            (&[("altitude", "400 km"), ("beta", "0 deg")], "state body"),
            (&[("latitude", "10 deg")], "state body"),
            (
                &[("body", "moon"), ("latitude", "10 deg"), ("beta", "0 deg")],
                "one or the other",
            ),
            (&[("body", "moon"), ("day", "1 h")], "states no latitude"),
            (&[("body", "pluto")], "not a body"),
            (&[("body", "moon"), ("latitude", "100 deg")], "between"),
            (&[], "period and eclipse are not stated"),
        ] {
            let why = sun(settings).expect_err(says);
            assert!(why.contains(says), "{settings:?}: {why}");
        }
    }
}

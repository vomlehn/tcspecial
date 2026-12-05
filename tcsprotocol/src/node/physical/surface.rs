//! A surface: one face of the vehicle, on one thermal mass, which the Sun
//! and the body it orbits warm and which gives heat off into space. Part of
//! the vehicle in its surroundings, which is experimental and provisional:
//! see [`super::provisional`].
//!
//! A structure makes one for each of its panels; a surface written by hand
//! is for a shape a box does not give. It has no terminals: it names the
//! mass it is on, `at`, and the sun that lights it, `sun`, and says which
//! way it faces. What it absorbs and gives off is worked out with its mass,
//! and the masses joined to it, by tcs-sim's `physical::network`.
//!
//! # What it gives off
//!
//! As a black body does, its emissivity times σT⁴ over its area, into
//! space, taken as nought kelvin. A fourth power has no closed form once
//! masses are joined, so the loss is the line touching the curve at the
//! temperature it states it runs near, `reference`:
//! `εσA(T_ref⁴ + 4 T_ref³ (T - T_ref))`. The model stays linear and exact;
//! the line lies under the curve, so the loss is understated away from the
//! reference, and the mass runs warm.

use serde::{Deserialize, Serialize};

use super::coating::{self, Coating};
use super::setting::{positive, quantity};
use super::terminal::Terminal;
use crate::sim_config::blank_is_unstated;

/// Its terminals: none.
pub const TERMINALS: &[Terminal] = &[];

/// Everything it states, by the name a file writes, the `component` naming
/// it apart.
pub const SETTINGS: &[&str] = &[
    "at",
    "sun",
    "facing",
    "area",
    "coating",
    "absorptivity",
    "emissivity",
    "reference",
    "view_factor",
];

/// The temperature a face radiates near where none is stated, in kelvin:
/// a room's, which is where most of a vehicle's equipment is kept.
pub const REFERENCE: f64 = 293.15;

/// A surface, as a physical model states it.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Surface {
    /// What it is called.
    #[serde(rename = "component")]
    pub name: String,
    /// The thermal mass it is on.
    pub at: String,
    /// The sun that lights it. Not needed for a face to deep space.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub sun: Option<String>,
    /// Which way it faces: `sun`, square to the Sun; `level`, up, on a
    /// body's surface; `nadir`, down, at the body it orbits; or `space`,
    /// away from everything.
    pub facing: String,
    /// Its area: `"0.5 m^2"`.
    pub area: String,
    /// What it is covered with, by name: see [`coating::COATINGS`].
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub coating: Option<String>,
    /// The fraction of sunlight it absorbs, over its coating's.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub absorptivity: Option<String>,
    /// The fraction of a black body's heat it gives off, over its
    /// coating's.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub emissivity: Option<String>,
    /// The temperature it runs near, where its loss is exact: see the
    /// module's description. Unstated is [`REFERENCE`].
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub reference: Option<String>,
    /// The fraction of its sky the body it orbits fills, for one facing
    /// `nadir`. Unstated is worked out from the orbit's altitude.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub view_factor: Option<String>,
}

/// Which way a structure points: see `docs/tcs-sim-design.rst`, "Attitude".
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Attitude {
    /// +Z towards the Sun.
    SunPointing,
    /// -Z towards the body it orbits, +X along its path.
    NadirPointing,
    /// Fixed among the stars: +Z square to the orbit's plane, +X towards
    /// the Sun's direction in it.
    Inertial,
    /// Between bodies, +Z square to the Sun, turning about it once in this
    /// many seconds.
    Cruise(f64),
    /// On a body's surface, +Z up, +X north, +Y west.
    Landed,
}

/// The six ways a box's faces face, along its own axes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    PlusX,
    MinusX,
    PlusY,
    MinusY,
    PlusZ,
    MinusZ,
}

/// Every face of a box, by the name a file writes for it, in one order.
pub const AXES: [(&str, Axis); 6] = [
    ("+x", Axis::PlusX),
    ("-x", Axis::MinusX),
    ("+y", Axis::PlusY),
    ("-y", Axis::MinusY),
    ("+z", Axis::PlusZ),
    ("-z", Axis::MinusZ),
];

impl Axis {
    /// The unit vector it points along, in the box's own axes.
    ///
    /// # Returns
    ///
    /// X, Y and Z.
    pub fn vector(self) -> [f64; 3] {
        match self {
            Axis::PlusX => [1.0, 0.0, 0.0],
            Axis::MinusX => [-1.0, 0.0, 0.0],
            Axis::PlusY => [0.0, 1.0, 0.0],
            Axis::MinusY => [0.0, -1.0, 0.0],
            Axis::PlusZ => [0.0, 0.0, 1.0],
            Axis::MinusZ => [0.0, 0.0, -1.0],
        }
    }
}

/// Which way a surface faces.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Facing {
    /// Square to the Sun, always.
    Sun,
    /// Up, on a body's surface.
    Level,
    /// Down, at the body it orbits.
    Nadir,
    /// Away from everything: it only gives heat off.
    Space,
    /// One face of a structure, pointing as its attitude says.
    Face(Attitude, Axis),
}

/// A surface with its figures read.
#[derive(Debug, Clone, PartialEq)]
pub struct Resolved {
    /// The thermal mass it is on, by name.
    pub at: String,
    /// The sun that lights it, by name; `None` for one facing space.
    pub sun: Option<String>,
    pub facing: Facing,
    /// Square metres.
    pub area: f64,
    pub absorptivity: f64,
    pub emissivity: f64,
    /// The fraction of the sunlight on it that leaves as power.
    pub efficiency: f64,
    /// Kelvin.
    pub reference: f64,
    /// The fraction of its sky the body fills, where it is stated.
    pub view_factor: Option<f64>,
}

/// Reads a coating and the figures that override it: the one reading of a
/// face's covering, for a surface and a structure's faces.
///
/// # Arguments
///
/// * `named`        - The coating's name, if one is given.
/// * `absorptivity` - An absorptivity that overrides the coating's.
/// * `emissivity`   - An emissivity that overrides it.
///
/// # Returns
///
/// The covering's absorptivity, emissivity and efficiency.
///
/// # Errors
///
/// A coating TCS does not know, a figure that is not a fraction, or no
/// coating and not both figures.
pub fn covering(
    named: Option<&str>,
    absorptivity: Option<&str>,
    emissivity: Option<&str>,
) -> Result<Coating, String> {
    let base = named.map(coating::coating).transpose()?;
    let fraction = |what: &str, said: Option<&str>, or: Option<f64>| match said
    {
        Some(said) => {
            let value = quantity(what, said, None)?;
            if (0.0..=1.0).contains(&value) {
                Ok(value)
            } else {
                Err(format!(
                    "{what}: {value} is not a fraction from nought to one"
                ))
            }
        }
        None => or.ok_or_else(|| {
            format!(
                "{what} is not stated and no coating gives it: name a \
                 coating, such as white_paint, or state {what}"
            )
        }),
    };
    Ok(Coating {
        name: base.map_or("", |c| c.name),
        absorptivity: fraction(
            "absorptivity",
            absorptivity,
            base.map(|c| c.absorptivity),
        )?,
        emissivity: fraction(
            "emissivity",
            emissivity,
            base.map(|c| c.emissivity),
        )?,
        efficiency: base.map_or(0.0, |c| c.efficiency),
    })
}

/// Reads the temperature a face radiates near.
///
/// # Arguments
///
/// * `said` - As the file states it, if it does.
///
/// # Returns
///
/// It, in kelvin: [`REFERENCE`] where it is unstated.
///
/// # Errors
///
/// One that does not read, or is not more than nought.
pub fn reference_of(said: Option<&str>) -> Result<f64, String> {
    said.map_or(Ok(REFERENCE), |said| positive("reference", said, Some("K")))
}

impl Surface {
    /// Reads its figures. Whether the mass and the sun it names are there,
    /// and whether the sun lights a face facing this way, are the model's
    /// to say, which has them all.
    ///
    /// # Returns
    ///
    /// Them.
    ///
    /// # Errors
    ///
    /// What is wrong with the first that does not read, naming it.
    pub fn resolve(&self) -> Result<Resolved, String> {
        let facing = match self.facing.trim() {
            "sun" => Facing::Sun,
            "level" => Facing::Level,
            "nadir" => Facing::Nadir,
            "space" => Facing::Space,
            other => {
                return Err(format!(
                    "facing: \"{other}\" is not a way a surface faces: it is \
                     sun, level, nadir or space"
                ))
            }
        };
        if facing != Facing::Space && self.sun.is_none() {
            return Err(format!(
                "facing {} is lit by a sun: name it, as sun",
                self.facing.trim()
            ));
        }
        let covered = covering(
            self.coating.as_deref(),
            self.absorptivity.as_deref(),
            self.emissivity.as_deref(),
        )?;
        let view_factor = match &self.view_factor {
            None => None,
            Some(said) => {
                if facing != Facing::Nadir {
                    return Err("view_factor is how much of a nadir face's \
                                sky the body fills, and this one does not \
                                face nadir"
                        .to_string());
                }
                let value = quantity("view_factor", said, None)?;
                if !(0.0..=1.0).contains(&value) {
                    return Err(format!(
                        "view_factor: {value} is not a fraction from nought \
                         to one"
                    ));
                }
                Some(value)
            }
        };
        Ok(Resolved {
            at: self.at.trim().to_string(),
            sun: self.sun.as_ref().map(|s| s.trim().to_string()),
            facing,
            area: positive("area", &self.area, Some("m^2"))?,
            absorptivity: covered.absorptivity,
            emissivity: covered.emissivity,
            efficiency: covered.efficiency,
            reference: reference_of(self.reference.as_deref())?,
            view_factor,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A radiator facing space.
    ///
    /// # Returns
    ///
    /// It, as a file states it.
    fn radiator() -> Surface {
        Surface {
            name: "radiator".into(),
            at: "box".into(),
            sun: None,
            facing: "space".into(),
            area: "0.5 m^2".into(),
            coating: Some("radiator".into()),
            absorptivity: None,
            emissivity: None,
            reference: None,
            view_factor: None,
        }
    }

    /// A surface reads its coating's figures, a figure stated over the
    /// coating's, and a room's temperature as its reference unless it
    /// states one.
    #[test]
    fn a_surface_reads_its_coating() {
        let read = radiator().resolve().expect("it reads");
        assert_eq!((read.absorptivity, read.emissivity), (0.08, 0.8));
        assert_eq!((read.area, read.reference), (0.5, REFERENCE));
        let aged = Surface {
            absorptivity: Some("0.2".into()),
            ..radiator()
        };
        assert_eq!(aged.resolve().expect("it reads").absorptivity, 0.2);
    }

    /// Each way a surface can be wrong is refused, saying which.
    #[test]
    fn a_wrong_surface_is_refused() {
        for (surface, says) in [
            (
                Surface {
                    facing: "up".into(),
                    ..radiator()
                },
                "not a way",
            ),
            (
                Surface {
                    facing: "sun".into(),
                    ..radiator()
                },
                "name it, as sun",
            ),
            (
                Surface {
                    coating: None,
                    ..radiator()
                },
                "no coating gives it",
            ),
            (
                Surface {
                    coating: Some("gold".into()),
                    ..radiator()
                },
                "not a coating",
            ),
            (
                Surface {
                    view_factor: Some("0.3".into()),
                    ..radiator()
                },
                "does not face nadir",
            ),
            (
                Surface {
                    area: "0.5 m2".into(),
                    ..radiator()
                },
                "m^2",
            ),
        ] {
            let why = surface.resolve().expect_err(says);
            assert!(why.contains(says), "{says}: {why}");
        }
    }
}

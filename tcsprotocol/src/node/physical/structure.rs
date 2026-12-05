//! A structure: the vehicle's outside and inside, a box of a stated size,
//! made into the thermal masses, surfaces and links a user would otherwise
//! write by hand. Part of the vehicle in its surroundings, which is
//! experimental and provisional: see [`super::provisional`].
//!
//! A box `size` metres along X, Y and Z is seven masses -- its six panels,
//! named by the way each faces, and its `interior` -- each named as the
//! structure and the place, `bus.+x` and `bus.interior`, wherever a model
//! names a mass. Each panel has one surface facing out, covered as `faces`
//! says, and a link to the interior and to each panel it meets along an
//! edge. The figures are worked out from the size, with an aluminium
//! honeycomb panel's figures a square metre and an edge joint's a metre,
//! stated once here, which a user with a thermal analysis overrides.
//!
//! It points as its `attitude` says, and the sun it names lights each face
//! as that attitude and the sun's orbit or day turn it: see
//! [`super::surface::Attitude`].

use serde::{Deserialize, Serialize};

use super::coating::Coating;
use super::setting::{positive, quantity, time_of};
use super::surface::{self, Attitude, Axis, AXES};
use super::terminal::Terminal;
use crate::sim_config::blank_is_unstated;

/// Its terminals: none. Its masses have theirs.
pub const TERMINALS: &[Terminal] = &[];

/// Everything it states, by the name a file writes, the `component` naming
/// it apart.
pub const SETTINGS: &[&str] = &[
    "size",
    "attitude",
    "sun",
    "start",
    "spin_period",
    "reference",
    "panel_capacity",
    "interior_capacity",
    "conductance",
    "edge_conductance",
    "+x",
    "-x",
    "+y",
    "-y",
    "+z",
    "-z",
    "others",
];

/// What a panel takes to warm a kelvin, a square metre of it, in joules a
/// kelvin: about three kilograms of aluminium honeycomb and face sheets.
pub const PANEL_CAPACITY: f64 = 2_700.0;

/// What the inside takes to warm a kelvin, a cubic metre of the box, in
/// joules a kelvin: about a hundred kilograms of equipment, mostly
/// aluminium.
pub const INTERIOR_CAPACITY: f64 = 90_000.0;

/// What a panel passes to the inside for each kelvin between them, a square
/// metre of it, in watts a kelvin: what its mounts conduct and the inside
/// radiates to it.
pub const CONDUCTANCE: f64 = 5.0;

/// What an edge passes between the two panels it joins, a metre of it, in
/// watts a kelvin: a bolted joint.
pub const EDGE_CONDUCTANCE: f64 = 1.0;

/// How long a cruising vehicle takes to turn once, in seconds, where it
/// does not say: twenty minutes, Apollo's passive thermal control.
pub const SPIN_PERIOD: f64 = 1_200.0;

/// The coating of a face nothing names.
pub const COATING: &str = "white_paint";

/// A structure, as a physical model states it.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Structure {
    /// What it is called, and the first part of each of its masses' names.
    #[serde(rename = "component")]
    pub name: String,
    /// Its length along X, Y and Z: `"1 m, 1 m, 1.5 m"`.
    pub size: String,
    /// Which way it points: `sun_pointing`, `nadir_pointing`, `inertial`,
    /// `cruise` or `landed`.
    pub attitude: String,
    /// The sun that lights it.
    pub sun: String,
    /// The temperature every mass of it starts at. Unstated is the world's
    /// `ambient_temp`.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub start: Option<String>,
    /// How long one turn takes, cruising.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub spin_period: Option<String>,
    /// The temperature its faces run near: see [`surface`].
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub reference: Option<String>,
    /// What a square metre of panel takes to warm a kelvin:
    /// `"2700 J/K/m^2"`.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub panel_capacity: Option<String>,
    /// What its inside takes to warm a kelvin, all of it: `"90000 J/K"`.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub interior_capacity: Option<String>,
    /// What a square metre of panel passes to the inside: `"5 W/K/m^2"`.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub conductance: Option<String>,
    /// What a metre of edge passes between panels: `"1 W/K/m"`.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub edge_conductance: Option<String>,
    /// The coating of each face, by name.
    #[serde(default, rename = "+x", deserialize_with = "blank_is_unstated")]
    pub plus_x: Option<String>,
    #[serde(default, rename = "-x", deserialize_with = "blank_is_unstated")]
    pub minus_x: Option<String>,
    #[serde(default, rename = "+y", deserialize_with = "blank_is_unstated")]
    pub plus_y: Option<String>,
    #[serde(default, rename = "-y", deserialize_with = "blank_is_unstated")]
    pub minus_y: Option<String>,
    #[serde(default, rename = "+z", deserialize_with = "blank_is_unstated")]
    pub plus_z: Option<String>,
    #[serde(default, rename = "-z", deserialize_with = "blank_is_unstated")]
    pub minus_z: Option<String>,
    /// The coating of every face not named. Unstated is [`COATING`].
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub others: Option<String>,
}

/// A structure with its figures read.
#[derive(Debug, Clone, PartialEq)]
pub struct Resolved {
    /// Metres along X, Y and Z.
    pub size: [f64; 3],
    pub attitude: Attitude,
    /// The sun that lights it, by name.
    pub sun: String,
    /// Kelvin; `None` is the world's `ambient_temp`.
    pub start: Option<f64>,
    /// Kelvin.
    pub reference: f64,
    /// Joules a kelvin a square metre.
    pub panel_capacity: f64,
    /// Joules a kelvin.
    pub interior_capacity: f64,
    /// Watts a kelvin a square metre.
    pub conductance: f64,
    /// Watts a kelvin a metre.
    pub edge_conductance: f64,
    /// Each face's covering, in [`AXES`]' order.
    pub faces: [Coating; 6],
}

impl Structure {
    /// Reads its figures.
    ///
    /// # Returns
    ///
    /// Them.
    ///
    /// # Errors
    ///
    /// What is wrong with the first that does not read, naming it.
    pub fn resolve(&self) -> Result<Resolved, String> {
        let lengths: Vec<&str> = self.size.split(',').map(str::trim).collect();
        let [x, y, z] = lengths[..] else {
            return Err(format!(
                "size: \"{}\" is not three lengths: write X, Y and Z with \
                 commas between, such as \"1 m, 1 m, 1.5 m\"",
                self.size
            ));
        };
        let size = [
            positive("size", x, Some("m"))?,
            positive("size", y, Some("m"))?,
            positive("size", z, Some("m"))?,
        ];
        let spin = self
            .spin_period
            .as_deref()
            .map(|said| time_of("spin_period", said).map(|d| d.as_secs_f64()))
            .transpose()?;
        let attitude = match self.attitude.trim() {
            "sun_pointing" => Attitude::SunPointing,
            "nadir_pointing" => Attitude::NadirPointing,
            "inertial" => Attitude::Inertial,
            "cruise" => Attitude::Cruise(spin.unwrap_or(SPIN_PERIOD)),
            "landed" => Attitude::Landed,
            other => {
                return Err(format!(
                    "attitude: \"{other}\" is not an attitude: it is \
                     sun_pointing, nadir_pointing, inertial, cruise or landed"
                ))
            }
        };
        if spin.is_some() && !matches!(attitude, Attitude::Cruise(_)) {
            return Err("spin_period is how fast a cruising vehicle turns, \
                        and this one's attitude is not cruise"
                .to_string());
        }
        let others = self.others.as_deref().unwrap_or(COATING);
        let named = [
            &self.plus_x,
            &self.minus_x,
            &self.plus_y,
            &self.minus_y,
            &self.plus_z,
            &self.minus_z,
        ];
        let mut faces = [surface::covering(Some(COATING), None, None)?; 6];
        for (n, said) in named.iter().enumerate() {
            let coating = said.as_deref().unwrap_or(others);
            faces[n] = surface::covering(Some(coating), None, None)
                .map_err(|why| format!("{}: {why}", AXES[n].0))?;
        }
        let figure =
            |what: &str, said: &Option<String>, unit: &str, or: f64| {
                said.as_deref()
                    .map_or(Ok(or), |said| positive(what, said, Some(unit)))
            };
        Ok(Resolved {
            size,
            attitude,
            sun: self.sun.trim().to_string(),
            start: self
                .start
                .as_deref()
                .map(|said| quantity("start", said, Some("K")))
                .transpose()?,
            reference: surface::reference_of(self.reference.as_deref())?,
            panel_capacity: figure(
                "panel_capacity",
                &self.panel_capacity,
                "J/K/m^2",
                PANEL_CAPACITY,
            )?,
            interior_capacity: figure(
                "interior_capacity",
                &self.interior_capacity,
                "J/K",
                INTERIOR_CAPACITY * size[0] * size[1] * size[2],
            )?,
            conductance: figure(
                "conductance",
                &self.conductance,
                "W/K/m^2",
                CONDUCTANCE,
            )?,
            edge_conductance: figure(
                "edge_conductance",
                &self.edge_conductance,
                "W/K/m",
                EDGE_CONDUCTANCE,
            )?,
            faces,
        })
    }
}

/// The name of one of a structure's masses.
///
/// # Arguments
///
/// * `structure` - The structure's name.
/// * `place`     - A face's name, `+x`, or `interior`.
///
/// # Returns
///
/// `structure.place`.
pub fn mass_name(structure: &str, place: &str) -> String {
    format!("{structure}.{place}")
}

impl Resolved {
    /// The area of one face, in square metres.
    ///
    /// # Arguments
    ///
    /// * `axis` - The face.
    ///
    /// # Returns
    ///
    /// The product of the other two lengths.
    pub fn area(&self, axis: Axis) -> f64 {
        let [x, y, z] = self.size;
        match axis {
            Axis::PlusX | Axis::MinusX => y * z,
            Axis::PlusY | Axis::MinusY => x * z,
            Axis::PlusZ | Axis::MinusZ => x * y,
        }
    }

    /// Each pair of faces that meet along an edge, and how long the edge
    /// is, by their places in [`AXES`].
    ///
    /// # Returns
    ///
    /// The twelve edges.
    pub fn edges(&self) -> Vec<(usize, usize, f64)> {
        let mut edges = Vec::new();
        for a in 0..AXES.len() {
            for b in a + 1..AXES.len() {
                // Opposite faces, along one axis, do not meet.
                let (along_a, along_b) = (a / 2, b / 2);
                if along_a == along_b {
                    continue;
                }
                // The edge runs along the third axis.
                let third = 3 - along_a - along_b;
                edges.push((a, b, self.size[third]));
            }
        }
        edges
    }
}

/// Says what a structure is made of: the masses, surfaces and links a user
/// would otherwise write by hand, each named as the structure and the
/// place.
///
/// The names have a dot in them, which no name a file gives may have, so
/// they never meet a user's: `bus.+x` and `bus.interior` for the masses,
/// `bus.+x.surface` for a face, `bus.+x.link.interior` and
/// `bus.+x.link.+y` for the links.
///
/// # Arguments
///
/// * `name`    - The structure's name.
/// * `figures` - Its figures, read.
/// * `ambient` - The world's ambient temperature, where it states one:
///               where the masses start unless the structure says.
///
/// # Returns
///
/// Each part's name and what it is.
///
/// # Errors
///
/// Where neither the structure nor the world says where it starts.
pub fn parts(
    name: &str,
    figures: &Resolved,
    ambient: Option<f64>,
) -> Result<Vec<(String, super::Resolution)>, String> {
    use super::Resolution;
    let start = figures.start.or(ambient).ok_or_else(|| {
        "start is not stated and the world states no ambient_temp: state \
         the temperature the structure starts at, as start"
            .to_string()
    })?;
    let mass = |capacity: f64| {
        Resolution::ThermalMass(super::thermal_mass::Resolved {
            environment: ambient.unwrap_or(0.0),
            capacity,
            start: Some(start),
            ..Default::default()
        })
    };
    let interior = mass_name(name, "interior");
    let mut parts = vec![(interior.clone(), mass(figures.interior_capacity))];
    for (n, (place, axis)) in AXES.iter().enumerate() {
        let panel = mass_name(name, place);
        let area = figures.area(*axis);
        let covered = figures.faces[n];
        parts.push((panel.clone(), mass(figures.panel_capacity * area)));
        parts.push((
            format!("{panel}.surface"),
            Resolution::Surface(surface::Resolved {
                at: panel.clone(),
                sun: Some(figures.sun.clone()),
                facing: surface::Facing::Face(figures.attitude, *axis),
                area,
                absorptivity: covered.absorptivity,
                emissivity: covered.emissivity,
                efficiency: covered.efficiency,
                reference: figures.reference,
                view_factor: None,
            }),
        ));
        parts.push((
            format!("{panel}.link.interior"),
            Resolution::ThermalLink(super::thermal_link::Resolved {
                between: [panel, interior.clone()],
                conductance: figures.conductance * area,
            }),
        ));
    }
    for (a, b, length) in figures.edges() {
        let (from, to) = (AXES[a].0, AXES[b].0);
        parts.push((
            format!("{}.link.{to}", mass_name(name, from)),
            Resolution::ThermalLink(super::thermal_link::Resolved {
                between: [mass_name(name, from), mass_name(name, to)],
                conductance: figures.edge_conductance * length,
            }),
        ));
    }
    Ok(parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A box, as a file states it, with nothing optional said.
    ///
    /// # Returns
    ///
    /// It.
    fn bus() -> Structure {
        Structure {
            name: "bus".into(),
            size: "1 m, 2 m, 3 m".into(),
            attitude: "nadir_pointing".into(),
            sun: "sun".into(),
            start: None,
            spin_period: None,
            reference: None,
            panel_capacity: None,
            interior_capacity: None,
            conductance: None,
            edge_conductance: None,
            plus_x: Some("radiator".into()),
            minus_x: None,
            plus_y: None,
            minus_y: None,
            plus_z: None,
            minus_z: None,
            others: None,
        }
    }

    /// A box's faces are covered as named, the rest as `others` or white,
    /// its figures worked out from its size, its faces' areas the products
    /// of the other two lengths and its twelve edges the third's.
    #[test]
    fn a_box_is_worked_out_from_its_size() {
        let read = bus().resolve().expect("it reads");
        assert_eq!(read.faces[0].name, "radiator");
        assert_eq!(read.faces[1].name, COATING);
        assert_eq!(read.interior_capacity, INTERIOR_CAPACITY * 6.0);
        assert_eq!(read.area(Axis::PlusX), 6.0);
        assert_eq!(read.area(Axis::MinusZ), 2.0);
        let edges = read.edges();
        assert_eq!(edges.len(), 12);
        // +x and +y meet along Z, three metres.
        assert!(edges.contains(&(0, 2, 3.0)), "{edges:?}");
        let black = Structure {
            others: Some("black_paint".into()),
            ..bus()
        };
        assert_eq!(
            black.resolve().expect("it reads").faces[5].name,
            "black_paint"
        );
    }

    /// Cruising, it turns every twenty minutes unless it says; a spin is
    /// refused for any other attitude, and a size, an attitude or a coating
    /// that is not one is refused, naming it.
    #[test]
    fn a_wrong_structure_is_refused() {
        let cruise = Structure {
            attitude: "cruise".into(),
            ..bus()
        };
        assert_eq!(
            cruise.resolve().expect("it reads").attitude,
            Attitude::Cruise(SPIN_PERIOD)
        );
        for (structure, says) in [
            (
                Structure {
                    spin_period: Some("10 min".into()),
                    ..bus()
                },
                "not cruise",
            ),
            (
                Structure {
                    size: "1 m, 2 m".into(),
                    ..bus()
                },
                "not three lengths",
            ),
            (
                Structure {
                    attitude: "tumbling".into(),
                    ..bus()
                },
                "not an attitude",
            ),
            (
                Structure {
                    minus_z: Some("gold".into()),
                    ..bus()
                },
                "-z: \"gold\" is not a coating",
            ),
        ] {
            let why = structure.resolve().expect_err(says);
            assert!(why.contains(says), "{says}: {why}");
        }
    }
}

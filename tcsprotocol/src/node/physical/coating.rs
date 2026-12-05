//! What a face of the vehicle is covered with, by name: the one statement of
//! each coating's figures, which a structure's faces and a surface ask.
//! Part of the vehicle in its surroundings, which is experimental and
//! provisional: see [`super::provisional`].
//!
//! A coating is two figures: its absorptivity, the fraction of sunlight it
//! absorbs, and its emissivity, the fraction of a black body's heat it gives
//! off, which is also the fraction of a planet's infrared it absorbs. Named,
//! because a user knows a face is painted white long before they know the
//! paint's figures; the figures are typical published values for each, at
//! the start of a mission, and a face that has aged is given its own.

/// One coating.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Coating {
    /// Its name, as a file writes it.
    pub name: &'static str,
    /// The fraction of sunlight it absorbs.
    pub absorptivity: f64,
    /// The fraction of a black body's heat it gives off.
    pub emissivity: f64,
    /// The fraction of the sunlight falling on it that leaves as electric
    /// power rather than heat: nought for all but solar cells.
    pub efficiency: f64,
}

/// Every coating, by name.
pub const COATINGS: &[Coating] = &[
    // A white paint, such as Z93: cool in the Sun.
    Coating {
        name: "white_paint",
        absorptivity: 0.2,
        emissivity: 0.9,
        efficiency: 0.0,
    },
    // A black paint, such as Z306: warm in the Sun.
    Coating {
        name: "black_paint",
        absorptivity: 0.95,
        emissivity: 0.9,
        efficiency: 0.0,
    },
    // An optical solar reflector, silvered glass: a radiator, which gets
    // rid of heat and takes almost none from the Sun.
    Coating {
        name: "radiator",
        absorptivity: 0.08,
        emissivity: 0.8,
        efficiency: 0.0,
    },
    // A multi-layer insulation blanket, as an effective pair: it neither
    // takes heat in nor lets it out, which is what keeps it in.
    Coating {
        name: "mli",
        absorptivity: 0.03,
        emissivity: 0.02,
        efficiency: 0.0,
    },
    // Solar cells under their cover glass, triple-junction. Part of what
    // they absorb leaves as power, not heat.
    Coating {
        name: "solar_cells",
        absorptivity: 0.9,
        emissivity: 0.85,
        efficiency: 0.28,
    },
    // Bare aluminium, unpolished.
    Coating {
        name: "bare_aluminium",
        absorptivity: 0.15,
        emissivity: 0.05,
        efficiency: 0.0,
    },
];

/// Finds a coating by the name a file writes for it.
///
/// # Arguments
///
/// * `name` - Its name.
///
/// # Returns
///
/// The coating.
///
/// # Errors
///
/// A message naming the coatings there are.
pub fn coating(name: &str) -> Result<&'static Coating, String> {
    let wanted = name.trim();
    COATINGS.iter().find(|c| c.name == wanted).ok_or_else(|| {
        let every: Vec<&str> = COATINGS.iter().map(|c| c.name).collect();
        format!(
            "\"{wanted}\" is not a coating TCS knows; it knows {}, or give \
             absorptivity and emissivity",
            every.join(", ")
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A coating is found by name, its figures fractions, and one TCS does
    /// not know is refused, naming the others.
    #[test]
    fn a_coating_is_found_by_name() {
        for c in COATINGS {
            assert!((0.0..=1.0).contains(&c.absorptivity), "{c:?}");
            assert!((0.0..=1.0).contains(&c.emissivity), "{c:?}");
        }
        assert_eq!(coating("radiator").expect("one").absorptivity, 0.08);
        let why = coating("gold").expect_err("not one");
        assert!(why.contains("gold") && why.contains("mli"), "{why}");
    }
}

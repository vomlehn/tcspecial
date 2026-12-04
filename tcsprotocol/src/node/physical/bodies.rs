//! The bodies a vehicle may orbit or stand on, with what the physical model
//! needs of each: the one statement of them, which a sun and a structure
//! ask by name. Part of the vehicle in its surroundings, which is
//! experimental and provisional: see [`super::provisional`].
//!
//! Each figure is a published mean, not an ephemeris: a desk run lasts
//! hours, and over hours none of these moves by anything a reading shows.
//! The heat a body gives off is not stated but worked out, as the heat of a
//! body in balance with the sunlight it absorbs, spread over its whole
//! surface: `(1 - albedo) * flux / 4`. That gives Earth's 238 W/m² and
//! Mars' 110, which are what thermal engineers use; a body with heat of
//! its own, Jupiter, is under it, by a little.

/// The Sun's light at one astronomical unit, in watts a square metre.
pub const SOLAR_CONSTANT: f64 = 1361.0;

/// The Stefan-Boltzmann constant, in watts a square metre a kelvin to the
/// fourth.
pub const STEFAN_BOLTZMANN: f64 = 5.670_374_419e-8;

/// One body.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Body {
    /// Its name, as a file writes it.
    pub name: &'static str,
    /// Its mean radius, in metres.
    pub radius: f64,
    /// Its gravitational parameter, its mass times the gravitational
    /// constant, in cubic metres a second squared: what an orbit's period
    /// is worked out from.
    pub mu: f64,
    /// Its mean distance from the Sun, in astronomical units. The Moon's is
    /// the Earth's.
    pub distance: f64,
    /// How long its day is, from noon to noon, in seconds.
    pub day: f64,
    /// The fraction of the sunlight falling on it that it reflects: its
    /// Bond albedo.
    pub albedo: f64,
}

/// Every body, by name.
pub const BODIES: &[Body] = &[
    Body {
        name: "mercury",
        radius: 2.4397e6,
        mu: 2.2032e13,
        distance: 0.387,
        day: 175.94 * 86_400.0,
        albedo: 0.088,
    },
    Body {
        name: "venus",
        radius: 6.0518e6,
        mu: 3.248_59e14,
        distance: 0.723,
        day: 116.75 * 86_400.0,
        albedo: 0.76,
    },
    Body {
        name: "earth",
        radius: 6.371e6,
        mu: 3.986_004_418e14,
        distance: 1.0,
        day: 86_400.0,
        albedo: 0.306,
    },
    Body {
        name: "moon",
        radius: 1.7374e6,
        mu: 4.904_869_5e12,
        distance: 1.0,
        day: 29.530_589 * 86_400.0,
        albedo: 0.11,
    },
    Body {
        name: "mars",
        radius: 3.3895e6,
        mu: 4.282_837e13,
        distance: 1.524,
        day: 88_775.244,
        albedo: 0.25,
    },
    Body {
        name: "jupiter",
        radius: 6.9911e7,
        mu: 1.266_865_34e17,
        distance: 5.203,
        day: 9.925 * 3_600.0,
        albedo: 0.343,
    },
];

impl Body {
    /// The heat it gives off, as a flux at its surface, at a distance from
    /// the Sun, in watts a square metre: see the module's description.
    ///
    /// # Arguments
    ///
    /// * `distance` - Its distance from the Sun, in astronomical units.
    ///
    /// # Returns
    ///
    /// The flux.
    pub fn infrared(&self, distance: f64) -> f64 {
        (1.0 - self.albedo) * SOLAR_CONSTANT / (distance * distance) / 4.0
    }
}

/// Finds a body by the name a file writes for it.
///
/// # Arguments
///
/// * `name` - Its name, in any case.
///
/// # Returns
///
/// The body.
///
/// # Errors
///
/// A message naming the bodies there are.
pub fn body(name: &str) -> Result<&'static Body, String> {
    let wanted = name.trim();
    BODIES
        .iter()
        .find(|b| b.name.eq_ignore_ascii_case(wanted))
        .ok_or_else(|| {
            let every: Vec<&str> = BODIES.iter().map(|b| b.name).collect();
            format!(
                "body: \"{wanted}\" is not a body TCS knows; it knows {}",
                every.join(", ")
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Earth and Mars give off the heat thermal engineers use for them, and
    /// a body is found in any case and refused, naming the others, where it
    /// is not one.
    #[test]
    fn the_bodies_give_their_published_figures() {
        let earth = body("Earth").expect("the Earth");
        assert!((earth.infrared(1.0) - 236.0).abs() < 3.0);
        let mars = body("mars").expect("Mars");
        assert!((mars.infrared(mars.distance) - 110.0).abs() < 3.0);
        let why = body("pluto").expect_err("not one");
        assert!(why.contains("pluto") && why.contains("mars"), "{why}");
    }
}

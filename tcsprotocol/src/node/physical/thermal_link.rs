//! A thermal link: heat carried between two thermal masses, from the warmer
//! to the cooler, at its conductance times their difference -- a strap, a
//! bolted joint, the legs of a lander on the ground. Part of the vehicle in
//! its surroundings, which is experimental and provisional: see
//! [`super::provisional`].
//!
//! It has no terminals: it names the two masses it joins, `between`, and
//! the masses it joins are advanced together, as one linear system, by
//! tcs-sim's `physical::network`, so that what it carries is exact however
//! often the world is asked.

use serde::{Deserialize, Serialize};

use super::setting::positive;
use super::terminal::Terminal;

/// Its terminals: none.
pub const TERMINALS: &[Terminal] = &[];

/// Everything it states, by the name a file writes, the `component` naming
/// it apart.
pub const SETTINGS: &[&str] = &["between", "conductance"];

/// A thermal link, as a physical model states it.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ThermalLink {
    /// What it is called.
    #[serde(rename = "component")]
    pub name: String,
    /// The two thermal masses it joins, by name, with a comma between:
    /// `"box, radiator"`.
    pub between: String,
    /// How much heat it carries for each kelvin between them: `"0.5 W/K"`.
    pub conductance: String,
}

/// A thermal link with its figures read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Resolved {
    /// The two masses it joins, by name.
    pub between: [String; 2],
    /// Watts a kelvin.
    pub conductance: f64,
}

impl ThermalLink {
    /// Reads its figures. Whether the masses it names are there is the
    /// model's to say, which has them all.
    ///
    /// # Returns
    ///
    /// Them.
    ///
    /// # Errors
    ///
    /// What is wrong: `between` not two names, one name twice, or a
    /// conductance that does not read.
    pub fn resolve(&self) -> Result<Resolved, String> {
        let names: Vec<&str> = self.between.split(',').map(str::trim).collect();
        let [one, two] = names[..] else {
            return Err(format!(
                "between: \"{}\" is not two thermal masses: name both, with \
                 a comma between, such as \"box, radiator\"",
                self.between
            ));
        };
        if one.is_empty() || two.is_empty() {
            return Err("between: a name is empty: name both thermal masses"
                .to_string());
        }
        if one == two {
            return Err(format!(
                "between names {one} twice: a link joins two thermal masses"
            ));
        }
        Ok(Resolved {
            between: [one.to_string(), two.to_string()],
            conductance: positive(
                "conductance",
                &self.conductance,
                Some("W/K"),
            )?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A link reads two masses and a conductance, and is refused naming
    /// one mass, one twice, or none.
    #[test]
    fn a_link_joins_two_masses() {
        let link = |between: &str| ThermalLink {
            name: "strap".into(),
            between: between.into(),
            conductance: "0.5 W/K".into(),
        };
        let read = link("box, radiator").resolve().expect("it reads");
        assert_eq!(read.between, ["box".to_string(), "radiator".to_string()]);
        assert_eq!(read.conductance, 0.5);
        for (between, says) in [
            ("box", "not two"),
            ("box, box", "twice"),
            ("box, ", "empty"),
        ] {
            let why = link(between).resolve().expect_err(between);
            assert!(why.contains(says), "{between}: {why}");
        }
    }
}

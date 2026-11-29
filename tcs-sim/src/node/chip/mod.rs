//! The chips a register-mapped payload is simulated as.
//!
//! A chip model is the part's registers, what writing each one does, and
//! how its results follow from the terminals of the physical model it
//! measures. It knows nothing about how it is reached: the i2c-stub's bank,
//! filled by [`crate::node::payload::i2c`], is one way. Which parts there
//! are, and their registers, are `tcsprotocol::node::chip`'s; the
//! arithmetic is here. See "Simulated Chips" in `docs/tcs-sim-design.rst`.

pub mod ina226;

use tcsprotocol::sim_config::ChipSim;

/// A simulated chip of any part tcs-sim has a model of.
#[derive(Debug, Clone)]
pub enum Chip {
    /// TI's INA226 current and power monitor.
    Ina226(ina226::Ina226),
}

impl Chip {
    /// Makes the model of a payload's part, as it is when it powers on.
    ///
    /// # Arguments
    ///
    /// * `sim` - What the payload is as a chip, from the simulator file.
    ///
    /// # Returns
    ///
    /// The model, or `None` for a part tcs-sim has none of, which the
    /// simulator file's checks have refused already.
    pub fn of(sim: &ChipSim) -> Option<Chip> {
        match (sim.part.manufacturer.as_str(), sim.part.part.as_str()) {
            ("ti", "ina226") => {
                Some(Chip::Ina226(ina226::Ina226::new(sim.shunt?)))
            }
            _ => None,
        }
    }

    /// The registers the chip holds, each a register number and its size
    /// in bytes, from the part's statement.
    ///
    /// # Returns
    ///
    /// The registers, each its number, its bytes and whether the vehicle
    /// may write it.
    pub fn registers(&self) -> &'static [tcsprotocol::node::chip::Register] {
        match self {
            Chip::Ina226(_) => tcsprotocol::node::chip::known("ti", "ina226")
                .map_or(&[], |part| part.registers),
        }
    }

    /// What a register holds now, in the order the chip sends its bytes,
    /// written into a buffer of the register's size.
    ///
    /// # Arguments
    ///
    /// * `register` - The register.
    /// * `into`     - Where its bytes go.
    ///
    /// # Returns
    ///
    /// Whether the chip has the register, at that size.
    pub fn read(&self, register: u8, into: &mut [u8]) -> bool {
        match self {
            Chip::Ina226(chip) => match (chip.read(register), into.len()) {
                (Some(value), 2) => {
                    into.copy_from_slice(&value.to_be_bytes());
                    true
                }
                _ => false,
            },
        }
    }

    /// Writes a register, as the vehicle did: what the datasheet says the
    /// write does. A register the chip does not let be written is left as
    /// it is, as on the part.
    ///
    /// # Arguments
    ///
    /// * `register` - The register.
    /// * `value`    - Its bytes, in the order the chip takes them.
    /// * `seconds`  - The simulated time of the write.
    pub fn write(&mut self, register: u8, value: &[u8], seconds: f64) {
        match self {
            Chip::Ina226(chip) => {
                if let [high, low] = value {
                    chip.write(
                        register,
                        u16::from_be_bytes([*high, *low]),
                        seconds,
                    );
                }
            }
        }
    }

    /// Brings the chip's results up to a moment, from what it measures
    /// then.
    ///
    /// # Arguments
    ///
    /// * `measured` - Each measurement, by the name its part gives it, and
    ///                its value in its unit.
    /// * `seconds`  - The simulated time.
    pub fn step(&mut self, measured: &[(String, f64)], seconds: f64) {
        let of = |name: &str| {
            measured
                .iter()
                .find(|(n, _)| n == name)
                .map_or(0.0, |(_, value)| *value)
        };
        match self {
            Chip::Ina226(chip) => {
                chip.step(of("bus_voltage"), of("current"), seconds)
            }
        }
    }
}

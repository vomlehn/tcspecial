//! The makers and parts TCS knows: the one statement of what each part is.
//!
//! A configuration writes each hardware node under its type, then its maker,
//! then its part number -- `- type i2c:`, `- manufacturer ti:`, `- part
//! ina226:` -- and this is what those names are checked against: which makers
//! there are, which parts each makes, which kinds of node a part can be, and
//! the addresses it can answer at. See "Devices by Maker and Part" in
//! `docs/tcspecial-design.rst`.
//!
//! A part need not be here to be flown. A maker nobody knows is
//! [`UNKNOWN`]; a part number nobody knows is [`UNK_PREFIX`] and a number,
//! `unk-1`; and a real part number this table does not have is accepted under
//! its maker. None of those is checked against anything, and `tcs-verify
//! --summary` lists them, so what a configuration flies unchecked is in one
//! place. What is here is checked.
//!
//! Each part is one that its field uses, and each fact is from its datasheet,
//! as `docs/simulated-parts.rst` gives them. A fact that could not be checked
//! there is left out rather than guessed: an empty address list means the
//! addresses are not checked, not that there are none.

use crate::types::DHType;

/// The maker written for a part whose maker is not known.
pub const UNKNOWN: &str = "unknown";

/// What a part number whose number is not known begins with: `unk-` and a
/// whole number, `unk-1`, `unk-2`.
pub const UNK_PREFIX: &str = "unk-";

/// A maker of parts, and the parts of it TCS knows.
#[derive(Debug)]
pub struct Maker {
    /// What a configuration writes for it: `ti`.
    pub name: &'static str,
    /// What it is called, for a message: `Texas Instruments`.
    pub called: &'static str,
    /// Its parts TCS knows, in name order.
    pub parts: &'static [Part],
}

/// One part, as its datasheet gives it.
#[derive(Debug)]
pub struct Part {
    /// Its number, as a configuration writes it: `ina226`.
    pub number: &'static str,
    /// What it is, for a message and the summary: `current and power
    /// monitor`.
    pub what: &'static str,
    /// The kinds of node it can be, in [`DHType::ALL`]'s order.
    pub kinds: &'static [DHType],
    /// The I2C addresses it can answer at, as inclusive ranges, for a node of
    /// a kind reached as `i2c`; empty where they are not checked.
    pub i2c_addresses: &'static [(u16, u16)],
    /// Its registers, in number order, for a register-mapped part; empty
    /// where they are not stated, and a node's `setup` and `reads` are then
    /// not checked.
    pub registers: &'static [Register],
    /// What it measures, for a part tcs-sim simulates as a chip: each a
    /// terminal of the physical model its simulator-file entry's `connects`
    /// joins. Empty for a part tcs-sim does not simulate as a chip.
    pub measures: &'static [Measured],
    /// The settings its simulator-file entry gives, the board's and not the
    /// part's, such as an INA226's shunt; each is required.
    pub settings: &'static [&'static str],
}

/// One thing a simulated chip measures.
#[derive(Debug)]
pub struct Measured {
    /// Its name, as `connects` writes it: `bus_voltage`.
    pub name: &'static str,
    /// The unit the terminal it is joined to must be in.
    pub unit: crate::unit::Unit,
}

/// The parts tcs-sim simulates as chips, for a message: `ti ina226`.
///
/// # Returns
///
/// Each, its maker and its number, joined by commas.
pub fn simulated_chips() -> String {
    MAKERS
        .iter()
        .flat_map(|maker| {
            maker
                .parts
                .iter()
                .filter(|part| !part.measures.is_empty())
                .map(move |part| format!("{} {}", maker.name, part.number))
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// One register of a part, as its datasheet gives it.
#[derive(Debug)]
pub struct Register {
    /// Its number, its pointer: `0x02`.
    pub number: u8,
    /// What the datasheet calls it: `bus voltage`.
    pub name: &'static str,
    /// How many bytes it is.
    pub bytes: u8,
    /// Whether the vehicle may write it.
    pub writable: bool,
}

/// What the INA226 measures: the voltage of the bus it is on, and the
/// current through its shunt.
const INA226_MEASURES: &[Measured] = &[
    Measured {
        name: "bus_voltage",
        unit: crate::unit::Unit::Volt,
    },
    Measured {
        name: "current",
        unit: crate::unit::Unit::Ampere,
    },
];

/// The INA226's registers: all sixteen bits, and the configuration,
/// calibration, mask/enable and alert limit the ones it lets be written.
const INA226_REGISTERS: &[Register] = &[
    Register {
        number: 0x00,
        name: "configuration",
        bytes: 2,
        writable: true,
    },
    Register {
        number: 0x01,
        name: "shunt voltage",
        bytes: 2,
        writable: false,
    },
    Register {
        number: 0x02,
        name: "bus voltage",
        bytes: 2,
        writable: false,
    },
    Register {
        number: 0x03,
        name: "power",
        bytes: 2,
        writable: false,
    },
    Register {
        number: 0x04,
        name: "current",
        bytes: 2,
        writable: false,
    },
    Register {
        number: 0x05,
        name: "calibration",
        bytes: 2,
        writable: true,
    },
    Register {
        number: 0x06,
        name: "mask/enable",
        bytes: 2,
        writable: true,
    },
    Register {
        number: 0x07,
        name: "alert limit",
        bytes: 2,
        writable: true,
    },
    Register {
        number: 0xFE,
        name: "manufacturer ID",
        bytes: 2,
        writable: false,
    },
    Register {
        number: 0xFF,
        name: "die ID",
        bytes: 2,
        writable: false,
    },
];

/// Every maker TCS knows, in name order, each with its parts.
pub const MAKERS: &[Maker] = &[
    Maker {
        name: "blue-robotics",
        called: "Blue Robotics",
        parts: &[Part {
            number: "sos-leak-sensor",
            what: "leak sensor",
            kinds: &[DHType::GpioIn, DHType::GpioInout],
            i2c_addresses: &[],
            registers: &[],
            measures: &[],
            settings: &[],
        }],
    },
    Maker {
        name: "gomspace",
        called: "GomSpace",
        parts: &[Part {
            number: "nanopower-p31u",
            what: "power system",
            kinds: &[DHType::I2c],
            i2c_addresses: &[],
            registers: &[],
            measures: &[],
            settings: &[],
        }],
    },
    Maker {
        name: "isispace",
        called: "ISISpace",
        parts: &[Part {
            number: "ants",
            what: "antenna system",
            kinds: &[DHType::I2c],
            i2c_addresses: &[],
            registers: &[],
            measures: &[],
            settings: &[],
        }],
    },
    Maker {
        name: "pni",
        called: "PNI Sensor",
        parts: &[Part {
            number: "rm3100",
            what: "magnetometer",
            kinds: &[DHType::I2c, DHType::Spi],
            i2c_addresses: &[(0x20, 0x23)],
            registers: &[],
            measures: &[],
            settings: &[],
        }],
    },
    Maker {
        name: "rbr",
        called: "RBR",
        parts: &[Part {
            number: "legato3",
            what: "conductivity, temperature and depth sensor",
            kinds: &[DHType::Serial],
            i2c_addresses: &[],
            registers: &[],
            measures: &[],
            settings: &[],
        }],
    },
    Maker {
        name: "safran",
        called: "Safran",
        parts: &[
            Part {
                number: "stim210",
                what: "gyro",
                kinds: &[DHType::Serial],
                i2c_addresses: &[],
                registers: &[],
                measures: &[],
                settings: &[],
            },
            Part {
                number: "stim300",
                what: "inertial measurement unit",
                kinds: &[DHType::Serial],
                i2c_addresses: &[],
                registers: &[],
                measures: &[],
                settings: &[],
            },
        ],
    },
    Maker {
        name: "sea-bird",
        called: "Sea-Bird Scientific",
        parts: &[Part {
            number: "gpctd",
            what: "glider payload CTD",
            kinds: &[DHType::Serial],
            i2c_addresses: &[],
            registers: &[],
            measures: &[],
            settings: &[],
        }],
    },
    Maker {
        name: "te",
        called: "TE Connectivity",
        parts: &[Part {
            number: "ms5837-30ba",
            what: "pressure sensor",
            kinds: &[DHType::I2c],
            i2c_addresses: &[(0x76, 0x76)],
            registers: &[],
            measures: &[],
            settings: &[],
        }],
    },
    Maker {
        name: "ti",
        called: "Texas Instruments",
        parts: &[
            Part {
                number: "ina226",
                what: "current and power monitor",
                kinds: &[DHType::I2c],
                i2c_addresses: &[(0x40, 0x4F)],
                registers: INA226_REGISTERS,
                measures: INA226_MEASURES,
                settings: &["shunt"],
            },
            Part {
                number: "lm71",
                what: "temperature sensor",
                kinds: &[DHType::Spi, DHType::SpiTmass],
                i2c_addresses: &[],
                registers: &[],
                measures: &[],
                settings: &[],
            },
            Part {
                number: "tmp101",
                what: "temperature sensor",
                kinds: &[DHType::I2c, DHType::I2cTmass],
                i2c_addresses: &[(0x48, 0x4A)],
                registers: &[],
                measures: &[],
                settings: &[],
            },
            Part {
                number: "tps2553-1",
                what: "current limiter",
                kinds: &[DHType::GpioIn, DHType::GpioOut, DHType::GpioInout],
                i2c_addresses: &[],
                registers: &[],
                measures: &[],
                settings: &[],
            },
        ],
    },
    Maker {
        name: "tritech",
        called: "Tritech",
        parts: &[Part {
            number: "pa500",
            what: "altimeter",
            kinds: &[DHType::Serial],
            i2c_addresses: &[],
            registers: &[],
            measures: &[],
            settings: &[],
        }],
    },
];

/// Looks a maker up by the name a configuration writes for it.
///
/// # Arguments
///
/// * `name` - The maker's name, as written: `ti`.
///
/// # Returns
///
/// The maker, or `None` where TCS does not know it, [`UNKNOWN`] included.
pub fn maker(name: &str) -> Option<&'static Maker> {
    MAKERS.iter().find(|maker| maker.name == name)
}

impl Maker {
    /// Looks one of this maker's parts up by its number.
    ///
    /// # Arguments
    ///
    /// * `number` - The part's number, as written: `ina226`.
    ///
    /// # Returns
    ///
    /// The part, or `None` where TCS does not know it as this maker's.
    pub fn part(&self, number: &str) -> Option<&'static Part> {
        self.parts.iter().find(|part| part.number == number)
    }
}

/// The maker TCS knows a part number as, whoever a file says made it.
///
/// For a message to a file that puts a part under the wrong maker, which is
/// told the right one.
///
/// # Arguments
///
/// * `number` - The part's number, as written.
///
/// # Returns
///
/// The maker and the part, or `None` where no maker TCS knows makes it.
pub fn maker_of(number: &str) -> Option<(&'static Maker, &'static Part)> {
    MAKERS
        .iter()
        .find_map(|maker| maker.part(number).map(|part| (maker, part)))
}

/// The number of an `unk-` part number.
///
/// `unk-` and a whole number from 1, in decimal, with no leading zeros, so
/// that each number has one spelling and `unk-01` cannot be a second name
/// for `unk-1`.
///
/// # Arguments
///
/// * `number` - A part number, as written.
///
/// # Returns
///
/// The number, or `None` where `number` is not an `unk-` part number at all.
///
/// # Errors
///
/// Where `number` begins `unk-` but what follows is not a whole number from
/// 1 with no leading zeros: what is wrong with it, in words.
pub fn unk_number(number: &str) -> Option<Result<u32, String>> {
    let digits = number.strip_prefix(UNK_PREFIX)?;
    let bad = || {
        format!(
            "\"{number}\" is not a part number for an unknown part: write \
             \"{UNK_PREFIX}\" and a whole number from 1, with no leading \
             zeros, such as \"{UNK_PREFIX}1\""
        )
    };
    if digits.is_empty()
        || !digits.bytes().all(|b| b.is_ascii_digit())
        || digits.starts_with('0')
    {
        return Some(Err(bad()));
    }
    Some(digits.parse::<u32>().map_err(|_| bad()))
}

/// Why a maker's or a part's name cannot be one, if it cannot.
///
/// A name is written in lower case, so that each maker and each part has one
/// spelling and `TI` cannot be a second maker beside `ti`; and it is a word
/// of letters, digits and the punctuation part numbers use -- `-`, `_`, `.`,
/// `/`, `+` -- with no spaces, since it is a key in YAML and an attribute in
/// XML.
///
/// # Arguments
///
/// * `what` - `manufacturer` or `part`, for the message.
/// * `name` - The name, as written.
///
/// # Returns
///
/// What is wrong with it, in words, or `None` where it is a name.
pub fn badly_named(what: &str, name: &str) -> Option<String> {
    if name.is_empty() {
        return Some(format!("a {what} with no name: write its name"));
    }
    if name.chars().any(|c| c.is_ascii_uppercase()) {
        return Some(format!(
            "{what} \"{name}\" is written in capitals: write it in lower \
             case, \"{}\"",
            name.to_ascii_lowercase()
        ));
    }
    let allowed = |c: char| {
        c.is_ascii_lowercase()
            || c.is_ascii_digit()
            || matches!(c, '-' | '_' | '.' | '/' | '+')
    };
    if let Some(c) = name.chars().find(|&c| !allowed(c)) {
        return Some(format!(
            "{what} \"{name}\" has {c:?} in it: a {what}'s name is letters, \
             digits and - _ . / +, with no spaces"
        ));
    }
    None
}

/// What is wrong with a maker's name, as a file writes it, if anything.
///
/// # Arguments
///
/// * `name` - The maker's name.
///
/// # Returns
///
/// What is wrong, in words, or `None` for a maker's name. A maker TCS does
/// not know is a name: see the module's description.
pub fn maker_refused(name: &str) -> Option<String> {
    badly_named("manufacturer", name)
}

/// What is wrong with a part number under a maker, for a node of a kind, if
/// anything.
///
/// The one statement of what a part's place in a file is held to, which the
/// configuration's readers and the simulator file's both ask.
///
/// # Arguments
///
/// * `kind`   - The kind of node it is written under.
/// * `maker`  - The maker it is written under.
/// * `number` - The part number.
///
/// # Returns
///
/// What is wrong, in words, or `None` where the part may be there: a part
/// TCS knows, under its own maker and of a kind it can be; an `unk-` part
/// under any maker; or a part number TCS does not know.
pub fn part_refused(kind: DHType, maker: &str, number: &str) -> Option<String> {
    if let Some(why) = badly_named("part", number) {
        return Some(why);
    }
    if let Some(unk) = unk_number(number) {
        return unk.err();
    }
    let (made_by, part) = maker_of(number)?;
    if made_by.name != maker {
        return Some(format!(
            "part {number} is {}'s, so it is written under manufacturer {}, \
             and not under {maker}",
            made_by.called, made_by.name
        ));
    }
    if !part.kinds.contains(&kind) {
        let kinds: Vec<&str> =
            part.kinds.iter().map(|kind| kind.spelling()).collect();
        return Some(format!(
            "part {number}, {}'s {}, cannot be {} {} node: it can be {}",
            made_by.called,
            part.what,
            kind.article(),
            kind.spelling(),
            kinds.join(" or ")
        ));
    }
    None
}

/// The part TCS knows a node to be, where it knows it.
///
/// # Arguments
///
/// * `maker`  - The maker the node is under.
/// * `number` - The part number it is under.
///
/// # Returns
///
/// The part, or `None` where it is one TCS does not know, and so is not
/// checked against anything.
pub fn known(maker: &str, number: &str) -> Option<&'static Part> {
    self::maker(maker)?.part(number)
}

/// Whether an I2C address is one a part can answer at.
///
/// # Arguments
///
/// * `part`    - The part.
/// * `address` - The node's address.
///
/// # Returns
///
/// `true` where the part's addresses are not checked or `address` is one of
/// them.
pub fn answers_at(part: &Part, address: u16) -> bool {
    part.i2c_addresses.is_empty()
        || part
            .i2c_addresses
            .iter()
            .any(|&(low, high)| (low..=high).contains(&address))
}

/// What is wrong with a register a node names, against its part's
/// registers, if anything is.
///
/// # Arguments
///
/// * `part`     - The part.
/// * `register` - The register named.
/// * `bytes`    - The size given it.
/// * `written`  - Whether the node writes it, in its `setup`.
///
/// # Returns
///
/// A message naming the register and the part, for a register the part
/// does not have, a size not its own, or a write to one it does not let be
/// written; `None` where it is right, or the part's registers are not
/// stated.
pub fn register_refused(
    part: &Part,
    register: u8,
    bytes: u8,
    written: bool,
) -> Option<String> {
    if part.registers.is_empty() {
        return None;
    }
    let Some(stated) = part.registers.iter().find(|r| r.number == register)
    else {
        let has: Vec<String> = part
            .registers
            .iter()
            .map(|r| format!("{:#04x}", r.number))
            .collect();
        return Some(format!(
            "the {} has no register {register:#04x}: it has {}",
            part.number,
            has.join(", ")
        ));
    };
    if stated.bytes != bytes {
        return Some(format!(
            "the {}'s register {register:#04x}, {}, is {} bytes, not \
             {bytes}",
            part.number, stated.name, stated.bytes
        ));
    }
    if written && !stated.writable {
        let can: Vec<String> = part
            .registers
            .iter()
            .filter(|r| r.writable)
            .map(|r| format!("{:#04x}", r.number))
            .collect();
        return Some(format!(
            "the {}'s register {register:#04x}, {}, cannot be written: \
             only {} can",
            part.number,
            stated.name,
            can.join(", ")
        ));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn makers_and_their_parts_are_in_name_order_and_named_well() {
        // The table is read by people and listed in messages, so its order
        // is the one a reader expects, and every name in it is one a file
        // may write.
        for pair in MAKERS.windows(2) {
            assert!(
                pair[0].name < pair[1].name,
                "{} {}",
                pair[0].name,
                pair[1].name
            );
        }
        for maker in MAKERS {
            assert_eq!(badly_named("manufacturer", maker.name), None);
            assert_ne!(maker.name, UNKNOWN);
            assert!(!maker.parts.is_empty(), "{}", maker.name);
            for pair in maker.parts.windows(2) {
                assert!(pair[0].number < pair[1].number);
            }
            for part in maker.parts {
                assert_eq!(badly_named("part", part.number), None);
                assert!(!part.number.starts_with(UNK_PREFIX));
                assert!(!part.kinds.is_empty(), "{}", part.number);
                assert!(part.kinds.iter().all(|kind| kind.is_hardware()));
                if !part.i2c_addresses.is_empty() {
                    assert!(part
                        .kinds
                        .iter()
                        .any(|kind| kind.reached_as() == DHType::I2c));
                }
            }
        }
    }

    #[test]
    fn a_part_number_is_one_makers() {
        // A part number names one part, so a file that puts it under the
        // wrong maker can be told the right one.
        let mut numbers: Vec<&str> = MAKERS
            .iter()
            .flat_map(|maker| maker.parts.iter().map(|part| part.number))
            .collect();
        let all = numbers.len();
        numbers.sort();
        numbers.dedup();
        assert_eq!(numbers.len(), all);
        assert_eq!(maker_of("ina226").unwrap().0.name, "ti");
        assert!(maker_of("ina999").is_none());
    }

    #[test]
    fn an_unknown_part_number_is_unk_and_a_number_from_one() {
        assert_eq!(unk_number("ina226"), None);
        assert_eq!(unk_number("unk-1"), Some(Ok(1)));
        assert_eq!(unk_number("unk-42"), Some(Ok(42)));
        for bad in ["unk-", "unk-0", "unk-01", "unk-x", "unk--1", "unk-1a"] {
            assert!(matches!(unk_number(bad), Some(Err(_))), "{bad}");
        }
    }

    #[test]
    fn a_name_is_lower_case_with_no_spaces() {
        assert_eq!(badly_named("part", "ms5837-30ba"), None);
        assert!(badly_named("part", "INA226").unwrap().contains("ina226"));
        assert!(badly_named("manufacturer", "texas instruments").is_some());
        assert!(badly_named("manufacturer", "").is_some());
    }

    #[test]
    fn an_address_is_checked_only_where_the_part_gives_them() {
        let ina226 = maker("ti").unwrap().part("ina226").unwrap();
        assert!(answers_at(ina226, 0x40));
        assert!(answers_at(ina226, 0x4F));
        assert!(!answers_at(ina226, 0x50));
        let ants = maker("isispace").unwrap().part("ants").unwrap();
        assert!(answers_at(ants, 0x31));
    }

    #[test]
    fn every_device_kind_is_one_a_part_could_be() {
        // Every kind but network and device-file is a device.
        let devices: Vec<DHType> = DHType::ALL
            .into_iter()
            .filter(|kind| kind.is_hardware())
            .collect();
        assert_eq!(devices.len(), DHType::ALL.len() - 2);
        assert!(!DHType::Network.is_hardware());
        assert!(!DHType::DeviceFile.is_hardware());
    }
}

//! TI's INA226 current and power monitor, as its datasheet gives it
//! (<https://www.ti.com/lit/ds/symlink/ina226.pdf>).
//!
//! It measures the voltage across a shunt and the voltage of the bus it is
//! on, each by a conversion whose averaging and time the configuration
//! register sets, and works out the current and the power from them with
//! the calibration the vehicle writes. Its alert pin is not modelled: there
//! is no line for it to drive. The flags it would act on are kept in
//! mask/enable, where a driver reads them.

/// The configuration register.
pub const CONFIGURATION: u8 = 0x00;
/// The shunt voltage register: 2.5 µV a count, signed.
pub const SHUNT_VOLTAGE: u8 = 0x01;
/// The bus voltage register: 1.25 mV a count.
pub const BUS_VOLTAGE: u8 = 0x02;
/// The power register: 25 times the current's step a count.
pub const POWER: u8 = 0x03;
/// The current register: the calibration's step a count, signed.
pub const CURRENT: u8 = 0x04;
/// The calibration register.
pub const CALIBRATION: u8 = 0x05;
/// The mask/enable register: the alert's sources and the flags.
pub const MASK_ENABLE: u8 = 0x06;
/// The alert limit register.
pub const ALERT_LIMIT: u8 = 0x07;
/// The manufacturer ID register, reading `0x5449`, "TI".
pub const MANUFACTURER_ID: u8 = 0xFE;
/// The die ID register, reading `0x2260`.
pub const DIE_ID: u8 = 0xFF;

/// The configuration register's value at power-on.
pub const CONFIGURATION_AT_RESET: u16 = 0x4127;
/// The configuration register's reset bit, which clears itself.
const RESET: u16 = 0x8000;
/// Mask/enable's conversion ready flag.
const CONVERSION_READY: u16 = 0x0008;
/// Mask/enable's math overflow flag.
const OVERFLOW: u16 = 0x0004;
/// The bits of mask/enable the vehicle may write: the alert's sources, its
/// latch and its polarity. The flags are the chip's.
const MASK_WRITABLE: u16 = 0xFC03;

/// One count of the shunt voltage register, in volts.
pub const SHUNT_STEP: f64 = 2.5e-6;
/// One count of the bus voltage register, in volts.
pub const BUS_STEP: f64 = 1.25e-3;

/// The averages the configuration's AVG bits choose, by their value.
const AVERAGES: [f64; 8] = [1.0, 4.0, 16.0, 64.0, 128.0, 256.0, 512.0, 1024.0];
/// The conversion times its VBUSCT and VSHCT bits choose, in seconds.
const CONVERSION_TIMES: [f64; 8] = [
    140e-6, 204e-6, 332e-6, 588e-6, 1.1e-3, 2.116e-3, 4.156e-3, 8.244e-3,
];

/// One INA226.
#[derive(Debug, Clone)]
pub struct Ina226 {
    /// The resistance of the shunt it measures across, in ohms: the
    /// board's, from the simulator file.
    shunt: f64,
    /// The configuration register.
    configuration: u16,
    /// The shunt voltage register.
    shunt_voltage: u16,
    /// The bus voltage register.
    bus_voltage: u16,
    /// The power register.
    power: u16,
    /// The current register.
    current: u16,
    /// The calibration register.
    calibration: u16,
    /// The mask/enable register.
    mask_enable: u16,
    /// The alert limit register.
    alert_limit: u16,
    /// When its last conversion finished, in simulated seconds; `None`
    /// before the first.
    converted: Option<f64>,
    /// Whether a triggered conversion is asked for and not yet made.
    triggered: bool,
}

impl Ina226 {
    /// An INA226 as it powers on: its configuration's default, and
    /// calibration still zero, so it gives no current or power.
    ///
    /// # Arguments
    ///
    /// * `shunt` - The shunt's resistance, in ohms.
    ///
    /// # Returns
    ///
    /// The chip.
    pub fn new(shunt: f64) -> Ina226 {
        Ina226 {
            shunt,
            configuration: CONFIGURATION_AT_RESET,
            shunt_voltage: 0,
            bus_voltage: 0,
            power: 0,
            current: 0,
            calibration: 0,
            mask_enable: 0,
            alert_limit: 0,
            converted: None,
            triggered: false,
        }
    }

    /// What a register holds.
    ///
    /// # Arguments
    ///
    /// * `register` - The register.
    ///
    /// # Returns
    ///
    /// Its value, or `None` for a register the INA226 has not.
    pub fn read(&self, register: u8) -> Option<u16> {
        Some(match register {
            CONFIGURATION => self.configuration,
            SHUNT_VOLTAGE => self.shunt_voltage,
            BUS_VOLTAGE => self.bus_voltage,
            POWER => self.power,
            CURRENT => self.current,
            CALIBRATION => self.calibration,
            MASK_ENABLE => self.mask_enable,
            ALERT_LIMIT => self.alert_limit,
            MANUFACTURER_ID => 0x5449,
            DIE_ID => 0x2260,
            _ => return None,
        })
    }

    /// Writes a register, as the datasheet says: the reset bit puts every
    /// register back to its power-on value; a triggered mode converts once
    /// each time the configuration is written; a read-only register is
    /// left as it is.
    ///
    /// # Arguments
    ///
    /// * `register` - The register.
    /// * `value`    - What is written.
    /// * `seconds`  - The simulated time of the write.
    pub fn write(&mut self, register: u8, value: u16, seconds: f64) {
        let _ = seconds;
        match register {
            CONFIGURATION if value & RESET != 0 => {
                *self = Ina226::new(self.shunt)
            }
            CONFIGURATION => {
                // Bits 14 to 12 read back as written, as on the part, whose
                // datasheet gives them as 100b at reset.
                self.configuration = value;
                self.triggered = matches!(self.mode(), 1..=3);
            }
            // Bit 15 of calibration is not used, and reads nought.
            CALIBRATION => self.calibration = value & 0x7FFF,
            MASK_ENABLE => {
                self.mask_enable = (value & MASK_WRITABLE)
                    | (self.mask_enable & !MASK_WRITABLE)
            }
            ALERT_LIMIT => self.alert_limit = value,
            _ => {}
        }
    }

    /// Its operating mode: the configuration's three lowest bits.
    ///
    /// # Returns
    ///
    /// 0 or 4 for shutdown, 1 to 3 triggered, 5 to 7 continuous: 1 and 5
    /// the shunt alone, 2 and 6 the bus alone, 3 and 7 both.
    fn mode(&self) -> u16 {
        self.configuration & 0x7
    }

    /// How long one conversion of everything its mode measures takes, by
    /// its averaging and its conversion times.
    ///
    /// # Returns
    ///
    /// The time, in seconds.
    fn conversion_time(&self) -> f64 {
        let field =
            |shift: u16| usize::from((self.configuration >> shift) & 0x7);
        let averages = AVERAGES[field(9)];
        let bus = CONVERSION_TIMES[field(6)];
        let shunt = CONVERSION_TIMES[field(3)];
        let each = match self.mode() & 0x3 {
            1 => shunt,
            2 => bus,
            _ => shunt + bus,
        };
        averages * each
    }

    /// Brings the results up to a moment: a conversion if one is due, by
    /// the datasheet's arithmetic, saturating where the part does.
    ///
    /// # Arguments
    ///
    /// * `bus`     - The bus voltage, in volts.
    /// * `current` - The current through the shunt, in amperes.
    /// * `seconds` - The simulated time.
    pub fn step(&mut self, bus: f64, current: f64, seconds: f64) {
        let mode = self.mode();
        let due = match mode {
            0 | 4 => false,
            1..=3 => std::mem::take(&mut self.triggered),
            _ => self
                .converted
                .is_none_or(|last| seconds - last >= self.conversion_time()),
        };
        if !due {
            return;
        }
        let both = mode & 0x3 == 3 || mode & 0x3 == 0;
        if mode & 0x3 == 1 || both {
            let counts = (current * self.shunt / SHUNT_STEP).round();
            self.shunt_voltage =
                counts.clamp(i16::MIN as f64, i16::MAX as f64) as i16 as u16;
        }
        if mode & 0x3 == 2 || both {
            let counts = (bus / BUS_STEP).round();
            self.bus_voltage = counts.clamp(0.0, 0x7FFF as f64) as u16;
        }
        // The current is the shunt voltage times calibration over 2048, and
        // the power the current times the bus voltage over 20000, as the
        // datasheet works them out; an overflow saturates, and says so.
        let shunt = i64::from(self.shunt_voltage as i16);
        let amps = shunt * i64::from(self.calibration) / 2048;
        let overflow = amps > i64::from(i16::MAX) || amps < i64::from(i16::MIN);
        self.current =
            amps.clamp(i16::MIN.into(), i16::MAX.into()) as i16 as u16;
        let watts =
            (amps.abs().min(0x7FFF) * i64::from(self.bus_voltage)) / 20000;
        self.power = watts.min(0xFFFF) as u16;
        self.mask_enable |= CONVERSION_READY;
        if overflow {
            self.mask_enable |= OVERFLOW;
        } else {
            self.mask_enable &= !OVERFLOW;
        }
        self.converted = Some(seconds);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// With its calibration still zero, as it starts, it gives the shunt
    /// and bus voltages and no current or power; calibrated for a 2 mΩ
    /// shunt and a 1 mA step, 0.00512 / (0.001 A × 0.002 Ω) = 2560, one
    /// ampere at twelve volts reads as the datasheet works it out.
    #[test]
    fn it_reads_as_the_datasheet_works_it_out() {
        let mut chip = Ina226::new(0.002);
        chip.step(12.0, 1.0, 0.0);
        assert_eq!(chip.read(SHUNT_VOLTAGE), Some(800));
        assert_eq!(chip.read(BUS_VOLTAGE), Some(9600));
        assert_eq!(chip.read(CURRENT), Some(0));
        assert_eq!(chip.read(POWER), Some(0));

        chip.write(CALIBRATION, 2560, 0.0);
        // The default averages one 1.1 ms conversion of each.
        chip.step(12.0, 1.0, 0.0022);
        assert_eq!(chip.read(CURRENT), Some(1000), "1 A in 1 mA steps");
        assert_eq!(chip.read(POWER), Some(480), "12 W in 25 mW steps");
        assert_ne!(chip.read(MASK_ENABLE).unwrap() & CONVERSION_READY, 0);

        // A current the other way is negative, two's complement.
        chip.step(12.0, -0.5, 0.0044);
        assert_eq!(chip.read(SHUNT_VOLTAGE), Some((-400i16) as u16));
        assert_eq!(chip.read(CURRENT), Some((-500i16) as u16));
    }

    /// It saturates where the part does: ±81.92 mV across the shunt, and
    /// 40.96 V on the bus.
    #[test]
    fn it_saturates_where_the_part_does() {
        let mut chip = Ina226::new(1.0);
        chip.step(50.0, 1.0, 0.0);
        assert_eq!(chip.read(SHUNT_VOLTAGE), Some(0x7FFF));
        assert_eq!(chip.read(BUS_VOLTAGE), Some(0x7FFF));
    }

    /// Its identity reads TI's values, its read-only registers do not take
    /// a write, shutdown stops conversions, a triggered mode converts once
    /// each time it is written, and the reset bit puts everything back.
    #[test]
    fn writes_do_what_the_datasheet_says() {
        let mut chip = Ina226::new(0.002);
        assert_eq!(chip.read(MANUFACTURER_ID), Some(0x5449));
        assert_eq!(chip.read(DIE_ID), Some(0x2260));
        assert_eq!(chip.read(CONFIGURATION), Some(CONFIGURATION_AT_RESET));
        chip.write(BUS_VOLTAGE, 1234, 0.0);
        assert_eq!(chip.read(BUS_VOLTAGE), Some(0));

        chip.write(CONFIGURATION, 0x4120, 0.0);
        chip.step(12.0, 1.0, 1.0);
        assert_eq!(chip.read(BUS_VOLTAGE), Some(0), "shut down");

        chip.write(CONFIGURATION, 0x4123, 1.0);
        chip.step(12.0, 1.0, 2.0);
        assert_eq!(chip.read(BUS_VOLTAGE), Some(9600), "triggered once");
        chip.step(6.0, 1.0, 3.0);
        assert_eq!(chip.read(BUS_VOLTAGE), Some(9600), "and only once");

        chip.write(CALIBRATION, 2560, 3.0);
        chip.write(CONFIGURATION, RESET, 3.0);
        assert_eq!(chip.read(CALIBRATION), Some(0));
        assert_eq!(chip.read(CONFIGURATION), Some(CONFIGURATION_AT_RESET));
    }
}

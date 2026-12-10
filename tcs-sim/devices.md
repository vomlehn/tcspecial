# The devices tcs-sim simulates

<!-- Written by tcs-sim/tests/devices.rs from
tcsprotocol/src/node/chip/mod.rs: run the tests with
TCS_SIM_WRITE_DEVICES=1 to write it again, and do not edit it by
hand. -->

Every part TCS knows, by what it does: a sensor is read, an actuator
is driven, and a sensor/actuator is both. A configuration names a
part by its manufacturer and part number, as those columns write
them, and tcs-sim simulates a node of it over the interface
its type gives -- a serial line, an I2C or SPI bus, GPIO lines. The
parts, and these tables, come from one list, in
`tcsprotocol/src/node/chip/mod.rs`.

## What the last two columns say

tcs-sim always stands in for a node's device at the far end of its
interface, so that tcspecial reaches something; what that something
can be is a part of its own only where tcs-sim has a model of the
part -- its registers or commands, as its datasheet lays them out,
and how its readings follow from the physical model it measures, so
that it answers as the part would. The last two columns say where
such a model is, by where tcspecial finds it:

- **Simulated device**: the model at an endpoint of tcs-sim's own, a
  pseudo-terminal where a serial line would be or a socket where a
  network would be. tcspecial tells one from what it finds at the
  endpoint, and allows it only in a run whose simulator file says
  `simulate: some` or `all`.
- **Dummy device**: the model served through one of the kernel's
  dummy devices -- the i2c-stub for a part on I2C, gpio-sim, vcan,
  iio_dummy -- which tcspecial reaches as it would the hardware,
  and which it also allows only in a run that simulates.

A part with neither is still simulated as its interface, bytes or
lines that follow the simulator file, but not as itself.

What a node of a part is in a running configuration is still what
it is joined to: tcs-sim's and tcs-cfge's windows call a node a
sensor where its readings go towards the ground, and an actuator
where commands reach it.

## Sensors

Parts that are only read: what each says goes towards the ground.

| Name | Description | Manufacturer | Part number | Simulated device | Dummy device |
|---|---|---|---|---|---|
| Oxygen Optode 4831 | Dissolved oxygen optode | Aanderaa (`aanderaa`) | `4831` | no | no |
| AD7124-4 | 24-bit sigma-delta ADC | Analog Devices (`adi`) | `ad7124-4` | no | no |
| ADT7420 | 16-bit temperature sensor | Analog Devices (`adi`) | `adt7420` | no | no |
| ADXL345 | Three-axis accelerometer | Analog Devices (`adi`) | `adxl345` | no | no |
| ADXL355 | Low-noise three-axis accelerometer | Analog Devices (`adi`) | `adxl355` | no | no |
| LTC2945 | Wide-range power monitor | Analog Devices (`adi`) | `ltc2945` | no | no |
| LTC2991 | Octal voltage, current and temperature monitor | Analog Devices (`adi`) | `ltc2991` | no | no |
| MAX17048 | One-cell fuel gauge | Analog Devices (`adi`) | `max17048` | no | no |
| MAX31856 | Thermocouple-to-digital converter | Analog Devices (`adi`) | `max31856` | no | no |
| MAX31865 | RTD-to-digital converter | Analog Devices (`adi`) | `max31865` | no | no |
| A1120 | Unipolar Hall switch | Allegro MicroSystems (`allegro`) | `a1120` | no | no |
| AS5048A | 14-bit magnetic angle sensor | ams OSRAM (`ams-osram`) | `as5048a` | no | no |
| AS5600 | 12-bit magnetic angle sensor | ams OSRAM (`ams-osram`) | `as5600` | no | no |
| TF-Luna | Laser rangefinder | Benewake (`benewake`) | `tf-luna` | no | no |
| Ping Sonar Altimeter and Echosounder | Sonar altimeter and echosounder | Blue Robotics (`blue-robotics`) | `ping2` | no | no |
| Ping360 | Scanning imaging sonar | Blue Robotics (`blue-robotics`) | `ping360` | no | no |
| Power Sense Module | Analog voltage and current sensor | Blue Robotics (`blue-robotics`) | `power-sense-module` | no | no |
| SOS Leak Sensor | Leak sensor | Blue Robotics (`blue-robotics`) | `sos-leak-sensor` | no | no |
| BME280 | Pressure, temperature and humidity sensor | Bosch Sensortec (`bosch`) | `bme280` | no | no |
| BME688 | Pressure, temperature, humidity and gas sensor | Bosch Sensortec (`bosch`) | `bme688` | no | no |
| BMI088 | Six-axis inertial measurement unit | Bosch Sensortec (`bosch`) | `bmi088` | no | no |
| BMP388 | Barometric pressure sensor | Bosch Sensortec (`bosch`) | `bmp388` | no | no |
| BMP390 | Barometric pressure sensor | Bosch Sensortec (`bosch`) | `bmp390` | no | no |
| BNO055 | Nine-axis orientation sensor | Bosch Sensortec (`bosch`) | `bno055` | no | no |
| LIDAR-Lite v3 | Laser rangefinder | Garmin (`garmin`) | `lidar-lite-v3` | no | no |
| WindSonic M | Ultrasonic wind sensor | Gill Instruments (`gill`) | `windsonic-m` | no | no |
| MMC5983MA | Three-axis magnetometer | Memsic (`memsic`) | `mmc5983ma` | no | no |
| MCP3208 | 12-bit SAR ADC | Microchip Technology (`microchip`) | `mcp3208` | no | no |
| MCP9808 | Temperature sensor | Microchip Technology (`microchip`) | `mcp9808` | no | no |
| MTi-630 | Attitude and heading reference system | Movella (Xsens) (`movella`) | `mti-630` | no | no |
| Signature1000 | Acoustic Doppler current profiler | Nortek (`nortek`) | `signature1000` | no | no |
| OEM719 | Multi-frequency GNSS receiver | NovAtel (`novatel`) | `oem719` | no | no |
| SMART7 | GNSS receiver and antenna | NovAtel (`novatel`) | `smart7` | no | no |
| LM75B | Temperature sensor | NXP Semiconductors (`nxp`) | `lm75b` | no | no |
| RM3100 | Magnetometer | PNI Sensor (`pni`) | `rm3100` | no | no |
| RBRlegato3 | Conductivity, temperature and depth sensor | RBR (`rbr`) | `legato3` | no | no |
| ST-16RT2 | Star tracker | Rocket Lab (`rocket-lab`) | `st-16rt2` | no | no |
| STIM210 | Gyro | Safran (`safran`) | `stim210` | no | no |
| STIM300 | Inertial measurement unit | Safran (`safran`) | `stim300` | no | no |
| ECO FLBBCD | Fluorescence, backscatter and CDOM sensor | Sea-Bird Scientific (`sea-bird`) | `eco-flbbcd` | no | no |
| GPCTD | Glider payload CTD | Sea-Bird Scientific (`sea-bird`) | `gpctd` | no | no |
| SBE 37 MicroCAT | Moored conductivity, temperature and depth recorder | Sea-Bird Scientific (`sea-bird`) | `sbe37` | no | no |
| SBE 63 | Dissolved oxygen sensor | Sea-Bird Scientific (`sea-bird`) | `sbe63` | no | no |
| SGP41 | VOC and NOx sensor | Sensirion (`sensirion`) | `sgp41` | no | no |
| SHT31 | Humidity and temperature sensor | Sensirion (`sensirion`) | `sht31` | no | no |
| SHT45 | Humidity and temperature sensor | Sensirion (`sensirion`) | `sht45` | no | no |
| RPLIDAR A2 | 2D lidar | Slamtec (`slamtec`) | `rplidar-a2` | no | no |
| LIS2MDL | Three-axis magnetometer | STMicroelectronics (`st`) | `lis2mdl` | no | no |
| LIS3MDL | Three-axis magnetometer | STMicroelectronics (`st`) | `lis3mdl` | no | no |
| LPS22HB | MEMS barometer | STMicroelectronics (`st`) | `lps22hb` | no | no |
| LSM6DSO | Six-axis inertial measurement unit | STMicroelectronics (`st`) | `lsm6dso` | no | no |
| ICM-20948 | Nine-axis inertial measurement unit | TDK InvenSense (`tdk`) | `icm-20948` | no | no |
| ICM-42688-P | Six-axis inertial measurement unit | TDK InvenSense (`tdk`) | `icm-42688-p` | no | no |
| MS5611-01BA03 | Barometric altimeter | TE Connectivity (`te`) | `ms5611-01ba03` | no | no |
| MS5837-30BA | Pressure sensor | TE Connectivity (`te`) | `ms5837-30ba` | no | no |
| Lepton 3.5 | Radiometric thermal camera core | Teledyne FLIR (`teledyne-flir`) | `lepton-3.5` | no | no |
| Pathfinder DVL | Doppler velocity log | Teledyne RD Instruments (`teledyne-rdi`) | `pathfinder` | no | no |
| Workhorse Sentinel ADCP | Acoustic Doppler current profiler | Teledyne RD Instruments (`teledyne-rdi`) | `workhorse-sentinel` | no | no |
| ADC128S102QML-SP | Radiation-hardened 12-bit ADC | Texas Instruments (`ti`) | `adc128s102qml-sp` | no | no |
| ADS1115 | 16-bit delta-sigma ADC | Texas Instruments (`ti`) | `ads1115` | no | no |
| ADS1248 | 24-bit delta-sigma ADC | Texas Instruments (`ti`) | `ads1248` | no | no |
| BQ34Z100-R2 | Multi-cell fuel gauge | Texas Instruments (`ti`) | `bq34z100-r2` | no | no |
| DRV5032 | Digital Hall switch | Texas Instruments (`ti`) | `drv5032` | no | no |
| HDC3020 | Humidity and temperature sensor | Texas Instruments (`ti`) | `hdc3020` | no | no |
| INA219 | Current and power monitor | Texas Instruments (`ti`) | `ina219` | no | no |
| INA226 | Current and power monitor | Texas Instruments (`ti`) | `ina226` | no | yes |
| INA228 | Power, energy and charge monitor | Texas Instruments (`ti`) | `ina228` | no | no |
| INA260 | Current and power monitor with internal shunt | Texas Instruments (`ti`) | `ina260` | no | no |
| INA3221 | Three-channel shunt and bus monitor | Texas Instruments (`ti`) | `ina3221` | no | no |
| INA901-SP | Radiation-hardened current-shunt amplifier | Texas Instruments (`ti`) | `ina901-sp` | no | no |
| LM71 | Temperature sensor | Texas Instruments (`ti`) | `lm71` | no | no |
| OPT3001 | Ambient light sensor | Texas Instruments (`ti`) | `opt3001` | no | no |
| TMP101 | Temperature sensor | Texas Instruments (`ti`) | `tmp101` | no | no |
| TMP102 | Low-power temperature sensor | Texas Instruments (`ti`) | `tmp102` | no | no |
| TMP117 | High-accuracy temperature sensor | Texas Instruments (`ti`) | `tmp117` | no | no |
| TMP461-SP | Radiation-hardened remote-diode temperature sensor | Texas Instruments (`ti`) | `tmp461-sp` | no | no |
| PA500 | Altimeter | Tritech (`tritech`) | `pa500` | no | no |
| MAX-M10S | GNSS receiver | u-blox (`u-blox`) | `max-m10s` | no | no |
| NEO-M8N | GNSS receiver | u-blox (`u-blox`) | `neo-m8n` | no | no |
| ZED-F9P | Multi-band RTK GNSS receiver | u-blox (`u-blox`) | `zed-f9p` | no | no |
| WXT536 | Weather transmitter | Vaisala (`vaisala`) | `wxt536` | no | no |
| BPW34 | Silicon PIN photodiode, for a coarse sun sensor | Vishay (`vishay`) | `bpw34` | no | no |
| VEML7700 | Ambient light sensor | Vishay (`vishay`) | `veml7700` | no | no |

Table: The sensors TCS knows

## Actuators

Parts that are only driven: what the ground or a computation sends
reaches them.

| Name | Description | Manufacturer | Part number | Simulated device | Dummy device |
|---|---|---|---|---|---|
| AD5686R | Quad 16-bit DAC | Analog Devices (`adi`) | `ad5686r` | no | no |
| MCP4725 | 12-bit DAC with EEPROM | Microchip Technology (`microchip`) | `mcp4725` | no | no |
| PCA9685 | 16-channel PWM controller | NXP Semiconductors (`nxp`) | `pca9685` | no | no |
| Slocum ejection weight | Emergency ejection weight, dropped by a burn wire | Teledyne Webb Research (`teledyne-webb`) | `slocum-ejection-weight` | no | no |
| DAC121S101QML-SP | Radiation-hardened 12-bit DAC | Texas Instruments (`ti`) | `dac121s101qml-sp` | no | no |
| DRV8871 | Brushed-DC H-bridge motor driver | Texas Instruments (`ti`) | `drv8871` | no | no |
| TPS22918 | Load switch | Texas Instruments (`ti`) | `tps22918` | no | no |
| TPS22965 | Load switch | Texas Instruments (`ti`) | `tps22965` | no | no |
| TB6612FNG | Dual H-bridge motor driver | Toshiba (`toshiba`) | `tb6612fng` | no | no |

Table: The actuators TCS knows

## Sensors/actuators

Parts that are both read and driven: each reports, and takes
commands.

| Name | Description | Manufacturer | Part number | Simulated device | Dummy device |
|---|---|---|---|---|---|
| DS3231 | Temperature-compensated real-time clock | Analog Devices (`adi`) | `ds3231` | no | no |
| RoboClaw 2x30A | Dual brushed motor controller | Basicmicro (`basicmicro`) | `roboclaw-2x30a` | no | no |
| NanoPower P31u | Power system | GomSpace (`gomspace`) | `nanopower-p31u` | no | no |
| Iridium 9603N | Short Burst Data satellite modem | Iridium (`iridium`) | `9603n` | no | no |
| ANTS | Antenna system | ISISpace (`isispace`) | `ants` | no | no |
| RV-3028-C7 | Very-low-power real-time clock | Micro Crystal (`micro-crystal`) | `rv-3028-c7` | no | no |
| 24LC256 | 256 Kbit EEPROM | Microchip Technology (`microchip`) | `24lc256` | no | no |
| MCP23017 | 16-bit I/O expander | Microchip Technology (`microchip`) | `mcp23017` | no | no |
| ODrive S1 | Brushless motor controller | ODrive Robotics (`odrive`) | `odrive-s1` | no | no |
| RFD900x | Telemetry radio | RFDesign (`rfdesign`) | `rfd900x` | no | no |
| Dynamixel XM430-W350 | Smart servo | ROBOTIS (`robotis`) | `xm430-w350` | no | no |
| DRV8833 | Dual H-bridge motor driver | Texas Instruments (`ti`) | `drv8833` | no | no |
| TCA9548A | Eight-channel I2C switch | Texas Instruments (`ti`) | `tca9548a` | no | no |
| TCA9555 | 16-bit I/O expander | Texas Instruments (`ti`) | `tca9555` | no | no |
| TPS2553-1 | Current limiter | Texas Instruments (`ti`) | `tps2553-1` | no | no |
| TPS25940 | EFuse with fault and power-good outputs | Texas Instruments (`ti`) | `tps25940` | no | no |
| Micro-Modem 2 | Acoustic modem | Woods Hole Oceanographic Institution (`whoi`) | `micromodem-2` | no | no |

Table: The sensors/actuators TCS knows

## See also

- [tcs-sim](https://vomlehn.github.io/tcspecial/tcs-sim/index.html):
  the simulator these are simulated by.
- [The tcs-sim manual](https://vomlehn.github.io/tcspecial/docs/tcs-sim.html).
- [The tcs-sim design](https://vomlehn.github.io/tcspecial/docs/tcs-sim-design.html),
  whose "Simulated Chips" says how a part is simulated register by
  register.

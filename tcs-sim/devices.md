# The devices tcs-sim simulates

<!-- Written by tcs-sim/tests/devices.rs from
tcsprotocol/src/node/chip/mod.rs: run the tests with
TCS_SIM_WRITE_DEVICES=1 to write it again, and do not edit it by
hand. -->

Every part TCS knows, by what it does: a sensor is read, an actuator
is driven, and a sensor/actuator is both. A configuration names a
part by its manufacturer and part number, as the last two columns
write them, and tcs-sim simulates a node of it over the interface
its type gives -- a serial line, an I2C or SPI bus, GPIO lines. A
part simulated register by register, as its datasheet lays the
registers out, says so in its description. The parts, and these
tables, come from one list, in `tcsprotocol/src/node/chip/mod.rs`.

What a node of a part is in a running configuration is still what
it is joined to: tcs-sim's and tcs-cfge's windows call a node a
sensor where its readings go towards the ground, and an actuator
where commands reach it.

## Sensors

Parts that are only read: what each says goes towards the ground.

| Name | Description | Manufacturer | Part number |
|---|---|---|---|
| Oxygen Optode 4831 | Dissolved oxygen optode | Aanderaa (`aanderaa`) | `4831` |
| AD7124-4 | 24-bit sigma-delta ADC | Analog Devices (`adi`) | `ad7124-4` |
| ADT7420 | 16-bit temperature sensor | Analog Devices (`adi`) | `adt7420` |
| ADXL345 | Three-axis accelerometer | Analog Devices (`adi`) | `adxl345` |
| ADXL355 | Low-noise three-axis accelerometer | Analog Devices (`adi`) | `adxl355` |
| LTC2945 | Wide-range power monitor | Analog Devices (`adi`) | `ltc2945` |
| LTC2991 | Octal voltage, current and temperature monitor | Analog Devices (`adi`) | `ltc2991` |
| MAX17048 | One-cell fuel gauge | Analog Devices (`adi`) | `max17048` |
| MAX31856 | Thermocouple-to-digital converter | Analog Devices (`adi`) | `max31856` |
| MAX31865 | RTD-to-digital converter | Analog Devices (`adi`) | `max31865` |
| A1120 | Unipolar Hall switch | Allegro MicroSystems (`allegro`) | `a1120` |
| AS5048A | 14-bit magnetic angle sensor | ams OSRAM (`ams-osram`) | `as5048a` |
| AS5600 | 12-bit magnetic angle sensor | ams OSRAM (`ams-osram`) | `as5600` |
| TF-Luna | Laser rangefinder | Benewake (`benewake`) | `tf-luna` |
| Ping Sonar Altimeter and Echosounder | Sonar altimeter and echosounder | Blue Robotics (`blue-robotics`) | `ping2` |
| Ping360 | Scanning imaging sonar | Blue Robotics (`blue-robotics`) | `ping360` |
| Power Sense Module | Analog voltage and current sensor | Blue Robotics (`blue-robotics`) | `power-sense-module` |
| SOS Leak Sensor | Leak sensor | Blue Robotics (`blue-robotics`) | `sos-leak-sensor` |
| BME280 | Pressure, temperature and humidity sensor | Bosch Sensortec (`bosch`) | `bme280` |
| BME688 | Pressure, temperature, humidity and gas sensor | Bosch Sensortec (`bosch`) | `bme688` |
| BMI088 | Six-axis inertial measurement unit | Bosch Sensortec (`bosch`) | `bmi088` |
| BMP388 | Barometric pressure sensor | Bosch Sensortec (`bosch`) | `bmp388` |
| BMP390 | Barometric pressure sensor | Bosch Sensortec (`bosch`) | `bmp390` |
| BNO055 | Nine-axis orientation sensor | Bosch Sensortec (`bosch`) | `bno055` |
| LIDAR-Lite v3 | Laser rangefinder | Garmin (`garmin`) | `lidar-lite-v3` |
| WindSonic M | Ultrasonic wind sensor | Gill Instruments (`gill`) | `windsonic-m` |
| MMC5983MA | Three-axis magnetometer | Memsic (`memsic`) | `mmc5983ma` |
| MCP3208 | 12-bit SAR ADC | Microchip Technology (`microchip`) | `mcp3208` |
| MCP9808 | Temperature sensor | Microchip Technology (`microchip`) | `mcp9808` |
| MTi-630 | Attitude and heading reference system | Movella (Xsens) (`movella`) | `mti-630` |
| Signature1000 | Acoustic Doppler current profiler | Nortek (`nortek`) | `signature1000` |
| OEM719 | Multi-frequency GNSS receiver | NovAtel (`novatel`) | `oem719` |
| SMART7 | GNSS receiver and antenna | NovAtel (`novatel`) | `smart7` |
| LM75B | Temperature sensor | NXP Semiconductors (`nxp`) | `lm75b` |
| RM3100 | Magnetometer | PNI Sensor (`pni`) | `rm3100` |
| RBRlegato3 | Conductivity, temperature and depth sensor | RBR (`rbr`) | `legato3` |
| ST-16RT2 | Star tracker | Rocket Lab (`rocket-lab`) | `st-16rt2` |
| STIM210 | Gyro | Safran (`safran`) | `stim210` |
| STIM300 | Inertial measurement unit | Safran (`safran`) | `stim300` |
| ECO FLBBCD | Fluorescence, backscatter and CDOM sensor | Sea-Bird Scientific (`sea-bird`) | `eco-flbbcd` |
| GPCTD | Glider payload CTD | Sea-Bird Scientific (`sea-bird`) | `gpctd` |
| SBE 37 MicroCAT | Moored conductivity, temperature and depth recorder | Sea-Bird Scientific (`sea-bird`) | `sbe37` |
| SBE 63 | Dissolved oxygen sensor | Sea-Bird Scientific (`sea-bird`) | `sbe63` |
| SGP41 | VOC and NOx sensor | Sensirion (`sensirion`) | `sgp41` |
| SHT31 | Humidity and temperature sensor | Sensirion (`sensirion`) | `sht31` |
| SHT45 | Humidity and temperature sensor | Sensirion (`sensirion`) | `sht45` |
| RPLIDAR A2 | 2D lidar | Slamtec (`slamtec`) | `rplidar-a2` |
| LIS2MDL | Three-axis magnetometer | STMicroelectronics (`st`) | `lis2mdl` |
| LIS3MDL | Three-axis magnetometer | STMicroelectronics (`st`) | `lis3mdl` |
| LPS22HB | MEMS barometer | STMicroelectronics (`st`) | `lps22hb` |
| LSM6DSO | Six-axis inertial measurement unit | STMicroelectronics (`st`) | `lsm6dso` |
| ICM-20948 | Nine-axis inertial measurement unit | TDK InvenSense (`tdk`) | `icm-20948` |
| ICM-42688-P | Six-axis inertial measurement unit | TDK InvenSense (`tdk`) | `icm-42688-p` |
| MS5611-01BA03 | Barometric altimeter | TE Connectivity (`te`) | `ms5611-01ba03` |
| MS5837-30BA | Pressure sensor | TE Connectivity (`te`) | `ms5837-30ba` |
| Lepton 3.5 | Radiometric thermal camera core | Teledyne FLIR (`teledyne-flir`) | `lepton-3.5` |
| Pathfinder DVL | Doppler velocity log | Teledyne RD Instruments (`teledyne-rdi`) | `pathfinder` |
| Workhorse Sentinel ADCP | Acoustic Doppler current profiler | Teledyne RD Instruments (`teledyne-rdi`) | `workhorse-sentinel` |
| ADC128S102QML-SP | Radiation-hardened 12-bit ADC | Texas Instruments (`ti`) | `adc128s102qml-sp` |
| ADS1115 | 16-bit delta-sigma ADC | Texas Instruments (`ti`) | `ads1115` |
| ADS1248 | 24-bit delta-sigma ADC | Texas Instruments (`ti`) | `ads1248` |
| BQ34Z100-R2 | Multi-cell fuel gauge | Texas Instruments (`ti`) | `bq34z100-r2` |
| DRV5032 | Digital Hall switch | Texas Instruments (`ti`) | `drv5032` |
| HDC3020 | Humidity and temperature sensor | Texas Instruments (`ti`) | `hdc3020` |
| INA219 | Current and power monitor | Texas Instruments (`ti`) | `ina219` |
| INA226 | Current and power monitor, simulated register by register | Texas Instruments (`ti`) | `ina226` |
| INA228 | Power, energy and charge monitor | Texas Instruments (`ti`) | `ina228` |
| INA260 | Current and power monitor with internal shunt | Texas Instruments (`ti`) | `ina260` |
| INA3221 | Three-channel shunt and bus monitor | Texas Instruments (`ti`) | `ina3221` |
| INA901-SP | Radiation-hardened current-shunt amplifier | Texas Instruments (`ti`) | `ina901-sp` |
| LM71 | Temperature sensor | Texas Instruments (`ti`) | `lm71` |
| OPT3001 | Ambient light sensor | Texas Instruments (`ti`) | `opt3001` |
| TMP101 | Temperature sensor | Texas Instruments (`ti`) | `tmp101` |
| TMP102 | Low-power temperature sensor | Texas Instruments (`ti`) | `tmp102` |
| TMP117 | High-accuracy temperature sensor | Texas Instruments (`ti`) | `tmp117` |
| TMP461-SP | Radiation-hardened remote-diode temperature sensor | Texas Instruments (`ti`) | `tmp461-sp` |
| PA500 | Altimeter | Tritech (`tritech`) | `pa500` |
| MAX-M10S | GNSS receiver | u-blox (`u-blox`) | `max-m10s` |
| NEO-M8N | GNSS receiver | u-blox (`u-blox`) | `neo-m8n` |
| ZED-F9P | Multi-band RTK GNSS receiver | u-blox (`u-blox`) | `zed-f9p` |
| WXT536 | Weather transmitter | Vaisala (`vaisala`) | `wxt536` |
| BPW34 | Silicon PIN photodiode, for a coarse sun sensor | Vishay (`vishay`) | `bpw34` |
| VEML7700 | Ambient light sensor | Vishay (`vishay`) | `veml7700` |

## Actuators

Parts that are only driven: what the ground or a computation sends
reaches them.

| Name | Description | Manufacturer | Part number |
|---|---|---|---|
| AD5686R | Quad 16-bit DAC | Analog Devices (`adi`) | `ad5686r` |
| MCP4725 | 12-bit DAC with EEPROM | Microchip Technology (`microchip`) | `mcp4725` |
| PCA9685 | 16-channel PWM controller | NXP Semiconductors (`nxp`) | `pca9685` |
| Slocum ejection weight | Emergency ejection weight, dropped by a burn wire | Teledyne Webb Research (`teledyne-webb`) | `slocum-ejection-weight` |
| DAC121S101QML-SP | Radiation-hardened 12-bit DAC | Texas Instruments (`ti`) | `dac121s101qml-sp` |
| DRV8871 | Brushed-DC H-bridge motor driver | Texas Instruments (`ti`) | `drv8871` |
| TPS22918 | Load switch | Texas Instruments (`ti`) | `tps22918` |
| TPS22965 | Load switch | Texas Instruments (`ti`) | `tps22965` |
| TB6612FNG | Dual H-bridge motor driver | Toshiba (`toshiba`) | `tb6612fng` |

## Sensors/actuators

Parts that are both read and driven: each reports, and takes
commands.

| Name | Description | Manufacturer | Part number |
|---|---|---|---|
| DS3231 | Temperature-compensated real-time clock | Analog Devices (`adi`) | `ds3231` |
| RoboClaw 2x30A | Dual brushed motor controller | Basicmicro (`basicmicro`) | `roboclaw-2x30a` |
| NanoPower P31u | Power system | GomSpace (`gomspace`) | `nanopower-p31u` |
| Iridium 9603N | Short Burst Data satellite modem | Iridium (`iridium`) | `9603n` |
| ANTS | Antenna system | ISISpace (`isispace`) | `ants` |
| RV-3028-C7 | Very-low-power real-time clock | Micro Crystal (`micro-crystal`) | `rv-3028-c7` |
| 24LC256 | 256 Kbit EEPROM | Microchip Technology (`microchip`) | `24lc256` |
| MCP23017 | 16-bit I/O expander | Microchip Technology (`microchip`) | `mcp23017` |
| ODrive S1 | Brushless motor controller | ODrive Robotics (`odrive`) | `odrive-s1` |
| RFD900x | Telemetry radio | RFDesign (`rfdesign`) | `rfd900x` |
| Dynamixel XM430-W350 | Smart servo | ROBOTIS (`robotis`) | `xm430-w350` |
| DRV8833 | Dual H-bridge motor driver | Texas Instruments (`ti`) | `drv8833` |
| TCA9548A | Eight-channel I2C switch | Texas Instruments (`ti`) | `tca9548a` |
| TCA9555 | 16-bit I/O expander | Texas Instruments (`ti`) | `tca9555` |
| TPS2553-1 | Current limiter | Texas Instruments (`ti`) | `tps2553-1` |
| TPS25940 | EFuse with fault and power-good outputs | Texas Instruments (`ti`) | `tps25940` |
| Micro-Modem 2 | Acoustic modem | Woods Hole Oceanographic Institution (`whoi`) | `micromodem-2` |

## See also

- [tcs-sim](https://vomlehn.github.io/tcspecial/tcs-sim/index.html):
  the simulator these are simulated by.
- [The tcs-sim manual](https://vomlehn.github.io/tcspecial/docs/tcs-sim.html).
- [The tcs-sim design](https://vomlehn.github.io/tcspecial/docs/tcs-sim-design.html),
  whose "Simulated Chips" says how a part is simulated register by
  register.

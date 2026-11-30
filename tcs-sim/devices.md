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
| TF-Luna | Laser rangefinder | Benewake (`benewake`) | `tf-luna` |
| Ping Sonar Altimeter and Echosounder | Sonar altimeter and echosounder | Blue Robotics (`blue-robotics`) | `ping2` |
| Ping360 | Scanning imaging sonar | Blue Robotics (`blue-robotics`) | `ping360` |
| Power Sense Module | Analog voltage and current sensor | Blue Robotics (`blue-robotics`) | `power-sense-module` |
| SOS Leak Sensor | Leak sensor | Blue Robotics (`blue-robotics`) | `sos-leak-sensor` |
| BNO055 | Nine-axis orientation sensor | Bosch Sensortec (`bosch`) | `bno055` |
| LIDAR-Lite v3 | Laser rangefinder | Garmin (`garmin`) | `lidar-lite-v3` |
| WindSonic M | Ultrasonic wind sensor | Gill Instruments (`gill`) | `windsonic-m` |
| MTi-630 | Attitude and heading reference system | Movella (Xsens) (`movella`) | `mti-630` |
| Signature1000 | Acoustic Doppler current profiler | Nortek (`nortek`) | `signature1000` |
| OEM719 | Multi-frequency GNSS receiver | NovAtel (`novatel`) | `oem719` |
| SMART7 | GNSS receiver and antenna | NovAtel (`novatel`) | `smart7` |
| RM3100 | Magnetometer | PNI Sensor (`pni`) | `rm3100` |
| RBRlegato3 | Conductivity, temperature and depth sensor | RBR (`rbr`) | `legato3` |
| ST-16RT2 | Star tracker | Rocket Lab (`rocket-lab`) | `st-16rt2` |
| STIM210 | Gyro | Safran (`safran`) | `stim210` |
| STIM300 | Inertial measurement unit | Safran (`safran`) | `stim300` |
| ECO FLBBCD | Fluorescence, backscatter and CDOM sensor | Sea-Bird Scientific (`sea-bird`) | `eco-flbbcd` |
| GPCTD | Glider payload CTD | Sea-Bird Scientific (`sea-bird`) | `gpctd` |
| SBE 37 MicroCAT | Moored conductivity, temperature and depth recorder | Sea-Bird Scientific (`sea-bird`) | `sbe37` |
| SBE 63 | Dissolved oxygen sensor | Sea-Bird Scientific (`sea-bird`) | `sbe63` |
| RPLIDAR A2 | 2D lidar | Slamtec (`slamtec`) | `rplidar-a2` |
| MS5837-30BA | Pressure sensor | TE Connectivity (`te`) | `ms5837-30ba` |
| Lepton 3.5 | Radiometric thermal camera core | Teledyne FLIR (`teledyne-flir`) | `lepton-3.5` |
| Pathfinder DVL | Doppler velocity log | Teledyne RD Instruments (`teledyne-rdi`) | `pathfinder` |
| Workhorse Sentinel ADCP | Acoustic Doppler current profiler | Teledyne RD Instruments (`teledyne-rdi`) | `workhorse-sentinel` |
| INA226 | Current and power monitor, simulated register by register | Texas Instruments (`ti`) | `ina226` |
| LM71 | Temperature sensor | Texas Instruments (`ti`) | `lm71` |
| TMP101 | Temperature sensor | Texas Instruments (`ti`) | `tmp101` |
| PA500 | Altimeter | Tritech (`tritech`) | `pa500` |
| MAX-M10S | GNSS receiver | u-blox (`u-blox`) | `max-m10s` |
| NEO-M8N | GNSS receiver | u-blox (`u-blox`) | `neo-m8n` |
| ZED-F9P | Multi-band RTK GNSS receiver | u-blox (`u-blox`) | `zed-f9p` |
| WXT536 | Weather transmitter | Vaisala (`vaisala`) | `wxt536` |

## Actuators

Parts that are only driven: what the ground or a computation sends
reaches them.

| Name | Description | Manufacturer | Part number |
|---|---|---|---|
| Slocum ejection weight | Emergency ejection weight, dropped by a burn wire | Teledyne Webb Research (`teledyne-webb`) | `slocum-ejection-weight` |

## Sensors/actuators

Parts that are both read and driven: each reports, and takes
commands.

| Name | Description | Manufacturer | Part number |
|---|---|---|---|
| RoboClaw 2x30A | Dual brushed motor controller | Basicmicro (`basicmicro`) | `roboclaw-2x30a` |
| NanoPower P31u | Power system | GomSpace (`gomspace`) | `nanopower-p31u` |
| Iridium 9603N | Short Burst Data satellite modem | Iridium (`iridium`) | `9603n` |
| ANTS | Antenna system | ISISpace (`isispace`) | `ants` |
| ODrive S1 | Brushless motor controller | ODrive Robotics (`odrive`) | `odrive-s1` |
| RFD900x | Telemetry radio | RFDesign (`rfdesign`) | `rfd900x` |
| Dynamixel XM430-W350 | Smart servo | ROBOTIS (`robotis`) | `xm430-w350` |
| TPS2553-1 | Current limiter | Texas Instruments (`ti`) | `tps2553-1` |
| Micro-Modem 2 | Acoustic modem | Woods Hole Oceanographic Institution (`whoi`) | `micromodem-2` |

## See also

- [tcs-sim](https://vomlehn.github.io/tcspecial/tcs-sim/index.html):
  the simulator these are simulated by.
- [The tcs-sim manual](https://vomlehn.github.io/tcspecial/docs/tcs-sim.html).
- [The tcs-sim design](https://vomlehn.github.io/tcspecial/docs/tcs-sim-design.html),
  whose "Simulated Chips" says how a part is simulated register by
  register.

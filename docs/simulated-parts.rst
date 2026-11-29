===================
Parts to Simulate
===================
.. note::
   Work in progress. This is a catalogue of real parts that tcs-sim could
   simulate, gathered from published sources in November 2026. Nothing here
   is built yet. Check each claim against the part's current datasheet before
   relying on it.

.. contents:: Table of Contents
   :depth: 2
   :local:

Why real parts
==============
tcs-sim's physical world -- heaters, thermal masses, the sun, solar arrays,
batteries, a power bus, an engine, a lander -- is joined to the payloads
tcspecial runs. The parts listed here are the next payloads to simulate. Each
one is a part a field actually uses, by its maker and part number, rather than
a part that merely would work:

1. **The convention is the field's.** A cubesat's temperature sensor is the
   one cubesats fly, and an undersea vehicle's the one oceanography uses, even
   where the two are interchangeable. Someone building a vehicle of that kind
   recognises the part, and the example shows how their own vehicle would be
   written.
2. **The protocol is the part's.** A simulated part answers on the bus the
   real one uses, at its address, with its registers, commands or output
   format, and behaves as its datasheet says: its ranges, its resolution, its
   conversion times, its usual faults. A payload written against the
   simulation is then written against the part, and is real driver code.
3. **The protocol is public.** A simulator can only model what is published,
   so a part whose interface document is given only to customers is listed
   below but not chosen.

Each part below names the evidence that its field uses it and where its
datasheet is. Datasheets are linked, not copied: what is taken from them is
fact -- register addresses, ranges, timing -- never their text or figures.

**Verified** means a fact was checked against the datasheet or manual.
**Unverified** means it could not be, and is not relied on until it is.

Cubesats
========

Temperature
-----------
On flight hardware, thermistors and platinum resistance thermometers read
through an ADC are the most common, but they are analog, with no protocol to
model, and no one part dominates. Among digital sensors, TI's LM75-family
parts are what open cubesat projects use.

`TI TMP101 <https://www.ti.com/lit/gpn/tmp101>`__ (and its sibling TMP100)
    I²C at 0x48 to 0x4A, chosen by its ADD0 pin. Four registers, chosen by a
    pointer: 0 temperature, 1 configuration, 2 low limit, 3 high limit.
    Temperature is 9 to 12 bits, two's complement, 0.0625 °C at 12 bits,
    −55 to 125 °C, ±2 °C at most (verified). Evidence: OreSat's solar module
    reports TMP101 temperatures to the flight computer (`oresat-solar-hardware
    <https://hub.allspice.io/AllSpiceMirrors/oresat-solar-hardware>`__).

TI LM71
    SPI. Evidence: the LIGHT-1 cubesat measured its payload's temperature with
    one on each readout board (`arXiv 2305.05434
    <https://arxiv.org/pdf/2305.05434>`__). Datasheet unverified.

Power: current, voltage and protection
--------------------------------------
`TI INA226 <https://www.ti.com/lit/ds/symlink/ina226.pdf>`__
    I²C at one of 16 addresses from 0x40, set by its A0 and A1 pins.
    Registers: 00h configuration, 01h shunt voltage, 02h bus voltage, 03h
    power, 04h current, 05h calibration, 06h mask/enable, 07h alert limit,
    FEh manufacturer ID (0x5449), FFh die ID (0x2260). Shunt voltage in
    steps of 2.5 µV, bus voltage in steps of 1.25 mV, buses up to 36 V
    (verified). Evidence: power-system designs that follow cubesat practice,
    such as Chang'E-4's radio-astronomy instrument, which reads several over
    I²C. It is not radiation-tolerant, which a mission must weigh.

TI LMP8640
    An analog current-sense amplifier read through an ADC. Evidence: the
    BIRDS 1U cubesats' on-orbit power data (`PMC9679683
    <https://pmc.ncbi.nlm.nih.gov/articles/PMC9679683>`__). Datasheet
    unverified.

TI TPS2553-1
    A current limiter that cuts a line off on a latch-up: GPIO, an enable in
    and an open-drain fault out, its limit set by a resistor. Evidence: AMICal
    Sat's four latch-up limiters (`arXiv 2201.06973
    <https://arxiv.org/pdf/2201.06973>`__). Datasheet unverified.

Power system units
------------------
GomSpace NanoPower P31u
    I²C, with the CubeSat Space Protocol (CSP). Its housekeeping layout is
    public: battery and boost voltages, input and output currents, each
    output's state, latch-up counts, temperatures, battery mode (`Kubos P31u
    API <https://kubos-preservation-group.github.io/kubos/deep-dive/apis/device-api/gomspace-p31u/p31u_api.html>`__).
    Widely flown, but `discontinued in 2025
    <https://gomspace.com/UserFiles/Subsystems/Product_Change_Notice_P31U.pdf>`__.

ISISpace ICEPS2
    I²C, a load switch on every channel. Its command set is given only to
    customers, so it is not chosen.

Deployment
----------
`ISISpace Antenna System (AntS) <https://www.isispace.nl/wp-content/uploads/2021/01/ISIS-ANTS-DSH-0001-Antenna_System_Datasheet-04_00.pdf>`__
    I²C at up to 400 kbit/s, two microcontrollers for redundancy at
    addresses of their own (0x31 and 0x32 on the electrical model). One-byte
    commands: 0xAD arms; 0xA1 to 0xA4 deploy antennas 1 to 4; 0xA5 deploys
    them all in turn; 0xC3 reports their state; 0xC0 reads the temperature.
    Each antenna has redundant burn wires, typically burned through in under
    3 s at 20 °C, and a switch saying whether it is deployed. Evidence:
    CTS-SAT-1's open flight software implements these commands
    (`ant_commands.c
    <https://calgarytospace.github.io/CTS-SAT-1-OBC-Firmware/ant__commands_8c.html>`__).

Attitude
--------
`PNI RM3100 <https://www.tri-m.com/products/pni/RM3100-User-Manual.pdf>`__
    A magnetometer. I²C at 0x20 to 0x23, or SPI. Registers: POLL 00h, CMM
    01h, cycle counts 04h to 09h, TMRC 0Bh, readings MX, MY, MZ 24h to 2Ch
    (24 bits each), STATUS 34h, REVID 36h. ±800 µT, 75 counts per µT at a
    cycle count of 200 (verified). Evidence: EIVE's open flight software has
    a handler for it (`EIVE OBSW
    <https://egit.irs.uni-stuttgart.de/eive/eive-obsw/issues/1>`__); it flew on
    RAX.

`Safran STIM210 <https://www.safran-navigation-timing.com/wp-content/uploads/2022/12/STIM210_Datasheet.pdf>`__ (and the STIM300 IMU)
    A gyro. RS-422, 374400 bit/s by default, binary datagrams with a status
    byte and a CRC, ±400 °/s, 125 to 2000 samples a second (verified). Its
    cubesat use -- AeroCube-4, NEA Scout -- rests on the vendor's own claims.

Not chosen, their interfaces not being public: CubeSpace CubeWheel reaction
wheels, NewSpace Systems sun sensors, the commands of ISISpace's iMTQ
magnetorquer board, and VACCO's MiPS cold-gas propulsion.

Small undersea vehicles
=======================
Small, man-portable autonomous undersea vehicles and gliders (REMUS 100, Iver,
Slocum, Seaglider), and the small research vehicles built on Blue Robotics
parts. The gliders' own internals -- their buoyancy engines, their hull
sensors, their leak detectors -- are the vehicles' makers' and are not public.

Depth
-----
`TE MS5837-30BA <https://www.farnell.com/datasheets/2917217.pdf>`__ (Blue Robotics Bar30)
    I²C at 0x76. One-byte commands: 1Eh reset; 40h to 48h convert pressure,
    and 50h to 58h convert temperature, at oversampling ratios of 256 to 4096;
    00h reads the 24-bit result; A0h to ACh read the 16-bit calibration words
    the datasheet's compensation uses. 0 to 30 bar, resolution 0.2 to 1.57
    mbar depending on oversampling (verified). Evidence: the depth sensor of
    the BlueROV2 and of ArduSub.

`Keller 4LD-9LD <https://bluerobotics.com/wp-content/uploads/2025/08/Keller_Communication_Protocol_4LD-9LD_e_2026-01.pdf>`__ (Blue Robotics Bar100)
    I²C at 0x40 by default. Send ACh, wait at least 8 ms, read five bytes:
    status, a 16-bit pressure and a 16-bit temperature, scaled as the
    protocol document gives (verified). Evidence: Blue Robotics' sensor for
    1000 m.

Conductivity, temperature and depth (CTD)
-----------------------------------------
Sea-Bird GPCTD, the Glider Payload CTD
    RS-232, 9600 baud by default. Text commands, among them ``PTS`` to take a
    sample and ``OutputFormat=``; with ``OutputFormat=1`` each sample is a
    line of pressure in dbar, temperature in °C (ITS-90) and conductivity in
    S/m, comma-separated. −5 to 42 °C, 0 to 9 S/m (verified, from the GPCTD
    manual). Evidence: Sea-Bird makes a variant for the Slocum glider
    (`seabird.com <https://www.seabird.com/products/slocum-glider-payload-ctd>`__).

`RBR legato3 <https://rbr-global.com/wp-content/uploads/2025/03/legato3-ctd-datasheet.pdf>`__
    RS-232, with RBR's published command set (`L3 command reference
    <https://docs.rbr-global.com/L3commandreference>`__): ``streamserial``,
    ``outputformat``. Evidence: integrated on Slocum, Seaglider and
    SeaExplorer gliders, and flying on Rutgers' Slocum ru36.

Neil Brown (NBOSI) CT
    Serial, streaming temperature and conductivity at 5 Hz. Evidence: an
    option on the Iver3, and fitted to NTNU's REMUS 100. Its manual was seen
    only as an unofficial copy, so its protocol is unverified.

Leak detection
--------------
Blue Robotics SOS Leak Sensor
    GPIO, 3.3 to 5 V: low while dry, high on a leak. Evidence: standard on
    BlueROV2 builds, read by ArduSub on a Pixhawk AUX pin.

Navigation
----------
`Tritech PA500 <https://www.tritech.co.uk/files/Manuals/Hardware-Manuals/0715-SOM-00002-02-Altimeter-MKII-Manual.pdf>`__
    An altimeter. RS-232 or RS-485 at 2400 to 115200 baud. Each reading is a
    text line such as ``012.345m``, or an NMEA ``$SDDBT`` sentence; in polled
    mode it answers ``Z``. 0.1 to 10 m on the PA500-6, in steps of 1 mm
    (verified). Evidence: fitted to a glider at MIT.

Water Linked DVL A50
    A Doppler velocity log: speed over the seabed. Ethernet: JSON velocity
    reports over TCP, port 16171, at 2 to 15 Hz. Evidence: used with Blue
    Robotics vehicles. Its serial protocol's documentation has moved and is
    unverified.

Not confirmed: which Teledyne RDI DVL small AUVs carry (the Iver3 names "a
Teledyne RDI DVL"), and use of the PNI TCM compass and Xsens MTi IMU on a
named small vehicle. Imagenex's echo sounder protocol was not found.

Propulsion and buoyancy
-----------------------
Blue Robotics T200 thruster, with its Basic ESC
    A PWM servo signal, 1100 µs full reverse to 1900 µs full forward, 1500 µs
    to stop, which must be sent to start it (verified, `thruster usage guide
    <https://bluerobotics.com/learn/thruster-usage-guide>`__). Evidence: the
    BlueROV2's thrusters.

Slocum ejection weight
    An emergency weight held by an Inconel burn wire, which a GPIO-switched
    supply burns through: in seconds in salt water, in about 4 hours in fresh.
    Dropped when the glider aborts. Evidence: the Slocum glider operators'
    handbook, and NOAA's account of one released below 1005 m.

Power
-----
Blue Robotics Power Sense Module
    Two analog outputs: voltage at 11.0 V per volt, current at 37.8788 A per
    volt above a 0.330 V offset (revisions 2 and 3). Evidence: standard on
    BlueROV2.

TI INA226
    As for cubesats, above. Its use on a named small undersea vehicle is
    unverified.

Acoustic modems, as devices on a serial port only -- the link itself is the
ground's to simulate, never tcspecial's: the WHOI Micro-Modem's NMEA-style
sentences are public; Teledyne Benthos' and EvoLogics' command sets were not
found.

What to build first
===================
1. **TI INA226**, for both fields: the commonest part, a small and public
   register map, plain I²C. It is the start of switched power, a power line
   that can be turned on and watched. A TMP101 on the same bus makes a
   cubesat's housekeeping.
2. **TE MS5837-30BA**, for undersea vehicles: their depth sensor, a handful
   of I²C commands, with published compensation.
3. The two irreversible actions confirmed by a switch: **ISISpace AntS**
   deployment, and the **Slocum ejection weight**.

# tcsmoc

**tcsmoc, the TCSpecial MOC Correspondent, is the library a ground
station is built on.** It is the ground's
side of the link to a spacecraft running tcspecial, the TCSpecial Flight
Executive: everything a program on
the ground needs in order to command the vehicle, receive the vehicle's data,
and know that the vehicle is there.

A ground station does three things with a spacecraft, and tcsmoc has one
part for each:

- **Commanding it.** `TcsClient` sends commands to tcspecial's command
  interpreter and returns its answers: ping it, start, stop, set and query a
  node, arm and restart the vehicle, change how often it beacons. A mission
  control system such as YAMCS or MCT drives a `TcsClient` instead of speaking
  the command and telemetry protocol itself.
- **Receiving its data.** `gateway::GatewayReceiver` is the ground's end of a
  gateway node in a configuration. Name the node, open it, and each call to
  `receive` returns one datum along with the name of the node that produced it.
  The ports the data arrive on are worked out from the configuration, the same
  way tcspecial works them out, so the two ends cannot disagree about them.
  A consolidator's datum, a structure of its inputs, is handed out whole and
  named by the consolidator, once it is checked against the layout the
  configuration gives; `tcsprotocol::consolidation::Layout::unpack` takes it
  apart into each input's value.
- **Sending it data.** `ping::Uplink` sends a datum up to a gateway node, to
  the address and port it binds aboard, from which it leaves by the node's
  `moc-out` links: a ping to a ping node, or a command to a heater. Gated
  by the station's match, with `gated_by`, it sends only while the station is
  matched for commanding, as `TcsClient` does every command but CONNECT,
  RESTART_ARM and RESTART.
- **Knowing it is there.** `beacon` listens for the beacon tcspecial sends on
  its own, every `beacon.default_interval`, whether or not anyone has
  connected. It says which build is running, which configuration it is serving and the
  digest of the files it read. It is the one thing a ground station can know
  about a spacecraft without having asked it anything.
- **Waiting for the simulator.** `simulator::wait` asks tcs-sim, at the
  address its simulator file gives as `tcs-sim.ready`, until it has made its
  simulated devices and is set up for the same configuration, simulator file and
  simulation mode, so that a harness starts tcspecial only once there is
  something for it to find. It says what it last heard when it gives up.
- **Plotting a thermostat.** `band` holds the rules a station's plot draws a
  thermostat by: its band's edges, its settings over time -- each setpoint the
  ground sends drawn from when it was sent, none past now -- which of several
  thermostats' bands is drawn, and the scale and its ticks. tcs-moc's plot
  window draws by them, and so do the Python stations, through `tcsmoc.band`.

- **A vehicle on a cFS software bus.** `bus` is the ground's end of a vehicle
  that answers to cFS. `bus::Ground` is a station's one SBN peer of the bus,
  on a thread of its own, which turns the bus back into loopback UDP links:
  `command_links_of`, `beacon::open` and `GatewayReceiver::open` use it
  themselves for a configuration that answers to cFS, so a station is written
  the same either way. `bus::SimulatedCfs` is the cFS end, as tcs-sim
  simulates it: the vehicle and the station are both its peers. Only the
  simulated cFS end takes a station: SBN on a real cFS sends no peer what
  another published, so a station commands a vehicle behind a real cFS
  through that cFS's own ground system.

The link to tcspecial is UDP, and only UDP: `TcsClient` sends its commands
through a `UdpConnection` -- on a bus, to the station's peer of it, which
publishes each one.

## What tcsmoc is not

tcsmoc has no windows. Showing what it receives is the job of the programs
built on it: `tcs-ui` holds the panels the ground programs share, and
`tcs-moc` is the test ground station that puts them on the screen.

tcsmoc does not define the link either. The commands, the telemetry, and the
configuration files both ends read belong to `tcsprotocol`, which the
vehicle uses too. tcsmoc re-exports all of it, so a ground program needs
only tcsmoc.

## Who uses it

- `tcs-moc`, the test ground station.
- `tcs-sim`, whose `--wait` waits through `simulator`.
- `tcs-ui`, the window pieces shared by the ground programs.
- `examples/simple-app`, whose ground station `lorem_gateway` gets its data with
  one call to `GatewayReceiver::receive_into`, into a buffer it made beforehand.
- `examples/beacon`, whose window watches the beacon through `beacon`.

## Building and testing

```
cargo build -p tcsmoc
cargo test -p tcsmoc
cargo doc -p tcsmoc --open
```

`make` in this directory builds `index.html` from this file, and
`make clean` removes it.

## License

Licensed under either of the Apache License, Version 2.0 ([LICENSE-APACHE](https://github.com/vomlehn/tcspecial/blob/main/LICENSE-APACHE)
or <http://www.apache.org/licenses/LICENSE-2.0>) or the MIT license
([LICENSE-MIT](https://github.com/vomlehn/tcspecial/blob/main/LICENSE-MIT) or <http://opensource.org/licenses/MIT>), at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.

## Deliverables

- **crates.io:**
  - `tcsmoc`, what a ground station is built on: commands, the vehicle's data
    from a gateway node, beacons, the cFS software bus
    ([crates.io](https://crates.io/crates/tcsmoc)). Needs:
    - a Rust toolchain: [rustup](https://rustup.rs) or the system; not
      supplied.
    - `tcsprotocol`, `tcsos`, `serde` and `thiserror`: crates.io; Cargo
      fetches them.
- **rpm:**
  - [`tcsmoc`](https://github.com/vomlehn/tcspecial/releases/tag/v0.3.1),
    0.3.1 on GitHub, what a ground station is built on: `libtcsmoc-c`,
    shared and static, its header `tcsmoc-c.h` and `tcsmoc-c.pc`; the Python
    packages `tcsprotocol` and `tcsmoc`; the configuration schemas. Needs:
    - the C library and the other shared libraries it links: the
      distribution; installed with it.
    - Python 3.10 or later and PyYAML (`python3`, `python3-pyyaml`): the
      distribution; installed with it.
    - pkgconf (`pkgconf-pkg-config`): the distribution; recommended, so
      installed unless weak dependencies are off.
- **deb:**
  - [`tcsmoc`](https://github.com/vomlehn/tcspecial/releases/tag/v0.3.1),
    0.3.1 on GitHub, what a ground station is built on: `libtcsmoc-c`,
    shared and static, its header `tcsmoc-c.h` and `tcsmoc-c.pc`; the Python
    packages `tcsprotocol` and `tcsmoc`; the configuration schemas. Needs:
    - the C library and the other shared libraries it links: the
      distribution; installed with it.
    - Python 3.10 or later and PyYAML (`python3`, `python3-yaml`): the
      distribution; installed with it.
    - pkgconf: the distribution; recommended, so installed unless recommends
      are off.

## See also

- [This page as HTML](https://vomlehn.github.io/tcspecial/tcsmoc/index.html).
- [TCSpecial](https://vomlehn.github.io/tcspecial/): the project this is part of.
- [tcsos](https://vomlehn.github.io/tcspecial/tcsos/index.html): what the TCS programs ask of the operating
  system, which this uses.
- [tcsprotocol](https://vomlehn.github.io/tcspecial/tcsprotocol/index.html), what the ground and the vehicle share, and [tcsmoc-c](https://vomlehn.github.io/tcspecial/tcsmoc-c/index.html), this library for C and C++.
- [The tcspecial
manual](https://vomlehn.github.io/tcspecial/docs/tcspecial.html) and
[design](https://vomlehn.github.io/tcspecial/docs/design.html).

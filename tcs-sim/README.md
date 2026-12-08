# tcs-sim

**tcs-sim simulates the devices a tcspecial configuration reaches,** so that a vehicle can be run on a desk with no hardware.

Two files describe what to simulate: the tcspecial
configuration, which says what each device is and how tcspecial reaches it,
and the simulator file, which says what simulating it takes -- how fast it
sends, what it gets wrong, and which terminal of a physical model it reads or
drives, so that what a sensor reports follows from what the actuators did. A
register-mapped chip, such as an INA226, is simulated as its part, through
the kernel's i2c-stub. [The devices tcs-sim
simulates](https://vomlehn.github.io/tcspecial/tcs-sim/devices.html) lists
every part it knows, as tables of its sensors, its actuators and its
sensors/actuators, with each part's name, description, manufacturer and part
number, and whether tcs-sim has a simulated device or a dummy device of it.

It is a verification tool, and runs only when the simulator file says the
run simulates.

## Building

Cargo builds it from the repository's root, as part of the workspace:

```
cargo build -p tcs-sim
```

`make` in this directory builds `index.html` from this file and
`devices.html` from `devices.md`, and `make clean` removes them.

## License

Licensed under either of the Apache License, Version 2.0 ([LICENSE-APACHE](https://github.com/vomlehn/tcspecial/blob/main/LICENSE-APACHE)
or <http://www.apache.org/licenses/LICENSE-2.0>) or the MIT license
([LICENSE-MIT](https://github.com/vomlehn/tcspecial/blob/main/LICENSE-MIT) or <http://opensource.org/licenses/MIT>), at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.

## Deliverables

- **source:**
  - `tcs-sim`, the device simulator, the `tcs-sim` program (built from this
    repository, not published on crates.io). Needs:
    - a Rust toolchain: [rustup](https://rustup.rs) or the system; not
      supplied.
    - `tcsmoc`, `tcs-ui`, `tcs-verify`, `tcsverify`, `tcsprotocol` and `tcsos`:
      this repository; Cargo builds them from it.
    - `slint`, `serde`, `rand`, `rand_distr` and `getrandom`: crates.io; Cargo
      fetches them.
    - to build and run its windows, the system's display libraries
      (fontconfig, xkbcommon, X11 or Wayland, EGL, OpenGL): the
      distribution; not supplied.
- **rpm:**
  - [`tcspecial-test`](https://github.com/vomlehn/tcspecial/releases/tag/v0.3.1),
    0.3.1 on GitHub, the test ground station and the simulator: `tcs-moc`,
    `tcs-sim`, `tcs-relay` and `segsend`, and the five test apps. Needs:
    - the C library and the other shared libraries it links: the
      distribution; installed with it.
    - `tcspecial`, the same version: the same release; not fetched, so
      install it with this one, in one dnf command.
    - the display libraries (xkbcommon, X11, Xcursor, Xi, Xrender, EGL,
      OpenGL, Wayland): the distribution; installed with it.
- **deb:**
  - [`tcspecial-test`](https://github.com/vomlehn/tcspecial/releases/tag/v0.3.1),
    0.3.1 on GitHub, the test ground station and the simulator: `tcs-moc`,
    `tcs-sim`, `tcs-relay` and `segsend`, and the five test apps. Needs:
    - the C library and the other shared libraries it links: the
      distribution; installed with it.
    - `tcspecial`, the same version: the same release; not fetched, so
      install it with this one, in one apt command.
    - the display libraries (xkbcommon, X11, Xcursor, Xi, Xrender, EGL,
      OpenGL, Wayland): the distribution; installed with it.

## See also

- [This page as HTML](https://vomlehn.github.io/tcspecial/tcs-sim/index.html).
- [The devices tcs-sim simulates](https://vomlehn.github.io/tcspecial/tcs-sim/devices.html):
  its sensors, actuators and sensors/actuators, by part.
- [TCSpecial](https://vomlehn.github.io/tcspecial/): the project this crate is part of.
- [tcsos](https://vomlehn.github.io/tcspecial/tcsos/index.html): what the TCS programs ask of the operating system.
- [tcsprotocol](https://vomlehn.github.io/tcspecial/tcsprotocol/index.html): the protocol and configuration files the ground and the vehicle share.
- [tcsverify](https://vomlehn.github.io/tcspecial/tcsverify/index.html): checks a configuration, every problem with its file and line.
- [tcsmoc](https://vomlehn.github.io/tcspecial/tcsmoc/index.html): what a ground station is built on.
- [tcs-ui](https://vomlehn.github.io/tcspecial/tcs-ui/index.html): window pieces the ground programs share.
- [tcs-verify](https://vomlehn.github.io/tcspecial/tcs-verify/index.html): the program that prints a configuration's problems.
- [The tcs-sim manual](https://vomlehn.github.io/tcspecial/docs/tcs-sim.html).
- [The tcs-sim design](https://vomlehn.github.io/tcspecial/docs/tcs-sim-design.html).

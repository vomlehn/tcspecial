# tcs-moc

**tcs-moc is the TCSpecial test ground station:** a window that commands tcspecial and shows what it sends down.

It reads a configuration, starts tcspecial and tcs-sim for it,
and shows the beacon, a panel for each node that reports to the ground --
headed with what the node is, sensor or actuator -- and the command
interpreter: ping, connect, start and stop nodes, set what the configuration
lets the ground set, arm and restart the vehicle, and plot what arrives.

It is a verification tool: it tests a vehicle on a desk and never flies.
A mission's own ground station is built on `tcsmoc`.

## Building

Cargo builds it from the repository's root, as part of the workspace:

```
cargo build -p tcs-moc
```

`make` in this directory builds `index.html` from this file, and `make clean` removes it.

## License

Licensed under either of the Apache License, Version 2.0 ([LICENSE-APACHE](https://github.com/vomlehn/tcspecial/blob/main/LICENSE-APACHE)
or <http://www.apache.org/licenses/LICENSE-2.0>) or the MIT license
([LICENSE-MIT](https://github.com/vomlehn/tcspecial/blob/main/LICENSE-MIT) or <http://opensource.org/licenses/MIT>), at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.

## Deliverables

- **source:**
  - `tcs-moc`, the test ground station, the `tcs-moc` program (built from this
    repository, not published on crates.io). Needs:
    - a Rust toolchain: [rustup](https://rustup.rs) or the system; not
      supplied.
    - `tcsmoc`, `tcs-ui`, `tcs-verify`, `tcsverify`, `tcsprotocol` and `tcsos`:
      this repository; Cargo builds them from it.
    - `slint` and `serde`: crates.io; Cargo fetches them.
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

- [This page as HTML](https://vomlehn.github.io/tcspecial/tcs-moc/index.html).
- [TCSpecial](https://vomlehn.github.io/tcspecial/): the project this crate is part of.
- [tcsos](https://vomlehn.github.io/tcspecial/tcsos/index.html): what the TCS programs ask of the operating system.
- [tcsprotocol](https://vomlehn.github.io/tcspecial/tcsprotocol/index.html): the protocol and configuration files the ground and the vehicle share.
- [tcsverify](https://vomlehn.github.io/tcspecial/tcsverify/index.html): checks a configuration, every problem with its file and line.
- [tcsmoc](https://vomlehn.github.io/tcspecial/tcsmoc/index.html): what a ground station is built on.
- [tcs-ui](https://vomlehn.github.io/tcspecial/tcs-ui/index.html): window pieces the ground programs share.
- [tcs-verify](https://vomlehn.github.io/tcspecial/tcs-verify/index.html): the program that prints a configuration's problems.
- [The tcs-moc manual](https://vomlehn.github.io/tcspecial/docs/tcs-moc.html).
- [The tcs-moc design](https://vomlehn.github.io/tcspecial/docs/tcs-moc-design.html).

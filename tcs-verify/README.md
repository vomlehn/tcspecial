# tcs-verify

**tcs-verify checks a tcspecial configuration and the simulator file beside it, and prints every problem with its file and line.**

The checking is `tcsverify`'s, which tcspecial also runs aboard.
This is the program, and what only the tool does:

- `--summary`, a configuration's nodes, links, ports and parts in one page;
- `--set-interface`, which writes a configuration's interface digest;
- `--xtce` and `--fprime-model`, its XTCE and its F´ model;
- the start-up window tcs-moc and tcs-sim open before their main one.

Give it the configurations and the simulator file:

```
tcs-verify vehicle.ytcs vehicle-sim.yaml
```

Nothing printed means nothing is wrong.

## Building

Cargo builds it from the repository's root, as part of the workspace:

```
cargo build -p tcs-verify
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
  - `tcs-verify`, the `tcs-verify` program, which prints a configuration's
    problems (built from this repository, not published on crates.io). Needs:
    - a Rust toolchain: [rustup](https://rustup.rs) or the system; not
      supplied.
    - `tcsverify`, `tcsprotocol` and `tcsos`: this repository; Cargo builds
      them from it.
- **rpm:**
  - [`tcs-tools`](https://github.com/vomlehn/tcspecial/releases/tag/v0.3.1),
    0.3.1 on GitHub, the configuration editor and checkers: `tcs-cfge`,
    `tcs-verify` and `tcs-conflict`, and the Python package `tcs_ui`. Needs:
    - the C library and the other shared libraries it links: the
      distribution; installed with it.
    - `tcsmoc`, the same version: the same release; not fetched, so install
      it with this one, in one dnf command.
    - the display libraries (xkbcommon, X11, Xcursor, Xi, Xrender, EGL,
      OpenGL, Wayland): the distribution; installed with it.
    - Tk for Python (`python3-tkinter`): the distribution; recommended, so
      installed unless weak dependencies are off.
- **deb:**
  - [`tcs-tools`](https://github.com/vomlehn/tcspecial/releases/tag/v0.3.1),
    0.3.1 on GitHub, the configuration editor and checkers: `tcs-cfge`,
    `tcs-verify` and `tcs-conflict`, and the Python package `tcs_ui`. Needs:
    - the C library and the other shared libraries it links: the
      distribution; installed with it.
    - `tcsmoc`, the same version: the same release; not fetched, so install
      it with this one, in one apt command.
    - Python 3.10 or later: the distribution; installed with it.
    - the display libraries (xkbcommon, X11, Xcursor, Xi, Xrender, EGL,
      OpenGL, Wayland): the distribution; installed with it.
    - Tk for Python (`python3-tk`): the distribution; recommended, so
      installed unless recommends are off.

## See also

- [This page as HTML](https://vomlehn.github.io/tcspecial/tcs-verify/index.html).
- [TCSpecial](https://vomlehn.github.io/tcspecial/): the project this crate is part of.
- [tcsos](https://vomlehn.github.io/tcspecial/tcsos/index.html): what the TCS programs ask of the operating system.
- [tcsprotocol](https://vomlehn.github.io/tcspecial/tcsprotocol/index.html): the protocol and configuration files the ground and the vehicle share.
- [tcsverify](https://vomlehn.github.io/tcspecial/tcsverify/index.html): checks a configuration, every problem with its file and line.
- [The tcs-verify manual](https://vomlehn.github.io/tcspecial/docs/tcs-verify.html).
- [The tcs-verify design](https://vomlehn.github.io/tcspecial/docs/tcs-verify-design.html).

# tcs-conflict

**tcs-conflict checks whether two tcspecial configurations can be run at once.**

Two tcspecials on one machine, or on one network, must not want
the same socket, device, place on a bus, state file or log directory: the
second would fail as it started, or each would take part of what the other is
given. tcs-conflict checks each configuration as tcs-verify does, then
whether the two want anything in common, with the files and lines that say
so.

```
tcs-conflict lander-a.ytcs lander-b.ytcs
```

## Building

Cargo builds it from the repository's root, as part of the workspace:

```
cargo build -p tcs-conflict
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
  - `tcs-conflict`, the `tcs-conflict` program, which says whether two
    configurations can run at once (built from this repository, not published
    on crates.io). Needs:
    - a Rust toolchain: [rustup](https://rustup.rs) or the system; not
      supplied.
    - `tcsverify`: this repository; Cargo builds it from it.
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

- [This page as HTML](https://vomlehn.github.io/tcspecial/tcs-conflict/index.html).
- [TCSpecial](https://vomlehn.github.io/tcspecial/): the project this crate is part of.
- [tcsverify](https://vomlehn.github.io/tcspecial/tcsverify/index.html): checks a configuration, every problem with its file and line.
- [The tcs-conflict manual](https://vomlehn.github.io/tcspecial/docs/tcs-conflict.html).
- [The tcs-conflict design](https://vomlehn.github.io/tcspecial/docs/tcs-conflict-design.html).

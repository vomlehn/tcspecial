# tcs-ui for Python

**tcs-ui is the window pieces the TCSpecial ground programs share, here for
Python's Tk windows:** the beacon panel, the theme every window is drawn in,
and the "Powered by TCSpecial" line. The examples' Python ground stations
show them, so a Tk window looks and reads as the Rust programs' Slint
windows do.

- `tcs_ui.beacon_panel`: the beacon panel, and what to show on it -- which
  colour the indicator is, with a word beside it so that colour never carries
  the meaning alone, and the two lines of text. What is true of the
  spacecraft is `tcsmoc.beacon`'s, in the `tcspecial-moc` distribution, and
  which colour says it is `tcsmoc::beacon::Lamp`'s, called through
  `tcsprotocol._rust`; this draws it.
- `tcs_ui.theme` and `tcs_ui.fonts`: the colours and the type size every
  window is set in.
- `tcs_ui.powered`: the line "Powered by TCSpecial", small and centred atop a
  window.

It is a software tool, with a hyphen after `tcs` in its name: no operational
code uses it.

## Installing

From a checkout, beside the `tcspecial-moc` distribution it imports:

```
pip install ./python ./tcs-ui/python
```

tkinter is part of Python's standard library, but most systems package it on
its own (`python3-tk`), and pip cannot install it.

## Testing

```
python3 -m unittest discover -s tcs-ui/python/tests -t tcs-ui/python
```

`make` in this directory builds `index.html` from this file, and `make clean`
removes it.

## License

Licensed under either of the Apache License, Version 2.0 ([LICENSE-APACHE](https://github.com/vomlehn/tcspecial/blob/main/LICENSE-APACHE)
or <http://www.apache.org/licenses/LICENSE-2.0>) or the MIT license
([LICENSE-MIT](https://github.com/vomlehn/tcspecial/blob/main/LICENSE-MIT) or <http://opensource.org/licenses/MIT>), at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.

## Deliverables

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
- **PyPI:**
  - `tcs-ui`, the Python package `tcs_ui`: the beacon panel, the theme and
    the fonts of the Tk windows the examples' ground stations show (not yet
    published). Needs:
    - Python 3.10 or later: the system; not supplied.
    - `tcspecial-moc`: PyPI; pip installs it.
    - Tk for Python: the system; not supplied.

## See also

- [This page as HTML](https://vomlehn.github.io/tcspecial/tcs-ui/python/index.html).
- [TCSpecial](https://vomlehn.github.io/tcspecial/): the project this package
  is part of.
- [tcspecial-moc](https://vomlehn.github.io/tcspecial/python/index.html): the
  Python package this one uses, whose `tcsmoc.beacon` it shows.
- [tcs-ui](https://vomlehn.github.io/tcspecial/tcs-ui/index.html): the Rust
  crate this spells for Python.

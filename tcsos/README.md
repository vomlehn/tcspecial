# tcsos

**tcsos is everything the TCS programs ask of the operating system, in one place.** The rest of the TCS crates are written against what it offers rather than against an operating system.

Each module says what it offers once, in words that hold
everywhere, and has an implementation for each system the programs are built
for:

- **Linux**, which is what flies. It is the only code in the TCS crates that
  names `libc`, `nix` or `std::os::unix`.
- **WebAssembly in a web page**, which is how the examples are shown to anyone
  with a browser and nothing installed: a thread is a Web Worker, a socket a
  channel inside the page.

Where the standard library already does a thing on every system, the other
crates call it directly, and nothing for it is here.

## Building

Cargo builds it from the repository's root, as part of the workspace:

```
cargo build -p tcsos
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

- **crates.io:**
  - `tcsos`, what the TCS programs ask of the operating system, on Linux and in
    a web page ([crates.io](https://crates.io/crates/tcsos)). Needs:
    - a Rust toolchain: [rustup](https://rustup.rs) or the system; not
      supplied.
    - `libc` and `signal-hook`: crates.io; Cargo fetches them.
    - in a web page, `wasm-bindgen`, `wasm_thread`, `web-sys` and
      `web-time`: crates.io; Cargo fetches them.

## See also

- [This page as HTML](https://vomlehn.github.io/tcspecial/tcsos/index.html).
- [TCSpecial](https://vomlehn.github.io/tcspecial/): the project this crate is part of.
- [The tcspecial design](https://vomlehn.github.io/tcspecial/docs/tcspecial-design.html).

# tcs-diagram

**tcs-diagram is how a TCSpecial configuration is drawn:** the working panes, the shape of every node type, the routes the links take and the colours all of it is drawn in.

tcs-cfge draws the configuration it edits with it, and so does
tcspecial's visual window, which shows a running vehicle's graph as the
editor shows the configuration and lights a link as data crosses it. Two
drawings of one configuration that differed would be two answers to where a
node is, so there is one.

It has a tool's name, `tcs-` with a hyphen, though tcspecial is built with
it: only tcspecial's `visual` build is, and that build never flies.

## Building

Cargo builds it from the repository's root, as part of the workspace:

```
cargo build -p tcs-diagram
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
  - `tcs-diagram`, how a configuration is drawn: panes, node shapes, link
    routes and colours ([crates.io](https://crates.io/crates/tcs-diagram)).
    It is not operational code and never flies: it is published because
    tcspecial's `visual` window draws with it, which may be used in ground
    testing on real devices, not simulated ones. Needs:
    - a Rust toolchain: [rustup](https://rustup.rs) or the system; not
      supplied.
    - `tcsprotocol`: crates.io; Cargo fetches it.

## See also

- [This page as HTML](https://vomlehn.github.io/tcspecial/tcs-diagram/index.html).
- [TCSpecial](https://vomlehn.github.io/tcspecial/): the project this crate is part of.
- [tcsprotocol](https://vomlehn.github.io/tcspecial/tcsprotocol/index.html): the protocol and configuration files the ground and the vehicle share.
- [The tcs-cfge manual](https://vomlehn.github.io/tcspecial/docs/tcs-cfge.html).
- [The tcs-cfge design](https://vomlehn.github.io/tcspecial/docs/tcs-cfge-design.html).

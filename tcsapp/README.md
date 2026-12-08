# tcsapp

**tcsapp is the file interfaces an app node's program is run with.** An app node is a node whose work is a program that tcspecial runs and that takes part in the graph.

Data reaches the program, it answers, and its answer goes on to
wherever the configuration says. Most app nodes are the vehicle's own
computations; two kinds stand in the devices section, a device that is a
program rather than hardware.

This crate is the one statement of how such a program is talked to, and both
ends of it are here: `app`, which the program itself holds, and `parent`,
which starts the program and holds the other end of each interface. A
protocol written down twice is a protocol with two meanings.

## Building

Cargo builds it from the repository's root, as part of the workspace:

```
cargo build -p tcsapp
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
  - `tcsapp`, the file interfaces an app node's program is run with, both ends
    ([crates.io](https://crates.io/crates/tcsapp)). Needs:
    - a Rust toolchain: [rustup](https://rustup.rs) or the system; not
      supplied.
    - `tcsos`: crates.io; Cargo fetches it.

## See also

- [This page as HTML](https://vomlehn.github.io/tcspecial/tcsapp/index.html).
- [TCSpecial](https://vomlehn.github.io/tcspecial/): the project this crate is part of.
- [tcsos](https://vomlehn.github.io/tcspecial/tcsos/index.html): what the TCS programs ask of the operating system.
- [App nodes, in the tcspecial manual](https://vomlehn.github.io/tcspecial/docs/tcspecial.html).
- [The node types guide](https://vomlehn.github.io/tcspecial/docs/node-types.html).

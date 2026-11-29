# tcs-cfge

**tcs-cfge edits a TCSpecial configuration as a diagram.**

A configuration is a graph, nodes joined by links, and a graph
is a thing better drawn than typed. tcs-cfge places nodes, joins them and
fills in what each needs, with the file on disk -- YAML, XML, or both
spellings at once -- kept in step as the work happens. It also edits the
simulator file and its physical model, and prints a configuration as a PDF.

Nothing in its windows is told apart by colour alone: every node type
differs from every other in its outline, its line, its border or its
size.

## Building

Cargo builds it from the repository's root, as part of the workspace:

```
cargo build -p tcs-cfge
```

`make` in this directory builds `index.html` from this file, and `make clean` removes it.

## See also

- [This page as HTML](https://vomlehn.github.io/tcspecial/tcs-cfge/index.html).
- [TCSpecial](https://vomlehn.github.io/tcspecial/): the project this crate is part of.
- [tcsos](https://vomlehn.github.io/tcspecial/tcsos/index.html): what the TCS programs ask of the operating system.
- [tcsprotocol](https://vomlehn.github.io/tcspecial/tcsprotocol/index.html): the protocol and configuration files the ground and the vehicle share.
- [tcsverify](https://vomlehn.github.io/tcspecial/tcsverify/index.html): checks a configuration, every problem with its file and line.
- [tcs-diagram](https://vomlehn.github.io/tcspecial/tcs-diagram/index.html): how a configuration is drawn.
- [The tcs-cfge manual](https://vomlehn.github.io/tcspecial/docs/tcs-cfge.html).
- [The tcs-cfge design](https://vomlehn.github.io/tcspecial/docs/tcs-cfge-design.html).

## License

Licensed under either of the Apache License, Version 2.0 ([LICENSE-APACHE](https://github.com/vomlehn/tcspecial/blob/main/LICENSE-APACHE)
or <http://www.apache.org/licenses/LICENSE-2.0>) or the MIT license
([LICENSE-MIT](https://github.com/vomlehn/tcspecial/blob/main/LICENSE-MIT) or <http://opensource.org/licenses/MIT>), at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.

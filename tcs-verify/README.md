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

## See also

- [This page as HTML](https://vomlehn.github.io/tcspecial/tcs-verify/index.html).
- [TCSpecial](https://vomlehn.github.io/tcspecial/): the project this crate is part of.
- [tcsos](https://vomlehn.github.io/tcspecial/tcsos/index.html): what the TCS programs ask of the operating system.
- [tcsprotocol](https://vomlehn.github.io/tcspecial/tcsprotocol/index.html): the protocol and configuration files the ground and the vehicle share.
- [tcsverify](https://vomlehn.github.io/tcspecial/tcsverify/index.html): checks a configuration, every problem with its file and line.
- [The tcs-verify manual](https://vomlehn.github.io/tcspecial/docs/tcs-verify.html).
- [The tcs-verify design](https://vomlehn.github.io/tcspecial/docs/tcs-verify-design.html).

## License

Licensed under either of the Apache License, Version 2.0 ([LICENSE-APACHE](https://github.com/vomlehn/tcspecial/blob/main/LICENSE-APACHE)
or <http://www.apache.org/licenses/LICENSE-2.0>) or the MIT license
([LICENSE-MIT](https://github.com/vomlehn/tcspecial/blob/main/LICENSE-MIT) or <http://opensource.org/licenses/MIT>), at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.

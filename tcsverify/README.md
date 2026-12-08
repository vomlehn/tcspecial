# tcsverify

**tcsverify checks a tcspecial configuration and its simulator file, giving every problem with its file and line.**

Every program that reads these files refuses the first thing
wrong and stops, which is right for a program that cannot run without the
file and wrong for a person fixing it. tcsverify asks the same rules for all
their answers at once, and says for each which file it is in, which line,
and what is wrong.

The rules are not restated here: they are `tcsprotocol`'s, where the
programs that run the files get them, so a file this accepts is a file they
accept. tcspecial, tcs-verify, tcs-moc, tcs-sim and tcs-cfge all check
through it, so they agree about what is wrong.

## Building

Cargo builds it from the repository's root, as part of the workspace:

```
cargo build -p tcsverify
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
  - `tcsverify`, the checks of a configuration, every problem with its file and
    line ([crates.io](https://crates.io/crates/tcsverify)). Needs:
    - a Rust toolchain: [rustup](https://rustup.rs) or the system; not
      supplied.
    - `tcsprotocol`, `tcsos` and `serde_json`: crates.io; Cargo fetches
      them.

## See also

- [This page as HTML](https://vomlehn.github.io/tcspecial/tcsverify/index.html).
- [TCSpecial](https://vomlehn.github.io/tcspecial/): the project this crate is part of.
- [tcsos](https://vomlehn.github.io/tcspecial/tcsos/index.html): what the TCS programs ask of the operating system.
- [tcsprotocol](https://vomlehn.github.io/tcspecial/tcsprotocol/index.html): the protocol and configuration files the ground and the vehicle share.
- [The tcs-verify manual](https://vomlehn.github.io/tcspecial/docs/tcs-verify.html).
- [The tcs-verify design](https://vomlehn.github.io/tcspecial/docs/tcs-verify-design.html).

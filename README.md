# TCSpecial
TCSpecial: flight software that relays commands and telemetry between an operation center and devices

This is TCSpecial. Its TCSpecial Flight Executive is flight software for
computers that relay data between a set of devices and a remote operations
center (OC). It was designed for spacecraft several light seconds away, such
as at the Moon, which shaped it to work over unreliable communication links.
However, it works over any distance, and can be extended to use reliable
links.

TCSpecial runs as a process of its own, so the kernel keeps it in a fault
domain apart from the rest of the vehicle's software. Because it reaches the
operations center, an F´ flight computer or cFS's software bus over UDP, it
can also run on a processor of its own, isolating faults further still. And
a vehicle may run several TCSpecials, each with its own group of devices,
so that one that fails leaves the rest running.

> **Warning:** TCSpecial is an alpha release. It is not fully tested, it
> is not feature complete, and it is subject to rapid change. Until 1.0,
> any change to its API changes the minor version number (0.1 to 0.2), so
> a release that changes only the patch number never breaks code built
> against it. Feedback is welcome, even at this stage: open an issue at
> https://github.com/vomlehn/tcspecial/issues.

Work is under way on integrating TCSpecial, with its telemetry log, the TCS
Onboard Log [tcslog](https://github.com/vomlehn/tcslog), and its packet compiler
[tcs-xtce](https://github.com/vomlehn/tcs-xtce), with NASA's core Flight System
(cFS) and JPL's F´ (F Prime): see docs/third-party.rst.

TCSpecial is the hub of the TCS software: tcs-xtce, tcslog, tcslog-tools
and tcs-helpers are the libraries and tools it is built from and works
with, and docs/manual.rst links to their documents.

> **Note:** integration with cFS and F´ is a work in progress, and the plan
> may change as it is. A vehicle can answer to an F´ flight computer through
> the bridge component in fprime/ (`make fprime-test` tests it), and to cFS's
> software bus through SBN (`make cfs-test` flies the cfs example against a
> real cFS).

# Quick start

[Getting started](docs/getting-started.html) takes you from nothing to a
vehicle, a simulator of its hardware and a ground station running on your
desk, in about fifteen minutes, from the released packages: no build. On
Ubuntu 22.04 or later, or Debian 12 or later:

     release=https://github.com/vomlehn/tcspecial/releases/download/v0.4.0
     for p in tcspecial tcsmoc tcs-tools tcspecial-test tcspecial-examples
     do curl -fLO "$release/${p}_0.4.0-1_amd64.deb"; done
     sudo apt update && sudo apt install ./*.deb
     export PATH=/opt/tcs/bin:$PATH
     tcsx --no-memlock thermostat

Then press `Connect` in tcs-moc's window. The guide also covers Fedora,
the lander through Yamcs, and a container for older systems.

# Building from a checkout

This is an alpha release: it is not fully tested and not feature complete.
There is a design document for each program, listed in docs/design.rst, a
manual for each, listed in docs/manual.rst, and a plan for integration with
cFS and F´ in docs/third-party.rst. The manual's "Installing" section, in
docs/tcspecial.rst, says all of what follows at greater length.

First the tools, then the two checkouts every build needs beside this one:
[tcs-helpers](https://github.com/vomlehn/tcs-helpers), the make rules and
packaging scripts the TCS projects share, and
[tcs-xtce](https://github.com/vomlehn/tcs-xtce), whose generator,
`tcs-xtce`, wrote the link's codecs, and whose checker holds the
documentation's headers to the TCS rule. `make install-tools` installs, with apt-get or
dnf under sudo, everything building, testing, checking, documenting and
packaging need (`DRY_RUN=1` shows the commands, `PACKAGING=0` leaves out
the packaging tools), and says what it cannot: a Rust older than 1.92, a
Python older than 3.11, and the checkouts. tcslog, the telemetry log, comes
from crates.io, so it needs no checkout.

     git clone https://github.com/vomlehn/tcspecial.git
     git clone https://github.com/vomlehn/tcs-helpers.git
     git clone https://github.com/vomlehn/tcs-xtce.git
     cd tcspecial
     make install-tools

Then build, and run:

     make                 # build tcspecial, then run every test
     cargo build --workspace   # every program and library: tcs-moc,
                          # tcs-sim, tcs-cfge, tcs-verify, tcsmoc-c, ...
     make buildmoc        # tcs-moc alone; buildsim, buildgui (tcs-cfge) too
     make test            # every test; tcs-sim's opens a window
     make check           # cargo check, clippy, rustfmt, and the rest
     make test-all        # make check, then the whole TCS set as its
                          # checkouts stand, and each published crate
                          # built from its package
     make docs            # every page under docs/, with rst2html
     make runmocy         # run tcs-moc on example.ytcs, which starts
                          # tcspecial and tcs-sim; runmocx on example.xtcs
     make run             # run tcspecial alone
     make clean           # and make distclean

`make help` lists the rest. A tcspecial for a vehicle is built with only
the device types it flies: see "Building tcspecial for a vehicle" in
docs/tcspecial.rst. The examples build and run from examples/, as
[its README](examples/index.html) says, and the Python, the C library and
the packages as *Installing*, below, says.

The cFS and F´ sides are built from their own projects' trees, which this
one does not hold:

     make fprime-build FPRIME_FRAMEWORK=$HOME/fprime FPRIME_VENV=$HOME/fprime-venv
     make fprime-test  FPRIME_FRAMEWORK=$HOME/fprime FPRIME_VENV=$HOME/fprime-venv
     make cfs-build CFS_PRISTINE=$HOME/cFS SBN_SRC=$HOME/sbn
     make cfs-test  CFS_PRISTINE=$HOME/cFS SBN_SRC=$HOME/sbn

The F´ side needs an F´ checkout, v4.4.1 or later, and a Python environment
holding F´'s tools; the cFS side a cFS checkout and a git checkout of SBN
v7.0.1. Left out, each is looked for beside this checkout: see "The fprime
example" and "The cfs example" in docs/tcspecial.rst.
[container/](container/index.html) builds and tries a checkout, and the
packages, in a Podman container of its own.

## The other TCS projects

Each is built from its own checkout, beside this one, as its README says:

* [tcs-xtce](https://github.com/vomlehn/tcs-xtce#building), the XTCE
  library, packet compiler and editor: its README's "Building", with `make
  install-tools` of its own.
* [tcslog](https://github.com/vomlehn/tcslog#building), the telemetry log
  and its C and Python bindings: its README's "Building", with `make
  install-tools` of its own.
* [tcslog-tools](https://github.com/vomlehn/tcslog-tools#building-from-a-checkout),
  the log readers `tcslog-dump` and `tcslog-dumphdr`: its README's
  "Building from a checkout", built beside a tcslog checkout.
* [tcs-helpers](https://github.com/vomlehn/tcs-helpers), the shared make
  rules and packaging scripts: nothing to build, used where it is checked
  out.
* [tcswebasm](https://github.com/vomlehn/tcswebasm), the examples in a web
  page: built from this checkout, beside it, for WebAssembly, with nightly
  Rust, the `wasm32-unknown-unknown` target and `wasm-bindgen-cli`, as its
  manual, docs/manual.rst, says.

# Installing

Everything installs under `/opt/tcs`, as six packages, each built as a
.deb and as an RPM. A package with operational code holds nothing else:

* `tcspecial`, operational code, what flies: `bin/tcspecial`, with its
  README, licences and notices, and a systemd unit, `tcspecial.service`,
  installed but not enabled.
* `tcsmoc`, operational code, what a ground station is built on:
  `libtcsmoc-c` for C and C++ (`lib/libtcsmoc-c.so.7`, `lib/libtcsmoc-c.a`,
  `include/tcsmoc-c.h`, `lib/pkgconfig/tcsmoc-c.pc`), the Python packages
  `tcsprotocol` and `tcsmoc`, and the configuration schemas. It was
  `tcspecial-moc`, which it replaces.
* `tcs-tools`, software tools: `bin/tcs-cfge` with its data,
  `bin/tcs-verify`, and the Python `tcs_ui`.
* `tcspecial-test`, verification tools: the test ground station and
  simulator, `bin/tcs-moc` and `bin/tcs-sim`; `bin/segsend`, the test one,
  which deletes each telemetry log segment; and the five test app programs
  in `libexec/`. A vehicle that keeps a log puts its own segsend in
  `/opt/tcs/bin` instead.
* `tcspecial-doc`, the manuals and designs.
* `tcspecial-examples`, the examples: every one's configurations and the
  programs it runs, its own ground stations among them, in
  `share/examples/tcspecial`, and `bin/tcsx`, which runs one: `tcsx`
  lists them, and `tcsx thermostat` runs one. The manuals' figures are
  the examples' diagrams, so `tcspecial-doc` depends on it.

Building them needs checkouts of
[tcs-helpers](https://github.com/vomlehn/tcs-helpers) and
[tcs-xtce](https://github.com/vomlehn/tcs-xtce) beside this one;
`make tcs-helpers` and `make tcs-xtce` say what is missing. To build them, install them, or
install without them:

     make deb                                # build/packages/*.deb
     make rpm                                # build/packages/*.rpm
     make install                            # with apt-get, dnf or zypper
     make install DRY_RUN=1                  # what that would do
     make uninstall                          # remove the packages
     make install-build && sudo make install-files HOOKS=1
     make install-files PREFIX=$HOME/tcs     # no hooks outside the prefix
     pip install ./python                    # the Python alone
     pip install ./tcs-ui/python             # and tcs_ui, which needs it
     cargo install --path tcs-verify --root /opt/tcs
     cc station.c $(pkg-config --cflags --libs tcsmoc-c)

`HOOKS=1`, which the packages have, also installs what puts `/opt/tcs` on
the search paths: `/etc/profile.d/<package>.sh`,
`/etc/ld.so.conf.d/tcsmoc.conf` and a `.pth` file for python3.
Each .deb also carries what Debian expects of every package:
`/usr/share/doc/<package>/copyright` and `changelog.Debian.gz`, made as it
is built, and lintian's overrides in `/usr/share/lintian/overrides`.
`make lint-packages` checks the packages with lintian and rpmlint, and
their shell scripts with shellcheck, and fails on any finding that is not
overridden with its reason.

The profile.d scripts put `/opt/tcs/bin` on `PATH` for login shells only:
sudo, cron and other minimal environments do not see it. To make a
package's programs available everywhere, link them into `/usr/local/bin`,
and to undo it, take the links away:

     sudo /opt/tcs/sbin/tcspecial-links          # likewise tcs-tools-links,
                                                 # tcspecial-test-links and
                                                 # tcspecial-examples-links
     sudo /opt/tcs/sbin/tcspecial-links --remove
     sudo make links                         # after make install-files
     sudo make unlinks

Each script links only its own package's programs, leaves alone a name
something else already has, and takes `--dir DIR` for a directory other
than `/usr/local/bin`. Removing a package takes its links away.

Everything installed is stripped (`--strip-unneeded` for programs and
`libtcsmoc-c.so.7`, `--strip-debug` for `libtcsmoc-c.a`), which takes a
fifth to a quarter off what each package installs. `STRIP=0` keeps everything as
cargo built it: `make packages STRIP=0`.

See "Installing" in docs/tcspecial.rst for where everything goes and why.

# Where things are

Each top-level directory, by the category of TCS code it holds, as
`categories.toml` lists them: see "Operational code and its names" in
[the design](docs/tcspecial-design.html), and "Code categories" in
[tcs-helpers' README](https://github.com/vomlehn/tcs-helpers#code-categories).

Operational code, which a mission depends on while it operates:

* [`tcspecial/`](docs/tcspecial.html): the flight software, the TCSpecial Flight
  Executive.
* [`tcsprotocol/`](tcsprotocol/): TCS Link Support, what the vehicle and
  the ground share: the protocol, and how every configuration is read and
  checked.
* [`tcsmoc/`](tcsmoc/) and [`tcsmoc-c/`](tcsmoc-c/): the TCSpecial MOC
  Correspondent, what a ground station is built on, in Rust and for C and
  C++.
* [`tcsverify/`](docs/tcs-verify-design.html): the configuration checker as a library, which
  tcspecial and every program that reads a configuration asks.
* `tcsapp/`: the file interfaces an app node's program runs with.
* `tcsos/`: what tcspecial and the rest ask of the operating
  system -- files, sockets, processes, time -- on Linux, and in a web page
  the browser's substitutes for them, which tcswebasm runs on.
* [`python/`](python/): tcsprotocol and tcsmoc for ground stations
  written in Python, through the extension module tcsmoc-python builds.

Software tools, which make or check what operational code is built from or
loads:

* [`tcs-cfge/`](docs/tcs-cfge.html): the graphical configuration editor.
* [`tcs-verify/`](docs/tcs-verify.html): the configuration checker as a program.
* [`tcs-conflict/`](docs/tcs-conflict.html): whether two configurations can be run
  at once.
* `tcs-diagram/`: how a configuration is drawn, for tcs-cfge
  and tcspecial's visual window, which never flies.
* `tcs-ui/`: the window pieces tcs-moc and the desk tools
  share: the beacon and ping panels, fonts and colours, in Rust and Slint,
  and in Python, `tcs-ui/python`, a distribution of its own.
* `tools/`: `tools/convert-format.py`, which rewrites a
  configuration from the old shape into the new.

Verification tools, used only to test:

* [`tcs-moc/`](docs/tcs-moc.html): the test ground station.
* [`tcs-sim/`](docs/tcs-sim.html): the device simulator.
* `app_dev/`, `app_all_dev/`,
  `app_device_veh/`,
  `app_gateway_veh/` and
  `app_all_veh/`: the five test apps, one for each app node
  type.
* `tests/`: the configurations the tests read -- the ids, the
  refused ones, the simulated devices -- and `tests/manual/`, the editor's
  example.
* `cfs/` and `fprime/`: NASA's cFS and JPL's F´
  software, generated or written for them, that tcspecial is tested
  beside; see [docs/third-party.html](docs/third-party.html). It is not TCS
  software, and `make ntss` does not count it.
* `bin/`: scripts for a desk, such as those that make and remove the
  kernel's dummy devices (`bin/mk-kernel-dummies`).

Infrastructure, which builds, packages, documents and checks the rest:

* [`docs/`](docs/): every manual and design document.
* `packaging/`: what the `.deb` and `.rpm` packages are made
  from: their control files, specs and install hooks.
* [`container/`](container/): the test container, in which the packages
  are installed and a checkout built without touching the machine.
* `bin/install-tools`, which `make install-tools` runs, and
  `tools/ntss.py`, which `make ntss` runs: it counts the non-test source
  statements of every tcs project checked out beside this one, by category,
  subproject and language, as tables or, with `CSV=1`, comma-separated
  values.
* `.cargo/`, `.claude/` and `.github/`: settings for cargo, Claude Code and
  GitHub's workflows.

Examples:

* [`examples/`](examples/): working configurations and the programs they
  run; see [its README](examples/index.html).
* [`docs/building-a-vehicle/`](docs/building-a-vehicle.html): the guide's
  lander, built a stage at a time.

# Stuff

TCSpecial supports standard network protocols and devices for communication, as
well as allowing custom protocols. So, it would be possible to implement your
own SLIP over COBS[#] implementation.

.. [#] COBS is the appreviation for "Constant Overhead Byte Stuffing", a protocol
       that does byte stuffing with a predictable and constant overhead.

Key TCSpecial features are:

* On-Board

  * Centralized control facility (the Command Interface or CI) that takes commands from
    the operations center (OC) and sends back telemetry. Telemetry includes an
    automatic beaconing message

  * Data handlers (DHs) that pass device command and telemetry data to OC using a wide
    variety of interfaces and protocols.

    * Supports standard Linux networking protocols

    * Works standard Linux devices, such as RS-422, SPI,

    * Custom stackable DHs allow implementation of custom protocols

  * Extensible in any language. A node can be a program of its own -- in
    Python, C, a shell script, Rust, or anything else the vehicle can execute --
    that tcspecial starts from the configuration and connects into the graph:
    on the vehicle's side (`app_device_veh`, `app_gateway_veh`, `app_all_veh`)
    or as a device that is a program (`app_dev`, `app_all_dev`). The program
    talks to tcspecial over file descriptors carrying length-prefixed packets,
    so it links against nothing of tcspecial's; the `tcsapp` crate speaks that
    for Rust, and `examples/simple-app` has a device written in Python 3 with
    nothing outside its standard library. A `process` computation likewise
    hands what arrives to any program, a line at a time, and takes back what
    it writes. A capability added this way needs no change to the flight
    software and no rebuild of it.

  * Per device and overall TCSpecial statistics include:

    * Byte counts in both directions
    * I/O counts in both directions

  * "Memory allocation before main loop" philosophy. All TCSpecial memory allocatons
    are done on CI and DH startup.  As long as CI and DHs are started before the main
    loop,
    and any custom DHs allocate memory before the main loop, runtime memory exhaustion
    will not occur.

  * If necessary, DHs can be created and terminated at will with configurations
    either built in or specified as in a CI command. DHs may require memory allocation,
    so they will normally be started before the main loop. If not, they will still
    allocate all required memory on DH start up.

* Operations Center

  * The TCSpecial MOC Correspondent (tcsmoc) is used to send commands and
    receive telemetry from the spacecraft. This can be integrated with mission
    control software such Yamcs.

* Test Software

  * The TCSpecial test interface (tcstest) provides simulated devices and
    uses tcsmoc to verify the behavior of TCSpecial.


To Do
=====
* Implement SPI interface

* Implement I2C interface.

* Create HTML and/or YAML interfaces so TCSpecialTest can read them and dynamically
  create network, device, and, eventually, stackable DHs. The later part has to
  consider how to dynamically load code.

License
=======
Licensed under either of the Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE)
or <http://www.apache.org/licenses/LICENSE-2.0>) or the MIT license
([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>), at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.

Each package lists the Rust crates compiled into its programs and
libraries, with their licences and the notices those require, in
`/opt/tcs/share/doc/<package>/THIRD-PARTY-NOTICES`.

The graphical programs -- tcs-cfge, tcs-moc, tcs-sim and tcspecial's visual
window -- are built with [Slint](https://slint.dev), under its
royalty-free licence for desktop applications, which asks for this
attribution:

[![Made with Slint](https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-whitebg.png)](https://slint.dev)

That licence does not cover embedded systems, which is one more reason the
visual window is never in a tcspecial that flies.

Mandatory Note About the Name
=============================
The TCSpecial name indicates that it is a central process
for handling telemetry and commands. Yet, it is strangely similar to the TC
Special on the menu of Jose Arrendo's Uptown Enchilada Bar, an item which
brings back very fond memories even after 30 years.

Deliverables
============
- **crates.io:**
  - `tcspecial`, the flight software, the `tcspecial` program, and with the
    `visual` feature its window, which never flies
    ([crates.io](https://crates.io/crates/tcspecial)).
    Needs:
    - a Rust toolchain: [rustup](https://rustup.rs) or the system; not
      supplied.
    - `tcsprotocol`, `tcsverify`, `tcsapp`, `tcsos`, `tcslog`, `serde`,
      `log`, `env_logger`, `thiserror` and `socket2`: crates.io; Cargo
      fetches them.
    - with `visual`, `tcs-diagram` and `slint`: crates.io; Cargo fetches
      them.
    - with `visual`, for its window, the system's display libraries
      (fontconfig, xkbcommon, X11 or Wayland, EGL, OpenGL): the
      distribution; not supplied.
  - `tcsprotocol`, what the ground and the vehicle share: the command and
    telemetry protocol, the beacon, and how every configuration file is read
    and checked ([crates.io](https://crates.io/crates/tcsprotocol)). Needs:
    - a Rust toolchain: [rustup](https://rustup.rs) or the system; not
      supplied.
    - `tcsos`, `tcsxtce`, `serde`, `serde_json`, `serde_norway`,
      `quick-xml`, `md5`, `leb128` and `thiserror`: crates.io; Cargo fetches
      them.
    - `tcscrc`, every CRC and simple checksum by name, which a framing
      node's `checksum` names: [tcscrc](https://github.com/vomlehn/tcscrc),
      a Rust library with C/C++ and Python bridges, a deliverable of its
      own; crates.io; Cargo fetches it.
  - `tcsmoc`, what a ground station is built on: commands, the vehicle's data
    from a gateway node, beacons, the cFS software bus
    ([crates.io](https://crates.io/crates/tcsmoc)). Needs:
    - a Rust toolchain: [rustup](https://rustup.rs) or the system; not
      supplied.
    - `tcsprotocol`, `tcsos`, `serde` and `thiserror`: crates.io; Cargo
      fetches them.
  - `tcsos`, what the TCS programs ask of the operating system, on Linux and in
    a web page ([crates.io](https://crates.io/crates/tcsos)). Needs:
    - a Rust toolchain: [rustup](https://rustup.rs) or the system; not
      supplied.
    - `libc` and `signal-hook`: crates.io; Cargo fetches them.
    - in a web page, `wasm-bindgen`, `wasm_thread`, `web-sys` and
      `web-time`: crates.io; Cargo fetches them.
  - `tcsverify`, the checks of a configuration, every problem with its file and
    line ([crates.io](https://crates.io/crates/tcsverify)). Needs:
    - a Rust toolchain: [rustup](https://rustup.rs) or the system; not
      supplied.
    - `tcsprotocol`, `tcsos` and `serde_json`: crates.io; Cargo fetches
      them.
  - `tcsapp`, the file interfaces an app node's program is run with, both ends
    ([crates.io](https://crates.io/crates/tcsapp)). Needs:
    - a Rust toolchain: [rustup](https://rustup.rs) or the system; not
      supplied.
    - `tcsos`: crates.io; Cargo fetches it.
  - `tcs-diagram`, how a configuration is drawn: panes, node shapes, link
    routes and colours ([crates.io](https://crates.io/crates/tcs-diagram)).
    It is not operational code and never flies: it is published because
    tcspecial's `visual` window draws with it, which may be used in ground
    testing on real devices, not simulated ones. Needs:
    - a Rust toolchain: [rustup](https://rustup.rs) or the system; not
      supplied.
    - `tcsprotocol`: crates.io; Cargo fetches it.
- **source:**
  - `tcs-ui`, the window pieces the ground programs share: the beacon panel and
    what to show on it (built from this repository, not published on
    crates.io). Needs:
    - a Rust toolchain: [rustup](https://rustup.rs) or the system; not
      supplied.
    - `tcsmoc` and `tcsos`: this repository; Cargo builds them from it.
    - `slint`: crates.io; Cargo fetches it.
    - to build and run its windows, the system's display libraries
      (fontconfig, xkbcommon, X11 or Wayland, EGL, OpenGL): the
      distribution; not supplied.
  - `tcs-cfge`, the configuration editor, the `tcs-cfge` program (built from
    this repository, not published on crates.io). Needs:
    - a Rust toolchain: [rustup](https://rustup.rs) or the system; not
      supplied.
    - `tcsprotocol`, `tcsverify`, `tcs-diagram` and `tcsos`: this repository;
      Cargo builds them from it.
    - `slint`, `rfd`, `serde`, `serde_norway`, `quick-xml`, `md5`,
      `miniz_oxide`, `path-clean` and `similar`: crates.io; Cargo fetches them.
    - to build and run its windows, the system's display libraries
      (fontconfig, xkbcommon, X11 or Wayland, EGL, OpenGL): the
      distribution; not supplied.
    - for its file dialogs, D-Bus and an XDG desktop portal: the
      distribution; not supplied.
  - `tcs-verify`, the `tcs-verify` program, which prints a configuration's
    problems (built from this repository, not published on crates.io). Needs:
    - a Rust toolchain: [rustup](https://rustup.rs) or the system; not
      supplied.
    - `tcsverify`, `tcsprotocol` and `tcsos`: this repository; Cargo builds
      them from it.
  - `tcs-conflict`, the `tcs-conflict` program, which says whether two
    configurations can run at once (built from this repository, not published
    on crates.io). Needs:
    - a Rust toolchain: [rustup](https://rustup.rs) or the system; not
      supplied.
    - `tcsverify`: this repository; Cargo builds it from it.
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
  - `tcs-sim`, the device simulator, the `tcs-sim` program (built from this
    repository, not published on crates.io). Needs:
    - a Rust toolchain: [rustup](https://rustup.rs) or the system; not
      supplied.
    - `tcsmoc`, `tcs-ui`, `tcs-verify`, `tcsverify`, `tcsprotocol` and `tcsos`:
      this repository; Cargo builds them from it.
    - `slint`, `serde`, `rand`, `rand_distr` and `getrandom`: crates.io; Cargo
      fetches them.
    - to build and run its windows, the system's display libraries
      (fontconfig, xkbcommon, X11 or Wayland, EGL, OpenGL): the
      distribution; not supplied.
- **rpm:**
  - [`tcspecial`](https://github.com/vomlehn/tcspecial/releases/tag/v0.4.0),
    0.4.0 on GitHub, the flight software: the `tcspecial` program and its
    systemd unit, `tcspecial.service`. Needs:
    - the C library and the other shared libraries it links: the
      distribution; installed with it.
  - [`tcsmoc`](https://github.com/vomlehn/tcspecial/releases/tag/v0.4.0),
    0.4.0 on GitHub, what a ground station is built on: `libtcsmoc-c`,
    shared and static, its header `tcsmoc-c.h` and `tcsmoc-c.pc`; the Python
    packages `tcsprotocol` and `tcsmoc`; the configuration schemas. Needs:
    - the C library and the other shared libraries it links: the
      distribution; installed with it.
    - Python 3.10 or later and PyYAML (`python3`, `python3-pyyaml`): the
      distribution; installed with it.
    - pkgconf (`pkgconf-pkg-config`): the distribution; recommended, so
      installed unless weak dependencies are off.
  - [`tcs-tools`](https://github.com/vomlehn/tcspecial/releases/tag/v0.4.0),
    0.4.0 on GitHub, the configuration editor and checkers: `tcs-cfge`,
    `tcs-verify` and `tcs-conflict`, and the Python package `tcs_ui`. Needs:
    - the C library and the other shared libraries it links: the
      distribution; installed with it.
    - `tcsmoc`, the same version: the same release; not fetched, so install
      it with this one, in one dnf command.
    - the display libraries (xkbcommon, X11, Xcursor, Xi, Xrender, EGL,
      OpenGL, Wayland): the distribution; installed with it.
    - Tk for Python (`python3-tkinter`): the distribution; recommended, so
      installed unless weak dependencies are off.
  - [`tcspecial-test`](https://github.com/vomlehn/tcspecial/releases/tag/v0.4.0),
    0.4.0 on GitHub, the test ground station and the simulator: `tcs-moc`,
    `tcs-sim`, `tcs-relay` and `segsend`, and the five test apps. Needs:
    - the C library and the other shared libraries it links: the
      distribution; installed with it.
    - `tcspecial`, the same version: the same release; not fetched, so
      install it with this one, in one dnf command.
    - the display libraries (xkbcommon, X11, Xcursor, Xi, Xrender, EGL,
      OpenGL, Wayland): the distribution; installed with it.
  - [`tcspecial-examples`](https://github.com/vomlehn/tcspecial/releases/tag/v0.4.0),
    0.4.0 on GitHub, the examples -- configurations in both spellings,
    simulator files, diagrams, the Python ground stations, the `beacon` and
    `lorem_gateway` programs -- and `tcsx`, which runs them. Needs:
    - the C library and the other shared libraries it links: the
      distribution; installed with it.
    - `tcspecial-test`, `tcs-tools` and `tcsmoc`, the same version: the same
      release; not fetched, so install it with this one, in one dnf command.
    - Python 3.10 or later and Tk for Python (`python3`, `python3-tkinter`),
      and procps-ng: the distribution; installed with it.
    - the display libraries (xkbcommon, X11, Xcursor, Xi, Xrender, EGL,
      OpenGL, Wayland): the distribution; installed with it.
  - [`tcspecial-doc`](https://github.com/vomlehn/tcspecial/releases/tag/v0.4.0),
    0.4.0 on GitHub, the manuals and designs, as HTML and PDF. Needs:
    - `tcspecial-examples`, the same version: the same release; not fetched,
      so install it with this one, in one dnf command.
- **deb:**
  - [`tcspecial`](https://github.com/vomlehn/tcspecial/releases/tag/v0.4.0),
    0.4.0 on GitHub, the flight software: the `tcspecial` program and its
    systemd unit, `tcspecial.service`. Needs:
    - the C library and the other shared libraries it links: the
      distribution; installed with it.
  - [`tcsmoc`](https://github.com/vomlehn/tcspecial/releases/tag/v0.4.0),
    0.4.0 on GitHub, what a ground station is built on: `libtcsmoc-c`,
    shared and static, its header `tcsmoc-c.h` and `tcsmoc-c.pc`; the Python
    packages `tcsprotocol` and `tcsmoc`; the configuration schemas. Needs:
    - the C library and the other shared libraries it links: the
      distribution; installed with it.
    - Python 3.10 or later and PyYAML (`python3`, `python3-yaml`): the
      distribution; installed with it.
    - pkgconf: the distribution; recommended, so installed unless recommends
      are off.
  - [`tcs-tools`](https://github.com/vomlehn/tcspecial/releases/tag/v0.4.0),
    0.4.0 on GitHub, the configuration editor and checkers: `tcs-cfge`,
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
  - [`tcspecial-test`](https://github.com/vomlehn/tcspecial/releases/tag/v0.4.0),
    0.4.0 on GitHub, the test ground station and the simulator: `tcs-moc`,
    `tcs-sim`, `tcs-relay` and `segsend`, and the five test apps. Needs:
    - the C library and the other shared libraries it links: the
      distribution; installed with it.
    - `tcspecial`, the same version: the same release; not fetched, so
      install it with this one, in one apt command.
    - the display libraries (xkbcommon, X11, Xcursor, Xi, Xrender, EGL,
      OpenGL, Wayland): the distribution; installed with it.
  - [`tcspecial-examples`](https://github.com/vomlehn/tcspecial/releases/tag/v0.4.0),
    0.4.0 on GitHub, the examples -- configurations in both spellings,
    simulator files, diagrams, the Python ground stations, the `beacon` and
    `lorem_gateway` programs -- and `tcsx`, which runs them. Needs:
    - the C library and the other shared libraries it links: the
      distribution; installed with it.
    - `tcspecial-test`, `tcs-tools` and `tcsmoc`, the same version: the same
      release; not fetched, so install it with this one, in one apt command.
    - Python 3.10 or later and Tk for Python (`python3`, `python3-tk`), and
      procps: the distribution; installed with it.
    - the display libraries (xkbcommon, X11, Xcursor, Xi, Xrender, EGL,
      OpenGL, Wayland): the distribution; installed with it.
  - [`tcspecial-doc`](https://github.com/vomlehn/tcspecial/releases/tag/v0.4.0),
    0.4.0 on GitHub, the manuals and designs, as HTML and PDF. Needs:
    - `tcspecial-examples`, the same version: the same release; not fetched,
      so install it with this one, in one apt command.
- **PyPI:**
  - `tcspecial-moc`, the Python packages `tcsprotocol` and `tcsmoc`:
    tcsprotocol and tcsmoc for ground stations written in Python (not yet
    published). Needs:
    - Python 3.10 or later: the system; not supplied.
    - PyYAML: PyPI; pip installs it.
    - `tcsprotocol._rust` and `libtcsmoc-c`, the Rust it calls: this
      project; carried in the wheel `make python-wheel` builds, and
      installed with it.
  - `tcs-ui`, the Python package `tcs_ui`: the beacon panel, the theme and
    the fonts of the Tk windows the examples' ground stations show (not yet
    published). Needs:
    - Python 3.10 or later: the system; not supplied.
    - `tcspecial-moc`: PyPI; pip installs it.
    - Tk for Python: the system; not supplied.

See also
========
* [TCS Design and Documentation](https://vomlehn.github.io/tcspecial/docs/manual.html):
  every TCS manual and design document, by the category of the code it
  is about, of which TCSpecial is the hub.
* [The tcspecial
manual](https://vomlehn.github.io/tcspecial/docs/tcspecial.html):
  how to write a configuration, and how to run the flight software and the
  programs that test it. tcs-cfge, tcs-moc, tcs-sim and tcs-verify each have a
  manual of their own, beside it.

* [The tcspecial design](https://vomlehn.github.io/tcspecial/docs/design.html): the specification, and why
  each rule is what it is.

* [The examples](https://vomlehn.github.io/tcspecial/examples/index.html): working configurations, each
  with a diagram.

* [tcsmoc](https://vomlehn.github.io/tcspecial/tcsmoc/index.html), [tcsprotocol](https://vomlehn.github.io/tcspecial/tcsprotocol/index.html) and
  [tcsmoc-c](https://vomlehn.github.io/tcspecial/tcsmoc-c/index.html): the libraries a ground station is
  built on, and what the ground and the vehicle share: the TCSpecial MOC
  Correspondent, TCS Link Support, and the Correspondent for C and C++.

* The rest of the packages, each with a page of its own:
  [tcsos](https://vomlehn.github.io/tcspecial/tcsos/index.html), what the programs ask of the operating
  system; [tcsapp](https://vomlehn.github.io/tcspecial/tcsapp/index.html), an app node's interfaces;
  [tcsverify](https://vomlehn.github.io/tcspecial/tcsverify/index.html), the configuration checks;
  [tcs-diagram](https://vomlehn.github.io/tcspecial/tcs-diagram/index.html), how a configuration is drawn;
  [tcs-ui](https://vomlehn.github.io/tcspecial/tcs-ui/index.html), the ground windows' shared pieces, and
  its [Python spelling](https://vomlehn.github.io/tcspecial/tcs-ui/python/index.html); the programs
  [tcs-verify](https://vomlehn.github.io/tcspecial/tcs-verify/index.html),
  [tcs-conflict](https://vomlehn.github.io/tcspecial/tcs-conflict/index.html),
  [tcs-cfge](https://vomlehn.github.io/tcspecial/tcs-cfge/index.html), [tcs-moc](https://vomlehn.github.io/tcspecial/tcs-moc/index.html)
  and [tcs-sim](https://vomlehn.github.io/tcspecial/tcs-sim/index.html); and
  [tcspecial-moc](https://vomlehn.github.io/tcspecial/python/index.html), the Python package.

* [Third-party integration](https://vomlehn.github.io/tcspecial/docs/third-party.html): how tcspecial would
  work with cFS and F´.

* [Parts to simulate](https://vomlehn.github.io/tcspecial/docs/simulated-parts.html): the real sensors and
  actuators tcs-sim could simulate next, for cubesats and small undersea
  vehicles, each the part its field uses.

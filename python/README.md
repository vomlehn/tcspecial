# Python

The Rust libraries a ground station is built on, for a ground station written
in Python. Each package is named after the crate it is written after, and each
module after the Rust it stands for: `tcsmoc` is the TCSpecial MOC
Correspondent, and `tcsprotocol` TCS Link Support, both operational code.

A rule is stated once, in Rust, and these packages call it through a
bridge, the extension module `tcsprotocol._rust`, which the `tcsmoc-python`
crate builds: each module keeps only the shape a Python program is handed
things in, and its sockets, and the Rust says what is true.
`tcsprotocol/__init__.py` loads the module from this tree's cargo build where
there is one, and from beside itself where the package is installed.

`tcs_ui`, the window pieces, is a software tool, a distribution of its own in
`../tcs-ui/python`, and its modules are listed here too.

| Python | Written after | What it is |
|---|---|---|
| `tcsmoc/beacon.py` | `tcsmoc/src/beacon.rs` (`Schedule`, `Hearing`), through `tcsprotocol._rust` | Listening for beacons: the socket loop is the Python's; how stale the last one is, the beacons that did not arrive, and whether the configuration it announces is the one this station read are the Rust's. No window. |
| `../tcs-ui/python/tcs_ui/beacon_panel.py` | `tcs-ui/ui/beacon.slint`; `tcsmoc::beacon::Lamp`, through `tcsprotocol._rust` | The beacon panel -- the indicator, when the last beacon arrived, and what it said -- in tkinter, its colours and their rule the Rust's. |
| `../tcs-ui/python/tcs_ui/theme.py` | `tcs-ui/ui/titled.slint`, the Slint windows' style | The ttk theme every Tk window is drawn in, and the kinds of text a panel holds: a heading, a value, the figure it is read for, a note. |
| `tcsprotocol/__init__.py`, `tcsprotocol/_built.py` | `tcsmoc-python` | Loading `tcsprotocol._rust`, the Rust the package is built on: this tree's build first, then the installed module. |
| `tcsprotocol/beacon.py` | `tcsprotocol/src/beacon.rs`, through `tcsprotocol._rust` | The beacon as it goes on the link: eight fields of text between colons, read and packed by the Rust, and refused in its words. |
| `tcsprotocol/interface.py` | `tcsprotocol/src/interface.rs`, through `tcsprotocol._rust` | The interface the vehicle and the station speak: this build's digest, a set of documents' digest, and what is said of two that differ. |
| `tcsprotocol/ping.py` | `tcsprotocol/src/node/vehicle/ping/mod.rs` and `src/ping_packet.rs`, through `tcsprotocol._rust` | What a ping and its answer say, written and read by the Rust; and a ping and its answer split into the fields of the ping node's interface document, `tcsprotocol/xtce/ping.xtce`, and put back together, by the code tcs-xtce generated from it. |
| `tcsprotocol/ready.py` | `tcsprotocol/src/ready.rs`, through `tcsprotocol._rust` | What a harness and tcs-sim say on tcs-sim's readiness socket. |
| `tcsprotocol/simulate.py`, `tcsmoc/simulation.py` | `tcsprotocol/src/simulate.rs`, `tcsmoc/src/simulation.rs`, through `tcsprotocol._rust` | The run's simulation mode, read from its simulator file, and the ground's simulation refused under the flight setting. |
| `tcsmoc/simulator.py` | `tcsmoc/src/simulator.rs`, through `tcsprotocol._rust` | Waiting for tcs-sim to have made its simulated devices before tcspecial is started. |
| `tcsmoc/listening.py` | `tcsmoc/src/listening.rs` | The CONNECT a station that only listens sends, again until the vehicle answers with its configuration's checksum: a vehicle sends nothing down until it has taken one. The loop is the Python's; what is said of each answer is the Rust's. |
| `tcsprotocol/fixed.py` | `tcsprotocol/src/link.rs`, `tcsprotocol/src/fixed_packet.rs`, through `tcsprotocol._rust` | The fixed commands -- CONNECT, RESTART_ARM, RESTART -- as they go on the link: CONNECT written and the answers read, an answer taken only of exactly its layout's length; and, for a test that stands in for the vehicle, CONNECT read and answered. |
| `tcsprotocol/configuration.py` | `graph::Graph::load`, `graph::parameters::ci_config_of`, `types::came_from`, through `tcsprotocol._rust`; `graph::link_table` through libtcsmoc-c | What a ground station reads out of a configuration: where the beacons are, where a gateway node is bound, and which port, APID or message ID a source's data arrives on -- or, for a configuration that answers to cFS, its SBN peer. The file is read, its includes followed and its `tcspecial` section settled by the Rust, and what is counted is read from the link table libtcsmoc-c gives. |
| `tcsprotocol/sbn.py` | `tcsprotocol/src/sbn.rs`, through `tcsprotocol._rust` | SBN's wire format, as a ground station speaks it: the header, the message types, the ident and subscriptions, the release and the ground station's processor ID. |
| `tcsprotocol/cfs.py` | `tcsprotocol/src/cfs.rs`, through `tcsprotocol._rust` | The cFS packet around a tcspecial packet on the bus: a command written, with cFE's checksum and spare bytes, and a telemetry packet read. |
| `tcsprotocol/library.py` | `tcsmoc-c` | libtcsmoc-c, loaded with ctypes: the link table (`tcs_links_of_file`) and the digest (`tcs_digest_of_file`) of a configuration, which `configuration.py` reads rather than works out. |
| `tcsprotocol/handler/` | `tcsprotocol::graph::handler` through libtcsmoc-c | Reading a configuration through handlers: a `Handler` class for YAML and one for XML, whose methods are called for each thing a file holds as the Rust reader reads it; a `Tree` that makes a tree of what the file says; an `Observing` that shows each thing to an observer as it is made; and `is_record_list`, which says which of a node's listed attributes are lists of records. `examples/echo-callbacks` and `examples/echo-tree` echo a configuration through them. |
| `tcsprotocol/sim_handler/` | `tcsprotocol::sim_handler` through libtcsmoc-c | The same, for a simulator file. |
| `tcsmoc/bus.py` | `tcsmoc/src/bus.rs` (`Ground`); `sbn::Liveness`, through `tcsprotocol._rust` | A station's one SBN peer of the cFS end as tcs-sim simulates it, on a thread of its own, turning the bus back into loopback UDP links, so that `beacon.open` and `listening.command_link_of` work for a configuration that answers to cFS as for one that answers to the radio. Only the fixed commands go over it. |

Table: The Python modules, and the Rust each is written after

And beside the ping example, because it is the example's own part of the ground
station: `examples/ping-common/ping_ground.py`, written after
`tcsmoc/src/ping.rs` -- the ground's half of a ping, which tcs-moc pings
with.

They need PyYAML, libtcsmoc-c and `tcsprotocol._rust` beside the standard
library:

- A configuration is read in either spelling, by its extension, by
  `Graph::load` through `tcsprotocol._rust`, the one reader every program
  reads a configuration with: a file is refused as tcs-verify refuses it, at
  the same line and in the same words, and so is a `tcspecial` section no
  program would fly. The two spellings say the same thing, and
  the tests hold them to reading alike.
- What a station works out of a configuration -- each node's node id, the
  port, APID or message ID each link arrives on, each consolidation's layout
  -- is not worked out here. `tcsprotocol/library.py` asks libtcsmoc-c for
  the link table, the YAML `tcs-verify --links` prints, and PyYAML reads it:
  the rules are stated once, in tcsprotocol, and a station runs on
  operational code alone, running no software tool.
- The configuration's digest, which every beacon's is compared with, is asked
  of libtcsmoc-c too: it is taken over what a configuration says, and a second
  statement of that would be a second digest on the day the first changes.

The XTCE documents are in `tcsprotocol/xtce`, a link to the crate's
`tcsprotocol/xtce`, so there is one copy of them, and installing the package
installs them: an installed station needs nothing from the source tree.

`pyproject.toml` makes the three packages one distribution,
`tcspecial-moc`, at the workspace's version, which `tests/test_version.py`
holds it to:

```
pip install ./python
```

From a checkout, pip installs the Python alone, which runs on this tree's
cargo build. `make python-wheel` builds a wheel that carries the Rust as
well -- `tcsprotocol._rust`, from the `tcsmoc-python` crate, and
libtcsmoc-c -- beside the modules, in `target/wheels`, which pip installs
anywhere:

```
make python-wheel
pip install target/wheels/tcspecial_moc-*.whl
```

It is tagged for CPython 3.10 and later on this machine's Linux, a tag PyPI
refuses, so it is not uploaded by mistake: the package is not published
until it is tested and stable. `make install-tcsmoc` installs the package
with `tcsprotocol._rust` too, and libtcsmoc-c beside it in the system's
library directory. A package without `tcsprotocol._rust` cannot be
imported, and says so.

The `tcsmoc` system package installs them, and `tcs-tools` installs
`tcs_ui`, in `/opt/tcs/lib/python3/site-packages`, a path that names no
Python version; `tcsmoc` puts that on python3's path with a `.pth` file: see "Installing" in
docs/manual.rst.

Each module is held to the Rust it calls:

- `tests/` hold the bridge to the Rust's shapes, with the Rust tests'
  figures.
- `examples/ping/tests/agrees.rs` checks that what `configuration.py` reads
  out of `ping.xtcs` is what the Rust reads out of `ping.ytcs`.
- `examples/ping/tests/pings.rs` plays the vehicle with the Rust -- each ping
  answered by the function the `ping` node answers with, each beacon
  serialized as tcspecial serializes it -- against a ground station built on
  these.

`cargo test` runs all three, through `examples/ping/tests/python.rs`, so a
change to the Rust the Python has not followed fails where the Rust change is
tested; it builds libtcsmoc-c and `tcsprotocol._rust` first. To run the
Python's own tests alone, build those, then run them:

```
cargo build -p tcsmoc-c -p tcsmoc-python
python3 -m unittest discover -s python/tests -t python
```

The ping example, `examples/ping`, is the ground station built on them.

## Deliverables

- **rpm:**
  - [`tcsmoc`](https://github.com/vomlehn/tcspecial/releases/tag/v0.3.1),
    0.3.1 on GitHub, what a ground station is built on: `libtcsmoc-c`,
    shared and static, its header `tcsmoc-c.h` and `tcsmoc-c.pc`; the Python
    packages `tcsprotocol` and `tcsmoc`; the configuration schemas. Needs:
    - the C library and the other shared libraries it links: the
      distribution; installed with it.
    - Python 3.10 or later and PyYAML (`python3`, `python3-pyyaml`): the
      distribution; installed with it.
    - pkgconf (`pkgconf-pkg-config`): the distribution; recommended, so
      installed unless weak dependencies are off.
- **deb:**
  - [`tcsmoc`](https://github.com/vomlehn/tcspecial/releases/tag/v0.3.1),
    0.3.1 on GitHub, what a ground station is built on: `libtcsmoc-c`,
    shared and static, its header `tcsmoc-c.h` and `tcsmoc-c.pc`; the Python
    packages `tcsprotocol` and `tcsmoc`; the configuration schemas. Needs:
    - the C library and the other shared libraries it links: the
      distribution; installed with it.
    - Python 3.10 or later and PyYAML (`python3`, `python3-yaml`): the
      distribution; installed with it.
    - pkgconf: the distribution; recommended, so installed unless recommends
      are off.
- **PyPI:**
  - `tcspecial-moc`, the Python packages `tcsprotocol` and `tcsmoc`:
    tcsprotocol and tcsmoc for ground stations written in Python (not yet
    published). Needs:
    - Python 3.10 or later: the system; not supplied.
    - PyYAML: PyPI; pip installs it.
    - `tcsprotocol._rust` and `libtcsmoc-c`, the Rust it calls: this
      project; carried in the wheel `make python-wheel` builds, and
      installed with it.

## See also

- [TCSpecial](https://vomlehn.github.io/tcspecial/): the project these
  packages are part of.
- [tcsprotocol](https://vomlehn.github.io/tcspecial/tcsprotocol/): the Rust
  crate `tcsprotocol` here spells again in Python -- the beacon, the ping and
  how a configuration is read.
- [tcsmoc](https://vomlehn.github.io/tcspecial/tcsmoc/): the Rust crate
  `tcsmoc` here spells again, what a ground station is built on.

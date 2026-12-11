# echo-callbacks: a configuration echoed from callbacks

A program that reads a tcspecial configuration, `.ytcs` or `.xtcs`, through
the callbacks tcsprotocol's reader calls for each part of the file as it
reads it, writes the file out again from what the callbacks are given, and
checks that what it wrote, the *echo*, is the file it read. The same program
is here in Rust, in C (built as C and as C++), in C++ and in Python, and
every version writes the same echo, byte for byte. C and C++ have a version
each because their callbacks differ: C's are a table of functions handed
`void *` handles, C++'s are a class's methods, each returning a value of
its own type.

It shows the lower of the two ways a program reads a configuration: no tree
is made, and each part is handled the moment it has been read. Use it as a
starting point for a program that wants only some of what a file says, or
wants to turn it into something of its own as it goes. Its companion,
[echo-tree](../echo-tree/index.html), reads the same files the other way:
into the whole tree first, and then walks it.

## Running it

1. From the top of the checkout, go to this directory:

   ```
   cd examples/echo-callbacks
   ```

2. Build every version and run each on both samples:

   ```
   make
   ```

   This builds the Rust program and libtcsmoc-c with cargo, the C program
   with gcc and with g++, and the C++ program with g++, and runs each, and
   the Python one, on
   `../echo-common/samples/echo-sample.ytcs` and `echo-sample.xtcs`. Each
   program fails if its echo differs from the sample, and `make` then
   checks that every version's echo of a sample is the same. The last line
   it prints is

   ```
   echo-callbacks: every program's echo matches both samples
   ```

   The echoes are left in `target/debug/echo-examples/echo-callbacks/`, at
   the top of the checkout, one file for each version and sample, with the
   C and C++ programs: `echo-callbacks-c` is the C program built as C,
   `echo-callbacks-c-as-c++` the same source built as C++, and
   `echo-callbacks-c++` the C++ program.

3. To run one version on one file yourself, from the top of the checkout:

   ```
   cargo run -q -p echo-callbacks -- examples/echo-common/samples/echo-sample.ytcs
   target/debug/echo-examples/echo-callbacks/echo-callbacks-c examples/echo-common/samples/echo-sample.xtcs
   target/debug/echo-examples/echo-callbacks/echo-callbacks-c++ examples/echo-common/samples/echo-sample.ytcs
   PYTHONPATH=python:examples/echo-common/python python3 examples/echo-callbacks/python/main.py examples/echo-common/samples/echo-sample.ytcs
   ```

   (The C and C++ programs are there once `make` has built them.) Each
   prints the echo on its standard output
   and exits with status 0 when it matches; `echo $?` shows the status.

4. To see the check catch a difference, copy a sample, swap two lines of a
   node's attributes in the copy -- `address` and `protocol` of the
   `sensor` device, say -- and run a program on the copy. It exits with
   status 1 and says where:

   ```
   echo-callbacks: the echo of copy.ytcs first differs from it at line 85 of the file, line 79 of the echo:
     file:         protocol: "udp"
     echo:         address: "127.0.0.28:5001"
   The echo writes a file in one fixed layout, which examples/echo-common/echo.rs describes, and leaves out its comments: write the file in that layout for the two to match.
   ```

   The line of the file counts every line, comments too; the echo has
   none, so its lines are fewer.
   The file means the same either way; the echo writes a node's attributes
   in the order of their names, and the copy no longer does.

`cargo test -p echo-callbacks` does all of this too: it runs every version
on both samples, holds the C, C++ and Python echoes to the Rust one, and
checks that each version reports a sample put out of order.

## How it works

The reader calls the callbacks from the inside out: a node's before its
type's, every entry of a section before the file's. Each callback echoes its
part at the left margin and returns the echo; the reader hands that to the
callback of the part that holds it, which indents it and puts it in its own.
When the file's callback has run, its echo is the whole file's.

| Part of the file | Rust: `yaml::Handler`, `xml::Handler` | C: `tcs_yaml_handler`, `tcs_xml_handler` | C++: a handler class for `tcs::config::parse` | Python: `yaml.Handler`, `xml.Handler` |
|---|---|---|---|---|
| An include | `include` | `include` | `include` | `include` |
| `exports` | `exports` | `exports` | `exports` | `exports` |
| An entry of `tcspecial` | `setting` | `setting` | `setting` | `setting` |
| A device group | `group` | `group` | `group` | `group` |
| A node | `node` | `node` | `node` | `node` |
| A type and its nodes | `typed` | `typed` | `typed` | `typed` |
| A command binding | `command` | `command` | `command` | `command` |
| The editor's entries | `placed`, `aside` | `placed`, `aside` | `placed`, `aside` | `placed`, `aside` |
| The editor's section | `editor` | `editor` | `editor` | `editor` |
| The whole file | `file` | `file` | `file` | `file` |

Table: The callback each part of a file is given to

A node carries the maker and part it is written under, for a hardware
device, and its type's callback writes them once over each run of nodes under
the same part. An I2C device's `setup` and `reads` are lists of records,
which reach a node's callback among its listed attributes, each record as its
fields, `register=0x00 bytes=2`; `tcs_is_record_list` in C and
`tcsprotocol.handler.is_record_list` in Python ask tcsprotocol which
attributes those are, as the Rust asks `tcsprotocol::graph::recorded`.

In C, what a callback makes is a handle, here a piece (`echo_piece`) holding
the echo; a callback frees the pieces it is handed once it has used them,
and the handler's `drop` frees any the reader never handed on because it
stopped first. There is a table for each language, since the parts each is
given differ: XML's carry where each element starts.

In C++, `tcs::config::parse(text, format, handler)` takes one handler class
for both languages. Each method is given the part as a C++ value
(`tcs::config::Node` and the rest) and, for XML, where it starts; what it
returns can be any type, and is handed to the method of the part that
holds it as that type -- here an `echo::Piece`, which frees itself, so
nothing is freed by hand. The compiler works out each method's type, and
refuses a handler that lacks a method or takes the wrong parts. A method
refuses the file by throwing, and `parse` then throws what it threw; a file
the reader refuses is thrown as `tcs::config::Refused`. This needs C++17 or
later.

## What the echo can and cannot reproduce

The reader keeps what a file says, not how it is laid out, so the echo
writes everything in one fixed layout, and the samples are written in it:
sections in the order a configuration lists them, the entries of `tcspecial`
and a node's attributes in the order of their names, every value in double
quotes in YAML, four spaces of indentation in XML, and so on. The comment at
the top of `../echo-common/echo.rs` gives the whole layout. Comments are not
kept, so they are taken out of a file before it is compared with its echo. A
file written another way still reads; its echo is the same configuration,
and the check says where its layout first differs.

## Files

| File | What it is |
|---|---|
| `src/main.rs` | The Rust program: a YAML handler and an XML handler. |
| `c/main.c` | The C program, built as C and as C++: the two handlers' tables. |
| `c++/main.cpp` | The C++ program: one handler class for both languages. |
| `python/main.py` | The Python program: the two handler classes. |
| `tests/echo.rs` | The tests `cargo test` runs. |
| `Makefile` | `make`, `make build`, `make html`, `make clean`; see `../echo-common/echo.mk`. |
| `../echo-common/echo.rs`, `c/echo.c`, `c/echo.h`, `python/echo.py` | The echo of each part, in each language, which echo-tree shares; `c/echo.h`'s C++ section lets the C echo code take C++ values. |
| `../echo-common/samples/` | The two samples: one configuration with every part a file may have, in YAML and in XML. |

Table: echo-callbacks' files

## When something goes wrong

- **`libtcsmoc-c ... is not built or installed`** from the Python program:
  the library the Python reads through is not built. `make`, or
  `cargo build -p tcsmoc-c`, builds it.
- **`gcc: not found`** or **`g++: not found`**: install the compiler, or run
  only the Rust and Python versions: `make rust` and step 3's commands.
  `cargo test` skips a compiler that is not there, saying so.
- **`'config' is not a member of 'tcs'`** from g++: the C++ program is
  being built as older C++; give `-std=c++17` or later.
- **`first differs from it at line N of the file`** on a file of your
  own: the file is read, and is not in the echo's layout. Its echo, on
  standard output, is the same configuration in that layout.
- **`YAML error: ...`** or **`XML error: ...`**: the reader refused the file,
  saying where and why, as tcs-verify would.

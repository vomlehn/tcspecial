# echo-tree: a configuration echoed by walking its tree

A program that reads a tcspecial configuration, `.ytcs` or `.xtcs`, whole,
into the tree tcsprotocol makes of it, then writes the file out again by
walking the tree, and checks that what it wrote, the *echo*, is the file it
read. The same program is here in Rust, in C (built as C and as C++), in
C++ and in Python, and every one writes the same echo, byte for byte.

It shows the upper of the two ways a program reads a configuration: the
reader makes the whole tree first, and the program looks at it afterwards,
in any order it likes. Use it as a starting point for a program that wants
to look across a whole file -- every node, every link -- before it does
anything. echo-callbacks reads the same files the other way, a part at a
time, with no tree.

## Running it

1. From the top of the checkout, go to this directory:

   ```
   cd examples/echo-tree
   ```

2. Build every version and run each on both samples:

   ```
   make
   ```

   This builds the Rust program and libtcsmoc-c, which the C, C++ and
   Python programs read through, with cargo; builds the C program with gcc
   and g++ and the C++ program with g++; and runs every version on
   `../echo-common/samples/echo-sample.ytcs` and `echo-sample.xtcs`. Each
   program fails if its echo differs from the sample, and `make` then
   checks that every version's echo of a sample is the same as the Rust
   one's. The last line it prints is

   ```
   echo-tree: every program's echo matches both samples
   ```

   The echoes, and the C and C++ programs, are left in
   `target/debug/echo-examples/echo-tree/`, at the top of the checkout:
   `echo-tree-c` is the C program built as C, `echo-tree-c-as-c++` the same
   source built as C++, and `echo-tree-c++` the C++ program.

3. To run one version on one file yourself, from the top of the checkout:

   ```
   cargo run -q -p echo-tree -- examples/echo-common/samples/echo-sample.xtcs
   PYTHONPATH=python:examples/echo-common/python python3 examples/echo-tree/python/main.py examples/echo-common/samples/echo-sample.ytcs
   target/debug/echo-examples/echo-tree/echo-tree-c++ examples/echo-common/samples/echo-sample.xtcs
   ```

   (The C and C++ programs are there once `make` has built them.)

   Each prints the echo on its standard output and exits with status 0 when
   it matches; `echo $?` shows the status. A file put out of the echo's
   layout is reported as echo-callbacks' README shows.

`cargo test -p echo-tree` does all of this too, building the C and C++
programs where gcc and g++ are installed, and checks that each version
reports a sample put out of order.

## How it works

Each language reads the file, in either spelling, into a tree with one
call:

| Language | The call | The tree it gives |
|---|---|---|
| Rust | `tcsprotocol::graph::handler::parse` | `GraphFile` |
| C | `tcs_config_parse`, freed by `tcs_config_free` | `tcs_config` |
| C++ | `tcs::config::read` | `tcs::config::File` |
| Python | `tcsprotocol.handler.parse` | `tree.File` |

Table: How each language reads a file into a tree

The walk then echoes each section from the top down, each type's nodes,
and each node's attributes, lists and links, with the same code
echo-callbacks uses for each part, in `../echo-common/`.

The C tree is the library's, and every string and array in it is good
until `tcs_config_free`; each array is a pointer and a count. The C++ tree
is the same tree copied into `std::string`, `std::vector` and
`std::optional`, which free themselves; a file that cannot be read is
thrown as `tcs::config::Refused`, saying why and where. The C++ section of
`tcsmoc-c.h` is there from C++17 on.

The Rust tree differs from the others in two ways the walk has to undo:

| What the Rust tree holds | What the walk does |
|---|---|
| A node's lists among its attributes, each list's entries joined into one value: `send` as `all_new, interval`. | Takes the attributes tcsprotocol lists, `LISTED` and the record lists, apart again. |
| For a computation that names its inputs, such as this consolidator, an `inputs` attribute made of its `world-in` names. | Leaves `inputs` out: a file may not write it, so the tree's is always made, and the file gave the names as `world-in`. |

Table: What the Rust tree adds, and what the walk does about it

The C, C++ and Python trees keep a node's lists apart, and add no
`inputs`: they hold what the file says, and nothing made from it.

## What the echo can and cannot reproduce

As for echo-callbacks: the tree keeps what a file says, not how it is laid
out, so the echo writes one fixed layout, which the comment at the top of
`../echo-common/echo.rs` gives, and the samples are written in it. Comments
are taken out of a file before it is compared with its echo.

## Files

| File | What it is |
|---|---|
| `src/main.rs` | The Rust program: the walk over a `GraphFile`. |
| `c/main.c` | The C program, built as C and as C++: the walk over a `tcs_config`. |
| `c++/main.cpp` | The C++ program: the walk over a `tcs::config::File`. |
| `python/main.py` | The Python program: the walk over a `tree.File`. |
| `tests/echo.rs` | The tests `cargo test` runs. |
| `Makefile` | `make`, `make build`, `make html`, `make clean`; see `../echo-common/echo.mk`. |
| `../echo-common/` | The echo of each part, in each language, and the samples, shared with echo-callbacks. |

Table: echo-tree's files

## When something goes wrong

- **`libtcsmoc-c ... is not built or installed`** from the Python program,
  or **`libtcsmoc_c.a: No such file or directory`** from gcc or g++:
  `make`, or `cargo build -p tcsmoc-c`, builds it.
- **`'optional' in namespace 'std' does not name a template type`**, or
  **`'config' is not a member of 'tcs'`**, from g++: the C++ program is
  being built as older C++; give `-std=c++17` or later.
- **`first differs from it at line N of the file`** on a file of your
  own: the file is read, and is not in the echo's layout. Its echo, on
  standard output, is the same configuration in that layout.
- **`YAML error: ...`** or **`XML error: ...`**: the reader refused the file,
  saying where and why, as tcs-verify would.

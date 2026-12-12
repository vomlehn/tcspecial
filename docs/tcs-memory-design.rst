=================
tcs-memory Design
=================

.. contents:: Contents
   :depth: 2
   :local:

How tcs-memory, which holds what tcspecial maps to committed baselines,
works and why.

tcspecial locks everything it maps into RAM (see "Locking memory" in `the
tcspecial manual <tcspecial.html>`__), so what it maps is what a vehicle
must have room for, and its limit on locked memory is set from it. Memory
tcspecial grows by, a release at a time, is memory a vehicle sized for an
earlier release has not got, and it is found when that vehicle refuses to
start. tcs-memory finds it on the desk instead, the day it is made: it
measures what tcspecial maps running a configuration, part by part and node
by node, and says what has grown past the figures last accepted for that
configuration, target and build.

What is measured is tcspecial's own answer to QUERY_THREADS (see "Where
the memory is" in the tcspecial manual), put together by
``tcsmoc::memory::Breakdown`` as every ground program puts it together. The
program is the crate **tcs-memory**: a library, ``measure``, ``baseline``
and ``compare``, and a command line that only calls it.

Requirement
    A baseline is one measurement written down: what is mapped in all, each
    part (``code``, ``libraries``, ``main-stack``, ``thread-stacks``,
    ``heap-in-use``, ``heap-free``, ``large-blocks``, ``other``), what each
    node built, keyed by its thread's name (``node NAME``; a device's link
    to the ground has no thread, and what it built is the main thread's,
    counted in ``heap-in-use``), the deepest node thread and the node
    threads' stack, every figure in bytes. It is a YAML file,
    ``baselines/memory/EXAMPLE/TARGET/BUILD.yaml``: EXAMPLE the
    configuration's file name without its extension, TARGET the target
    triple, BUILD the profile, then tcspecial's features where they are not
    the default, then ``flags-`` and a digest of the compiler flags where
    there are any. One file for each, so that accepting one measurement
    changes one file, and the file's git history is the history of what
    that tcspecial maps. The compiler's version is written in the file but
    is not in its name: a new compiler is the same build made bigger or
    smaller, which is what a baseline is there to show, and a check whose
    baseline was measured with another compiler says so.

Requirement
    Baselines are kept for release builds only. A debug build maps several
    times the code, varies with what is being debugged, and never flies.
    ``check`` in a debug build says so and passes; ``review`` and
    ``accept`` refuse.

Requirement
    A figure has grown when it is more than its baseline's by more than its
    tolerance: 2% of the baseline's figure, or 32 KiB, whichever is more.
    Two runs of one build move a figure by a few KiB, a heap figure with
    when a thread happened to run; 32 KiB is well above that and well below
    anything worth sizing a vehicle for. A node the baseline has not got is
    held to nought, and so is one the measurement has not got, so a node
    that appears big is growth.

Requirement
    Growth is a warning, never a failure: growth may be meant, and is
    accepted by measuring again and committing the result. The warning
    names the baseline's file, each figure grown, by how much and by how
    much it was allowed, and what to do: find the growth, from the part
    and the node and the commits since the baseline's; or accept it, with
    the exact command, which prints the git commands that commit and push
    the new baseline; and to run a vehicle with what it maps now, the
    ``LimitMEMLOCK`` that holds it with the tolerance as contingency, in
    whole MiB, and the ``thread_stack`` twice the deepest node thread. A
    figure that has only shrunk is a note, so that the smaller figure is
    accepted and later builds held to it.

Requirement
    A baseline holds nobody's build to it until it is pushed, so
    ``accept`` ends by printing the ``git add``, ``git commit`` and ``git
    push`` that do it, each file named. tcs-memory runs none of them: what
    goes into a commit is the developer's.

Requirement
    tcs-memory measures a configuration on the desk by starting the
    tcspecial beside it with ``--no-memlock`` -- what is mapped is the same
    locked or not, and a desk's limit is often smaller -- making the
    telemetry log's directory the configuration names, as running an
    example by hand does, listening for beacons, answering the first with a
    CONNECT, and asking QUERY_THREADS once the station is matched. Each
    step waits on tcspecial -- a beacon, an answer -- never on a clock,
    and the whole is given up after 30 seconds with what tcspecial said.
    tcspecial is stopped however the measurement ends.

Requirement
    A configuration that answers to Yamcs sends its beacons in CCSDS Space
    Packets, which a tcsmoc station cannot read, and is refused at once,
    saying to measure it through Yamcs. A vehicle is measured the same way:
    the memusage example's ``--save DIR`` writes each tcspecial's answer to
    ``DIR/INSTANCE.json``, and ``--answer FILE`` measures from it, with
    ``--target`` and ``--rustflags`` saying what the vehicle's build was.
    The baselines of a vehicle's build are filed under its own target, so
    a desk and a flight computer are never held to each other.

Requirement
    ``make memory-check``, part of ``make check``, builds the release
    tcspecial and tcs-memory and checks ``MEMORY_CONFIGURATIONS``: the
    examples a tcsmoc station can match, with no device tcs-sim must make,
    since tcs-sim needs a display. ``make memory-baseline`` accepts them.
    ``make memory-check-yamcs`` and ``make memory-baseline-yamcs`` do the
    same through Yamcs for ``MEMORY_YAMCS``, and are not part of ``make
    check``, which starts no Yamcs.

    **Built** (2026-12-06): the crate, the Makefile's targets, memusage's
    ``--save``, and baselines for the ping and memusage examples on
    x86_64-unknown-linux-gnu. Not yet: examples with devices, which wait
    for tcs-sim to run without a window, and a tcsmoc station that reads
    CCSDS-framed beacons, which would let the Yamcs examples be measured
    directly.

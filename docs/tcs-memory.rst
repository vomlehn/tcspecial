=================
tcs-memory Manual
=================

.. contents:: Contents
   :depth: 2
   :local:

tcs-memory measures what tcspecial maps running a configuration, and holds
it to the baseline committed for that configuration, target and build. It
warns when tcspecial has grown, says where, and says what to do. See `the
tcs-memory design <tcs-memory-design.html>`__ for why it works as it does.

Why it matters
==============

tcspecial locks everything it maps into RAM, so a vehicle's limit on locked
memory must hold all of it (see "Locking memory" in `the tcspecial manual
<tcspecial.html>`__). A tcspecial that grows by half a MiB between releases
can't lock its memory on a vehicle sized for the old one, and runs
unlocked, which every beacon then reports. tcs-memory finds that on
the desk, in the commit that made it.

Checking a build
================

1. From the top of the tree, run:

   .. code-block:: sh

      make memory-check

   This builds the release tcspecial and tcs-memory, runs each
   configuration in ``MEMORY_CONFIGURATIONS`` (the ping example), asks it
   what it maps and stops it. It takes a few seconds per configuration.
   ``make check`` runs it too.

2. Where nothing has grown, it prints nothing more than the commands it
   ran. Where something has, it prints a warning like this one:

   .. code-block:: text

      warning: tcspecial running examples/ping/ping.ytcs (release, x86_64-unknown-linux-gnu) maps more than its baseline, baselines/memory/ping/x86_64-unknown-linux-gnu/release.yaml:
        mapped                         7688 KiB ->   7984 KiB  (+296 KiB; allowed 153 KiB)
        heap-in-use                     487 KiB ->    783 KiB  (+296 KiB; allowed 32 KiB)
        built node gateway              138 KiB ->    434 KiB  (+296 KiB; allowed 32 KiB)
      What to do:
      1. If the growth is not meant, find it: ...
      2. If it is meant, accept it: `tcs-memory accept examples/ping/ping.ytcs` ...
      3. To run a vehicle with what this tcspecial maps now, ... LimitMEMLOCK=8M.
      4. Its deepest node thread has used 6 KiB of 64 KiB: thread_stack: "32768" ...

   A figure is told of only when it has grown by more than 2% of its
   baseline, or 32 KiB, whichever is more. Two runs of one build differ by
   a few KiB, so a warning is a real change.

3. ``make check`` goes on after a warning: growth may be meant. Decide
   which it is.

When the growth is not meant
----------------------------

The lines say which part grew. ``heap-in-use`` with a ``built`` line is a
node that now allocates more as it is built: look at what changed in that
node type. ``code`` is the program grown: a new dependency, or more
inlined. ``thread-stacks`` is a stack made bigger. To see what changed
since the baseline was accepted:

.. code-block:: sh

   git log --oneline -- baselines/memory/ping/x86_64-unknown-linux-gnu/release.yaml
   git log --oneline <that commit>..HEAD

Fix the growth, run ``make memory-check`` again, and expect no warning.

When the growth is meant
------------------------

1. Look at every figure beside its baseline first:

   .. code-block:: sh

      target/release/tcs-memory review examples/ping/ping.ytcs

   Each line gives the baseline, the figure now and the change; a ``*``
   marks one past its tolerance.

2. Accept the new figures:

   .. code-block:: sh

      make memory-baseline

   It writes the baseline files and prints the commands to commit and push
   them, naming each file:

   .. code-block:: text

      wrote baselines/memory/ping/x86_64-unknown-linux-gnu/release.yaml
      A baseline holds a build to it only once it is pushed. Commit and push them:
        git add -- baselines/memory/ping/x86_64-unknown-linux-gnu/release.yaml
        git commit -m "Accept tcspecial's memory baselines" -- baselines/memory/ping/x86_64-unknown-linux-gnu/release.yaml
        git push

3. Run them. A baseline left uncommitted, or committed and not pushed,
   holds nobody else's build to it.

4. Check: ``make memory-check`` now prints no warning.

Running a vehicle with what it maps now
---------------------------------------

The warning's third step gives the ``LimitMEMLOCK`` for the vehicle's
tcspecial unit: what it maps now, with the 2%-or-32-KiB tolerance as a
contingency, rounded up to whole MiB. Set that in the unit's ``[Service]``
section on the vehicle. The fourth gives a ``thread_stack`` from the
deepest node thread: twice it, which is what the default leaves, and never
less than 32768, the least a configuration may give.

Configurations that answer to Yamcs
===================================

A configuration whose gateway is ``yamcs`` sends its beacons in CCSDS
packets, which tcs-memory cannot read; it says so and stops. Measure it
through Yamcs instead:

.. code-block:: sh

   make memory-check-yamcs      # the configurations in MEMORY_YAMCS
   make memory-baseline-yamcs   # accept them

Each runs the memusage example once on each configuration (Yamcs is fetched
the first time, as the Yamcs examples fetch it), which saves the answer to
``/tmp/tcs-memory/INSTANCE.json``, and holds it to the baseline. Neither is
part of ``make check``.

Measuring a vehicle
===================

A flight computer runs another target and is measured through its own
Yamcs:

1. Run memusage against the vehicle's Yamcs with ``--save``, as the
   memusage example describes, so that each answer is written to
   ``DIR/INSTANCE.json``.

2. Hold it to the vehicle's baseline, saying what its build was:

   .. code-block:: sh

      target/release/tcs-memory check --answer DIR/lander_a.json \
          --target aarch64-unknown-linux-gnu examples/lander-a/lander-a.ytcs

   Give ``--rustflags`` too where the flight build used any.

3. The first time, there is no baseline; ``accept`` with the same arguments
   writes one under the vehicle's target, which a desk's never mixes with.

The command line
================

.. code-block:: text

   tcs-memory check  [OPTION]... CONFIGURATION...
   tcs-memory review [OPTION]... CONFIGURATION...
   tcs-memory accept [OPTION]... CONFIGURATION...

``check``
    Warns of every figure grown past its baseline, with what to do; notes a
    configuration with no baseline, and one that has only shrunk.

``review``
    Shows every figure beside its baseline's. Writes nothing.

``accept``
    Writes the measurements as the baselines and prints the git commands
    that commit and push them.

``--baselines DIR``
    Where the baselines are; ``baselines/memory`` by default, from the
    directory it is run in.

``--tcspecial PATH``
    The tcspecial to run; by default the one beside tcs-memory, which is
    the one built with it.

``--features LIST``
    The features tcspecial was built with, separated by commas, when they
    are not its default; they name the baseline.

``--answer FILE``, ``--target TRIPLE``, ``--rustflags FLAGS``
    Measure from an answer saved through Yamcs, run nothing; see above.

Exit status: 0 nothing grew, or there was no baseline; 1 ``check`` found
growth; 2 the command line was wrong, or something could not be measured,
read or written.

What goes wrong
===============

``tcspecial was not matched with in 30 s``
    tcspecial started but no beacon reached tcs-memory, or the CONNECT went
    unanswered. Another program -- tcs-moc, a run of the example -- may hold
    the beacon port: look with ``ss -lunp``.

``tcspecial stopped ... before it answered; it said: ...``
    tcspecial refused to start. What it said follows; it is what running
    ``target/release/tcspecial CONFIGURATION --no-memlock`` by hand says.

``this is a debug build``
    tcs-memory was built without ``--release``. Baselines are for release
    builds; use the Makefile's targets, which build release.

``has no baseline``
    Nothing has been accepted for this configuration, target and build.
    Check the figures with ``review`` and accept them.

=======================
TCSpecial Documentation
=======================

TCSpecial's documents, which its site gives at ``docs/``. Each page here is
made from the ``.rst`` file of its name beside it; this one is made from
``README.rst``.

Start here
==========

- `Getting Started <getting-started.html>`__: from nothing to a vehicle
  flying on your desk, in about fifteen minutes.
- `TCS Design and Documentation <manual.html>`__: what TCSpecial is, the
  programs that make up the TCS software, and which document covers
  what. The rest of the TCS projects' documents are linked from it.

The manuals
===========

How to use each program.

- `tcspecial <tcspecial.html>`__: the flight software, and the reference
  for every node type, every attribute of a configuration and each
  example.
- `tcs-cfge <tcs-cfge.html>`__: the configuration editor.
- `tcs-moc <tcs-moc.html>`__: the simulated operations center.
- `tcs-sim <tcs-sim.html>`__: the device simulator.
- `tcs-verify <tcs-verify.html>`__: the configuration checker.
- `tcs-conflict <tcs-conflict.html>`__: whether two configurations can be
  run at once.
- `tcs-memory <tcs-memory.html>`__: what tcspecial maps, held to committed
  baselines.

The designs
===========

How each program works inside, and why: `TCSpecial Design
<design.html>`__ says what each covers.

- `tcspecial <tcspecial-design.html>`__
- `tcs-cfge <tcs-cfge-design.html>`__
- `tcs-moc <tcs-moc-design.html>`__
- `tcs-sim <tcs-sim-design.html>`__
- `tcs-verify <tcs-verify-design.html>`__
- `tcs-conflict <tcs-conflict-design.html>`__
- `tcs-memory <tcs-memory-design.html>`__
- `The lander example <lander-design.html>`__

Guides
======

- `Building a Vehicle <building-a-vehicle.html>`__: from the examples to a
  whole vehicle, a stage at a time.
- `From the Desk to Flight <desk-to-flight.html>`__: what changes when a
  configuration run against tcs-sim is flown.
- `Writing Node Types <node-types.html>`__: adding a kind of node.
- `Third-Party Integration <third-party.html>`__: the libraries the TCS
  projects use, and how each is brought in.
- `Parts to Simulate <simulated-parts.html>`__: the real sensors and
  actuators tcs-sim could simulate next, for cubesats and small undersea
  vehicles, each the part its field uses. Work in progress.

Elsewhere
=========

- `The examples <../examples/index.html>`__: working configurations, each
  with its printed configuration.
- `tcsmoc <../tcsmoc/index.html>`__, `tcsmoc-c <../tcsmoc-c/index.html>`__
  and `tcsprotocol <../tcsprotocol/index.html>`__: the libraries a ground
  station is built on.
- `The TCS test container <../container/index.html>`__.
- `TCSpecial's top page <../index.html>`__.

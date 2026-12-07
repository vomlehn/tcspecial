================
TCSpecial Design
================

.. contents:: Table of Contents
   :depth: 4
   :local:

How TCSpecial works inside, and why. Each of its programs has a design
document of its own, as it has a manual of its own.

Philosophy
==========

TCSpecial, like the rest of TCS, is developed primarily with and for Rust.
Its executables are all Rust executables. Its libraries for C, C++ and
Python have the full functionality of its Rust libraries, because they are
simply front ends to them: each language gets what the Rust library does,
with nothing of its own to write, test or keep in step. C and C++ share one
such library, libtcsmoc-c; Python's is the extension module
``tcsprotocol._rust``, which the ``tcsmoc-python`` crate builds. What the
Python keeps of its own is the shape a Python program is handed things in,
its sockets and loops, and tcs-ui's Tk panel, whose colours and their rule
are ``tcsmoc::beacon``'s.

Operational code
================

`The tcspecial design <tcspecial-design.html>`__
    The flight software, and what the programs share: the terminology, the
    node architecture and typed links, gateways and what the vehicle answers
    to, compute elements and app nodes, how a graph runs, what is checked
    before anything runs, the interface and the link, fault resiliency and
    restarts, devices and their link terms, platforms and porting, testing
    with simulated devices, and the requirements.

Software tools
==============

`The tcs-cfge design <tcs-cfge-design.html>`__
    The editor: how it draws, reads and writes a configuration, its
    descriptions of the node types, its undo history, autosave and
    recovery.

`The tcs-verify design <tcs-verify-design.html>`__
    The configuration checker.

`The tcs-conflict design <tcs-conflict-design.html>`__
    The check that two configurations can be run at once.

Verification tools
==================

`The tcs-sim design <tcs-sim-design.html>`__
    The device simulator: its configuration files, the physical model,
    fault injection, and the program.

`The tcs-moc design <tcs-moc-design.html>`__
    The simulated operations center: its window, what it reads, and where
    the addresses it talks to come from.

`The tcs-memory design <tcs-memory-design.html>`__
    What tcspecial maps, measured and held to committed baselines: what a
    baseline is and is named by, the tolerance, the warning and its
    advice, and measuring through Yamcs and on a vehicle.

Examples
========

`The lander example design <lander-design.html>`__
    A lunar landing in two dimensions, flown by hand with a joystick in
    tcs-sim or by its autopilot, its two axes flown by two tcspecials, and
    shown again on the ground through Yamcs, a Moon-to-Earth light time
    late: what it is, and the stages it was made in.

How to use each program is in its manual, and the categories of TCS
software are said in `TCS Design and Documentation <manual.html>`__,
which lists these, the manuals and the other TCS projects' documents.

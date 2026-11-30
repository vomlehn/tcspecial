"""Waiting for the simulator before tcspecial is started.

:func:`wait` waits until the simulator is ready for this run, raising
:class:`NotReady` with what it last heard where it is not:
``tcsmoc/src/simulator.rs``'s ``wait``, called through
``tcsprotocol._rust``. The messages are ``tcsprotocol/ready.py``'s.
"""

from tcsprotocol import _rust

#: What waiting came to, where it was not a simulator ready for this run:
#: an exception whose :attr:`kind` is one of ``silent``, ``starting``,
#: ``failed``, ``differs`` and ``socket``, each a different fault with a
#: different remedy.
NotReady = _rust.simulation.NotReady
NotReady.kind = property(lambda refused: refused.args[1])
NotReady.__str__ = lambda refused: str(refused.args[0])


def wait(at, ours, patience):
    """Wait up to ``patience`` seconds for the simulator at ``at`` to be ready
    for the run ``ours`` describes.

    Args:
        at:       The simulator's (host, port) pair.
        ours:     The :class:`tcsprotocol.ready.SetUpFor` of this run.
        patience: How long to wait, in seconds.

    Raises:
        NotReady: Nothing answered (``silent``), it was still making its
                  simulated devices (``starting``), it is set up for another
                  run (``differs``), it could not simulate a device
                  (``failed``), or the socket to ask it could not be made
                  (``socket``).
    """
    _rust.simulation.wait((str(at[0]), int(at[1])),
                          bytes(ours.configuration), bytes(ours.simulator),
                          ours.mode, float(patience))

"""Simulation done by the ground, allowed only in a run that simulates.

What a MOC program does to stand for something that is not there -- a delay
on the link as long as the light time to the Moon, say -- asks :func:`allow`
first, and is refused under ``simulate: none``, the flight setting, as the
vehicle refuses its own test code: ``tcsmoc/src/simulation.rs``'s rule,
called through ``tcsprotocol._rust``.
"""

from tcsprotocol import _rust


def allow(feature, mode, sim):
    """Allows a simulation feature of the ground's in a run, or refuses it.

    Args:
        feature: What the feature is, as the program's user asked for it:
                 ``"--delay=1.3"``, say.
        mode:    The run's simulation mode.
        sim:     The simulator file that states it, or ``None`` where the
                 run has none.

    Raises:
        ValueError: Under the flight setting, saying what was asked, what
                    the run is, and what to change.
    """
    _rust.simulation.allow(feature, mode, None if sim is None else str(sim))

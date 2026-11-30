"""The simulation mode: a run's, as its simulator file states it.

The mode is stated in the run's simulator file, as ``simulate`` in its
``tcspecial`` section -- ``none``, ``some`` or ``all`` -- and never on a
command line: :func:`run_for` finds the file as every program of the run
finds it, and :func:`mode_of` reads it. A run with no simulator file, or one
that states no mode, is ``none``, the flight setting. Finding the file and
reading it are ``tcsprotocol/src/simulate.rs``'s, called through
``tcsprotocol._rust``.
"""

import os

from . import _rust

_simulation = _rust.simulation

#: The modes, in the words the simulator file takes.
MODES = tuple(_simulation.MODES)

#: The flight setting.
FLIGHT = _simulation.FLIGHT

#: The environment variable naming the run's simulator file, looked at
#: before the file beside the configuration.
SIM_PATH_VAR = _simulation.SIM_PATH_VAR


def sim_path_beside(config):
    """The simulator file beside a configuration and named for it:
    ``config::sim_path_beside``.

    Args:
        config: The configuration's path.

    Returns:
        The file's path as a string, or ``None`` where there is none.
    """
    return _simulation.sim_path_beside(str(config))


def mode_of(sim):
    """Reads the mode a simulator file states: ``simulate::mode_of``.

    Args:
        sim: The simulator file's path.

    Returns:
        ``"none"``, ``"some"`` or ``"all"``: ``"none"`` where it states
        none.

    Raises:
        ValueError: The file cannot be read, so the run's mode cannot be
                    known.
    """
    return _simulation.mode_of(str(sim))


def run_for(config, environ=None):
    """Finds a run's simulator file and reads its mode: the file
    :data:`SIM_PATH_VAR` names, and otherwise the one beside the
    configuration, as ``simulate::run_for`` finds it.

    Args:
        config:  The configuration's path.
        environ: The environment to look in, or ``None`` for this
                 program's.

    Returns:
        ``(mode, sim)``: the mode, and the file's path, or ``None`` where
        there is no file and the mode is ``"none"``.

    Raises:
        ValueError: As :func:`mode_of` raises it.
    """
    environ = os.environ if environ is None else environ
    sim = environ.get(SIM_PATH_VAR) or sim_path_beside(config)
    if not sim:
        return FLIGHT, None
    return mode_of(sim), str(sim)


def stated(mode):
    """How a mode is stated, for a message saying what to state.

    Args:
        mode: The mode.

    Returns:
        The words, as ``simulate: all``.
    """
    return _simulation.stated(mode)

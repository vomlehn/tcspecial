"""Whether the simulator is ready: the messages on tcs-sim's readiness socket.

A harness sends a request carrying a sequence number to the address the
simulator file states as ``tcs-sim.ready``, and tcs-sim answers with the same
number, its state -- starting, ready or failed -- what it is set up for, and
why it failed where it did. Both messages are ``tcsprotocol/src/ready.rs``'s,
written and read through ``tcsprotocol._rust``.
"""

from dataclasses import dataclass

from . import _rust

_simulation = _rust.simulation

#: The length of a request.
REQUEST_BYTES = _simulation.REQUEST_BYTES
#: The length of an answer.
ANSWER_BYTES = _simulation.ANSWER_BYTES
#: The states an answer says.
STATES = ("starting", "ready", "failed")


def request(sequence):
    """A request, as a harness sends it.

    Args:
        sequence: Its sequence number.

    Returns:
        The datagram.
    """
    return _simulation.request(sequence)


def read_request(data):
    """The sequence number of a request, for a test that stands in for
    tcs-sim.

    Args:
        data: The datagram.

    Returns:
        Its sequence number, or ``None`` where it is not a request.
    """
    return _simulation.read_request(bytes(data))


@dataclass(frozen=True)
class SetUpFor:
    """What a simulator is set up for: the digests of the configuration and
    the simulator file, and the mode."""

    configuration: bytes
    simulator: bytes
    mode: str

    def differences(self, theirs):
        """How a simulator set up for ``theirs`` differs from this run.

        Args:
            theirs: What the simulator is set up for.

        Returns:
            Each difference, with what each side has, in the Rust's words.
        """
        return _simulation.differences(
            (bytes(self.configuration), bytes(self.simulator), self.mode),
            (bytes(theirs.configuration), bytes(theirs.simulator),
             theirs.mode))


@dataclass(frozen=True)
class Answer:
    """What tcs-sim answers."""

    sequence: int
    #: ``starting``, ``ready`` or ``failed``.
    state: str
    set_up_for: SetUpFor
    #: Why it failed, or nothing.
    reason: str = ""


def encode_answer(answer):
    """An answer, as tcs-sim sends it: for a test that stands in for it.

    Args:
        answer: The :class:`Answer`.

    Returns:
        The datagram.
    """
    set_up = answer.set_up_for
    return _simulation.answer(answer.sequence, answer.state,
                              bytes(set_up.configuration),
                              bytes(set_up.simulator), set_up.mode,
                              answer.reason)


def decode_answer(data):
    """What an answer says.

    Args:
        data: The datagram.

    Returns:
        The :class:`Answer`, or ``None`` where it is not one.
    """
    read = _simulation.read_answer(bytes(data))
    if read is None:
        return None
    sequence, state, (configuration, simulator, mode), reason = read
    return Answer(sequence, state, SetUpFor(configuration, simulator, mode),
                  reason)

"""What crosses a cFS software bus: a cFS packet around a tcspecial packet.

The layouts are ``tcsprotocol/src/cfs.rs``'s, called through
``tcsprotocol._rust``: a command written and a telemetry packet read, for a
ground station, and a command read and a telemetry packet written, for a test
that stands in for the bus. See "What crosses the bus" in
``docs/tcspecial-design.rst``. The layouts are cFE's, in a build with
``MISSION_INCLUDE_CCSDSEXT_HEADER``, and its message IDs its version 2 mapping;
every number is most significant byte first::

    command    primary 6 | extended 4 | function code 1, checksum 1 |
               spare 4 | the tcspecial command
    telemetry  primary 6 | extended 4 | time 6 (seconds 4, 1/65536ths 2) |
               the answer, the beacon or the datum
"""

from dataclasses import dataclass

from . import _rust

_cfs = _rust.cfs

#: What comes before a command's data.
COMMAND_HEADER_BYTES = _cfs.COMMAND_HEADER_BYTES

#: What comes before a telemetry packet's data.
TELEMETRY_HEADER_BYTES = _cfs.TELEMETRY_HEADER_BYTES

#: The bit of a message ID that says it is a command's.
COMMAND_BIT = _cfs.COMMAND_BIT


def is_command(msgid):
    """Whether the version 2 mapping reads a message ID as a command's.

    Args:
        msgid: The message ID.

    Returns:
        ``True`` where its command bit is set.
    """
    return _cfs.is_command(msgid)


def write_command(msgid, sequence, spacecraft_id, function_code, data):
    """A command, its checksum made last over the rest.

    Args:
        msgid:         Its message ID.
        sequence:      Its sequence count, of which 14 bits are carried.
        spacecraft_id: The spacecraft it is on.
        function_code: Its function code, below 128: the tcspecial
                       command's code, which is its first byte.
        data:          What follows the headers.

    Returns:
        The packet.

    Raises:
        ValueError: It is longer than a CCSDS length counts.
    """
    return _cfs.write_command(msgid, sequence & 0xFFFF, spacecraft_id,
                              function_code & 0xFF, bytes(data))


@dataclass(frozen=True)
class CommandFrame:
    """A command read off the bus."""

    msgid: int
    function_code: int
    #: What follows the headers.
    data: bytes


def read_command(packet):
    """Reads a command, for a test that stands in for the bus.

    Args:
        packet: The whole packet.

    Returns:
        The :class:`CommandFrame`.

    Raises:
        ValueError: What is wrong with it, in ``cfs.rs``'s words.
    """
    return CommandFrame(*_cfs.read_command(bytes(packet)))


@dataclass(frozen=True)
class TelemetryFrame:
    """A telemetry packet read off the bus."""

    msgid: int
    #: Its time, as cFE's six bytes.
    time: bytes
    #: What follows the headers.
    data: bytes


def write_telemetry(msgid, sequence, spacecraft_id, time, data):
    """A telemetry packet, for a test that stands in for the bus.

    Args:
        msgid:         Its message ID.
        sequence:      Its sequence count, of which 14 bits are carried.
        spacecraft_id: The spacecraft it is from.
        time:          Its time, as cFE's six bytes.
        data:          What follows the headers.

    Returns:
        The packet.

    Raises:
        ValueError: The time is not six bytes, or the packet is longer than
                    a CCSDS length counts.
    """
    return _cfs.write_telemetry(msgid, sequence & 0xFFFF, spacecraft_id,
                                bytes(time), bytes(data))


def read_telemetry(packet):
    """Reads a telemetry packet, refusing what is not one whole cFS
    telemetry packet with a secondary header.

    Args:
        packet: The whole packet, as SBN carried it.

    Returns:
        The :class:`TelemetryFrame`.

    Raises:
        ValueError: What is wrong with it, in ``cfs.rs``'s words.
    """
    return TelemetryFrame(*_cfs.read_telemetry(bytes(packet)))

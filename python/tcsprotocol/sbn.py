"""SBN, the Software Bus Network, as a ground station speaks it: one peer of
a cFS software bus, over SBN's UDP protocol module.

What SBN says on the wire is ``tcsprotocol/src/sbn.rs``'s, called through
``tcsprotocol._rust``; this module is only the shape Python is handed it in.
See "What SBN is, on the wire" in ``docs/tcspecial-design.rst``, which says
what in it was checked against SBN v7.0.1 and how.

A datagram is thirteen bytes of header and then the message, every number
most significant byte first::

    length 4 | type 1 | processor ID 4 | spacecraft ID 4 | the message

and a subscription, or an unsubscription, is::

    ident 48 | count 2 | count x (message ID 4 | priority 1 | reliability 1)
"""

from dataclasses import dataclass

from . import _rust

_sbn = _rust.sbn

#: The length of a datagram's header.
HEADER_BYTES = _sbn.HEADER_BYTES
#: The length of ``SBN_IDENT``.
IDENT_BYTES = _sbn.IDENT_BYTES
#: A subscription: the message IDs the sender wants.
SUBSCRIBE = _sbn.SUBSCRIBE
#: An unsubscription: message IDs it no longer wants.
UNSUBSCRIBE = _sbn.UNSUBSCRIBE
#: An application's message: a cFS packet, carried whole.
APPLICATION = _sbn.APPLICATION
#: SBN's protocol version, one byte.
PROTOCOL = _sbn.PROTOCOL
#: The UDP module's heartbeat, which carries nothing.
HEARTBEAT = _sbn.HEARTBEAT
#: Its announcement, which carries nothing.
ANNOUNCE = _sbn.ANNOUNCE
#: Its disconnect, which carries nothing.
DISCONNECT = _sbn.DISCONNECT
#: How long a peer may go without sending before it sends a heartbeat, in
#: seconds.
HEARTBEAT_AFTER = _sbn.HEARTBEAT_AFTER
#: How long a peer may be silent before it is disconnected, in seconds.
SILENCE = _sbn.SILENCE
#: How often a peer not yet connected is announced to, in seconds.
ANNOUNCE_EVERY = _sbn.ANNOUNCE_EVERY
#: A subscription opened with another ident: the far end was built from
#: another SBN. A :class:`ValueError`, whose :attr:`carried` is the 48 bytes
#: it opened with.
IdentRefused = _sbn.IdentRefused
IdentRefused.carried = property(lambda refused: refused.args[1])


@dataclass(frozen=True)
class Release:
    """An SBN release this library speaks, and its ``SBN_PROTO_VER``."""

    name: str
    protocol_version: int


#: Every release spoken: the release decides the layout of every message.
RELEASES = tuple(Release(*release) for release in _sbn.RELEASES)


def release_of(said):
    """Reads ``sbn.release``.

    Args:
        said: The release, as the file wrote it.

    Returns:
        The :class:`Release`.

    Raises:
        ValueError: It is not a release spoken here, naming the ones that
                    are.
    """
    return Release(*_sbn.release_of(said))


@dataclass(frozen=True)
class Header:
    """A datagram's header: its message type and who sent it."""

    kind: int
    processor_id: int
    spacecraft_id: int

    def write(self, message):
        """This header and then ``message``, as one datagram.

        Args:
            message: What follows the header.

        Returns:
            The datagram, as bytes.
        """
        return _sbn.write(self.kind, self.processor_id, self.spacecraft_id,
                          bytes(message))

    @staticmethod
    def read(datagram):
        """Reads a datagram's header, refusing one whose length is not what
        follows it.

        Args:
            datagram: The whole datagram.

        Returns:
            A pair: the :class:`Header`, and the message after it.

        Raises:
            ValueError: It is shorter than a header, or its length is not
                        what follows it.
        """
        header, message = _sbn.read(bytes(datagram))
        return Header(*header), message


def ident_of(said):
    """``SBN_IDENT`` from the hash ``sbn.ident`` states: git's ``$Id$`` of
    SBN's ``sbn_types.h``, with the C string's terminating nought.

    Args:
        said: ``sbn.ident``, as the file wrote it.

    Returns:
        The 48 bytes.

    Raises:
        ValueError: It is not 40 hexadecimal digits.
    """
    return _sbn.ident_of(said)


def write_subscriptions(ident, msgids):
    """A subscription or unsubscription message, every message ID at
    priority and reliability nought.

    Args:
        ident:  The far end's ``SBN_IDENT``, 48 bytes.
        msgids: The message IDs.

    Returns:
        The message.

    Raises:
        ValueError: There are more message IDs than a count of two bytes
                    holds.
    """
    return _sbn.write_subscriptions(bytes(ident), list(msgids))


def read_subscriptions(message, ident):
    """Reads a subscription or unsubscription message, checking its ident.

    Args:
        message: The message, after the datagram's header.
        ident:   The ident it must open with.

    Returns:
        Its message IDs, in the order it lists them; one wider than sixteen
        bits as ``None``, which matches nothing.

    Raises:
        IdentRefused: It opens with another ident.
        ValueError:   It is not laid out as a subscription is.
    """
    return _sbn.read_subscriptions(bytes(message), bytes(ident))


def ground_processor_id(processor_id, peer_processor_id):
    """The processor ID a ground station joins the simulated cFS end as:
    one more than the larger of the vehicle's and the far end's.

    Only the simulated cFS end takes a ground station as a peer: SBN on a
    real cFS sends no peer what another published.

    Args:
        processor_id:      ``sbn.processor_id``, the vehicle's.
        peer_processor_id: ``sbn.peer_processor_id``, the far end's.

    Returns:
        The ground station's processor ID, which is neither.
    """
    return _sbn.ground_processor_id(processor_id, peer_processor_id)

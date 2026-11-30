"""The count a string or bytes is sent the ground after:
``tcsprotocol::link_type::Count``.

A string or bytes has no width of its own, so tcspecial sends it the ground
after a count of its bytes. Where the ground decodes what it is sent by
XTCE -- under Yamcs -- the count is 32 bits, most significant first, as
``types.xtce`` states it. Everywhere else it is in groups of seven bits,
least significant first, each in a byte whose top bit says another follows
(unsigned LEB128), in as few bytes as hold it: one for a count below 128.
A ground station reading a link's datagrams itself takes the count off
with :func:`uncounted`; one reading through tcsmoc's ``GatewayReceiver``
is given the datum without it. Both are the Rust's, called through
``tcsprotocol._rust``.
"""

from . import _rust

_count = _rust.count

#: The bytes of the count where XTCE encodes it.
XTCE_BYTES = _count.XTCE_BYTES
#: The most bytes a count in groups of seven bits takes, for the largest
#: datum there is: ``tcsprotocol::link_type::MOST_GROUP_BYTES``.
MOST_GROUP_BYTES = _count.MOST_GROUP_BYTES


def counted(data, xtce=False):
    """Writes a string or bytes as it is sent the ground: the count of its
    bytes, and them. For what stands in for the vehicle in a test.

    Args:
        data: The datum.
        xtce: Whether to write the count as XTCE encodes it, rather than in
              groups of seven bits.

    Returns:
        The count and the datum.
    """
    return _count.counted(bytes(data), xtce)


def uncounted(packet, xtce=False):
    """Reads a string or bytes as the ground is sent it.

    Args:
        packet: What arrived.
        xtce:   Whether its count is as XTCE encodes it, rather than in
                groups of seven bits.

    Returns:
        The datum, without its count.

    Raises:
        ValueError: There is no count, it is written in more bytes than it
                    needs, or it does not say how many bytes follow it.
    """
    return _count.uncounted(bytes(packet), xtce)

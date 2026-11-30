"""What a ping and its answer say, which the ground and the vehicle share.

For a ground station written in Python: what a ping must say, and how it
is written and read, is ``tcsprotocol/src/node/vehicle/ping/mod.rs``'s,
called through ``tcsprotocol._rust``, and refused in the same words. This
module is only the shape Python is handed a ping in.

A ping is::

    ping #<count> <sent>

and its answer is the ping with one space and the vehicle's time after it::

    ping #<count> <sent> <answered>

The count is a decimal number from one, which the ground adds one to for each
ping it sends. Each time is the number of seconds since the UNIX epoch,
written with exactly nine digits after the point, so that it says the time to
the nanosecond: ``1760900000.000000001``.

The same layout is stated field by field in the ping node's interface document,
``tcsprotocol/xtce/ping.xtce``, for the ground stations that read XTCE;
``tcsprotocol/ping_packet.py`` is generated from it, and the tests hold it
to the Rust.

Times are whole nanoseconds since the epoch, as ``time.time_ns()`` gives them,
and never floats: a float of seconds holds about a microsecond at today's
epoch, and the format promises nanoseconds.
"""

from dataclasses import dataclass

from . import _rust

_ping = _rust.ping

#: What every ping begins with.
PREFIX = _ping.PREFIX
#: The largest count and the largest whole number of seconds there are.
LARGEST = 2**64 - 1
#: The most bytes a time can take: twenty digits of seconds, the point, and
#: nine digits of nanoseconds.
TIME_BYTES = _ping.TIME_BYTES
#: The largest ping there is: the prefix, the largest count, a space and the
#: largest time.
MESSAGE_BYTES = _ping.MESSAGE_BYTES
#: The largest answer there is: the largest ping, the space, and the largest
#: time the vehicle could add to it.
REPLY_BYTES = _ping.REPLY_BYTES


@dataclass(frozen=True)
class Ping:
    """A ping, as the ground sent it."""

    #: Which ping this is, counting from one.
    count: int
    #: When the ground sent it, in nanoseconds since the UNIX epoch.
    sent: int


@dataclass(frozen=True)
class Pong:
    """An answer to a ping, as the vehicle sent it."""

    #: The ping it answers.
    ping: Ping
    #: When the vehicle had the ping, in nanoseconds since the UNIX epoch.
    answered: int


def now():
    """The time now, in nanoseconds since the UNIX epoch.

    Returns:
        The time now, in nanoseconds since the UNIX epoch.

    Raises:
        ValueError: Only for a clock set before 1970, which is a clock that
                    is wrong and that a ping exists to show.
    """
    return _ping.now()


def time_text(since_epoch):
    """A time as a ping writes it: whole seconds, a point, and nine digits.

    Args:
        since_epoch: The time, in nanoseconds since the UNIX epoch.

    Returns:
        The time, as text.
    """
    return _ping.time_text(since_epoch)


def message(count, sent):
    """The ping numbered ``count``, sent at ``sent``.

    Args:
        count: Which ping this is, from one: nought is refused, as an answer
               numbered nought would be an answer to a ping nobody sent.
        sent:  When it is sent, in nanoseconds since the UNIX epoch.

    Returns:
        The ping, as text.

    Raises:
        ValueError: The count is nought.
    """
    return _ping.message(count, sent)


def read_message(data):
    """What a ping says.

    Args:
        data: The datagram, as bytes.

    Returns:
        The :class:`Ping`: its count and when it was sent.

    Raises:
        ValueError: The datagram is not a ping; the message says why.
    """
    count, sent = _ping.read_message(bytes(data))
    return Ping(count=count, sent=sent)


def reply(data, answered):
    """The answer to this ping, had at ``answered``: the ping, one space, and
    the time.

    The vehicle's half of the exchange, here so that a test can play the
    vehicle with the same rule the vehicle answers by.

    Args:
        data:     The ping, as bytes.
        answered: When the vehicle had it, in nanoseconds since the UNIX
                  epoch.

    Returns:
        The answer, as bytes.

    Raises:
        ValueError: ``data`` is not a ping; the message says why.
    """
    return _ping.reply(bytes(data), answered)


def read_reply(data):
    """What an answer to a ping says.

    Args:
        data: The datagram, as bytes: the ping, a space and the vehicle's
              time.

    Returns:
        The :class:`Pong`: the ping it answers and when the vehicle had it.

    Raises:
        ValueError: The datagram is not an answer to a ping; the message says
                    why.
    """
    (count, sent), answered = _ping.read_reply(bytes(data))
    return Pong(ping=Ping(count=count, sent=sent), answered=answered)

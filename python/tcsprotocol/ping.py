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
the Rust generated from it splits a ping into its fields and puts an answer
back together, for the ground stations that hand them to Yamcs field by field:
see :func:`fields_of`.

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


#: A ping's fields, in order, as the ping node's interface document,
#: ``tcsprotocol/xtce/ping.xtce``, names its arguments.
PING_FIELDS = tuple(_ping.PING_FIELDS)

#: An answer's fields, in order, as the document names its parameters: its
#: prefix and its space are constants, which the code writes itself.
REPLY_FIELDS = tuple(_ping.REPLY_FIELDS)


def fields_of(data):
    """A ping split into its fields, as the document lays them out: for a
    ground station that hands a ping to Yamcs field by field.

    Args:
        data: The ping, as bytes.

    Returns:
        Each field's text, by its name in :data:`PING_FIELDS`.

    Raises:
        ValueError: It is not laid out as the document says.
    """
    return dict(zip(PING_FIELDS, _ping.fields_of(bytes(data))))


def from_fields(fields):
    """A ping put back together from its fields.

    Args:
        fields: Each field's text, by its name in :data:`PING_FIELDS`.

    Returns:
        The ping, as bytes.

    Raises:
        ValueError: The fields do not fit the document.
    """
    return _ping.from_fields(*(str(fields[name]) for name in PING_FIELDS))


def reply_fields_of(data):
    """An answer split into its fields, as the document lays them out.

    Args:
        data: The answer, as bytes.

    Returns:
        Each field's text, by its name in :data:`REPLY_FIELDS`.

    Raises:
        ValueError: It is not laid out as the document says.
    """
    return dict(zip(REPLY_FIELDS, _ping.reply_fields_of(bytes(data))))


def reply_from_fields(fields):
    """An answer put back together from its fields, as Yamcs read them.

    Args:
        fields: Each field's text, by its name in :data:`REPLY_FIELDS`.

    Returns:
        The answer, as bytes.

    Raises:
        ValueError: The fields do not fit the document.
    """
    return _ping.reply_from_fields([str(fields[name])
                                    for name in REPLY_FIELDS])

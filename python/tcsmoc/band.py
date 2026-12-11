"""What a ground station's plot draws behind a thermostat's readings, and the
scale it draws them on: ``tcsmoc/src/band.rs``, called through
``tcsprotocol._rust``, so that a Python station draws by the rules tcs-moc
draws by.

A thermostat holds a reading within ``half_band`` H of its ``setpoint`` S:
its band is drawn white within H of S, pale yellow (high, low) a further H
either side, and pale orange (too high, too low) beyond. A setpoint or half
band the ground sends is drawn from when it was sent, about the new value,
whatever the vehicle made of it: the readings say whether it took. Nothing
is drawn past now.

Times are whole nanoseconds since the UNIX epoch, as :func:`time.time_ns`
gives them.
"""

from tcsprotocol import _rust

_band = _rust.band

#: How many settings a thermostat keeps: the configured one and the changes
#: since, the oldest let go past it.
SETTINGS = _band.SETTINGS


def edges(setpoint, half):
    """A band's edges, from the top down: where too high, high, low and too
    low begin.

    Args:
        setpoint: The setpoint.
        half:     The half band.

    Returns:
        The four edges.
    """
    return _band.edges(float(setpoint), float(half))


def scale(low, high, steps):
    """A panel's scale: its ends on ticks one, two or five of a power of ten
    apart, showing ``low`` to ``high`` with a little room.

    Args:
        low:   The lowest value it must show.
        high:  The highest.
        steps: The most steps between ticks there is room for.

    Returns:
        The value at the top, the value at the bottom, and each tick from
        the top down as ``(value, text)``.
    """
    return _band.scale(float(low), float(high), int(steps))


def chosen(setpoints):
    """Which of several thermostats reading one unit has its band drawn: the
    highest setpoint's, the comfort band of staged heating.

    Args:
        setpoints: Each thermostat's setpoint.

    Returns:
        The chosen one's place in the list, or ``None`` for none.
    """
    return _band.chosen([float(s) for s in setpoints])


class Thermostat:
    """A thermostat as a plot draws it: its name, the unit it reads, and its
    settings over time.

    Args:
        name:     The node's name.
        unit:     The unit it reads, as a file writes it: ``K``.
        setpoint: Its configured setpoint.
        half:     Its configured half band.
    """

    def __init__(self, name, unit, setpoint, half):
        self.name = name
        self.unit = unit
        #: Its settings, oldest first, as ``(from, setpoint, half)``,
        #: ``from`` ``None`` for the configured one.
        self.settings = [(None, float(setpoint), float(half))]

    def record(self, at, attribute, value):
        """Takes a setting the ground sent.

        Args:
            at:        When it was sent, in nanoseconds since the epoch.
            attribute: What was set: ``setpoint`` or ``half_band``.
            value:     Its new value, in :attr:`unit`.

        Returns:
            Whether it was kept: false for another attribute, a value that
            is not finite, or a half band of nought or less.
        """
        kept = _band.record(self.settings, int(at), attribute, float(value))
        if kept is None:
            return False
        self.settings = kept
        return True

    def latest(self):
        """The setting it is drawn about now.

        Returns:
            ``(setpoint, half)``.
        """
        return self.settings[-1][1:]

    def pieces(self, left, now):
        """The stretch of time each setting held for within a plot.

        Args:
            left: The plot's left edge, in nanoseconds since the epoch.
            now:  The time it is drawn at: nothing is drawn past it.

        Returns:
            Each stretch as ``(start, end, setpoint, half)``.
        """
        return _band.pieces(self.settings, int(left), int(now))


def thermostats(path):
    """Every thermostat a configuration has, in order of name.

    Args:
        path: The configuration file.

    Returns:
        A :class:`Thermostat` for each.

    Raises:
        ValueError: The configuration does not read, saying why.
    """
    return [Thermostat(*found) for found in _band.thermostats(str(path))]

"""Listening for a spacecraft's beacons.

The half of a ground station's beacon that is not a window: what
``tcsmoc/src/beacon.rs`` says of each beacon and of its age, called through
``tcsprotocol._rust``. This keeps the socket and the shapes Python is handed
things in; how stale a beacon is, what it says, and what is remarked on --
beacons missed, a restart, a configuration that differs -- are the Rust's,
in its words. The other half, the panel, is
``tcs-ui/python/tcs_ui/beacon_panel.py``, as it is ``tcs-ui`` in Rust.

A beacon says that tcspecial is running, which build it is, which version of
a configuration it is serving and the digest of the files it read. It arrives
on its own, every ``beacon.default_interval``, over a socket of its own, and it
keeps arriving whether or not a ground station has connected -- so it is the
one thing a ground station can know about a spacecraft without having asked it
anything.

Staleness
---------
A beacon is not a request and is not answered, so the only thing that ever
happens is that one fails to arrive. How long ago the last one was is
therefore the whole of the state, and what a ground station shows is how that
age has grown, through four stages: Unheard, Heard, Aging and Waiting -- see
:meth:`Stage.label`. :class:`Schedule` is those stages and how long each
lasts, with no colours in it -- a stage is what is true, and which colour says
so is the window's business.

The stages also decide how long to wait on the socket. A station whose
indicator blinks has to wake up to blink it even when nothing arrives, so
``Showing.until`` is how long until the next change and is what the read
timeout is set to.

Times are whole nanoseconds, as ``time.time_ns()`` gives them, as the Rust's
are ``Duration`` and ``SystemTime``: a float would make the stage boundaries
depend on rounding.
"""

import enum
import socket
import time
from dataclasses import dataclass, field

from tcsprotocol import _rust
from tcsprotocol.configuration import BeaconLink, HostPort

_watch = _rust.watch

#: A step that never ends, which is how the standard schedule's last one holds
#: for ever: Rust's ``Duration::MAX``.
FOREVER = None
MS = 1_000_000
SECOND = 1_000_000_000

#: The beacon interval the standard schedule is for, in nanoseconds: see
#: :meth:`Schedule.for_interval`.
STANDARD_INTERVAL = _watch.STANDARD_INTERVAL

#: How many beacons in a row have gone missing when the steady green indicator
#: starts to blink, when it turns yellow, and when it turns red.
BLINKING_AFTER_MISSED = _watch.BLINKING_AFTER_MISSED
AGING_AFTER_MISSED = _watch.AGING_AFTER_MISSED
WAITING_AFTER_MISSED = _watch.WAITING_AFTER_MISSED

#: What the message line says before any beacon has arrived.
NO_BEACON_MESSAGE = _watch.NO_BEACON_MESSAGE

#: What a time says before there is one: ``tcsprotocol::NO_TRANSFER_TIME``.
NO_TRANSFER_TIME = _watch.NO_TRANSFER_TIME

#: What is remarked when the beacons agree with this station again: the
#: configuration it read, what it worked out of it and its interface.
AGREES_AGAIN = _watch.AGREES_AGAIN


def missed(elapsed, interval):
    """How many beacons have gone missing since the last one arrived.

    Args:
        elapsed:  How long ago it arrived, in nanoseconds.
        interval: How often the vehicle beacons, in nanoseconds.

    Returns:
        One for each interval passed in full; nought for an interval of
        nought.
    """
    return _watch.missed(elapsed, interval)


class Stage(enum.Enum):
    """How stale the last beacon is.

    Named by what is true of the spacecraft rather than by what the window
    does about it.
    """

    #: No beacon has arrived, or the last one is in the future -- a clock that
    #: moved, which is no reading at all.
    UNHEARD = "unheard"
    #: One arrived recently enough to count: the spacecraft is being heard
    #: from, one lost datagram allowed for.
    HEARD = "heard"
    #: Late enough that contact is not claimed, and not so late that it is
    #: ``WAITING``.
    AGING = "aging"
    #: Long enough that nothing is being heard from the spacecraft: the ground
    #: is waiting for it to be heard from again.
    WAITING = "waiting"

    def in_contact(self):
        """Whether the spacecraft is being heard from at this stage: HEARD and
        nothing else."""
        return self is Stage.HEARD

    def label(self):
        """What this stage is called where a person reads it.

        Returns:
            The stage's name: ``Stage::label`` in ``tcsmoc::beacon``.
        """
        return _watch.label(self.value)


class Contact(enum.Enum):
    """Whether the spacecraft is still being heard from."""

    MADE = "made"
    LOST = "lost"

    @staticmethod
    def at(stage):
        """The contact a stage amounts to.

        Args:
            stage: The :class:`Stage`.

        Returns:
            ``Contact.MADE`` for a stage in contact, else ``Contact.LOST``.
        """
        return Contact.MADE if stage.in_contact() else Contact.LOST


@dataclass(frozen=True)
class Blink:
    """How long an indicator is on and off while it blinks, in nanoseconds."""

    on: int
    off: int


@dataclass(frozen=True)
class Step:
    """One stage of staleness and how long it lasts."""

    #: How long after the step before it this one holds, in nanoseconds;
    #: ``FOREVER`` for a step that never ends.
    holds: int
    #: What is true of the spacecraft while it does.
    stage: Stage
    #: Whether what shows it blinks, and how fast. ``None`` is steady.
    blink: Blink = None


@dataclass(frozen=True)
class Showing:
    """What to show, for an age."""

    #: How stale the last beacon is.
    stage: Stage
    #: Whether an indicator showing it is lit now.
    lit: bool
    #: How long until this changes by itself, in nanoseconds, where it will.
    #: ``None`` is a stage that will not change without a beacon.
    until: int = None


#: Nothing heard, and nothing to wait for but a beacon.
UNHEARD = Showing(stage=Stage.UNHEARD, lit=True, until=None)


def _showing(said):
    """What to show, from what the Rust said.

    Args:
        said: The stage's name, whether lit, and how long until it changes.

    Returns:
        The :class:`Showing`.
    """
    stage, lit, until = said
    return Showing(stage=Stage(stage), lit=lit, until=until)


class Schedule:
    """The stages a beacon's age passes through, in order: the Rust's
    ``tcsmoc::beacon::Schedule``.

    Args:
        steps: The :class:`Step` s, in order.
    """

    def __init__(self, steps):
        self._steps = list(steps)
        self._rust = _watch.Schedule([
            (step.holds, step.stage.value,
             None if step.blink is None else (step.blink.on, step.blink.off))
            for step in self._steps])

    @staticmethod
    def standard():
        """The schedule for a vehicle that beacons every five seconds:
        :meth:`for_interval` of :data:`STANDARD_INTERVAL`."""
        return Schedule.for_interval(STANDARD_INTERVAL)

    @staticmethod
    def for_interval(interval):
        """What tcs-moc shows, and what the beacon and ping examples show, for
        a vehicle that beacons every ``interval`` nanoseconds:
        ``Schedule::for_interval``.

        Args:
            interval: How often the vehicle beacons, in nanoseconds; nought
                      for the standard interval.

        Returns:
            The :class:`Schedule`.
        """
        steps = _watch.Schedule.for_interval(interval or 0).steps()
        return Schedule([
            Step(holds=holds, stage=Stage(stage),
                 blink=None if blink is None else Blink(*blink))
            for holds, stage, blink in steps])

    def steps(self):
        """The steps, for a window that colours them."""
        return list(self._steps)

    def rust(self):
        """The Rust's schedule, which a :class:`Beacons` ages beacons
        through."""
        return self._rust

    def while_in_contact(self):
        """How long contact is held after a beacon.

        Returns:
            The time, in nanoseconds, or ``FOREVER``.
        """
        return self._rust.while_in_contact()

    def at(self, elapsed):
        """What to show for a beacon received ``elapsed`` nanoseconds ago.

        Args:
            elapsed: How long ago the beacon arrived, in nanoseconds.

        Returns:
            The :class:`Showing`.
        """
        return _showing(self._rust.at(elapsed))

    def after(self, last, now):
        """What to show, given when the last beacon arrived and the time now.

        Args:
            last: When the last beacon arrived, in nanoseconds since the
                  epoch, or ``None`` if none has.
            now:  The time now, in nanoseconds since the epoch.

        Returns:
            The :class:`Showing`; ``UNHEARD`` for nothing heard, and for a
            last beacon in the future.
        """
        return _showing(self._rust.after(last, now))

    def contact(self, elapsed):
        """Whether the spacecraft is being heard from, for a beacon this old.

        Args:
            elapsed: How long ago the last beacon arrived, in nanoseconds.

        Returns:
            The :class:`Contact`.
        """
        return Contact(self._rust.contact(elapsed))

    def contact_at(self, last, now):
        """Whether the spacecraft is being heard from, ``now``.

        Args:
            last: When the last beacon arrived, in nanoseconds since the
                  epoch, or ``None`` if none has.
            now:  The time now, in nanoseconds since the epoch.

        Returns:
            The :class:`Contact`.
        """
        return Contact(self._rust.contact_at(last, now))


def received_at(at):
    """When a beacon arrived, as a window shows it: the time it arrived at
    the ground station, not a time the spacecraft put in it.

    Args:
        at: When, in nanoseconds since the epoch, or ``None``.

    Returns:
        The time of day, or :data:`NO_TRANSFER_TIME`.
    """
    return _watch.received_at(at)


def message_of(datagram):
    """What a beacon said, as a window shows it: ``beacon::message_of``.

    Args:
        datagram: The bytes that arrived on the beacon link.

    Returns:
        The beacon's version and digest, its flight check and whether its
        restart flag was set, as one line; for a datagram that is not a
        beacon, the start of what arrived.
    """
    return _watch.message_of(bytes(datagram))


class Arrived(enum.Enum):
    """What a pass of the loop found."""

    BEACON = "beacon"
    NOTHING = "nothing"
    BROKEN = "broken"


@dataclass
class Pass:
    """What one pass of the loop leaves to be shown and said."""

    #: What this pass found.
    arrived: Arrived
    #: How stale the last beacon is now, and whether an indicator is lit.
    showing: Showing
    #: When the last beacon arrived, if one ever has, in nanoseconds.
    at: int
    #: What that beacon said.
    said: str
    #: Whether the spacecraft is being heard from.
    contact: Contact
    #: What is worth saying on a console about this pass, in order: news,
    #: which a console says when asked to talk.
    remarks: list = field(default_factory=list)
    #: What is wrong, which a console says whether or not it was asked to
    #: talk: a beacon from somewhere beacons do not come from.
    warnings: list = field(default_factory=list)


def _pass(said):
    """A pass, from what the Rust said.

    Args:
        said: What arrived, what to show, when the last beacon arrived, what
              it said, the contact, and the remarks and warnings.

    Returns:
        The :class:`Pass`.
    """
    arrived, showing, at, message, contact, remarks, warnings = said
    return Pass(arrived=Arrived(arrived), showing=_showing(showing), at=at,
                said=message, contact=Contact(contact), remarks=remarks,
                warnings=warnings)


class Beacons:
    """A ground station's beacon socket and what it has heard: the socket is
    this; what it has heard is ``tcsmoc::beacon::Hearing``'s.

    The loop is the caller's: a window runs it on a thread of its own and a
    program with no window runs it where it stands. One pass waits no longer
    than the next change of what is shown.

    Args:
        link:     The beacon link from the configuration.
        schedule: The :class:`Schedule` the last beacon ages through.
        expected: This station's configuration digest, as hex; ``None`` to
                  compare nothing.
        clock:    What gives the time now, in nanoseconds since the epoch.
    """

    def __init__(self, link, schedule, expected, clock=time.time_ns):
        self._link = link
        self._schedule = schedule
        self._expected = expected
        self._links = None
        self._flying = False
        self._clock = clock
        self._socket = None
        self._hearing = None
        self._hear()

    def _hear(self):
        """Hears nothing yet, as this station compares beacons now."""
        self._hearing = _watch.Hearing(
            (self._link.send.address, self._link.send.port),
            (self._link.recv.address, self._link.recv.port),
            self._schedule.rust(),
            None if self._expected is None else bytes.fromhex(self._expected),
            None if self._links is None else bytes.fromhex(self._links),
            self._flying)

    @staticmethod
    def listening(link, schedule, expected):
        """Bind where the configuration says beacons are received.

        Args:
            link:     The beacon link from the configuration.
            schedule: The :class:`Schedule` the last beacon ages through.
            expected: This station's configuration digest, as hex; ``None``
                      to compare nothing.

        Returns:
            The :class:`Beacons`, with its socket bound.

        Raises:
            OSError: The socket could not be made or bound.
        """
        held = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        try:
            held.bind((link.recv.address, link.recv.port))
        except OSError:
            held.close()
            raise
        return Beacons.on(held, link, schedule, expected)

    @staticmethod
    def on(held, link, schedule, expected):
        """Listen on a socket already bound where ``link.recv`` is: for a
        configuration that answers over a software bus, whose beacons the
        bus's peer sends to a socket it made. See :func:`open`.

        Args:
            held:     The socket, bound where ``link.recv`` says.
            link:     Where beacons are received and where they come from.
            schedule: The :class:`Schedule` the last beacon ages through.
            expected: This station's configuration digest, as hex; ``None``
                      to compare nothing.

        Returns:
            The :class:`Beacons`, listening on ``held``.
        """
        beacons = Beacons(link, schedule, expected)
        beacons._socket = held
        return beacons

    def with_links(self, links):
        """Compares every beacon's link digest with this station's own:
        ``Beacons::with_links``. Before anything is heard.

        Args:
            links: This station's link digest, as hex.

        Returns:
            These beacons, comparing it.
        """
        self._links = links
        self._hear()
        return self

    def flying(self):
        """Holds every beacon to flight code: ``Beacons::flying``. Before
        anything is heard.

        Returns:
            These beacons, holding them to flight code.
        """
        self._flying = True
        self._hear()
        return self

    def link(self):
        """Where this is listening and where it expects beacons from."""
        return self._link

    def schedule(self):
        """The stages it ages the last beacon through."""
        return self._schedule

    def next_pass(self):
        """Wait for a beacon, or for the moment what is shown would change.

        One pass of the loop: Rust's ``Beacons::pass``, which Python cannot
        call ``pass``.

        Returns:
            The :class:`Pass`: what arrived, if anything, and what to show.
        """
        self._hearing.begin()
        waiting = _showing(self._hearing.waiting(self._clock()))
        try:
            self._socket.settimeout(
                None if waiting.until is None else waiting.until / SECOND
            )
        except OSError:
            return self.after(Arrived.BROKEN, [])
        try:
            datagram, sender = self._socket.recvfrom(65535)
        except socket.timeout:
            return self.after(Arrived.NOTHING, [])
        except OSError:
            return self.after(Arrived.BROKEN, [])
        return self.heard(datagram, sender)

    def heard(self, datagram, sender, remarks=None):
        """Fold in one datagram from ``sender``: ``Hearing::heard``.

        Args:
            datagram: The bytes that arrived.
            sender:   The (address, port) they came from.
            remarks:  Remarks already made on this pass, which the pass's
                      come after; ``None`` for none.

        Returns:
            The :class:`Pass` this datagram makes.
        """
        made = _pass(self._hearing.heard(
            bytes(datagram), (str(sender[0]), int(sender[1])),
            self._clock()))
        made.remarks = list(remarks or []) + made.remarks
        self._hearing.begin()
        return made

    def after(self, arrived, remarks, message=None, warnings=None):
        """Fold in a pass that found no beacon, and say what to show:
        ``Hearing::after``. A pass that found nothing still has the beacon
        before it to show; a pass whose socket broke shows nothing heard.

        Args:
            arrived:  What the pass found: ``Arrived.NOTHING`` or
                      ``Arrived.BROKEN``.
            remarks:  What is worth saying about the pass, in order.
            message:  Not used: a beacon is folded in by :meth:`heard`.
            warnings: What is wrong, to be said whether or not asked; ``None``
                      for nothing.

        Returns:
            The :class:`Pass`.
        """
        made = _pass(self._hearing.nothing(arrived is Arrived.BROKEN,
                                           self._clock()))
        made.remarks = list(remarks) + made.remarks
        made.warnings = list(warnings or []) + made.warnings
        self._hearing.begin()
        return made

    def close(self):
        """Stop listening."""
        if self._socket is not None:
            self._socket.close()


def open(config, schedule, expected):
    """Listen for a configuration's beacons, wherever they arrive: at the
    socket its beacon link states, or, for one that answers over a software
    bus, from this process's peer of the bus under ``beacon.tlm_msgid`` --
    ``tcsmoc::beacon::open``.

    Args:
        config:   The :class:`tcsprotocol.configuration.Configuration`.
        schedule: The :class:`Schedule` the last beacon ages through.
        expected: This station's configuration digest, as hex, to compare
                  each beacon's with; ``None`` to compare nothing.

    Returns:
        The :class:`Beacons`.

    Raises:
        ValueError: The configuration does not say where beacons are.
        OSError:    A socket cannot be bound.
    """
    links = links_of(config)
    if not config.answers_over_bus():
        beacons = Beacons.listening(config.beacon_link(), schedule, expected)
        return beacons if links is None else beacons.with_links(links)
    from tcsmoc import bus

    ground = bus.ground_of(config)
    held = ground.receiving(config.bus().beacon_msgid)
    link = BeaconLink(send=HostPort(*ground.delivering()),
                      recv=HostPort(*held.getsockname()))
    beacons = Beacons.on(held, link, schedule, expected)
    return beacons if links is None else beacons.with_links(links)


def links_of(config):
    """This station's link digest, compared with every beacon's, or ``None``
    where it cannot be had: as the Rust's ``open``, a configuration whose
    links do not work out compares none, its check saying why.

    Args:
        config: The :class:`tcsprotocol.configuration.Configuration`.

    Returns:
        The digest, as hex, or ``None``.
    """
    try:
        return config.link_digest()
    except ValueError:
        return None

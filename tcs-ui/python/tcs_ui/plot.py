"""A thermostat's plot for a Python ground station's window: the values it
reads over time, its band behind them, its setpoint as a rule, and a strip
for each switch, as tcs-moc's plot window draws them.

The band, the settings over time and the scale are ``tcsmoc.band``'s, the
rules tcs-moc's plot draws by too; what is here is only how Tk draws them.
The band is white within one half band of the setpoint, pale yellow within
two and pale orange beyond, each region said in words, so that colour is
never the only cue; orange, not red, as red is kept for what is
safety-critical. A setpoint the ground sends is drawn from when it was sent,
whatever the vehicle made of it: the readings show whether it took. Nothing
is drawn past now, so while the span fills from the left the band ends where
the readings do.

Times are whole nanoseconds since the UNIX epoch, as :func:`time.time_ns`
gives them.
"""

import tkinter as tk
import tkinter.font
from collections import deque
from tkinter import ttk

from tcsmoc import band

#: Each trace's colour, in turn: Okabe-Ito's, as tcs-moc's plot's.
TRACE_COLOURS = ("#0072B2", "#009E73", "#CC79A7", "#56B4E9", "#000000")
#: The band within two half bands of the setpoint, high and low.
BAND_NEAR = "#FBF8D0"
#: The band beyond, too high and too low: orange paled, never red.
BAND_FAR = "#F9E7BF"
#: Each edge of the band.
BAND_EDGE = "#A8A29E"
#: The words saying each region.
BAND_WORDS = "#4B5563"
#: The setpoint's rule.
SETPOINT = "#6B7280"
#: A switch's strip while it is on: bluish green, with "on" in it.
SWITCH_ON = "#009E73"
#: A switch's strip while it is off.
SWITCH_OFF = "#F1F3F5"
#: The panel's border, the strips' and the ticks.
BORDER = "#808080"

#: How long the plot spans, left edge to right, in nanoseconds.
SPAN = 60 * 10**9
#: How long a value may be silent before its trace is broken rather than
#: joined across the silence.
GAP = 2_500_000_000
#: The most readings kept of each value: more than a span's worth at ten a
#: second.
KEPT = 1200
#: The least room between ticks, in pixels.
TICK_ROOM = 36
#: The least room for the ticks' values and the strips' names, left of the
#: panel.
AXIS = 52
#: The room over the panel, so that the top tick's value is not cut off.
TOP = 10
#: A switch's strip's height.
STRIP = 18


class ThermostatPlot(ttk.Frame):
    """The plot, on a canvas of its own.

    Args:
        parent:     What it is put in.
        thermostat: The :class:`tcsmoc.band.Thermostat` whose band is drawn.
        values:     The names of the values drawn, each a trace in
                    ``thermostat``'s unit.
        switches:   The names of the switches drawn, each a strip.
        width:      The panel's width, in pixels.
        height:     The panel's height, in pixels.
    """

    def __init__(self, parent, thermostat, values, switches=(), width=560,
                 height=240):
        super().__init__(parent)
        self.thermostat = thermostat
        self.width = width
        self.height = height
        #: Each value's readings, as ``(at, value)``, oldest first.
        self.readings = {name: deque(maxlen=KEPT) for name in values}
        #: Each switch's changes, as ``(at, on)``, oldest first.
        self.changes = {name: deque(maxlen=KEPT) for name in switches}
        #: When the first reading arrived, or ``None``.
        self.started = None
        # Room left of the panel for the widest of the ticks' values and
        # the strips' names, so that none is cut off.
        font = tkinter.font.nametofont("TkDefaultFont", root=self)
        #: The panel's left edge, in the canvas's pixels.
        self.axis = max([AXIS] + [font.measure(name) + 12
                                  for name in self.changes])
        tall = TOP + height + len(self.changes) * (STRIP + 4) + 8
        tall += (len(self.readings) + 1) * 18
        self.canvas = tk.Canvas(self, width=self.axis + width + 8,
                                height=tall, background="#ffffff",
                                highlightthickness=0)
        self.canvas.pack(fill="both", expand=True)

    def reading(self, name, at, value):
        """Takes a value's reading.

        Args:
            name:  The value's name; one not drawn is ignored.
            at:    When it arrived.
            value: The reading.
        """
        kept = self.readings.get(name)
        if kept is None or value is None:
            return
        kept.append((at, float(value)))
        if self.started is None:
            self.started = at

    def decision(self, name, at, on):
        """Takes a switch's state, kept only where it changed.

        Args:
            name: The switch's name; one not drawn is ignored.
            at:   When it arrived.
            on:   Whether it is on.
        """
        kept = self.changes.get(name)
        if kept is None or on is None:
            return
        on = bool(on)
        if kept and kept[-1][1] == on:
            return
        kept.append((at, on))
        if self.started is None:
            self.started = at

    def setting(self, attribute, at, value):
        """Takes a setting the ground sent the thermostat: its band is drawn
        about it from ``at`` on.

        Args:
            attribute: ``setpoint`` or ``half_band``; another is ignored.
            at:        When it was sent.
            value:     Its new value.

        Returns:
            Whether it changes what is drawn.
        """
        return self.thermostat.record(at, attribute, value)

    def draw(self, now):
        """Draws the plot as it is at ``now``.

        Args:
            now: The time it is drawn at.
        """
        canvas = self.canvas
        canvas.delete("all")
        if self.started is None:
            canvas.create_text(self.axis, TOP + self.height // 2,
                               anchor="w",
                               text="Nothing heard yet", fill=BAND_WORDS)
            self._legend(now)
            return
        left = max(self.started, now - SPAN)
        x_of = self._x_of(left)
        settings = self.thermostat.pieces(left, now)
        low, high = float("inf"), float("-inf")
        for kept in self.readings.values():
            for at, value in kept:
                if at >= left:
                    low, high = min(low, value), max(high, value)
        for _, _, setpoint, half in settings:
            top_edge, _, _, bottom_edge = band.edges(setpoint, half)
            low, high = min(low, bottom_edge), max(high, top_edge)
        steps = max(1, self.height // TICK_ROOM)
        top, bottom, ticks = band.scale(low, high, steps)

        def y_of(value):
            """How far down the canvas a value is, in pixels."""
            return TOP + (top - value) / (top - bottom) * self.height

        self._band(settings, x_of, y_of)
        for value, text in ticks:
            y = y_of(value)
            canvas.create_line(self.axis - 4, y, self.axis, y,
                               fill=BORDER)
            canvas.create_text(self.axis - 6, y, anchor="e", text=text)
        canvas.create_rectangle(self.axis, TOP, self.axis + self.width,
                                TOP + self.height, outline=BORDER)
        for (name, kept), colour in zip(self.readings.items(),
                                        _colours()):
            self._trace(kept, left, x_of, y_of, colour)
        self._strips(left, now, x_of)
        self._legend(now)

    def _x_of(self, left):
        """How far across the panel each time is.

        Args:
            left: The time at the left edge.

        Returns:
            A function of a time giving its x, in the canvas's pixels.
        """
        return lambda at: self.axis + (at - left) / SPAN * self.width

    def _band(self, settings, x_of, y_of):
        """Draws the band and the setpoint's rule, a stretch for each
        setting, the words of each region in each stretch wide enough.

        Args:
            settings: Each stretch, as ``(start, end, setpoint, half)``.
            x_of:     A time's x.
            y_of:     A value's y.
        """
        canvas = self.canvas
        for k, (start, end, setpoint, half) in enumerate(settings):
            x0, x1 = x_of(start), min(x_of(end), self.axis + self.width)
            bottom = TOP + self.height
            edges = [min(max(y_of(e), TOP), bottom)
                     for e in band.edges(setpoint, half)]
            regions = ((TOP, edges[0], BAND_FAR, "too high", "s"),
                       (edges[0], edges[1], BAND_NEAR, "high", "s"),
                       (edges[2], edges[3], BAND_NEAR, "low", "n"),
                       (edges[3], bottom, BAND_FAR, "too low", "n"))
            for y0, y1, fill, words, anchor in regions:
                if y1 > y0:
                    canvas.create_rectangle(x0, y0, x1, y1, fill=fill,
                                            width=0)
            for y in edges:
                canvas.create_line(x0, y, x1, y, fill=BAND_EDGE)
            for y0, y1, _, words, anchor in regions:
                if y1 - y0 >= 14 and x1 - x0 >= 60:
                    y = y1 - 1 if anchor == "s" else y0 + 1
                    canvas.create_text(x0 + 4, y, anchor=anchor + "w",
                                       text=words, fill=BAND_WORDS)
            y = y_of(setpoint)
            canvas.create_line(x0, y, x1, y, fill=SETPOINT, width=2)
            if k == len(settings) - 1 and x1 - x0 >= 60:
                canvas.create_text(x1 - 4, y - 1, anchor="se",
                                   text="setpoint", fill=SETPOINT)

    def _trace(self, kept, left, x_of, y_of, colour):
        """Draws one value's readings, broken where it was silent.

        Args:
            kept:   Its readings, as ``(at, value)``.
            left:   The time at the left edge.
            x_of:   A time's x.
            y_of:   A value's y.
            colour: Its colour.
        """
        points = []
        was = None
        for at, value in kept:
            if at < left:
                continue
            if was is not None and at - was > GAP:
                self._line(points, colour)
                points = []
            points += [x_of(at), y_of(value)]
            was = at
        self._line(points, colour)

    def _line(self, points, colour):
        """Draws a run of a trace: a line, or a dot for one reading.

        Args:
            points: Its x and y, in turn.
            colour: Its colour.
        """
        if len(points) >= 4:
            self.canvas.create_line(*points, fill=colour, width=2)
        elif len(points) == 2:
            x, y = points
            self.canvas.create_oval(x - 2.5, y - 2.5, x + 2.5, y + 2.5,
                                    fill=colour, outline=colour)

    def _strips(self, left, now, x_of):
        """Draws each switch's strip under the panel, on where it was on,
        with "on" written in it where there is room.

        Args:
            left: The time at the left edge.
            now:  The time it is drawn at.
            x_of: A time's x.
        """
        canvas = self.canvas
        y = TOP + self.height + 8
        for name, kept in self.changes.items():
            canvas.create_rectangle(self.axis, y, self.axis + self.width,
                                    y + STRIP, fill=SWITCH_OFF,
                                    outline=BORDER)
            canvas.create_text(self.axis - 6, y + STRIP / 2, anchor="e",
                               text=name)
            changes = list(kept)
            for k, (at, on) in enumerate(changes):
                if not on:
                    continue
                end = changes[k + 1][0] if k + 1 < len(changes) else now
                if end <= left:
                    continue
                x0 = x_of(max(at, left))
                x1 = min(x_of(end), self.axis + self.width)
                canvas.create_rectangle(x0, y, x1, y + STRIP,
                                        fill=SWITCH_ON, width=0)
                if x1 - x0 >= 24:
                    canvas.create_text((x0 + x1) / 2, y + STRIP / 2,
                                       text="on", fill="#ffffff")
            y += STRIP + 4

    def _legend(self, now):
        """Writes each value's name and latest reading in its colour, and
        what the band is, under the strips.

        Args:
            now: The time it is drawn at.
        """
        canvas = self.canvas
        y = TOP + self.height + 8 + len(self.changes) * (STRIP + 4) + 4
        unit = self.thermostat.unit
        for (name, kept), colour in zip(self.readings.items(), _colours()):
            said = f"{kept[-1][1]:.3f} {unit}" if kept else "nothing yet"
            canvas.create_line(self.axis, y + 8, self.axis + 20, y + 8,
                               fill=colour, width=2)
            canvas.create_text(self.axis + 26, y + 8, anchor="w",
                               text=f"{name} {said}")
            y += 18
        setpoint, half = self.thermostat.latest()
        _, high, low, _ = band.edges(setpoint, half)
        canvas.create_text(self.axis, y + 8, anchor="w", fill=BAND_WORDS,
                           text=f"band {low:.2f}–{high:.2f} {unit} "
                                f"({self.thermostat.name})")


def _colours():
    """Each trace's colour, in turn, round again past the last.

    Returns:
        An endless iterator of colours.
    """
    while True:
        yield from TRACE_COLOURS

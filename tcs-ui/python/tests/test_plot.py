"""The thermostat's plot draws its band only as far as now, about each
setting from when it was sent, and says each region in words."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "python"))

from tcs_ui import plot  # noqa: E402
from tcsmoc import band  # noqa: E402

#: A second, in nanoseconds.
SECOND = 10**9


class PlotTest(unittest.TestCase):
    def setUp(self):
        import tkinter

        try:
            self.window = tkinter.Tk()
        except tkinter.TclError as why:
            self.skipTest(f"no display for Tk: {why}")
        self.thermostat = band.Thermostat("thermostat", "K", 293.15, 2.0)
        self.plot = plot.ThermostatPlot(self.window, self.thermostat,
                                        ["zone"], ["thermostat"],
                                        width=600)
        self.plot.pack()

    def tearDown(self):
        self.window.destroy()

    def rectangles(self, fill):
        """The x of each rectangle filled so.

        Args:
            fill: The colour.

        Returns:
            Each as ``(left, right)``, in order.
        """
        canvas = self.plot.canvas
        found = []
        for item in canvas.find_all():
            if (canvas.type(item) == "rectangle"
                    and canvas.itemcget(item, "fill").lower()
                    == fill.lower()):
                x0, _, x1, _ = canvas.coords(item)
                found.append((round(x0), round(x1)))
        return sorted(found)

    def said(self):
        """Every text on the canvas."""
        canvas = self.plot.canvas
        return [canvas.itemcget(item, "text") for item in canvas.find_all()
                if canvas.type(item) == "text"]

    def test_the_band_stops_at_now(self):
        """Half way across, thirty seconds into a minute, and said."""
        start = 1000 * SECOND
        self.plot.reading("zone", start, 293.0)
        self.plot.draw(start + 30 * SECOND)
        left = self.plot.axis
        far = self.rectangles(plot.BAND_FAR)
        self.assertEqual(far, [(left, left + 300)] * 2)
        for words in ("too high", "high", "low", "too low", "setpoint"):
            self.assertIn(words, self.said())
        self.assertIn("band 291.15–295.15 K (thermostat)", self.said())

    def test_a_setpoint_sent_is_drawn_from_when_it_was_sent(self):
        """Two stretches, the legend saying the new band."""
        start = 1000 * SECOND
        self.plot.reading("zone", start, 293.0)
        self.assertTrue(self.plot.setting("setpoint", start + 20 * SECOND,
                                          300.15))
        self.plot.draw(start + 40 * SECOND)
        left = self.plot.axis
        near = self.rectangles(plot.BAND_NEAR)
        self.assertEqual(near, [(left, left + 200)] * 2
                         + [(left + 200, left + 400)] * 2)
        self.assertIn("band 298.15–302.15 K (thermostat)", self.said())
        self.assertEqual(self.said().count("setpoint"), 1)

    def test_a_switch_on_is_said_on_its_strip(self):
        start = 1000 * SECOND
        self.plot.reading("zone", start, 293.0)
        self.plot.decision("thermostat", start, True)
        self.plot.decision("thermostat", start + 10 * SECOND, False)
        self.plot.draw(start + 20 * SECOND)
        left = self.plot.axis
        self.assertEqual(self.rectangles(plot.SWITCH_ON),
                         [(left, left + 100)])
        self.assertIn("on", self.said())


if __name__ == "__main__":
    unittest.main()

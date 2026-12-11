"""A thermostat's band and settings, and a plot's scale, as
``tcsmoc::band``'s tests hold the Rust to, called from Python."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from tcsmoc import band  # noqa: E402

#: The Yamcs thermostat example, whose thermostat holds 293.15 K within 2.
THERMOSTAT_YAMCS = (Path(__file__).resolve().parents[2] / "examples"
                    / "thermostat-yamcs" / "thermostat-yamcs.ytcs")


class BandTest(unittest.TestCase):
    def test_a_band_has_four_edges(self):
        """The setpoint plus and minus one and two half bands."""
        self.assertEqual(band.edges(293, 2), (297, 295, 291, 289))

    def test_a_setting_sent_is_drawn_from_when_it_was_sent(self):
        """Two stretches, the first about the configured setpoint, and
        nothing past now."""
        thermostat = band.Thermostat("thermostat", "K", 293.15, 2.0)
        self.assertTrue(thermostat.record(20, "setpoint", 300.0))
        self.assertEqual(thermostat.latest(), (300.0, 2.0))
        self.assertEqual(thermostat.pieces(10, 30),
                         [(10, 20, 293.15, 2.0), (20, 30, 300.0, 2.0)])
        self.assertEqual(thermostat.pieces(10, 15), [(10, 15, 293.15, 2.0)])

    def test_only_a_drawable_setting_is_kept(self):
        """Another attribute, and a half band of nought, change nothing."""
        thermostat = band.Thermostat("thermostat", "K", 293.15, 2.0)
        self.assertFalse(thermostat.record(1, "colour", 5.0))
        self.assertFalse(thermostat.record(1, "half_band", 0.0))
        self.assertEqual(len(thermostat.settings), 1)

    def test_the_last_settings_are_kept(self):
        """Past :data:`band.SETTINGS` the oldest is let go."""
        thermostat = band.Thermostat("thermostat", "K", 290.0, 2.0)
        for at in range(1, band.SETTINGS + 5):
            thermostat.record(at, "setpoint", 290.0 + at)
        self.assertEqual(len(thermostat.settings), band.SETTINGS)
        self.assertIsNone(thermostat.settings[0][0])

    def test_the_highest_setpoint_is_chosen(self):
        self.assertEqual(band.chosen([290.0, 293.0, 293.0]), 1)
        self.assertIsNone(band.chosen([]))

    def test_a_scale_is_on_nice_ticks(self):
        """tcs-moc's scale, ticks and their text."""
        top, bottom, ticks = band.scale(0, 10, 5)
        self.assertEqual((top, bottom), (15, -5))
        self.assertEqual([text for _, text in ticks],
                         ["15", "10", "5", "0", "-5"])

    def test_a_configurations_thermostats_are_found(self):
        """The Yamcs example's one thermostat, as configured."""
        found = band.thermostats(THERMOSTAT_YAMCS)
        self.assertEqual([(t.name, t.unit, t.latest()) for t in found],
                         [("thermostat", "K", (293.15, 2.0))])


if __name__ == "__main__":
    unittest.main()

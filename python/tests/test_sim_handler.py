"""Reading a simulator file through handlers, from Python: that the tree
holds every simulated device and component the Rust reads, that the two
languages make one tree of one file, and that a refusal -- the reader's, a
handler's or an observer's -- stops the reading where it is.

The Rust's own tests are in ``tcsprotocol/src/sim_handler/tests.rs``.
"""

import re
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from tcsprotocol import sim_handler  # noqa: E402
from tcsprotocol.handler import Refused  # noqa: E402
from tcsprotocol.sim_handler import xml, yaml  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
THERMOSTAT = ROOT / "examples" / "thermostat-common" / "thermostat-sim.yaml"

#: A file of two devices, in each language.
TWO_YAML = ("simulated_devices:\n  - type network:\n"
            "      - device: a\n        protocol: udp\n"
            "      - device: b\n        protocol: udp\n")
TWO_XML = ("<simulator>\n<simulated_devices>\n<type name=\"network\">\n"
           "<device name=\"a\"><protocol>udp</protocol></device>\n"
           "<device name=\"b\"><protocol>udp</protocol></device>\n"
           "</type>\n</simulated_devices>\n</simulator>\n")


class Names(yaml.Handler, xml.Handler):
    """A handler that makes the simulated devices' names, and refuses the
    device of one name."""

    def __init__(self, refused=None):
        """Makes the handler.

        Args:
            refused: The name of the device to refuse, if any.
        """
        #: The name of the device to refuse.
        self.refused = refused

    def device(self, parts):
        """Makes a device's name, or refuses it.

        Args:
            parts: Its parts, in either language.

        Returns:
            Its name.

        Raises:
            Refused: It is the device to refuse.
        """
        if parts.name == self.refused:
            raise Refused(f"{parts.name} is not wanted here")
        return parts.name

    def device_type(self, parts):
        """Gives a type's devices' names.

        Args:
            parts: Its parts.

        Returns:
            The names.
        """
        return parts.devices

    def file(self, parts):
        """Gives every device's name.

        Args:
            parts: Its parts.

        Returns:
            The names, in the order written.
        """
        return [name for names in parts.devices for name in names]


class Seen:
    """An observer that keeps each device's name as it is made."""

    def __init__(self):
        """Makes the observer."""
        #: The names, in the order made.
        self.names = []

    def device(self, made, at=None):
        """Sees a device, just made.

        Args:
            made: The device.
            at:   Where its element starts, in XML.
        """
        del at
        self.names.append(made.name)


class SimHandlerTest(unittest.TestCase):
    def test_the_tree_holds_every_device_and_component(self):
        file = sim_handler.parse(THERMOSTAT.read_text(), "yaml")
        self.assertEqual([p.name for p in file.devices],
                         sorted(p.name for p in file.devices))
        self.assertTrue(file.devices)
        self.assertEqual(file.tcspecial, {"simulate": "all"})
        self.assertTrue(file.world.components)
        self.assertEqual(file.editor.pages, {"thermostat-common": ["zone"]})

    def test_each_device_carries_the_maker_and_part_it_is_under(self):
        text = THERMOSTAT.read_text()
        file = sim_handler.parse(text, "yaml")
        self.assertEqual(
            sorted({p.part for p in file.devices if p.part}),
            sorted(set(re.findall(r"- part ([a-z0-9-]+):", text))))
        self.assertEqual(
            {p.manufacturer for p in file.devices if p.part},
            set(re.findall(r"- manufacturer ([a-z0-9-]+):", text)))
        # A network device is under no part.
        self.assertEqual(
            [(p.manufacturer, p.part)
             for p in sim_handler.parse(TWO_XML, "xml").devices],
            [(None, None), (None, None)])

    def test_the_two_languages_make_one_tree(self):
        self.assertEqual(sim_handler.parse(TWO_YAML, "yaml"),
                         sim_handler.parse(TWO_XML, "xml"))

    def test_a_handler_of_its_own_is_given_every_device(self):
        self.assertEqual(yaml.parse(TWO_YAML, Names()), ["a", "b"])
        self.assertEqual(xml.parse(TWO_XML, Names()), ["a", "b"])

    def test_a_handlers_refusal_stops_the_reading_where_it_is(self):
        with self.assertRaises(Refused) as said:
            yaml.parse(TWO_YAML, Names("b"))
        self.assertIn("b is not wanted here", str(said.exception))
        self.assertIn("line 5", str(said.exception))
        with self.assertRaises(Refused) as said:
            xml.parse(TWO_XML, Names("b"))
        self.assertIn("line 5", str(said.exception))

    def test_the_readers_refusal_is_its_own(self):
        with self.assertRaises(Refused) as said:
            sim_handler.parse("description: x\ntcs_sim:\n  ready: a\n",
                              "yaml")
        self.assertIn("it is spelled tcs-sim", str(said.exception))

    def test_an_observer_sees_the_tree_being_made(self):
        for text, language in ((TWO_YAML, yaml), (TWO_XML, xml)):
            with self.subTest(language=language.__name__):
                seen = Seen()
                file = language.parse(text, language.Observing(seen))
                self.assertEqual(file, language.parse(text, language.Tree()))
                self.assertEqual(seen.names, ["a", "b"])


if __name__ == "__main__":
    unittest.main()

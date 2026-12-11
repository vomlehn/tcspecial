"""Reading a configuration through handlers, from Python: that the tree each
language makes is the one file both spellings say, that a handler of a
program's own is given every node, and that a refusal -- the reader's, a
handler's or an observer's -- stops the reading where it is.

The Rust's own tests of the reader are in
``tcsprotocol/src/graph/handler/tests.rs``; these say the same of the
Python spelling, through libtcsmoc-c.
"""

import re
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from tcsprotocol import handler  # noqa: E402
from tcsprotocol.handler import Refused, xml, yaml  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
THERMOSTAT = ROOT / "examples" / "thermostat-common" / "thermostat"

#: A file of two nodes, in each language, for the refusals.
TWO_YAML = "devices:\n  - type device-file:\n      - device: a\n      - device: b\n"
TWO_XML = ("<configuration>\n<devices>\n<type name=\"device-file\">\n"
           "<device name=\"a\"/>\n<device name=\"b\"/>\n"
           "</type>\n</devices>\n</configuration>\n")


def pairs():
    """Every shipped configuration written in both languages.

    Returns:
        Each ``.ytcs`` file beside a ``.xtcs`` of the same name, under
        ``examples/`` and ``tests/``, but for the refused fixtures, whose
        two spellings are each refused for something of their own.
    """
    found = []
    for top in ("examples", "tests"):
        for ytcs in sorted((ROOT / top).rglob("*.ytcs")):
            if any(part.startswith("refused") for part in ytcs.parts):
                continue
            if ytcs.with_suffix(".xtcs").exists():
                found.append(ytcs)
    return found


def every_node(file):
    """Every node's name in a tree.

    Args:
        file: The tree.

    Returns:
        The names, section by section and in the order written.
    """
    return [node.name
            for section in (file.gateways, file.vehicle, file.devices)
            for typed in section for node in typed.nodes]


class Names(yaml.Handler, xml.Handler):
    """A handler that makes the names of the nodes, and nothing else, and
    refuses the node of one name."""

    def __init__(self, refused=None):
        """Makes the handler.

        Args:
            refused: The name of the node to refuse, if any.
        """
        #: The name of the node to refuse.
        self.refused = refused
        #: The line each XML node starts on, in the order made.
        self.lines = []

    def node(self, parts):
        """Makes a node's name, or refuses it.

        Args:
            parts: Its parts, in either language.

        Returns:
            Its name.

        Raises:
            Refused: It is the node to refuse.
        """
        if parts.name == self.refused:
            raise Refused(f"{parts.name} is not wanted here")
        if hasattr(parts, "at"):
            self.lines.append(parts.at.line)
        return parts.name

    def typed(self, parts):
        """Makes a type's nodes' names.

        Args:
            parts: Its parts.

        Returns:
            The names.
        """
        return parts.nodes

    def file(self, parts):
        """Makes every node's name.

        Args:
            parts: Its parts.

        Returns:
            The names, section by section.
        """
        return [name
                for section in (parts.gateways, parts.vehicle, parts.devices)
                for names in section for name in names]


class Seen:
    """An observer that keeps each node's name as it is made, and refuses
    one."""

    def __init__(self, refused=None):
        """Makes the observer.

        Args:
            refused: The name of the node to refuse, if any.
        """
        #: The name of the node to refuse.
        self.refused = refused
        #: The names seen, in the order made.
        self.names = []
        #: Where each XML node starts.
        self.at = []

    def node(self, made, at=None):
        """Sees a node, just made.

        Args:
            made: The node.
            at:   Where its element starts, in XML.

        Raises:
            Refused: It is the node to refuse.
        """
        if made.name == self.refused:
            raise Refused(f"{made.name} is not wanted here")
        self.names.append(made.name)
        if at is not None:
            self.at.append(at)


class TreeTest(unittest.TestCase):
    def test_the_two_trees_make_one_file_of_each_pair(self):
        found = pairs()
        self.assertGreater(len(found), 20)
        for ytcs in found:
            with self.subTest(ytcs=str(ytcs.relative_to(ROOT))):
                from_yaml = handler.parse(ytcs.read_text(), "yaml")
                from_xml = handler.parse(
                    ytcs.with_suffix(".xtcs").read_text(), "xml")
                # Only the XML names its schema.
                from_xml.xml_schema_namespace = None
                from_xml.xml_schema_location = None
                self.assertEqual(from_yaml, from_xml)

    def test_an_empty_file_says_nothing(self):
        self.assertEqual(handler.parse("", "yaml"), handler.tree.File())

    def test_the_tree_holds_what_the_file_says(self):
        file = handler.parse(THERMOSTAT.with_suffix(".ytcs").read_text(),
                             "yaml")
        nodes = [node for typed in file.devices for node in typed.nodes]
        self.assertTrue(nodes)
        for node in nodes:
            self.assertEqual(node.section, "devices")
        typed = file.devices[0]
        self.assertTrue(all(node.node_type == typed.node_type
                            for node in typed.nodes))

    def test_each_device_carries_the_maker_and_part_it_is_under(self):
        for suffix, language, said, maker in (
                (".ytcs", "yaml", r"- part ([a-z0-9-]+):",
                 r"- manufacturer ([a-z0-9-]+):"),
                (".xtcs", "xml", r'<part name="([a-z0-9-]+)">',
                 r'<manufacturer name="([a-z0-9-]+)">')):
            with self.subTest(suffix=suffix):
                text = THERMOSTAT.with_suffix(suffix).read_text()
                file = handler.parse(text, language)
                nodes = [node
                         for section in (file.gateways, file.vehicle,
                                         file.devices)
                         for typed in section for node in typed.nodes]
                # The thermostat's computations are under no part, and
                # every device under the one the file writes it under.
                self.assertTrue(any(node.part is None for node in nodes))
                for node in nodes:
                    self.assertEqual(node.manufacturer is None,
                                     node.part is None, node.name)
                self.assertEqual(
                    sorted({node.part for node in nodes if node.part}),
                    sorted(set(re.findall(said, text))))
                self.assertEqual(
                    {node.manufacturer for node in nodes if node.part},
                    set(re.findall(maker, text)))

    def test_a_parts_datasheet_reaches_each_of_its_devices(self):
        sheet = "https://example.com/unk-1.pdf"
        for language, text in (
                ("yaml",
                 "devices:\n  - type i2c:\n      - manufacturer unknown:\n"
                 "          - part unk-1:\n"
                 f"              - datasheet: \"{sheet}\"\n"
                 "              - device: a\n              - device: b\n"),
                ("xml",
                 "<configuration><devices><type name=\"i2c\">"
                 "<manufacturer name=\"unknown\">"
                 f"<part name=\"unk-1\" datasheet=\"{sheet}\">"
                 "<device name=\"a\"/><device name=\"b\"/></part>"
                 "</manufacturer></type></devices></configuration>")):
            with self.subTest(language=language):
                file = handler.parse(text, language)
                nodes = [node for typed in file.devices
                         for node in typed.nodes]
                self.assertEqual([node.datasheet for node in nodes],
                                 [sheet, sheet])


class HandlerTest(unittest.TestCase):
    def test_a_handler_of_its_own_is_given_every_node(self):
        tree = handler.parse(THERMOSTAT.with_suffix(".ytcs").read_text(),
                             "yaml")
        names = Names()
        self.assertEqual(
            yaml.parse(THERMOSTAT.with_suffix(".ytcs").read_text(), names),
            every_node(tree))
        text = THERMOSTAT.with_suffix(".xtcs").read_text()
        self.assertEqual(xml.parse(text, names), every_node(tree))
        lines = text.splitlines()
        self.assertEqual(len(names.lines), len(every_node(tree)))
        for line in names.lines:
            self.assertIn(' name="', lines[line - 1])

    def test_a_handlers_refusal_stops_the_reading_where_it_is(self):
        with self.assertRaises(Refused) as said:
            yaml.parse(TWO_YAML, Names("b"))
        self.assertIn("b is not wanted here", str(said.exception))
        self.assertIn("devices[0].type device-file[1]", str(said.exception))
        self.assertIn("line 4", str(said.exception))
        with self.assertRaises(Refused) as said:
            xml.parse(TWO_XML, Names("b"))
        self.assertIn("b is not wanted here", str(said.exception))
        self.assertIn("line 5", str(said.exception))

    def test_the_readers_refusal_is_its_own(self):
        with self.assertRaises(Refused) as said:
            yaml.parse("version: 1\n", Names())
        self.assertIn("version is not a section", str(said.exception))

    def test_a_file_in_an_old_shape_is_told_the_shape_now(self):
        # Refused before any handler is called, as Graph::load refuses it,
        # rather than as a key the reader has never heard of.
        for path in ("old-node.ytcs", "old-gateway-section.xtcs"):
            with self.subTest(path=path):
                text = (ROOT / "tests" / "refused" / path).read_text()
                spelling = "xml" if path.endswith(".xtcs") else "yaml"
                with self.assertRaisesRegex(Refused, "grouped by type"):
                    handler.parse(text, spelling)

    def test_an_error_in_a_handler_is_raised_as_itself(self):
        class Broken(yaml.Handler):
            """A handler with a bug."""

            def node(self, parts):
                """Fails.

                Args:
                    parts: The node's parts.

                Raises:
                    KeyError: Always.
                """
                raise KeyError(parts.name)

        with self.assertRaises(KeyError):
            yaml.parse(TWO_YAML, Broken())

    def test_a_handler_need_not_make_anything(self):
        self.assertIsNone(yaml.parse(TWO_YAML, yaml.Handler()))
        self.assertIsNone(xml.parse(TWO_XML, xml.Handler()))

    def test_the_record_lists_are_tcsprotocols(self):
        for attribute in ("setup", "reads"):
            self.assertTrue(handler.is_record_list(attribute), attribute)
        for attribute in ("send", "address"):
            self.assertFalse(handler.is_record_list(attribute), attribute)


class ObserverTest(unittest.TestCase):
    def test_an_observer_sees_the_tree_being_made(self):
        for suffix, language in ((".ytcs", yaml), (".xtcs", xml)):
            with self.subTest(language=language.__name__):
                text = THERMOSTAT.with_suffix(suffix).read_text()
                seen = Seen()
                file = language.parse(text, language.Observing(seen))
                self.assertEqual(file, language.parse(text, language.Tree()))
                self.assertEqual(sorted(seen.names),
                                 sorted(every_node(file)))
                if language is xml:
                    self.assertEqual(len(seen.at), len(seen.names))

    def test_an_observers_refusal_stops_the_reading(self):
        seen = Seen("b")
        with self.assertRaises(Refused) as said:
            yaml.parse(TWO_YAML, yaml.Observing(seen))
        self.assertIn("b is not wanted here", str(said.exception))
        self.assertEqual(seen.names, ["a"])


if __name__ == "__main__":
    unittest.main()

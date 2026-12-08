"""Tests of thermostat_yamcs.py that need neither Yamcs, tcs-sim nor a
vehicle: what it reads from the configuration, the mission database it has
generated -- a typed parameter for every node drawn into the gateway node --
and what it shows of a Yamcs played here.

Run from the repository's root::

    python3 -m pytest examples/thermostat-yamcs
"""

import contextlib
import io
import sys
import tempfile
import types
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import thermostat_yamcs  # noqa: E402
from tcsmoc.beacon import Arrived  # noqa: E402
from tcsprotocol import configuration  # noqa: E402
from tcsprotocol import yamcs as generated  # noqa: E402
from tcsprotocol.form import DATUM, DECISION, UNITS, Form  # noqa: E402

#: The XTCE namespace the wrapper is in, for ElementTree's paths.
X = {"x": generated.NAMESPACE}

#: A value in kelvin, as the readings and the vote are.
KELVIN = Form("Value", UNITS[0])
#: What a heater's switch reports: the u8 its one line was told.
SWITCH = Form("Whole", whole="u8")


def options(**changed):
    """The options thermostat_yamcs reads, for the example's configuration,
    with no tcs-verify asked for: the digest is not what these tests are
    about.

    Args:
        changed: Options to change.

    Returns:
        A namespace like the one :func:`thermostat_yamcs.arguments` gives.
    """
    said = dict(configuration=str(HERE / "thermostat-yamcs.xtcs"),
                tcs_verify=None)
    said.update(changed)
    return types.SimpleNamespace(**said)


class SetupTest(unittest.TestCase):
    """What is read out of the example's configuration."""

    def test_the_sources_are_the_readings_the_vote_and_the_heaters(self):
        setup = thermostat_yamcs.Setup(options())
        self.assertEqual(setup.gateway, "gateway")
        self.assertEqual(
            [(source.node, source.parameter, source.form, source.drives)
             for source in setup.sources],
            [("consensus_temp", "/TcsYamcs/consensus_temp", KELVIN, ()),
             # The heaters' switches, each the u8 its line was last told,
             # where the thermostat's decision is not sent down.
             ("gpio-out-tmass1", "/TcsYamcs/gpio-out-tmass1", SWITCH, ()),
             ("gpio-out-tmass2", "/TcsYamcs/gpio-out-tmass2", SWITCH, ()),
             ("to_k1", "/TcsYamcs/to_k1", KELVIN, ()),
             ("to_k2", "/TcsYamcs/to_k2", KELVIN, ()),
             ("to_k3", "/TcsYamcs/to_k3", KELVIN, ())])

    def test_the_example_says_its_apids_and_ports(self):
        setup = thermostat_yamcs.Setup(options())
        # consensus_temp 0, gateway 1, gpio-out-tmass1 and 2 2 and 3,
        # temp_1 to temp_3 4 to 6, thermostat 7, to_k1 to to_k3 8 to 10.
        self.assertEqual([(link.source, link.apid, link.ground.port)
                          for link in setup.links],
                         [("consensus_temp", 0x400, 17700),
                          ("gpio-out-tmass1", 0x402, 17702),
                          ("gpio-out-tmass2", 0x403, 17703),
                          ("to_k1", 0x408, 17708), ("to_k2", 0x409, 17709),
                          ("to_k3", 0x40a, 17710)])
        self.assertEqual(setup.config.beacon_apid(), 0x110)
        self.assertEqual(setup.config.command_apid(), 0x111)
        self.assertEqual(setup.beacon.recv.port, 17510)

    def test_both_spellings_say_the_same(self):
        xml = thermostat_yamcs.Setup(options()).describe(Path("/r"), 1)
        yaml = thermostat_yamcs.Setup(options(configuration=str(
            HERE / "thermostat-yamcs.ytcs"))).describe(Path("/r"), 1)
        self.assertEqual(xml, yaml)

    def test_a_radios_configuration_is_refused(self):
        with self.assertRaisesRegex(ValueError, "gateway: yamcs"):
            thermostat_yamcs.Setup(options(configuration=str(
                HERE.parent / "thermostat" / "thermostat.xtcs")))

    def test_every_is_a_number_of_seconds(self):
        with contextlib.redirect_stderr(io.StringIO()), \
                self.assertRaises(SystemExit):
            thermostat_yamcs.arguments(["--every", "0"])
        self.assertEqual(thermostat_yamcs.arguments([]).every, 2.0)


class MdbTest(unittest.TestCase):
    """The mission database generated for the example: a parameter for each
    node drawn into the gateway node, of the type its data are."""

    @classmethod
    def setUpClass(cls):
        config = configuration.load(HERE / "thermostat-yamcs.xtcs")
        cls.root = generated.mdb(config,
                                 thermostat_yamcs.NODE_COMMANDS).getroot()

    def kind_of(self, parameter):
        """A parameter's type.

        Args:
            parameter: The parameter's name.

        Returns:
            Its type's element.
        """
        found, = self.root.iterfind(
            f".//x:ParameterSet/x:Parameter[@name='{parameter}']", X)
        name = found.get("parameterTypeRef")
        kind, = self.root.iterfind(
            f".//x:ParameterTypeSet/*[@name='{name}']", X)
        return kind

    def test_the_readings_and_the_vote_are_temperatures(self):
        for parameter in ("to_k1", "to_k2", "to_k3", "consensus_temp"):
            kind = self.kind_of(parameter)
            self.assertEqual(kind.tag, f"{{{generated.NAMESPACE}}}"
                                       "FloatParameterType")
            # As types.xtce states it, copied through the configuration's
            # own XTCE: most significant byte first, XTCE's default.
            self.assertEqual((kind.get("name"), kind.get("sizeInBits")),
                             ("kelvin", "64"))
            unit, = kind.iterfind("./x:UnitSet/x:Unit", X)
            self.assertEqual(unit.text, "K")
            encoding, = kind.iterfind("./x:IntegerDataEncoding", X)
            self.assertEqual(
                (encoding.get("sizeInBits"), encoding.get("encoding"),
                 encoding.get("byteOrder", "mostSignificantByteFirst")),
                ("32", "twosComplement", "mostSignificantByteFirst"))
            term, = encoding.iterfind(
                "./x:DefaultCalibrator/x:PolynomialCalibrator/x:Term", X)
            self.assertEqual((float(term.get("coefficient")),
                              term.get("exponent")), (1e-6, "1"))

    def test_each_heaters_switch_is_the_number_its_line_was_told(self):
        for parameter in ("gpio-out-tmass1", "gpio-out-tmass2"):
            kind = self.kind_of(parameter)
            self.assertEqual(kind.tag, f"{{{generated.NAMESPACE}}}"
                                       "IntegerParameterType")
            self.assertEqual(kind.get("name"), "u8")
            encoding, = kind.iterfind("./x:IntegerDataEncoding", X)
            self.assertEqual((encoding.get("sizeInBits"),
                              encoding.get("encoding")), ("8", "unsigned"))

    def test_each_type_is_written_once(self):
        names = [kind.get("name") for kind in self.root.iterfind(
            ".//x:ParameterTypeSet/*", X)]
        self.assertEqual(names.count("kelvin"), 1)
        self.assertEqual(names.count("u8"), 1)

    def test_each_container_is_its_sources_apid(self):
        found = {}
        for container in self.root.iterfind(
                ".//x:SequenceContainer", X):
            for comparison in container.iterfind(
                    "./x:BaseContainer/x:RestrictionCriteria/x:Comparison", X):
                if comparison.get("parameterRef") == "CcsdsApid":
                    found[container.get("name")] = int(comparison.get("value"))
        self.assertEqual({name: apid for name, apid in found.items()
                          if name.endswith("Packet")
                          and name[:-len("Packet")] in
                          ("consensus_temp", "gpio-out-tmass1",
                           "gpio-out-tmass2", "to_k1", "to_k2", "to_k3")},
                         {"consensus_tempPacket": 0x400,
                          "gpio-out-tmass1Packet": 0x402,
                          "gpio-out-tmass2Packet": 0x403,
                          "to_k1Packet": 0x408, "to_k2Packet": 0x409,
                          "to_k3Packet": 0x40a})

    def test_its_node_commands_are_its_own(self):
        namespace = {"x": generated.NAMESPACE}
        named = {command.get("name") for command in
                 self.root.iterfind(".//x:MetaCommand", namespace)}
        self.assertEqual(named & set(generated.NODE_COMMANDS),
                         {generated.SET_NODE, generated.QUERY_STATUS})

    def test_no_line_is_wider_than_80_columns(self):
        config = configuration.load(HERE / "thermostat-yamcs.xtcs")
        with tempfile.TemporaryDirectory() as directory:
            written = Path(directory) / "tcs-ccsds.xtce"
            generated.write_mdb(config, written,
                                thermostat_yamcs.NODE_COMMANDS)
            for number, line in enumerate(written.read_text().splitlines(),
                                          1):
                self.assertLessEqual(len(line), 80, f"{number}: {line}")

    def test_the_instance_listens_where_each_source_arrives(self):
        config = configuration.load(HERE / "thermostat-yamcs.xtcs")
        self.assertEqual([(link["name"], link["port"])
                          for link in generated.data_links(
                              config, thermostat_yamcs.NODE_COMMANDS)],
                         [("commands", 17200), ("node-commands", 17300),
                          ("beacon", 17510), ("gateway-uplink", 17600),
                          ("consensus_temp-downlink", 17700),
                          ("gpio-out-tmass1-downlink", 17702),
                          ("gpio-out-tmass2-downlink", 17703),
                          ("to_k1-downlink", 17708), ("to_k2-downlink", 17709),
                          ("to_k3-downlink", 17710)])


class FakeYamcs:
    """A Yamcs that holds what a test gives it: each parameter's value, and
    the units its mission database gives each.

    Args:
        units: Each parameter's units, by its qualified name.
    """

    def __init__(self, units):
        self._units = units
        self.values = {}

    def units(self, name):
        """A parameter's units."""
        return self._units.get(name, [])

    def latest(self, names):
        """What has arrived of these parameters."""
        return {name: (self.values[name], 1) for name in names
                if name in self.values}


def readings_of(yamcs):
    """The example's readings, read through a Yamcs played here.

    Args:
        yamcs: The :class:`FakeYamcs`.

    Returns:
        The :class:`thermostat_yamcs.Readings`.
    """
    setup = thermostat_yamcs.Setup(options())
    return thermostat_yamcs.Readings(
        yamcs, setup.sources,
        thermostat_yamcs.feeding_of(setup.config, setup.sources))


def a_yamcs():
    """A Yamcs whose mission database is the example's: kelvin for each
    temperature, nothing for the heaters' switches."""
    return FakeYamcs({f"/TcsYamcs/{name}": ["K"]
                      for name in ("to_k1", "to_k2", "to_k3",
                                   "consensus_temp")})


class ReadingsTest(unittest.TestCase):
    """What the program shows of what arrives."""

    def test_temperatures_are_shown_with_their_units_and_switches_as_numbers(
            self):
        yamcs = a_yamcs()
        readings = readings_of(yamcs)
        self.assertEqual(readings.line(),
                         "consensus_temp --, to_k1 --, to_k2 --, to_k3 --, "
                         "gpio-out-tmass1 --, gpio-out-tmass2 --")
        yamcs.values.update({"/TcsYamcs/consensus_temp": 291.2341,
                             "/TcsYamcs/to_k1": 291.0,
                             "/TcsYamcs/gpio-out-tmass1": 1,
                             "/TcsYamcs/gpio-out-tmass2": 0})
        readings.read()
        self.assertEqual(readings.line(),
                         "consensus_temp 291.234 K, to_k1 291.000 K, "
                         "to_k2 --, to_k3 --, gpio-out-tmass1 1, "
                         "gpio-out-tmass2 0")
        self.assertFalse(readings.arrived())

    def test_a_switch_that_changes_is_said(self):
        yamcs = a_yamcs()
        readings = readings_of(yamcs)
        yamcs.values["/TcsYamcs/gpio-out-tmass1"] = 1
        first = readings.read()
        self.assertEqual([(source.node, was, now)
                          for source, was, now in first],
                         [("gpio-out-tmass1", None, 1)])
        self.assertEqual(readings.read(), [], "the same is no change")
        yamcs.values["/TcsYamcs/gpio-out-tmass1"] = 0
        yamcs.values["/TcsYamcs/consensus_temp"] = 295.2
        changed = readings.read()
        said = io.StringIO()
        with contextlib.redirect_stdout(said):
            thermostat_yamcs.say_changes(first, readings)
            thermostat_yamcs.say_changes(changed, readings)
        self.assertEqual(said.getvalue().splitlines(),
                         ["switched: gpio-out-tmass1 1 -> 0; "
                          "consensus_temp 295.200 K, to_k1 --, to_k2 --, "
                          "to_k3 --, gpio-out-tmass1 0, gpio-out-tmass2 --"])

    def test_the_worlds_ambient_is_shown_after_the_readings(self):
        setup = thermostat_yamcs.Setup(options())
        if setup.world is None:
            self.skipTest(f"no world's temperature: {setup.why_no_ambient}")
        self.assertEqual(setup.ambient, 288.15)
        self.assertEqual((setup.world.node, setup.world.parameter,
                          setup.world.form),
                         ("world ambient", "/TcsYamcs/world_ambient_temp",
                          KELVIN))
        yamcs = FakeYamcs({f"/TcsYamcs/{name}": ["K"]
                           for name in ("to_k1", "to_k2", "to_k3",
                                        "consensus_temp",
                                        "world_ambient_temp")})
        sources = setup.sources + [setup.world]
        readings = thermostat_yamcs.Readings(
            yamcs, sources, thermostat_yamcs.feeding_of(setup.config,
                                                        sources))
        yamcs.values["/TcsYamcs/world_ambient_temp"] = 288.15
        readings.read()
        self.assertEqual(readings.line(),
                         "consensus_temp --, to_k1 --, to_k2 --, to_k3 --, "
                         "world ambient 288.150 K, gpio-out-tmass1 --, "
                         "gpio-out-tmass2 --")

    def test_bytes_are_shown_as_hex(self):
        self.assertEqual(thermostat_yamcs.shown(
            thermostat_yamcs.Source("x", "/TcsYamcs/x", DATUM), b"\x01\xff",
            []), "01ff")


class NoBeacons:
    """A beacon link that hears nothing, at once."""

    def next_pass(self):
        """A pass in which nothing arrived."""
        return types.SimpleNamespace(remarks=[], warnings=[], at=None,
                                     arrived=Arrived.NOTHING)


class WatchTest(unittest.TestCase):
    """The program with no window."""

    def test_it_succeeds_once_every_source_has_said_something(self):
        yamcs = a_yamcs()
        readings = readings_of(yamcs)
        for source in readings.sources:
            yamcs.values[source.parameter] = (
                True if source.form == DECISION else 290.0)
        said = io.StringIO()
        with contextlib.redirect_stdout(said):
            status = thermostat_yamcs.watch_and_print(readings, NoBeacons(),
                                                      0.05, 1)
        self.assertEqual(status, 0)
        self.assertIn("read: consensus_temp 290.000 K", said.getvalue())

    def test_it_fails_where_a_source_never_says_anything(self):
        readings = readings_of(a_yamcs())
        said = io.StringIO()
        with contextlib.redirect_stdout(io.StringIO()), \
                contextlib.redirect_stderr(said):
            status = thermostat_yamcs.watch_and_print(readings, NoBeacons(),
                                                      0.05, 1)
        self.assertEqual(status, 1)
        self.assertIn("nothing arrived from consensus_temp", said.getvalue())


if __name__ == "__main__":
    unittest.main()


class AnsweringYamcs:
    """A Yamcs whose vehicle answers each SET_NODE with Success, or, told
    to, answers nothing."""

    def __init__(self, answers=True):
        self.answers = answers
        self.issued = []

    def issue(self, command, args):
        """Takes a command."""
        self.issued.append((command, args))

    def parameters(self, names):
        """The answer to the last command, where it answers.

        Args:
            names: The parameters asked for, which the answer has whatever
                   they are.

        Returns:
            The answer's sequence and status, and no times, as
            :meth:`tcsmoc.yamcs_ground.Yamcs.parameters` gives them, or
            ``None`` where there is no answer.
        """
        if not self.answers or not self.issued:
            return None
        return ({"/TcsLink/Sequence": self.issued[-1][1]["Sequence"],
                 "/TcsLink/Status": "Success"}, None)


class SetterTest(unittest.TestCase):
    """The setpoint goes to the thermostat node, as its binding encodes it,
    numbered on past every CONNECT; what does not encode is not sent."""

    def setUp(self):
        self.config = configuration.load(HERE / "thermostat-yamcs.xtcs")

    def test_the_setpoint_goes_to_the_thermostat(self):
        yamcs = AnsweringYamcs()
        setter = thermostat_yamcs.Setter(yamcs, self.config)
        self.assertEqual(setter.set(" 295.15 "),
                         "setpoint = 295.15 K: Success")
        self.assertEqual(setter.set("290"), "setpoint = 290 K: Success")
        (first, args), (_, second) = yamcs.issued
        self.assertEqual(first, "/TcsYamcs/SetNode")
        self.assertEqual(args["Node"], self.config.node_id("thermostat"))
        self.assertEqual(args["Attribute"], b"setpoint".hex())
        self.assertEqual(
            args["Value"],
            self.config.setting("thermostat", "setpoint", "295.15").hex())
        self.assertEqual([args["Sequence"], second["Sequence"]],
                         [thermostat_yamcs.FIRST_SEQUENCE,
                          thermostat_yamcs.FIRST_SEQUENCE + 1])

    def test_what_is_not_a_temperature_is_not_sent(self):
        yamcs = AnsweringYamcs()
        said = thermostat_yamcs.Setter(yamcs, self.config).set("warm")
        self.assertTrue(said.startswith("setpoint not set: "), said)
        self.assertEqual(yamcs.issued, [])

    def test_no_answer_is_said_and_may_be_sent_again(self):
        setter = thermostat_yamcs.Setter(AnsweringYamcs(answers=False),
                                         self.config, timeout=0.1)
        said = setter.set("295.15")
        self.assertIn("no answer came", said)

    def test_the_setpoint_may_be_given_on_the_command_line(self):
        self.assertEqual(
            thermostat_yamcs.arguments(["--setpoint", "295.15"]).setpoint,
            "295.15")
        self.assertIsNone(thermostat_yamcs.arguments([]).setpoint)

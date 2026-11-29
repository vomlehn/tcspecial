"""Reading a simulator file written in XML through methods shaped to XML.

The Python spelling of ``tcsprotocol::sim_handler::xml``, and a call into
it through libtcsmoc-c: the sections of settings, the ``<group>``
elements, and the ``<payload>`` elements of each ``<type>``, each with
where its element starts. There is no world in XML, nor an editor's
section. :class:`Tree` makes the
:class:`~tcsprotocol.sim_handler.tree.File` the YAML spelling makes.

A method that raises :class:`~tcsprotocol.handler.Refused` refuses the
file, which is then refused at the line and column of the element.
"""

import ctypes
from dataclasses import dataclass
from typing import Any, List, Optional, Tuple

from tcsprotocol.handler import _c
from tcsprotocol.handler.xml import Position, _Position

from . import tree as _tree


@dataclass
class SettingsParts:
    """A section of settings: ``<tcspecial>``, ``<tcs-sim>`` or
    ``<gateway>``."""

    #: Which section.
    section: str
    #: Each element's name and its text, in the order written.
    settings: List[Tuple[str, str]]
    #: Where it starts.
    at: Position


@dataclass
class GroupParts:
    """A ``<group name="zone_temps">`` and its settings."""

    #: The ``name`` attribute.
    name: str
    #: Each element's name and its value, in the order written.
    settings: List[Tuple[str, str]]
    #: Where it starts.
    at: Position


@dataclass
class PayloadParts:
    """A ``<payload name="temp_1">`` and its settings, in a ``<type>``."""

    #: Its type, from the ``<type>`` it is in.
    payload_type: str
    #: The ``name`` attribute.
    name: str
    #: Each element's name and its value, in the order written.
    settings: List[Tuple[str, str]]
    #: Where it starts.
    at: Position
    #: The maker it is written under, ``ti`` or ``unknown``, for a
    #: device; None for any other type.
    manufacturer: Optional[str] = None
    #: The part number it is written under, ``ina226`` or ``unk-1``, for
    #: a device; None for any other type.
    part: Optional[str] = None


@dataclass
class PayloadTypeParts:
    """A ``<type name="network">`` and its payloads."""

    #: The ``name`` attribute: the type.
    name: str
    #: What was made of each payload.
    payloads: List[Any]
    #: Where it starts.
    at: Position


@dataclass
class FileParts:
    """The ``<simulator>`` element."""

    #: The ``xmlns:xsi`` attribute, or None.
    xml_schema_namespace: Optional[str]
    #: The ``xsi:noNamespaceSchemaLocation`` attribute, or None.
    xml_schema_location: Optional[str]
    #: The ``<description>``'s text, or None.
    description: Optional[str]
    #: What was made of ``<tcspecial>``, or None.
    tcspecial: Any
    #: What was made of ``<tcs-sim>``, or None.
    tcs_sim: Any
    #: What was made of ``<gateway>``, or None.
    gateway: Any
    #: What was made of each ``<group>``.
    groups: List[Any]
    #: What was made of each ``<type>``.
    payloads: List[Any]
    #: Where ``<simulator>`` starts.
    at: Position


class Handler:
    """A method for each thing an XML simulator file holds, each given the
    thing's parts and returning what the handler makes of it. Each makes
    None unless overridden."""

    def settings(self, parts):
        """Makes something of a section of settings.

        Args:
            parts: A :class:`SettingsParts`.

        Returns:
            What it makes, handed to :meth:`file`.
        """
        del parts

    def group(self, parts):
        """Makes something of a ``<group>``.

        Args:
            parts: A :class:`GroupParts`.

        Returns:
            What it makes, handed to :meth:`file`.
        """
        del parts

    def payload(self, parts):
        """Makes something of a ``<payload>``.

        Args:
            parts: A :class:`PayloadParts`.

        Returns:
            What it makes, handed to :meth:`payload_type`.
        """
        del parts

    def payload_type(self, parts):
        """Makes something of a ``<type>``.

        Args:
            parts: A :class:`PayloadTypeParts`.

        Returns:
            What it makes, handed to :meth:`file`.
        """
        del parts

    def file(self, parts):
        """Makes something of ``<simulator>``.

        Args:
            parts: A :class:`FileParts`.

        Returns:
            What it makes, which :func:`parse` returns.
        """
        del parts


class Tree(Handler):
    """The handler that makes a
    :class:`~tcsprotocol.sim_handler.tree.File`."""

    def settings(self, parts):
        """Makes a section of settings.

        Args:
            parts: A :class:`SettingsParts`.

        Returns:
            Its name and its settings.
        """
        return parts.section, dict(parts.settings)

    def group(self, parts):
        """Makes a group.

        Args:
            parts: A :class:`GroupParts`.

        Returns:
            The group.
        """
        return _tree.Group(parts.name, dict(parts.settings))

    def payload(self, parts):
        """Makes a simulated payload.

        Args:
            parts: A :class:`PayloadParts`.

        Returns:
            The payload.
        """
        return _tree.Payload(parts.payload_type, parts.name,
                             dict(parts.settings),
                             manufacturer=parts.manufacturer, part=parts.part)

    def payload_type(self, parts):
        """Gives a type's payloads.

        Args:
            parts: A :class:`PayloadTypeParts`.

        Returns:
            The payloads.
        """
        return parts.payloads

    def file(self, parts):
        """Makes the file, which has no world and no editor's section.

        Args:
            parts: A :class:`FileParts`.

        Returns:
            The file.
        """
        sections = [s for s in (parts.tcspecial, parts.tcs_sim, parts.gateway)
                    if s is not None]
        return _tree.file_of(parts.description, sections, None, parts.groups,
                             parts.payloads, None)


class Observing(Tree):
    """The handler that makes the tree, as :class:`Tree` does, and shows each
    thing to an observer as it is made: the observer's method of the same
    name, where it has one, is given what was made and where its element
    starts."""

    def __init__(self, observer):
        """Makes the handler.

        Args:
            observer: What is shown each thing.
        """
        #: What is shown each thing.
        self.observer = observer


def _observed(name):
    """Makes the method of :class:`Observing` of a name.

    Args:
        name: The method's name.

    Returns:
        The method: :class:`Tree`'s, and then the observer's.
    """
    def method(self, parts):
        """Makes a thing as :class:`Tree` does, and shows it to the observer.

        Args:
            self:  The handler.
            parts: Its parts.

        Returns:
            What :class:`Tree` made.
        """
        made = getattr(Tree, name)(self, parts)
        seen = getattr(self.observer, name, None)
        if seen is not None:
            seen(made, parts.at)
        return made
    method.__name__ = name
    return method


# ---- The C structures ------------------------------------------------------


def _structure(name, fields):
    """Makes a C structure.

    Args:
        name:   Its name in the header.
        fields: Its fields, as ``ctypes`` takes them.

    Returns:
        The structure's class.
    """
    return type(name, (ctypes.Structure,), {"_fields_": fields,
                                            "__doc__": f"``{name}``."})


def _at(s):
    """Where an element starts.

    Args:
        s: The C structure, which has ``at``.

    Returns:
        A :class:`~tcsprotocol.handler.xml.Position`.
    """
    return Position(s.at.line, s.at.column)


_text = ctypes.c_char_p
_Settings = _structure("tcs_sim_xml_settings", [
    ("section", ctypes.c_int), ("settings", _c.Pairs), ("at", _Position)])
_Group = _structure("tcs_sim_xml_group", [
    ("name", _text), ("settings", _c.Pairs), ("at", _Position)])
_Payload = _structure("tcs_sim_xml_payload", [
    ("payload_type", _text), ("manufacturer", _text), ("part", _text),
    ("name", _text), ("settings", _c.Pairs), ("at", _Position)])
_PayloadType = _structure("tcs_sim_xml_payload_type", [
    ("name", _text), ("payloads", _c.Handles), ("at", _Position)])
_File = _structure("tcs_sim_xml_file", [
    ("xml_schema_namespace", _text), ("xml_schema_location", _text),
    ("description", _text), ("tcspecial", ctypes.c_void_p),
    ("tcs_sim", ctypes.c_void_p), ("gateway", ctypes.c_void_p),
    ("groups", _c.Handles), ("payloads", _c.Handles), ("at", _Position)])

#: Each slot of the handler table: its name, its parts' structure, and what
#: makes the method's parts from them, in the header's order.
_SLOTS = (
    ("settings", _Settings,
     lambda r, s: SettingsParts(_c.SETTINGS[s.section],
                                _c.pairs(s.settings), _at(s))),
    ("group", _Group,
     lambda r, s: GroupParts(_c.text(s.name), _c.pairs(s.settings), _at(s))),
    ("payload", _Payload,
     lambda r, s: PayloadParts(_c.text(s.payload_type), _c.text(s.name),
                               _c.pairs(s.settings), _at(s),
                               manufacturer=_c.text(s.manufacturer),
                               part=_c.text(s.part))),
    ("payload_type", _PayloadType,
     lambda r, s: PayloadTypeParts(_c.text(s.name), r.handles(s.payloads),
                                   _at(s))),
    ("file", _File,
     lambda r, s: FileParts(
         _c.text(s.xml_schema_namespace), _c.text(s.xml_schema_location),
         _c.text(s.description), r.take(s.tcspecial), r.take(s.tcs_sim),
         r.take(s.gateway), r.handles(s.groups), r.handles(s.payloads),
         _at(s))),
)

for _name, _, _ in _SLOTS:
    setattr(Observing, _name, _observed(_name))

#: ``tcs_sim_xml_handler``.
_Table = _structure("tcs_sim_xml_handler",
                    [(name, _c.callback(structure))
                     for name, structure, _ in _SLOTS] + [("drop", _c.DROP)])


def parse(text, handler):
    """Reads an XML simulator file's text through a handler.

    Args:
        text:    The file's text.
        handler: A :class:`Handler`.

    Returns:
        What the handler's :meth:`Handler.file` made.

    Raises:
        OSError: libtcsmoc-c is not built or installed.
        Refused: The text is not XML, not in a simulator file's shape, or
                 the handler refused it, with the line and column.
    """
    return _c.parse("tcs_sim_xml_parse", _Table, _SLOTS, text, handler)

"""Reading a simulator file written in YAML through methods shaped to YAML.

The Python spelling of ``tcsprotocol::sim_handler::yaml``, and a call into
it through libtcsmoc-c. Each thing the file holds is handed to a
:class:`Handler`'s method as its parts, inner things first -- a payload's
before its type's, a component's before its type's, the types' before the
world's, everything before the file's -- and what a method returns is
handed to the method of the thing that holds it. :class:`Tree` makes a
:class:`~tcsprotocol.sim_handler.tree.File`.

A method that raises :class:`~tcsprotocol.handler.Refused` refuses the
file, which is then refused with the path of keys and the line.
"""

import ctypes
from dataclasses import dataclass
from typing import Any, List, Optional, Tuple

from tcsprotocol.handler import _c

from . import tree as _tree


@dataclass
class SettingsParts:
    """A section of settings: ``tcspecial``, ``tcs-sim`` or ``gateway``."""

    #: Which section.
    section: str
    #: Each setting and its scalar, in the order written.
    settings: List[Tuple[str, str]]


@dataclass
class GroupParts:
    """An entry of ``simulated_payload_groups``: ``- group: zone_temps``."""

    #: The scalar under ``group``.
    name: str
    #: Every other key and its scalar, in the order written.
    settings: List[Tuple[str, str]]


@dataclass
class PayloadParts:
    """A simulated payload: ``- payload: temp_1`` under its type."""

    #: Its type, from its entry's key.
    payload_type: str
    #: The scalar under ``payload``.
    name: str
    #: Every other key and its scalar, in the order written.
    settings: List[Tuple[str, str]]
    #: The maker it is written under, ``ti`` or ``unknown``, for a
    #: device; None for any other type.
    manufacturer: Optional[str] = None
    #: The part number it is written under, ``ina226`` or ``unk-1``, for
    #: a device; None for any other type.
    part: Optional[str] = None


@dataclass
class PayloadTypeParts:
    """An entry of ``simulated_payloads``: ``type network`` and its
    payloads."""

    #: The key, as written.
    key: str
    #: The type it names.
    payload_type: str
    #: What was made of each payload.
    payloads: List[Any]


@dataclass
class ComponentParts:
    """A physical component: ``- component: zone`` under its type."""

    #: Its type, from its entry's key.
    component_type: str
    #: The scalar under ``component``.
    name: str
    #: Every other key and its scalar, in the order written.
    settings: List[Tuple[str, str]]


@dataclass
class ComponentTypeParts:
    """An entry of the physical model's ``components``."""

    #: The key, as written.
    key: str
    #: The type it names.
    component_type: str
    #: What was made of each component.
    components: List[Any]


@dataclass
class ConnectionParts:
    """An entry of the physical model's ``connections``."""

    #: The output.
    from_: str
    #: The input.
    to: str


@dataclass
class WorldParts:
    """The ``world`` section."""

    #: The ``ambient_temp`` scalar, or None.
    ambient_temp: Optional[str]
    #: What was made of each entry of ``components``.
    components: List[Any]
    #: What was made of each entry of ``connections``.
    connections: List[Any]


@dataclass
class PlacedParts:
    """An entry of the editor's ``nodes``."""

    #: The component.
    node: str
    #: Across.
    x: int
    #: Down.
    y: int


@dataclass
class PageParts:
    """An entry of the editor's ``pages``."""

    #: The subdiagram whose page it is.
    subdiagram: str
    #: The components drawn on it.
    components: List[str]


@dataclass
class EditorParts:
    """The ``tcs-cfge`` section."""

    #: What was made of each entry of ``nodes``.
    nodes: List[Any]
    #: What was made of each entry of ``pages``.
    pages: List[Any]


@dataclass
class FileParts:
    """The file: a mapping of sections."""

    #: The ``description`` scalar, or None.
    description: Optional[str]
    #: What was made of ``tcspecial``, or None.
    tcspecial: Any
    #: What was made of ``tcs-sim``, or None.
    tcs_sim: Any
    #: What was made of ``gateway``, or None.
    gateway: Any
    #: What was made of ``world``, or None.
    world: Any
    #: What was made of each group.
    groups: List[Any]
    #: What was made of each entry of ``simulated_payloads``.
    payloads: List[Any]
    #: What was made of ``tcs-cfge``, or None.
    editor: Any


class Handler:
    """A method for each thing a YAML simulator file holds, each given the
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
        """Makes something of a group.

        Args:
            parts: A :class:`GroupParts`.

        Returns:
            What it makes, handed to :meth:`file`.
        """
        del parts

    def payload(self, parts):
        """Makes something of a simulated payload.

        Args:
            parts: A :class:`PayloadParts`.

        Returns:
            What it makes, handed to :meth:`payload_type`.
        """
        del parts

    def payload_type(self, parts):
        """Makes something of a type's payloads.

        Args:
            parts: A :class:`PayloadTypeParts`.

        Returns:
            What it makes, handed to :meth:`file`.
        """
        del parts

    def component(self, parts):
        """Makes something of a physical component.

        Args:
            parts: A :class:`ComponentParts`.

        Returns:
            What it makes, handed to :meth:`component_type`.
        """
        del parts

    def component_type(self, parts):
        """Makes something of a type's components.

        Args:
            parts: A :class:`ComponentTypeParts`.

        Returns:
            What it makes, handed to :meth:`world`.
        """
        del parts

    def connection(self, parts):
        """Makes something of a connection.

        Args:
            parts: A :class:`ConnectionParts`.

        Returns:
            What it makes, handed to :meth:`world`.
        """
        del parts

    def world(self, parts):
        """Makes something of the world.

        Args:
            parts: A :class:`WorldParts`.

        Returns:
            What it makes, handed to :meth:`file`.
        """
        del parts

    def placed(self, parts):
        """Makes something of a component's place in the editor.

        Args:
            parts: A :class:`PlacedParts`.

        Returns:
            What it makes, handed to :meth:`editor`.
        """
        del parts

    def page(self, parts):
        """Makes something of a page of the editor.

        Args:
            parts: A :class:`PageParts`.

        Returns:
            What it makes, handed to :meth:`editor`.
        """
        del parts

    def editor(self, parts):
        """Makes something of the editor's section.

        Args:
            parts: An :class:`EditorParts`.

        Returns:
            What it makes, handed to :meth:`file`.
        """
        del parts

    def file(self, parts):
        """Makes something of the file.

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

    def component(self, parts):
        """Makes a physical component.

        Args:
            parts: A :class:`ComponentParts`.

        Returns:
            The component.
        """
        return _tree.Component(parts.component_type, parts.name,
                               dict(parts.settings))

    def component_type(self, parts):
        """Gives a type's components.

        Args:
            parts: A :class:`ComponentTypeParts`.

        Returns:
            The components.
        """
        return parts.components

    def connection(self, parts):
        """Makes a connection.

        Args:
            parts: A :class:`ConnectionParts`.

        Returns:
            The connection.
        """
        return _tree.Connection(parts.from_, parts.to)

    def world(self, parts):
        """Makes the world, its components in name order.

        Args:
            parts: A :class:`WorldParts`.

        Returns:
            The world.
        """
        components = sorted((c for typed in parts.components for c in typed),
                            key=lambda c: c.name)
        return _tree.World(parts.ambient_temp, components, parts.connections)

    def placed(self, parts):
        """Makes a component's place.

        Args:
            parts: A :class:`PlacedParts`.

        Returns:
            The place.
        """
        return _tree.Placed(parts.node, parts.x, parts.y)

    def page(self, parts):
        """Makes a page.

        Args:
            parts: A :class:`PageParts`.

        Returns:
            Its subdiagram and its components.
        """
        return parts.subdiagram, parts.components

    def editor(self, parts):
        """Makes the editor's section.

        Args:
            parts: An :class:`EditorParts`.

        Returns:
            The section.
        """
        return _tree.Editor(parts.nodes, dict(parts.pages))

    def file(self, parts):
        """Makes the file.

        Args:
            parts: A :class:`FileParts`.

        Returns:
            The file.
        """
        sections = [s for s in (parts.tcspecial, parts.tcs_sim, parts.gateway)
                    if s is not None]
        return _tree.file_of(parts.description, sections, parts.world,
                             parts.groups, parts.payloads, parts.editor)


class Observing(Tree):
    """The handler that makes the tree, as :class:`Tree` does, and shows each
    thing to an observer as it is made: the observer's method of the same
    name, where it has one, is given what was made, and may raise
    :class:`~tcsprotocol.handler.Refused` to refuse the file."""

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
            seen(made)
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


_text = ctypes.c_char_p
_Settings = _structure("tcs_sim_yaml_settings", [
    ("section", ctypes.c_int), ("settings", _c.Pairs)])
_Group = _structure("tcs_sim_yaml_group", [
    ("name", _text), ("settings", _c.Pairs)])
_Payload = _structure("tcs_sim_yaml_payload", [
    ("payload_type", _text), ("manufacturer", _text), ("part", _text),
    ("name", _text), ("settings", _c.Pairs)])
_PayloadType = _structure("tcs_sim_yaml_payload_type", [
    ("key", _text), ("payload_type", _text), ("payloads", _c.Handles)])
_Component = _structure("tcs_sim_yaml_component", [
    ("component_type", _text), ("name", _text), ("settings", _c.Pairs)])
_ComponentType = _structure("tcs_sim_yaml_component_type", [
    ("key", _text), ("component_type", _text), ("components", _c.Handles)])
_Connection = _structure("tcs_sim_yaml_connection", [
    ("from_", _text), ("to", _text)])
_World = _structure("tcs_sim_yaml_world", [
    ("ambient_temp", _text), ("components", _c.Handles),
    ("connections", _c.Handles)])
_Placed = _structure("tcs_sim_yaml_placed", [
    ("node", _text), ("x", ctypes.c_int32), ("y", ctypes.c_int32)])
_Page = _structure("tcs_sim_yaml_page", [
    ("subdiagram", _text), ("components", _c.Texts)])
_Editor = _structure("tcs_sim_yaml_editor", [
    ("nodes", _c.Handles), ("pages", _c.Handles)])
_File = _structure("tcs_sim_yaml_file", [
    ("description", _text), ("tcspecial", ctypes.c_void_p),
    ("tcs_sim", ctypes.c_void_p), ("gateway", ctypes.c_void_p),
    ("world", ctypes.c_void_p), ("groups", _c.Handles),
    ("payloads", _c.Handles), ("editor", ctypes.c_void_p)])

#: Each slot of the handler table: its name, its parts' structure, and what
#: makes the method's parts from them, in the header's order.
_SLOTS = (
    ("settings", _Settings,
     lambda r, s: SettingsParts(_c.SETTINGS[s.section],
                                _c.pairs(s.settings))),
    ("group", _Group,
     lambda r, s: GroupParts(_c.text(s.name), _c.pairs(s.settings))),
    ("payload", _Payload,
     lambda r, s: PayloadParts(_c.text(s.payload_type), _c.text(s.name),
                               _c.pairs(s.settings),
                               manufacturer=_c.text(s.manufacturer),
                               part=_c.text(s.part))),
    ("payload_type", _PayloadType,
     lambda r, s: PayloadTypeParts(_c.text(s.key), _c.text(s.payload_type),
                                   r.handles(s.payloads))),
    ("component", _Component,
     lambda r, s: ComponentParts(_c.text(s.component_type), _c.text(s.name),
                                 _c.pairs(s.settings))),
    ("component_type", _ComponentType,
     lambda r, s: ComponentTypeParts(_c.text(s.key),
                                     _c.text(s.component_type),
                                     r.handles(s.components))),
    ("connection", _Connection,
     lambda r, s: ConnectionParts(_c.text(s.from_), _c.text(s.to))),
    ("world", _World,
     lambda r, s: WorldParts(_c.text(s.ambient_temp), r.handles(s.components),
                             r.handles(s.connections))),
    ("placed", _Placed,
     lambda r, s: PlacedParts(_c.text(s.node), s.x, s.y)),
    ("page", _Page,
     lambda r, s: PageParts(_c.text(s.subdiagram), _c.texts(s.components))),
    ("editor", _Editor,
     lambda r, s: EditorParts(r.handles(s.nodes), r.handles(s.pages))),
    ("file", _File,
     lambda r, s: FileParts(_c.text(s.description), r.take(s.tcspecial),
                            r.take(s.tcs_sim), r.take(s.gateway),
                            r.take(s.world), r.handles(s.groups),
                            r.handles(s.payloads), r.take(s.editor))),
)

for _name, _, _ in _SLOTS:
    setattr(Observing, _name, _observed(_name))

#: ``tcs_sim_yaml_handler``.
_Table = _structure("tcs_sim_yaml_handler",
                    [(name, _c.callback(structure))
                     for name, structure, _ in _SLOTS] + [("drop", _c.DROP)])


def parse(text, handler):
    """Reads a YAML simulator file's text through a handler.

    Args:
        text:    The file's text.
        handler: A :class:`Handler`.

    Returns:
        What the handler's :meth:`Handler.file` made.

    Raises:
        OSError: libtcsmoc-c is not built or installed.
        Refused: The text is not YAML, not in a simulator file's shape, or
                 the handler refused it, with the path of keys and the line.
    """
    return _c.parse("tcs_sim_yaml_parse", _Table, _SLOTS, text, handler)

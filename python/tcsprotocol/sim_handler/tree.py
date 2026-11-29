"""The tree a simulator file's handlers make, the same from either
language: what the file says, section by section, each setting as the words
it wrote, and each list in name order, as the order a file writes its
entries in means nothing.

What a setting's value may be is not said here: the simulator says it,
once, in tcsprotocol's ``sim_config``.
"""

from dataclasses import dataclass, field
from typing import Dict, List, Optional


@dataclass
class Group:
    """A group of settings several simulated payloads share."""

    #: Its name.
    name: str
    #: Each setting it states, as written.
    settings: Dict[str, str]


@dataclass
class Payload:
    """A simulated payload."""

    #: The type it is written under: the kind of the payload it simulates.
    payload_type: str
    #: Its name: the payload's in the configuration.
    name: str
    #: Each setting it states, as written: its ``group`` and its
    #: ``configuration`` among them.
    settings: Dict[str, str]
    #: The maker it is written under, ``ti`` or ``unknown``, for a
    #: device; None for any other type.
    manufacturer: Optional[str] = None
    #: The part number it is written under, ``ina226`` or ``unk-1``, for
    #: a device; None for any other type.
    part: Optional[str] = None


@dataclass
class Component:
    """A component of the world's physical model."""

    #: Its type.
    component_type: str
    #: Its name.
    name: str
    #: Each setting it states, as written.
    settings: Dict[str, str]


@dataclass
class Connection:
    """A connection of the physical model, an output to an input."""

    #: The output: ``heater_1.heat``.
    from_: str
    #: The input: ``zone.heat``.
    to: str


@dataclass
class World:
    """The world: the physical model, and its ambient temperature."""

    #: The ambient temperature, as written, if it is.
    ambient_temp: Optional[str]
    #: The components, in name order.
    components: List[Component]
    #: The connections, in the order written.
    connections: List[Connection]


@dataclass
class Placed:
    """Where the editor drew a component."""

    #: The component.
    node: str
    #: Across.
    x: int
    #: Down.
    y: int


@dataclass
class Editor:
    """The editor's section."""

    #: Where each component was drawn.
    nodes: List[Placed]
    #: The components drawn on each subdiagram's page, by subdiagram.
    pages: Dict[str, List[str]]


@dataclass
class File:
    """A simulator file, as it says itself."""

    #: Its description, if it has one.
    description: Optional[str] = None
    #: Its ``tcspecial`` section, if it has one.
    tcspecial: Optional[Dict[str, str]] = None
    #: Its ``tcs-sim`` section, if it has one.
    tcs_sim: Optional[Dict[str, str]] = None
    #: Its ``gateway`` section, if it has one.
    gateway: Optional[Dict[str, str]] = None
    #: Its world, if it has one: never, in XML.
    world: Optional[World] = None
    #: Its groups, in name order.
    groups: List[Group] = field(default_factory=list)
    #: Its simulated payloads, of every type, in name order.
    payloads: List[Payload] = field(default_factory=list)
    #: The editor's section, if it has one: never, in XML.
    editor: Optional[Editor] = None


def file_of(description, sections, world, groups, payloads, editor):
    """Makes the file, as either language's tree does.

    Args:
        description: Its description.
        sections:    Each section of settings made: ``(name, settings)``.
        world:       Its world.
        groups:      Its groups.
        payloads:    Each type's payloads.
        editor:      The editor's section.

    Returns:
        The :class:`File`, its lists in name order.
    """
    file = File(description=description, world=world,
                groups=sorted(groups, key=lambda g: g.name),
                payloads=sorted((p for typed in payloads for p in typed),
                                key=lambda p: p.name),
                editor=editor)
    for name, settings in sections:
        setattr(file, name.replace("-", "_"), settings)
    return file

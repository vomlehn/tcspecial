"""Reading a configuration file through handlers: the Python spelling of
``tcsprotocol::graph::handler``, and a call into it through libtcsmoc-c,
so that a file is read by the one reader every program reads it with.

Two layers, as in the Rust. :mod:`.yaml` and :mod:`.xml` each have a
``Handler``, whose methods are called for each thing a file holds, inner
things first, with parts shaped to the language, and a ``parse`` that reads
a file's text through one; each has a ``Tree``, the handler that makes a
:class:`~tcsprotocol.handler.tree.File`, and an ``Observing``, which makes
the tree and shows each thing to an observer as it is made. :func:`parse`
reads a file's text, in either language, into the tree.
"""

from . import tree, xml, yaml
from ._c import Refused, loaded

__all__ = ["Refused", "is_record_list", "parse", "tree", "xml", "yaml"]


def parse(text, spelling):
    """Reads a configuration's text into the tree.

    Args:
        text:     The file's text.
        spelling: ``"yaml"`` or ``"xml"``, as its extension says.

    Returns:
        A :class:`~tcsprotocol.handler.tree.File`.

    Raises:
        OSError: libtcsmoc-c is not built or installed.
        Refused: The file is refused, saying why and where.
        ValueError: ``spelling`` is neither.
    """
    if spelling == "yaml":
        return yaml.parse(text, yaml.Tree())
    if spelling == "xml":
        return xml.parse(text, xml.Tree())
    raise ValueError(f"{spelling!r} is not yaml or xml")


def is_record_list(attribute):
    """Says whether a node's attribute is a record list: one a file writes
    as a list of records, each with fields of its own -- an I2C device's
    ``setup`` and ``reads`` -- and whose entries a node is given among its
    listed attributes, each record as its fields, ``register=0x00
    bytes=2``. tcsprotocol's list of them, through libtcsmoc-c, so that a
    program that writes a configuration keeps no list of its own.

    Args:
        attribute: The attribute's name.

    Returns:
        True for a record list.

    Raises:
        OSError: libtcsmoc-c is not built or installed.
    """
    return loaded().tcs_is_record_list(attribute.encode()) == 1

"""Reading a simulator file through handlers: the Python spelling of
``tcsprotocol::sim_handler``, and a call into it through libtcsmoc-c, so
that a simulator file is read by the one reader every program reads it
with.

Two layers, as for a configuration (see :mod:`tcsprotocol.handler`):
:mod:`.yaml` and :mod:`.xml` each have a ``Handler``, whose methods are
called for each thing a file holds, inner things first, with parts shaped
to the language; a ``Tree``, which makes a
:class:`~tcsprotocol.sim_handler.tree.File`; and an ``Observing``, which
makes it and shows each thing to an observer. :func:`parse` reads a file's
text, in either language, into the tree.
"""

from tcsprotocol.handler import Refused

from . import tree, xml, yaml

__all__ = ["Refused", "parse", "tree", "xml", "yaml"]


def parse(text, spelling):
    """Reads a simulator file's text into the tree.

    Args:
        text:     The file's text.
        spelling: ``"yaml"`` or ``"xml"``, as its extension says.

    Returns:
        A :class:`~tcsprotocol.sim_handler.tree.File`.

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

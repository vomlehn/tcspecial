"""The interface: the XTCE documents every packet on the link is stated in.

Two programs speak the same interface when the tcs-xtce digests of their
documents are the same, so a ground station can compare its copy of the
documents with the digest every beacon carries. The digests, and what is
said of two that differ, are ``tcsprotocol/src/interface.rs``'s, called
through ``tcsprotocol._rust``.
"""

from pathlib import Path

from . import _rust

_interface = _rust.interface

#: Where this tree's interface is stated: ``link.xtce`` and ``types.xtce``,
#: as ``make interface-digest`` in tcsprotocol/ takes them.
#: ``fixed.xtce`` beside it holds the fixed commands, and ``beacon.xtce`` the
#: beacon, which are not part of the interface: no change to the interface
#: can touch them. Beside this module rather than found in the source tree,
#: so that an installed package has them too: ``xtce`` here is a link to the
#: crate's ``tcsprotocol/xtce``, which is the one copy, and installing the
#: package copies what it links to.
DOCUMENTS = Path(__file__).resolve().parent / "xtce"
INTERFACE = (DOCUMENTS / "link.xtce", DOCUMENTS / "types.xtce")

#: The interface documents of the node types that have one: what a node of
#: the type takes from the ground and gives back, stated in XTCE for the
#: ground stations that read it, as ``python/tcsprotocol/yamcs.py`` does for
#: Yamcs. A type's document is its own and the type's code is its other
#: spelling -- ``ping.xtce`` is what ``tcsprotocol::node::vehicle::ping``
#: writes and reads, and a test there holds the two together -- so it is
#: named here by the type, and by nothing in a configuration. None of them
#: is part of the interface, which is tcspecial's commands, and like every
#: XTCE document they stay on the ground.
NODE_DOCUMENTS = {"ping": DOCUMENTS / "ping.xtce"}


def of_files(paths):
    """The interface the XTCE documents at ``paths`` state, as one set.

    Args:
        paths: The documents, in any order.

    Returns:
        Its sixteen-byte digest.

    Raises:
        ValueError: The documents cannot be read or digested; the message
                    names them.
    """
    return _interface.of_files([str(path) for path in paths])


def of_this_tree():
    """The interface a tcspecial built from this tree speaks: the digest
    the Rust was built with, which a test there holds to :data:`INTERFACE`.

    Returns:
        Its sixteen-byte digest.
    """
    return _interface.of_this_build()


def node_document(node_type):
    """A node type's interface document.

    Args:
        node_type: The type, as a configuration names it.

    Returns:
        The document's path, or ``None`` for a type with none, whose data
        no XTCE lays out.
    """
    return NODE_DOCUMENTS.get(node_type)


def of_hex(said):
    """An interface digest as a configuration writes it: 32 lower-case hex
    digits, and nothing else.

    Args:
        said: The digits.

    Returns:
        The sixteen-byte digest, or ``None`` for anything that is not 32
        lower-case hex digits.
    """
    return _interface.of_hex(said)


def of_configuration(said):
    """The interface a configuration's ``tcspecial`` section names, which
    must be this tree's: ``tcsprotocol::graph::parameters::interface_of``.

    Args:
        said: The section's ``interface``, or ``None`` where it states none.

    Returns:
        The sixteen-byte digest, which is this tree's.

    Raises:
        ValueError: It is not stated, is not 32 lower-case hex digits, or is
                    another interface's.
    """
    if not said:
        raise ValueError(
            "interface is not stated, and it has no default: write the 32 "
            "lower-case hex digits `tcs-verify --interface-digest` prints, "
            f"which for this tree are {of_this_tree().hex()}"
        )
    return _interface.of_configuration(said)


def differs(theirs, ours):
    """Why ``theirs`` is not ``ours``.

    Args:
        theirs: The interface the vehicle speaks, as its sixteen-byte digest.
        ours:   The interface this station read, as its sixteen-byte digest.

    Returns:
        ``None`` when they are the same, else a sentence saying how they
        differ and what to do.
    """
    return _interface.differs(bytes(theirs), bytes(ours))

"""Where this tree's cargo build is, for what the Python takes from it: the
programs a station starts, and the Rust it is built on.

Its own module, imported by the package's ``__init__`` before anything else
is, so that finding the build needs nothing the build provides.
"""

import os
import shutil
from pathlib import Path


def built_files(name):
    """Where a file of this tree's cargo build would be, in the order to try.

    The build is where cargo put it: the directory ``CARGO_TARGET_DIR``
    names, where that is set -- a relative one read from the repository's
    root, which is where cargo is run -- and ``target`` otherwise; in each,
    the debug profile before the release one. A build sent elsewhere and
    looked for in ``target`` is a file that is not there, or worse, an older
    one that is.

    Args:
        name: The file's name, as ``tcs-verify``.

    Returns:
        Each place, as a :class:`pathlib.Path`, whether or not it exists.
    """
    root = Path(__file__).resolve().parents[2]
    targets = [root / "target"]
    if os.environ.get("CARGO_TARGET_DIR"):
        targets.insert(0, root / os.environ["CARGO_TARGET_DIR"])
    return [target / profile / name
            for target in targets for profile in ("debug", "release")]


def find_built(program):
    """Where one of the repository's programs is: its own build first, then
    the path.

    Args:
        program: The program's file name, as ``tcs-verify``.

    Returns:
        Its path, or ``None`` where it is in neither.
    """
    for built in built_files(program):
        if built.is_file():
            return str(built)
    return shutil.which(program)

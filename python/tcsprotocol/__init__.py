"""TCS Link Support: the parts of the tcsprotocol crate a ground station uses,
for Python. See beacon.py, ping.py and configuration.py.

What a beacon, a ping or a configuration says is stated once, in Rust, and
this package calls it through ``tcsprotocol._rust``, the extension module
the tcsmoc-python crate builds. It is loaded here, before anything else in
the package is imported: from this tree's cargo build where there is one,
so that the tree's Python runs on the tree's Rust, and otherwise from beside
this file, where the package is installed with it as ``_rust.abi3.so``.
"""

import importlib.machinery
import importlib.util
import sys

from ._built import built_files

#: The extension module's file in this tree's build.
_BUILT = "libtcsmoc_python.so"


def _load_rust():
    """Loads ``tcsprotocol._rust`` from this tree's build, where there is
    one, and puts it in :data:`sys.modules`, so that ``from tcsprotocol
    import _rust`` finds it there. Where there is none, it is left to be
    imported as installed.
    """
    for built in built_files(_BUILT):
        if not built.is_file():
            continue
        name = __name__ + "._rust"
        loader = importlib.machinery.ExtensionFileLoader(name, str(built))
        spec = importlib.util.spec_from_file_location(name, str(built),
                                                      loader=loader)
        module = importlib.util.module_from_spec(spec)
        loader.exec_module(module)
        sys.modules[name] = module
        return


_load_rust()
try:
    from . import _rust  # noqa: E402,F401
except ImportError:
    raise ImportError(
        "tcsprotocol._rust, the Rust this package is built on, is neither "
        "built in this tree nor installed: build it with `cargo build -p "
        "tcsmoc-python`") from None

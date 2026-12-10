"""Tests of how tcsx starts the examples that run through Yamcs.

tcsx runs under ``set -u``, so a variable it reads without a default stops
it. With ``YAMCS_HOME`` unset, it must still start each example's ground
station, telling it no Yamcs, which the ground station takes as fetching
the one the examples are written for. These run tcsx against a stand-in
``python3`` that writes down what it was given, so no ground station,
Yamcs or vehicle starts.

Run from the repository's root::

    python3 -m pytest examples/ping-yamcs/test_tcsx_yamcs.py
"""

import os
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

#: The examples tcsx runs through Yamcs.
YAMCS_EXAMPLES = ("ping-yamcs", "thermostat-yamcs", "lander", "memusage")

#: The stand-in for python3: writes each argument on a line of its own.
STAND_IN = """#!/bin/sh
for arg in "$@"; do printf '%s\\n' "$arg"; done > "$TCSX_TEST_ARGS"
"""


def run_tcsx(name, bin_dir, env):
    """Runs tcsx on one example, with a stand-in python3 first on its path.

    Args:
        name:    The example.
        bin_dir: The directory tcsx takes its programs from, which holds
                 the stand-in.
        env:     The environment, ``YAMCS_HOME`` as the test wants it.

    Returns:
        The finished process, its output captured.
    """
    return subprocess.run(
        ["sh", str(ROOT / "examples" / "tcsx"), "--no-memlock", name],
        cwd=ROOT, env=env, capture_output=True, text=True, timeout=60)


class TcsxYamcsTest(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)
        bin_dir = Path(self.dir.name)
        stand_in = bin_dir / "python3"
        stand_in.write_text(STAND_IN)
        stand_in.chmod(0o755)
        self.args = bin_dir / "args"
        self.env = {k: v for k, v in os.environ.items()
                    if k != "YAMCS_HOME"}
        self.env.update(TCSX_EXAMPLES=str(ROOT / "examples"),
                        TCSX_BIN=str(bin_dir),
                        TCSX_TEST_ARGS=str(self.args))
        self.bin_dir = bin_dir

    def test_each_yamcs_example_starts_with_yamcs_home_unset(self):
        for name in YAMCS_EXAMPLES:
            with self.subTest(example=name):
                done = run_tcsx(name, self.bin_dir, self.env)
                self.assertEqual(done.returncode, 0, done.stderr)
                said = self.args.read_text().split("\n")
                at = said.index("--yamcs")
                self.assertEqual(said[at + 1], "",
                                 "no Yamcs named, so it is fetched")

    def test_yamcs_home_is_passed_on_when_set(self):
        home = Path(self.dir.name) / "yamcs"
        (home / "bin").mkdir(parents=True)
        yamcsd = home / "bin" / "yamcsd"
        yamcsd.write_text("#!/bin/sh\n")
        yamcsd.chmod(0o755)
        self.env["YAMCS_HOME"] = str(home)
        done = run_tcsx("ping-yamcs", self.bin_dir, self.env)
        self.assertEqual(done.returncode, 0, done.stderr)
        said = self.args.read_text().split("\n")
        self.assertEqual(said[said.index("--yamcs") + 1], str(home))


if __name__ == "__main__":
    unittest.main()

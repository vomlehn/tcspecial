"""Where tcspecial's memory is, as ``tcsmoc::memory``'s tests hold the Rust
to: the parts add up to what is mapped, and each node is told once."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from tcsmoc.memory import PARTS, breakdown  # noqa: E402

#: The node id a thread that belongs to no node is given.
NO_NODE = 2 ** 32 - 1


class BreakdownTest(unittest.TestCase):
    """What an answer to QUERY_THREADS is broken down into."""

    def answer(self, role="Node"):
        """An answer as ``query_threads`` gives one.

        Args:
            role: The role of the node's second thread.

        Returns:
            The answer.
        """
        return {"mapped": 9_000_000, "code": 2_000_000,
                "libraries": 2_500_000, "main_stack": 270_000,
                "heap_in_use": 1_000_000, "heap_free": 100_000,
                "large_blocks": 260_000,
                "threads": [
                    {"role": "Main", "node": NO_NODE, "stack": 8_000_000,
                     "built": 0},
                    {"role": "Commands", "node": NO_NODE, "stack": 262_144,
                     "built": 0},
                    {"role": "Node", "node": 1, "stack": 65_536,
                     "built": 40_000},
                    {"role": role, "node": 1, "stack": 65_536,
                     "built": 5_000}]}

    def test_the_parts_add_up_to_what_is_mapped(self):
        said = breakdown(self.answer("GroundLink"))
        self.assertEqual(tuple(said["parts"]), PARTS)
        self.assertEqual(sum(said["parts"].values()), 9_000_000)
        self.assertEqual(said["parts"]["thread-stacks"], 262_144 + 2 * 65_536)
        self.assertEqual(said["built"], [("node", 1, 40_000),
                                         ("ground link", 1, 5_000)])

    def test_a_role_the_database_has_not_got_is_refused(self):
        with self.assertRaisesRegex(ValueError, "Watcher"):
            breakdown(self.answer("Watcher"))


if __name__ == "__main__":
    unittest.main()

"""Existing cache jobs must use the supported cache backend."""
import re
import unittest
from pathlib import Path


class CacheBackendTests(unittest.TestCase):
    def test_no_retired_cache_backend(self):
        root = Path(__file__).resolve().parent / "workflows"
        for workflow in root.glob("*.yml"):
            with self.subTest(workflow=workflow.name):
                self.assertIsNone(re.search(r"uses:\s*actions/cache@v[12](?:\s|$)",
                                            workflow.read_text()))


if __name__ == "__main__":
    unittest.main()

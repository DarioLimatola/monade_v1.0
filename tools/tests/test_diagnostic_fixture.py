import subprocess
import tempfile
import unittest
from collections import Counter
from pathlib import Path
from unittest.mock import patch

from monade_tools.diagnostic_fixture import SOURCE, build
from monade_tools.split_audit import split_for


class DiagnosticFixture(unittest.TestCase):
    def test_bad_source_cannot_create_output(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp) / "corpus"
            with patch("subprocess.check_output", return_value="unexpected source text"):
                with self.assertRaisesRegex(ValueError, "digest differs"):
                    build(out)
            self.assertFalse(out.exists())

    def test_development_only_and_no_overwrite(self):
        if subprocess.run(["git", "cat-file", "-e", f"{SOURCE}^{{commit}}"],
                          stderr=subprocess.DEVNULL).returncode:
            self.skipTest("historical source commit unavailable in this checkout")
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp) / "corpus"
            build(out)
            counts = Counter(split_for(path.name) for path in out.iterdir())
            self.assertEqual(counts, {"training": 143, "validation": 24})
            with self.assertRaises(FileExistsError):
                build(out)

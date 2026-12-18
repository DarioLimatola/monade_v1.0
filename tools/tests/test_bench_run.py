import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

from monade_tools import bench_run


class BenchRunTest(unittest.TestCase):
    def test_reserved_and_repeated_flags(self):
        self.assertEqual(bench_run.settings_flags(["mixer=off"]), ["--mixer", "off"])
        for flags in (["unseal=yes"], ["per-work=other"], ["mixer=off", "mixer=on"]):
            with self.assertRaises(ValueError):
                bench_run.settings_flags(flags)

    def test_measure_keeps_only_the_flags_of_a_saved_mind(self):
        flags = bench_run.settings_flags(["mixer=off", "concepts=no", "words=yes", "exchange=yes"])
        self.assertEqual(bench_run.measure_flags(flags), ["--mixer", "off", "--words", "yes"])

    @unittest.skipUnless(sys.platform == "linux", "Linux resource accounting")
    def test_child_failure_preserves_evidence(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp)
            data = bench_run.measure([sys.executable, "-c", "import sys; print('failed',file=sys.stderr); sys.exit(7)"], out, 5)
            self.assertEqual(data["exit_code"], 7)
            self.assertFalse(data["timed_out"])
            self.assertGreater(data["wait4_maxrss_kib"], 0)
            self.assertIn("failed", (out / "stderr.txt").read_text(encoding="utf-8"))

    @unittest.skipUnless(sys.platform == "linux", "Linux resource accounting")
    def test_audit_failure_never_launches_build(self):
        with tempfile.TemporaryDirectory() as tmp, patch.object(bench_run, "build") as build:
            corpus = Path(tmp, "corpus")
            corpus.mkdir()
            for name in ("copy-1.txt", "copy-8.txt"):
                (corpus / name).write_bytes(b"identical")
            out = Path(tmp, "evidence")
            with patch("subprocess.check_output", return_value="placeholder"):
                with self.assertRaisesRegex(ValueError, "audit failed"):
                    bench_run.run(corpus, out, 64, 1, 1, 5, [])
                with self.assertRaises(FileExistsError):
                    bench_run.run(corpus, out, 64, 1, 1, 5, [])
            report = json.loads((out / "manifest.json").read_text(encoding="utf-8"))
            self.assertEqual(report["status"], "failed")
            self.assertEqual(report["sha256"]["split-audit.json"], bench_run.digest(out / "split-audit.json"))
            build.assert_not_called()

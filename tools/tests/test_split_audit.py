from pathlib import Path
import tempfile
import unittest

import zstandard

from monade_tools import split_audit


class SplitAuditTests(unittest.TestCase):
    def test_exact_copies_match_real_bench_split(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            data = b"cerchio quadrato triangolo " * 200
            for name in ("copy-1.txt", "copy-8.txt"):
                (root / name).write_bytes(data)
            report = split_audit.audit(root)
            self.assertTrue(report["has_both_splits"])
            self.assertEqual(len(report["exact"]), 1)
            match = report["exact"][0]
            self.assertEqual(match["training"], ["copy-1.txt"])
            self.assertEqual(match["validation"], ["copy-8.txt"])
            self.assertEqual(match["blake3"], "230b40284dbc428a21c0a508da121037dd4f87260f8cf712f798a43a10298b7b")

    def test_compressed_near_match_and_sealed_content(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            def name_for(split):
                return next(root / name for i in range(1000)
                            if split_audit.split_for(name := f"w{i}.txt.zst") == split)
            words = " ".join(f"term{i}" for i in range(200))
            compress = zstandard.ZstdCompressor().compress
            name_for("training").write_bytes(compress(words.encode()))
            name_for("validation").write_bytes(compress((words + " appendix").encode()))
            name_for("test").write_bytes(b"not a compressed frame")
            report = split_audit.audit(root)
            self.assertEqual(len(report["near"]), 1)
            self.assertFalse(report["exact"])
            self.assertEqual(report["counts"]["test"], 1)

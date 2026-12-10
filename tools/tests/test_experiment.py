import tempfile
import unittest
from pathlib import Path

from monade_tools.experiment import HEADER, Run, compare, read_run, sign_test


class FamilyComparison(unittest.TestCase):
    def test_exact_p_and_holm_family(self):
        blocks = {str(i): str(i) for i in range(8)}
        def run(costs):
            return Run("digest", "train", {str(i): (1, c) for i, c in enumerate(costs)})
        a = run([2]*8)
        b = run([1]*8)
        c = run([1]*7 + [3])
        rows = compare(a, {"b": b, "c": c, "same": a}, blocks)
        self.assertEqual(["3/128", "9/64", "1"], [r["holm_p"] for r in rows])
        self.assertEqual(rows[1]["delta_bpc"], -6/(8*65536))
        self.assertEqual(sign_test(0, 0), 1)
        # Editions of the same book share one vote.
        grouped = {k: ("book" if k != "7" else "other") for k in blocks}
        self.assertEqual(compare(a, {"b": b}, grouped)[0]["sign_p"], "1/2")

    def test_mismatch_and_missing_blocks(self):
        a = Run("a", "train", {"aa": (2, 1), "bb": (3, 5)})
        blocks = {"aa": "x", "bb": "y"}
        for b in [Run("b", "train", a.works), Run("a","train", {"aa": (2,1)}),
                  Run("a", "train", {"aa": (2,1), "bb": (2,5)})]:
            with self.assertRaises(ValueError):
                compare(a, {"b": b}, blocks)
        with self.assertRaises(ValueError):
            compare(a, {"a": a}, {"aa": "x"})

    def test_report_and_spaces_and_duplicate(self):
        with tempfile.TemporaryDirectory() as d:
            score, report = Path(d)/"scores", Path(d)/"report"
            score.write_text(HEADER + "\na work.txt 4 131072\n")
            report.write_text("provenance  training BLAKE3 unavailable (checkpoint) · held BLAKE3 " + "a"*64 +
                              " · training 2 UTF-8 bytes\nvalidation  1 works · 4 characters · 2 units\n"
                              "  monade frozen-global 0.500  details\n")
            self.assertEqual(read_run(score, report).works, {"a work.txt": (4, 131072)})
            score.write_text(score.read_text().replace("131072","65536"))
            with self.assertRaisesRegex(ValueError, "score disagrees"):
                read_run(score, report)
            score.write_text(score.read_text() + "a work.txt 4 131072\n")
            with self.assertRaisesRegex(ValueError, "duplicate"):
                read_run(score, report)

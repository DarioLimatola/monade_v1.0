import tempfile
import unittest
from pathlib import Path

from blake3 import blake3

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

    def test_bound_scores_reject_swaps_even_when_the_aggregate_is_identical(self):
        with tempfile.TemporaryDirectory() as d:
            score, report = Path(d)/"scores", Path(d)/"report"
            score.write_bytes((HEADER + "\na 2 32768\nb 2 98304\n").encode())
            digest = blake3(score.read_bytes()).hexdigest()
            source = ("checkpoint-source manifest BLAKE3 " + "b"*64 + " · ledger BLAKE3 " + "c"*64
                      + " · shared held keys 1 · training content unverified\n")
            body = ("provenance  training BLAKE3 unavailable (checkpoint) · held BLAKE3 " + "a"*64 +
                    " · training 0 UTF-8 bytes\nvalidation  2 works · 4 characters · 2 units\n"
                    "  monade frozen-global 0.500  details\n" + f"frozen-file BLAKE3 {digest}\n")
            report.write_text(body + source + source, encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "checkpoint provenance"):
                read_run(score, report)
            report.write_text(body + source, encoding="utf-8")
            run = read_run(score, report)
            self.assertEqual(run.score_digest, digest)
            self.assertEqual(run.checkpoint["shared_held_keys"], 1)
            self.assertFalse(run.checkpoint["training_content_verified"])
            score.write_bytes((HEADER + "\na 2 98304\nb 2 32768\n").encode())
            with self.assertRaisesRegex(ValueError, "file hash"):
                read_run(score, report)

    def test_report_and_spaces_and_duplicate(self):
        with tempfile.TemporaryDirectory() as d:
            score, report = Path(d)/"scores", Path(d)/"report"
            score.write_text(HEADER + "\na work.txt 4 131072\n", encoding="utf-8")
            report.write_text("provenance  training BLAKE3 unavailable (checkpoint) · held BLAKE3 " + "a"*64 +
                              " · training 2 UTF-8 bytes\nvalidation  1 works · 4 characters · 2 units\n"
                              "  monade frozen-global 0.500  details\n", encoding="utf-8")
            self.assertEqual(read_run(score, report).works, {"a work.txt": (4, 131072)})
            score.write_text(score.read_text(encoding="utf-8").replace("131072", "65536"), encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "score disagrees"):
                read_run(score, report)
            score.write_text(score.read_text(encoding="utf-8") + "a work.txt 4 131072\n", encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "duplicate"):
                read_run(score, report)

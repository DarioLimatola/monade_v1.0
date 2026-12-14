import struct
import tempfile
import unittest
from pathlib import Path

from blake3 import blake3
from monade_tools import adg


class DifferentialCounters(unittest.TestCase):
    def generation(self, path, value):
        path.mkdir()
        entries = [adg.HEADER]
        for name, size in adg.SIZES.items():
            data = struct.pack("<I", value) + bytes(size - 4)
            (path / f"{name}.arena").write_bytes(data)
            entries.append(f"arena {name} {size}")
            for i in range(0, size, 4096):
                entries.append("page " + blake3(data[i:i + 4096]).hexdigest())
        (path / "manifest.txt").write_text("\n".join(entries) + "\n", encoding="utf-8")

    def test_exact_width_and_controls(self):
        for other, expected in [(0, 0), (1, 1), (0xFFFFFFFF, 32)]:
            result = adg.differences([0] * 3, [0, other, 0])
            self.assertEqual(result["changed_bits"], expected)
            self.assertEqual(sum(result["changed_bits_histogram_0_to_32"]), 3)
        with self.assertRaises(ValueError):
            adg.differences([0], [])

    def test_roles_and_page_integrity(self):
        with tempfile.TemporaryDirectory() as temp:
            a, b = Path(temp) / "old", Path(temp) / "new"
            self.generation(a, 0x7FFFFFFF)
            self.generation(b, 0x80000000)
            report = adg.compare(a, b, 42)["comparisons"]
            self.assertEqual(report["see_escapes"]["temporal_same_slot"]["changed_bits"], 32)
            self.assertEqual(report["see_trials"]["temporal_same_slot"]["changed_bits"], 0)
            self.assertEqual(report["spelling_order_one"]["vertical_backoff"]["changed_bits"], 1)
            self.assertEqual(report["spelling_order_one"]["horizontal_preceding_row"]["changed_bits"], 1)
            with (b / "see.arena").open("r+b") as output:
                output.write(b"oops")
            with self.assertRaisesRegex(ValueError, "hash mismatch"):
                adg.compare(a, b, 42)

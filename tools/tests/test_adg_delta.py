import random
import unittest

from monade_tools import adg_delta as d


class TemporalDelta(unittest.TestCase):
    def setUp(self):
        self.a, self.b = bytes(32), bytes(range(32))
        self.base = d.raw_snapshot(self.a, bytes(d.SIZE))

    def test_exact_zero_sparse_dense_and_partial_last_block(self):
        payload = bytearray(d.SIZE)
        payload[0] = 3
        payload[-1] = 1
        for data in (bytes(d.SIZE), payload, random.Random(42).randbytes(d.SIZE)):
            target = d.raw_snapshot(self.b, bytes(data))
            delta = d.make_delta(self.base, self.a, target, self.b)
            self.assertEqual(d.restore(self.base, self.a, delta, self.b), target)
            self.assertLessEqual(len(delta), d.HEADER + d.HASH + d.BLOCKS + d.SIZE)
            if not any(data):
                self.assertEqual(len(delta), d.HEADER + d.HASH + d.BLOCKS)

    def test_rejects_wrong_inputs_and_damaged_stream(self):
        target = d.raw_snapshot(self.b, bytes(d.SIZE))
        delta = d.make_delta(self.base, self.a, target, self.b)
        tag = d.HEADER + d.HASH
        for bad in (b'', delta[:-1], delta + b'x', delta[:tag] + b'\x08' + delta[tag + 1:],
                    delta[:tag] + bytes([1, 2, 0, 1, 0, 1]) + delta[tag+1:],
                    delta[:37] + bytes([delta[37] ^ 1]) + delta[38:]):
            with self.assertRaises(ValueError):
                d.restore(self.base, self.a, bad, self.b)
        for previous, base_id, target_id in (
            (self.base, self.b, self.b), (self.base, self.a, self.a),
            (self.base[:-1] + b'X', self.a, self.b),
            (d.raw_snapshot(self.a, bytes([1]) * d.SIZE), self.a, self.b),
            (delta, self.b, self.b),
        ):
            with self.assertRaises(ValueError):
                d.restore(previous, base_id, delta, target_id)

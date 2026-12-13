from itertools import product
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "examples/python"))
from bwt import forward, inverse, mtf, LIMIT


def table_oracle(last, row):
    if not last:
        return b""
    table = [b""] * len(last)
    for _ in last:
        table = sorted(bytes([b]) + suffix for b, suffix in zip(last, table))
    return table[row]


class BlockTests(unittest.TestCase):
    def test_exhaustive_and_full_byte_alphabet(self):
        for n in range(8):
            for word in product([0, 65, 255], repeat=n):
                data = bytes(word)
                last, row = forward(data)
                self.assertEqual(mtf(mtf(last), True), last)
                self.assertEqual(inverse(last, row), data)
                self.assertEqual(table_oracle(last, row), data)
        data = bytes(range(256))
        last, row = forward(data)
        self.assertEqual(inverse(mtf(mtf(last), True), row), data)

    def test_conventions_and_bounds(self):
        self.assertEqual(forward(b"banana"), (b"nnbaaa", 3))
        self.assertEqual(forward(b"abab"), (b"bbaa", 0))
        for last, row in [(b"", 1), (b"x", 1), (b"x", -1)]:
            with self.assertRaises(ValueError):
                inverse(last, row)
        with self.assertRaises(ValueError):
            forward(bytes(LIMIT+1))
        with self.assertRaises(ValueError):
            mtf(bytes(LIMIT+1), True)

import itertools
import json
import math
from pathlib import Path
import random
import unittest
import zlib

from labs import word_algorithms as w


class WordTests(unittest.TestCase):
    def test_interpretation(self):
        self.assertEqual([w.signed_byte(x) for x in range(256)],
                         [int.from_bytes(bytes([x]), "big", signed=True) for x in range(256)])

    def test_isolation(self):
        for n in range(4096):
            expected = next((1 << i for i in range(32) if n & (1 << i)), 0)
            self.assertEqual(w.isolate_low_u32(n), expected)
        self.assertEqual(w.isolate_low_u32(1 << 31), 1 << 31)

    def test_alignment_and_bounds(self):
        for a, n in itertools.product((1, 2, 4, 16, 64), range(128)):
            self.assertEqual(w.align_up_u32(n, a), ((n + a - 1) // a) * a)
        self.assertIsNone(w.align_up_u32(w.MASK32, 16))
        self.assertIsNone(w.align_up_u32(2, 3))
        for a, b in [((-8,21),(-5,7)), ((-8,-1),(-5,-2)), ((1,4),(7,9))]:
            products = [x*y for x in range(a[0], a[1]+1) for y in range(b[0], b[1]+1)]
            self.assertEqual(w.product_bounds(a,b), (min(products),max(products)))

    def test_popcount_and_lane_search(self):
        rng = random.Random(44)
        for word in [0, 0x01010100, w.MASK32] + [rng.getrandbits(32) for _ in range(1024)]:
            self.assertEqual(w.count_sparse_u32(word), word.bit_count())
            data = word.to_bytes(4, "little")
            for needle in (0, 255, data[2], rng.getrandbits(8)):
                self.assertEqual(w.contains_byte_u32(word, needle), needle in data)

    def test_transpose_and_product(self):
        for row, col in itertools.product(range(4), repeat=2):
            self.assertEqual(w.transpose4(1 << (4*row+col)), 1 << (4*col+row))
        rng = random.Random(8)
        for a,b in [(65535,65535)] + [(rng.getrandbits(16),rng.getrandbits(16)) for _ in range(1024)]:
            self.assertEqual(w.multiply16(a,b), a*b)

    def test_divisions(self):
        candidates = [0,1,2,13,1<<31,w.MASK32-1,w.MASK32]
        for n,d in itertools.product(candidates, candidates[1:]):
            self.assertEqual(w.divide_u32(n,d), divmod(n,d))
        with self.assertRaises(ValueError):
            w.divide_u32(1,0)
        for n in range(256):
            self.assertEqual(w.div10_byte(n), n//10)

    def test_root_and_negabinary(self):
        for k in [1,2,99,65535]:
            for n in [k*k-1,k*k,k*k+1,w.MASK32]:
                self.assertEqual(w.sqrt_u32(n), math.isqrt(n))
        for n in [-(1<<31),(1<<31)-1,*range(-100,101)]:
            digits = w.negabinary(n)
            self.assertEqual(sum(int(bit)*(-2)**i for i,bit in enumerate(reversed(digits))),n)
            self.assertTrue(digits == "0" or digits.startswith("1"))

    def test_gray_and_crc(self):
        codes = [w.gray(n) for n in range(256)]
        for n,g in enumerate(codes):
            self.assertEqual(w.ungray(g), n)
            self.assertEqual((g ^ codes[(n+1)%256]).bit_count(),1)
        for data in (b"", b"123456789", bytes(range(256)), b"\x00\xff" * 129):
            self.assertEqual(w.crc32(data), zlib.crc32(data))

    def test_secded_exhaustive(self):
        for n in range(16):
            clean = w.encode_nibble(n)
            self.assertEqual(w.decode_nibble(clean),(n,"clean"))
            for b in range(8):
                self.assertEqual(w.decode_nibble(clean^(1<<b)),(n,"corrected"))
            for a,b in itertools.combinations(range(8),2):
                self.assertEqual(w.decode_nibble(clean^(1<<a)^(1<<b)),(None,"double"))

    def test_hilbert(self):
        self.assertEqual([w.hilbert_xy(1,d) for d in range(4)],[(0,0),(0,1),(1,1),(1,0)])
        for order in range(6):
            side = 1 << order
            seq = [w.hilbert_xy(order,d) for d in range(side*side)]
            self.assertEqual(set(seq), set(itertools.product(range(side),repeat=2)))
            for (x,y),(a,b) in zip(seq,seq[1:]):
                self.assertEqual(abs(x-a)+abs(y-b),1)
        with self.assertRaises(ValueError):
            w.hilbert_xy(2,16)

    def test_float_key_and_prime(self):
        order = [0xff7fffff,0xbf800000,0x80000001,0x80000000,0,1,0x3f800000,0x7f7fffff]
        keys = [w.float_key(x) for x in order]
        self.assertEqual(keys,sorted(set(keys)))
        for bits in (0x7f800000,0x7fc00000,0xff800000):
            with self.assertRaises(ValueError):
                w.float_key(bits)
        prime = [True]*3000
        prime[0:2] = [False,False]
        for d in range(2, math.isqrt(len(prime))+1):
            if prime[d]:
                for j in range(d*d,len(prime),d):
                    prime[j] = False
        self.assertEqual([w.is_prime(i) for i in range(len(prime))], prime)

    def test_catalog_matches_notes(self):
        root = Path(__file__).resolve().parents[1]
        book = json.loads((root/"chapters.json").read_text())
        chapters = [c for p in book["parts"] for s in p["sections"] for c in s["chapters"]]
        self.assertEqual([c["number"] for c in chapters],list(range(1,19)))
        self.assertEqual(len(book["modules"]),6)
        all_ids = [e["id"] for e in chapters + book["modules"]]
        self.assertEqual(len(all_ids),len(set(all_ids)))
        for c in chapters:
            heading = (root/c["path"]).read_text().splitlines()[0]
            self.assertEqual(heading,f'# {c["number"]} · {c["title"]}')

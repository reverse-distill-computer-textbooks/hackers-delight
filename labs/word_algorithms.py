"""Unsigned word algorithms with explicit widths. Original teaching code."""

MASK32 = (1 << 32) - 1
H_DATA = (3, 5, 6, 7)


def signed_byte(word):
    word &= 0xff
    return word - 256 if word & 128 else word


def isolate_low_u32(word):
    word &= MASK32
    return word & ((-word) & MASK32)


def align_up_u32(word, alignment):
    if not (0 <= word <= MASK32 and 0 < alignment <= MASK32):
        return None
    if alignment & (alignment - 1):
        return None
    result = word + ((-word) & (alignment - 1))
    return result if result <= MASK32 else None


def product_bounds(a, b):
    """Inclusive endpoint ranges; inputs must be ordered."""
    if a[0] > a[1] or b[0] > b[1]:
        raise ValueError("reversed bounds")
    products = [x * y for x in a for y in b]
    return min(products), max(products)


def count_sparse_u32(word):
    word &= MASK32
    count = 0
    while word:
        word &= word - 1
        count += 1
    return count


def contains_byte_u32(word, target):
    if not 0 <= target <= 255:
        raise ValueError("target is not a byte")
    x = (word & MASK32) ^ (target * 0x01010101)
    return bool((((x - 0x01010101) & MASK32) & ~x) & 0x80808080)


def transpose4(packed):
    """Four contiguous 4-bit rows, row zero in the lowest nibble."""
    out = 0
    for row in range(4):
        for col in range(4):
            bit = (packed >> (4 * row + col)) & 1
            out |= bit << (4 * col + row)
    return out


def multiply16(a, b):
    if not (0 <= a < 65536 and 0 <= b < 65536):
        raise ValueError("expected unsigned 16-bit inputs")
    a0, a1 = a & 255, a >> 8
    b0, b1 = b & 255, b >> 8
    return a0 * b0 + ((a0 * b1 + a1 * b0) << 8) + ((a1 * b1) << 16)


def divide_u32(n, d):
    if not (0 <= n <= MASK32 and 0 < d <= MASK32):
        raise ValueError("expected 32-bit unsigned inputs and nonzero divisor")
    q = r = 0
    for i in range(31, -1, -1):
        r = (r << 1) | ((n >> i) & 1)
        if r >= d:
            r -= d
            q |= 1 << i
    return q, r


def div10_byte(n):
    if not 0 <= n <= 255:
        raise ValueError("byte out of range")
    return n * 205 >> 11


def sqrt_u32(n):
    if not 0 <= n <= MASK32:
        raise ValueError("expected an unsigned 32-bit input")
    lo, hi = 0, 65536
    while hi - lo > 1:
        mid = (lo + hi) // 2
        if mid <= n // mid:
            lo = mid
        else:
            hi = mid
    return lo


def negabinary(n):
    if n == 0:
        return "0"
    digits = []
    while n:
        bit = n & 1
        digits.append(str(bit))
        n = (n - bit) // -2
    return "".join(reversed(digits))


def gray(n):
    if not 0 <= n <= MASK32:
        raise ValueError("expected an unsigned 32-bit input")
    return n ^ (n >> 1)


def ungray(code):
    if not 0 <= code <= MASK32:
        raise ValueError("expected an unsigned 32-bit input")
    n = 0
    while code:
        n ^= code
        code >>= 1
    return n


def crc32(data):
    state = MASK32
    for byte in data:
        state ^= byte
        for _ in range(8):
            low = state & 1
            state >>= 1
            if low:
                state ^= 0xedb88320
    return state ^ MASK32


def encode_nibble(n):
    code = sum(((n >> i) & 1) << (pos - 1) for i, pos in enumerate(H_DATA))
    for p in (1, 2, 4):
        parity = sum((code >> (pos - 1)) & 1 for pos in range(1, 8) if pos & p) & 1
        code |= parity << (p - 1)
    return code | ((code.bit_count() & 1) << 7)


def decode_nibble(code):
    syndrome = 0
    for pos in range(1, 8):
        if code & (1 << (pos - 1)):
            syndrome ^= pos
    odd = code.bit_count() & 1
    if syndrome and not odd:
        return None, "double"
    if odd:
        code ^= 1 << ((syndrome or 8) - 1)
    n = sum(((code >> (pos - 1)) & 1) << i for i, pos in enumerate(H_DATA))
    return n, "corrected" if odd else "clean"


def hilbert_xy(order, distance):
    if not 0 <= order <= 15 or not 0 <= distance < 1 << (2 * order):
        raise ValueError("outside supported square")
    x = y = 0
    scale = 1
    for _ in range(order):
        rx = (distance >> 1) & 1
        ry = (distance ^ rx) & 1
        if not ry:
            if rx:
                x, y = scale - 1 - x, scale - 1 - y
            x, y = y, x
        x += scale * rx
        y += scale * ry
        scale <<= 1
        distance >>= 2
    return x, y


def float_key(bits):
    if not 0 <= bits <= MASK32:
        raise ValueError("expected a binary32 word")
    if bits & 0x7f800000 == 0x7f800000:
        raise ValueError("the finite key excludes infinities and NaNs")
    return (bits ^ MASK32) if bits & 0x80000000 else (bits ^ 0x80000000)


def is_prime(n):
    if n < 2:
        return False
    if n % 2 == 0:
        return n == 2
    d = 3
    while d <= n // d:
        if n % d == 0:
            return False
        d += 2
    return True


def demo():
    print("01 signed byte:", signed_byte(0xf6))
    print("02 isolate:", isolate_low_u32(0xb0))
    print("03 alignment:", align_up_u32(0x1039, 16))
    low, high = product_bounds((-8, 21), (-5, 7))
    print("04 product bounds:", low, high)
    print("05 population:", count_sparse_u32(0xb5))
    print("06 contains 0x2c:", int(contains_byte_u32(0x112c3344, 0x2c)))
    print(f"07 transpose: {transpose4(0x2014):04x}")
    print(f"08 limb product: {multiply16(0x1ff, 0x102):08x}")
    q, r = divide_u32(13, 3)
    print("09 divide:", q, r)
    print("10 divide by 10:", div10_byte(239), div10_byte(240))
    print("11 integer sqrt:", sqrt_u32(80), sqrt_u32(81))
    print("12 negabinary:", negabinary(-5))
    print("13 Gray:", gray(8), ungray(gray(8)))
    print(f"14 CRC-32: {crc32(b'123456789'):08x}")
    n, status = decode_nibble(encode_nibble(9) ^ (1 << 4))
    print("15 SECDED:", n, status)
    print("16 Hilbert:", *hilbert_xy(2, 4))
    print(f"17 finite float key: {float_key(0xbf800000):08x}")
    print("18 prime:", int(is_prime(7)), int(is_prime(49)))


if __name__ == "__main__":
    demo()

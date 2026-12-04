//! Original fixed-width word algorithms, using only the standard library.

pub fn signed_byte(word: u8) -> i8 {
    i8::from_ne_bytes([word])
}

pub fn isolate_low(word: u32) -> u32 {
    word & word.wrapping_neg()
}

pub fn align_up(word: u32, alignment: u32) -> Option<u32> {
    if !alignment.is_power_of_two() {
        return None;
    }
    word.checked_add(word.wrapping_neg() & (alignment - 1))
}

pub fn product_bounds(a: (i32, i32), b: (i32, i32)) -> Option<(i64, i64)> {
    if a.0 > a.1 || b.0 > b.1 {
        return None;
    }
    let products =
        [(a.0, b.0), (a.0, b.1), (a.1, b.0), (a.1, b.1)].map(|(x, y)| i64::from(x) * i64::from(y));
    Some((*products.iter().min()?, *products.iter().max()?))
}

pub fn count_sparse(mut word: u32) -> u32 {
    let mut count = 0;
    while word != 0 {
        word &= word - 1;
        count += 1;
    }
    count
}

pub fn contains_byte(word: u32, target: u8) -> bool {
    let x = word ^ (u32::from(target) * 0x01010101);
    x.wrapping_sub(0x01010101) & !x & 0x80808080 != 0
}

pub fn transpose4(packed: u16) -> u16 {
    let mut out = 0;
    for row in 0..4 {
        for col in 0..4 {
            out |= ((packed >> (4 * row + col)) & 1) << (4 * col + row);
        }
    }
    out
}

pub fn multiply16(a: u16, b: u16) -> u32 {
    let (a0, a1) = (u32::from(a & 255), u32::from(a >> 8));
    let (b0, b1) = (u32::from(b & 255), u32::from(b >> 8));
    a0 * b0 + ((a0 * b1 + a1 * b0) << 8) + ((a1 * b1) << 16)
}

pub fn divide(n: u32, d: u32) -> Option<(u32, u32)> {
    if d == 0 {
        return None;
    }
    let mut q = 0;
    let mut r = 0u64;
    let divisor = u64::from(d);
    for i in (0..32).rev() {
        r = (r << 1) | u64::from((n >> i) & 1);
        if r >= divisor {
            r -= divisor;
            q |= 1 << i;
        }
    }
    Some((q, r as u32))
}

pub fn div10_byte(n: u8) -> u8 {
    ((205 * u16::from(n)) >> 11) as u8
}

pub fn sqrt(n: u32) -> u32 {
    let (mut lo, mut hi) = (0, 65536);
    while hi - lo > 1 {
        let mid = (lo + hi) / 2;
        if mid <= n / mid {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo
}

pub fn negabinary(n: i32) -> String {
    let mut x = i64::from(n);
    if x == 0 {
        return "0".to_string();
    }
    let mut digits = Vec::new();
    while x != 0 {
        let bit = x & 1;
        digits.push(if bit == 0 { '0' } else { '1' });
        x = (x - bit) / -2;
    }
    digits.into_iter().rev().collect()
}

pub fn gray(n: u32) -> u32 {
    n ^ (n >> 1)
}

pub fn ungray(mut code: u32) -> u32 {
    let mut n = 0;
    while code != 0 {
        n ^= code;
        code >>= 1;
    }
    n
}

pub fn crc32(data: &[u8]) -> u32 {
    let mut state = u32::MAX;
    for &byte in data {
        state ^= u32::from(byte);
        for _ in 0..8 {
            let low = state & 1;
            state >>= 1;
            if low != 0 {
                state ^= 0xedb88320;
            }
        }
    }
    !state
}

const DATA: [u8; 4] = [3, 5, 6, 7];

pub fn encode_nibble(n: u8) -> u8 {
    let mut code = 0u8;
    for (i, position) in DATA.into_iter().enumerate() {
        code |= ((n >> i) & 1) << (position - 1);
    }
    for p in [1, 2, 4] {
        let mut parity = 0;
        for pos in 1..=7 {
            if pos & p != 0 {
                parity ^= (code >> (pos - 1)) & 1;
            }
        }
        code |= parity << (p - 1);
    }
    code | (((code.count_ones() & 1) as u8) << 7)
}

#[derive(Debug, PartialEq, Eq)]
pub enum Decode {
    Clean(u8),
    Corrected(u8),
    DoubleError,
}

pub fn decode_nibble(mut code: u8) -> Decode {
    let mut syndrome = 0;
    for pos in 1..=7 {
        if code & (1 << (pos - 1)) != 0 {
            syndrome ^= pos;
        }
    }
    let odd = code.count_ones() % 2 != 0;
    if syndrome != 0 && !odd {
        return Decode::DoubleError;
    }
    if odd {
        let pos = if syndrome == 0 { 8 } else { syndrome };
        code ^= 1 << (pos - 1);
    }
    let mut n = 0;
    for (i, pos) in DATA.into_iter().enumerate() {
        n |= ((code >> (pos - 1)) & 1) << i;
    }
    if odd {
        Decode::Corrected(n)
    } else {
        Decode::Clean(n)
    }
}

pub fn hilbert_xy(order: u32, mut distance: u32) -> Option<(u32, u32)> {
    if order > 15 || distance >= 1 << (2 * order) {
        return None;
    }
    let (mut x, mut y, mut scale) = (0, 0, 1);
    for _ in 0..order {
        let rx = (distance >> 1) & 1;
        let ry = (distance ^ rx) & 1;
        if ry == 0 {
            if rx == 1 {
                (x, y) = (scale - 1 - x, scale - 1 - y);
            }
            (x, y) = (y, x);
        }
        x += scale * rx;
        y += scale * ry;
        scale <<= 1;
        distance >>= 2;
    }
    Some((x, y))
}

pub fn float_key(bits: u32) -> Option<u32> {
    if bits & 0x7f800000 == 0x7f800000 {
        return None;
    }
    Some(if bits & 0x80000000 != 0 {
        !bits
    } else {
        bits ^ 0x80000000
    })
}

pub fn is_prime(n: u32) -> bool {
    if n < 2 {
        return false;
    }
    if n % 2 == 0 {
        return n == 2;
    }
    let mut d = 3;
    while d <= n / d {
        if n % d == 0 {
            return false;
        }
        d += 2;
    }
    true
}

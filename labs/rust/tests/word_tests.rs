use std::collections::HashSet;
use word_labs::*;

#[test]
fn widths_and_isolation() {
    for n in 0..=255u8 {
        assert_eq!(
            i16::from(signed_byte(n)),
            i16::from(n) - if n >= 128 { 256 } else { 0 }
        );
    }
    for n in 0..4096 {
        assert_eq!(
            isolate_low(n),
            (0..32)
                .map(|i| 1u32 << i)
                .find(|&bit| n & bit != 0)
                .unwrap_or(0)
        );
    }
    assert_eq!(isolate_low(1 << 31), 1 << 31);
}

#[test]
fn alignment_and_product_bounds() {
    for a in [1u32, 2, 4, 16, 64] {
        for n in 0..128u32 {
            assert_eq!(align_up(n, a), Some(n.div_ceil(a) * a));
        }
    }
    assert_eq!(align_up(u32::MAX, 16), None);
    assert_eq!(align_up(2, 3), None);
    assert_eq!(align_up(2, 0), None);
    assert_eq!(product_bounds((-8, 21), (-5, 7)), Some((-105, 147)));
    assert_eq!(product_bounds((9, 2), (-5, 7)), None);
    assert_eq!(
        product_bounds((i32::MIN, i32::MAX), (i32::MIN, i32::MAX)),
        Some((i64::from(i32::MIN) * i64::from(i32::MAX), 1i64 << 62))
    );
}

#[test]
fn counts_and_byte_lanes() {
    let words = [0u32, 0x01010100, u32::MAX]
        .into_iter()
        .chain((0..1024u32).map(|x| x.wrapping_mul(0x9e3779b9)));
    for word in words {
        assert_eq!(count_sparse(word), word.count_ones());
        let bytes = word.to_le_bytes();
        for target in [0, 255, bytes[2], bytes[1] ^ 0x9a] {
            assert_eq!(contains_byte(word, target), bytes.contains(&target));
        }
    }
}

#[test]
fn transpose_and_limb_multiply() {
    for row in 0..4 {
        for col in 0..4 {
            assert_eq!(transpose4(1 << (4 * row + col)), 1 << (4 * col + row));
        }
    }
    for a in [0u16, 1, 255, 256, 511, 32767, 65535] {
        for b in (0..=u16::MAX).step_by(31) {
            assert_eq!(multiply16(a, b), u32::from(a) * u32::from(b));
        }
    }
    assert_eq!(multiply16(u16::MAX, u16::MAX), 0xfffe0001);
}

#[test]
fn division_and_magic() {
    assert_eq!(divide(1, 0), None);
    let items = [0, 1, 2, 13, 1 << 31, u32::MAX - 1, u32::MAX];
    for n in items {
        for &d in &items[1..] {
            assert_eq!(divide(n, d), Some((n / d, n % d)));
        }
    }
    for n in 0..=255u8 {
        assert_eq!(div10_byte(n), n / 10);
    }
}

#[test]
fn integer_root_and_negabinary() {
    for n in [
        0u32,
        1,
        2,
        80,
        81,
        82,
        65535 * 65535 - 1,
        65535 * 65535,
        65535 * 65535 + 1,
        u32::MAX,
    ] {
        let r = u64::from(sqrt(n));
        assert!(r * r <= u64::from(n) && (r + 1) * (r + 1) > u64::from(n));
    }
    for n in [i32::MIN, i32::MAX].into_iter().chain(-100..=100) {
        let digits = negabinary(n);
        let value = digits
            .bytes()
            .fold(0i64, |value, byte| value * -2 + i64::from(byte - b'0'));
        assert_eq!(value, i64::from(n));
        assert!(digits == "0" || digits.starts_with('1'));
    }
}

#[test]
fn gray_and_crc() {
    for n in 0..256 {
        assert_eq!(ungray(gray(n)), n);
        assert_eq!((gray(n) ^ gray((n + 1) % 256)).count_ones(), 1);
    }
    assert_eq!(crc32(b""), 0);
    assert_eq!(crc32(b"123456789"), 0xcbf43926);
    assert_eq!(crc32(&(0..=255u8).collect::<Vec<_>>()), 0x29058c73);
}

#[test]
fn exhaustive_secded() {
    for n in 0..16 {
        let code = encode_nibble(n);
        assert_eq!(decode_nibble(code), Decode::Clean(n));
        for a in 0..8 {
            assert_eq!(decode_nibble(code ^ (1 << a)), Decode::Corrected(n));
            for b in a + 1..8 {
                assert_eq!(
                    decode_nibble(code ^ (1 << a) ^ (1 << b)),
                    Decode::DoubleError
                );
            }
        }
    }
}

#[test]
fn hilbert_coverage_and_adjacency() {
    let order1 = (0..4)
        .map(|d| hilbert_xy(1, d).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(order1, [(0, 0), (0, 1), (1, 1), (1, 0)]);
    for k in 0..6 {
        let side = 1 << k;
        let seq = (0..side * side)
            .map(|d| hilbert_xy(k, d).unwrap())
            .collect::<Vec<_>>();
        assert_eq!(
            seq.iter().copied().collect::<HashSet<_>>().len(),
            (side * side) as usize
        );
        assert!(seq.iter().all(|&(x, y)| x < side && y < side));
        assert!(seq
            .windows(2)
            .all(|p| p[0].0.abs_diff(p[1].0) + p[0].1.abs_diff(p[1].1) == 1));
    }
    assert_eq!(hilbert_xy(2, 16), None);
}

#[test]
fn finite_keys_and_primes() {
    let bits = [
        0xff7fffff, 0xbf800000, 0x80000001, 0x80000000, 0, 1, 0x3f800000, 0x7f7fffff,
    ];
    let keys = bits.map(|b| float_key(b).unwrap());
    assert!(keys.windows(2).all(|p| p[0] < p[1]));
    assert_eq!(float_key(f32::INFINITY.to_bits()), None);
    assert_eq!(float_key(f32::NAN.to_bits()), None);
    let mut sieve = [true; 3000];
    sieve[0] = false;
    sieve[1] = false;
    for d in 2..=54 {
        if sieve[d] {
            for j in (d * d..sieve.len()).step_by(d) {
                sieve[j] = false;
            }
        }
    }
    for (n, expected) in sieve.into_iter().enumerate() {
        assert_eq!(is_prime(n as u32), expected);
    }
}

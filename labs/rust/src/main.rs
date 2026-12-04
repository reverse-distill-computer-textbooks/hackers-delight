use word_labs::*;

fn main() {
    println!("01 signed byte: {}", signed_byte(0xf6));
    println!("02 isolate: {}", isolate_low(0xb0));
    println!("03 alignment: {}", align_up(0x1039, 16).unwrap());
    let (lo, hi) = product_bounds((-8, 21), (-5, 7)).unwrap();
    println!("04 product bounds: {lo} {hi}");
    println!("05 population: {}", count_sparse(0xb5));
    println!(
        "06 contains 0x2c: {}",
        u8::from(contains_byte(0x112c3344, 0x2c))
    );
    println!("07 transpose: {:04x}", transpose4(0x2014));
    println!("08 limb product: {:08x}", multiply16(0x1ff, 0x102));
    let (q, r) = divide(13, 3).unwrap();
    println!("09 divide: {q} {r}");
    println!("10 divide by 10: {} {}", div10_byte(239), div10_byte(240));
    println!("11 integer sqrt: {} {}", sqrt(80), sqrt(81));
    println!("12 negabinary: {}", negabinary(-5));
    println!("13 Gray: {} {}", gray(8), ungray(gray(8)));
    println!("14 CRC-32: {:08x}", crc32(b"123456789"));
    if let Decode::Corrected(n) = decode_nibble(encode_nibble(9) ^ (1 << 4)) {
        println!("15 SECDED: {n} corrected");
    } else {
        panic!("expected a corrected single error");
    }
    let (x, y) = hilbert_xy(2, 4).unwrap();
    println!("16 Hilbert: {x} {y}");
    println!(
        "17 finite float key: {:08x}",
        float_key(0xbf800000).unwrap()
    );
    println!(
        "18 prime: {} {}",
        u8::from(is_prime(7)),
        u8::from(is_prime(49))
    );
}

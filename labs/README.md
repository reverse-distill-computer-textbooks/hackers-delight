# Python and Rust labs

One original model for each of the 18 chapters. The models use the standard library only. Python shows where to mask or reject unbounded integers; Rust shows explicit machine widths and where to widen before arithmetic.

| Chapter | Side-by-side experiment |
| --- | --- |
| 1–4 | Interpret a two's-complement byte; isolate a low bit; check alignment; compute product bounds |
| 5–8 | Count set bits; find a byte; transpose packed rows; assemble a full product |
| 9–12 | Restore a quotient and remainder; prove the byte reciprocal; find an exact integer root; encode base −2 |
| 13–15 | Walk Gray transitions; compare CRC-32 with an independent reference; inject single and double SECDED faults |
| 16–18 | Check Hilbert adjacency; order finite float encodings; compare trial division with a sieve |

From the repository root with Python 3.10+ and stable Rust:

```sh
python3 labs/word_algorithms.py
cargo run --quiet --locked --manifest-path labs/rust/Cargo.toml
python3 -m unittest discover -s tests -v
cargo test --locked --manifest-path labs/rust/Cargo.toml
python3 labs/check_parity.py
```

Try changing the first bit of the CRC's initial state, dropping the carry width in division, or changing the SECDED double-error branch. Predict which tests reject your change. Matching the two demos is only a smoke test: the unit tests check separate reference results and boundary cases.

See [Python source](./word_algorithms.py) and [Rust source](./rust/src/lib.rs). These are teaching models, not promises of timing, cryptographic security, or suitability for a specific device.

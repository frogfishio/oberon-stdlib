# Bits acceptance tests

Run the public clients from the repository root with each compiler.

```sh
bosun bits std=$CAPTAIN/std debug=$OBERON_DEBUG release=$OBERON_RELEASE \
  gritpack=$GRITPACK scratch=$TMPDIR
```

The check (`tests/bits/check.capt`) stages the platform package for Bits.U64.

1. Visit all 64 positions. Check idempotent set and clear, double toggle
   and population of the complement. For all 4,096 single-bit and count
   pairs, check membership, both zero-filling shifts and both rotation
   directions, including inverse rotations into the same variable.
2. Cross every start and count in −1 through 65 plus both INTEGER
   extremes. For all 4,761 pairs, verify status. For the 2,145 valid
   ranges check all 64 output bits and population, plus leading and
   trailing counts for nonempty ranges. Invalid ranges preserve a sentinel.
3. At −1, 64, 65 and both INTEGER extremes, check that all indexed
   operations, shifts and rotations fail without changing their outputs.
   Test both BOOLEAN sentinels. Confirm zero has 64 leading and trailing
   zeros and the sign bit alone shifts right by 63 to give 1.
4. A second native client checks 256 mixed-word cases. The generator (`tests/bits/vectors/vectors.capt`) calculates
   expectations with unsigned arithmetic, explicit 64-bit truncation,
   bit lengths and binary strings. At every count use both alternating
   patterns and two deterministic pseudorandom inputs.

5. A third client imports Bits.U64 and is built heap-free with and
   without optimization. For 356 unsigned pairs the generator computes the five
   checked operations with unbounded integers and an explicit range test,
   the three wrapping operations and MultiplyHigh by reduction modulo
   2^64, and the three orderings. Failures must preserve a sentinel. The
   pairs cross 14 edges, including 0, 2^32 ± 1, 2^63 ± 1 and 2^64 − 1,
   with 160 seeded pairs whose magnitudes vary over all 64 bit lengths, so
   every Divide branch runs. Every distinct value checks both bit
   conversions and both checked value conversions. For the edges and every
   eighth further value (52 words), all 64 counts of Bits.RotateLeft and
   RotateRight must equal SYSTEM.ROL64 and ROR64, and SYSTEM must reduce
   the count modulo 64. The generated checks are split into short
   procedures so the optimized build stays fast.
6. FNV-1a 64 written with WrapMultiply must reproduce the published
   values for "", "a" and "foobar" and a 64-byte sequence.
7. Passing an INTEGER literal where Bits.U64 expects UINT64 must fail to
   compile with "expected UINT64 expression, found INTEGER".

Coverage is exhaustive over positions, legal counts and contiguous mask
ranges. Mixed and unsigned words are sampled from the 64-bit value space.

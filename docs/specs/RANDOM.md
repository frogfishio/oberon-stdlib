# Random

Use for repeatable simulations, sample data and tests. Never generate
secrets with this module. No entropy source or implicit clock seed is used.

## Public contract

- State is an opaque, caller-owned record. Assignment copies the stream at
  its current position. A fresh zero-initialized record behaves like seed 0.
- Seed(VAR state, seed) resets a stream using all 64 bits of any INTEGER.
- Next(VAR state) returns an INTEGER from 0 through 9223372036854775807.
- Below(VAR state, bound, VAR value) selects from [0, bound). Any positive
  INTEGER works. One consumes a draw and returns zero. A nonpositive bound
  returns FALSE without changing either state or value.
- Shuffle(VAR state, VAR items) permutes an open INTEGER array in place.
  ShuffleBytes does the same for BYTE. Both use descending Fisher–Yates,
  choosing j with Below(i) for i from length down through 2 and exchanging
  positions j and i−1. A singleton consumes no draws. To randomize records,
  shuffle an array of their indices.

All operations use constant extra space and no heap allocation. A bounded
draw may retry. No hard latency limit is promised.

## Version 1 replay specification

Use [Blackman and Vigna’s xoshiro128++ 1.0](https://prng.di.unimi.it/xoshiro128plusplus.c).
The seed expansion and output packing below are library conventions.
Initialize the four unsigned 32-bit words to the low and high halves of the
two’s-complement seed followed by 2654435769 and 3144134277. Discard 16
steps. For each Next, concatenate two successive 32-bit outputs, first
word high, and discard the least significant bit of the combined value.

For bound b, discard values below 2^63 mod b, then take the remainder
modulo b. The accepted interval has a length divisible by b, so every
residue has the same number of representatives. This removes reduction
bias under uniform input. The implementation computes the threshold from
the maximum signed integer to avoid overflow.

The 32-bit words are computed with ordinary checked INTEGER arithmetic and
explicit masks, never wrapping. SYSTEM.ADD32 and ROL32 would produce the
same words but would make Random depend on the platform package, so the
module keeps the portable form. Secure entropy belongs to Crypto.

Replay requires the same Version, seed and order of operations including
bounds and shuffle lengths. Changing any of these algorithm rules requires
a new version. See [acceptance vectors](RANDOM-TESTS.md).

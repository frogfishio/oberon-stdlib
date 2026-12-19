# Bits

Width is 64. All operations interpret INTEGER as a two’s-complement
word. Bit 0 is least significant and setting bit 63 makes a word negative.
No operation allocates. Checked calls return BOOLEAN and leave the
destination unchanged on failure.

## Tests and updates

Test(word, index, present) writes a BOOLEAN. A successful call with a clear
bit writes FALSE. An invalid index returns FALSE and leaves present alone.
Set(word, index), Clear(word, index) and Toggle(word, index) update their
first argument in place. Setting an already set bit and clearing an already
clear bit both succeed. All indexes must be in 0 through 63.

## Masks and movement

- Mask(start, count, result) sets exactly the bits in [start, start + count)
  and clears all others. Require 0 ≤ start ≤ 64 and 0 ≤ count ≤ 64 − start.
  Mask(64, 0, result) writes zero. Mask(0, 64, result) writes −1.
- ShiftLeft, ShiftRight, RotateLeft and RotateRight take (word, count,
  result). All require 0 ≤ count < 64, including for negative words.
  Zero copies the input. Passing the same variable for word and result
  is supported.
- Both shifts discard outgoing bits and fill with zeros. Use the language
  intrinsic ASR when sign extension is wanted. Rotations move outgoing
  bits to the other end.

## Counts

PopCount(word) returns the number of set bits. LeadingZeros(word) counts
from bit 63 and TrailingZeros(word) from bit 0. Each returns an INTEGER
between 0 and 64 inclusive. The zero word gives 0, 64 and 64 respectively.

## Unsigned words: Bits.U64

UINT64 is the compiler's native unsigned word. It has comparisons but no
ordinary arithmetic. Bits.U64 supplies checked and explicitly modular
operations so callers never import SYSTEM for them. No operation allocates
or traps. Checked calls return FALSE on overflow or a zero divisor and leave
the destination unchanged. Operands are values, so the destination may
also be an operand.

```oberon
IMPORT U64 := Bits.U64, Binary;
VAR total, field, hash, prime: UINT64; i: INTEGER;
BEGIN
  (* Sum unsigned wire fields and stop on overflow. *)
  IF Binary.ReadU64LE(src, pos, field) & U64.Add(total, field, total) THEN Continue END;
  (* FNV-1a over bytes: modular by definition. *)
  hash := U64.FromWord(-3750763034362895579); prime := U64.FromWord(1099511628211);
  FOR i := 0 TO LEN(data) - 1 DO
    hash := U64.FromWord(ORD(BITS(U64.ToWord(hash)) / BITS(data[i])));
    hash := U64.WrapMultiply(hash, prime)
  END
```

| Call | Contract |
| --- | --- |
| Max | The constant 2^64 − 1. Zero-initialized UINT64 variables hold 0. |
| ToWord(u), FromWord(word) | The same 64 bits as INTEGER or UINT64. FromWord(−1) = Max. Never fail. Use these to apply Bits operations to an unsigned word. |
| FromInteger(x, u), ToInteger(u, x) | Value conversions. Fail for x < 0 or u > 2^63 − 1. |
| Add, Subtract, Multiply (a, b, result) | Fail when the exact result is outside 0 … 2^64 − 1. |
| Divide, Modulo (a, b, result) | Unsigned quotient rounded toward zero and its remainder. Fail only for b = 0. |
| WrapAdd, WrapSubtract, WrapMultiply (a, b) | The exact result reduced modulo 2^64. |
| MultiplyHigh(a, b) | The upper 64 bits of the 128-bit product. With WrapMultiply it gives the full product. |

INTEGER arithmetic stays checked. Wrapping is available only through the
Wrap names and SYSTEM's modular functions. Bits rotations agree with
SYSTEM.ROL64 and ROR64 after ToWord, but Bits refuses counts outside 0 … 63
where SYSTEM reduces them modulo 64. Bits.U64 imports SYSTEM, so a build
needs the compiler platform package, as Binary already does. Bits itself
remains free of SYSTEM and platform dependencies.

See the [native acceptance cases](BITS-TESTS.md).

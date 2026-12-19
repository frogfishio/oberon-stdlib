# Text.Fmt · acceptance cases

[API contract](TEXT-FMT.md) · Bosun runs F01–F36 in `tests/fmt`. F35 uses a disposable copy with a reduced arithmetic bound.

Import F := Text.Fmt and B := Text.Builder. Use the default style unless specified. Run every
checked field vector against both the STRING and builder procedures. Use the same input and style
for both. Quoted spaces are significant. Hex pairs describe exact UTF-8 bytes.

## Shared harness

- Initialize result to "keep". Seed the builder with "é:" and retain a snapshot. Allow exactly
  the expected field's encoded byte count after that prefix. On success require F.Ok, replacement
  of result and one appended field. Compare the full output to independent fixtures. Verify scalar
  length, UTF-8 length, available space, unchanged style and saved snapshot. Repeat with spare room.
- For every nonempty success repeat with one byte too little. Require F.NoSpace and unchanged
  builder. Retry a fitting field immediately. For invalid arguments test a full builder too.
  Require the specified error before capacity checks. On failure preserve result, text, counters,
  limit, prior snapshots and style. Never read an uninitialized output.
- Test real values using exact binary64 fixtures where decimal source conversion could affect
  the answer. Feed extrema and nonfinite values through an approved test facility. No unchecked
  pointer casts. Keep unsupported fixture construction recorded as pending.
  *Reviewed:* the approved facilities are compiler REAL literals (checked against published
  encodings by the math suite), `0.0 / zero` and `1.0 / zero` for NaN and infinities, and in
  test-only clients `SYSTEM.PUTLE`/`GETLE` on a bit-complete cell (DEFINITION §9.2) with the
  platform package. The Text.Real driver (`tests/real/driver`) uses the last one.

## Layout

| ID | Probe | Expected |
|---|---|---|
| F01 | Fresh Style versus Default after populating every field | Both give width 0, Right and 0X. Copying then editing a style leaves the original unchanged. |
| F02 | "ab" with width 5, fill ".", Right, Left and Center | "...ab", "ab..." and ".ab..". |
| F03 | "abc" at widths 0, 2 and 3 | "abc" in all cases. No truncation. |
| F04 | Empty text at widths 0 and 3, default fill | Empty succeeds with no room. Width 3 produces three spaces. |
| F05 | "é" at width 4, default fill | 20 20 20 C3 A9. Four scalars and five bytes. Retry width 0 in four bytes. |
| F06 | "🙂" centered at width 4 with fill "界" | "界🙂界界", four scalars and 13 bytes. |
| F07 | U+0065 followed by U+0301 at width 3 | 20 65 CC 81. Preserve the two input scalars. |
| F08 | Text "a\0b\n" at width 5 | 20 61 00 62 0A. One leading space for the whole field. |
| F09 | Text "-42" at width 6, fill "0", Right | "000-42". The minus sign has no special meaning in text. |
| F10 | Empty text at MaxWidth with fill U+1F642, then 4,097 ASCII letters at width 1 | First yields 4,096 scalars and 16,384 bytes. Second preserves every letter. |

## Integer fields

| ID | Probe | Expected |
|---|---|---|
| F11 | Hex of 48879, 0 and -255 | "beef", "0" and "-ff". Match Int at base 16. |
| F12 | 42 in bases 2, 8, 10, 16 and 36 | "101010", "52", "42", "2a" and "16". |
| F13 | -42 in decimal at width 6, Right with fill "0", then fill "." | "-00042" and "...-42". |
| F14 | -42 with width 6, fill "0", Left then Center | "-42000" and "0-4200". |
| F15 | 48879 at base 16 and -42 at base 10, width 8 with fill "0" | "0000beef" and "-0000042". |
| F16 | Minimum signed INTEGER in bases 2, 10 and 16 | Minus, one and 63 zeroes in binary. Decimal "-9223372036854775808". Hex "-8000000000000000". |
| F17 | Signed extrema, -1, 0, 1 and 35 for each base 2 through 36 | Compare unpadded output to independent digit extraction and Text.Format. Parse back with matching base and recover each value. |

## Fixed decimals

| ID | Probe | Expected |
|---|---|---|
| F18 | 12.5 at 0, 2 and 18 places | "12", "12.50", "12.500000000000000000". |
| F19 | 1.125, 1.375, -1.125 and -1.375 at 2 places | "1.12", "1.38", "-1.12" and "-1.38". |
| F20 | 9.9990234375 at 2 places, 99.5 at 0 places | "10.00" and "100". Measure width after carry. |
| F21 | Positive zero, negative zero and -0.125 at 1 place, then -0.5 at 0 | "0.0", "-0.0", "-0.1" and "-0". |
| F22 | -1.25 at 2 places, width 8, Right and fill "0" | "-0001.25". |
| F23 | Binary64 values immediately below and above 1.125 at 2 places | "1.12" and "1.13". Check exact halfway separately in F19. |
| F24 | Smallest positive subnormal and its negative at 18 places | "0.000000000000000000" and "-0.000000000000000000". |
| F25 | Negative maximum finite binary64 at 18 places | Minus, the decimal expansion of (2^53 − 1) × 2^971, point and 18 zeroes. Exactly 329 ASCII bytes. |
| F26 | Binary64 bit pattern 3FB999999999999A at 18 places | "0.100000000000000006". Format the stored value exactly once. |

## Errors and composition

| ID | Probe | Expected |
|---|---|---|
| F27 | Negative width, MaxWidth + 1 and maximum INTEGER | Negative always returns InvalidWidth. Direct results reject both large widths. Builders accept 4097 if it fits, report NoSpace if short, and TooLarge for maximum INTEGER. Check widths 4095–4097 with four-byte fill, snapshots and exact and one-byte-short budgets. |
| F28 | Alignment -1 and 3 with zero width | InvalidAlign in both cases. |
| F29 | Base 1, 37, minimum and maximum INTEGER | InvalidBase. |
| F30 | Places -1, MaxPlaces + 1 and maximum INTEGER | InvalidPrecision. |
| F31 | Both infinities and a quiet NaN at legal precision | NonFinite. No platform-specific spelling. |
| F32 | Combine invalid width, alignment, precision, infinity and no room. Repair each in order, ending with finite 42 and zero room | InvalidWidth, InvalidAlign, InvalidPrecision, NonFinite and NoSpace. |
| F33 | Append the report example into empty builders of limits 16 and 15 | At 16 obtain "café" plus six spaces plus "12.50". At 15 the second field fails and only "café" plus four spaces remains. |
| F34 | Save a formatted STRING, append the same field, reset builder, overwrite source and change style | Saved result and earlier builder snapshot remain valid across module return. |
| F35 | Reduce the private byte limit to 9 in a disposable workspace | Check product and sum independently. Two four-byte fills and ASCII fit. A two-byte payload or a third fill returns TooLarge before mutation. Also check native maximum INTEGER in F27. |
| F36 | Format 1,000, 10,000 and 100,000 hexadecimal fields of width 8 into a builder with limit 8N | Exactly 8N ASCII bytes for values 0 through N−1. Measure allocation, temporary space and bytes copied. Require linear total work including growth and one final snapshot. |

F18–F26 are the same vectors as X01–X09 of [CONVERSIONS-REAL.md](CONVERSIONS-REAL.md#fixed-places)
and already pass for Text.Real.FixedBytes, which Fixed delegates to. Here they additionally check
layout, padding and builder refusal around that payload.

For Fixed, independently recover the exact rational magnitude from binary64. Multiply its numerator
by ten to the requested power using arbitrary-precision test arithmetic. Divide by the denominator.
Increment the quotient when twice the remainder exceeds the denominator, or on equality when the
quotient is odd. Insert the point and leading zeroes, then restore the original sign bit. Compare
every output digit. Record compiler, runtime, target and fixture support separately from model checks.

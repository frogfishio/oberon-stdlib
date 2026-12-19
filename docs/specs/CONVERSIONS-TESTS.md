# Text.Parse and Text.Format acceptance tests

[Paired API candidate](CONVERSIONS.md) · Decimal, Boolean and explicit-base cases are in tests/parse.
Unsigned cases are in tests/parse-unsigned. Boolean formatting checks remain planned.
The independent oracle is tests/parse/oracle/parse_oracle.capt (unbounded integers).

Use an independent client importing Text.Parse, Text.Format and IO.Fmt. Quoted inputs are test notation.
Start with explicit CHAR arrays and BYTE arrays, then repeat literal tests when supported.
Use 77 for the initial integer, 88 for errorAt and both initial Boolean values on failed parses.
A dash means preserve the original value. MIN and MAX are -9223372036854775808 and 9223372036854775807.
Use safe constructions such as -9223372036854775807 minus 1 when testing the minimum.

## N · Signed integers

For every row test IntegerBase, IntegerBaseBytes and IntegerBaseField. For base 10 also test
Integer, IntegerBytes, IntegerBytesPrefix and IntegerField. Compare each answer to its row independently.
For successful rows check IntegerBase and IntegerBaseBytes in Text.Format against canonical text.
Repeat with Text.Format.Integer and IO.Fmt.Decimal for base 10. Text.Parse.IntegerBytes still tests exact input.

| ID | Input | Base | Status | errorAt | Value | Canonical |
|---|---|---:|---|---:|---:|---|
| N01 | "" | 10 | MissingDigits | 0 | — | — |
| N02 | "+" | 10 | MissingDigits | 1 | — | — |
| N03 | "-" | 10 | MissingDigits | 1 | — | — |
| N04 | "+x" | 10 | InvalidDigit | 1 | — | — |
| N05 | " 42" | 10 | InvalidDigit | 0 | — | — |
| N06 | "42 " | 10 | InvalidDigit | 2 | — | — |
| N07 | "12x" | 10 | InvalidDigit | 2 | — | — |
| N08 | "1_000" | 10 | InvalidDigit | 1 | — | — |
| N09 | "+0042" | 10 | Ok | -1 | 42 | 42 |
| N10 | "-0" | 10 | Ok | -1 | 0 | 0 |
| N11 | "9223372036854775807" | 10 | Ok | -1 | 9223372036854775807 | 9223372036854775807 |
| N12 | "9223372036854775808" | 10 | Overflow | 18 | — | — |
| N13 | "-9223372036854775808" | 10 | Ok | -1 | -9223372036854775808 | -9223372036854775808 |
| N14 | "-9223372036854775809" | 10 | Overflow | 19 | — | — |
| N15 | "9223372036854775808x" | 10 | Overflow | 18 | — | — |
| N16 | "1.0" | 10 | InvalidDigit | 1 | — | — |
| N17 | "-00101" | 2 | Ok | -1 | -5 | -101 |
| N18 | "102" | 2 | InvalidDigit | 2 | — | — |
| N19 | "077" | 8 | Ok | -1 | 63 | 77 |
| N20 | "+00Ff" | 16 | Ok | -1 | 255 | ff |
| N21 | "0x10" | 16 | InvalidDigit | 1 | — | — |
| N22 | "7FFFFFFFFFFFFFFF" | 16 | Ok | -1 | 9223372036854775807 | 7fffffffffffffff |
| N23 | "8000000000000000" | 16 | Overflow | 15 | — | — |
| N24 | "-8000000000000000" | 16 | Ok | -1 | -9223372036854775808 | -8000000000000000 |
| N25 | "-8000000000000001" | 16 | Overflow | 16 | — | — |
| N26 | "Zz" | 36 | Ok | -1 | 1295 | zz |
| N27 | "z" | 35 | InvalidDigit | 0 | — | — |
| N28 | "0x10" | 36 | Ok | -1 | 42804 | x10 |
| N29 | "10" | 1 | InvalidBase | -1 | — | — |
| N30 | "" | 37 | InvalidBase | -1 | — | — |
| N31 | "--1" | 10 | InvalidDigit | 1 | — | — |
| N32 | "0" | 10 | Ok | -1 | 0 | 0 |

## B · Booleans

Run Boolean, BooleanBytes and BooleanField. For every success check both Boolean formatters.
Both TRUE and FALSE must be observable with status Ok.

| ID | Input | Status | errorAt | Value | Canonical |
|---|---|---|---:|---|---|
| B01 | "true" | Ok | -1 | TRUE | true |
| B02 | "false" | Ok | -1 | FALSE | false |
| B03 | "" | InvalidBoolean | 0 | — | — |
| B04 | "tru" | InvalidBoolean | 3 | — | — |
| B05 | "fals" | InvalidBoolean | 4 | — | — |
| B06 | "False" | InvalidBoolean | 0 | — | — |
| B07 | "tRue" | InvalidBoolean | 1 | — | — |
| B08 | "truth" | InvalidBoolean | 3 | — | — |
| B09 | "false!" | InvalidBoolean | 5 | — | — |
| B10 | "1" | InvalidBoolean | 0 | — | — |
| B11 | "yes" | InvalidBoolean | 0 | — | — |
| B12 | " true" | InvalidBoolean | 0 | — | — |
| B13 | "true " | InvalidBoolean | 4 | — | — |

## F · Field and representation matrix

- F01 · For every N and B row, surround the exact payload with three guard bytes and a trailing digit.
  Parse only (3, payload length). Add 3 to every nonnegative expected errorAt. Keep -1 unchanged.
  Run the empty field at the physical array end too. An end diagnostic may equal LEN.
- F02 · On four-byte storage try (-1,0), (0,-1), (5,0), (3,2), (1,MAX), (MIN,0) and (MAX,1)
  in all three Field procedures. Require InvalidRange at -1 and unchanged value. Repeat IntegerBaseField
  with base 1 and the same bad ranges. InvalidRange wins. With valid range and MIN or MAX base require InvalidBase.
- F03 · For bytes 31 32 78 in hex, prefix count 2 succeeds with 12. Count 3 gives InvalidDigit at 2.
  Counts -1, 4, MIN and MAX give InvalidDigit at 0 for the legacy call. Count 0 gives MissingDigits at 0.
- F04 · Units 49, 0, 50 yield CHAR integer 1. The byte version gives InvalidDigit at 1.
  A zero after true ends the CHAR input but yields InvalidBoolean at byte 4 in the exact byte input.
- F05 · Byte sequence 31 C3 A9 is InvalidDigit at 1. A non-ASCII CHAR following digit 1 fails at CHAR
  index 1 if representable. Reject an Arabic-Indic digit encoded D9 A1 at byte 0.
- F06 · At offset 12 put ASCII port=90x0. CutByte gives (17,4) for the value. IntegerField gives
  InvalidDigit at 19. Passing just the four field bytes to IntegerBytes gives offset 2.
- F07 · Start with bytes for 123456. Overwrite only the first two bytes with 42.
  IntegerField on (0,2) and IntegerBytesPrefix with count 2 yield 42. The whole input yields 423456.
- F08 · Plain literals and explicit utf8 literals denote the same STRING. Use explicit byte arrays
  for 42, false and +F. Repeat with the bytes tag when registered. Any zero in the live byte input
  must be rejected at its own index. CSTRING is a distinct type.
- F09 · Parse 1,024 zeros followed by 7. Expect 7, formatted as 7. Insert a non-digit at 513 and
  require InvalidDigit at 513. Length alone must never cause overflow.

## W · Output capacity and round trips

For every successful N and B case let n be the length of the independent canonical spelling.

| ID | Destination setup | Expected |
|---|---|---|
| W01 | BYTE capacity n | Return n, exact ASCII spelling, no terminator. |
| W02 | CHAR capacity n + 1 | Return n, same spelling and 0X at n. |
| W03 | BYTE capacity n - 1 or CHAR capacity n | Return -1. Compare every sentinel, including the first and last. |
| W04 | Both capacities n + 4 | Return n. Check payload, CHAR terminator and every untouched tail unit. |
| W05 | Both base formatters with bases MIN, -1, 0, 1, 37, MAX | Return -1 without writing even with ample space. |
| W06 | Format MIN in base 2 | Minus sign, one 1 and 63 zeros. Return 65. Require 65 bytes or 66 CHARs. |
| W07 | Format decimal MIN | Return 20. Require 20 bytes or 21 CHARs. Check exact spelling in N13. |
| W08 | Format false then true in one byte array | Second count 4. BooleanField on (0,4) gives TRUE. Whole five-byte input is truee and fails at 4. |
| W09 | Format decimal MAX then 0 in the same CHAR array | Second count 1. Position 1 holds 0X. Integer reads 0 despite the old tail. |

When zero-length array arguments are unavailable, mark just those physical capacity cases pending.
For every successful output parse the exact live payload with the matching parser, compare the typed
value and errorAt, then format a second time and compare the canonical bytes. Include CHAR input both
with a terminator and at exact extent. Check IO.Fmt.Decimal against an independent expected byte sequence.

## U · Unsigned words

Run Text.Unsigned.ParseField on (0, n) and again at offset 5 with guard bytes before and stale
digits after the field. Add 5 to nonnegative errorAt. Use SYSTEM.VAL(UINT64, 77) as the initial value.
For successful rows check FormatBytes at exact capacity, one byte short and with an FF-filled tail.
UMAX is 18446744073709551615.

| ID | Input | Base | Status | errorAt | Value | Canonical |
|---|---|---:|---|---:|---:|---|
| U01 | "" | 10 | MissingDigits | 0 | — | — |
| U02 | "0" | 10 | Ok | -1 | 0 | 0 |
| U03 | "18446744073709551615" | 10 | Ok | -1 | UMAX | 18446744073709551615 |
| U04 | "18446744073709551616" | 10 | Overflow | 19 | — | — |
| U05 | "+1" | 10 | InvalidDigit | 0 | — | — |
| U06 | "-0" | 10 | InvalidDigit | 0 | — | — |
| U07 | "FFFFffffFFFFffff" | 16 | Ok | -1 | UMAX | ffffffffffffffff |
| U08 | "10000000000000000" | 16 | Overflow | 16 | — | — |
| U09 | 1 followed by 64 zeros | 2 | Overflow | 64 | — | — |
| U10 | 64 ones | 2 | Ok | -1 | UMAX | 64 ones |
| U11 | "3W5E11264SGSF" | 36 | Ok | -1 | UMAX | 3w5e11264sgsf |
| U12 | "3w5e11264sgsg" | 36 | Overflow | 12 | — | — |
| U13 | "9223372036854775808" | 10 | Ok | -1 | 2⁶³ | 9223372036854775808 |
| U14 | "0x10" | 16 | InvalidDigit | 1 | — | — |
| U15 | "12 " | 10 | InvalidDigit | 2 | — | — |
| U16 | "z" | 35 | InvalidDigit | 0 | — | — |
| U17 | "18446744073709551616x" | 10 | Overflow | 19 | — | — |
| U18 | bytes 31 00 | 10 | InvalidDigit | 1 | — | — |
| U19 | bytes 31 C3 A9 | 10 | InvalidDigit | 1 | — | — |
| U20 | bytes D9 A1 | 10 | InvalidDigit | 0 | — | — |
| U21 | 1,024 zeros then 7 | 10 | Ok | -1 | 7 | 7 |
| U22 | "10" | 1, 0, -1, 37, MIN, MAX | InvalidBase | -1 | — | — |

Invalid coordinates from F02 give InvalidRange even with base 1. FormatBytes with any base from
W05 returns -1 without writing. Formatting UMAX in base 2 requires exactly 64 bytes.

## R · Radix sweep

For each base 2 through 36 the oracle defines a value sequence: MIN, MIN + 1, -1, 0, 1, MAX - 1,
MAX and, for every power p of the base not above MAX, p - 1, p and p + 1 with both signs. The unsigned
sequence is 0, 1, 2⁶³ - 1, 2⁶³, 2⁶³ + 1, UMAX - 1, UMAX and p - 1, p, p + 1 for every power p not
above UMAX. The native client generates the same sequence with checked arithmetic and formats each
value. It folds every emitted spelling into a per-base digest and value count, which must equal the
digests the oracle computes from its own spellings. For every value the client also checks:

- the formatter at exact capacity, one byte short (-1 and every sentinel unchanged) and with an
  FF-filled tail that stays untouched; the CHAR formatter at n + 1 and at n;
- the exact-array, CHAR and field parsers on the formatted text, at a nonzero offset with stale
  tail digits, in uppercase, with 40 leading zeros after the sign and, when nonnegative, with +;
- in base 10, agreement with IO.Fmt.Decimal, Text.Format.Integer and the decimal parsers.

For each base the oracle also emits, as explicit bytes, MAX + 1, MIN - 1 and UMAX + 1 (Overflow at the
last digit), the same texts followed by an invalid unit (Overflow still wins), MAX followed by the
first invalid letter of the base (InvalidDigit at the end), and MIN - 1 one digit shorter (Ok).

## M · Managed text

Run Text.ParseIntBase and Text.FromIntBase over the R sequence and digests. Repeat N rows with STRING
literals. Count positions in scalars: "12🙂" in base 16 fails at 2 and "１" at 0. NUL inside the STRING
is InvalidDigit at its index. A run of 8,192 zeros before the digits parses with no overflow.
FromIntBase with base 1 must trap in a separate process.

## Release checks

Sweep bases 2 through 36. Include MIN, MIN + 1, -1, 0, 1, MAX - 1, MAX, and positive and negative
values around every representable power of the base. Generate expected spellings outside the target
using arbitrary-precision integers. Test the first positive and negative out-of-range values as text
without computing them in signed INTEGER. Verify the exact offending digit. Repeat with uppercase digits.
Run large cases with preallocated storage and check for unexpected allocations or input copies.

When a real-number contract exists, add exact binary halfway values 1.125 and 1.375 at two fractional
digits (1.12 and 1.38 under ties-to-even), 9.5 at zero digits (10), signed zero where supported,
and smallest/largest finite round trips. These are conditional design targets only.
Record compiler revision and actual verification stage. This document contains no native test results.

# Text.Real · binary64 conversions

18 December 2026 · Design written before implementation · Wave 2 batch W2-real-conversion ·
Extends the [precision gate](CONVERSIONS.md#precision-gate) · Display layout stays in [Text.Fmt](TEXT-FMT.md)

Text.Real converts between binary64 REAL values and locale-independent decimal text. Parsing is
correctly rounded. Formatting produces the shortest spelling that parses back to the same value.
A separate fixed-places form serves display. Every conversion is exact rational arithmetic in
bounded storage: no heap, no REAL intermediate rounding, no platform package.

## Language facts this design relies on

| Fact | Source | Consequence |
|---|---|---|
| REAL is IEEE 754 binary64, round to nearest even | DEFINITION §2.1 (profile) | One target format. No other REAL width exists. |
| `FLT(i)` is exact for \|i\| ≤ 2⁵³ | §3.7 | A 53-bit significand becomes REAL exactly. |
| `UNPK(v, n)` splits nonzero finite v exactly into [1, 2) × 2ⁿ, normalising subnormals; `PACK(v, n)` scales with one rounding and gradual underflow | §11 | Exact encoding access without SYSTEM. PACK of an exactly representable product does not round. |
| `FLOOR` of a finite REAL whose floor fits is exact | §3.7 | Significand bits come back as INTEGER. |
| REAL `/` does not trap; `1.0 / -0.0` is −∞ | profile, verified by the Math batch | The sign of zero is observable without SYSTEM. |
| Real literals are compile-time syntax (`digit {digit} "." digit {digit} ["E" …]`) | §1, grammar | Runtime grammar below is a library decision. The compiler is not touched. |

There is no REAL ↔ INTEGER bit view outside SYSTEM, and none is needed. SYSTEM resolves only
with the platform package (see the exact-integers review, decision D1). **Text.Real imports
neither SYSTEM nor Host.** It stays portable like Text.Parse and Text.Format, and a Text.Real
client needs no oberon-host. Test clients that read vector files use Host, not the library.

## Interface

```oberon
MODULE Text.Real;   (* heap-free; imports Bytes and Text.Parse (status codes) *)
CONST MaxBytes* = 24; FixedMaxBytes* = 329; MaxPlaces* = 18;
TYPE Scanner* = RECORD (* private *) END;

PROCEDURE ParseField*(src: ARRAY OF BYTE; part: Bytes.Range;
                      VAR value: REAL; VAR errorAt: INTEGER): INTEGER;
PROCEDURE FormatBytes*(VAR dst: ARRAY OF BYTE; value: REAL): INTEGER;
PROCEDURE FixedBytes*(VAR dst: ARRAY OF BYTE; value: REAL; places: INTEGER): INTEGER;

PROCEDURE Start*(VAR s: Scanner; origin: INTEGER);
PROCEDURE Feed*(VAR s: Scanner; unit: INTEGER): BOOLEAN;
PROCEDURE Finish*(VAR s: Scanner; VAR value: REAL; VAR errorAt: INTEGER): INTEGER;

MODULE Text;        (* managed STRING forms, file src/Text/RealText.ob *)
PROCEDURE ParseReal*(s: STRING; VAR value: REAL; VAR errorAt: INTEGER): INTEGER;
PROCEDURE FromReal*(value: REAL): STRING;
```

The shape follows Text.Unsigned: one field reader with Text.Parse statuses and one bounded byte
writer. A whole live prefix is parsed with `Bytes.Prefix`. Scanner is the same grammar fed one unit
at a time. ParseField and Text.ParseReal both use it, so a STRING of any length is parsed without
allocation and without a length limit, and a streaming client can feed units as they arrive.

### Callers

```oberon
IMPORT R := Text.Real, P := Text.Parse, Bytes;
IF Bytes.Prefix(line, used, field) THEN
  status := R.ParseField(line, field, ratio, at);
  IF status = P.Ok THEN n := R.FormatBytes(echo, ratio)          (* n <= R.MaxBytes *)
  ELSIF status = P.Overflow THEN ReportRange(at)                (* at = field.start *)
  ELSIF at >= 0 THEN ReportSyntax(status, at)
  END
END
```

```oberon
IF Text.ParseReal(setting, scale, at) = P.Ok THEN shown := Text.FromReal(scale) END
```

## Grammar

```
real     = [sign] digits ["." digits] [exponent].
exponent = ("e" | "E") [sign] digits.
sign     = "+" | "-".
digits   = digit {digit}.          digit = "0" … "9" (ASCII).
```

- One token, nothing else. No leading or trailing space, no thousands separator, no underscore,
  no comma decimal, no locale, no Unicode digits. NUL is an ordinary invalid unit.
- Digits are required on both sides of a point: `.5`, `5.` and `1.e3` are rejected. An integer
  spelling (`42`, `-7e3`) is accepted. Leading zeros and `+` are accepted, as for integers.
- Exponent letter in either case. Exponent digits are unlimited, with leading zeros allowed.
- **No hexadecimal floats** (`0x1p3` fails at `x`). **No nonfinite spellings**: `inf`, `Infinity`,
  `nan` and every case variant fail at their first letter. See the nonfinite policy.
- A token may be arbitrarily long. Its value is still determined exactly (see Bounds).

### Statuses and positions

Statuses are Text.Parse's. Positions are zero-based in the backing array for ParseField, in
scalars for Text.ParseReal, and `origin + units fed` for a Scanner.

| Status | When | errorAt |
|---|---|---|
| Ok | Valid token, result finite (zero and subnormals included) | -1 |
| InvalidDigit | A unit that cannot continue any valid prefix | that unit |
| MissingDigits | Input ends where a digit is required (empty, sign, `.`, `e`, exponent sign) | exclusive end |
| Overflow | Valid token whose correctly rounded value is not finite | first unit of the token |
| InvalidRange | ParseField coordinates fail `Bytes.ValidRange` | -1 |

The grammar is checked left to right. Overflow is reported only for a syntactically valid token,
because a later unit can still make the text invalid. On every failure value is unchanged.

## Value semantics

- **Correct rounding.** The result is the exact decimal value rounded once to binary64, nearest,
  ties to even, with gradual underflow. No double rounding at any length or exponent.
- **Sign.** A minus sign is applied after rounding, so `-0`, `-0.0e9` and `-1e-400` give −0.0.
- **Underflow** to zero is Ok and keeps the sign: rounding to zero is the correctly rounded
  binary64 answer, and the result is finite. Values at or below half the smallest subnormal
  (2⁻¹⁰⁷⁵ exactly ties to even, giving zero) become ±0.
- **Overflow is refused, never saturated.** A value whose correct rounding exceeds the largest
  finite (that is, at or above 2¹⁰²⁴ − 2⁹⁷⁰) returns Overflow with value unchanged. Returning
  the largest finite would be a wrong answer, and returning infinity would let a parser produce a
  value no spelling describes. `1.7976931348623158e308` is still Ok (it rounds to the maximum).
- **Nonfinite policy.** Text.Real has no spelling for infinities or NaN. Parsing never produces
  them. FormatBytes and FixedBytes refuse them with -1 and leave dst unchanged. Text.FromReal
  traps on them, because a STRING result has no refusal value (as Text.FromIntBase does for an
  invalid base). Check `Math.IsFinite` first, or use FormatBytes. A display layer may choose
  its own spelling (Text.Fmt rejects them with NonFinite).

## Formatting

### Shortest round trip (FormatBytes, FromReal)

The digits are the fewest significant decimal digits whose value parses back to exactly the same
binary64. When several candidates of that length do, the nearest to the exact value is chosen,
ties to even. This equals the digits of Python `repr` and of Steele–White/Ryu shortest output.
Let the digits be d₁…dₙ (n ≤ 17, no trailing zero) and x the decimal exponent with
value = d₁.d₂…dₙ × 10ˣ.

- −4 ≤ x < 16: fixed notation with at least one digit on each side of the point,
  `0.0001`, `0.1`, `1.0`, `100.0`, `1000000000000000.0`, `0.3333333333333333`.
- otherwise: `d₁[.d₂…dₙ]e[-]x` with lowercase `e`, no `+` and no exponent padding,
  `1e16`, `1.2345678901234568e17`, `1e-5`, `5e-324`, `1.7976931348623157e308`.
- Negative values, including −0.0, start with `-`. Zero is `0.0` or `-0.0`.

The spelling is the Python `repr` spelling with the exponent written `e16`/`e-5` instead of
`e+16`/`e-05`. Every output is a valid token of the grammar above and parses back to the same bits,
including the sign of zero. The longest is 24 bytes, for example `-2.2250738585072014e-308`.

FormatBytes writes from index zero, returns the byte count and writes no terminator. If the value is
nonfinite or dst is shorter than the spelling it returns -1 and changes no element of dst. It
preflights the length before the first write. 24 bytes always suffice for a finite value.

### Fixed places (FixedBytes)

For display and for Text.Fmt. places is 0 … MaxPlaces (18). The exact represented value is rounded
once to that many fractional digits, nearest, ties to even. Output is an optional `-`, at least one
integer digit, then `.` and exactly places digits when places > 0. No exponent and no grouping.
The sign of the input is kept, also for −0.0 and when the rounded result is zero:
`-0.125` at 1 place is `-0.1`, `-0.5` at 0 places is `-0`. The largest output is 329 bytes
(−max finite: 309 integer digits, the point and 18 zeros). Invalid places, a nonfinite value or a
short dst return -1 and preserve every element of dst.

This is not the shortest spelling: `0.1` at 18 places is `0.100000000000000006`.

## Bounds and cost

- **Kept digits.** The parser keeps the first 768 significant digits and replaces any nonzero
  remainder by one sticky digit. Reason: every midpoint between adjacent binary64 values has at most
  768 significant digits (the maximum is attained by (2⁵⁴−1)·2⁻¹⁰⁷⁵; the oracle recomputes it). A
  midpoint with the same leading position is a multiple of the unit of the 768th digit, so no
  midpoint lies strictly between the kept prefix and the prefix plus one unit. Any value in that
  open interval rounds like the true value, and the sticky digit selects such a value.
- **Exponent range.** With value = 0.d₁d₂… × 10ˣ: x ≥ 310 is Overflow and x ≤ −324 is ±0 without
  big arithmetic (10³⁰⁹ exceeds the maximum and 10⁻³²⁴ < 2⁻¹⁰⁷⁵). Exponent digits accumulate
  until the magnitude reaches 10¹⁷ and then saturate. Positions and the point offset are counted
  in INTEGER; observing saturation would need an input longer than 10¹⁷ units.
- **Big integers.** Exact comparisons use fixed arrays of 32-bit limbs in INTEGER words, with
  multiplication only by small constants, shifts, addition, subtraction and binary long division.
  The parser's largest operand is the 769-digit integer scaled by 2¹⁰⁷⁴ (3,629 bits) or 10¹⁰⁹²
  (3,628 bits). The capacity is 118 limbs (3,776 bits). Formatting needs at most about 1,140 bits.
  The bound is asserted. The tests drive both extremes.
- **Storage and work.** No allocation, no module state. A Scanner is about 900 bytes, and parse and
  format use a few kilobytes of stack for big integers. Work is linear in the input plus a bounded
  amount (about 60 long-division steps on at most 118 limbs) per parse, and at most 17 digit steps
  per shortest format. No fast path is used. A Clinger or Eisel–Lemire fast path may be added
  later only if it is shown to give identical bits on the whole acceptance corpus.

## Acceptance cases

Expected values come from the oracle in `tests/real/check.capt`: exact rational
arithmetic, cross-checked with correctly rounded strtod, shortest-digit spelling and `'%.*f'` conversions.
Encodings are hexadecimal binary64 bit patterns.

### Parse

| ID | Input | Expected |
|---|---|---|
| P01 | `0`, `+0.0` | Ok 0000000000000000 |
| P02 | `-0`, `-0.0e-5` | Ok 8000000000000000 (−0.0) |
| P03 | `1.5`, `-2.5E3`, `007.50` | 3FF8000000000000, C0A3880000000000, 401E000000000000 |
| P04 | `0.1` | 3FB999999999999A |
| P05 | `1e16`, `1E-5` | 4341C37937E08000, 3EE4F8B588E368F1 |
| P06 | `5e-324`, `4.9406564584124654e-324` | 0000000000000001 (smallest subnormal) |
| P07 | `2.4703282292062327e-324` / `…328e-324` | 0 / 0000000000000001 (either side of 2⁻¹⁰⁷⁵) |
| P08 | the exact decimal of 2⁻¹⁰⁷⁵ | 0 (tie to even) |
| P09 | `2.2250738585072011e-308`, `2.225073858507201e-308` | 000FFFFFFFFFFFFF (largest subnormal) |
| P10 | `2.2250738585072014e-308` | 0010000000000000 (smallest normal) |
| P11 | exact midpoint between largest subnormal and smallest normal (768 digits, the maximum) | 0010000000000000 (even) |
| P12 | `1.7976931348623157e308`, `1.7976931348623158e308` | 7FEFFFFFFFFFFFFF |
| P13 | `1.7976931348623159e308`, `1e309`, `-1e400`, `1e999999999999999999999` | Overflow at 0 |
| P14 | exact decimal of 2¹⁰²⁴ − 2⁹⁷⁰ / the same minus one unit in its last digit | Overflow at 0 / 7FEFFFFFFFFFFFFF |
| P15 | `9007199254740993` / `9007199254740995` | 4340000000000000 / 4340000000000002 (ties to even) |
| P16 | `1e-400`, `-1e-400`, `1e-999999999999999999999` | 0, 8000000000000000, 0 |
| P17 | `0e999999999999999999999` | 0 (zero never overflows) |
| P18 | a midpoint written with 800 digits (zeros after the 768th) / the same with a final 1 | rounds to even / rounds up |
| P19 | 1,000 leading zeros, then `1.5`; `0.`, 1,000 zeros, `15e1001` | 3FF8000000000000 both |
| P20 | `` / `-` / `+` / `1.` / `1e` / `1e+` | MissingDigits at 0 / 1 / 1 / 2 / 2 / 3 |
| P21 | `.5` / `1.e5` / `1e5.0` / `1.5.2` / `1e1e1` | InvalidDigit at 0 / 2 / 3 / 3 / 3 |
| P22 | ` 1` / `1 ` / `+-1` / `--1` | InvalidDigit at 0 / 1 / 1 / 1 |
| P23 | `0x1p3` / `inf` / `-Infinity` / `nan` | InvalidDigit at 1 / 0 / 1 / 0 |
| P24 | `1_000` / `1,5` / `1` NUL / C3 A9 | InvalidDigit at 1 / 1 / 1 / 0 |
| P25 | Syntax error after an overflowing mantissa: `1e400x` | InvalidDigit at 5 (syntax first) |
| P26 | Field at a nonzero start behind guard digits, stale digits after the end | Positions in the backing array. Overflow at part.start. Guards and stale bytes never read. |
| P27 | Invalid ranges (negative start or count, past the end, maximum INTEGER) | InvalidRange, -1, value unchanged |
| P28 | Every failure | value keeps its previous bits (a finite sentinel and −0.0 both checked) |

Generated corpus (checked bit for bit, same oracle): canonical spellings of every format vector;
random digit strings of 1 to 800 digits with exponents from −360 to 330; exact midpoints of random
doubles in every binade and their neighbours one unit above and below in the 769th digit; the
same midpoints padded beyond 768 digits with zeros and with a final nonzero digit; powers of ten
1e−330 … 1e310; integers near 2⁵³ … 2⁶⁴; leading and trailing zero padding; uppercase exponent;
explicit `+`; every syntax error class at several positions.

### Shortest format

| ID | Value (encoding) | Expected |
|---|---|---|
| S01 | 0 / 8000000000000000 | `0.0` / `-0.0` |
| S02 | 1.0, −1.5, 0.1, 100.0 | `1.0`, `-1.5`, `0.1`, `100.0` |
| S03 | 1e15 / 1e16 / 1.2345678901234568e17 | `1000000000000000.0` / `1e16` / `1.2345678901234568e17` |
| S04 | 0.0001 / 0.00001 / 5e-5 | `0.0001` / `1e-5` / `5e-5` |
| S05 | 0000000000000001, 0000000000000003 | `5e-324`, `1.5e-323` |
| S06 | 000FFFFFFFFFFFFF / 0010000000000000 | `2.225073858507201e-308` / `2.2250738585072014e-308` |
| S07 | 7FEFFFFFFFFFFFFF / FFEFFFFFFFFFFFFF | `1.7976931348623157e308` / `-1.7976931348623157e308` |
| S08 | 1/3, 0.3, 2⁶³ | `0.3333333333333333`, `0.3`, `9.223372036854776e18` |
| S09 | 1e21, 1e22, 1e23 (44B52D02C7E14AF6) | `1e21`, `1e22`, `1e23` |
| S10 | 8010000000000000 / 8010000000000001 | `-2.2250738585072014e-308` (24 bytes) / `-2.225073858507202e-308` |
| S11 | +∞, −∞, a NaN | -1, dst unchanged |
| S12 | each S-case into an exact-size dst, one byte short and a larger dst | count / -1 with every sentinel kept / count with the sentinels after it kept |

Generated corpus: 120,000 uniformly random bit patterns, every power of two 2⁻¹⁰⁷⁴ … 2¹⁰²³ and its
neighbours, powers of ten and their neighbours, the layout thresholds 1e−5 … 1e−4 and 1e15 … 1e17
with neighbours, all subnormals with one to four significant bits, integers up to 2⁵⁴.
Each output must equal the oracle spelling and parse back (in the same native run) to the same bits.

### Fixed places

| ID | Value, places | Expected |
|---|---|---|
| X01 | 12.5 at 0, 2, 18 | `12`, `12.50`, `12.500000000000000000` |
| X02 | 1.125, 1.375, −1.125, −1.375 at 2 | `1.12`, `1.38`, `-1.12`, `-1.38` |
| X03 | 9.9990234375 at 2 / 99.5 at 0 / 9.5 at 0 | `10.00` / `100` / `10` (carry across the point) |
| X04 | 0.0 and −0.0 at 1, −0.125 at 1, −0.5 at 0 | `0.0`, `-0.0`, `-0.1`, `-0` |
| X05 | next below and above 1.125 at 2 | `1.12`, `1.13` |
| X06 | 0.5, 1.5, 2.5 at 0 | `0`, `2`, `2` |
| X07 | smallest subnormal and its negative at 18 | `0.000000000000000000`, `-0.000000000000000000` |
| X08 | −max finite at 18 | 329 bytes: `-` and the 309 digits of (2⁵³−1)·2⁹⁷¹, `.`, 18 zeros |
| X09 | 3FB999999999999A at 18 | `0.100000000000000006` |
| X10 | places −1, 19, MIN, MAX; ±∞; NaN | -1, dst unchanged |
| X11 | exact fit, one short | count / -1 with sentinels |

Generated corpus: random values in every binade at every places 0 … 18; values k/2ʲ that are exact
ties at the requested places; values that carry through every position (9.5, 99.95, 0.995 …).

### Managed forms

| ID | Probe | Expected |
|---|---|---|
| M01 | Text.ParseReal on the P-cases as STRING | Same status and value; positions count scalars, `é1` fails at 0, `1é` at 1 |
| M02 | A STRING of 2,000 digits (no allocation inside ParseReal) | Correct value |
| M03 | Text.FromReal on the S-cases | Same spelling; parses back with Text.ParseReal |
| M04 | Text.FromReal(+∞) | Traps (separate program) |

### Bounded writes and storage

- Each formatter checks exact fit, one byte short and a larger array with sentinel bytes after the
  output. Refusal preserves every element. Success leaves elements after the count untouched.
- The heap-free client is built with `--heap none`, with and without `-O`. The package graph of a
  Text.Real client contains no SYSTEM import and no Host module.
- Debug and release compilers, optimised and unoptimised, must produce identical output bytes for
  the whole corpus.

## Text.Fmt and literals

Text.Fmt's Fixed and AppendFixed will delegate to FixedBytes, so rounding is decided once here.
Scientific notation with a chosen number of significant digits is a separate decision, not part
of this design. Compile-time real literals (`1.5E3`) and any `::` literal tag are language decisions.
This runtime grammar accepts more (lowercase `e`, no point, leading `+`) and is not a proposal for the
literal syntax.

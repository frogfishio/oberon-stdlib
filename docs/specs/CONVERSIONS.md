# Text.Parse and Text.Format · scalar conversions

See [Choosing a text API](TEXT-GUIDE.md) for everyday STRING calls and the existing byte and CHAR formatters.

16 December 2026 · Design candidate · Exact integers revised 18 December 2026 · [Acceptance cases](CONVERSIONS-TESTS.md)

The two modules share one contract. Parsing accepts a documented spelling and reports the first
error. Formatting produces one canonical spelling that the matching parser accepts exactly.
Start with signed 64-bit integers and booleans. Add explicit bases for binary, hexadecimal and
other radices, and the [unsigned 64-bit word](#unsigned-words). The [precision gate](#precision-gate)
records what the real-number pair must prove, and [Text.Real](CONVERSIONS-REAL.md) answers it. Every integer conversion is exact. No value
passes through REAL, and no intermediate result exceeds its type.

## Choose by input and destination

| Task | Read with Text.Parse | Write with Text.Format unless qualified |
|---|---|---|
| Decimal in a terminated CHAR array | Integer | Integer |
| Decimal in an exact UTF-8 byte sequence | IntegerBytes | IO.Fmt.Decimal |
| Boolean in a terminated CHAR array | Boolean | Boolean |
| Boolean in an exact UTF-8 byte sequence | BooleanBytes | BooleanBytes |
| Signed number in a specified base | IntegerBase or IntegerBaseBytes | IntegerBase or IntegerBaseBytes |
| Field inside a reused byte buffer | IntegerField, BooleanField or IntegerBaseField | Write bytes to separate storage and retain the returned count |
| Signed number in a managed STRING | Text.ParseInt or Text.ParseIntBase | Text.FromInt or Text.FromIntBase |
| UINT64 in a byte field, any base | Text.Unsigned.ParseField | Text.Unsigned.FormatBytes |
| Real number · working tree | Text.Real.ParseField or Text.ParseReal | Text.Real.FormatBytes or FixedBytes, or Text.FromReal |

IntegerBytesPrefix remains compatible with 0.1.0 for callers with a live prefix. Field calls accept
[Bytes.Range](BYTES.md) directly. This replaces the earlier unshipped IntegerBytesRange idea.
A field and a count describe a bounded input without copying bytes or appending a terminator.

## Three callers

Examples are design sketches with initialized outputs and declared locals. Import aliases are
`P := Text.Parse`, `Wire := IO.Fmt` and `Bytes`. Literal bindings require compiler confirmation.

### A setting in a short read

```oberon
IF Bytes.Prefix(scratch, used, line) THEN
  IF Bytes.CutByte(scratch, line, Equals, key, field) = Bytes.Found THEN
    status := P.IntegerField(scratch, field, port, errorAt);
    IF status = P.Ok THEN
      AcceptPort(port)
    ELSE
      ReportNumberError(status, errorAt)
    END
  END
END
```

Here Equals is byte 61 and the caller has selected a port setting. For `port=90x0` starting at byte 12,
errorAt is 19. A valid INTEGER may still be an invalid port. The application checks its allowed range.
Inside a nonzero field, diagnostics retain the source coordinates. After future subslicing, passing the
field itself as an open-array argument makes the first field byte index zero.

### A Boolean flag

```oberon
status := P.BooleanBytes(flagBytes, enabled, errorAt);
IF status = P.Ok THEN ApplyFlag(enabled) END
```

FALSE is a successful value. Empty input and a mismatched first character both report InvalidBoolean at zero.
flagBytes contains the five ASCII bytes of false. Both plain and utf8 literals are STRING values. Use an explicit byte array for BooleanBytes.

### Write, then read only what was written

```oberon
n := Wire.Decimal(output, value);
IF n >= 0 THEN
  status := P.IntegerBytesPrefix(output, n, recovered, errorAt)
END
```

A reused array may contain old digits after n. For a Boolean or explicit base, construct a live
range with Bytes.Prefix and use the corresponding Field procedure. A CHAR destination instead
receives a terminator. Passing that result directly to P.Integer is safe on successful formatting.

## Text.Parse

The working tree implements the four decimal procedures, all three Boolean
procedures and the three explicit-base procedures. The original prefix
diagnostics remain unchanged. Decimal and explicit-base readers share one
digit table and one overflow rule, so base 10 gives identical answers.

```oberon
PROCEDURE Integer*(src: ARRAY OF CHAR; VAR value, errorAt: INTEGER): INTEGER;
PROCEDURE IntegerBytes*(src: ARRAY OF BYTE; VAR value, errorAt: INTEGER): INTEGER;
PROCEDURE IntegerBytesPrefix*(src: ARRAY OF BYTE; count: INTEGER;
                              VAR value, errorAt: INTEGER): INTEGER;
PROCEDURE IntegerField*(src: ARRAY OF BYTE; part: Bytes.Range;
                        VAR value, errorAt: INTEGER): INTEGER;

PROCEDURE Boolean*(src: ARRAY OF CHAR; VAR value: BOOLEAN; VAR errorAt: INTEGER): INTEGER;
PROCEDURE BooleanBytes*(src: ARRAY OF BYTE; VAR value: BOOLEAN; VAR errorAt: INTEGER): INTEGER;
PROCEDURE BooleanField*(src: ARRAY OF BYTE; part: Bytes.Range;
                        VAR value: BOOLEAN; VAR errorAt: INTEGER): INTEGER;

PROCEDURE IntegerBase*(src: ARRAY OF CHAR; base: INTEGER; VAR value, errorAt: INTEGER): INTEGER;
PROCEDURE IntegerBaseBytes*(src: ARRAY OF BYTE; base: INTEGER;
                            VAR value, errorAt: INTEGER): INTEGER;
PROCEDURE IntegerBaseField*(src: ARRAY OF BYTE; part: Bytes.Range; base: INTEGER;
                            VAR value, errorAt: INTEGER): INTEGER;
```

| Export | Code | Meaning and errorAt |
|---|---:|---|
| Ok | 0 | Set value and write -1. |
| MissingDigits | 1 | Empty number or sign alone. Report the end boundary. |
| InvalidDigit | 2 | First non-digit or digit outside the base. Legacy invalid prefix count reports 0. |
| Overflow | 3 | First digit that would exceed the signed range. |
| InvalidRange | 4 | Invalid field coordinates. Write -1. |
| InvalidBase | 5 | Base outside 2 through 36. Write -1. |
| InvalidBoolean | 6 | First mismatch, first extra unit or end boundary of an incomplete word, including empty input. |

InvalidBase is produced only by the explicit-base procedures. All seven statuses are exported. Every failure preserves value. Keep value and errorAt distinct.
Check the status first because -1 also marks failures without a source position.
CHAR input stops at the first 0X or the end of the array. All byte inputs include zero as data.
Use zero-based CHAR indices or byte offsets in the supplied argument. End boundaries can equal LEN.
For Field calls, validate coordinates with Bytes.ValidRange before examining base, then process left to
right. No bytes outside the selected interval may influence the answer. Validate the complete selected
input. IntegerBytesPrefix parses the first count bytes in full and never stops successfully at punctuation.

### Accepted spellings

- Integers allow one optional ASCII + or - followed by one or more digits. Accept leading zeros and
  negative zero. Only a missing digit at end gives MissingDigits. For example, +x gives InvalidDigit at 1.
- Decimal accepts 0 through 9. Explicit bases use ASCII 0–9, a–z and A–Z with letters valued 10 through 35.
  Input case is free and may be mixed within one token. A letter valued at or above the base is
  InvalidDigit at its own position, exactly like punctuation.
  There is no prefix recognition. In base 16, 0x10 fails at x. In base 36, x is an ordinary digit.
  Hexadecimal is signed magnitude text. A string of 16 f digits exceeds positive INTEGER.
  Two's-complement spellings such as ffffffffffffffff for -1 are not accepted. Use the unsigned
  reader and SYSTEM.VAL when a bit pattern is intended.
- The base is an INTEGER in 2 through 36. Any other value, including MIN and MAX, gives
  InvalidBase with errorAt -1 and value preserved, before any input unit is examined. Field calls
  report InvalidRange before InvalidBase. Base 10 behaves exactly like the decimal procedures.
- Boolean accepts exactly lowercase true and false. Compare with the selected word from the first byte.
  Reject uppercase variants, 1, 0, yes and no. Keep permissive configuration rules with the consumer.
- Overflow reports the first digit whose inclusion makes the magnitude exceed the domain, even when
  later units are invalid. Leading zeros never overflow, whatever their number.
- No trimming, thousands separators, underscores, exponent, locale conversion or Unicode digit mapping.
  Reject non-ASCII input at the first offending unit. A malformed UTF-8 sequence needs no separate decoding
  step to detect a bad ASCII token. A client needing UTF-8 diagnostics can validate beforehand.

## Text.Format

Integer already exists. Use the same destination-first convention in each new procedure.
The explicit base follows the value. Keep IO.Fmt.Decimal as the single decimal byte formatter
and delegate to it from the existing CHAR Integer procedure. Keep IO.Fmt independent of Text.Format.
The proposed duplicate byte formatter is withdrawn. Text.Parse.IntegerBytes remains an input procedure.
The working tree implements Integer, IntegerBase, IntegerBaseBytes and the two capacity constants.
The Boolean formatters remain proposed.

```oberon
CONST IntegerMaxBytes* = 20; IntegerBaseMaxBytes* = 65;

PROCEDURE Integer*(VAR dst: ARRAY OF CHAR; value: INTEGER): INTEGER;
PROCEDURE IntegerBase*(VAR dst: ARRAY OF CHAR; value, base: INTEGER): INTEGER;
PROCEDURE IntegerBaseBytes*(VAR dst: ARRAY OF BYTE; value, base: INTEGER): INTEGER;

(* Proposed *)
PROCEDURE Boolean*(VAR dst: ARRAY OF CHAR; value: BOOLEAN): INTEGER;
PROCEDURE BooleanBytes*(VAR dst: ARRAY OF BYTE; value: BOOLEAN): INTEGER;
```

Write from index zero. Return the payload length including a minus sign. CHAR writes one additional
0X. Byte output is exact ASCII, also valid UTF-8, with no terminator. Preserve the unused tail.
Insufficient space or an invalid base returns -1 and preserves every destination element.
Preflight before mutation. For dynamic base selection validate the base separately when diagnosing
a user-provided option. Keep the established count-or-minus-one convention for formatting.

| Proposed capacity constant | Payload bytes | Terminated CHAR capacity |
|---|---:|---:|
| IntegerMaxBytes | 20 | 21 |
| BooleanMaxBytes | 5 | 6 |
| IntegerBaseMaxBytes | 65 | 66 |
| Text.Unsigned.MaxBytes | 64 | — |

These are worst-case bounds. Shorter values require only their actual space. The base-2 minimum
has a sign, a 1 and 63 zeros. Never negate MIN or accumulate a magnitude beyond MAX.
Canonical output uses lowercase letters, one minus sign for negatives, no plus sign, no base prefix,
no redundant zeros and exactly 0 for zero. Booleans render as true or false.

## Managed text

Text accepts and returns STRING and uses Text.Parse statuses. Diagnostics count Unicode scalars
in the supplied STRING. Every non-ASCII scalar and NUL is an invalid unit at its own index.

```oberon
PROCEDURE ParseInt*(s: STRING; VAR value, errorAt: INTEGER): INTEGER;
PROCEDURE ParseIntBase*(s: STRING; base: INTEGER; VAR value, errorAt: INTEGER): INTEGER;
PROCEDURE FromInt*(value: INTEGER): STRING;
PROCEDURE FromIntBase*(value, base: INTEGER): STRING;
```

ParseIntBase follows the explicit-base grammar and status table above, including InvalidBase.
Its work is linear in the scalars examined. No intermediate STRING is built, so an arbitrarily
long run of leading zeros costs no allocation. FromIntBase returns the canonical spelling.
A base outside 2 through 36 is a precondition violation and traps, because a STRING result has
no refusal value. Validate a user-supplied base with Text.Format.IntegerBase, which returns -1.
Both conversions allocate only the result STRING.

```oberon
status := Text.ParseIntBase(field, 16, mask, at);
IF status = P.Ok THEN shown := Text.FromIntBase(mask, 16) END
```

## Unsigned words

The language's UINT64 has no arithmetic operators. Its constructors are the modular SYSTEM
functions, and SYSTEM is a marker module supplied by the compiler platform (oberon-host). A module
that produces UINT64 values therefore depends on the platform profile, exactly like Binary. Text,
Text.Parse, Text.Format and IO.Fmt stay free of SYSTEM so that their portable clients need no
platform package. Unsigned conversions live in **Text.Unsigned**, a heap-free module that imports
Bytes, SYSTEM and Text.Parse. Include oberon-host when resolving a Text.Unsigned client.

```oberon
CONST MaxBytes* = 64;

PROCEDURE ParseField*(src: ARRAY OF BYTE; part: Bytes.Range; base: INTEGER;
                      VAR value: UINT64; VAR errorAt: INTEGER): INTEGER;
PROCEDURE FormatBytes*(VAR dst: ARRAY OF BYTE; value: UINT64; base: INTEGER): INTEGER;
```

ParseField returns Text.Parse statuses and follows the field rules above: InvalidRange, then
InvalidBase, then the selected bytes from left to right with positions in src. The grammar is one or
more digits of the base, in either case, with any number of leading zeros. There is **no sign**.
Both + and - are InvalidDigit at their own position, so -0 and +1 are rejected. Empty input is
MissingDigits at part.start. Overflow reports the first digit that makes the value exceed
18446744073709551615. Use Bytes.Prefix to parse a whole live prefix. Value is written only on Ok.

FormatBytes writes the canonical lowercase spelling from index zero, returns its length and never
writes a terminator. Zero is 0. Insufficient space or an invalid base returns -1 with every
destination element preserved. The base-2 maximum needs 64 bytes. Base 10 needs 20.

```oberon
IF Bytes.Prefix(line, used, field) THEN
  status := Unsigned.ParseField(line, field, 10, generation, at);
  IF status = P.Ok THEN n := Unsigned.FormatBytes(echo, generation, 16) END
END
```

Both procedures use the modular SYSTEM operations only after proving that the exact result fits.
Division of a word above MAX by the base splits off the low bit and uses ordinary INTEGER DIV.
No REAL or wider type exists, and none is needed.

The STRING pair **Text.ParseUInt and Text.FromUInt** (and the base forms ParseUIntBase and
FromUIntBase) remain proposed. Placing them in Text would make every Text client depend on the
platform package. The decision is recorded in the exact-integers review. Until it is made, STRING
callers encode the field and use Text.Unsigned.

## Positions and units

| Input | Unit counted by errorAt | Origin |
|---|---|---|
| ARRAY OF CHAR | CHAR element | Index zero of the argument. Input ends at the first 0X. |
| Exact ARRAY OF BYTE, live prefix | Byte | Index zero of the argument. Zero is data. |
| Bytes.Range field | Byte | Index zero of the backing array, so the first field byte reports part.start |
| STRING | Unicode scalar | Index zero of the STRING |

MissingDigits reports the exclusive end of the input, which may equal LEN or part.start + part.count.
InvalidRange and InvalidBase have no position and write -1.

## Consistency and cost

For every supported value, parsing the precise formatted payload with the matching base recovers
the original value. Formatting a successful parse canonicalizes the spelling. Repeating the cycle
must preserve those exact bytes. Explicit base 10 agrees with decimal on both errors and output.
Prefer shared digit and overflow rules across the CHAR and BYTE readers. Use constant additional
storage, linear work in selected input or emitted digits and no heap allocation. Check every multiply
and addition before it can overflow, including a digit preceding later invalid text.

## Precision gate

[Text.Fmt](TEXT-FMT.md) provides fixed decimal display separately from these canonical conversions. It is implemented in the working tree, under review, and its admission to 1.0 is undecided.

INTEGER and BOOLEAN conversions are exact. The first release has no precision knob, silent rounding
or automatic conversion through a floating type. Decimal arithmetic belongs to @oberon/decimal.
Before adding a Real pair, confirm the language type, representable range, rounding and exceptional
values. Proposed default behavior is shortest locale-independent decimal output that parses back to
the same finite value, including the sign of zero when supported. Keep explicit fixed fractional digits
separate, with round-to-nearest ties-to-even and a documented precision limit. Test midpoint rounding,
carry into the integer part, negative zero, subnormals, maximum finite values and exponent limits.

Answered by [Text.Real](CONVERSIONS-REAL.md), in the working tree under review: binary64, correctly
rounded parsing, shortest output, fixed places with ties to even, and refused overflow.

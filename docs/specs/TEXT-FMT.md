# Text.Fmt · formatted fields

**Deferred.** Preserve this design for a client requiring aligned fields or precision. For ordinary conversions follow the [selection guide](TEXT-GUIDE.md).

16 December 2026 · Design candidate · Reviewed 18 December 2026 (W2-real-conversion) · [Acceptance cases](TEXT-FMT-TESTS.md)

**Review status.** The numeric primitives exist: integer spelling in
[Text.Format](CONVERSIONS.md) and exact fixed-places rounding in
[Text.Real.FixedBytes](CONVERSIONS-REAL.md#fixed-places-fixedbytes). The interface below is
implemented in the working tree as `src/Text/Fmt.ob` (batch W2-text-fmt) and passes the
[F-matrix](TEXT-FMT-TESTS.md) except F35, which needs a reduced arithmetic limit that the module
does not expose (pending). Admission to 1.0 remains a scope decision: the module stays deferred
until a client needs aligned fields. Decisions made in the review are marked *Reviewed*.

Use Text.Fmt to align a label, print a number in another base or choose a fixed number of
fractional digits. A field can replace a STRING or append to a [Text.Builder](TEXT-BUILDER.md).
Both destinations use the same rules. Each call has a concrete argument type. No format language,
variadic arguments, generics or compiler extensions are required by the interface.

## Start with the caller

A compile-time formatter literal built on these rules is possible. The typed procedures work independently of it.

Import F := Text.Fmt and B := Text.Builder. Assume declared locals, initialized outputs and
application procedures. A fresh F.Style uses the dialect's zero initialization.

### A hexadecimal identifier

```oberon
id := F.Hex(48879)
```

The result is "beef". For a fixed-width identifier use the checked form and reuse the style
across calls. For value 48879 the following displays "0000beef".

```oberon
F.Default(code);
code.width := 8;
code.fill := 30X;
IF F.Int(48879, 16, code, id) = F.Ok THEN Show(id) END
```

30X is the CHAR for ASCII zero. For a signed decimal value of -42 the same style gives "-0000042".
Use Text.FromInt or B.AppendInt for plain decimal. No base prefix is inserted.

### A report row

```oberon
F.Default(label);
label.width := 8;
label.align := F.Left;
F.Default(amount);
amount.width := 7;
IF B.Init(row, 64) THEN
  status := F.AppendText(row, "café", label);
  IF status = F.Ok THEN status := F.AppendFixed(row, 12.5, 2, amount) END;
  IF status = F.Ok THEN Display(B.Snapshot(row)) ELSE Report(status) END
END
```

The row contains "café", six spaces and "12.50". Its 15 scalars require 16 UTF-8 bytes.
The two calls commit independently. Reset a staging builder before retrying a whole row.
For atomic publication into another builder, append the completed snapshot once.

### Recover from a tight byte limit

```oberon
F.Default(cell);
cell.width := 4;
IF B.Init(b, 4) THEN
  status := F.AppendText(b, "é", cell);
  IF status = F.NoSpace THEN
    cell.width := 0;
    status := F.AppendText(b, "é", cell)
  END;
  IF status = F.Ok THEN Show(B.Snapshot(b)) END
END
```

The padded field needs five bytes. The first call writes nothing. The retry emits exactly "é".
A smaller width never truncates content. Call Text.Substr explicitly to select fewer scalars.

## Interface

```oberon
TYPE Style* = RECORD
  width*, align*: INTEGER;
  fill*: CHAR
END;

PROCEDURE Default*(VAR style: Style);
PROCEDURE Hex*(value: INTEGER): STRING;

PROCEDURE TextField*(value: STRING; style: Style; VAR result: STRING): INTEGER;
PROCEDURE Int*(value, base: INTEGER; style: Style; VAR result: STRING): INTEGER;
PROCEDURE Fixed*(value: REAL; places: INTEGER; style: Style; VAR result: STRING): INTEGER;

PROCEDURE AppendText*(VAR b: B.Builder; value: STRING; style: Style): INTEGER;
PROCEDURE AppendInt*(VAR b: B.Builder; value, base: INTEGER; style: Style): INTEGER;
PROCEDURE AppendFixed*(VAR b: B.Builder; value: REAL; places: INTEGER; style: Style): INTEGER;
```

B is the local import alias for Text.Builder. TextField avoids shadowing the parent module.
Default sets width to 0, align to Right and fill to 0X. Style is an ordinary copyable record.
The formatter reads it without changing it. Export Right = 0, Left = 1, Center = 2, MaxWidth = 4096
and MaxPlaces = 18. Direct STRING calls cap requested padding at 4096 scalars (at most 16,384 encoded bytes) because they have no destination budget. MaxWidth never limits the input itself. Builder calls accept larger widths under the available byte budget and the Text.Repeat scalar bound. A builder snapshot gives a retained result.
*Reviewed:* MaxPlaces is defined as Text.Real.MaxPlaces so the two limits cannot diverge.

### Layout

1. Produce the unpadded field. Text passes through exactly, including embedded U+0000, LF,
   combining marks and normalization form. Integers and fixed decimals follow the rules below.
2. Measure Unicode scalars as in [Text.Length](TEXT.md). Width is a minimum for the whole field,
   including sign and decimal point. Padding is zero when the content is already wide enough.
   A line break counts as one scalar. No terminal column, grapheme or multiline alignment is implied.
3. The sentinel 0X selects U+0020 space. Any other CHAR supplies one scalar per padding position.
   Right puts all padding before the content. Left puts it after. Center puts half on each side
   with the extra scalar on the right. A literal NUL can occur in content but cannot be selected as fill.
4. Only right-aligned numeric fields with fill 30X place padding after a leading minus sign.
   Ordinary text is never parsed for a sign. Other fills use the layout rules unchanged.

### Numbers

Int uses [Text.Format](CONVERSIONS.md) signed INTEGER spelling for bases 2 through 36, lowercase
digits, a leading minus for negative values and one digit for zero. Never reinterpret a negative
value as an unsigned bit pattern. Hex is exactly base 16 with default style. Support minimum INTEGER
without negating its magnitude. No locale, thousands separator or automatic prefix.

Fixed uses binary64 REAL. Round the exact represented value once to the requested number
of decimal places, nearest with ties to even. Keep the input sign for negative zero and when rounding
to zero. Emit an integer digit before the point, a literal period only when places is positive and
exactly that many fractional digits. No exponent. Reject infinities and NaNs. This operation is for
display. It supplies neither decimal arithmetic nor shortest round-trip conversion.
*Reviewed:* Fixed and AppendFixed produce the unpadded field with Text.Real.FixedBytes, which
implements exactly this rule with bounded scratch (329 bytes) and has passed the X-matrix and a
generated corpus against an exact oracle. Text.Fmt adds no second rounding path. For the shortest
round-trip spelling use Text.FromReal; it is not a Fixed precision.

For example, 1.125 and 1.375 at two places produce "1.12" and "1.38". A source spelling may already
have been rounded to binary64. Scaling with a floating multiply followed by integer conversion can
round twice or overflow. Require a verified conversion with bounded scratch. The largest finite
magnitude has 309 decimal integer digits. Allow up to 329 ASCII bytes before field padding, including
a possible sign, decimal point and 18 fractional digits.

## Errors and ownership

Export Ok = 0 and distinct nonzero named INTEGER statuses. Validate in the following order, even
when no padding is needed. Leave the prior STRING or entire builder state unchanged on failure.
*Reviewed:* the codes follow the table order, InvalidWidth = 1 through NoSpace = 7, so a status
never collides with Ok and a caller can compare against the names only.

| Status | Condition |
|---|---|
| InvalidWidth | negative width, or width above MaxWidth on direct STRING calls |
| InvalidAlign | align is outside Right, Left and Center |
| InvalidBase | integer base outside 2 through 36 |
| InvalidPrecision | places outside 0 through MaxPlaces |
| NonFinite | Fixed receives an infinity or NaN |
| TooLarge | Final scalar or encoded byte length is unrepresentable |
| NoSpace | Complete formatted field exceeds builder Available |

Only relevant checks apply to each procedure. Use separate variables for input and output.
On success overwrite result with one immutable STRING or append the complete field once. Empty
output is successful even when the builder is full. Preserve previously issued snapshots. No sticky
error. A later call can retry with different options. Implicit allocation exhaustion can trap. NoSpace refers only to the configured builder limit.

Compute padding from scalar length, then check encoded size with remaining-space comparisons
before adding or multiplying. For a builder, preflight the entire field including the sign, digits
and both padding runs. A loop of independently committed public appends cannot guarantee rollback.
One valid first implementation preflights, materializes one STRING and invokes B.Append once. A later
private builder operation may avoid this temporary if it has identical failure behavior.
*Reviewed:* the working tree does exactly this. Layout checks Available before constructing padding. Text.Builder.Append checks again before committing, so a refused field leaves text, counters and earlier
snapshots unchanged. Padding is built with Text.Repeat, so a field costs linear work. Do not
publish uninitialized storage, keep borrowed views or rebuild the existing builder prefix per field.

## Integration and release gates

- Text.Fmt depends on Text, Text.Builder and the [conversion primitives](CONVERSIONS.md).
  Keep the dependency one-way. Existing Text.Format owns bounded digit conversion. IO.Fmt.Decimal
  remains the decimal byte primitive. For ordinary Boolean output use Text.FromBool or B.AppendBool.
- Start with text and integer fields. Fixed and AppendFixed are designed together and gated on
  reliable binary64 classification, sign detection, exact rounding and independent reference vectors.
  *Reviewed:* that gate is met by Text.Real (FixedBytes and its evidence in the W2-real-conversion
  report). The [precision gate](CONVERSIONS.md#precision-gate) for general parsing and formatting
  is answered separately by [Text.Real](CONVERSIONS-REAL.md).
- *Reviewed:* Scientific notation (a chosen number of significant digits with an exponent) is a
  separate decision. If admitted it should be `Scientific(value: REAL; digits: INTEGER; style; VAR
  result)` with digits 1 … 17, rounding the exact value once (ties to even) in Text.Real and a
  lowercase `e` exponent as in Text.FromReal. It is not part of the first Text.Fmt release.
- *Reviewed:* Text.Fmt is runtime formatting of values. Compile-time format literals
  and real literal syntax are language decisions
  and must not constrain or be constrained by these procedures.
- Verify module naming, record defaults, CHAR literals, managed result assignment and builder
  atomicity. Target linear work in input plus emitted bytes for a field, apart from amortized builder
  growth. Measure temporary storage and retained values separately.
- Defer templates, user-defined formatters, automatic escaping, currency, localization and terminal
  display width. A literal extension would require its own registry review.

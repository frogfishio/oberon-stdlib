# Everyday text operations

18 December 2026 · Standard library design · Wave 1 batch W1-3 · Client: [tests/text](../../tests/text/check.capt)

**Publish four small operations and one scanner, and leave the other five candidates out.** This
review ranks the [§6 candidates](../../STDLIB-1.0.md#6-everyday-text) by the caller
code they save compared with Cut, Fields, IO.Lines and Builder. Text.Lines and NextLine,
RemovePrefix, RemoveSuffix, Join and Repeat each remove error-prone steps and have bounded
behavior. PadLeft and PadRight belong with width and alignment in
[Text.Fmt](TEXT-FMT.md). IndexOfAny waits for character classes. ReplaceFirst duplicates Cut.
Reverse is not published.

## Ranking

The counts compare equivalent correct caller code. Every candidate was written with existing calls first.

| Rank | Candidate | Lines saved | What the caller no longer has to get right | Decision |
|---|---|---|---|---|
| 1 | SplitLines | 5–6 | One field of look-ahead, the CRLF rule, the final terminator, no 4096-byte limit or re-encoding | Text.Lines and NextLine |
| 2 | Join | 4 | First-separator flag, partly filled arrays, size arithmetic | Text.Join |
| 3 | RemovePrefix, RemoveSuffix | 1 per call, most frequent | Offset arithmetic, repeated affix, a Substr result that can never be FALSE | Both |
| 4 | Repeat | 3 | Overflow check before expansion, quadratic loop | Text.Repeat |
| 5 | PadLeft, PadRight | 0 once Repeat exists | Width unit (scalars, columns or graphemes) | Defer to Text.Fmt |
| 6 | IndexOfAny | 2 | A scalar set written as a STRING | Defer to character classes |
| 7 | Reverse | 2 | Combining marks and CRLF are reordered | Not published |
| 8 | ReplaceFirst | 0 | Cut already does it in one line | Not published |

### 1 · Lines without a trailing empty line

Before, with Fields. The last field must be held back to tell an unterminated line from the
empty field after a final LF, and only terminated lines lose a CR.

```oberon
IF Text.Fields(doc, "\n", scan) & Text.NextField(scan, line) THEN
  WHILE Text.NextField(scan, next) DO
    IF Text.EndsWith(line, "\r") THEN ok := Text.Substr(line, 0, LEN(line) - 1, line) END;
    Process(line); line := next
  END;
  IF LEN(line) > 0 THEN Process(line) END
END
```

The alternative re-encodes valid text, adds a 4096-byte TooLong path and needs a status check:
`Lines.Init(r, Text.Encode(doc))`, a NextText loop, `Lines.Status(r)` and `Lines.Clear(r)`.
After:

```oberon
Text.Lines(doc, scan);
WHILE Text.NextLine(scan, line) DO Process(line) END
```

### 2 · Join

```oberon
result := "";
FOR i := 0 TO n - 1 DO
  IF i > 0 THEN result := result + ", " END;
  result := result + parts[i]
END
```

After: `IF Text.Join(parts, n, ", ", result) THEN Show(result) END`. Join checks the total
size before building, refuses an invalid count and never reads slots at or above count.

### 3 · Remove a known affix

```oberon
IF Text.StartsWith(arg, "--") THEN
  ok := Text.Substr(arg, 2, LEN(arg) - 2, name);
  Option(name)
END;
IF Text.EndsWith(file, ".ob") THEN ok := Text.Substr(file, 0, LEN(file) - 3, base) END
```

After:

```oberon
IF Text.RemovePrefix(arg, "--", name) THEN Option(name) END;
IF Text.RemoveSuffix(file, ".ob", base) THEN Compile(base) END
```

### 4 · Repeat

```oberon
ok := (depth >= 0) & ((depth = 0) OR (2 <= MaxScalars DIV depth));
IF ok THEN indent := ""; FOR i := 1 TO depth DO indent := indent + "  " END END
```

After: `IF Text.Repeat("  ", depth, indent) THEN Emit(indent + line) END`.

### 5 · Padding composes from Repeat

```oberon
IF Text.Repeat(" ", width - LEN(s), fill) THEN s := fill + s END
```

A value already wider than width gives a negative count, which Repeat refuses with fill
unchanged. A separate PadLeft would save no line. Its width must state whether it counts scalars,
terminal columns or graphemes. "e" + U+0301 is two scalars and one column. That decision belongs
with Text.Fmt field widths and alignment, which [§7](../../STDLIB-1.0.md#7-real-numbers-and-formatting) reviews.

### 6 · IndexOfAny

```oberon
i := 0;
WHILE (i < LEN(s)) & ~Text.Contains(" \t,", STR(s[i])) DO INC(i) END
```

A STRING used as a set of scalars is ad hoc. Splitting on any whitespace needs a field scanner
driven by a character class, not an index. Propose it with Text.ASCII or Unicode classes.

### 7 · Reverse

```oberon
r := ""; FOR i := LEN(s) - 1 TO 0 BY -1 DO r := r + STR(s[i]) END
```

This scalar reversal turns "e" + U+0301 + "x" into "x" + U+0301 + "e", which attaches the
accent to x. CR LF becomes LF CR. Flags, emoji sequences and Hangul jamo also break. Grapheme
reversal needs extended grapheme cluster segmentation from UAX #29. That table-driven work
belongs in the separate Unicode package. No common caller needs scalar reversal enough to
publish a call that silently does the wrong thing for text.

### 8 · ReplaceFirst

`IF Text.Cut(s, old, left, right) THEN s := left + new + right END` already replaces the first
match in one line, with the same empty-pattern refusal.

## Published contracts

```oberon
TYPE LineScanner* = RECORD (* private *) END;
PROCEDURE Lines*(s: STRING; VAR scan: LineScanner);
PROCEDURE NextLine*(VAR scan: LineScanner; VAR line: STRING): BOOLEAN;
PROCEDURE ResetLines*(VAR scan: LineScanner);
PROCEDURE RemovePrefix*(s, prefix: STRING; VAR rest: STRING): BOOLEAN;
PROCEDURE RemoveSuffix*(s, suffix: STRING; VAR rest: STRING): BOOLEAN;
PROCEDURE Join*(items: ARRAY OF STRING; count: INTEGER; separator: STRING;
                VAR result: STRING): BOOLEAN;
PROCEDURE Repeat*(s: STRING; count: INTEGER; VAR result: STRING): BOOLEAN;
```

All lengths, counts and positions are Unicode scalars. No operation normalizes, segments
graphemes or treats U+0000 specially. Results are independent managed STRING values. They
survive scanner reset, later calls and the source variable being overwritten.

**Lines and NextLine.** Lines starts or restarts a scan over an immutable source. NextLine returns
TRUE with one line, or FALSE with line unchanged. LF and CR LF end a line and are removed. A bare
CR is payload, including at the end of input. A final terminator does not produce another line,
so "" yields none, "a" and "a\n" yield one, and "\n\n" yields two empty lines. U+2028, U+0085
and form feed are payload. This matches IO.Lines on the UTF-8 encoding, without the 4096-byte
limit. Exhaustion releases the source. A zero record is exhausted. ResetLines abandons a scan early.
Copies advance independently. Each call scans to the next LF and builds the line with balanced
joins. Lines has no failure, because the source is already valid text and nothing expands.

**RemovePrefix and RemoveSuffix.** Return TRUE when s begins or ends with the literal affix, and set
rest to the remainder. An empty affix matches and sets rest to s. FALSE leaves rest unchanged.
Matching is exact scalar comparison, so "é" (U+00E9) does not start with "e", while
"e" + U+0301 does. rest may be the same variable as s.

**Join.** Concatenate items[0] through items[count - 1] with separator between neighbors. The array is
borrowed for the call. An empty separator concatenates. count = 0 yields "", and count = 1 yields
items[0] unchanged. FALSE leaves result unchanged when count is negative, count exceeds LEN(items)
or the result would exceed the scalar limit below. The size check subtracts from the remaining
room, so it cannot overflow. result may be one of the items.

**Repeat.** Concatenate count copies of s. count = 0 or empty s yields "". FALSE leaves result unchanged
when count is negative or LEN(s) × count would exceed the limit. Repeat tests
`LEN(s) <= MaxScalars DIV count` and never multiplies. Doubling keeps the recursion depth logarithmic.
result may be the variable passed as s.

## One encoded-size boundary

Join and Repeat refuse a result longer than **MaxScalars = 2305843009213693951**, which is maximum
INTEGER DIV 4. A STRING within that bound has a UTF-8 size that fits INTEGER even if every scalar takes
four bytes. UTF8Length and Encode of any result cannot overflow. Path uses the same bound. The
check happens before any allocation. Runtime allocation failure for a representable but very large
result is a separate runtime concern, as for Replace and `+`. Use Text.Builder for a
caller-chosen byte budget.

| Operation | Limit and unit | Check | Behavior at the limit |
|---|---|---|---|
| Text.Builder | Caller's maxBytes, UTF-8 bytes | Per scalar, against remaining room | Last fitting append succeeds. Next scalar refused atomically. Snapshots kept. |
| Text.Join, Text.Repeat | MaxScalars, scalars | Division or subtraction before building | Result preserved on refusal |
| Text.Encode | None. Output is UTF8Length(s) bytes | — | Safe whenever LEN(s) ≤ MaxScalars |
| Text.Replace | Maximum INTEGER, scalars | Division before building | **Accepts up to four times the encodable size** |
| Text.Decode, DecodeField | Input bytes | Strict validation before building | NeedMore or Malformed at the lead byte. Output preserved. |

The client checks this with reduced limits. Splits.ob takes the 30-byte payload
"a🙂é€\0e" + U+0301 + four "🙂". At every byte split, DecodeField and Decode accept a prefix or
suffix only on a scalar boundary. Otherwise, a prefix reports NeedMore at the preceding boundary, and a
suffix reports Malformed at its first byte. Replacing any byte with FF reports Malformed at the
scalar's lead byte. A Builder with every limit from 0 to 31 bytes accepts exactly the scalars that fit.
It refuses the next one, keeps earlier snapshots and re-encodes them to the same byte prefix.
Limit.ob rebuilds Text with MaxScalars = 4. Four four-byte scalars then occupy exactly 16 bytes,
which is also the Builder limit. Repeat, Join and Builder accept the last 🙂, refuse the fifth
and preserve their outputs. Encode returns 16 bytes, and Decode round-trips them.

**Replace finding.** Replace's guard uses maximum INTEGER scalars, so its result can need up to four
times the largest byte size Encode and UTF8Length can count. The reduced-bound build in `tests/text/check.capt`
builds limits/ReplaceLimit.ob. Unpatched Replace accepts five four-byte
scalars. With the proposed two-line patch, which deletes the local MaxLength and compares against
MaxScalars, it refuses them and preserves result. Replace is owned elsewhere. The patch awaits
review.

## Acceptance cases

| IDs | File | Covers |
|---|---|---|
| A01–A25 | Cases.ob | Prefix and suffix hits, misses, empty input and affix, whole match, NUL, CR, CRLF, combining mark, precomposed versus decomposed, supplementary scalars, rest aliasing s |
| L01–L24 | Cases.ob | Empty input, LF, CRLF, bare CR, CR CR LF, trailing terminators, empty lines, NUL, supplementary scalars, combining mark at line start, Unicode separators as payload, replayed through IO.Memory.Lines |
| R01–R19 | Cases.ob | Zero, one and many copies, empty s, negative counts, maximum INTEGER, the first count over MaxScalars for lengths 1, 2 and 3, combining marks, NUL, CRLF |
| J01–J15 | Cases.ob | Empty and absent fields, trailing empty field, empty separator, single item, full array, NUL and supplementary separators, combining mark across a join, count −1 and LEN + 1 |
| — | Ownership.ob | Zero scanner, copies, restart, reset, retained lines, 10,000 CRLF lines, Repeat 0–70 and 100,001, Join of 1,000 items, aliasing, documented examples |
| — | Splits.ob | Every split and corrupted byte through DecodeField, Decode and Builder |
| — | limits/Limit.ob | Reduced MaxScalars boundary shared by Repeat, Join, Builder, Encode and Decode |

`tests/text/check.capt` recomputes every A, L, R and J expectation with independent text models, the split rules with
a strict UTF-8 decoder and MaxScalars from 2⁶³ − 1. It builds unoptimized and -O clients
with heap statistics and requires live_records=0. It also confirms that LineScanner fields are
private. The operations allocate managed values, so this client has no `--heap none` profile.

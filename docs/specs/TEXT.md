# Text · everyday STRING operations

[Choosing a text API](TEXT-GUIDE.md) · Start here for managed text. For existing terminated buffers see [Text.Strings](STRINGS.md).

16 December 2026 · Design candidate · [Acceptance cases](TEXT-TESTS.md)

Import Text for everyday work on immutable STRING objects. Import Text.Parse or Text.UTF8 as well when checking their named conversion statuses. A plain literal works directly.
The caller never supplies a terminator, guesses an output capacity or frees a result. An empty string
is a real value. A failed lookup must be distinguishable from finding an empty field.

## Start with the caller

The native client covers inspection, extraction, literal search, Cut,
trimming, ASCII casing, Concat, Replace, incremental Fields, integer and Boolean
conversions and all three UTF-8 conversions. Assume declared locals, separate initialized outputs and application
procedures such as Report. No methods, generics, overloading or multiple return values are required.

### Recognize a command

```oberon
IF Text.EqualFoldASCII(Text.Trim(command), "help") THEN
  ShowHelp
END
```

This accepts padded ASCII commands without making the caller lowercase both operands. No locale
changes the answer. For display, Text.LowerASCII("CAFÉ") gives "cafÉ". Reserve full Unicode case
mapping for a versioned Unicode library.

### Read a setting and explain a bad value

```oberon
IF Text.Cut(line, "=", key, field) THEN
  IF Text.Equal(Text.Trim(key), "port") THEN
    status := Text.ParseInt(Text.Trim(field), port, at);
    IF status = P.Ok THEN
      Show(Text.Concat("port=", Text.FromInt(port)))
    ELSE
      Report(status, at)
    END
  END
ELSE
  MissingEquals
END
```

Import P := Text.Parse for the shared status names. For "port=" parsing reports MissingDigits
at 0. For "port= 90x0" the error is at 2 in the trimmed value. A caller needing original byte
positions should use [IntegerField](CONVERSIONS.md) on the original bytes. Port bounds are a
separate application check. This example handles one delimiter, with no quoting or TOML grammar.

### Save a field before the next read

```oberon
IF Bytes.Prefix(scratch, used, live) THEN
  status := Text.DecodeField(scratch, live, line, at);
  IF status = U.Ok THEN
    IF Text.Cut(line, "=", key, field) THEN
      saved := Text.Trim(field)
    END
  ELSE
    Report(status, at)
  END
END
```

Import Bytes and U := Text.UTF8. Given a complete line "token=a=b", saved remains "a=b" after
scratch is refilled and line, key and field are overwritten. Handle a failed Prefix as a caller
range error. saved changes only on success. DecodeField is for a complete field. A stream reader
must first assemble a complete line or preserve incomplete UTF-8 across reads.

### Walk a list without building a collection

```oberon
IF Text.Fields("a,,b,", ",", scan) THEN
  WHILE Text.NextField(scan, item) DO
    Process(item)
  END
END
```

The four calls to Process receive "a", "", "b" and "". A scanner owns managed STRING values for
source and separator. The caller cannot accidentally continue against a different line. This costs
retention of the source until exhaustion, reset or end of scope. Each field may allocate.

## Coordinates and value semantics

Use zero-based Unicode scalar positions throughout Text. CHAR denotes one scalar. Length counts
scalars, UTF8Length counts encoded bytes. Neither measures display width or grapheme clusters.
For "Aé🙂Z" the lengths are 4 and 8. Substr at 1 with count 2 yields "é🙂". A combining mark can
be selected separately. Preserve embedded U+0000, line endings, BOM and normalization form.
The library never inspects a STRING record layout or assumes a pointer, an array or a cached length.

Inputs are read by value. Results can safely cross module boundaries and outlive their inputs.
Implementations may share immutable storage. No promise of pointer identity, zero-copy slicing or
constant-time indexing. Keep VAR outputs distinct from one another and from inputs in this candidate.
On a recoverable failure preserve all outputs except explicitly documented diagnostic positions.
Managed storage exhaustion follows the runtime policy, which must be confirmed before release.

## Proposed public surface

### Inspect and extract

```oberon
PROCEDURE Length*(s: STRING): INTEGER;
PROCEDURE UTF8Length*(s: STRING): INTEGER;
PROCEDURE IsEmpty*(s: STRING): BOOLEAN;
PROCEDURE IsBlank*(s: STRING): BOOLEAN;
PROCEDURE CharAt*(s: STRING; index: INTEGER; VAR ch: CHAR): BOOLEAN;
PROCEDURE Substr*(s: STRING; start, count: INTEGER; VAR part: STRING): BOOLEAN;
PROCEDURE Equal*(a, b: STRING): BOOLEAN;
PROCEDURE EqualFoldASCII*(a, b: STRING): BOOLEAN;
PROCEDURE Compare*(a, b: STRING): INTEGER;
```

CharAt returns FALSE outside [0, Length). Substr takes exactly count scalars. Check start in
[0, Length] before comparing count against Length minus start. Reject negative counts. Never clamp.
An empty slice at the end succeeds. IsEmpty tests length zero. IsBlank accepts empty text and runs of
U+0009 through U+000D and U+0020 only. Equal compares exact scalar content. Compare returns -1, 0
or 1 by scalar order, shorter prefix first. EqualFoldASCII equates A–Z with a–z only.

### Search and split

```oberon
PROCEDURE StartsWith*(s, prefix: STRING): BOOLEAN;
PROCEDURE EndsWith*(s, suffix: STRING): BOOLEAN;
PROCEDURE Contains*(s, needle: STRING): BOOLEAN;
PROCEDURE Find*(s, needle: STRING): INTEGER;
PROCEDURE FindFrom*(s, needle: STRING; start: INTEGER): INTEGER;
PROCEDURE LastIndex*(s, needle: STRING): INTEGER;
PROCEDURE Count*(s, needle: STRING): INTEGER;
PROCEDURE Cut*(s, separator: STRING; VAR left, right: STRING): BOOLEAN;

TYPE Scanner* = RECORD (* private managed values and traversal state *) END;
PROCEDURE Fields*(s, separator: STRING; VAR scan: Scanner): BOOLEAN;
PROCEDURE NextField*(VAR scan: Scanner; VAR item: STRING): BOOLEAN;
PROCEDURE Reset*(VAR scan: Scanner);
```

Search is exact and literal. Return absolute scalar positions or -1 for absence. FindFrom includes
start and returns -1 outside [0, Length]. LastIndex allows overlapping candidates. Empty needles
match at every boundary, so the three predicates succeed and LastIndex returns Length. Count counts
left-to-right non-overlapping matches and returns zero for an empty needle.

Cut removes the first complete separator and returns TRUE even for empty sides. An absent or empty
separator returns FALSE. Fields starts or restarts traversal. An empty separator returns FALSE and
preserves the previous scan. NextField consumes whole separators without overlap, emits the final
field once even on empty input, then releases the scanner's source and separator. FALSE leaves item
unchanged. Reset abandons iteration and releases both holdings. New, reset and exhausted scanners
return FALSE repeatedly. Copying an active scanner gives an independent cursor over the same values.

### Transform

```oberon
PROCEDURE Trim*(s: STRING): STRING;
PROCEDURE TrimLeft*(s: STRING): STRING;
PROCEDURE TrimRight*(s: STRING): STRING;
PROCEDURE LowerASCII*(s: STRING): STRING;
PROCEDURE UpperASCII*(s: STRING): STRING;
PROCEDURE Concat*(left, right: STRING): STRING;
PROCEDURE Replace*(s, old, replacement: STRING; VAR result: STRING): BOOLEAN;
```

Trim uses exactly IsBlank's set at the requested edges. ASCII casing changes only the 26 corresponding
letters. Concat preserves both operands in order. Replace rejects an empty old value with FALSE.
Otherwise return TRUE and replace every non-overlapping match from the left. Never rescan inserted
text. An empty replacement deletes matches. No match returns the original content successfully.
Replace counts matches before building the result. For positive growth it checks
the available scalar count divided by the number of matches before constructing
balanced halves. A result longer than MaxScalars (maximum INTEGER DIV 4) scalars
returns FALSE and preserves result, so its UTF-8 size always fits INTEGER. Runtime allocation failure remains a separate runtime concern. Use [Buf](BUF.md) for repeated bounded assembly in loops.
For incremental STRING construction with a byte ceiling, see [Text.Builder](TEXT-BUILDER.md).
For advanced layout see the [deferred Text.Fmt design](TEXT-FMT.md).

### Numbers, flags and UTF-8

```oberon
PROCEDURE ParseInt*(s: STRING; VAR value, errorAt: INTEGER): INTEGER;
PROCEDURE FromInt*(value: INTEGER): STRING;
PROCEDURE ParseBool*(s: STRING; VAR value: BOOLEAN; VAR errorAt: INTEGER): INTEGER;
PROCEDURE FromBool*(value: BOOLEAN): STRING;
PROCEDURE Encode*(s: STRING): BYTES;
PROCEDURE Decode*(src: BYTES; VAR text: STRING; VAR errorAt: INTEGER): INTEGER;
PROCEDURE DecodeField*(src: ARRAY OF BYTE; part: Bytes.Range;
                       VAR text: STRING; VAR errorAt: INTEGER): INTEGER;
```

A STRING parser consumes embedded U+0000 as input, so it can report an invalid digit there.
Use [Text.Parse and Text.Format](CONVERSIONS.md) grammar, signed INTEGER limits, canonical output
and status constants. Parse the entire input with no implicit trimming. Report scalar positions,
including the end boundary for missing input. Success sets errorAt to -1. Failure preserves value.
Text/Conversions.ob delegates to Text.Parse and Text.Format. Both grammars
are ASCII. One byte per scalar preserves positions, with zero marking a rejected
non-ASCII scalar. ParseInt skips a leading zero only if another digit follows.
It adds the skipped count back to any error position. A sign plus 20 significant
digits suffices to detect signed 64-bit overflow. ParseBool needs at most six
scalars to detect an extra character after "false". Both use fixed scratch
regardless of input length. FromInt uses Text.Format.Integer with space for
20 characters and a terminator. FromBool returns a lowercase literal.

Encode yields exact UTF-8 with no added BOM or terminator. Both decoders follow [Text.UTF8](UTF8.md)
validation and status names. Report the first failing sequence's initial byte, absolute within src.
NeedMore means truncated input here. InvalidRange and success both set errorAt to -1. Check status first. On failure
preserve text. Never replace bad input. These checked entry points require validation before any
trapping conversion in draft §5.4. DecodeField must create a lasting value independent of mutable input.

The managed conversion decision covers all three operations.
Encode and Decode are implemented in src/Text/Codec.ob.
DecodeField is implemented in src/Text.ob.
It counts scalars with UTF8.Next before constructing a managed result using
balanced STRING joins and STR(CHAR). This preserves U+0000. T31 and E16 are
in tests/utf8/src/Fields.ob. The native client also imports
Text.Parse, Text.Strings and Text.UTF8 alongside Text. Core.ob and Search.ob
implement the scalar operations. Literal search compares candidates directly
and can take O(n × m) comparisons. Extraction and casing use balanced joins.

## Remaining decisions

- Prefer Text as the public module and STRING as the single type identity. Resolve draft §5.2's Strings name in one place.
  Avoid publishing parallel synonyms. A possible Text.String alias must preserve exact identity.
- Reconcile Length, Equal and Concat with draft LEN, equality and + before freezing exports.
  Confirm safe scalar traversal and construction, managed results, record copies, default scanner
  initialization, maximum representable lengths and failure policy. No object layout is prescribed.
- Fields keeps a scalar cursor and resumes FindFrom there. With a fixed separator,
  search visits a linear number of candidates. Field materialization is separate
  and may copy O(k log k) scalars for a field of length k. See [T33–T34](TEXT-TESTS.md#release-checks).
  Join over a borrowed array with an explicit count is in the working tree, under review
  ([everyday text](TEXT-EVERYDAY.md)). A collection-returning Split stays deferred.
- Keep [Text.Strings](STRINGS.md) for bounded terminated CHAR arrays, [Bytes](BYTES.md) for raw
  data and [Text.UTF8](UTF8.md) for strict bounded decoding. Use Text.ASCII.IsAlpha and IsDigit for
  individual ASCII classifications. No implicit conversion of CSTRING, regex or byte arrays is required.

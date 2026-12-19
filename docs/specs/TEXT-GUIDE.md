# Choosing a text API

17 December 2026 · Library design · [Acceptance cases](TEXT-GUIDE-TESTS.md)

**Start with Text for STRING.** Choose a different module when the data already lives in a fixed
buffer, diagnostics need original byte offsets or repeated construction needs an explicit limit.
The examples label proposed calls separately from the 0.1.0 source.

## Everyday text

```oberon
IMPORT Text;

title := Text.Trim("  café  ");
message := Text.Concat("Hello, ", title);
IF Text.EndsWith(name, ".ob") THEN Compile(name) END
```

These are fragments with declared locals. Text works on immutable STRING objects. No terminator,
output buffer or caller allocator. Positions count Unicode scalars. Use Text.UTF8Length for encoded
bytes. Trim uses ASCII whitespace. Explicit ASCII case operations leave other characters unchanged.

| I want to | Start here |
|---|---|
| Look up one character or a substring | Text.CharAt or Text.Substr with a checked output |
| Test a command or suffix | Text.EqualFoldASCII or Text.EndsWith |
| Locate or split text | Text.Find for a position, Text.Cut for the first pair, Text.Fields and NextField for repeated fields |
| Iterate lines of a STRING · working tree | Text.Lines and NextLine |
| Strip a known prefix or suffix · working tree | Text.RemovePrefix or RemoveSuffix |
| Render an integer or flag | Text.FromInt or Text.FromBool |
| Parse an integer or flag | Text.ParseInt or Text.ParseBool, with Text.Parse status names |
| Read or write a REAL · working tree | Text.ParseReal and Text.FromReal, with Text.Parse status names |
| Lay out a field with width, alignment or fill · working tree | [Text.Fmt](TEXT-FMT.md). Its admission to 1.0 is undecided |
| Convert between STRING and BYTES | Text.Encode or checked Text.Decode, with Text.UTF8 status names for decoding |
| Assemble many pieces | [Text.Builder](TEXT-BUILDER.md) with an explicit UTF-8 byte limit |

### A setting with a useful error

```oberon
IMPORT Text, Parse := Text.Parse;

IF Text.Cut(line, "=", key, field) THEN
  status := Text.ParseInt(Text.Trim(field), port, at);
  IF status = Parse.Ok THEN
    Show(Text.FromInt(port))
  ELSE
    ReportNumber(status, at)
  END
ELSE
  MissingSeparator
END
```

For "port= 0042" the displayed text is "42". For "port= 90x0" report InvalidDigit at scalar 2
in the trimmed field. Missing "=" and an empty right side are different outcomes. When the client
needs the position in the original byte input, parse its live range with Text.Parse.IntegerField.
Do not reconstruct byte coordinates from a transformed STRING.

## When the caller owns the buffer

| Representation | Read a decimal | Write a decimal | Success unit |
|---|---|---|---|
| STRING · implemented | Text.ParseInt | Text.FromInt | Managed value, diagnostics in scalars |
| ARRAY OF CHAR · existing | Text.Parse.Integer | Text.Format.Integer | CHAR count before the required 0X |
| Exact ARRAY OF BYTE · existing | Text.Parse.IntegerBytes | IO.Fmt.Decimal | Byte count, no terminator |
| Live byte prefix · existing | Text.Parse.IntegerBytesPrefix | IO.Fmt.Decimal | Use the returned byte count |
| Byte field at an offset · working tree | Text.Parse.IntegerField | Format into separate scratch, then append the live prefix with Buf | Diagnostic byte index in the supplied array |
| Explicit base · working tree | Text.ParseIntBase, Text.Parse.IntegerBase, IntegerBaseBytes or IntegerBaseField | Text.FromIntBase, Text.Format.IntegerBase or IntegerBaseBytes | Same as the decimal form of each representation |
| UINT64 · working tree | Text.Unsigned.ParseField | Text.Unsigned.FormatBytes | Byte count or byte index. Needs oberon-host |
| REAL · working tree | Text.Real.ParseField | Text.Real.FormatBytes or FixedBytes | Byte count or byte index. Portable |

### Existing byte-buffer round trip

```oberon
IMPORT Wire := IO.Fmt, Parse := Text.Parse;

n := Wire.Decimal(digits, -42);
IF n >= 0 THEN
  status := Parse.IntegerBytesPrefix(digits, n, value, at)
END
```

With room for three bytes the payload is 2D 34 32. A larger buffer may still contain old digits
after the count. In 0.1.0 the parser success code is 0. Use Parse.Ok once the named constants are
exported. Inspect status before using value. A two-byte destination returns -1 unchanged.

### Existing CHAR-buffer client

```oberon
IMPORT Chars := Text.Strings, Format := Text.Format;

n := Format.Integer(digits, -42);
IF n >= 0 THEN length := Chars.Length(digits) END
```

Here digits is an ARRAY OF CHAR with at least four elements. Both counts are three. The fourth
element holds 0X. This family remains useful for existing terminated buffers. Do not convert an
arbitrary STRING to that representation just to call Trim. Embedded U+0000 would lose its meaning.

## Scope decisions

| Module | Design direction |
|---|---|
| [Text](TEXT.md) | Primary application surface. Keep checked access, search, transformations, canonical conversions and encoding together. Resolve overlap with draft operators before freezing exports. |
| [Text.Strings](STRINGS.md) | Preserve the ten existing CHAR-array calls. Defer all 14 proposed additions, including Part-based splitting and scanning. Reconsider individual calls only for a concrete bounded CHAR client. |
| Text.ASCII | Keep the five existing classification and case operations. Prefer these for individual CHAR classification. Do not duplicate them on STRING without defining what a whole-string predicate means. |
| [Text.Parse](CONVERSIONS.md) | Own numeric grammar, named statuses and original-buffer diagnostics. Preserve all three existing integer parsers. |
| [Text.Format](CONVERSIONS.md#textformat) | Own canonical fixed-destination conversions other than existing IO.Fmt operations. Keep Integer for CHAR. Drop the unshipped IntegerBytes formatter alias. |
| IO.Fmt | Keep Decimal, HexByte, HexRow and HexPrefix. Decimal is the sole public decimal-only formatter for byte arrays. HexRow is a dump row, not a general hex codec. |
| [Text.Builder](TEXT-BUILDER.md) | Build managed text with independent snapshots. AppendInt and AppendBool earn their place by appending an entire field atomically without caller scratch. |
| [Text.Real](CONVERSIONS-REAL.md) | Working tree, under review. Binary64 parsing, shortest output and fixed places in caller byte arrays. Heap-free and portable. Text.ParseReal and FromReal delegate to it. |
| [Text.Fmt](TEXT-FMT.md) | All eight layout procedures are in the working tree, under review. Admission to 1.0 is undecided until a client needs width, fill or precision. No basic conversion depends on this module. |

The conversion design retains explicit-base operations. A caller with a dynamic base should not
have to branch for base 10. Require identical decimal results there. For a known decimal destination
use the shortest call in the table. Keep IO.Fmt.Decimal independent of host IO. Text.Format.Integer
already delegates to it. New entry points must share canonical digit rules and preserve their own
destination and failure contracts. Avoid round trips through STRING for bounded calls.

### Naming and compatibility

Keep one spelling per task and representation. No duplicate atoi, itoa or IntegerString exports.
Preserve Text.Parse.IntegerBytes, which consumes bytes. Only the proposed formatter of the same
name was redundant. Keep the existing conversion status owner instead of exporting a second
set of Text-level constants. In advanced examples importing both Fmt modules, use
`IMPORT Wire := IO.Fmt, Layout := Text.Fmt;`. The dialect binds the last segment by default.

The original character-array extensions and rich layout examples remain available for review.
Their deferral changes no 0.1.0 behavior. Keep the compiler-only formatter literal proposal separate
from everyday formatting. Feature admission still requires public clients, ownership evidence and
the shared error convention.

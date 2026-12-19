# Text and conversion

[Module index](../README.md#modules) · [Exact signatures](Signatures.md)

Use `Text` for managed STRING values, `Text.UTF8` for reusable byte buffers and `Text.Builder` for growing output under a byte budget. Choose `Text.Fmt` for layout, `Text.Format` for bounded integer writes. `Text.Strings` handles legacy CHAR arrays.

The examples are independent call fragments. Import only the modules you use. These aliases and variable types show how to read the tables.

```oberon
IMPORT Text, Bytes, U := Text.UTF8, B := Text.Builder, F := Text.Fmt,
       P := Text.Parse, W := Text.Format, N := Text.Unsigned,
       R := Text.Real, S := Text.Strings, A := Text.ASCII;
VAR s, t, left, right: STRING; encoded: BYTES; items: ARRAY 2 OF STRING;
    ch: CHAR; n, at, pos, scalar, status: INTEGER; word: UINT64;
    flag: BOOLEAN; x: REAL; src: ARRAY 2 OF BYTE; dst: ARRAY 329 OF BYTE;
    chars, suffix, out: ARRAY 66 OF CHAR; part: Bytes.Range;
    fields: Text.Scanner; lines: Text.LineScanner; scan: R.Scanner;
    b: B.Builder; style: F.Style;
```

Indices start at zero. Keep input and writable output variables distinct. Managed results survive later assignments to the input and reuse of scratch storage. Procedures taking arrays use caller storage during the call. A Boolean predicate answers a question. For a checked write returning BOOLEAN, FALSE preserves the prior output. For a status result, compare with the named constant in the correct module.

## Managed strings

Positions and counts use Unicode scalars. Combining marks count separately. NUL is data. Matching is literal without normalization. ASCII whitespace comprises space and codes 9 through 13.

| Operation | Example | Result |
|---|---|---|
| `Text.Length` | `Text.Length("café")` | 4 scalars |
| `Text.UTF8Length` | `Text.UTF8Length("café")` | 5 encoded bytes |
| `Text.IsEmpty` | `Text.IsEmpty(" ")` | FALSE |
| `Text.IsBlank` | `Text.IsBlank(" ")` | TRUE for empty or all ASCII whitespace |
| `Text.CharAt` | `Text.CharAt("café", 3, ch)` | Writes é. FALSE outside the string |
| `Text.Substr` | `Text.Substr("café", 2, 2, t)` | "fé". FALSE for an invalid interval. Empty suffix allowed |
| `Text.Equal` | `Text.Equal("A", "a")` | FALSE |
| `Text.Compare` | `Text.Compare("a", "b")` | Lexical order, −1 here, 0 for equal, 1 for greater |
| `Text.EqualFoldASCII` | `Text.EqualFoldASCII("GET", "get")` | TRUE. Only ASCII letters fold |
| `Text.LowerASCII` | `Text.LowerASCII("CAFÉ")` | "cafÉ" |
| `Text.UpperASCII` | `Text.UpperASCII("café")` | "CAFé" |
| `Text.Trim` | `Text.Trim(" a ")` | "a" |
| `Text.TrimLeft` | `Text.TrimLeft(" a ")` | "a " |
| `Text.TrimRight` | `Text.TrimRight(" a ")` | " a" |
| `Text.Concat` | `Text.Concat("x", "y")` | "xy". Same as +, no recoverable size result |
| `Text.StartsWith` | `Text.StartsWith("abc", "ab")` | TRUE, also for empty prefix |
| `Text.EndsWith` | `Text.EndsWith("abc", "bc")` | TRUE, also for empty suffix |
| `Text.RemovePrefix` | `Text.RemovePrefix("id=42", "id=", t)` | "42". FALSE on mismatch |
| `Text.RemoveSuffix` | `Text.RemoveSuffix("a.ob", ".ob", t)` | "a". FALSE on mismatch |

### Finding and splitting

Search indices return −1 on a miss. An empty needle matches at each boundary, except Count deliberately reports zero. Replace, Join and Repeat refuse results above MAX(INTEGER) DIV 4 scalars before building them.

| Operation | Example | Result |
|---|---|---|
| `Text.Find` | `Text.Find("banana", "ana")` | 1, the first match |
| `Text.FindFrom` | `Text.FindFrom("banana", "ana", 2)` | 3, absolute index. Invalid start gives −1 |
| `Text.LastIndex` | `Text.LastIndex("banana", "ana")` | 3. Empty needle gives length |
| `Text.Contains` | `Text.Contains("a", "")` | TRUE |
| `Text.Count` | `Text.Count("aaa", "aa")` | 1 nonoverlapping match |
| `Text.Cut` | `Text.Cut("k=a=b", "=", left, right)` | "k" and "a=b". FALSE for absent or empty separator |
| `Text.Replace` | `Text.Replace("aaa", "aa", "b", t)` | "ba". Replaces disjoint matches. Empty pattern fails. No match succeeds unchanged in content |
| `Text.Join` | `Text.Join(items, 2, ",", t)` | Joins first two strings. Count must be 0 through LEN(items). Zero gives empty |
| `Text.Repeat` | `Text.Repeat("ab", 2, t)` | "abab". Negative count fails |
| `Text.Fields` | `Text.Fields("a,,", ",", fields)` | Starts a Text.Scanner. Empty separator fails and preserves the scan |
| `Text.NextField` | `Text.NextField(fields, t)` | Successive calls yield "a", "", "". Empty input has one empty field |
| `Text.Reset` | `Text.Reset(fields)` | Drops source and separator early |
| `Text.Lines` | `Text.Lines("a\r\nb\n", lines)` | Starts a Text.LineScanner. LF and CRLF delimit lines. Bare CR is data |
| `Text.NextLine` | `Text.NextLine(lines, t)` | Yields "a" then "b". No phantom final line or line for empty input |
| `Text.ResetLines` | `Text.ResetLines(lines)` | Drops an unfinished source |

Each scanner retains its input until reset, successful restart or delivery of the last result. An exhausted Next call returns FALSE and leaves the last output intact. Keep returned strings as long as needed. For a stream use IO.Lines.

## UTF-8 boundaries

Use a Bytes.Range with `part.start` and `part.count` in bytes. Whole-array operations include every element. On the bytes C3 A9, set start to 0 and count to 2. Status results below belong to Text.UTF8. Validation and decoding set `at` to −1 for Ok or InvalidRange, otherwise to the absolute byte index of the failing sequence's lead. NeedMore means a valid prefix needs further bytes. Preserve that suffix across reads. Malformed means adding bytes will not repair it. Failure preserves decoded output.

| Operation | Example | Result |
|---|---|---|
| `Text.Encode` | `encoded := Text.Encode("é")` | Managed BYTES, C3 A9 without a terminator |
| `Text.Decode` | `Text.Decode(encoded, t, at)` | U.Ok and retained "é" on this input |
| `Text.DecodeField` | `Text.DecodeField(src, part, t, at)` | Decodes only the selected bytes. InvalidRange for bad bounds |
| `Text.UTF8.Valid` | `U.Valid(src)` | TRUE only for complete valid UTF-8 |
| `Text.UTF8.Count` | `U.Count(src)` | 1 here. −1 for incomplete or malformed input |
| `Text.UTF8.Validate` | `U.Validate(src, part, at)` | U.Ok for a complete field, including empty |
| `Text.UTF8.Next` | `U.Next(src, part, scalar)` | U.Ok writes 233 and advances part by two bytes. Done for empty. Only Ok changes either output |
| `Text.UTF8.Width` | `U.Width(233)` | 2 bytes. −1 for surrogates or outside U+0000 through U+10FFFF |
| `Text.UTF8.Encode` | `U.Encode(dst, pos, 233)` | U.Ok advances pos by two. InvalidRange, InvalidScalar or NoSpace preserves cursor and bytes |

## Building and laying out output

Initialize a Text.Builder.Builder with a UTF-8 byte budget. This limits the result size, without preallocating that much storage. Every append succeeds in full or returns FALSE with the entire builder intact. A sequence of calls can still leave earlier successful appends in place.

| Operation | Example | Result |
|---|---|---|
| `Text.Builder.Init` | `B.Init(b, 5)` | Clears b and sets limit. Negative limit fails without resetting |
| `Text.Builder.Append` | `B.Append(b, "café")` | Fits five empty bytes exactly |
| `Text.Builder.Length` | `B.Length(b)` | 4 scalars after that append |
| `Text.Builder.UTF8Length` | `B.UTF8Length(b)` | 5 bytes used |
| `Text.Builder.Available` | `B.Available(b)` | 0 bytes remaining |
| `Text.Builder.Snapshot` | `s := B.Snapshot(b)` | Managed STRING survives reset and subsequent writes |
| `Text.Builder.Reset` | `B.Reset(b)` | Clears contents and keeps the byte limit |
| `Text.Builder.AppendChar` | `B.AppendChar(b, 41X)` | Adds A |
| `Text.Builder.AppendInt` | `B.AppendInt(b, -42)` | Adds "-42" |
| `Text.Builder.AppendBool` | `B.AppendBool(b, TRUE)` | Adds "true" |
| `Text.Builder.AppendLine` | `B.AppendLine(b, "OK")` | Adds "OK" plus LF atomically |

Use Text.Fmt.Style for minimum widths in Unicode scalars. Align to F.Left, F.Center or F.Right and fill with one CHAR (0X selects space). Longer values remain whole. Fixed precision ranges from 0 to F.MaxPlaces (18).

Direct STRING calls TextField, Int and Fixed accept widths from zero to F.MaxWidth (4096). That bounds added padding to 16,384 UTF-8 bytes without a caller budget. For larger widths use AppendText, AppendInt or AppendFixed with a Text.Builder. For example, at width 4097, padding "é" with "🙂" requires 4096 four-byte fills and two content bytes. A fresh builder with 16,386 available bytes fits exactly. One byte less returns F.NoSpace before creating the padding. Take a snapshot for an independent STRING.

Negative widths always return InvalidWidth. Widths above MaxWidth return InvalidWidth only on direct calls. Builders check representable field size (TooLarge) before available UTF-8 bytes (NoSpace). Check F.Ok before consuming the field. All status failures preserve the previous result, builder and snapshots. Implicit allocation can still trap if the process heap is exhausted.

| Operation | Example | Result |
|---|---|---|
| `Text.Fmt.Default` | `F.Default(style)` | Zero width, right alignment, spaces |
| `Text.Fmt.Hex` | `F.Hex(-42)` | "-2a" |
| `Text.Fmt.TextField` | `F.TextField("µ", style, t)` | Set style.width to 2 after Default for one leading space |
| `Text.Fmt.Int` | `F.Int(42, 16, style, t)` | Formats 2a with requested padding |
| `Text.Fmt.Fixed` | `F.Fixed(1.25, 1, style, t)` | 1.2 with ties to even |
| `Text.Fmt.AppendText` | `F.AppendText(b, "ok", style)` | Appends padded text |
| `Text.Fmt.AppendInt` | `F.AppendInt(b, 42, 2, style)` | Appends binary 101010 with layout |
| `Text.Fmt.AppendFixed` | `F.AppendFixed(b, 1.5, 2, style)` | Appends 1.50 with layout |

## Integer and flag conversions

Parse an entire token without trimming. Signed input accepts an optional + or − (ASCII hyphen). Unsigned input rejects both signs. Bases run from 2 through 36, with either case for digits above nine and no special prefix. Flags are exactly lowercase true or false.

Parsers return Text.Parse statuses. Only P.Ok changes the value. The diagnostic `at` counts STRING scalars, CHAR elements or absolute bytes in the source array. P.Ok, P.InvalidBase and P.InvalidRange set it to −1. P.MissingDigits can point just past the token. P.InvalidDigit and P.Overflow point at the offending digit position. P.InvalidBoolean identifies the first mismatch or missing character. For the legacy prefix exception see IntegerBytesPrefix below.

| Operation | Example | Result |
|---|---|---|
| `Text.ParseInt` | `Text.ParseInt("-42", n, at)` | P.Ok with n = −42 |
| `Text.ParseIntBase` | `Text.ParseIntBase("+2A", 16, n, at)` | P.Ok with n = 42 |
| `Text.ParseUInt` | `Text.ParseUInt("18446744073709551615", word, at)` | Largest UINT64 |
| `Text.ParseUIntBase` | `Text.ParseUIntBase("2a", 16, word, at)` | P.Ok with unsigned 42 |
| `Text.ParseBool` | `Text.ParseBool("True", flag, at)` | P.InvalidBoolean at 0 |
| `Text.FromBool` | `Text.FromBool(FALSE)` | "false" |
| `Text.FromInt` | `Text.FromInt(-42)` | "-42" |
| `Text.FromIntBase` | `Text.FromIntBase(-42, 16)` | "-2a" |
| `Text.FromUInt` | `Text.FromUInt(word)` | "42" for unsigned 42 |
| `Text.FromUIntBase` | `Text.FromUIntBase(word, 16)` | "2a" for unsigned 42 |

**Validate a dynamic base first.** Both managed From…Base functions trap outside 2 through 36. For recoverable errors prefer the bounded writers below.

For arrays, use CHAR input through the first 0X or the array end, or BYTE input of exactly the given extent, including zeros. Use a field for a short read into larger scratch. Bad field bounds return P.InvalidRange before any base check. In these independent examples let chars and src hold the token indicated, with part covering its bytes. For flag bytes use a separate four-byte array `yes` holding ASCII true.

| Operation | Example | Result |
|---|---|---|
| `Text.Parse.Integer` | `P.Integer(chars, n, at)` | Decimal "42" yields 42 |
| `Text.Parse.IntegerBase` | `P.IntegerBase(chars, 16, n, at)` | Hex "2A" yields 42 |
| `Text.Parse.IntegerBytes` | `P.IntegerBytes(src, n, at)` | Parses both bytes of "42" |
| `Text.Parse.IntegerBytesPrefix` | `P.IntegerBytesPrefix(src, 1, n, at)` | "42" yields 4. Count outside 0 through LEN(src) gives P.InvalidDigit at 0 |
| `Text.Parse.IntegerField` | `P.IntegerField(src, part, n, at)` | Decimal field "42" yields 42 |
| `Text.Parse.IntegerBaseBytes` | `P.IntegerBaseBytes(src, 16, n, at)` | Whole array "2a" yields 42 |
| `Text.Parse.IntegerBaseField` | `P.IntegerBaseField(src, part, 16, n, at)` | Hex field "2a" yields 42 |
| `Text.Unsigned.ParseField` | `N.ParseField(src, part, 16, word, at)` | Hex field "2a" yields unsigned 42 |
| `Text.Parse.Boolean` | `P.Boolean(chars, flag, at)` | "true" followed by 0X yields TRUE |
| `Text.Parse.BooleanBytes` | `P.BooleanBytes(yes, flag, at)` | All four bytes must match |
| `Text.Parse.BooleanField` | `P.BooleanField(yes, part, flag, at)` | Set part.start to 0 and part.count to 4 |

Bounded writers start at index zero and return the payload length or −1 with the destination unchanged on short capacity or invalid arguments. CHAR destinations require an extra slot for 0X. BYTE writers omit the terminator. Consume only the returned prefix.

| Operation | Example | Result |
|---|---|---|
| `Text.Format.Integer` | `W.Integer(out, -42)` | 3 plus terminator. Allow W.IntegerMaxBytes + 1 CHAR slots |
| `Text.Format.IntegerBase` | `W.IntegerBase(out, -42, 16)` | "-2a". Allow W.IntegerBaseMaxBytes + 1 CHAR slots |
| `Text.Format.IntegerBaseBytes` | `W.IntegerBaseBytes(dst, 42, 2)` | 6 bytes for 101010, maximum 65 for signed input |
| `Text.Unsigned.FormatBytes` | `N.FormatBytes(dst, word, 16)` | Lowercase digits. Allow N.MaxBytes (64) bytes for any supported base |

## Decimal REAL values

Use an optional sign and decimal digits. A decimal point requires digits on both sides. An optional e or E exponent accepts a sign and requires digits. Parsing rounds to binary64 with ties to even. Underflow can yield signed zero. Syntax errors take precedence over overflow, which returns P.Overflow at the token origin. The same Text.Parse status and output rules apply. For nonfinite values use the bounded writers. **Text.FromReal traps on NaN or infinity.**

| Operation | Example | Result |
|---|---|---|
| `Text.ParseReal` | `Text.ParseReal("1.25e2", x, at)` | P.Ok with x = 125.0 |
| `Text.FromReal` | `Text.FromReal(1.25)` | "1.25". Shortest round-trip digits, preserving the sign of zero |
| `Text.Real.ParseField` | `R.ParseField(src, part, x, at)` | "42" yields 42.0 |
| `Text.Real.Start` | `R.Start(scan, 10)` | Reset caller-owned scanner with diagnostic origin 10 |
| `Text.Real.Feed` | `R.Feed(scan, 55)` | Supplies ASCII 7. FALSE latches a failure. Stop feeding and call Finish |
| `Text.Real.Finish` | `R.Finish(scan, x, at)` | After that one digit, P.Ok with x = 7.0 |
| `Text.Real.FormatBytes` | `R.FormatBytes(dst, 1.25)` | 4 bytes. R.MaxBytes (24) suffices for any finite value |
| `Text.Real.FixedBytes` | `R.FixedBytes(dst, 1.25, 1)` | "1.2" with ties to even. Allow R.FixedMaxBytes (329) for 0 through R.MaxPlaces (18) places |

The scanner keeps bounded state without retaining input buffers. Feed one integer character code per unit. Negative origins, unrepresentable positions or exceeding R.MaxUnits yield P.InvalidRange. Restart before the next token. Both byte writers return −1 without changes on failure.

## Legacy CHAR arrays

Use these operations on 0X-terminated or full CHAR arrays. Lengths and positions count CHAR elements. Output writers follow the bounded CHAR convention above. For the examples below, chars holds " Ab " and suffix holds "b", each terminated by 0X.

| Operation | Example | Result |
|---|---|---|
| `Text.ASCII.IsAlpha` | `A.IsAlpha(41X)` | TRUE for A through Z and a through z |
| `Text.ASCII.IsDigit` | `A.IsDigit(30X)` | TRUE for ASCII digits |
| `Text.ASCII.IsSpace` | `A.IsSpace(09X)` | TRUE for tab and the other ASCII whitespace codes |
| `Text.ASCII.Lower` | `A.Lower(chars, out)` | " ab ". Non-ASCII characters stay unchanged |
| `Text.ASCII.Upper` | `A.Upper(chars, out)` | " AB " |
| `Text.Strings.Length` | `S.Length(chars)` | 4 |
| `Text.Strings.CharAt` | `S.CharAt(chars, 1, ch)` | A. FALSE outside the live characters |
| `Text.Strings.Substr` | `S.Substr(chars, 1, 2, out)` | "Ab". Invalid interval returns −1 |
| `Text.Strings.Trim` | `S.Trim(chars, out)` | "Ab". Removes ASCII whitespace at both ends |
| `Text.Strings.TrimLeft` | `S.TrimLeft(chars, out)` | "Ab " |
| `Text.Strings.TrimRight` | `S.TrimRight(chars, out)` | " Ab" |
| `Text.Strings.Concat` | `S.Concat(chars, suffix, out)` | " Ab b" |
| `Text.Strings.Find` | `S.Find(chars, suffix)` | 2. Empty needle gives 0, miss gives −1 |
| `Text.Strings.StartsWith` | `S.StartsWith(chars, suffix)` | FALSE, leading space counts |
| `Text.Strings.EndsWith` | `S.EndsWith(chars, suffix)` | FALSE, trailing space counts |

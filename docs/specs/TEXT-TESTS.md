# Text · STRING acceptance cases

17 December 2026 · [API candidate](TEXT.md)

Native checks cover T01–T34, including T30a. Run
`bosun utf8` at the repository root (arguments as in the [README](../../README.md#running-the-tests)). CoreText.ob and ScanText.ob exercise managed operations.
The runner checks Trim argument types and scanner privacy in disposable clients.
T33 and T34 also used one-off instrumentation described below. ConvertText.ob covers
T25–T28, including 8,192 leading zeros and the first error beyond them.
It also compares status, output and position with the full byte-field
parsers for 600 decimal tokens and 512 Boolean tokens. The decimal matrix
covers three sign choices, 0–24 leading zeros and eight suffixes. Boolean
probes vary one scalar across all 128 ASCII values at four positions.

Use independent importing clients. Use plain and explicit utf8
literals, runtime-decoded objects and returned values. Initialize output strings to "keep", numbers
to 42, flags to TRUE, characters to U+0058 and diagnostic positions to 77. Check preserved outputs after
every failure. P denotes Text.Parse and U denotes Text.UTF8. Escape notation follows the language
draft. Hex pairs in byte fixtures are exact octets.

## Values and coordinates

| ID | Probe | Expected |
|---|---|---|
| T01 | Compare plain "café", explicit utf8 and decoded 63 61 66 C3 A9 across modules | Equal in all directions, Compare returns 0. |
| T02 | Length, UTF8Length and CharAt on "Aé🙂Z" | 4 scalars, 8 bytes, indices 0 through 3 return A, é, 🙂 and Z. Indices -1 and 4 fail. |
| T03 | Substr on "Aé🙂Z" with (1,2), (4,0), (0,4) | TRUE with "é🙂", empty and original content respectively. |
| T04 | Substr on "abc" with (-1,0), (0,-1), (4,0), (2,2), (1,maximum INTEGER) | FALSE each time without overflow or mutation. |
| T05 | Empty input | IsEmpty and IsBlank true, lengths zero, CharAt at 0 fails, Substr (0,0) succeeds. |
| T06 | "a\0b" | Length 3, CharAt at 1 succeeds with 0X, Find b returns 2, Encode yields 61 00 62. |
| T07 | U+00E9 versus U+0065 U+0301 | Unequal, lengths 1 and 2. Substr (1,1) on the second yields the combining mark. |
| T08 | Compare "a" with "aa", then reverse, then compare U+10000 with U+E000 | -1, 1, 1 by scalar order. |

## Search and transforms

| ID | Probe | Expected |
|---|---|---|
| T09 | Search "é🙂é🙂" for "🙂" | Find gives 1, FindFrom at 2 and LastIndex give 3, Count gives 2. StartsWith é and EndsWith 🙂 succeed. |
| T10 | Search "aaa" for "aa", then "z" | LastIndex 1 and Count 1 for aa. Missing z gives -1 from all searches, Contains false and Count 0. |
| T11 | Empty pattern on "abc" | Find 0, LastIndex 3, FindFrom at 3 gives 3, at -1 and 4 gives -1. Contains, StartsWith and EndsWith true. Count 0. |
| T12 | Trim, TrimLeft and TrimRight on "  a b  " | "a b", "a b  " and "  a b". Original remains unchanged. |
| T13 | IsBlank and Trim with each U+0009…U+000D, U+0020, then U+00A0 and U+0000 | First six are blank and trim to empty. Last two are nonblank and survive. |
| T14 | LowerASCII and UpperASCII on "AzÉß9" | "azÉß9" and "AZÉß9". EqualFoldASCII accepts Help/help and rejects É/é. |
| T15 | Concat "é\0" and "🙂", then empty on each side | Exact three scalars survive both identity operations. |
| T16 | Replace "aaa" with old "aa" and replacement "aaaa" | TRUE with "aaaaa". No overlap or recursive replacement. |
| T17 | Replace in "a=b" with old "=" then "z" then empty, using empty replacement | TRUE with "ab", TRUE with "a=b", FALSE preserving result. |

## Fields and retention

| ID | Probe | Expected |
|---|---|---|
| T18 | Cut "token=a=b", "=b", "a=" and "=" at "=" | TRUE with ("token","a=b"), ("","b"), ("a","") and ("",""). |
| T19 | Cut "abc" at "=" and at empty | FALSE twice. Both distinct outputs preserve their own sentinels. |
| T20 | Fields on "a,,b," with comma, then on empty input | Four fields including both empty fields, then one empty field after restart. Extra NextField calls preserve item. |
| T21 | Fields on "é::🙂::::" with "::" and on "aaa" with "aa" | ["é","🙂","",""] and ["","a"]. |
| T22 | Consume a from "a,b,c", copy scanner, overwrite source and separator, try restart with empty separator | Restart fails. Both cursors independently yield b then c. Resetting one leaves the other usable. |
| T23 | New scanner, active scanner reset twice, then valid restart during a scan | NextField fails on new and reset states. Restart discards the old remainder. Previously returned items survive. |
| T24 | Decode "token=a=b" from scratch, save trimmed right field, refill same array with "x=y" using live count 3, overwrite all temporary strings | Second field is "y" without stale tail. First saved field remains "a=b" after producer returns. |

## Conversion and boundaries

| ID | Probe | Expected |
|---|---|---|
| T25 | ParseInt after cutting "port=", "port= 90x0" and "port=0042" and trimming each value | P.MissingDigits at 0, P.InvalidDigit at 2, P.Ok with 42 at -1. FromInt renders "42". |
| T26 | Round-trip minimum and maximum signed 64-bit INTEGER and zero through FromInt and ParseInt | Exact canonical decimal text and original values. "9223372036854775808" gives P.Overflow at 18. |
| T27 | ParseInt on " 1", "1\0" and "12🙂" | P.InvalidDigit at 0, 1 and 2. No trimming, truncation or partial success. |
| T28 | FromBool and ParseBool on both flags, then parse "True" and "fals" | Round-trip lowercase true and false with P.Ok at -1. P.InvalidBoolean at 0 and 4 respectively. |
| T29 | Decode then Encode empty bytes, EF BB BF 00 and F0 9F 99 82 | U.Ok at -1. Each payload round-trips byte for byte. |
| T30 | Decode 41 C0 80, ED A0 80, F4 90 80 80 and 41 E2 82 | U.Malformed at 1, 0 and 0 respectively, then U.NeedMore at 1. Preserve text. |
| T30a | Encode 64 repetitions of A, é, €, 🙂, NUL, e and U+0301. Append 41 E2 82 and Decode, then retry the original bytes. | 896 bytes. NeedMore at 897 preserves the output. Retry returns Ok at -1 and the original scalars survive release of the input. |
| T30b | Encode and Decode every width, NUL and a mixture at up to 1100 scalars. Move one NUL and one four-byte scalar through 300 scalars. Cut and damage every byte of 200 four-byte scalars. (Blocks.ob) | Scalars, bytes and lengths match a model built without Encode or Decode. Faults report the lead byte and preserve the output. |
| T30c | Take every slice from scalars 0, 1 and 2 of 600 scalars of each width, of NUL and of a mixture, and slices across the block edges. Move one NUL through a slice of 298. Fold the ASCII case of every slice. Ask for seven invalid ranges. (Blocks.ob) | Scalars and lengths match the same model. Each invalid range gives FALSE and preserves the output. |
| T31 | DecodeField on FF 41 E2 82 AC FF with (1,3), (1,4), (2,4), (5,2) | U.NeedMore at 2, U.Ok with "A€" at -1, U.Malformed at 5, U.InvalidRange at -1 preserving the previous STRING. |

## Release checks

| ID | Probe | Expected |
|---|---|---|
| T32 | Import Text beside Text.Parse, Text.UTF8 and Text.Strings. Try passing an arbitrary record or mutable BYTE array to Trim. | Valid imports resolve independently. Invalid inputs fail type checking. |
| T33 | Scan 1,000, 10,000 and 100,000 repetitions of "🙂," with a trailing separator | Exactly N+1 fields. Instrument traversal to verify linear work without repeated prefix scans. Record allocation and retention separately. |
| T34 | Hold one returned field after exhausting or resetting a scanner, overwrite the final holder later | Field remains valid. Scanner relinquishes its holdings. Check lifetime using runtime instrumentation without requiring immediate physical memory return. |

### Native observations · 17 December 2026

Compiler SHA-256 `5a11ec403bffe0393c8cbf1fddd6aca9f971a29df40df2a446b9e9a01918f51d`.
The ordinary multi-module client passed. For T33, a temporary build counted
MatchAt calls and single-scalar Extract constructions during ManyFields only.
Each candidate here compares one scalar. Counts exclude input construction.

| Pairs | Fields | Candidate checks | Nonempty field constructions |
|---:|---:|---:|---:|
| 1,000 | 1,001 | 2,000 | 1,000 |
| 10,000 | 10,001 | 20,000 | 10,000 |
| 100,000 | 100,001 | 200,000 | 100,000 |

Construction counts describe managed results, not physical heap allocations.
For T34, a separate native client scanned "one|two". GDB counted nonempty
managed holdings at runtime calls, accounting for consumed operands.
After returning "one" there were three holdings. Reset left one, and clearing
the saved field left zero. A second scan held both fields after exhaustion
with two holdings total. Clearing them left zero. No instrumentation ships in Text.

Also run the literal cases, [conversion boundaries](CONVERSIONS-TESTS.md)
and [UTF-8 failures](UTF8-TESTS.md) where their input and result types apply. Record the definition
revision, compiler revision and actual execution stage. Model checks alone cannot establish runtime safety.

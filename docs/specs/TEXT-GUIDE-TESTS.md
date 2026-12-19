# Text API selection · acceptance cases

17 December 2026 · [Caller guide](TEXT-GUIDE.md) · Design only

Run as independent importing clients. Distinguish source-compatible checks, candidate calls and
documentation checks. Use an unrelated sentinel in every writable output. Never rely on one
formatter to generate the expected answer for another.

| ID | Client | Expected observation |
|---|---|---|
| S01 | Existing source inventory | Preserve all 29 procedure names and signatures in the seven 0.1.0 modules. Text.Strings still has ten, IO.Fmt four and Text.Format one. |
| S02 | Import only Text for the everyday example | Trim returns café. Concat produces Hello, café. Suffix check accepts main.ob. No CHAR buffer or explicit allocator. |
| S03 | Parse "port= 0042", "port=", "port= 90x0" and "port" as in the guide | Display 42, report MissingDigits at 0, report InvalidDigit at 2, then report missing separator. Failed parses preserve the previous value. |
| S04 | Parse the original bytes for "port= 90x0" with field (6,4) | Report InvalidDigit at absolute byte 8. Compare scalar 2 in S03. |
| S05 | Format -42 into three BYTEs or four CHARs | IO.Fmt.Decimal gives 2D 34 32. Text.Format.Integer gives the same characters followed by 0X. Both return 3. |
| S06 | Repeat S05 with each destination one unit short | Both return -1 and preserve every destination element. No follow-up parse after failure. |
| S07 | Format 123456 then 42 in the same six-byte buffer | Count 2. IntegerBytesPrefix yields 42. IntegerBytes on the whole storage reads 423456. |
| S08 | Run IntegerBytes on an exact array for 42 after removing the proposed formatter alias | Parser remains available. The byte output example imports IO.Fmt alone for formatting. |
| S09 | STRING containing a, U+0000 and b versus a CHAR array with the same three units | Text.Length is 3. Text.Strings.Length is 1. Neither example relies on implicit conversion. |
| S10 | Canonical decimal for minimum INTEGER, -1, 0, 1 and maximum INTEGER across supported representations | Compare with known vectors and independent expected text. Explicit base 10 must agree when available. |
| S11 | Parse false and malformed False as STRING | FALSE is a successful value for the first. Second returns Text.Parse.InvalidBoolean at 0 and preserves the old flag. |
| S12 | Append -42 with two bytes remaining in a builder | Reject atomically. No partial sign. Earlier text and saved snapshots survive. |
| S13 | Build the ordinary STRING and fixed-buffer examples without Text.Fmt, its tag or the extra CHAR scanner | No dependency on deferred APIs, host output, locale or a formatter plugin in the conversion operations. Application Show and Compile are test stubs. |
| S14 | If layout is admitted, import Wire := IO.Fmt and Layout := Text.Fmt together | Both names resolve independently. Right-padding or sign-aware layout never changes the canonical byte formatter. |

For S01 compare exported declarations with the original checkout at
`cbe86100f61e0d52d26482aaa29c118eec41e8e3`. For new calls record the strongest compiler stage
actually reached. Keep the [bounded conversion tests](CONVERSIONS-TESTS.md), [STRING cases](TEXT-TESTS.md)
and [deferred layout vectors](TEXT-FMT-TESTS.md) separate from the first release requirements.

### Design check · 17 December 2026

All 29 exported source declarations matched the baseline revision. The ten existing Text.Strings
names match the retained list. The conversion signatures include one IntegerBytes parser and no
same-named formatter. The guide's decimal byte example and diagnostic positions were checked with
independent reference values. These are source and documentation checks only.

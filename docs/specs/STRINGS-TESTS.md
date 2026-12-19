# Text.Strings acceptance tests

The existing ten calls retain their compatibility checks. Cases using additional procedures are deferred under the [selection guide](TEXT-GUIDE.md).

[Public API candidate](STRINGS.md) · Proposed client checks, awaiting implementation and native execution.

Inputs denote individual CHAR elements. Quotes are test notation. Use explicit arrays with and without a
trailing 0X. Escapes denote one element each. Start integer outputs at 77, character outputs at Z and
Part outputs at (77,88) and (99,66). Test both the status and the complete output. Check all guards.
Use MIN and MAX for the signed 64-bit INTEGER bounds. No invalid coordinate may trigger overflow.

## Q · Exact comparison and search

For each row call Length(a), Compare(a,b), Find(a,b), LastIndex(a,b) and Count(a,b).
The last three columns are Contains, StartsWith and EndsWith respectively. T and F mean TRUE and FALSE.
Also require Equal exactly when Compare is zero and FindFrom at 0 equal to Find.

| ID | a | b | Length | Compare | Find | LastIndex | Count | In | Starts | Ends |
|---|---|---|---|---|---|---|---|---|---|---|
| Q01 | "" | "" | 0 | 0 | 0 | 0 | 0 | T | T | T |
| Q02 | "" | "x" | 0 | -1 | -1 | -1 | 0 | F | F | F |
| Q03 | "abc" | "" | 3 | 1 | 0 | 3 | 0 | T | T | T |
| Q04 | "abc" | "abc" | 3 | 0 | 0 | 0 | 1 | T | T | T |
| Q05 | "abc" | "abcd" | 3 | -1 | -1 | -1 | 0 | F | F | F |
| Q06 | "abc" | "ab" | 3 | 1 | 0 | 0 | 1 | T | T | F |
| Q07 | "abc" | "bc" | 3 | -1 | 1 | 1 | 1 | T | F | T |
| Q08 | "abc" | "b" | 3 | -1 | 1 | 1 | 1 | T | F | F |
| Q09 | "aaaa" | "aa" | 4 | 1 | 0 | 2 | 2 | T | T | T |
| Q10 | "ababa" | "aba" | 5 | 1 | 0 | 2 | 1 | T | T | T |
| Q11 | "ABC" | "abc" | 3 | -1 | -1 | -1 | 0 | F | F | F |
| Q12 | "z" | "aa" | 1 | 1 | -1 | -1 | 0 | F | F | F |

- Q13 · FindFrom on ababa for aba at 1 and 2 yields 2. At 3, 5, 6, -1, MIN and MAX it yields -1.
  Empty needle at 5 yields 5, at 6 yields -1.
- Q14 · On A, 0X, B require Length 1, CharAt(0) = A, no match for B. At -1, 1, 2 and MAX CharAt fails and preserves Z.
- Q15 · Empty input is empty and blank. Each of 09X through 0DX and 20X alone is blank but nonempty.
  08X, 0EX, a letter and nonbreaking space (if representable) each make IsBlank FALSE.
- Q16 · EqualFoldASCII accepts HeLp versus help. Reject HELP! versus help, bracket versus brace and É versus é when representable.
  Identical non-ASCII elements compare equal. No normalization.
- Q17 · If CHAR can represent é, use four elements c, a, f, é. Length is 4 and CharAt(3) yields é.
  Separately, UTF-8 bytes 63 61 66 C3 A9 have byte length 5. Never derive CHAR positions from that byte length.

## D · Destination contracts

For each successful row require the expected text followed by exactly one written 0X. Return its length
excluding the terminator. Repeat with capacity length + 1, then length + 3 with sentinel tail. Repeat one
CHAR short and require -1 with the entire destination unchanged. If zero-capacity arrays are unavailable,
mark those specific cases pending. Inputs and output are separate arrays.

| ID | Operation | Arguments | Expected |
|---|---|---|---|
| D01 | Substr | "abc", 1, 2 | "bc" |
| D02 | Substr | "abc", 3, 0 | "" |
| D03 | Trim | "\t a b \r\n" | "a b" |
| D04 | TrimLeft | "\t a b \r\n" | "a b \r\n" |
| D05 | TrimRight | "\t a b \r\n" | "\t a b" |
| D06 | Trim | " \t\n" | "" |
| D07 | Concat | "a", "bc" | "abc" |
| D08 | Concat | "", "" | "" |
| D09 | Replace | "aaaaa", "aa", "b" | "bba" |
| D10 | Replace | "a-b-c", "-", "" | "abc" |
| D11 | Replace | "aba", "a", "aa" | "aabaa" |
| D12 | Replace | "abc", "x", "z" | "abc" |
| D13 | Replace | "", "x", "z" | "" |

- D14 · On abc try Substr with (4,0), (-1,1), (0,-1), (2,2), (1,MAX) and (MIN,0). Expect -1 and no changes.
- D15 · Replace with empty old returns -1 unchanged, including when the source is empty.
- D16 · For input a, 0X, b replace b with x. Expect only a followed by 0X. Preserve all remaining guards.
- D17 · Subject to compiler alias checks, repeat Trim and Substr in place and Concat with destination equal
  to left, right or both. Compare to independent input copies. No alias promise for Replace.

## F · Field boundaries

Run Fields and collect NextField outputs until FALSE. Compare exact (start,count) sequences.
Cut returns TRUE and the listed pair of ranges on the first separator only. A dash means FALSE with unchanged outputs.

| ID | Input | Separator | NextField sequence | Cut |
|---|---|---|---|---|
| F01 | "" | "," | (0,0) | — |
| F02 | "abc" | "," | (0,3) | — |
| F03 | "," | "," | (0,0) (1,0) | (0,0) (1,0) |
| F04 | "a,,b," | "," | (0,1) (2,0) (3,1) (5,0) | (0,1) (2,3) |
| F05 | "::a::" | "::" | (0,0) (2,1) (5,0) | (0,0) (2,3) |
| F06 | "aaa" | "aa" | (0,0) (2,1) | (0,0) (2,1) |
| F07 | "token=a=b" | "=" | (0,5) (6,1) (8,1) | (0,5) (6,3) |
| F08 | "port=" | "=" | (0,4) (5,0) | (0,4) (5,0) |

- F09 · After each terminal FALSE call twice more. Both return FALSE and preserve the last field. Reinitialize and repeat.
- F10 · With a,b and an empty separator, Cut and NextField fail unchanged. Retry NextField with comma and obtain (0,1).
- F11 · For port=9000 require EqualPart on (0,4) and port, then copy (5,4) with Substr and parse 9000.
  A five-CHAR output fits. A four-CHAR output fails unchanged. Do not parse the stale destination after failure.
- F12 · EqualPart on a, 0X, b accepts (1,0) versus empty but rejects (1,1), (2,1), (-1,0), (0,MAX) and (MIN,0).
- F13 · Initialize the scanner with abcdef. Pass an array of extent 2 to NextField. Require FALSE without progress.
  Restore the original input and require (0,6). After refilling the original with x, 0X, stale tail, restart with Fields and require only (0,1).
- F14 · Scan 10,000 repetitions of x followed by comma. Expect 10,001 fields, last (20000,0).
  Measure character inspections or profile at doubled input sizes to catch a length scan per field.
- F15 · Name main.test.ob passes the file example with dot at 9. Reject .test.ob and main.OB under exact matching.

## Literal extensions

Apply the STRING object clarification. Keep draft-only NUL and conversion behavior in L05 provisional.

| ID | Probe | Expected |
|---|---|---|
| L01 | `"hello world"`, `"hello world"::utf8` | Equivalent STRING objects. No representation assertion. |
| L02 | `"é"`, `"é"::utf8` | Equivalent STRING objects. Explicit UTF-8 encoding yields C3 A9. No object-length assertion. |
| L03 | `""`, `""::utf8`, `""::cstr` | First two are empty STRINGs. The distinct CSTRING has a physical zero terminator. |
| L04 | `"::"`, `"::"::utf8` | Both contain exactly two colon runes. |
| L05 | Interior NUL | Allowed in STRING. Assignment to a CHAR array traps. A cstr literal with interior NUL is rejected at compile time. |
| L06 | Once registered, `"é"::bytes` and `"é"::chars` | Two UTF-8 bytes and one CHAR respectively. Neither array includes a terminator. |

## Future integration gate

Run literal and explicit-array clients side by side after text support lands. Record terminator, encoding
and LEN behavior. Then repeat on subranges with nonzero backing offsets and guards on both sides.
Verify indices relative to the supplied argument. Keep embedded NUL value tests separate from terminated
arrays. Record the compiler revision, test level and deferred cases. No native pass is claimed here.

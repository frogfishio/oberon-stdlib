# Text.UTF8 acceptance tests

[UTF-8 API](UTF8.md) · The independent client is in tests/utf8.
Run `bosun utf8` (`tests/utf8/check.capt`) for fixture, model and import checks. Run Main.main separately for native evidence.
The stream tests exercise retry and EOF classification. Reporting truncation once belongs to the reader.
Bytes and scalar values in the tables are hexadecimal. Positions and counts are decimal.
Use 77 as the initial scalar and diagnostic sentinel, and verify the complete array after every call.
Use explicit byte arrays so these tests do not depend on compiler string encoding.

## A · Single scalar boundaries

For every row require Valid TRUE, Count 1, Validate Ok with errorAt -1 and Next Ok with the listed scalar.
The resulting range is (width, 0). A second Next returns Done and preserves its outputs.
Width must equal the number of listed bytes. Encode at position 1 between AA guards must write the
exact listed bytes and advance to 1 + width. Repeat with exactly enough space, then one byte short.
The short case returns NoSpace with unchanged position and contents.

| ID | Bytes | Scalar |
|---|---|---|
| A01 | 00 | 0000 |
| A02 | 7F | 007F |
| A03 | C2 80 | 0080 |
| A04 | C3 A9 | 00E9 |
| A05 | DF BF | 07FF |
| A06 | E0 A0 80 | 0800 |
| A07 | E2 82 AC | 20AC |
| A08 | ED 9F BF | D7FF |
| A09 | EE 80 80 | E000 |
| A10 | EF BB BF | FEFF |
| A11 | EF BF BD | FFFD |
| A12 | EF BF BF | FFFF |
| A13 | F0 90 80 80 | 10000 |
| A14 | F0 9F 98 80 | 1F600 |
| A15 | F4 8F BF BF | 10FFFF |

For every nonempty proper prefix of each row, give Next and Validate only that many live bytes while
leaving the correct suffix in the array. Require NeedMore, scalar and range untouched, errorAt 0.
Extend the range and retry successfully. For exact-length truncated arrays require Valid FALSE and Count -1.

## B · Reject bad prefixes as soon as the error is known

Each row is an entire input. Valid must be FALSE and Count -1. Next and Validate must report
the listed status. Next preserves both outputs. Validate reports errorAt 0. Also place each case at
offset 3 after valid bytes 41 00 42 and append guard 80 outside the live range. Validate the entire
live range and then just the bad field. Both must report offset 3. Next over the entire live range
must produce three good scalars before the failure.

| ID | Bytes | Status |
|---|---|---|
| B01 | 80 | Malformed |
| B02 | BF | Malformed |
| B03 | C0 80 | Malformed |
| B04 | C1 BF | Malformed |
| B05 | C2 41 | Malformed |
| B06 | E0 9F | Malformed |
| B07 | ED A0 | Malformed |
| B08 | ED BF BF | Malformed |
| B09 | E2 82 41 | Malformed |
| B10 | F0 8F | Malformed |
| B11 | F4 90 | Malformed |
| B12 | F5 80 80 80 | Malformed |
| B13 | FF | Malformed |
| B14 | F0 9F 41 | Malformed |
| B15 | F0 9F 98 41 | Malformed |
| B16 | C2 | NeedMore |
| B17 | E0 A0 | NeedMore |
| B18 | F4 8F BF | NeedMore |
| B19 | F0 9F | NeedMore |
| B20 | F0 9F 98 | NeedMore |

## C · Composition, ownership and recovery

| ID | Setup | Expected |
|---|---|---|
| C01 | Empty input and an empty range at array end | Valid TRUE, Count 0, Validate Ok at -1, Next Done preserving both outputs. Defer whole-empty calls if empty arguments are unavailable. |
| C02 | 41 00 C3 A9 E2 82 AC F0 9F 98 80 | Count 5. Next positions 1, 2, 4, 7, 11. Repeated Encode at a shared cursor reconstructs all 11 bytes. |
| C03 | 65 CC 81 versus C3 A9 | Both valid. Counts 2 and 1 respectively. |
| C04 | FF 41 C3 A9 FF with range (1,3) | Validate Ok. Next yields 0041 then 00E9 and ends at (4,0). Neither guard is inspected. |
| C05 | Six-byte scratch, invalid ranges (-1,1), (0,-1), (7,0), (6,1), (1,MAX), (MAX,1), (MIN,0) | Both return InvalidRange without trapping. Next preserves scalar and range. Validate sets errorAt to -1 and preserves the input range. |
| C06 | Width and Encode on -1, D800, DFFF, 110000, MIN and MAX with valid position | Width -1, Encode InvalidScalar. Preserve position and bytes even at end of buffer. |
| C07 | Four-byte destination, pos -1, 5, MIN or MAX, scalar D800 | InvalidRange takes precedence. No mutation. |
| C08 | Four-byte destination at pos 4, scalar 0000 | NoSpace. No mutation. |
| C09 | Stream base 100, bytes 41 F0 9F, then 98 80 42 | Consume A. NeedMore at absolute 101. Compact F0 9F, set base 101 and append the next three bytes. Decode 1F600 then 0042, ending at absolute 106. |
| C10 | Same first read as C09, then 41 | Malformed at absolute 101 even though the offending continuation is at 103. |
| C11 | Same first read as C09, then EOF | Report truncated sequence at 101 exactly once. The library still returns NeedMore on the unchanged prefix. |
| C12 | Previous input E2 82 AC, new read supplies only E2 | Prefix of length one gives NeedMore. No completion from stale bytes. |

MAX and MIN denote the signed 64-bit INTEGER extremes. Stream offsets above refer to the original input.
Drive C02 at every split point including both ends and one byte per read. Compare to the listed scalar
sequence. A successful retry emits each scalar once. On a complete read never call Valid before Count
or Next merely to make traversal safe. Each procedure checks its own input.

## Release checks

Exercise all 256 lead bytes as one-byte inputs. Expect 128 Ok, 51 NeedMore and 77 Malformed.
Check all second bytes after E0, ED, F0 and F4 against the grammar. For every legal scalar,
round-trip through Encode and Next and verify Width. Keep independently authored A and B vectors
as the interoperability check. Record the compiler revision and distinguish specification checks
from front-end, native and allocation evidence.

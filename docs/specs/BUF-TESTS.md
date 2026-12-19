# Buf acceptance tests

[Buf API](BUF.md) · Expected results for the public contract. Use an independent public client.
Hex pairs denote bytes. Offsets, lengths and counts are decimal. A pair (start,count) describes a
Bytes.Range in the supplied source. MIN and MAX are signed 64-bit INTEGER extremes.
Each table row starts fresh. Check the return value, used, every initialized destination byte
and unchanged source arrays independently. Never inspect an uninitialized tail.

## A · Appending to an existing prefix

The destination initially contains 11 22 A2 A3 A4 A5 with used = 2. Source S contains FE 00 80 FF FD.
For Append use the exact bytes shown. For AppendRange use the given S interval. AppendByte takes one byte.
A dash in the result column means the entire original destination remains unchanged.

| ID | Operation | Argument | Status | Final used | Final destination |
|---|---|---|---|---:|---|
| A01 | AppendByte | 00 | TRUE | 3 | 11 22 00 A3 A4 A5 |
| A02 | AppendByte | FF | TRUE | 3 | 11 22 FF A3 A4 A5 |
| A03 | Append | 00 80 FF | TRUE | 5 | 11 22 00 80 FF A5 |
| A04 | Append | 01 02 03 04 | TRUE | 6 | 11 22 01 02 03 04 |
| A05 | Append | 01 02 03 04 05 | FALSE | 2 | — |
| A06 | AppendRange | (1,3) | TRUE | 5 | 11 22 00 80 FF A5 |
| A07 | AppendRange | (5,0) | TRUE | 2 | — |
| A08 | AppendRange | (0,5) | FALSE | 2 | — |
| A09 | AppendRange | (4,2) | FALSE | 2 | — |
| A10 | AppendRange | (6,0) | FALSE | 2 | — |
| A11 | AppendRange | (1,4) | TRUE | 6 | 11 22 00 80 FF FD |
| A12 | AppendRange | (4,1) | TRUE | 3 | 11 22 FD A3 A4 A5 |

## P · Two pieces, one commit

Use the same initial destination and S. AppendPair consumes the exact two sequences shown.
AppendParts uses two intervals of S. Repeat the interval rows with two distinct copies of S.
When physical zero-length arrays are unavailable, keep the empty AppendPair cases pending and
exercise empty intervals through AppendParts.

| ID | Operation | First | Second | Status | Final used | Final destination |
|---|---|---|---|---|---:|---|
| P01 | AppendPair | 00 02 | 41 42 | TRUE | 6 | 11 22 00 02 41 42 |
| P02 | AppendPair | 00 03 | 41 42 43 | FALSE | 2 | — |
| P03 | AppendPair | 01 02 03 04 05 | 06 | FALSE | 2 | — |
| P04 | AppendPair | empty | AB | TRUE | 3 | 11 22 AB A3 A4 A5 |
| P05 | AppendPair | AB | empty | TRUE | 3 | 11 22 AB A3 A4 A5 |
| P06 | AppendParts | (2,2) | (1,2) | TRUE | 6 | 11 22 80 FF 00 80 |
| P07 | AppendParts | (0,2) | (4,2) | FALSE | 2 | — |
| P08 | AppendParts | (5,0) | (6,0) | FALSE | 2 | — |
| P09 | AppendParts | (2,2) | (1,3) | FALSE | 2 | — |
| P10 | AppendParts | (5,0) | (0,0) | TRUE | 2 | — |
| P11 | AppendParts | (1,1) | (3,1) | TRUE | 4 | 11 22 00 FF A4 A5 |
| P12 | AppendParts | (6,0) | (5,0) | FALSE | 2 | — |

## L · Length, truncation and snapshot

Begin with source 11 22 33 44 EE FF and used = 4. Each CopyOut destination starts filled with CC.
For Truncate assert that all six source bytes remain physically unchanged, even when used shrinks.

| ID | Call | Result | Expected observation |
|---|---|---|---|
| L01 | Available | 2 | At used 0 return 6. At used 6 return 0. |
| L02 | Truncate to 4 | TRUE | used 4, no change |
| L03 | Truncate to 2 | TRUE | used 2, Available 4 |
| L04 | Truncate to 0 | TRUE | used 0, Available 6 |
| L05 | Truncate to 5 | FALSE | used 4 even though capacity is 6 |
| L06 | Truncate to -1, MIN or MAX | FALSE | used 4 |
| L07 | CopyOut capacity 6 | 4 | 11 22 33 44 CC CC |
| L08 | CopyOut capacity 4 | 4 | 11 22 33 44 |
| L09 | CopyOut capacity 3 | -1 | CC CC CC |
| L10 | CopyOut with used 0, capacity 2 | 0 | CC CC |

## R · Invalid state and arithmetic

- R01 · For capacity 6 use invalid lengths -1, 7, MIN and MAX in every procedure. Require -1 for
  Available and CopyOut and FALSE for every mutator. Preserve even the invalid length and all bytes.
  Include zero-length operations. No trap or attempt to subtract an invalid length.
- R02 · For S use (-1,0), (0,-1), (6,0), (5,1), (MAX,1), (1,MAX), (MIN,0) and (0,MIN).
  Try AppendRange and each AppendParts position with the other interval valid at (0,1).
  Require FALSE and unchanged state. Repeat with both intervals invalid.
- R03 · At used 6, AppendByte fails and an empty AppendRange at (5,0) succeeds. Two empty valid
  intervals also succeed. Check the same behavior at physical capacity zero when supported.
- R04 · Start with a fresh zero-initialized destination and used 0. Repeat with a poisoned tail.
  Available must work. Append one byte and copy out just that byte into a fresh array.
  Observe only written elements. Repeat with an initialized source interval surrounded by unwritten
  elements. Record any compiler restrictions separately from content failures.
- R05 · For capacities 0 through 8 and each legal used, enumerate first and second lengths 0 through 9
  using distinct fully initialized ten-byte sources. Expect success exactly when the combined length
  fits. On failure assert complete physical identity, including the unused tail. On success compare
  with independent expected bytes and verify both guards. Place guards in a surrounding fixture where supported.

## I · Client acceptance sequences

**I01 · Multiple appends and retry.** Begin with five CC bytes and used 0. Append 0B 16 then 21.
Attempt 2C 37 42. Require FALSE and 0B 16 21 CC CC with used 3. Retry with 2C 37. Require TRUE,
used 5 and Available 0. CopyOut to six CC bytes yields 0B 16 21 2C 37 CC and count 5.

**I02 · No partial frame.** Begin with seven CC bytes. Use Binary.WriteU16BE on a separate two-byte
header, then AppendPair for payload 41. Expect 00 01 41 CC CC CC CC, used 3. Attempt the next frame
with payload 42 43 44. The header fits but the full frame does not. Require FALSE and identical bytes,
including both potential header positions. Retry with payload 42 43. Expect 00 01 41 00 02 42 43.
Decode both frames independently, then require no remaining bytes. A length 65536 must fail at the
codec's U16 check before Buf runs.

**I03 · Reused formatter scratch.** Format 123456 and then 42 into the same byte array.
AppendParts with label 70 6F 72 74 3D and the new two-byte digit range. Expect exactly
70 6F 72 74 3D 34 32. A six-byte destination must retain every sentinel. Mutate both sources
after success and verify that the assembled packet still contains the original seven bytes.

**I04 · Truncate and reuse.** From L03 append 99 and require 11 22 99 44 EE FF with used 3.
CopyOut exposes only 11 22 99. Clear by setting used to zero. The next append replaces byte zero.
The previous snapshot remains unchanged. Neither operation promises secure erasure.

**I05 · Shared write position.** Start at zero with six CC bytes. AppendByte AA, write U16BE 513,
then UTF8.Encode U+20AC using the same used variable. Expect AA 02 01 E2 82 AC and used 6.
Repeat with capacity 5. UTF8.NoSpace preserves the earlier fields and used 3. Separate calls commit
independently. A Buf.AppendPair failure must still preserve both intervals.

**I06 · Partial sink.** Begin with 41 42 43 44 CC, used 4. After two accepted bytes, move the last
two live bytes to offset zero and set used to 2. Append 45. CopyOut must yield 43 44 45.
After a zero-byte transfer leave pending data unchanged. Reject an accepted count greater than used.

**I07 · Future subranges.** Pass a writable four-byte subrange inside AA CC CC CC CC BB.
Append four bytes, then reject a fifth. Both guards survive. Confirm capacity 4, index origin zero
and unchanged outer guards after forwarding. Compare AppendParts against AppendPair supplied with
equivalent read-only subranges. Use distinct backing storage for output.

**I08 · Literal forms.** Append the explicit bytes 70 69 6E 67 then LF. Expect 70 69 6E 67 0A.
When the bytes tag joins the registry repeat with "ping"::bytes. Plain and utf8 literals are STRING.
CSTRING is distinct from ARRAY OF BYTE. Do not assume either can serve as a byte argument.

## Verification boundary

Never rely on dynamic alias detection. Exclude overlapping writable and source storage from positive
fixtures. Inspect generated code for payload-sized temporaries and hidden allocations. Record the actual
compiler, tested source revision and native outcome. Repeat after subrange support. No implementation
or native pass is claimed by these design vectors.

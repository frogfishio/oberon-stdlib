# Bytes acceptance tests

Expected results for the [Bytes contract](BYTES.md). The public client in tests/ranges awaits native execution.
Use an independent module importing Bytes. No private helpers, OS, clock or heap should be needed.
Treat each row as a fresh fixture unless a sequence explicitly carries state across calls.

## Harness rules

Hex pairs represent bytes. All sizes, offsets, counts, returned indices and sort orders are decimal.
A pair (s, n) denotes a Bytes.Range record with start s and count n for queries. Copy and Move take scalar positions and a shared count. Set integer outputs to 77 before each call. Run each failed EqualRange
case twice with initial same TRUE and FALSE. For every successful checked query seed its output with a different value.
Check each status separately from any outputs. Whole-input queries return answers directly. Compare complete arrays against independent expected
literals, including guards and tails. Check that queries leave all supplied arrays unchanged.
Any arithmetic trap, out-of-bounds access or partial write on a rejected range fails the case.
Use an empty range in a nonempty array for checked calls. If the compiler cannot supply an empty open array, mark whole-input empty cases pending until empty subranges are available.

## W · Whole-input queries

For each row pass arrays A and B of exactly the displayed lengths. The symbol ∅ means zero bytes.
Check Equal(A,B), Compare(A,B), Find(A,B), Contains(A,B), StartsWith(A,B) and EndsWith(A,B)
in that order. T and F denote TRUE and FALSE. These are direct return values.

| ID | A | B | Equal | Compare | Find | Contains | StartsWith | EndsWith |
|---|---|---|---|---:|---:|---|---|---|
| W01 | ∅ | ∅ | T | 0 | 0 | T | T | T |
| W02 | ∅ | 00 | F | -1 | -1 | F | F | F |
| W03 | 00 FF | ∅ | F | 1 | 0 | T | T | T |
| W04 | 00 FF | 00 FF | T | 0 | 0 | T | T | T |
| W05 | 41 00 42 | 00 | F | 1 | 1 | T | F | F |
| W06 | 41 42 43 | 41 42 | F | 1 | 0 | T | T | F |
| W07 | 41 42 43 | 42 43 | F | -1 | 1 | T | F | T |
| W08 | 41 42 41 42 41 | 41 42 41 | F | 1 | 0 | T | T | T |
| W09 | 41 42 | 41 42 43 | F | -1 | -1 | F | F | F |
| W10 | 80 | 7F | F | 1 | -1 | F | F | F |
| W11 | 41 41 41 41 42 | 41 41 42 | F | -1 | 2 | T | F | T |
| W12 | FF 00 FF | FF | F | 1 | 0 | T | T | T |

W13 · FindByte on FF 00 FF returns 0 for FF, 1 for 00 and -1 for 01. On empty input every byte returns -1.
W14 · Pass the same read-only argument twice. Equal is TRUE, Compare is 0 and Find is 0.
For each W row, run the corresponding Range calls over (0,LEN) and compare their outputs with the direct results.

## R · ValidRange and shared invalid arguments

MAX is 9223372036854775807 and MIN is -9223372036854775808. Construct MIN safely if the literal requires it.
These tests need only scalar arguments, including at the extreme sizes.

| ID | size | start | count | Expected |
|---|---:|---:|---:|---|
| R01 | 0 | 0 | 0 | TRUE |
| R02 | 0 | 0 | 1 | FALSE |
| R03 | 4 | 1 | 3 | TRUE |
| R04 | 4 | 4 | 0 | TRUE |
| R05 | 4 | 4 | 1 | FALSE |
| R06 | 4 | 5 | 0 | FALSE |
| R07 | 4 | -1 | 0 | FALSE |
| R08 | 4 | 0 | -1 | FALSE |
| R09 | 4 | 2 | 3 | FALSE |
| R10 | -1 | 0 | 0 | FALSE |
| R11 | MAX | MAX | 0 | TRUE |
| R12 | MAX | MAX | 1 | FALSE |
| R13 | MAX | 1 | MAX | FALSE |
| R14 | MAX | 0 | MAX | TRUE |
| R15 | MAX | MIN | 1 | FALSE |
| R16 | MIN | MAX | MIN | FALSE |
| R17 | 4 | 0 | MIN | FALSE |
| R18 | MAX | MAX-1 | 1 | TRUE |

**R19 · Required matrix.** With four-byte arrays, use each invalid pair (-1,0), (0,-1), (4,1),
(5,0), (2,3), (MAX,1), (1,MAX), (MIN,0) and (0,MIN) in every input range position of EqualRange,
CompareRange, FindByteRange and FindRange. Keep the other range valid at (0,1). Repeat for Copy and Move source
ranges with destination start 0, then as destination start and shared count with source start 0.
Require FALSE, unchanged scalar outputs and byte-for-byte unchanged storage. For counts greater than
four or negative both ranges may be invalid. Check the one-sided failures separately below.

**R20 · No premature success.** Use four-byte arrays. Compare (0,0) with (5,0) using EqualRange and CompareRange.
Search invalid (5,0) for valid (0,0), then valid (0,0) for invalid (4,1). Try Copy and Move with source
(0,0) and destination start 5. Expect FALSE and all sentinels preserved even though no data should move.

## Q · EqualRange and CompareRange

Call both procedures on each row. Both return TRUE. A is AA 00 7F 80 FF 00 BB and B is
CC 00 7F 80 FF 01 DD. Rows with A on both sides intentionally reuse read-only storage.

| ID | Left | Right | same | order |
|---|---|---|---|---:|
| Q01 | A(1,4) | B(1,4) | TRUE | 0 |
| Q02 | A(1,5) | B(1,5) | FALSE | -1 |
| Q03 | B(1,5) | A(1,5) | FALSE | 1 |
| Q04 | A(1,2) | B(1,3) | FALSE | -1 |
| Q05 | A(1,3) | B(1,2) | FALSE | 1 |
| Q06 | A(2,1) | A(3,1) | FALSE | -1 |
| Q07 | A(4,1) | B(1,1) | FALSE | 1 |
| Q08 | A(7,0) | B(0,0) | TRUE | 0 |
| Q09 | A(7,0) | B(1,1) | FALSE | -1 |
| Q10 | A(1,1) | A(5,1) | TRUE | 0 |
| Q11 | A(2,3) | A(2,3) | TRUE | 0 |
| Q12 | A(3,2) | B(2,3) | FALSE | 1 |

Q12 protects against sorting solely by length. The shorter range starts with 80 and sorts after 7F.

## F · Search

S is 41 00 41 42 41 42 41 FF. N is FE 41 42 41 FD. One hex byte in the needle column
selects FindByteRange. An array range selects FindRange. All rows return TRUE. Expected indices are absolute in S.

| ID | Source | Needle | index |
|---|---|---|---:|
| F01 | S(0,8) | 00 | 1 |
| F02 | S(1,6) | 41 | 2 |
| F03 | S(3,4) | FF | -1 |
| F04 | S(7,1) | FF | 7 |
| F05 | S(8,0) | 41 | -1 |
| F06 | S(0,8) | N(1,3) | 2 |
| F07 | S(3,4) | N(1,3) | 4 |
| F08 | S(2,2) | N(1,3) | -1 |
| F09 | S(4,3) | N(1,3) | 4 |
| F10 | S(4,2) | N(1,3) | -1 |
| F11 | S(3,2) | N(5,0) | 3 |
| F12 | S(8,0) | N(0,0) | 8 |
| F13 | S(8,0) | N(1,1) | -1 |
| F14 | S(0,8) | S(1,2) | 1 |
| F15 | S(0,8) | S(4,3) | 2 |
| F16 | S(2,5) | S(0,2) | -1 |

F17 · Search 41 41 41 41 42 for 41 41 42. Expect TRUE and 2 even after overlapping failed candidates.
F18 · Search 0D 0A 61 0D 0A with start 1 and count 4 for 0D 0A. Expect TRUE and 3.

## C · Exact Copy

Source is 10 00 80 FF. Destination starts as A0 A1 A2 A3 A4. Verify source unchanged in every row.

| ID | start | count | dstStart | Status | Final destination |
|---|---:|---:|---:|---|---|
| C01 | 1 | 2 | 2 | TRUE | A0 A1 00 80 A4 |
| C02 | 0 | 4 | 1 | TRUE | A0 10 00 80 FF |
| C03 | 4 | 0 | 5 | TRUE | A0 A1 A2 A3 A4 |
| C04 | 1 | 3 | 3 | FALSE | A0 A1 A2 A3 A4 |
| C05 | 2 | 3 | 0 | FALSE | A0 A1 A2 A3 A4 |
| C06 | 0 | 1 | -1 | FALSE | A0 A1 A2 A3 A4 |
| C07 | 3 | 1 | 4 | TRUE | A0 A1 A2 A3 FF |
| C08 | 0 | 0 | 6 | FALSE | A0 A1 A2 A3 A4 |

Do not pass the same array to Copy. Its distinct-storage precondition deliberately avoids reliance on alias detection.

## M · Move in one array

Each row starts with 00 01 02 03 04 05. Only the destination interval may change.

| ID | start | count | dstStart | Status | Final array |
|---|---:|---:|---:|---|---|
| M01 | 0 | 4 | 1 | TRUE | 00 00 01 02 03 05 |
| M02 | 1 | 4 | 0 | TRUE | 01 02 03 04 04 05 |
| M03 | 1 | 4 | 1 | TRUE | 00 01 02 03 04 05 |
| M04 | 0 | 2 | 2 | TRUE | 00 01 00 01 04 05 |
| M05 | 0 | 2 | 4 | TRUE | 00 01 02 03 00 01 |
| M06 | 4 | 2 | 0 | TRUE | 04 05 02 03 04 05 |
| M07 | 6 | 0 | 6 | TRUE | 00 01 02 03 04 05 |
| M08 | 0 | 4 | 3 | FALSE | 00 01 02 03 04 05 |
| M09 | 3 | 4 | 0 | FALSE | 00 01 02 03 04 05 |
| M10 | 0 | 6 | 0 | TRUE | 00 01 02 03 04 05 |

## P, D and T · Prefix, CutByte and Take

The range suite is required.
Run P01–P02, D01–D08 and T01–T08. Check distinct output sentinels on every failure.
Use the named statuses in the current [contract](BYTES.md). The cross-module examples there remain
integration targets when their respective modules exist.

## V · Subrange integration after language support lands

| ID | Call setup | Expected |
|---|---|---|
| V01 | In a 20-byte array, set only offsets 9, 13 and 16 to FF and all others to 00. Pass the six-byte subrange starting at 10 to FindByte for FF. | 3. FindByteRange on the original with (10,6) returns TRUE and 13. |
| V02 | On that same subrange call FindByteRange with (2,3) for FF. | TRUE and 3, relative to the supplied six-byte argument. |
| V03 | On the six-byte subrange query (5,2) or (7,0). | FALSE and index still 77, even though the backing array has space. |
| V04 | Pass a length-zero subrange at its parent's end as both whole inputs. | Same answers as W01. No byte access. |
| V05 | Forward the subrange from V01 through a second open-array procedure with a larger limit. | LEN is still 6. Find for FF 00 returns 3. Neither guard is visible. |
| V06 | Pass the live two-byte prefix from I01 to Contains and FindByte. | FALSE for 3D 39 and -1 for 3D. |
| V07 | Construct a subrange of V01 starting at 2 with count 3. | FindByte for FF returns 1. CutByte over (0,3) yields Found with (0,1) and (2,1). |

The semantics gate also covers invalid construction,
permission escalation, owner writes, escaping, and forwarding. Keep compiler rejections and traps
separate from the recoverable FALSE results of valid library calls.

## I · Client acceptance sequences

**I01 · Reused scratch.** Start with 61 62 63 3D 39 39. Overwrite only the first two bytes with 78 79.
FindByteRange over (0,2) for 3D succeeds with -1. FindRange over (0,2) for 3D 39 also succeeds with -1.
ValidRange(2, 3, 1) is FALSE even though ValidRange(6, 3, 1) is TRUE.
As a control, searching all six bytes for 3D returns 3. This demonstrates the caller's live-length responsibility.

**I02 · Configuration field.** Supply 70 6F 72 74 3D 39 30 30 30 21 with used = 9.
FindByteRange locates 3D at 4. EqualRange on (0,4) and the separate four-byte key returns TRUE with same TRUE.
Copy (5,4) into a five-byte destination initially filled with CC. Overwrite scratch with zeros.
The retained result must still be 39 30 30 30 CC. A three-byte destination fails without a partial field.

**I03 · Frame compaction.** Begin with 00 02 41 42 00 03 43 44 45 EE and nine live bytes.
After consuming four bytes, Move from 4 with count 5 to 0. Expect 00 03 43 44 45 03 43 44 45 EE.
Set used to 5. FindByteRange for 45 over (0,5) yields 4. A second search over (5,0) yields -1.
The old tail remains outside the frame.

**I04 · Header splitting.** On ASCII `Time: 12:30` use (0,11) and delimiter 3A. Require Found,
name (0,4), value (5,6). On `Time:` require Found and value (5,0). On `Time` require Missing
and unchanged outputs. On `:x` require Found and an empty name. Leave protocol validation to HTTP.

**I05 · Transactional frames.** For hex 00 03 41 42 43 00 00, seed payload with (77,88).
For live lengths 0 through 4, try Take of two header bytes on a trial copy. Only after success use the
fixture's decoded size 3 for the body. Require NeedMore at the failing step, unchanged pending and
unchanged published payload. At live length 7 commit payload (2,3) and pending (5,2). The next
size-zero frame commits payload (7,0) and pending (7,0). No typed decoder dependency is required.

## Release checks

- Run the matrix across all start, count and destination combinations from -1 through 7 on the six-byte Move fixture.
  Compare to a separately preserved pre-call array. For valid calls each destination byte must match its original source byte.
  Verify original bytes everywhere else. Invalid calls must preserve the entire array.
- For all 256 single-byte values verify equality and ordering against 00, 7F, 80 and FF. Find and FindByte must agree for one-byte needles. Repeat with FindRange and FindByteRange at nonzero offsets.
- When initialization checking is available, write only the selected source range in a fresh array and copy into a fresh destination.
  Observe only the written destination range. Record toolchain limitations separately from content mismatches.
- Inspect generated code or allocation instrumentation for hidden array copies and allocation. Use disjoint and overlapping inputs
  at several sizes. Record compiler revision, optimization settings and test stage before claiming a pass.

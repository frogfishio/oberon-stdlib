# Binary acceptance tests

[Integer API](BINARY.md) · Native acceptance matrix. Use an independent public client.
Hex pairs denote individual bytes. Positions, counts and values are decimal. For U64 rows the decimal
value is mathematical test notation. Construct UINT64 with SYSTEM.VAL from the matching signed bit pattern. Never construct a
literal outside INTEGER. Use MIN and MAX for the signed 64-bit extremes.

## Fixed-width wire vectors

For each row test Write against exact expected bytes and both Read and Take against the independent
input. Use the BE and LE columns separately. One-byte rows run once with no endian suffix.

| ID | Type | Value | BE | LE |
|---|---|---:|---|---|
| F01 | U8 | 0 | 00 | 00 |
| F02 | U8 | 255 | FF | FF |
| F03 | I8 | -128 | 80 | 80 |
| F04 | I8 | 127 | 7F | 7F |
| F05 | U16 | 513 | 02 01 | 01 02 |
| F06 | U16 | 65535 | FF FF | FF FF |
| F07 | I16 | -32768 | 80 00 | 00 80 |
| F08 | I16 | -2 | FF FE | FE FF |
| F09 | I16 | 32767 | 7F FF | FF 7F |
| F10 | U32 | 305419896 | 12 34 56 78 | 78 56 34 12 |
| F11 | U32 | 4294967295 | FF FF FF FF | FF FF FF FF |
| F12 | I32 | -2147483648 | 80 00 00 00 | 00 00 00 80 |
| F13 | I32 | -2 | FF FF FF FE | FE FF FF FF |
| F14 | I32 | 2147483647 | 7F FF FF FF | FF FF FF 7F |
| F15 | I64 | -9223372036854775808 | 80 00 00 00 00 00 00 00 | 00 00 00 00 00 00 00 80 |
| F16 | I64 | -1 | FF FF FF FF FF FF FF FF | FF FF FF FF FF FF FF FF |
| F17 | I64 | 9223372036854775807 | 7F FF FF FF FF FF FF FF | FF FF FF FF FF FF FF 7F |
| F18 | U64 | 4294967296 | 00 00 00 01 00 00 00 00 | 00 00 00 00 01 00 00 00 |
| F19 | U64 | 81985529216486895 | 01 23 45 67 89 AB CD EF | EF CD AB 89 67 45 23 01 |
| F20 | U64 | 9223372036854775808 | 80 00 00 00 00 00 00 00 | 00 00 00 00 00 00 00 80 |
| F21 | U64 | 18446744073709551615 | FF FF FF FF FF FF FF FF | FF FF FF FF FF FF FF FF |

Also test native UINT64 values 0 and 4294967295 before crossing the 32-bit boundary.

## Variable-length wire vectors

Use VarU64Size or VarI64Size, WriteVarU64 or WriteVarI64, and the matching bounded Take.
For unsigned rows the independent oracle (`tests/binary/vectors/vectors.capt`) uses unbounded integers.

| ID | Type | Value | Canonical encoding |
|---|---|---:|---|
| V01 | U64 | 0 | 00 |
| V02 | U64 | 127 | 7F |
| V03 | U64 | 128 | 80 01 |
| V04 | U64 | 150 | 96 01 |
| V05 | U64 | 300 | AC 02 |
| V06 | U64 | 16383 | FF 7F |
| V07 | U64 | 16384 | 80 80 01 |
| V08 | U64 | 4294967296 | 80 80 80 80 10 |
| V09 | U64 | 9223372036854775807 | FF FF FF FF FF FF FF FF 7F |
| V10 | U64 | 9223372036854775808 | 80 80 80 80 80 80 80 80 80 01 |
| V11 | U64 | 18446744073709551615 | FF FF FF FF FF FF FF FF FF 01 |
| V12 | I64 | 0 | 00 |
| V13 | I64 | -1 | 01 |
| V14 | I64 | 1 | 02 |
| V15 | I64 | -2 | 03 |
| V16 | I64 | -64 | 7F |
| V17 | I64 | 64 | 80 01 |
| V18 | I64 | -65 | 81 01 |
| V19 | I64 | 9223372036854775807 | FE FF FF FF FF FF FF FF FF 01 |
| V20 | I64 | -9223372036854775808 | FF FF FF FF FF FF FF FF FF 01 |

## Failure matrix

Seed scalar outputs with 77 and U64 outputs with the unsigned value 77. Check every byte of the array and every
output field on failure. Reset guards before each case. Check the status separately from the output.

- M01 · Place each F and V vector at position 1 between guard bytes. Read and Take must return the
  exact value. Write must change only the selected bytes. For width w, pos ends at 1+w and a Take
  starting at (1,w+1) leaves (1+w,1). Verify size equals w for V. Repeat at exact fit with no tail.
- M02 · For each proper prefix from zero through w−1, leave the full field in storage but limit the
  range to the prefix. Take returns NeedMore unchanged. Extend the range and retry successfully.
  For fixed Read move pos so only the prefix fits before the physical end of the array. Expect FALSE unchanged.
- M03 · For every vector, give Write only w−1 bytes after pos. Require FALSE and unchanged storage
  and pos. Repeat for every smaller capacity. Never use a short logical range to simulate a short array.
- M04 · Test pos -1, LEN+1, MIN and MAX for Read and Write. Test Take with (-1,0), (0,-1), (LEN,1),
  (LEN+1,0), (1,MAX), (MIN,0) and (MAX,1). Require FALSE or InvalidRange respectively. At (LEN,0)
  require NeedMore. At pos LEN require FALSE for fixed Read and all writers.
- M05 · For each width below 64, reject the minimum minus one and maximum plus one on Write.
  Native UINT64 replaces the proposed record with two checked halves. Every UINT64 is valid.
  Reject a plain INTEGER argument to WriteU64LE at compile time. Every INTEGER is representable by I64.
- M06 · Decode the following input as both variable types. Preserve cursor and output on every failure.
  Repeat with a nonzero start and an additional guard beyond the live extent.

| ID | Live bytes | Expected |
|---|---|---|
| X01 | empty | NeedMore |
| X02 | 80 | NeedMore |
| X03 | 80 80 80 80 80 80 80 80 80 | NeedMore |
| X04 | 80 00 | NonCanonical |
| X05 | 81 00 | NonCanonical |
| X06 | FF 80 00 | NonCanonical |
| X07 | FF FF FF FF FF FF FF FF FF 00 | NonCanonical |
| X08 | 80 80 80 80 80 80 80 80 80 02 | Overflow |
| X09 | 80 80 80 80 80 80 80 80 80 80 | Overflow |
| X10 | FF FF FF FF FF FF FF FF FF FF 01 | Overflow |

## Public client sequences

| ID | Setup | Expected |
|---|---|---|
| I01 | Reused scratch 00 02 AB CD, live range (0,2) | TakeU32BE returns NeedMore unchanged. TakeU16BE yields 2 and leaves (2,0). Full ReadU32BE at 0 yields 175053. |
| I02 | Input 00 03 41 42 43 00 00, live counts 0 through 4 | Trial decode is incomplete. Preserve pending and public payload (77,88). NeedMore at the header for counts 0–1 and at the body for 2–4. |
| I03 | Retry I02 with all seven bytes | Payload (2,3), pending (5,2), then payload (7,0), pending (7,0). Consume frames once each. |
| I04 | EOF at each boundary in I02–I03 | Clean at 0, 5 and 7. Truncated at 1 through 4 and 6. |
| I05 | FF FF with maximum payload 1024 | Reject the declared size before requesting body bytes. No public cursor movement. |
| I06 | Decode 96 01 00 03 as consecutive unsigned varints | Values 150, 0 and 3. Remaining starts advance to 2, 3 and 4. |
| I07 | Write tag 513 and size 305419896 using the mixed-endian example | Exact bytes 02 01 78 56 34 12. With five bytes free or size -1, no header or position change. |
| I08 | Pass four-byte subrange 12 34 56 78 inside AA 12 34 56 78 BB when supported | ReadU32BE at 0 succeeds and ends at 4. At 1 it fails, even though the backing array contains another byte. |

## Release checks

Enumerate every 8-bit and 16-bit pattern in supported byte orders. Compare to independent expected
values. Around every seven-bit boundary from 7 to 63, test adjacent unsigned values and corresponding
ZigZag values. Compare fixed BE bytes with reversed LE bytes. Inspect arithmetic for MIN handling,
out-of-range intermediates and unaligned operations. Confirm exact extents after forwarding, including
a fresh output buffer and a short second read. Record compiler version, native results and pending
subrange checks separately. The public [test client](../../tests/binary/src/Main.ob) and
[generated vectors](../../tests/binary/vectors/vectors.capt) exercise
these cases. Exact-sized array forwarding is covered. I08 remains conditional
on native subrange arguments. No subrange is simulated by claiming that an
array with unused capacity has a smaller extent.

## Native replay

From the repository root run the suite with both compilers:

```sh
bosun binary std=$CAPTAIN/std debug=$OBERON_DEBUG release=$OBERON_RELEASE \
  gritpack=$GRITPACK scratch=$TMPDIR
```

Each executable covers 264,374 fixed-width cases, 588 generated variable
cases, all 16,384 canonical one- and two-byte words under both unsigned
and ZigZag interpretation, and all 256 tenth-byte possibilities. The counts
include overlapping fixtures. All 8- and 16-bit patterns are exhaustive.
Wider coverage uses boundaries and independent byte vectors.
The writer is checked byte by byte before using its output for reading.
Separate live-range checks keep a complete field in storage while exposing
each shorter prefix. Actual short buffers use every possible amount of
space remaining at the physical end. Additional checks cover consecutive
fields, mixed byte orders, stale tails and every EOF of a two-frame input.

## Recorded run

18 December 2026 on Linux x86-64. The complete native runner passed 41/41
checks on each compiler snapshot. Each built and ran Binary with
`--heap none` both unoptimized and with `-O`. Each also rejected an
implicit INTEGER argument to WriteU64LE. The wider fixed-width tests
include every in-range power of two, its negative where representable,
and the immediate representable neighbours of each.

| Snapshot | SHA-256 |
|---|---|
| Debug compiler | `69cc1b9d7acb730fa83a7cebf494d33831eb141634c3ef0ef88b0470f0977bb7` |
| Release compiler | `c71516190f483df777f99fd3f2817eb81369e4a9f779099cac9ad7a2eb18036a` |
| Platform | `015e95c08d26941f2db69937b8d6df39c7b767a88bcb67a89ff73d7b25f38d49` |
| Native runner inputs | `600a7ba26598b78790bd51ca1020d7f1bc2ac2c892a253bc6ddac6b9e4e94866` |

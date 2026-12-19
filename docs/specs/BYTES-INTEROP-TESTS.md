# BYTES interoperability · acceptance cases

17 December 2026 · [Contract](BYTES-INTEROP.md)

Use separate importing clients. Byte fixtures are hexadecimal. Seed the old managed output with
DE AD, destination arrays with A5 and scalar results with 77. Check all guards, old holders,
coordinates, progress and every destination byte. Repeat after a successful operation to expose
stale output. Count bytes copied and retained separately from semantic correctness.

The [native snapshot client](../../tests/ranges/src/Snapshots.ob)
imports M := Bytes.Managed. The runner uses a temporary limit of two for V10.
V18 covers source lengths 0–4 and destination arrays 1–4. Empty copies at
the destination end exercise zero remaining capacity. Direct immutable
binding below remains conditional.

## Snapshots

| ID | Probe | Expected |
|---|---|---|
| V01 | Freeze 00 02 AB CD with used 2 | M.Ok with 00 02 only. Subsequent overwrite of all four bytes cannot change the result. |
| V02 | Freeze with used 0 into a nonempty old output | Ok and empty BYTES. Independent old holder still contains DE AD. |
| V03 | Freeze with used equal to capacity on 00 FF 80 00 | Exact identity including invalid UTF-8 and both zeroes. No terminator added. |
| V04 | Freeze with used -1, capacity + 1, minimum or maximum INTEGER on four bytes | InvalidRange, previous output and source unchanged. No allocation or trap. |
| V05 | FreezeRange on AA 00 FF BB CC with used 4 and part (1,2) | 00 FF. Value survives procedure return and scratch reuse. |
| V06 | Same storage, used 2 and part (1,2) or (2,1) | InvalidRange even though both intervals fit the backing array. |
| V07 | Same storage, used 2 and empty part at 2 then 3 | First succeeds with empty value. Second fails without replacing its seeded output. |
| V08 | Negative start or count, maximum start plus one byte, start 1 with maximum count | InvalidRange before any unchecked arithmetic. |
| V09 | Invalid used with otherwise valid empty interval | InvalidRange wins. No stale tail read or output change. |
| V10 | Reduced managed limit 2 on an eight-byte source | Selected count 2 succeeds. Valid count 3 gives TooLarge. An out-of-range count 3 gives InvalidRange first. |
| V11 | Save from Buf after multiple appends then truncate and overwrite | Snapshot has exactly the pre-truncation live bytes. The shared used cursor is unchanged by Freeze. |
| V12 | FreezeRange on first field, refill same array to same length, reuse coordinates | Original snapshot stays independent. A new call observes current bytes. Coordinates alone cannot detect replacement. |

## Exact copy to mutable storage

| ID | Probe | Expected |
|---|---|---|
| V13 | CopyFrom 10 00 FF 40, part (1,2), destination length 4 at 1 | TRUE with A5 00 FF A5. Input and part unchanged. |
| V14 | Copy whole value to exact fit, then mutate destination | TRUE. BYTES and all other holders retain original contents. |
| V15 | Source one short, destination one short and both short separately | FALSE without partial stores. Retry with corrected ranges succeeds. |
| V16 | Empty copy at both ends, then beyond either end | TRUE for valid ends, FALSE for each invalid end. No access or stores. |
| V17 | Negative and extreme positions or count on each side | FALSE without trapping, allocating or modifying either side. |
| V18 | Exhaust capacities 0 through 4 on each side, all starts from -1 through extent + 1 and counts -1 through 5 | Accept exactly contained intervals. Check every copied byte and guard using pre-call values. |
| V19 | Append an owned range at used 2 in a four-byte buffer, then attempt another byte | Commit count only on TRUE. Failure leaves used 4 and both earlier fragments intact. |
| V20 | Copy 00 00 00 2A from a nonzero offset in a large document into four-byte scratch and read U32BE | Value 42 with scratch cursor 4. Reject a final three-byte field without parsing old scratch. No document-sized temporary. |

## Conditional read-only binding

| ID | Probe | Expected |
|---|---|---|
| V21 | Pass the same 00 2A through an exact array, BYTES variable and temporary BYTES to an unchanged Binary reader | Same value 42, cursor 2 and exact visible extent. No payload copy for binding. |
| V22 | Forward the argument through two read-only procedures, including empty input | Exact length at each call. Empty input yields no index access. |
| V23 | Bind BYTES as writable array, assign through a read-only formal, or forward it to a writable parameter | Reject all three before code generation. |
| V24 | Attempt to store, return or enqueue the borrowed view | Reject escape. Separately retain the original managed value successfully. |
| V25 | Replace the source BYTES variable through a legal alias while a callee still reads the original view | Callee retains original content and extent. No stale read. Compare a mutable array where an authorized owner write is visible. |
| V26 | Borrow child (1,2) of a four-byte parent, then child (1,1) inside it | Lengths 2 and 1. Nested byte is original index 2. Reject crossing the immediate parent even when backing storage is larger. |
| V27 | Full document at offset 7 contains 31 78. Parse it as a range, as a subrange and after CopyFrom to scratch offset 3 | InvalidDigit at 8, 1 and 4 respectively. All map to document byte 8. Never rebase -1. |
| V28 | Consume one BYTES value through Bytes.Equal, UTF8.Validate, Buf.AppendRange and a read-only writer input | Existing formals suffice. Distinguish zero-copy argument binding from intentional copies into Buf and the sink. |

## Cross-module and lifetime checks

| ID | Probe | Expected |
|---|---|---|
| V29 | Files.ReadAll into BYTES then inspect a header and multiple fields | Compare checked copies with direct binding when available. Preserve the document after all operations. |
| V30 | IO.Memory.Lines over an owned document spanning more than two read chunks with a short final fill | Exact remaining count at each refill. No stale tail or duplicate line. Clearing one independent reader preserves the other. |
| V31 | Text.Encode of café followed by embedded NUL, CopyFrom, Freeze, Text.Decode | Bytes 63 61 66 C3 A9 00. Exact managed text survives destination overwrite. |
| V32 | Arena copy-out of a live block, then Freeze and reset arena | Result survives. Repeat with expired, foreign and out-of-block intervals. Reject before snapshot publication. |
| V33 | Copy-out into insufficient arena staging scratch, then reuse an expired zero-length block | Both fail with previous BYTES preserved. Never freeze the stale scratch tail. |
| V34 | Write first two bytes, WouldBlock, resume the suffix from retained BYTES | Exact output once. No borrowed view survives suspension. Acquire a fresh argument from the owner on retry. |
| V35 | Select four bytes from sources of 4 KiB, 1 MiB and 16 MiB, release original holders | Measure selected work and retained storage. No full-buffer copy on CopyFrom or FreezeRange. No mutable source retained by a snapshot. |
| V36 | Use Bytes.Range and the predefined BYTES type in the same client and try passing STRING or CSTRING directly as a byte array | Resolve type and module independently. Reject implicit text-to-byte borrowing. No tag behavior changes. |

Record the exact compiler, semantics and runtime versions and separate indexing, range construction,
binding, subrange and arena evidence. A model pass cannot establish lifetime, allocation or lowering.

### Design check · 17 December 2026

An independent model compared subtraction-based validation with an independent interval oracle for
4,375 exact-copy cases from V18. It also checked 4,725 snapshot combinations using capacities
0 through 4, used and start from -1 through capacity + 1, counts -1 through 5 and simulated
managed limits 0 through 4. It compared statuses, guards and old outputs, then overwrote mutable
inputs to check the reference snapshots. This validates the examples and arithmetic model only.
No compiler execution, borrowing guarantee or allocation measurement is implied.

# IO.Transfer acceptance tests

[Transfer contract](IO-TRANSFER.md) · [IO acceptance tests](IO-TESTS.md) · Suite: tests/transfer

The expected values in this file come from the spec tables, not from IO.Transfer.
`test/run.sh transfer` runs it. The check in `tests/transfer/check.capt` encodes [IO-TESTS](IO-TESTS.md) tables E and P, the extra rows X and
the bounds rows R01, R02 and R04. It first checks its own transfer model against
those literal rows. It then generates one Oberon source line per vector, so a
failed native assertion names its vector. The harness derives every expected
request from the script with the suffix rule. It runs each vector with n preset
to 77 and again to −1. Unused script items must stay unconsumed.

## Notation and fixtures

Script notation follows IO-TESTS.md. k is Ok with k bytes, a name is that
status with zero bytes and (S, k) is an explicit pair. Read streams are
11 22 33 … and write sources carry the same bytes at the request offset.
Every other array byte is a distinct guard C0 + index. A write sink records
accepted bytes. Range vectors use (1,4) in six bytes. Whole vectors use four
bytes. R04 uses ten bytes.

## Generated vectors

| Group | Content | Directions and forms |
|---|---|---|
| E01–E14 | IO-TESTS.md table E verbatim | Each listed direction. Range and whole |
| P03–P14 | IO-TESTS.md table P through the exact helpers: one call, n = 0 | Range |
| X01–X14 | Provider outcomes below | Range and whole |
| R01 | (0,0) and (6,0) with Failed, Closed or End pending: Ok, 0, no call | Both directions |
| R02 | (−1,0), (0,−1), (7,0), (6,1), (5,2), (MAX,1), (1,MAX), (MIN,0), (0,MIN): InvalidRange, 0, no call | Both directions |
| R04 | Every ordered partition of N = 1…8 at offsets 0 and 1, then Failed: Ok, N, one call per chunk. For N ≤ 5, every proper chunk boundary followed by each legal stop | Both directions |

| ID | Direction | Script | Status | n | Calls |
|---|---|---|---|---:|---:|
| X01 | Both | Busy, 4 | Busy | 0 | 1 |
| X02 | Both | 1, Busy | Busy | 1 | 2 |
| X03 | Both | InvalidRange | InvalidRange | 0 | 1 |
| X04 | Both | 2, NoProgress | NoProgress | 2 | 2 |
| X05 | Both | 2, ProviderError | ProviderError | 2 | 2 |
| X06 | Both | 2, (99, 0) | ProviderError | 2 | 2 |
| X07 | Read | 2, (End, 1) | ProviderError | 2 | 2 |
| X08 | Write | 2, (NoSpace, 1) | ProviderError | 2 | 2 |
| X09 | Both | 2, 3 | ProviderError | 2 | 2 |
| X10 | Both | 2, −2 | ProviderError | 2 | 2 |
| X11 | Read | 2, End | Truncated | 2 | 2 |
| X12 | Write | 2, End | ProviderError | 2 | 2 |
| X13 | Read | 3, NoSpace | ProviderError | 3 | 2 |
| X14 | Both | (Busy, 1) | ProviderError | 0 | 1 |

A negative control corrupts one generated call count. The client must fail at
that vector's line.

## Hand cases

| ID | Case | Required observation |
|---|---|---|
| T01 | E15 and E16 statelessly: caller advances (1,4) by n | WouldBlock 2, then Ok 2 with request (3,2) and the sink exactly 11 22 33 44. With End on the suffix: End 0 and two bytes delivered |
| T02 | E17 on one kept State | WouldBlock 1, WouldBlock 1, Ok 2. Requests (1,4), (2,3), (2,3), (3,2), (3,2). A further round makes no call and gives Ok 0 |
| T03 | E16 on a kept State | WouldBlock 2, then Truncated 0. Done 2, Rest (3,2). The next round makes no call and gives Truncated 0 |
| T04 | Write 2, WouldBlock, NoSpace, 2 on a kept State | WouldBlock 2, NoSpace 0 while still active, then Ok 2. Four calls |
| T05 | Busy, 4 on a kept State | Busy 0 while active, then Ok 4 |
| T06 | 1, Failed, 3 on a kept State | Failed 1, then Failed 0 with no call. Inactive and not cancellable |
| T07 | Cancel after a partial write | TRUE once, then FALSE. Done 2, Rest (3,2), the next round is Closed 0 with no call and the sink holds two bytes |
| T08 | Cancel before the first round, after completion, of (6,0) and of an invalid request | TRUE and Closed with no call. FALSE for the other three |
| T09 | Limit 3 with 1, 1, 1, 1, Failed | Busy 3 then Ok 1. Limit 0 and −1 are refused |
| T10 | Limit 1 with 2, 2 | Busy 2, then Ok 2 at (3,2) |
| T11 | Resume with a five-byte array, with the write pump and from a zero State | InvalidRange 0, no call, transfer still active. The correct resume completes |
| T12 | Step without Next, then another Step | ProviderError latched. The second Step keeps it |
| T13 | Next twice, then Step 3 and Step 1 | The same offer twice, then (4,1). Ok 4, then Ok 0 on a second Finish |
| T14 | An unknown provider code | ProviderError |
| T15 | Begin at (MAX,0) and (MAX−1,1) of MAX, and direction 0 or 3 | Ok, Ok with Rest (MAX−1,1), InvalidRange, InvalidRange |
| M01 | IO-TESTS A01 on IO.Memory | ReadSome 4 gives 2, then End. ReadExact on a fresh source gives Truncated 2 with no stale tail, then End |
| M02 | IO-TESTS A02 | WriteSome accepts 3, then NoSpace. WriteAllRange gives NoSpace 3 and the guards survive |
| M03 | IO-TESTS A03 and A10 | Independent sources. The live prefix sends two bytes. A whole write to a five-byte sink gives NoSpace 5. A zero sink gives NoSpace 0 |
| M04 | live 5 over four bytes, limit 6 over five | InvalidRange 0, cursor unchanged |
| M05 | IO-TESTS A04: Read and Write | Original counts and −1 conventions |
| B01 | Ring of five, head at 3: write and read four | Ok 4 each. Two spans and bytes in order |
| B02 | Write six into a ring with five free | WouldBlock 5, Rest (5,1). Drain three, resume Ok 1. Bytes in order |
| B03 | Read (1,4) from an empty ring, fed two bytes at a time | WouldBlock 0, WouldBlock 2, Ok 2. Guards intact |
| B04 | Wrong storage length, zero ring | InvalidRange 0, Closed 0 |
| C01 | Provider case C: counting writer, inner limit 2, one byte per call | Ok 2, calls 2, bytes 2, inner used 2, storage 00 2A |
| C02 | IO-TESTS A05 adapted: four bytes into a two-byte inner sink | NoSpace 2, calls 3, bytes 2 |
| C03 | Counting reader one byte per call | Ok 4 in four calls. A further exact read gives End after one call |
| S01 | 1000 bytes one byte per call | 1000 calls, bytes intact |
| S02 | 1000 bytes, seven per call, Limit 10 | 15 rounds, each ≤ 10 calls. Busy with n = 70 until complete. 143 calls in total |
| F01 | IO-TESTS A06 forward loop with Limit 1 | Rounds Busy 1, WouldBlock 0, Busy 2, Ok 1. Rest (1,3), (1,3), (3,1), (4,0). No refill while pending |
| F02 | IO-TESTS D04 | Failed 1, Rest (1,3), unsent bytes intact, one read only |
| F03 | IO-TESTS A07 with the unchanged Frame consumer on scripted, memory, counting and ring providers | Cut 0: End. Cuts 1–4: Truncated. Cut 5: Ok with ABC. Memory then gives End. Counting makes cut + 1 calls below 5 and five at 5. The ring takes one round per byte |

## File provider

`test/run.sh memory` runs them on a Host.Files in memory that fails on request.
`test/run.sh disk` runs the portable ones on the real file system.

| ID | Case | Required observation |
|---|---|---|
| H01 | stream: ReadExact 4, ReadExactRange (1,4), (6,0), (5,2), then 4 more | Ok 4, Ok 4, Ok 0, InvalidRange 0, Position 8, Truncated 2, End 0, End 0 |
| H02 | WriteAll 4, then IO.Files.WriteAllRange (0,4) | Ok 4 each. Position 8. File holds the bytes twice |
| H03 | WriteTransfer (0,6) | Ok 6. File holds six bytes |
| H04 | WriteAll on a reader, ReadExact on a closed stale copy | Failed 0 with WrongMode. Closed 0 with Inactive |
| H05 | Frame consumer over frame-0 … frame-5 and two-frames | As F03. Two messages then End |
| H06 | Fault binding: one-byte host reads | Exactly four host reads for four bytes. A zero request makes no host read |
| H07 | Fault binding: a read fails after one byte | Failed 1 with Denied. The next exact read is Failed 0 with no host read |
| H08 | Fault binding: one-byte writes, storage full after six of eight | NoSpace 6 after seven host writes, StorageFull, Rest (6,2). After space recovers, Ok 2 in one write. The file holds eight bytes once |
| H09 | Fault binding: zero progress, an excessive count, bytes with a failure | NoProgress 0, ProviderError 0, ProviderError 0 |
| H10 | Every file client | --heap-stats reports live_records = 0 |

## Not covered

- Rejection of invalid provider shapes (proposal case E) is a compiler property.
  It needs separate negative compile probes.
- TCP backpressure through the pump needs a loopback client. Net.TCP keeps its
  own suite. Its statuses are already accepted by Step.

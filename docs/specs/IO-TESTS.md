# IO acceptance tests

[Reader and writer contract](IO.md) · Design cases before implementation

Implement the first suite with deterministic scripted providers in an independent Oberon client.
No real clock, file, socket, sleep or allocation is needed. Keep the test harness independent of IO's
own loops. Check status, n, provider call count, request coordinates, endpoint position, exact bytes
and ownership effects separately. Every test starts with n = 77. Repeat with n = -1.

## Script notation

A number k means one Ok transfer of k bytes. A named outcome means that status with zero bytes.
Each provider records every request before responding. On read, the stream supplies the next k bytes
of 11 22 33 44 55 66 in hex. On write the source contains AA 11 22 33 44 BB. A separate sink records
accepted bytes. Seed the read destination with AA CC CC CC CC BB. For the tables request (1,4) unless
specified. Progress p means precisely the first p bytes of 11 22 33 44. Preserve all remaining bytes
and guards. Each expected call consumes one script item. Leave unused items untouched.
For whole-input variants use an exact four-byte transfer array starting at zero.

## P · ReadSome and WriteSome

| ID | Direction | Script | Status | n | Calls |
|---|---|---|---|---:|---:|
| P01 | Both | 1, 3 | Ok | 1 | 1 |
| P02 | Both | 4, Failed | Ok | 4 | 1 |
| P03 | Read | End | End | 0 | 1 |
| P04 | Both | WouldBlock, 4 | WouldBlock | 0 | 1 |
| P05 | Both | Failed | Failed | 0 | 1 |
| P06 | Both | Closed | Closed | 0 | 1 |
| P07 | Write | NoSpace | NoSpace | 0 | 1 |
| P08 | Both | 0, 4 | NoProgress | 0 | 1 |
| P09 | Both | 5 | ProviderError | 0 | 1 |
| P10 | Both | -1 | ProviderError | 0 | 1 |
| P11 | Write | End | ProviderError | 0 | 1 |
| P12 | Read | NoSpace | ProviderError | 0 | 1 |
| P13 | Both | Truncated | ProviderError | 0 | 1 |

Inject impossible counts as invalid metadata only. The fake must never perform an illegal transfer.
P14 · Inject Failed with count 1 directly at the provider boundary. Require ProviderError and n = 0.
Do not conflate this case with an adapter normalizing a lower-level bytes-plus-error result in D01.

## E · Exact transfers

Run Both rows with ReadExactRange and WriteAllRange, then ReadExact and WriteAll.
For a run of successful counts 1, 2, 1 the range requests must be (1,4), (2,3), (4,1).
Whole requests must be (0,4), (1,3), (3,1). Apply that suffix rule to every row.

| ID | Direction | Script | Status | n | Calls |
|---|---|---|---|---:|---:|
| E01 | Both | 4, Failed | Ok | 4 | 1 |
| E02 | Both | 1, 2, 1, Failed | Ok | 4 | 3 |
| E03 | Both | 1, 1, 1, 1 | Ok | 4 | 4 |
| E04 | Read | End | End | 0 | 1 |
| E05 | Read | 1, End | Truncated | 1 | 2 |
| E06 | Read | 2, 1, End | Truncated | 3 | 3 |
| E07 | Both | 1, 2, Failed, 1 | Failed | 3 | 3 |
| E08 | Both | WouldBlock, 4 | WouldBlock | 0 | 1 |
| E09 | Both | 2, WouldBlock, 2 | WouldBlock | 2 | 2 |
| E10 | Write | 3, NoSpace | NoSpace | 3 | 2 |
| E11 | Both | 1, Closed | Closed | 1 | 2 |
| E12 | Both | 2, 0, 2 | NoProgress | 2 | 2 |
| E13 | Both | 3, 2 | ProviderError | 3 | 2 |
| E14 | Both | 4, WouldBlock | Ok | 4 | 1 |

E15 · Resume E09 on the same endpoint with (3,2). Require Ok, n = 2, three calls overall
and bytes 11 22 33 44 exactly once. The second call's n excludes the first two bytes.
E16 · Replace the final 2 in the read script of E09 with End. The suffix returns End, n = 0.
The application has two bytes of a four-byte record and reports truncation.
E17 · Repeat with 1, WouldBlock, 1, WouldBlock, 2. The three exact calls yield progress 1, 1, 2.
Record exactly five provider requests with no repeated or skipped accepted byte.

## R · Bounds and absence of side effects

- R01 · For both Some and Range calls on length six, use (0,0) and (6,0). Require Ok, n = 0,
  no provider call and untouched bytes even with End, Closed or Failed pending. Repeat whole calls
  on zero extent once representable. Zero count cannot be used as an EOF probe.
- R02 · Apply (-1,0), (0,-1), (7,0), (6,1), (5,2), (MAX,1), (1,MAX), (MIN,0) and (0,MIN).
  Require InvalidRange and n = 0 with no callback, no trap and no change to either buffer or cursor.
  MIN and MAX are signed 64-bit limits. Pending errors must survive invalid requests.
- R03 · Read one byte at (5,1) into fresh storage. Inspect only byte 5. For writes initialize only
  the offered range and require that no other bytes are observed. Record compiler restrictions independently.
- R04 · For N from 1 through 8 enumerate every ordered partition into positive chunks summing to N.
  Run both directions at offsets 0 and 1 with guards and a sentinel Failed after the last chunk.
  Require Ok, n = N, one call per chunk and no probe of Failed. Replace the suffix after each proper
  chunk boundary with each legal stop. Verify the exact committed prefix and corresponding status.
- R05 · With subranges enabled, pass four bytes inside two guards to the whole helpers. Require n = 4.
  A request (1,4) on the same four-byte argument fails, regardless of outer capacity.

## A · Adapter and composition cases

| ID | Scenario | Required observation |
|---|---|---|
| A01 | Memory source holds 11 22 33 44 but only two live bytes | ReadSome requesting four yields Ok with 2, then End with 0. ReadExact on a fresh equivalent source yields Truncated with 2. No stale tail. |
| A02 | Memory sink with three bytes free, four offered | WriteSome accepts 3 and the next positive write gives NoSpace. WriteAll on a fresh sink returns NoSpace with 3. Guards survive. |
| A03 | Independent readers with separate identical owned arrays | Advance only the first. The second still begins at byte zero. Forwarding the first through a helper advances its original position. |
| A04 | Existing direct IO.Memory calls | Replay the original overlap and short transfer fixtures. Their return conventions stay intact. |
| A05 | Counting writer contains a sink by value scripted 1, 1, Failed | WriteAll reports Failed with 2. Counter, embedded sink length and accepted prefix agree. No implicit Flush, Finish or Close. |
| A06 | Forward one chunk using scratch capacity four, reader 4, End and writer 1, WouldBlock, 2, 1 | Six steps in order R W W W W R. Pending intervals after the first five are (0,4), (1,3), (1,3), (3,1), (4,0). No scratch refill while pending. Sink holds 11 22 33 44. |
| A07 | Read a U16BE header in two one-byte reads, then a three-byte payload split 1 and 2 | Stream 00 03 41 42 43 yields one ABC message. At EOF after 0 or 5 bytes finish cleanly. At 1, 2, 3 or 4 report a truncated frame. |
| A08 | Feed 61 0D then 0A 62 0A through a future line reader | Two lines a and b. Preserve read-ahead and consume CRLF once. Do not treat a short read as EOF. |
| A09 | TCP loopback, peer closes writes after sending one byte | Read byte then End. Write a reply on the same connection before the owner closes it. Gate on host support. |
| A10 | Reuse a larger packet after shortening used to two | WriteAllRange on the live prefix sends only two bytes. Whole WriteAll sees the full supplied extent. |
| A11 | Buffered writer accepts four bytes, explicit Flush later fails | WriteAll reports acceptance. Flush failure remains observable to the owner. Helper never closes the stream. |

## D · Deferred conditions and faults

- D01 · At the lower adapter boundary deliver two bytes together with a nonrepeatable error.
  Normalize to Ok with 2. A zero request and a bad range must not consume the saved error.
  Next positive call yields Failed with 0 without another backend transfer. ReadExact of four on a
  fresh equivalent endpoint returns Failed with 2. Repeat for accepted output followed by failure.
- D02 · Lower read supplies four final bytes and EOF together. Exact request four succeeds without
  an extra probe. The next positive read returns End with 0. Repeat the positive read and require End.
- D03 · Cause independent endpoint failures with distinct diagnostic details. Each detail remains
  associated with its endpoint, unaffected by an operation on the other one.
- D04 · Stop a copy with writer failure after one of four bytes. Preserve the three unsent bytes,
  never read ahead, and report one accepted byte separately from four consumed input bytes.

Run provider cases A–E separately. Report concrete adapter tests and unchanged cross-provider consumer tests independently. A duplicated consumer does not pass the latter.

Before declaring a pass, record provider, compiler revision, executed fixture and strongest verified
stage. Memory, scripted and wrapper clients are the first gate. File, TCP and subrange checks are
conditional on their respective capabilities. No runtime conformance is claimed by these vectors.

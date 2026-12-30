# IO.Transfer · one exact-transfer algorithm for every provider

18 December 2026 · Wave 2 review candidate · [Acceptance tests](IO-TRANSFER-TESTS.md) · [IO contract](IO.md)

Oberon-07z has no generics. A library cannot accept unrelated provider records
through one VAR parameter. IO.Transfer solves the problem the other way round.
It holds the exact-transfer **algorithm** as a small state machine over
integers. Each provider module drives it with its own ReadSome or WriteSome.
Every provider shares the transfer rules, progress accounting, suspension,
resumption, cancellation and call budget. None of them stores the others,
a procedure or an array.

## The pump

A provider module adds six procedures around its primitive. The body is the
same four statements in every module. Only the primitive call changes.

```oberon
PROCEDURE ReadTransfer*(VAR p: Provider; VAR dst: ARRAY OF BYTE;
                        VAR t: Transfer.State; VAR n: INTEGER): INTEGER;
VAR start, count, got, status: INTEGER;
BEGIN
  Transfer.Resume(t, Transfer.Read, LEN(dst));
  WHILE Transfer.Next(t, start, count) DO
    status := ReadSome(p, dst, start, count, got);
    Transfer.Step(t, status, got)
  END;
  RETURN Transfer.Finish(t, n)
END ReadTransfer;
```

ReadExactRange is Begin then ReadTransfer on a local State. ReadExact passes
(0, LEN(dst)). The write side mirrors it. The library supplies these pumps:

| Module | Primitive extra arguments | Exact procedures |
|---|---|---|
| IO.Memory | Source or Sink plus the caller's storage array | ReadSome, WriteSome, ReadExact, ReadExactRange, ReadTransfer, WriteAll, WriteAllRange, WriteTransfer |
| IO.Buffered | Buffer plus its ring storage | ReadExact, ReadExactRange, ReadTransfer, WriteAll, WriteAllRange, WriteTransfer |
| IO.Files | File | ReadExact, ReadExactRange, ReadTransfer, WriteAll, WriteAllRange, WriteTransfer. See [WriteAllRange](#iofileswriteallrange) |

A third-party provider writes the same pump in its own module. The test
suite's Counting package does exactly that and has no access to private state.

## State machine

```oberon
CONST Read* = 1; Write* = 2;
TYPE State* = RECORD (* coordinates and counters only *) END;

PROCEDURE Begin*(VAR t: State; direction, size: INTEGER; part: Bytes.Range): INTEGER;
PROCEDURE Limit*(VAR t: State; calls: INTEGER): BOOLEAN;
PROCEDURE Resume*(VAR t: State; direction, size: INTEGER);
PROCEDURE Next*(VAR t: State; VAR start, count: INTEGER): BOOLEAN;
PROCEDURE Step*(VAR t: State; status, n: INTEGER);
PROCEDURE Finish*(VAR t: State; VAR n: INTEGER): INTEGER;
PROCEDURE Cancel*(VAR t: State): BOOLEAN;
PROCEDURE Active*(t: State): BOOLEAN;
PROCEDURE Done*(t: State): INTEGER;
PROCEDURE Rest*(t: State; VAR part: Bytes.Range);
```

Every status is an IO status. Read and Write are local direction tags.

- **Begin** validates part against size, the length of the transfer array.
  It returns Ok or InvalidRange and fully initializes t either way. An invalid
  direction is InvalidRange. A refused State makes no provider call.
- **Resume** starts a round. It needs the direction and the same array
  length as Begin. A mismatch or a never-begun (zero) State refuses the
  round. Finish then reports InvalidRange with n = 0 and t keeps its progress.
  A suspended transfer becomes active again.
- **Next** offers the untransferred suffix (start + done, count − done).
  It returns FALSE once complete, stopped, cancelled or out of calls.
  It is idempotent until Step.
- **Step** consumes one provider outcome. It applies the [primitive contract](IO.md#primitive-contract)
  in one place:

| Provider reports | Effect on t |
|---|---|
| Ok with 1 ≤ n ≤ offered count | done += n. Continue |
| Ok with n = 0 | Stop with NoProgress |
| n < 0, n > offered count, or a stop with n ≠ 0 | Stop with ProviderError. The count is not trusted |
| End on a write, NoSpace on a read, Truncated, Busy with n ≠ 0, any unknown code | Stop with ProviderError |
| WouldBlock, NoSpace (write), Busy, InvalidRange | Suspend. The suffix stays and Resume retries it |
| End (read), Closed, Failed, NoProgress, ProviderError | Latched stop. Later rounds make no provider call |
| Step without an offered request | ProviderError, unless a stop is already latched |

- **Finish** ends the round. n is the confirmed progress since Resume.
  The result is Ok only when the whole request is complete. End becomes
  Truncated when the transfer has any progress, including progress from
  an earlier round. Busy with Active(t) means the round hit its call
  limit and the suffix is still pending. A second Finish reports n = 0.
- **Cancel** abandons an unfinished transfer. It returns TRUE if a suffix
  was abandoned. Later rounds report Closed without a provider call.
  Done and Rest stay readable. Cancel of a complete, stopped, zero or
  invalid transfer returns FALSE and changes nothing.
- **Active** is TRUE while a later round can still make progress.
  **Done** is total confirmed progress. **Rest** is the unsent or unread
  suffix in the coordinates of the original array.

## Bounded work

Next and Step are constant time. IO.Transfer never loops, allocates or
calls a provider itself. In a round:

1. Every provider call either advances done by at least one byte or ends
   the round. A positive request of N bytes therefore takes at most N calls.
   A complete request is never probed again.
2. Limit(t, k) caps a round at k provider calls. The round then returns Busy
   and Active(t) stays TRUE. This bounds work per event-loop turn while
   keeping exact semantics. A fresh Begin is unlimited.
3. A zero request or a refused round makes no provider call.

The Scale case proves 1000 one-byte calls for 1000 bytes, and 15 rounds of
at most 10 calls for 143 seven-byte calls.

## Ownership of partial transfers

- **The caller owns t and the array.** t holds no array reference. The array
  is an argument of every round. Resume checks only its length. Passing a
  different array of the same length is the caller's error. It cannot be
  detected.
- **Accepted bytes are never offered again.** done only grows, by validated
  counts. Every suspension has n = 0, so no progress is lost or repeated.
- **Suspension keeps the suffix intact.** After WouldBlock, NoSpace or Busy,
  the caller waits for readiness, space or connection, then calls the same
  pump with the same t. For writes, the bytes in Rest(t) must stay unchanged
  until then.
- **Stops are terminal for the transfer, not the provider.** Failed, Closed,
  End, NoProgress and ProviderError latch in t. The provider keeps its own
  diagnostic, such as IO.Files.Reason. Never retry uncertain effects
  automatically.
- **Cancellation is local.** It never closes, flushes or seeks the provider.
  The confirmed prefix and Rest describe exactly what happened. The owner
  decides about the unsent bytes.

The stateless forms (ReadExactRange, WriteAllRange) use a fresh State per call.
They therefore match [IO.md](IO.md#exact-transfer-and-retry) exactly. After
WouldBlock, the caller advances its own range by n. A later suffix call that
sees End reports End, because it cannot know about earlier progress. A
**kept** State remembers the field, so the same script reports Truncated.

## Providers

### IO.Memory

```oberon
TYPE Source* = RECORD (* live, position *) END;
     Sink* = RECORD (* limit, used *) END;
PROCEDURE InitSource*(VAR s: Source; live: INTEGER): BOOLEAN;
PROCEDURE InitSink*(VAR k: Sink; limit: INTEGER): BOOLEAN;
PROCEDURE Offset*(s: Source): INTEGER;
PROCEDURE Used*(k: Sink): INTEGER;
PROCEDURE ReadSome*(VAR s: Source; storage: ARRAY OF BYTE; VAR dst: ARRAY OF BYTE;
                    start, count: INTEGER; VAR n: INTEGER): INTEGER;
PROCEDURE WriteSome*(VAR k: Sink; VAR storage: ARRAY OF BYTE; src: ARRAY OF BYTE;
                     start, count: INTEGER; VAR n: INTEGER): INTEGER;
```

A Source serves storage[0, live). Exhaustion gives End. It never reads the
stale tail beyond live. A Sink accepts into storage[0, limit). Short writes
commit. A full sink gives NoSpace on the next positive request. Like
IO.Buffered, the storage array is an argument of every call and is never
stored. Keep it distinct from the transfer array. live > LEN(storage) or
limit > LEN(storage) is InvalidRange. A negative extent at Init returns
FALSE and leaves the cursor unchanged. The original Read and Write are
unchanged.

### IO.Buffered

The ring's ReadSome and WriteSome copy one contiguous span. A wrapped extent
takes two calls. An empty ring (read) or full ring (write) is WouldBlock,
and the exact forms suspend with the suffix kept. The ring never reports End.
EOF belongs to its owner.

### IO.Files

Host codes are translated once, inside IO.Files.ReadSome and WriteSome,
through the existing Outcome rules. The pump adds no translation. NoSpace
(StorageFull) is resumable and the suffix is retried after space recovers.
A failed transfer is latched by IO.Files itself, so a later round returns
Failed with n = 0 and makes no host call. Reason(f) keeps the detail.

#### IO.Files.WriteAllRange

WriteAllRange is Begin plus WriteTransfer in Files/Provider.ob, so IO.Files
has one write algorithm. IO.Console.WriteAllRange is the same pump over
Console.WriteSome. The earlier loops behaved like the pump on every tested
vector. One effect is visible: a zero-length or invalid request no longer
reaches WriteSome, so Files.Reason(f) keeps its previous value. Console
output is unaffected, because Console.WriteSome never changes the stream stop
for those requests.

## Shared consumers

A consumer that must work with every provider is written as a state machine
over IO.Transfer and owns its fixed array. The test Frame decoder (U16BE
length plus payload) exposes Begin, Resume, Next, Step and Finish. It is
consumed unchanged by scripted, memory, counting, ring and file providers.
Each one has the same four-line pump. Frame decides that End after a
complete header with a nonempty body is a truncated frame. That decision
belongs to the codec, not IO.

## Not added

Copy, CopyN and Discard are not part of this candidate. The [forward loop](IO.md#forward-one-chunk-with-backpressure)
(A06) and D04 run on a write State with Limit(t, 1). Rest(t) keeps the
unsent suffix, the reader is never called while output is pending, and
failure preserves the unsent bytes. A Copy procedure would need one pump per
**pair** of providers, which is N × M procedures with no generics. A relay
state machine that alternates two States is the strategic shape. No caller
in the tree needs it yet. See the batch report for the recommendation.

## Evidence

The scripted vectors, memory, ring, counting and frame cases run heap-free
(--heap none), with and without -O. The file client runs with
--heap-stats and requires live_records = 0. It runs on the Host.Files in
memory of `test/run.sh memory`, and on the real one with
`test/run.sh disk`. Suites: tests/transfer and test/IO/FileTransferTest.

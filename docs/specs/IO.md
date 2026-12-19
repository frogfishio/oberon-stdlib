# IO · readers and writers

16 December 2026 · Design candidate · [Acceptance tests](IO-TESTS.md)

For bounded line framing over concrete readers see [IO.Lines](IO-LINES.md).
For a managed STRING per line see the [NextText adapters](IO-LINES-TEXT.md).
See [IO.Files](IO-FILES.md) for concrete file operations, bounded loading and replacement.
[IO.Console](IO-CONSOLE.md) proposes borrowed standard streams with checked
byte transfers and one-shot UTF-8 command output.

A reader supplies bytes. A writer accepts bytes. A parser needs only a reader and a formatter needs
only a writer. The owner chooses the source or destination, the storage budget and the lifetime.
A reader can be a file, a bounded memory source, a socket or a decompressor. A writer can be a
memory destination, a file, a socket or an encoder. The same client should work unchanged with each.

## Start with the calls

The following fragments describe proposed Oberon calls. Reader and Writer are **capability names**
in these sketches. They stand for desired behavior. No common provider type has been established. The existing IO.Memory module
retains its two array procedures and their original signatures.

### Read a complete two-byte header

```oberon
status := IO.ReadExact(reader, header, n);
IF status = IO.Ok THEN
  pos := 0;
  ok := Binary.ReadU16BE(header, pos, size)
ELSIF status = IO.End THEN
  FinishStream()
ELSIF status = IO.Truncated THEN
  RejectFrame(n)
ELSE
  HandleReadStop(status, n)
END
```

Here header has exactly two bytes and the call starts at a frame boundary. End means no new frame.
Truncated means part of the header arrived. Once the header announces a nonempty body, even End
before the first body byte means a truncated **frame**. That decision belongs to the codec.

### Send only the live bytes

```oberon
IF Bytes.Prefix(packet, used, live) THEN
  status := IO.WriteAllRange(writer, packet, live, sent)
END
```

A [Buf](BUF.md) capacity can exceed used. This call cannot send its stale tail. For an exact array
or a future bounded argument the shorter call is `IO.WriteAll(writer, packet, sent)`.
A successful write means accepted by this writer. Buffered output may still require a separate
flush and an encoder may require a finish operation.

### Forward one chunk with backpressure

Use a positive-sized scratch array. Initialize pending to (0,0). Each step performs at most one
primitive transfer. Keep scratch and pending together until the pending count reaches zero.

```oberon
IF pending.count > 0 THEN
  status := IO.WriteSome(writer, scratch, pending.start, pending.count, n);
  IF status = IO.Ok THEN
    pending.start := pending.start + n;
    pending.count := pending.count - n
  END
ELSE
  status := IO.ReadSome(reader, scratch, 0, LEN(scratch), n);
  IF status = IO.Ok THEN
    pending.start := 0;
    pending.count := n
  END
END
```

On WouldBlock the caller waits for the relevant side. Do not refill scratch while output remains.
An input End with no pending bytes finishes the transfer. Preserve the unsent range on a write
failure so the owner can report or recover it. This is the reference loop for a future copy helper.

## Public surface

Only ReadSome and WriteSome are provider operations. The other four are shared library algorithms.
All buffer positions and counts use zero-based byte units. The last parameter is an output on every
return, including errors. Its initial value is irrelevant.

```oberon
PROCEDURE ReadSome*(VAR r: Reader; VAR dst: ARRAY OF BYTE;
                    start, count: INTEGER; VAR n: INTEGER): INTEGER;
PROCEDURE WriteSome*(VAR w: Writer; src: ARRAY OF BYTE;
                     start, count: INTEGER; VAR n: INTEGER): INTEGER;

PROCEDURE ReadExact*(VAR r: Reader; VAR dst: ARRAY OF BYTE; VAR n: INTEGER): INTEGER;
PROCEDURE WriteAll*(VAR w: Writer; src: ARRAY OF BYTE; VAR n: INTEGER): INTEGER;
PROCEDURE ReadExactRange*(VAR r: Reader; VAR dst: ARRAY OF BYTE;
                         part: Bytes.Range; VAR n: INTEGER): INTEGER;
PROCEDURE WriteAllRange*(VAR w: Writer; src: ARRAY OF BYTE;
                        part: Bytes.Range; VAR n: INTEGER): INTEGER;
```

Whole calls delegate to the range form with (0,LEN). Range calls take the range by value.
A primitive takes start and count directly so a reader can fill unused space at the end of a buffer.
No operation changes a caller's live length or range implicitly. Output n is progress during **this call**.
Check status before deciding whether to retry. Always account for n before changing storage.

### Primitive contract

1. Validate coordinates against LEN using [Bytes.ValidRange](BYTES.md) before touching the provider.
   An invalid range returns InvalidRange and n = 0. A valid zero request returns Ok and n = 0
   without probing the provider, including at end or after logical close. This rule concerns valid
   endpoint objects only. It never permits use of an expired reference.
2. For a positive request, make one provider call. Ok requires 1 ≤ n ≤ count. Reads initialize only
   the returned prefix at start. Writes accept exactly that prefix once, in order. Short success is
   ordinary progress. Never infer EOF from a short transfer. No byte outside the request may be read
   or written. A writer may inspect the offered range, so the entire offered range must be initialized.
3. A primitive stop reports n = 0 and leaves the transfer buffer unchanged. If a backend reports bytes
   and an accompanying terminal condition, return the bytes as Ok first. Preserve the terminal
   condition in endpoint state for the next positive request. Never lose a nonrepeatable error.
   When the condition is only temporary readiness, recheck on the next call.
4. A provider reporting Ok with zero progress for a positive request is faulty. Stop with NoProgress.
   A negative or excessive count, nonzero count with a stop, or an outcome invalid for the direction
   is a ProviderError. Never retry automatically or trust the offending count. Retire a faulty adapter
   if external effects are uncertain. A wrapper cannot undo an external write or a provider contract violation.

| Named status | Meaning | Applies to |
|---|---|---|
| Ok | Progress, completed request or valid zero request | Both |
| End | Logical input exhausted, no new byte this call | Reads |
| Truncated | End after a nonempty incomplete exact read | Exact reads only |
| WouldBlock | Wait for readiness or completion before retry | Both |
| NoSpace | Bounded destination has no space for further output | Writes |
| Closed | Requested direction has been closed locally | Both |
| Failed | Provider error. Preserve adapter-specific diagnostic detail on the endpoint. | Both |
| InvalidRange | Request lies outside the supplied array | Both |
| NoProgress | Positive request returned success without progress | Both |
| ProviderError | Invalid provider response, continuation unsafe | Both |

Compare named constants. Numeric assignments depend on the compiler's exported-constant contract.
End is stable until an owner explicitly repositions or resets a source. TCP peer half-close
gives End for reads and leaves writes available. Broken output is Failed or locally Closed.
Datagrams have boundaries and valid zero-length messages. Keep them in Net.UDP.

### Exact transfer and retry

Preflight once. Repeatedly issue Some on the untransferred suffix. Every successful step shrinks
that suffix. On completing the requested count return Ok immediately, without probing for another
byte, flushing or closing. Stop at the first other outcome. Report the sum of successful counts,
including on failure. Map End to Truncated only when this exact call already read at least one byte.
A full destination followed by NoSpace is impossible for the same completed request because no
extra probe occurs. A positive request of N bytes makes at most N provider calls with valid progress.

For a retry after WouldBlock, advance start by n, reduce count by n and retain any accumulated total.
Never reissue the original transfer. If a later suffix call returns End with zero bytes after an earlier
partial call, the enclosing record is truncated. The suffix call cannot infer the earlier progress.
Exact calls may block with blocking endpoints. Event-loop tasks should use Some with explicit budgets.
No IO call spins, sleeps for readiness or silently starts an asynchronous task.

[IO.Transfer](IO-TRANSFER.md) implements these rules once for every provider. It is in the working
tree, under review.

## Provider and ownership boundary

Apply the live-owner contract to any provider with host state, including its wrappers and buffered data.

**Oberon-07z boundary.** The six operations above specify observable behavior. Their shared
Reader and Writer parameters remain illustrative. Start with concrete records passed by VAR to
module procedures. A provider-specific module can implement ReadSome or WriteSome and reuse
ordinary transfer bookkeeping across adapters. No generic consumer syntax is assumed.

A wrapper can contain a concrete provider by value. Pass that field by VAR to update it in place.
A separate original record does not automatically reflect those updates. Keep caller-owned arrays
as separate call arguments or let a memory provider own a fixed array.

The specification review separates procedure-parameter forwarding
from the harder problem of accepting unrelated provider state types. Until that is solved, keep
the one-client goal as a design test and avoid promising an extensible IO.Reader type.
IO.Transfer shares the algorithm instead of a provider type. The working-tree IO.Memory Source and
Sink borrow their storage on every call rather than owning a fixed array.

| Adapter | Owns or borrows | Required mapping |
|---|---|---|
| Memory reader | Record owns a fixed array, live count and position | Limit reads to the live range. Exhaustion gives End. No stored local array reference. |
| Memory writer | Record owns bounded storage and position | Commit short writes. A full destination gives NoSpace on the next positive request. |
| Files and console | File owner closes once. Standard streams are borrowed. | Separate EOF, local close and failure. Keep opening modes and error detail in their modules. |
| TCP | One connection owner, separate read and write permissions | Share connection state, preserve half-close and map temporary unavailability to WouldBlock. |
| Filters | Own the inner provider by value and any private buffering | Report accepted input bytes, retain pending output safely and expose explicit finish or flush when needed. |

Do not infer a valid extent from the capacity of a memory reader. Existing IO.Memory.Read fills a
destination from index zero and IO.Memory.Write takes a prefix of its source. Neither alone expresses
all offset and live-limit cases. Use checked range transfers for these cases. Keep existing direct
calls, zero-count semantics and whole-array overlap behavior compatible. A stream transfer buffer
must be separate from the endpoint's mutable backing state unless a specific adapter documents more.

One logical owner serializes operations on each mutable cursor. Never duplicate an endpoint by copying
its cursor or handle implicitly. A helper cannot close, seek, flush or take ownership. A buffered reader
must remain the sole consumer of its upstream stream while it owns unread bytes. No caller transfer
array may escape a completed call. An asynchronous backend must arrange independent storage or prove
a safe lifetime through completion before using this boundary.

## First release criteria

Start with a scripted source and sink, then a live-prefix memory source and bounded sink. Run the
same transfer vectors on both. Separately test whether the same client source can consume both
and a third-party counting wrapper. Require
bounded working storage and no hidden allocator in the core algorithms. Verify native behavior
with the actual compiler. Add files and loopback only after host intrinsics exist. Leave public
Copy, buffering, seeking, line framing, deadlines and cancellation to separate designs with their
own state and recovery rules.

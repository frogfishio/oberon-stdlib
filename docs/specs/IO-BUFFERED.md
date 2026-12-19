# IO.Buffered

Use a separate Buffer and caller-owned byte array for each direction of
a connection. The ring stores four integers and never retains an array
reference. There is no allocation, compaction, growth or hidden I/O.
A stalled reader or writer keeps its exact position until the caller
reports progress. EOF belongs to the underlying stream.

## Direct windows

With B imported as IO.Buffered, declare b as B.Buffer, data as a fixed
positive-length ARRAY OF BYTE and part as Bytes.Range. Call B.Init(b, data)
once. Reinitializing discards queued data. Keep one authoritative cursor
paired with that same array for its lifetime. A copy of the cursor alone
cannot snapshot the bytes.

- Pending(b) counts live bytes. Available(b) counts all free bytes.
- Writable(b, part) returns IO.Ok with the first contiguous free span.
  Write into it, then Commit(b, n) to publish only the initialized prefix.
- Readable(b, part) returns IO.Ok with the first contiguous live span.
  After a parser or transport accepts n bytes, Consume(b, n) retires them.
- Either span can be shorter than the total at a wrap. Empty reads and
  full writes return IO.WouldBlock and preserve part. Uninitialized
  buffers return IO.Closed. Reacquire a range after cursor changes.
- Commit and Consume accept zero through the current span length.
  Invalid counts return FALSE and preserve the cursor. Never commit
  uninitialized bytes. Commit and Consume validate length, not contents.

For a socket read, request a writable span and pass its start and count
directly to Net.TCP.ReadSome. Commit only the reported progress. For
a socket write use Readable, Net.TCP.WriteSome and Consume. Leave the
cursor unchanged on would-block. Suspend read interest when the input
ring is full and resume after the parser consumes bytes. Register write
interest only while output remains. Drain buffered input before declaring
a truncated message at EOF. Bound transfers per scheduling turn.

## Copying helpers

ReadSome(b, storage, dst, start, count, n) and WriteSome(b, storage, src,
start, count, n) copy at most one contiguous span. Keep the transfer array
disjoint from storage. The range refers to dst or src. Advance the caller's
offset by n alone. A valid zero request succeeds even at empty or full.
An invalid range or wrong storage length returns IO.InvalidRange. Every
non-success reports zero progress and leaves data and cursor unchanged.

## Acceptance

Run `bosun buffered` at the repository root (arguments as in the [README](../../README.md#running-the-tests)). The native public client runs with the heap disabled at
both optimization levels. It checks one-byte capacity, invalid and
oversized ranges, output preservation, empty and full backpressure,
partial progress, an unread suffix across wrap, and 10,000 ordered bytes
through a seven-byte ring under mismatched producer and consumer rates.

The tcp suite also hands ring windows directly to Net.TCP on IPv4 and
IPv6 loopback. It fills a five-byte ring, drains at most two bytes at a
time, resumes reads after backpressure and checks all nine echoed bytes.

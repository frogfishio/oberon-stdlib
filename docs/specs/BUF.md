# Buf · bounded byte construction

17 December 2026 · All eight operations written · Native checks pending · [Acceptance tests](BUF-TESTS.md)

Build a sequence in a caller-owned byte array. Pass the array and its live length together.
Every append either fits in full or leaves every byte and the length unchanged.
This design needs only call-scoped arrays. It keeps the old buffer's useful behavior without
depending on its arena handles, four-byte metadata header or 32-bit capacity limit.

## Start here

```oberon
VAR packet: ARRAY 256 OF BYTE; used: INTEGER; ok: BOOLEAN;
    ping: ARRAY 4 OF BYTE;
BEGIN
  ping[0] := 112; ping[1] := 105; ping[2] := 110; ping[3] := 103;
  used := 0;
  ok := Buf.Append(packet, used, ping) & Buf.AppendByte(packet, used, 10)
END
```

The explicit byte array avoids assuming a STRING converts to a byte view. To require the whole line to fit atomically, use AppendPair with the
payload and a one-byte newline array. Two calls commit independently.

| Question | Answer for a fixed buffer |
|---|---|
| How do I start or clear it? | Set used to zero. No tail initialization or erasure is implied. |
| How long is it? | used |
| What is its capacity? | LEN(packet), in bytes |
| How much room remains? | Buf.Available(packet, used) |
| How do I read it? | Bytes.Prefix(packet, used, live) yields a checked range. Pass packet and live to a reader. |
| How do I keep a snapshot? | Buf.CopyOut(packet, used, saved) into distinct storage. Retain the returned count. |
| How do I retain managed BYTES? | [Bytes.Freeze(packet, used, value)](BYTES-INTEROP.md) when supported. This explicit operation may allocate. |

The same INTEGER can be the position of a [Binary](BINARY.md) writer or [UTF8](UTF8.md) encoder.
A record containing only a second length would create two positions to synchronize. An application
can group a fixed array and used in its own record without storing a view. Copying used alone gives
an independent integer, never a live alias to the buffer length. Keep one authoritative length per owner.

## Public interface

```oberon
PROCEDURE Available*(data: ARRAY OF BYTE; used: INTEGER): INTEGER;

PROCEDURE AppendByte*(VAR dst: ARRAY OF BYTE; VAR used: INTEGER;
                      value: BYTE): BOOLEAN;
PROCEDURE Append*(VAR dst: ARRAY OF BYTE; VAR used: INTEGER;
                  src: ARRAY OF BYTE): BOOLEAN;
PROCEDURE AppendRange*(VAR dst: ARRAY OF BYTE; VAR used: INTEGER;
                       src: ARRAY OF BYTE; part: Bytes.Range): BOOLEAN;
PROCEDURE AppendPair*(VAR dst: ARRAY OF BYTE; VAR used: INTEGER;
                      first, second: ARRAY OF BYTE): BOOLEAN;
PROCEDURE AppendParts*(VAR dst: ARRAY OF BYTE; VAR used: INTEGER;
                       first: ARRAY OF BYTE; a: Bytes.Range;
                       second: ARRAY OF BYTE; b: Bytes.Range): BOOLEAN;

PROCEDURE Truncate*(VAR dst: ARRAY OF BYTE; VAR used: INTEGER;
                    length: INTEGER): BOOLEAN;
PROCEDURE CopyOut*(src: ARRAY OF BYTE; used: INTEGER;
                   VAR dst: ARRAY OF BYTE): INTEGER;
```

The destination and advancing length come first for mutations, matching Binary.Write.
CopyOut takes the source buffer first, following Bytes.Copy. All input sizes and results count bytes.
No operation appends 0X implicitly. A zero byte inside a payload is ordinary data.

### Invariants and failure behavior

- A valid buffer has 0 ≤ used ≤ LEN(data). The owner guarantees that the first used bytes have been
  initialized. The unused tail is outside the live payload, even when zero-initialized. A plausible but incorrect used value cannot be
  detected by bounds checks. Never expose the tail as input.
- Available returns capacity minus used or -1 for an invalid length. It never reads payload bytes.
  Truncate accepts only 0 through used. It shortens the live prefix without modifying any byte.
  FALSE leaves the length unchanged. Truncate cannot reveal old contents by growing the buffer.
- AppendByte appends exactly one byte. Append consumes the entire supplied input. AppendRange consumes
  only the selected interval. AppendPair appends two complete inputs in argument order. AppendParts
  accepts two checked intervals and preserves their order, including when they share a source.
- All append calls return TRUE on success and update used once. Validate used, all source ranges and
  total available capacity before the first store. Return FALSE for any invalid input or insufficient
  room. Validate empty intervals too. A valid empty append succeeds even when full.
- Use Bytes.ValidRange for each interval. After validating used, compute room = LEN(dst) − used.
  Require a.count ≤ room before checking b.count ≤ room − a.count. Never evaluate unchecked sums.
  Do not read either payload until all checks pass. Only the newly appended interval may change.
- CopyOut returns used on success. Copy exactly the live prefix to destination offset zero and preserve
  the old tail. Return -1 on invalid used or insufficient destination capacity, leaving all bytes alone.
  Copying zero bytes succeeds without reading the source. The source and its length never change.
- Writable byte storage must be distinct from all source backing storage, even for future slices.
  This is a caller precondition. Read-only inputs may share storage, subject to compiler confirmation.
  Use Bytes.Move for in-place compaction. A read-only view sees writes made by its owner.
- No heap allocation, stored references, payload-sized temporaries or automatic growth. Available,
  Truncate and AppendByte take constant work. Other calls take linear work in the bytes transferred
  with constant additional storage. Atomicity covers recoverable call failures in sequential execution.
  It makes no guarantee about concurrent writers, external I/O or arbitrary traps.

## Client walkthroughs

### Append one complete length-prefixed frame

```oberon
pos := 0;
ok := Binary.WriteU16BE(header, pos, LEN(payload))
      & Buf.AppendPair(packet, used, header, payload)
```

Here header is exactly two bytes and payload is an exact-length array. A length above 65535
fails before Buf runs. If only the header fits, the packet and used stay unchanged. Earlier
frames remain readable. This guarantee comes from one AppendPair, never from resetting used
after a failed second append. The codec owns byte order, framing and application size limits.

### Format a setting without copying stale digits

```oberon
n := Wire.Decimal(digits, port);
ok := Bytes.Prefix(digits, n, number)
      & Bytes.Prefix(label, LEN(label), key)
      & Buf.AppendParts(packet, used, label, key, digits, number)
```

Import Wire := IO.Fmt. Here label contains exactly the five bytes of port=. If formatting fails, Prefix rejects -1.
If the result is 42 in a 20-byte array, only two digits are appended. When bounded subranges
land, AppendPair can accept those subranges directly. AppendParts also provides recoverable
validation for callers handling external coordinates.

### Reuse after a partial write

If a sink accepted sent bytes, first establish 0 ≤ sent ≤ used ≤ LEN(packet).
Move the remaining used − sent bytes from offset sent to zero with Bytes.Move. Update used only
after the move succeeds. Rebuild any saved ranges. A zero-byte transfer alone cannot signal EOF.
Keep a separate read offset for repeated short writes to avoid moving the tail on every retry.

## Allocation design gate

This fixed-capacity API is independent of the allocation schedule.
An owning Buffer is a separate future proposal. Before publishing it, resolve the following.

| Decision | Required evidence |
|---|---|
| Runtime-sized storage | A checked, caller-limited allocation can expose writable bytes to the same append logic without copying the whole object. |
| Ownership and assignment | Define whether copies share length and storage, own independent copies or are forbidden. Never share payload while silently duplicating the live length. |
| Retained views | Establish how lifetime, growth, owner writes and invalidation interact. Do not keep call-scoped views in a record. |
| Capacity and exhaustion | Keep fixed mode available. Any growable mode needs an explicit ceiling, checked growth and preserved data on failed growth. |
| Release | Confirm whether release exists, who owns it and what stale aliases do. Do not assume FREE, arenas or automatic reclamation. |

Defer raw writable reservations, public Commit, implicit growth and general scatter/gather until
real clients and storage rules justify them. A public Commit must never publish unwritten bytes.
For now a caller can compose checked scalar writers directly and use the pair operations when
two fragments must commit together. Review the need for AppendParts once subranges are usable.

# Bytes · immutable values and live buffers

18 December 2026 · Implemented managed bridge · [Acceptance cases](BYTES-INTEROP-TESTS.md) · [Array API](BYTES.md)

**Use one parser per operation.** Keep its read-only input as ARRAY OF BYTE. For immediate work
prefer a call-scoped borrow when supported. For independent retention use an explicit snapshot.
For mutable storage use a checked copy. No writable alias may ever reach immutable BYTES.

| Caller has | Caller needs | Recommended operation | Payload cost |
|---|---|---|---|
| Fully live array | Independent BYTES | BYTES(array) | Snapshot of the entire extent |
| Partially filled array or Buf | Independent BYTES | M.Freeze(data, used, value) | Snapshot of exactly used bytes |
| Field inside a live prefix | Independent BYTES | M.FreezeRange(data, used, part, value) | Snapshot of exactly part.count bytes |
| BYTES | Existing read-only array operation | Direct argument binding, conditional on language support | Require no payload copy |
| BYTES | Writable array or bounded work area | M.CopyFrom(value, part, dst, dstStart) | Exactly part.count bytes copied |
| Array | Another array or overlapping region | Existing Bytes.Copy or Bytes.Move | Exact checked transfer |
| Arena block | Independent value | Checked copy-out, then Freeze on the actual count | Bounded staging plus owned result |

These are binary operations. Every byte, including zero and malformed UTF-8, survives. No
terminator, validation, decoding or normalization. Use [Text.Encode and Text.Decode](TEXT.md)
at an explicit text boundary. A literal tagged bytes would produce a fixed array under the
proposed registry, distinct from a BYTES value.

Import `Bytes, M := Bytes.Managed`. The separate module keeps heap-free
imports of Bytes and Binary valid on both compiler builds. The managed
operations use M.Ok, M.InvalidRange (equal to Bytes.InvalidRange) and
M.TooLarge. There is no implicit conversion of BYTES into writable storage.

## Three callers

### Save exactly the current read

```oberon
IF ioStatus = IO.Ok THEN
  savedStatus := M.Freeze(scratch, n, saved);
  IF savedStatus = M.Ok THEN Deliver(saved) END
END
```

Assume the read started at zero and n is the resulting live count. If the array previously held
12 34 AB CD and now starts with 00 02, saved contains only 00 02 for n = 2. Refilling scratch
cannot change saved. With an accumulating [Buf](BUF.md) use the total used count, never the
latest increment. For a read into an isolated nonzero interval without a live prefix, use an
exact subrange when available or copy precisely that interval into separate scratch first.

### Inspect a field in a large retained document

```oberon
part.start := offset;
part.count := 4;
IF M.CopyFrom(document, part, header, 0) THEN
  pos := 0;
  IF Binary.ReadU32BE(header, pos, size) THEN AcceptSize(size) END
END
```

Here document is the BYTES result of [Files.ReadAll](IO-FILES.md), and header is ARRAY 4 OF BYTE.
Only four bytes cross into mutable storage. A failed copy preserves header. Never parse the old
header after FALSE. No allocation proportional to the document is required. With the proposed
read-only binding the same parser can use the document directly.

```oberon
pos := offset;
IF Binary.ReadU32BE(document, pos, size) THEN AcceptSize(size) END
```

This second spelling is a language acceptance target. It requires no Binary.ReadU32BEBytes variant.
The first call advances a scratch-relative position to four. The second advances the original
document position by four. Preserve the source base when reporting a scratch-relative diagnostic.

### Retain a field before the parser advances

```oberon
IF Bytes.Prefix(scratch, used, live) THEN
  IF Bytes.CutByte(scratch, live, 61, key, field) = Bytes.Found THEN
    status := M.FreezeRange(scratch, used, field, saved);
    IF status = M.Ok THEN KeepValue(saved) END
  END
END
```

For the seven live bytes of "key=a=b", the retained value is 61 3D 62 in hex. For "key="
it is empty. Missing delimiter and empty value remain distinguishable. A range measured in the
old buffer must be discarded after refill even when its coordinates still fit.

## Bytes.Managed API

```oberon
PROCEDURE Freeze*(src: ARRAY OF BYTE; used: INTEGER; VAR value: BYTES): INTEGER;
PROCEDURE FreezeRange*(src: ARRAY OF BYTE; used: INTEGER; part: Bytes.Range;
                       VAR value: BYTES): INTEGER;
PROCEDURE CopyFrom*(src: BYTES; part: Bytes.Range;
                    VAR dst: ARRAY OF BYTE; dstStart: INTEGER): BOOLEAN;
```

Range is the existing Bytes.Range. Keep the existing allocation-free array procedures unchanged.
Freeze is the ordinary prefix call. It delegates to FreezeRange with (0, used). Supplying used
separately from part prevents a stale field in the unused tail from passing a capacity check.
The caller establishes a genuinely live prefix. No coordinate check can detect stale content
at a still-valid offset. Never guess used from a NUL byte.

### Freeze and FreezeRange

1. Require 0 ≤ used ≤ LEN(src). Then require Bytes.ValidRange(used, part.start, part.count).
   Reject invalid input with the existing Bytes.InvalidRange before allocation or payload access.
   Validate empty intervals too. Never add unchecked coordinates.
2. If the selected length cannot be represented by the target's managed BYTES, return M.TooLarge.
   Check only the selected count against this limit. No implicit truncation. Runtime storage exhaustion
   needs its own policy. It cannot be reported as an invalid range or an invented size limit.
3. Set value once to the exact selected bytes in order and return M.Ok. Empty input replaces an
   old value with empty BYTES. The new value is independent of all later writes, scope exit and
   arena invalidation. Previous holders of the old value remain valid. On recoverable failure preserve
   value and the entire source. Ok is zero and TooLarge is distinct from InvalidRange.
4. Target linear work in selected count, constant auxiliary space beyond the result and no reference
   to unused source storage. Do not copy the full array then trim, or repeatedly concatenate singleton
   values. A tiny field must not pin a large mutable buffer. Physical sharing is allowed only when
   independence, cost and lifetime are proven.

### CopyFrom

Check Bytes.ValidRange(LEN(src), part.start, part.count) and the matching destination interval
using LEN(dst), dstStart and part.count. On either failure return FALSE before writing anything.
On success write each selected byte starting at dstStart, then return TRUE. Zero count at valid
ends succeeds. Preserve all other bytes and the source. No cursor moves and no length is inferred.
part.count is the exact committed count. Never use a potentially trapping whole-value assignment
as a substitute for the preflight.

The operation mirrors Bytes.Copy. A single refusal means the requested exact copy was impossible.
A caller needing to distinguish the side can preflight its own range with ValidRange. Draft §5.3
indexing produces INTEGER in 0 through 255, so a validated loop can store each value into BYTE.
Use constant auxiliary space and work proportional to count. No full-size temporary or hidden heap
allocation. Verify that indexing is efficient on the target representation.

## Read-only binding and lifetimes

Propose one argument rule for the language definition.
A BYTES expression may satisfy a read-only ARRAY OF BYTE formal for the dynamic extent of a call.
Evaluate once, keep that exact value alive through nested forwarding and release the temporary
holding only after the last use. LEN is exact. The first index is zero. No mutable array, object
layout, raw address or persistent view is exposed. A writable VAR array parameter must reject BYTES.

Replacing the caller's BYTES variable during the call must leave the selected immutable value
available. This differs from a read-only view of mutable storage, which can observe owner writes.
Reject escaping a borrow into a record, return value, delayed operation or asynchronous queue.
Passing an owned BYTES value through a BYTES parameter remains legal. Its lifetime follows the
ownership contract.

A whole BYTES argument plus a Range retains document coordinates. A borrowed subrange has its own
zero origin. Validate it against its immediate parent, including empty end positions. Add the base
only to a nonnegative diagnostic after checking arithmetic. A checked copy into scratch at dstStart
maps scratch offset i back to part.start + (i − dstStart) inside the copied interval. Preserve -1.

## Integration choices

- **Buf and IO.** For an owned payload, preflight the current used count and call CopyFrom into
  the free suffix. Advance used only on success. With binding, existing Buf.AppendRange or
  IO.WriteAllRange can read BYTES directly. A stream can stop after a prefix. Preserve the
  unaccepted suffix and never confuse a successful snapshot with a successful write.
- **Memory lines.** Retain the original BYTES. Refill the fixed chunk with CopyFrom, selecting
  at most the smaller of chunk capacity and remaining length. Advance the source only on success.
  Exhaustion supplies final input. A refused internal copy is an adapter invariant failure, never EOF.
- **Arena.** Validate owner, lifetime and block extent before copy-out, even for empty ranges.
  Stage an exact block interval into independent scratch, then Freeze that prefix. Preserve the
  previous managed value on either failure. A future direct block snapshot must prove the same
  checks and independence. Defer zero-copy block borrows until reset and release during a borrow
  are prevented. Never present an arena block as a permanent BYTES holder.
- **Text and literals.** Keep STRING, CSTRING and BYTES separate. No implicit UTF-8 conversion
  or tag is needed here. Text.Decode remains the checked whole-value entry point. Do not duplicate
  the byte-array search, field parser and wire decoder families for immutable inputs.

## Current implementation and remaining language work

Both compilers accept BYTES(array) for whole arrays. For partial selections,
[Bytes.Managed](../../src/Bytes/Managed.ob) builds an equivalent
exact snapshot from 512-byte blocks and at most nine smaller arrays whose
sizes sum to the remainder. Scratch totals 1023 payload bytes. The sole
accumulator reference is transferred before each concatenation so the
runtime can reuse capacity. Heap growth may temporarily hold both old and
new allocations. No allocation is sized from the unused source suffix.

A native range constructor could remove staging and intermediate managed
values. Direct read-only binding remains a separate language request.
CopyFrom remains useful for intentional writes even with that support.

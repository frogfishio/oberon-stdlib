# Arena · bounded temporary byte storage

18 December 2026 · Standard library contract · [Acceptance cases](ARENA-TESTS.md)

An arena keeps many byte fields that expire together under one explicit
byte budget. A **Handle** names a live owner. A **Block** names one
allocation within that owner's current lifetime. Neither exposes an
address, and no client can construct a block. Every operation checks
owner identity, block identity and both intervals before the first byte
moves. All positions and counts are zero-based byte units.

## Reserve and fill a frame

A reply encoder keeps two request fields across scratch reuse, then
reserves a frame whose size depends on the request and fills it in place.
The complete client is `tests/arena/frame/Main.ob`.

```oberon
PROCEDURE Encode(VAR h: A.Handle; key, value: A.Block; type: BYTE;
                 VAR frame: A.Block): INTEGER;
VAR klen, vlen, size, status: INTEGER; head: ARRAY Head OF BYTE;
BEGIN
  klen := A.Length(h, key); vlen := A.Length(h, value);
  IF (klen < 0) OR (vlen < 0) THEN status := A.InvalidBlock
  ELSIF klen > KeyWidth THEN status := A.InvalidRange
  ELSIF vlen > A.Available(h) - Body THEN status := A.Full
  ELSE
    size := Body + vlen;
    status := A.Alloc(h, (size + 7) DIV 8 * 8, frame);
    IF status = A.Ok THEN
      Header(head, size - 4, type);
      ASSERT(A.Write(h, frame, 0, head, 0, Head) = A.Ok);
      ASSERT(A.Fill(h, frame, Head, KeyWidth, Space) = A.Ok);
      ASSERT(A.Copy(h, key, 0, klen, frame, Head) = A.Ok);
      ASSERT(A.Copy(h, value, 0, vlen, frame, Body) = A.Ok)
    END
  END
RETURN status END Encode;
```

The padding after the value needs no code because Alloc returns zero
bytes, even when the pages held an earlier request's data. A frame that
cannot fit is refused before anything is reserved.

**Without these calls** the caller needs a scratch array as large as the
largest frame (up to 1 MiB of static storage), a padding loop, chunked
CopyOut of each retained field into that scratch, and a final Keep that
copies the whole frame a second time. Each step adds offsets the caller
must compute. Arena is the library's only runtime-sized mutable byte
storage, so a frame whose size is known only at run time belongs here.

## Operations

`h` is checked first: an inactive, released or never-opened handle returns
`Closed` from every status operation and -1 from every query. Then each
block is checked (`InvalidBlock`), then every interval (`InvalidRange`),
then the budget (`Full`). Empty intervals at an extent's end are valid.
A refused operation changes nothing: the used count, every byte, the
caller's output block and destination array keep their previous values.

| Call | Result and effect |
|---|---|
| Open(VAR h, capacity) | Fresh owner with exact nonnegative capacity whose whole-page byte extent fits INTEGER. Busy, InvalidCapacity, IdentityExhausted, then NoMemory. A refused state or page releases temporary storage and consumes no owner identity. |
| OpenBounded(VAR h, capacity) | Also reject above MaxBytes with InvalidCapacity. After checking identity, refuse with NoSlots if at least MaxOpen owners are live in either mode. Marks on this owner retain the MaxMarks budget. |
| `Capacity(h)`, `Used(h)` | Budget and payload in use, or -1. |
| `Available(h)` | `Capacity - Used` for a live owner, or -1. Use it to admit a request before reserving. Unlike `Capacity(h) - Used(h)` it cannot report 0 for an inactive handle. |
| `Keep(VAR h, src, start, count, VAR b)` | New block holding a copy of `src[start, start + count)`. `InvalidRange`, `Full`. |
| `Alloc(VAR h, count, VAR b)` | New block of count bytes, **every byte zero**. Negative count is `InvalidRange`, excess is `Full`. `Alloc(h, 0, b)` succeeds even at full capacity. |
| `Length(h, b)` | Block length, or -1 for an inactive owner or invalid block. |
| `Write(VAR h, b, offset, src, start, count)` | Replace `count` bytes of b from an array. |
| `Fill(VAR h, b, offset, count, value)` | Set `count` bytes of b to value. |
| `Copy(VAR h, src, offset, count, dst, dstOffset)` | Copy between two blocks of the same owner, or within one block. |
| `CopyOut(h, b, offset, count, VAR dst, dstStart)` | Copy block bytes to an array. |
| `Reset(VAR h)` | Retire every block, keep the pages. `IdentityExhausted` keeps every block valid. |
| `Release(VAR h)` | Retire the owner and every block, then free all pages and the state record. |

Statuses: `Ok` 0, `Closed` 1, `Busy` 2, `InvalidCapacity` 3, `NoSlots` 4,
`IdentityExhausted` 5, `InvalidRange` 6, `Full` 7, `InvalidBlock` 8, and for
scopes `InvalidMark` 9 and `TooDeep` 10. Open reports `NoMemory` 12 on explicit allocation refusal.
Compare against the names.

### Initialization

Alloc returns zero bytes. Keep returns a copy. No operation exposes bytes
from an earlier lifetime of the same owner. The cost is proportional to
the bytes that need clearing: the owner tracks the highest extent ever
issued since Open, every byte beyond it is already zero (records from NEW
start zeroed), and Alloc clears only the part of the new block below that
mark. A first pass over fresh pages therefore clears nothing. Reset and
Release still do not promise secure erasure.

### Alignment

None. Blocks are contiguous byte extents packed without padding. A client
never sees an address and can only reach block contents through checked
byte copies, so alignment is unobservable and there is nothing to align.
Callers that need a wire alignment pad the request size themselves, as
the frame client does.

### Overlap

`Copy` has move semantics: the result equals copying the source interval
into a temporary and then into the destination, for any overlap, in
either direction, across page boundaries. Distinct blocks never overlap.
Arrays passed to Keep, Write and CopyOut are caller storage and cannot
alias arena pages, because no operation returns a view of them.

### Invalid blocks

A block is valid only for the owner that issued it, in the same lifetime
(no Reset, Release or Rewind past it since), and only inside the current used extent.
The zero Block value, blocks from another arena (even with equal
coordinates), blocks from before a Reset, and blocks from a released owner
whose slot now holds a new owner are all rejected with `InvalidBlock`,
including for zero-byte requests. Rejection never reads freed storage.
Copy requires both blocks to belong to h. To move bytes between two
arenas, CopyOut into caller storage and Keep.

## Ownership and costs

Assigning a handle shares the owner: all aliases see the same blocks,
budget and lifetime, and Release through any alias retires all of them.
Reopening one variable binds only that variable to a new identity.
Assigning a block copies its identity and coordinates. It does not pin
storage. Neither assignment nor scope exit releases an arena.

| Cost | Value |
|---|---|
| Owner index | Each state belongs to one of 32 roots selected by identity. Each edge consumes another bit, at most 58 edges. |
| Reservation | One state plus ceil(capacity / 4096) eager pages with two links each. |
| Compatibility | OpenBounded uses MaxBytes = 1,048,576, MaxOpen = 128 and MaxMarks = 16. Existing arrays keep their sizes. |
| Block | Caller-held record of five INTEGERs (40 bytes; 32 before Mark/Rewind). No arena-side metadata per block. |
| Time | After owner lookup, Reset changes counters. Byte operations pay for bytes touched and a logarithmic lookup per page span on each side. Release visits all pages and mark chunks. |

Measured costs and the limit recommendation are in
[the benchmark section](#measured-costs).

## Mark and Rewind

Batch W1-2b · separate decision · source `src/Arena/Mark.ob`

A mark records a point in one owner's allocation sequence. Rewinding to
it retires every block issued after the mark, the mark itself and every
mark made after it, and returns `Used` to its value at the mark. Blocks
issued before the mark stay valid with their contents. Retired blocks never
become valid again, even when later blocks occupy the same offsets with the
same sizes.

```oberon
(* Build a result in reserved space, using temporary fields after it. *)
ASSERT(A.Alloc(h, Width, result) = A.Ok);
status := A.Mark(h, m);
IF status = A.Ok THEN
  ParseInto(h, input, result);      (* may Keep and Alloc scratch blocks *)
  ASSERT(A.Rewind(h, m) = A.Ok)     (* scratch gone, result kept *)
END
```

| Call | Result and effect |
|---|---|
| `Mark(VAR h, VAR m)` | Open a scope. `Closed`, then `TooDeep` only at MaxMarks in bounded mode, then IdentityExhausted and NoMemory. A refusal leaves m unchanged. |
| `Rewind(VAR h, m)` | Close m and every scope opened after it, retire their blocks, restore Used. `Closed` or `InvalidMark` (never issued, foreign, already rewound, nested inside a rewound mark, or from before Reset) change nothing. |

Statuses `InvalidMark` 9 and `TooDeep` 10 extend the Arena domain.

Scopes nest strictly. There is no operation that closes a scope but keeps
its blocks. A result that must outlive a scope is reserved before Mark
(Alloc) or copied out before Rewind. Reset closes every scope. Release
retires the owner with all marks. A `Marker` is a value like a Block:
copies name the same scope, and any copy may rewind it once.

### Why identities never revive

Each block records its owner identity, its **level** (the number of open
scopes when it was issued) and the **generation** of that level. The owner
keeps `depth`, a generation per level, the stamp and used count of each
open scope, and one `serial` counter that issues every generation and
stamp. A block is valid iff its owner is live, `level <= depth`,
`gen[level]` equals its generation and its extent lies inside `Used`.

1. `serial` only increases. Reset and Mark refuse with `IdentityExhausted`
   at the maximum instead of wrapping, so no generation or stamp value is
   ever issued twice within one owner. Owner identities are never reused
   (existing Open rule).
2. Mark at depth k sets `gen[k+1]` to a fresh serial before any block can be
   issued at level k + 1. So every earlier block at level k + 1 holds an
   older generation.
3. Rewind to a mark at depth k sets depth to k. Every block issued since the
   mark has level > k (all allocations since the mark ran at depth > k)
   and fails `level <= depth`. Depth can return above k only through a new
   Mark at depth k, which by (2) installs a fresh `gen[k+1]`, and deeper
   levels are re-entered only through further Marks, each installing a fresh
   generation. A retired block therefore never satisfies the test again.
4. Rewind leaves `gen[0..k]` untouched and restores Used to the mark's used
   count. Blocks issued before the mark have level <= k and extents ending at
   or below that count, so they remain valid.
5. Reset installs a fresh `gen[0]` and sets depth to 0, which by the same
   argument retires every block at every level.
6. A marker is accepted iff its owner is live, its depth is below the
   current depth and the stamp stored for that depth equals its own. A
   rewound or reset scope has depth >= current depth until a new Mark
   reuses the slot with a fresh stamp, so stale and copied markers fail.

The first 16 levels live in the owner. A stamp doubles as the generation of the level entered. Further chunks of 16 are indexed by a binary tree. Each step halves the chunk index. Mark allocates at most one new chunk before advancing the serial or updating the output. Rewind skips retired levels. Reset retains all chunks for reuse. Release frees them. No per-block arena metadata.

## Measured costs

Historical fixed-directory measurements and recommendations follow. The dynamic implementation needs separate cost qualification.

A benchmark program (not a regression
suite) ran on 18 December 2026 with the pinned release compiler
`dfcebe75f3b3d2163445b45bb9ce836478a73584fceb5fc7617db6ed897b3135`,
`-O`, arena heap profile, Linux x86-64, 12 cores, against the current
source including Mark/Rewind. The host was shared with other builds (load
average 38–45), so all variants of a shape are built first and then run
round-robin: 7 timed rounds after a warm-up. Values are ns per field as
**min** (the better estimate under contention) and median, each minus an
empty program's. Peak is the runtime heap's charged peak from
`--heap-stats`. Process maxrss was 51,688 KiB in every run, dominated by
the 64 MiB heap mapping, so it says nothing about these workloads. Every
client asserts the same checksum. An earlier
non-interleaved run on the code without Mark/Rewind showed the same memory figures and 2–3× timing swings
between runs.

**Retain.** Per round, keep F fields of S bytes from an input array, read
each back into scratch, then discard all of them (Arena: Keep, CopyOut,
Reset · Rewind: Mark, Keep, CopyOut, Rewind · Buf: AppendRange,
Bytes.Copy, used := 0 · Bytes.Managed: FreezeRange, CopyFrom, drop).

| F × S (rounds) | Arena min / median | Rewind | Buf | Managed | Arena peak | Managed peak |
|---|---:|---:|---:|---:|---:|---:|
| 16 × 8 (200,000) | 344 / 554 | 376 / 576 | 93 / 122 | 331 / 552 | 6,864 | 1,536 |
| 16 × 64 (100,000) | 1,047 / 1,621 | 1,181 / 1,420 | 641 / 1,162 | 1,250 / 1,544 | 6,864 | 2,304 |
| 16 × 512 (20,000) | 6,288 / 7,104 | 6,383 / 7,681 | 5,465 / 6,345 | 7,088 / 9,913 | 10,976 | 9,472 |
| 65,536 × 8 (20) | 408 / 759 | 239 / 493 | 74 / 278 | 207 / 476 | 547,312 | 6,291,456 |
| 8,192 × 64 (40) | 828 / 1,729 | 695 / 1,580 | 416 / 874 | 801 / 1,088 | 547,312 | 1,179,648 |
| 1,024 × 512 (40) | 3,434 / 9,274 | 3,505 / 8,421 | 3,994 / 4,831 | 4,939 / 6,435 | 547,312 | 606,208 |

Buf uses static storage only (heap peak 0; a 512 KiB array plus 16 bytes
per Range). Arena allocates once at Open and nothing per field; its caller
holds a 40-byte Block per field. Bytes.Managed makes two runtime
allocations per snapshot and charges 96 heap bytes for an 8-byte field
(12×), 144 for 64 bytes and 592 for 512.

**Open and Release.** Open(capacity), Keep one byte when capacity > 0,
Release. "127 live" keeps 127 other empty owners open.

| Capacity | ns min / median | with 127 live | Allocations per round | Peak | Peak with 127 live |
|---:|---:|---:|---:|---:|---:|
| 0 | 101 / 154 | 426 / 505 | 1 | 2,752 | 327,728 |
| 4,096 | 342 / 486 | 693 / 901 | 2 | 6,864 | 344,112 |
| 65,536 | 1,766 / 2,048 | 2,428 / 2,649 | 17 | 70,640 | 399,776 |
| 1,048,576 | 26,848 / 61,925 | 37,438 / 71,160 | 257 | 1,092,080 | 1,400,864 |

### Findings

- Byte loops dominate. Every variant copies at roughly 7–12 ns per byte
  in Oberon loops. Arena adds about 250 ns of fixed cost per field (owner
  lookup, block check, page split), so for 8-byte fields it is about 3.7×
  slower than Buf and level with Bytes.Managed. From about 512 bytes the
  variants converge. Mark plus Rewind per round costs no more than Reset
  within noise.
- For many small retained fields Arena is the memory-efficient heap choice:
  512 KiB of 8-byte fields cost 0.52 MiB in Arena against 6 MiB as BYTES.
  The caller-side Block (40 bytes) then dominates. Above about 512 bytes
  BYTES approaches payload size.
- Every owner pays a fixed state record of about 2.5 KB (2,048 bytes of page
  references plus 400 bytes of scope state), whatever its capacity: 127 idle
  zero-capacity owners hold 317 KiB. The table scan in Open adds about 2–3 ns
  per occupied slot.
- Eager reservation costs about 27 µs (min) and 257 allocations per MiB at
  Open, recovered by Reset, which is O(1). Steady-state reuse never
  allocates.

### Historical limit recommendation (superseded by OpenBounded)

- **Keep 4,096-byte pages.** Page splitting is not a measurable cost next
  to per-byte copying. Larger pages would raise the rounding waste of small
  arenas.
- **Keep eager reservation.** It turns heap exhaustion into a one-time
  failure at Open, before a request commits work, instead of a language
  trap in the middle of Keep. Reuse an arena with Reset rather than
  opening one per request.
- **Keep 128 owner slots.** Open's scan is cheap. The cost that matters is
  the fixed per-owner state.
- **Do not raise the 1 MiB ceiling yet.** The page table is a fixed
  `ARRAY MaxPages OF Page` inside every state record, so a 16 MiB ceiling
  would make every owner, even an empty one, carry a 32 KiB table. A larger
  ceiling first needs a page directory sized to the requested capacity.
  For 16 MiB RPC payloads prefer bounded streaming or an explicit aggregate
  admission budget over a larger single arena.
- **Ask the compiler for a checked bulk byte copy.** A range-checked array
  slice copy (one bounds check, then memmove) would cut every variant's
  per-byte cost and is the largest available improvement. Until then do
  not reshape Arena around the current loop costs.

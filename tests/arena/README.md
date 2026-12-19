# Arena · bounded temporary byte storage

A request or parser can keep several fields under a single explicit byte budget. Open once, copy the exact live bytes, copy out anything that must survive, then Reset for the next request or Release when done. This is an inner byte arena implemented in Oberon over NEW and FREE. It does not replace the compiler's process heap.

```oberon
MODULE Main;
IMPORT A := Arena;
PROCEDURE main(): INTEGER;
VAR h: A.Handle; b: A.Block; line, saved: ARRAY 8 OF BYTE;
BEGIN
  ASSERT(A.Open(h, 2) = A.Ok);
  line[1] := 65; line[2] := 66;
  ASSERT(A.Keep(h, line, 1, 2, b) = A.Ok);
  ASSERT(A.Keep(h, line, 0, 1, b) = A.Full);
  ASSERT(A.CopyOut(h, b, 0, 2, saved, 0) = A.Ok);
  ASSERT(A.Reset(h) = A.Ok);
  ASSERT(A.Length(h, b) = -1);
  ASSERT(A.Release(h) = A.Ok)
RETURN 0 END main;
END Main.
```

## Public operations

All positions are zero-based byte offsets. Counts and query results are INTEGER. Compare operation results to the named Arena status constants. `Ok` is zero.

| Call | Behavior |
|---|---|
| Open(VAR h, capacity) | Reserve the full byte budget. Busy, InvalidCapacity, IdentityExhausted and NoMemory leave h unchanged. |
| OpenBounded(VAR h, capacity) | As Open with the original MaxBytes, MaxOpen and MaxMarks budgets. Check NoSlots after identity exhaustion and before allocating. |
| `Used(h)`, `Capacity(h)` | Current retained payload and configured budget. Both return -1 for an inactive handle. |
| `Keep(VAR h, src, start, count, VAR b)` | Copy an array range into a fresh block. Check the owner, input range and remaining payload before writing. `InvalidRange` and `Full` leave both the previous block variable and all retained storage unchanged. Retry with a valid range or copy out retained data before resetting. |
| `Length(h, b)` | Block length in bytes or -1 for inactive, expired, foreign or uninitialized inputs. |
| `CopyOut(h, b, offset, count, VAR dst, dstStart)` | Copy exactly count bytes from the block to an independent array range. Rejection leaves the whole destination unchanged. |
| `Write(VAR h, b, offset, src, start, count)` | Replace exactly count bytes inside the block. All copies of b see the edit. No resizing or change to Used. Rejection leaves all contents unchanged. |
| `Available(h)` | Remaining budget, `Capacity - Used`, or -1 for an inactive handle. |
| `Alloc(VAR h, count, VAR b)` | Reserve count zero bytes as a fresh block. Negative count is `InvalidRange`, excess is `Full`. Refusal leaves b, Used and all bytes unchanged. Zero is valid even at full capacity. |
| `Fill(VAR h, b, offset, count, value)` | Set count bytes inside the block. |
| `Copy(VAR h, src, offset, count, dst, dstOffset)` | Copy between two blocks of h, or inside one block with any overlap (move semantics). |
| `Reset(VAR h)` | Retire all blocks, clear the used count and retain pages for reuse. If the epoch is exhausted, return `IdentityExhausted` with all current blocks still valid. Release is still available. |
| `Release(VAR h)` | Retire the owner and all blocks before freeing every page and the control record. |

An inactive owner returns `Closed` for every status operation. CopyOut, Write, Fill and Copy check owner, then block identity and extent (`InvalidBlock`, both blocks for Copy), then every range (`InvalidRange`). Empty ranges at an interval's end are valid. A zero-byte request still requires a current owner and block. No operation retains caller array references or exposes a backing address.

## Ownership and costs

One logical owner must release each successful open. Assigning a handle shares the current position, budget and epoch. Release through any alias retires all aliases. Reopening one variable gives that variable alone a new identity. Assigning a block copies its private identity and coordinates. It cannot pin storage. Neither assignment nor scope exit closes an arena. Do not overwrite the only owner while active.

Open reserves one owner and one page record per 4096 bytes rounded up. The final page tail is inaccessible. Owner records link into an index keyed by live identity. Page records double as directory nodes. Mark stores 16 levels inline, then adds chunks of 16 as needed. OpenBounded opts into the original budgets. Every owner counts toward admission for OpenBounded. The outer heap pays for metadata, alignment and record tracking. Explicit allocation refusal returns NoMemory. Full refers to the caller’s payload budget.

Each Keep uses no arena-side metadata beyond the existing used counter. A caller-owned Block holds five INTEGER fields, including identity, scope level and generation. Mark and Rewind (src/Arena/Mark.ob, suite arena-mark) open and retire nested scopes; see ARENA.md. Empty blocks consume no payload or arena-side allocation. Owner lookup consumes at most 58 edges. Reset changes the root generation and counters. Copy work includes one logarithmic lookup per page span per side. Release walks all pages and mark chunks. Reset and Release do not guarantee secure erasure. Only bytes belong here. Keep host handles and separately owned resources outside the arena.

Open identities are monotonic and never recycled. Reset advances an epoch independent of the owner identity. Neither counter wraps. Queries verify the live owner through the table before accessing its state. The API assumes the current single-threaded execution model. Serialize access to each module instance, including its shared owner index. Keep the owner alive through any outstanding work.

## Native evidence

Run from the stdlib checkout.

```sh
bosun arena std=$CAPTAIN/std debug=$OBERON_DEBUG release=$OBERON_RELEASE gritpack=$GRITPACK scratch=$TMPDIR
```

Each step reports the compiler's SHA-256 and builds a disposable Gritpack workspace. All three clients run unoptimized and optimized with heap statistics and must exit with zero live records.

- M19–M23 cover exact ranges, failed updates, budget limits, foreign access, aliases and zero-length blocks after Reset.
- M24–M25 use a temporary module copy with one slot and two possible identities. An 8 KiB process heap forces storage reuse. Tests reject stale aliases and blocks after reopening, verify failed Reset preserves access, and refuse further opens without wraparound.
- M26 copies bytes and decodes a managed STRING that survives Reset, Release and overwriting the copy.
- M27 retains 100,000 empty ranges under a zero-byte limit. The original empty block remains valid until release.
- Additional cases exercise 513 live owners, 513 nested marks, budgets around 1 MiB and a 4 MiB + 3 byte request across page boundaries.
- A1–A10 cover Available, zeroed Alloc over fresh and dirty pages, Fill, overlapping Copy in both directions and every refusal. See the [acceptance cases](../../../oberon-ecosystem/specifications/ARENA-TESTS.md).
- A 400-operation replay, generated from seeded samples (seed reported), checked against an independent model of the contract and compiled as Model.ob.
- `frame/Main.ob` reserves, initializes and fills a reply frame (F1–F4).

The full contract, costs and measurements are in [ARENA.md](../../../oberon-ecosystem/specifications/ARENA.md).

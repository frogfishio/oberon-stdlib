# Arena acceptance cases

18 December 2026 · [Contract](ARENA.md) · Native client `tests/arena`

Expected values come from the written contract: literal bytes derived by
hand in the clients, or the independent model in
`tests/arena/check.capt`. No expected value is read back from Arena itself.
The ownership probes M19–M27 (the conditional Arena cases)
keep their numbers.

## Reservation, initialization and block operations

| ID | Probe | Expected |
|---|---|---|
| A1 | Available on a never-opened handle, after Open, after Keep and Alloc, after a refusal, after Reset and Release | -1, capacity, capacity − used, unchanged, capacity, -1 |
| A2 | Alloc on fresh pages across the 4096 boundary. Write nonzero bytes, Reset, then Alloc over the same dirty offsets | Every byte of each new block is zero. A preceding Keep keeps its bytes |
| A3 | Alloc −1, minimum INTEGER, one byte too many and maximum INTEGER with a live sentinel block | `InvalidRange`, `InvalidRange`, `Full`, `Full`. Sentinel block, Used and all 4100 prior bytes unchanged |
| A4 | Alloc, Fill and Copy on a never-opened or released handle | `Closed`, output block unchanged |
| A5 | Alloc an exact fit, then one byte, then zero bytes | `Ok`, `Full` (also Keep), `Ok` with an empty block at the end |
| A6 | Fill inside a block that crosses a page, a nested fill, empty fill at the end, every out-of-block interval, a never-issued block, a stale block | Exact bytes, neighbours untouched; `InvalidRange` and `InvalidBlock` change nothing |
| A7 | Copy inside one block with destination before and after an overlapping source, one-byte shifts across the page boundary, identical offsets, between blocks, empty at both ends, eight invalid intervals, foreign source, foreign destination, both foreign to h, stale source and destination after Reset | Move semantics. Refusals change no byte |
| A8 | Operate through a copied handle | Aliases observe the same blocks, Used and Available |
| A9 | Blocks from another arena with equal size and coordinates, used against h and h's blocks used against the other arena | `InvalidBlock` everywhere, neither arena changes |
| A10 | Open `MaxBytes`, Alloc all of it, Fill and Copy the last byte and a 4097-byte span ending at the last byte | Exact bytes, then `Full` for one more byte and `Ok` for zero |

## Model replay

The model in `check.capt` keeps its own byte array, used count, epoch and block table and
generates 400 deterministic operations over a 12,388-byte arena (four
pages, last one partial) and 24 block variables, three of them holding
blocks from a second arena with matching coordinates. Operations are Keep,
Alloc, Write, Fill, Copy (half of them inside one block, with shifts of
±1, ±7 and ±4096), CopyOut, Length/Used/Available queries and Reset. Counts
are biased to 0–3 bytes, 4090–4102 bytes, an exact fit, one byte over and
the INTEGER extremes. Every status is asserted, and after every CopyOut the
whole destination array is compared by digest, so refused CopyOuts must
also leave it untouched. At the end every live block is read back.

The seed-20261218 sequence reaches every status of every operation except
Alloc InvalidRange (covered by A3), including 20 successful overlapping
same-block copies. The length is bounded by optimized build time: the
compiler verifies LLVM IR after each pass of the whole program, so the
replay is split into 40-operation procedures and kept to 400 steps.

## Reply frame client

`tests/arena/frame/Main.ob` is the caller that justifies Alloc, Available,
Fill and Copy.

| ID | Probe | Expected |
|---|---|---|
| F1 | Keep a 5-byte key and a 5000-byte value from scratch, overwrite scratch, encode a frame | 5,024-byte frame crossing a page boundary: length 00 00 13 99, type 82, key, 11 spaces, value, three zero bytes |
| F2 | Encode the same request again with too little room, and Alloc Available + 1 | `Full`, nothing reserved, earlier frame intact |
| F3 | Reset, then encode a 4-byte value over pages dirtied by F1 | 32-byte frame whose seven padding bytes are zero |
| F4 | Encode with blocks from before Reset and after Release | `InvalidBlock` |

## Limits

The `exhaustion` client runs against a disposable copy with `MaxOpen` 1
and two identities: M24 and M25 slot reuse, identity exhaustion and
failed Reset preserving blocks. OpenBounded exercises the original checks. Open reaches 513 owners and 4 MiB + 3 bytes. The refusal client fails the last page of a 257-page request and retries.

## Mark and Rewind

Suite `arena-mark` (`tests/arena-mark`). Hand cases in
`src/Main.ob`, an independent replay from the model in `check.capt` and a reduced copy
for limits. The model keeps an explicit live flag per issued block and mark
and a list of open marks. It shares nothing with the level and generation
representation in `src/Arena/Mark.ob`.

| ID | Probe | Expected |
|---|---|---|
| K1 | Nested marks m0 ⊃ m1 ⊃ m2 with blocks between them. Rewind m2, then m1 through a copy and an alias handle, then m0 with fresh inner marks open | Each Rewind retires exactly the later blocks and inner marks. Used returns to the mark. Earlier blocks keep contents |
| K2 | After Rewind, allocate blocks with the same offsets and sizes as retired ones | Retired copies stay `InvalidBlock` for Write, Copy and Length. New blocks are valid |
| K3 | Copy a marker, rewind through the copy, open a new mark at the same depth | Both copies `InvalidMark`, also after the new mark |
| K4 | Mark through one handle alias, rewind through another | Shared owner, same result |
| K5 | Rewind h with another arena's mark and vice versa | `InvalidMark`, neither arena changes |
| K6 | Reset with an open mark, then Mark again | The old mark stays `InvalidMark`. Blocks from before Reset stay retired |
| K7 | Release, then Mark and Rewind. Reopen in the same slot and rewind the old mark | `Closed`, then `InvalidMark` |
| K8 | With OpenBounded open `MaxMarks` scopes, then Mark into a copy of the first marker | `TooDeep` leaves the copy intact and it rewinds every scope |
| K9 | Empty blocks at the mark offset, one issued before and one after the mark | Before survives Rewind, after is retired |
| K10 | Alloc after Rewind over bytes of retired blocks | Zero bytes |
| K11 | Rewind a mark with nothing issued after it | No change besides closing the mark |
| K12 | Reduced copy: `MaxMarks` 2 and three serial values. Depth before serial, then exhaustion of Mark and Reset | `TooDeep`, then `IdentityExhausted` for Mark and Reset with all blocks, Used and outer marks unchanged. Rewind still works, needing no identity |
| K13 | 100,000 iterations of Mark, Keep, Rewind | Used and depth return each time. No growth |

Open also exercises 513 nested marks, rewind across the inline boundary and reuse. The refusal client checks growth at depths 16, 32, 48 and 64 with a live block and a previously valid output marker.

The replay has 450 operations over a 8,242-byte arena with 16 block and 8
marker variables (one foreign block and one foreign mark): Keep, Alloc,
Mark, Rewind (preferring open marks, sometimes stale or foreign), marker
copies, Reset, Fill, CopyOut with whole-destination digests and queries.


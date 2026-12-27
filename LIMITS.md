# Joint 1.0 limit review

Development baseline c744242, Linux x86-64. Development changes retain all exported budget constants and status values. See the [release checklist](STDLIB-1.0.md#10-release-evidence).

## Arena · indexed tree accepted for RC4

[Open](src/Arena.ob) uses caller-sized storage. [Mark](src/Arena/Mark.ob) grows on demand. OpenBounded retains all three original checks. Every live owner counts at bounded admission, and the choice follows copied handles. Ordinary Open may still succeed after bounded admission refuses. Use a separate application budget for aggregate memory. No status, type, signature or constant was removed or renumbered.

| Compatibility budget | Disposition | Existing consumer or assumption |
|---|---|---|
| MaxBytes = 1,048,576 | Keep caller capacity exact. Page records also index the payload. Reject negative sizes or an unrepresentable rounded byte extent. Check page count without overflowing on rounding. Keep InvalidCapacity for invalid requests, Full for exceeding the owner's budget and NoMemory for refused allocation. | [Capacity and last byte](tests/arena/src/Main.ob). Check upper-bound assumptions as well as named constants. |
| MaxOpen = 128 | Index live owners by identity. Preserve NoSlots for a deliberately bounded profile and IdentityExhausted for exhausted identities. Distinguish allocation refusal. | [Owner array](tests/arena/src/Main.ob), [one-slot fixture](tests/arena/exhaustion/Main.ob) and [source edits](tests/arena/check.capt). |
| MaxMarks = 16 | Each scope stamp also serves as the next level generation. Preserve TooDeep for an explicit nesting budget and InvalidMark for stale marks. Refusal must preserve current depth and the output marker. | [Marker array](tests/arena-mark/src/Main.ob), [two-level fixture](tests/arena-mark/exhaustion/Main.ob) and [model and edits](tests/arena-mark/check.capt). |

The named-limit scan covered the unified library and its tests plus sibling Oberon sources and Captain clients in this checkout. The CBOR depth status and Text.Real and Text.Unsigned representation sizes are unrelated. The [benchmark clients](../oberon-bench/README.md) use their own 4096-owner fixtures. The historical 128-owner ceiling applies only to the RC3 comparison and explicit bounded admission. External consumers still require review. Existing callers that size arrays from a constant must check their own array bounds even when a library operation succeeds.

- [x] Test 1,048,575/1,048,576/1,048,577 bytes, 127/128/129 owners and 15/16/17 nested marks. Include a larger workload, zero capacity, page boundaries, negative and maximum integer sizes.
- [x] Verify usage, zeroing on reuse, stale copies after release and slot reuse, rewind of nested marks and preservation of earlier blocks. Keep handle and block identity checks across every growth step.
- [x] Inject refusal at every new allocation site. Verify atomic rollback, unaffected existing owners, no leaked records, retry and unchanged identities. Update the [refusal suite](tests/new-refusal/check.capt) with each new site.
- [x] Measure memory per owner, open and lookup cost, mark depth and rewind cost on a reserved machine.
- [x] The release owner accepted the measured lookup and lifecycle costs on 19 December 2026. Keep the indexed owner tree without the lookup cache.

### Alien comparison review

The reserved Alien replay used the private RC4 rehearsal and RC3 with both v5r6 comparison builds, -O, a 32 MiB arena heap and heap statistics. The evidence lives under the sibling compiler checkout at target/arena-bench-alien. The SHA-256 of SHA256SUMS is 78af67c642967e0badda7d5d1023afb047d62624b23b2d2e40c71f13833f45f8. All 714 listed files verified. Only the six runs pinned to CPUs 14 and 15 entered the comparison. The kit and preflight pins matched. Independent recomputation checked 690 rows, 4,830 positive readings and all 76 shared median ratios. WSL2 obscures Windows scheduling and frequency policy. The short rewind and reset batches support directional conclusions only.

| Repeated Used lookup | Debug compiler | Release compiler |
|---|---:|---:|
| RC3 newest of 128 | 38.6 ns | 46.4 ns |
| RC4 newest of 128 | 86.2 ns | 73.5 ns |
| RC4 oldest of 4096 | 41.2 ns | 34.5 ns |
| RC4 newest of 4096 | 198.7 ns | 167.8 ns |

Open and release together cost 15–41% more across shared sizes. Churn improved at 127 owners. Mark pushes generally improved. The estimated incremental lookup-process peak fell from about 2551 to 408 bytes per owner. The jump at 129 is consistent with runtime bookkeeping growth. At 128 owners the reported peak is 128 × 368 + 5136 bytes. At 129 it is 129 × 368 + 5136 + 10256 bytes. The compiler runtime grows its record vector on demand. Exact attribution would require allocation tracing. Arena itself has 32 fixed roots and embeds links in the owner.

In sequential admission, the first owner occupies a root and recent owners can require multiple dependent loads. Deletion can change these positions. The fixture repeatedly queries one handle, so the extremes do not establish average application cost. The same lookup is used in allocation and data access. No numeric threshold was agreed.

**RC4 decision.** The indexed tree removes the fixed owner ceiling and substantially reduces estimated per-owner memory. Those benefits justify slower newest-owner lookup and open/release cycles for this release. The [64-entry cache](../oberon-bench/ARENA-LOOKUP.md) makes performance sensitive to which owner identities collide. Nine Alien runs pinned to CPUs 14 and 15 yielded 1,800 cells and 12,600 durations. All 555 evidence checksums and 486 ratio series were verified. The SHA256SUMS digest is 42ce79c7b1194b6cf1b0cf8ea8ddf1d550444378097ff93fcd72f6addfab3a05.

| Release compiler, ns per lookup | RC4 | Cache |
|---|---:|---:|
| Newest of 4,096 | 160.3 | 39.8 |
| Mixed across 4,096 | 202.6 | 120.5 |
| Random across 4,096 | 308.0 | 344.4 |
| Alternating at 65 | 40.4 | 82.9 |

These synthetic traces leave application latency open. Require a real multi-owner client, release and reuse, failed lookups, stale-handle rejection, refusal atomicity and a repeat of the original matrix for any replacement. Generation-checked tokens are reserved for 1.1 research.

For capacity C and peak nesting D, each owner retains one state, ceil(C / 4096) pages, and max(0, ceil(D / 16) − 1) extra mark chunks until Release. There is no per-block allocation. Each owner index path consumes at most 58 identity bits after root selection. Each page or mark lookup halves its one-based key at each edge. Rewind skips the retired suffix, Reset changes counters, and Release visits the allocated records. Tests cover refusal of the last page of a 257-page request and four successive mark chunk boundaries, then reuse after Reset without allocating. Native heap statistics are functional evidence only.

## Lines · bounded convenience readers and caller-sized scans

[File](src/IO/Files/Lines.ob) and [memory](src/IO/Memory/Lines.ob) readers each reserve 4,096 bytes of payload scratch and a 512-byte read buffer. This keeps scratch predictable per reader. The memory adapter also retains its input. Managed output has a separate cost. MaxLineBytes and TooLong still apply to these convenience readers. The caller-sized scanner has no 4096-byte ceiling.

The first excess payload byte reports TooLong once with offset 4096 and leaves retained text unchanged. Continue calling NextText to drain through the terminator or EOF and reach the next line. Handle WouldBlock on files. For a larger budget use [IO.Lines.Next](docs/IO.md#iolines) or IO.Lines.Text.NextText with caller scratch. Keep the scanner and unread suffix across reads. CRLF is one terminator, including across buffers. A bare CR counts as payload.

- [x] The [same replay](tests/files/src/Replay.ob) checks 4095, 4096 and 4097 bytes on file and memory readers. The third line reports TooLong, the fourth fits at EOF and the first snapshot survives. [Caller scratch](tests/lines/src/Bounded.ob) admits 8192 bytes, splits CRLF, preserves the unread suffix, rejects the next line once and recovers a shorter unterminated line.

## Text.Fmt · checked builder sizing and bounded direct results

[MaxWidth](src/Text/Fmt.ob) remains 4096 Unicode scalars for TextField, Int and Fixed. These direct calls have no caller-selected byte budget, so one call can add at most 16,384 encoded bytes of padding. Wider content passes through intact. For larger requested widths, use AppendText, AppendInt or AppendFixed with an explicitly sized builder and take a snapshot for a managed result. Clients that relied on InvalidWidth above MaxWidth for append operations should test the width explicitly. There are no other uses of this constant in the sibling Oberon source scan.

All paths check negative width and alignment before numeric arguments. Layout checks padding multiplication by division, then the encoded sum by subtraction and the Text.Repeat scalar bound. TooLarge precedes NoSpace. Builder capacity is checked before creating padding. The budget covers final encoded bytes. It does not reserve the managed heap or cover intermediate strings. Implicit allocation exhaustion can trap.

- [x] [Width cases](tests/fmt/cases/cases.capt) and [builder checks](tests/fmt/src/Main.ob) exercise 4095/4096/4097, negative and near-maximum widths, four-byte fill, exact and one-byte-short destinations, retained snapshots and all three append calls. [Reduced arithmetic](tests/fmt/limits/F35.ob) checks padding and sum overflow separately. Numeric precision limits remain unchanged.

## Bytes.Builder · block and digits

| Number | Disposition | Reason |
|---|---|---|
| BlockSize = 512 | Keep. Not a limit on the result. | [A builder](src/Bytes/Builder.ob) gathers single bytes in a block of this size inside its own record and joins whole blocks. A larger block makes each builder record larger, and it often lives on the stack. A smaller one joins more often. The size can change without any effect on callers. |
| 1 through 16 digits in PutHex | Keep. | An INTEGER has 64 bits, which is sixteen digits. |
| No limit until Limit is called | Keep. | Most callers build from their own values. Whoever builds from input of unknown size sets one. The memory of the computer is the limit otherwise, and a lack of it stops the program, as with every STRING and BYTES. |

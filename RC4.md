# RC4 readiness review · 19 December 2026

**Hold the freeze.** The private 1.0.0-rc.4 rehearsal passed the checks below. The candidate manifest and all 35 test clients now select RC4. Keep the original RC3 release immutable. The target is Linux x86-64. No release, signature or public upload is authorized by this review.

## Freeze decisions

| Owner | Remaining action | Exit evidence |
|---|---|---|
| Compiler and coordinator | Confirm comparison and distribution hashes against frozen compiler source 529b8fe and refresh governing documents and tool pins. | Approved matching pins and verified v5r6 archive rebuilds. The 439e403 and afb7b28 stages both use v5r5. The v5r6 comparison pair and stripped distribution have distinct hashes. |
| Stdlib maintainer | Submit this clean candidate for joint pin review. Recheck the candidate after any changes. | Verify the Git revision, source manifest, sibling fixture hashes, consumer locks and reproduced capsule digest together. |

**[Arena measurement handoff](../oberon-bench/ARENA-HANDOFF.md).** The [Bosun/Captain suite](../oberon-bench/README.md) covers 77 RC4 cases and 38 comparable RC3 cases per compiler. Functional checks use simulated time. Both v5r6 builds detected a restored owner ceiling at owner 129 and passed the clean rerun. The legacy client now sizes storage for 4096 owners. The release owner accepted the [indexed tree costs](LIMITS.md#alien-comparison-review) on 19 December 2026 after six baseline runs and nine cache comparison runs on Alien. Retain the current tree and repeat affected checks if the implementation changes.

## Scope and evidence

| Plan | Disposition |
|---|---|
| 1–2 · Binary and integer conversion | Existing endian, varint and range checks carry forward to the full replay. The compiler provides SYSTEM. The isolated Bits.FromReal and Bits.ToReal experiment is absent from both RC3 and this candidate. Adding it would change the surface and require a new package run. |
| 3 · Memory | [Arena](#limit-review-for-10) passed growth, identity, rollback and retry checks. The indexed tree is accepted for RC4. |
| 4–5 · I/O, files and processes | Cold clients, B1–B7 and Process.Children passed. PR09 now verifies byte FF in both argv and environment and preserves a prior value. The [test client](tests/console/Portable.ob) detects output corruption. |
| 6–7 · Text and formatting | Wider scans and builder fields passed. Direct output retains its documented budget. See [migration notes](README.md#migrating-from-rc3). |
| 8 · Math and bits | No new API required. Keep the published accuracy and boundary tests. The optional precision and speed work in TODO is outside the gate. |
| 9 · Networking | Restored the pinned network-statuses.json to the sibling ecosystem folder. The remapped control passed. Record the sibling hash in the freeze inputs. |
| 10 · Compatibility and delivery | All 39 RC3 modules, 441 procedures, 38 documented types, 196 constant initializers and 22 heap-free modules retained. The rehearsal has 40, 459, 41, 217 and 22 respectively. Check ownership and semantics as well as declarations. |

### Private rehearsal identity

Local evidence directory under OBERON_MONOREPO is `.stdlib-work/rc4-preflight-1797679948842`. The report, results, coverage, remaining tasks, source and tool hashes, lock hashes and version patch belong together. The source base was c744242 plus local changes. The source manifest identifies the test copy before this review was written.

| Input | Identity |
|---|---|
| Compiler source | be8614f local v5r6 replay. All 965 replay inputs match frozen Linux source 529b8fe39ec4d318fac468447d5adc24ee85cf6b. |
| Stripped compiler SHA-256 | `f44956e3e0f2d0a239feeefc6ca075f6dfbdc237c8e3b9a9dd95732fe6b8d70f` from the local frozen distribution. Its digest was checked separately. |
| Debug SHA-256 | `7d078e8e426a16357b0367c385e3bca7a1a79e29e183dbe2127c01358fa78cdf` |
| Release SHA-256 | `dd50d35fa22d1d989c6460e8bf36accd55526d8edccd27a65250b8d4d2d9bd4e` |
| Tools | Gritpack 1.2.90+build-1355 with Taxis, Captain and Bosun build 1000 |
| Payload SHA-256 | `d64e64799a4cc4a14ad683e0a73c800c37d7118c3ec55de0c94ce56f7448b488` |
| Capsule SHA-256 | `6f2eb26b39b8486ba9fca420bf0595e3e7977ebb4c834ec76b134c2cf4ead862` |
| Network profile SHA-256 | `b685251114e641f95820b27571b138220869f740b5bd7b533c717edda63415a8` |

Two independent loopback registries produced identical 103-file capsules. Both clients used an exact Gritpack add, fresh caches for frozen restore and unchanged locks within each registry. The installed audit found 160 valid links. Seven examples and the unchanged legacy client passed at default and -O on both builds, 32 executions total. The public registry was untouched.

The first Bosun pass covered 117 steps including check, 11 of 33 native tasks and networkStatuses. The focused native tasks were console, process, providedModules, heapFree, newRefusal, arena, arenaMark, fmt, lines, files and directories. Resource telemetry was incomplete. Two PR09 mutations independently mapped Unrepresentable to Missing or cleared the previous value. Both compilers detected both faults and both clean reruns passed. Keep the [engineering standard](../oberon-ecosystem/ENGINEERING_STANDARD.md#mutation-testing) as the release criterion.

### Completed functional replay

The continuation under `.stdlib-work/rc4-continuation-1797681620` uses the same 320-file stdlib manifest, sibling fixtures, comparison binaries and tools. The other 22 native tasks passed. Together the two runs cover **187 passing steps** across check, all 33 native tasks and networkStatuses. All 187 saved step logs matched their Bosun SHA-256 digests. The total includes 78 native runs, 12 remapped runs, 19 models, 72 compilation steps and six control operations. Resource telemetry was incomplete in 32 of 35 tasks. No functional case was deferred or unjudged in the combined result.

The compiler source freeze is recorded in the sibling compiler's DECISIONS.md. All 965 files in its v5r6 replay manifest match the frozen source. The comparison binaries are the inputs to this rehearsal. The local distribution passed digest verification and the installed reference clients below. Full distribution qualification is separate. The coordinator still owns joint qualification pins.

Five additional mutation controls passed on both comparison builds. They covered stale block access after Reset, preservation of the prior block on Keep failure, preserved markers after growth refusal, child allocation refusal and failed staged truncation. Each failed at its intended assertion between passing clean runs. The continuation records the predictions in plan.tsv and the results in mutations.tsv.

The seven sibling applications supplied nine clients including the file-backed settings and config variants. Disposable manifests selected exact RC4 and omitted the obsolete oberon-host dependency. Each client reused a verified restored package and lock. All 36 runs passed across both comparison builds at default and -O. The stripped Linux compiler passed another 18 runs. The [ring client](../oberon-examples/ring-tcp/src/Main.ob) was corrected after the initial failure. A lost peer on write reports IO.Closed. The original and corrected sibling inputs have separate hashes. The historical example manifests and runners still need migration for direct use.

## Build 351 follow-up

The stripped Linux review package from 3ae35b8 passed private installation and frozen restore with Gritpack 1.2.91+build-1356. Its RC4 capsule matched the earlier digest. Seven installed examples and the legacy client passed at default and -O. All nine sibling clients passed both modes with Bosun and Captain 1023. The v5r6 debug, release and packaged compilers each rebuilt a retained-data archive and ran its optimized client. Build 351 rejected a v5r5 archive and preserved the previous working executable. Rebuild downstream archives for the actual release.

The local evidence is under .stdlib-work/rc4-351-1797695595. Treat 351 as a review build pending coordinator approval. The earlier 187-step result belongs to its original toolchain.

The stripped frozen distribution and build 351 produced identical bytes in all 18 reference builds when using the same paths, compiler flags, Gritpack, installed files and locks. Separate installations can have different lock inputs. Compare binaries under controlled inputs.

### Completed build 351 comparison

On 19 December 2026 the remaining 23 native suites passed 73 Bosun steps on the staged v5r6 debug compiler from be8614f and stripped release build 351 from 3ae35b8. The release executable SHA-256 is 5492e431f28e7a17f06a44d6958c49191b8aae900d29b642556703e9de160997. The debug digest is recorded above. Both profiles used Captain and Bosun 1023 and Gritpack 1.2.91+build-1356.

Combined with the earlier 114 steps on these tools, check, all 33 native suites and networkStatuses passed 187 of 187 steps. Each task is counted once. The UDP suite, networkStatuses and check use the revised boundary fixtures. All step names matched the earlier rehearsal, and all step logs matched their Bosun digests. Memory telemetry was incomplete for 25 of 35 tasks. Use this as functional evidence only.

The local evidence directory is .stdlib-work/rc4-351-completion-1797695595. This mixed pair remains subject to joint pin approval and a fresh qualification on the selected release revision.

### UDP mutation controls

The [bounded provider](tests/udp/profile/UDP.ob) now returns HostAgain for large boundary probes. A legal maximum reaches it and yields IO.WouldBlock. A packet one byte larger must yield UDP.TooLarge before delegation. The 33-byte probe still exercises HostTooLarge translation. The [Captain client](tests/udp/check.capt) inserts the exact-limit probes only for this provider. The real loopback exercises the existing portable assertions.

| Mutation | Deliberate defect | Detecting send |
|---|---|---|
| UDP-M01 | Permit 65,508 IPv4 bytes | 65,508 must be rejected locally |
| UDP-M02 | Translate HostTooLarge to Busy | 33 must report UDP.TooLarge |
| UDP-M03 | Permit 65,528 IPv6 bytes | 65,528 must be rejected locally |
| UDP-M04 | Reject 65,507 IPv4 bytes | 65,507 must reach the provider |
| UDP-M05 | Reject 65,527 IPv6 bytes | 65,527 must reach the provider |

The v5r6 comparison debug compiler and stripped build 351 detected each fault at the predicted assertion. Clean provider and loopback tests passed before and after. The local udp.tsv records log, report and source hashes. Repeat on the selected pair. Production package contents are unchanged.

## After pin approval

1. Repeat the [full suite and consumer checks](STDLIB-1.0.md#on-the-frozen-candidate) against one exact candidate, using the combined rehearsal as the comparison baseline. Include reference applications and required mutation controls. The seven sibling example manifests currently request 0.1.0. Resolve them explicitly to the candidate in disposable clients and verify locks. Keep legacy compatibility separate.
2. Repeat package checks against the frozen digest. Recheck performance on the reserved host. Preserve failures, deferrals, unjudged checks and scope changes separately.
3. Follow [joint release qualification](STDLIB-1.0.md#joint-release-qualification) for the final 1.0.0 pair. Independent compiler approvals, distribution checks and authorization for public delivery remain separate from RC4 preparation.

## Limit review for 1.0

This review stood in LIMITS.md until 1.1.0. The page now gives the reason for each number in the code.

Development baseline c744242, Linux x86-64. Development changes retain all exported budget constants and status values. See the [release checklist](STDLIB-1.0.md#10-release-evidence).

### Arena · indexed tree accepted for RC4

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

#### Alien comparison review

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

### Lines · bounded convenience readers and caller-sized scans

[File](src/IO/Files/Lines.ob) and [memory](src/IO/Memory/Lines.ob) readers each reserve 4,096 bytes of payload scratch and a 512-byte read buffer. This keeps scratch predictable per reader. The memory adapter also retains its input. Managed output has a separate cost. MaxLineBytes and TooLong still apply to these convenience readers. The caller-sized scanner has no 4096-byte ceiling.

The first excess payload byte reports TooLong once with offset 4096 and leaves retained text unchanged. Continue calling NextText to drain through the terminator or EOF and reach the next line. Handle WouldBlock on files. For a larger budget use [IO.Lines.Next](docs/IO.md#iolines) or IO.Lines.Text.NextText with caller scratch. Keep the scanner and unread suffix across reads. CRLF is one terminator, including across buffers. A bare CR counts as payload.

- [x] The [same replay](tests/files/src/Replay.ob) checks 4095, 4096 and 4097 bytes on file and memory readers. The third line reports TooLong, the fourth fits at EOF and the first snapshot survives. [Caller scratch](tests/lines/src/Bounded.ob) admits 8192 bytes, splits CRLF, preserves the unread suffix, rejects the next line once and recovers a shorter unterminated line.

### Text.Fmt · checked builder sizing and bounded direct results

[MaxWidth](src/Text/Fmt.ob) remains 4096 Unicode scalars for TextField, Int and Fixed. These direct calls have no caller-selected byte budget, so one call can add at most 16,384 encoded bytes of padding. Wider content passes through intact. For larger requested widths, use AppendText, AppendInt or AppendFixed with an explicitly sized builder and take a snapshot for a managed result. Clients that relied on InvalidWidth above MaxWidth for append operations should test the width explicitly. There are no other uses of this constant in the sibling Oberon source scan.

All paths check negative width and alignment before numeric arguments. Layout checks padding multiplication by division, then the encoded sum by subtraction and the Text.Repeat scalar bound. TooLarge precedes NoSpace. Builder capacity is checked before creating padding. The budget covers final encoded bytes. It does not reserve the managed heap or cover intermediate strings. Implicit allocation exhaustion can trap.

- [x] [Width cases](tests/fmt/cases/cases.capt) and [builder checks](tests/fmt/src/Main.ob) exercise 4095/4096/4097, negative and near-maximum widths, four-byte fill, exact and one-byte-short destinations, retained snapshots and all three append calls. [Reduced arithmetic](tests/fmt/limits/F35.ob) checks padding and sum overflow separately. Numeric precision limits remain unchanged.

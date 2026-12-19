# Oberon-07z standard library 1.0

**Release candidate 1.0.0-rc.3 · Linux x86-64**

This is a private qualification build. Checked items have client or review evidence. Open items remain visible until accepted or explicitly deferred. See [current tasks](TODO.md), [module guide](README.md) and [public signatures](docs/Signatures.md).

RC3 adds recoverable explicit allocation refusal at all ten NEW sites.
Rebuild libraries and clients together for archive revision v5r4.
See [allocation refusal](README.md#allocation-refusal) for the public contract.
Prior installation and performance evidence remains specific to the builds tested.

## Baseline

The candidate provides **39 semantic modules and 441 public procedures** across 92 source files. The published 0.1.0 package had 29 public procedures. All previous headers are retained. Development callers of IO.Lines.NextText should import IO.Lines.Text. The argument list is unchanged.

The memory model uses caller buffers for scratch, managed values for independent snapshots and explicit Arena owners for grouped storage. The compiler provides SYSTEM and checked Host modules. Add only the stdlib package to a new client. Checked OS support is listed in §9.

## Design rules

- Favor a short, obvious call for common work. Offer a range or incremental form when it avoids copying or enables bounded progress. Keep provider and protocol policy out of basic operations.
- Scratch belongs to the caller. A Bytes.Range carries coordinates only. Validate against the live extent, especially after shorter reads. Use immutable STRING and BYTES for independent values and Arena for data released together. State allocation and invalidation costs on every owning API.
- Preserve outputs on transactional refusal. For I/O, report the committed prefix even when a later step fails. Separate primary failure, cleanup and uncertain external effects. Never retry an accepted prefix. Use [named results](../oberon-ecosystem/ERROR_HANDLING.md).
- Use ordinary Oberon-07z and checked platform calls. Keep heap-free paths independent of managed imports. Send missing compiler or platform capabilities to [DEFECTS.md](../oberon-ecosystem/DEFECTS.md) with a reduced probe.
- STRING is managed text. Plain literals default to UTF-8. The `::` extension is compile-time only. Document byte, scalar and element units. Keep legacy terminated CHAR operations distinct.

## Completion programme

### 1. Binary wire values

- [x] Extend [Binary](../oberon-ecosystem/specifications/BINARY.md) symmetrically. Read uses an array cursor, Take uses a live Bytes.Range and Write preflights the whole field. Add U16LE and U32LE first, then U64BE and U64LE, U8 and I8, and signed I16, I32 and I64 in both byte orders. Use native UINT64 in the public API. The older two-half U64 sketch predates compiler support.
- [x] Check every short prefix, unaligned offset, exact end and one-byte-short destination. Preserve cursor, previous value and guard bytes. Decode `01 02 03 04` as 16909060 BE and 67305985 LE. Round-trip signed minima and 18446744073709551615. Verify the Residiuum generation field occupies exactly eight little-endian bytes.
- [x] Require strict shortest-form varints and expose VarU64Size, TakeVarU64, WriteVarU64 and ZigZag equivalents. Test 127, 128, the tenth-byte limit, incomplete prefixes, overlong forms and signed minimum. Require predicted and actual byte counts to agree.

### 2. Integer conversions

- [x] Extend [conversions](../oberon-ecosystem/specifications/CONVERSIONS.md) with Text.ParseUInt, FromUInt, ParseIntBase and FromIntBase. Provide checked byte-field input and bounded byte output. Decide sign, prefix, case and diagnostic conventions once for bases 2–36.
  Use Text for managed values and Text.Parse, Text.Format and Text.Unsigned for caller buffers. See [integer examples](docs/Text.md#integer-and-flag-conversions).
- [x] Round-trip both integer domains in every base. Reject overflow by one, unsupported bases and invalid digits with a stable position. Preserve old outputs and test exact-fit and short buffers. Never route JSON integers through REAL.
  The parse, parse-unsigned and parse-unsigned-text suites exercise bases 2–36. Managed parse and format allocation deltas were measured on S1. Physical zero-length BYTE and CHAR arrays are rejected by the language. Short buffers and exhausted cursors have coverage. Revisit physical zero destinations when expressible, also for §7.

### 3. Memory, bytes and buffers

- [x] Evaluate Arena.Alloc, Available, Fill and Copy with a caller that reserves and fills a frame. Specify initialization, alignment if needed, overlap and invalid-block behavior. Failed requests must preserve usage and prior bytes.
  Allocation zeroes reused storage. Same-owner copies allow overlap. Refusal precedes mutation. [Arena calls](docs/Core.md#arena) and tests/arena cover frame construction, reset and ownership.
- [x] Decide Mark and Rewind separately. Keep earlier blocks usable and invalidate later ones permanently, even after the same offsets are reused. Test nested marks, foreign owners, reset, release and copied handles. Defer rewind if lifetime safety cannot be proved.
  Use up to 16 nested marks. Rewind retires the chosen mark and later blocks. Earlier writes persist. The arena-mark suite checks identity after reuse.
- [x] Measure the current 4096-byte pages, eager reservation, 128 owner slots and 1 MiB per-arena ceiling against a real workload. A 16 MiB RPC limit need not imply a 16 MiB arena per session. Compare bounded streaming and explicit aggregate admission before changing limits.
  Keep eager 4,096-byte pages, 128 owner slots and the 1 MiB ceiling. In the retained ID workload on S1, a 4,096-byte arena incurred 7,344 peak charged bytes. A 4,097-byte request crossed a page and peaked at 11,712. Size the full batch or flush and retry. Larger protocols must stream or supply other storage.
- [x] Measure Bytes.Managed partial snapshots, retained small fields and Buf reuse. Preserve the allocation-free array API. Require a concrete client and copy/lifetime rules before adding an owning buffer. See [memory conventions](../oberon-ecosystem/MEMORY.md).
  The file-backed ID filter reused a 68-byte Buf, rewound batches and kept one managed field through release. Keep the caller-array API. Retention costs and partial snapshots were measured separately from scratch capacity.

### 4. Reusable I/O

- [x] Prove the [provider design](../oberon-ecosystem/proposals/0004-io-providers.md) without generics or escaped borrows. Start with ReadExact and WriteAll plus range forms. Use the same algorithm with a scripted provider, memory, files and a counting wrapper. Keep concrete adapters available.
  [IO.Transfer](../oberon-ecosystem/specifications/IO-TRANSFER.md) owns progress. Concrete providers retain typed state. The provider probes exercise valid composition and five rejected clients.
- [x] Evaluate Copy, CopyN and Discard once partial-transfer ownership is clear. Suspend on would-block with the unsent suffix intact. Test empty input, EOF halfway through a field, zero progress, impossible counts, cancellation and ring wrap. Bound work per call.
  [IO.Relay](../oberon-ecosystem/specifications/IO-RELAY.md) serves all three operations with a shared read/write budget, no borrowed storage and one scratch array. The heap-free matrix and [file-to-TCP client](../oberon-examples/relay-tcp/README.md) cover short operations, cancellation, pressure, exact field boundaries and peer reset.
- [x] Compile examples for IO.Console, a settings file with byte diagnostics, oversized-line recovery and a TCP writer under backpressure. Verify retained text survives scratch reuse and every resource is closed on error.
  Replayed line-numbers, settings, config-file, long-lines, ring-tcp and relay-tcp on both builds. Keep the ring drain when a stable span is already available.

### 5. Filesystem and processes

- [x] Review Files.Remove, Rename, Copy, Seek, Position, Size, Sync and Truncate, exclusive temporary creation and Directories.Remove. Specify overwrite, symlink and cross-filesystem behavior. Keep recursive deletion out of the default remove call. Path.Join is lexical and cannot enforce containment.
  Reviewed BeginReplace, FinishReplace, CancelReplace and Position with the compiler-provided modules. RC2 adds bounded IO.Files.Copy and CopyReport. The lower-level streaming client passed across filesystems. IO.Files adds Size, Seek, Truncate, Sync, Remove, Rename and FinishDurable, and IO.Directories adds Remove, over the compiler's bindings B1–B7 and InstallDurable; the files and directories suites test each with both compilers, including injected failures. See [file management operations](../oberon-ecosystem/specifications/FILES-OPERATIONS.md).
- [x] Test missing, existing, denied, empty and large files. Inject short writes, failed close, failed publication and cleanup. Distinguish atomic visibility from durable storage. Verify copied stale identities cannot reach newly opened handles.
  Both builds passed the scripted cases, competing publishers, directory cursor reuse, and [checked Linux review](../oberon-ecosystem/specifications/FILES-OPERATIONS.md#checked-linux-acceptance). Durability remains unimplemented.
- [x] Decide the minimum Process execution API with a client that launches, waits, cancels and reaps a child. Use explicit arguments. Keep pools, pipes for jobs and scheduling policy in Workers.
  [Process.Children](../oberon-ecosystem/specifications/PROCESS-CHILDREN.md) has a contract and oracle. Host.Children is compiler-provided, and the process suite runs the native client through every PX case with both compilers. Workers cannot substitute for arbitrary argument vectors.

### 6. Everyday text

- [x] Review Join, Repeat, Reverse, PadLeft, PadRight, RemovePrefix, RemoveSuffix, SplitLines, IndexOfAny and ReplaceFirst against existing Cut, Fields, IO.Lines and Builder. Publish only operations with a clear advantage and bounded behavior.
  Keep Join, Repeat, RemovePrefix, RemoveSuffix and incremental lines. Use Text.Fmt for padding and Cut for first-match composition. Character classes and grapheme reversal remain separate design work.
- [x] Test empty separators, empty and absent fields, embedded NUL, supplementary scalars, combining marks, CRLF and trailing delimiters. Specify scalar reversal versus grapheme reversal. Keep full Unicode segmentation in Unicode. Check size arithmetic before expanding text.
  The text and utf8 suites check expansion bounds, scalar positions, non-ASCII input, empty fields and line boundaries. See [managed text](docs/Text.md#managed-strings).

### 7. Real numbers and formatting

- [x] Define Text.ParseReal and FromReal with locale-independent grammar, round-trip precision, negative zero, subnormal, overflow and nonfinite policies. Compare binary64 results to independent vectors.
  Keep Text.Real.Scanner separate. Syntax errors take precedence over overflow at the token start. FromReal requires a finite input. Use Text.Real.FormatBytes or Text.Fmt.Fixed for checked conversion. The real suite uses independent binary64 vectors. See [real conversions](../oberon-ecosystem/specifications/CONVERSIONS-REAL.md).
- [x] Review [Text.Fmt](../oberon-ecosystem/specifications/TEXT-FMT.md) for Hex, Int, Fixed, field widths, alignment and precision. Consider Scientific separately. Test ties to even, carry across a decimal point, short destinations and unchanged builder snapshots after refusal. Keep compile-time format literals a separate language decision.
  Text.Fmt measures field width in scalars. Builder budgets use bytes. Fixed rounding uses ties to even. Keep scientific notation and compile-time format syntax separate.

### 8. Math and bits

- [x] Review Sqrt, Pow, Exp, Log, Sin, Cos, Tan and Atan2 against compiler intrinsics or a reviewed platform implementation. Set the accuracy and domain-error contract before shipping. Check special values, quadrants, signed zero and boundary inputs against an independent oracle.
  Keep IEEE results and the [math contract](../oberon-ecosystem/specifications/MATH.md#elementary-functions). Sqrt targets correct rounding. Retain the independent corpus and attribution. Sampled errors for Atan2 within 2 ulp and other elementary functions within 1 ulp are empirical.
- [x] Reconcile Bits with native unsigned words and SYSTEM modular operations. Keep ordinary arithmetic checked. Preserve deterministic Random sequences. Secure entropy belongs to Crypto.
  Keep [Bits.U64](docs/Core.md#bitsu64) checked arithmetic separate from explicit modular operations. Random remains deterministic. The bits, random and host-free suites cover the public boundary.

### 9. Networking and platform support

- [x] Verify [real UDP loopback](../oberon-ecosystem/specifications/NET-UDP.md#native-evidence) on Linux IPv4 and IPv6 with both builds, ordinary and remapped statuses. Preserve empty datagrams, sender identity and consumed truncation.
- [x] [Net.TCP.SetNoDelay and ListenShared](../oberon-ecosystem/specifications/NET-TCP-TESTS.md#listener-groups-and-socket-options). Test pending, connected, closed and stale handles, refusal, peer reset and worker loss under both status profiles.
- [x] Record support separately per OS. Linux evidence cannot qualify macOS or Windows. Keep DNS, TLS, HTTP and async adapters independently releasable.
  The qualified target is Linux x86-64 with the pinned compiler-provided modules and Gritpack 1.2.90 with Taxis.

Untested means there is no qualification claim. Processing Windows-style paths on Linux does not exercise a Windows host.

| Operation | Linux x86-64 | macOS arm64 | Windows | Evidence |
|---|---|---|---|---|
| Process.ArgumentCount, Argument, ProgramName | Tested with real argv, both builds | Untested, no provider | Untested, no provider | console, console-host |
| Process.Environment | Tested with the real environment, both builds. Native Unrepresentable conversion pending (PR09) | Untested | Untested | console-host |
| Time.Now | Tested, CLOCK_MONOTONIC | Untested | Untested | time |
| Time.Wall | Tested after the epoch. Host time before the epoch traps, not exercised | Untested | Untested | time |
| Time arithmetic, simulation and WaitMillis | Tested, both builds, unoptimized and -O | Untested | Untested | time |
| Process.Children | Tested with the native client, both builds | Untested, no provider | Untested, no provider. Terminate will be Unsupported | process |
| Portable byte, text, binary, math and clock arithmetic | Tested, including the advertised heap-free subset | Untested | Untested | heap-free, host-free, binary, text, math, time |
| Console stdin, stdout, stderr | Tested | Untested | Untested | console-host |
| Files, position, streaming and atomic replacement | Tested, no durability promise | Untested | Untested | files-host, config-file-host, settings-host |
| Directory creation, metadata and traversal | Tested | Untested | Untested | directories-host |
| TCP, readiness and UDP | Loopback and remapped statuses tested | Untested | Untested | tcp, ring-tcp, udp-host, relay-tcp |
| Additional file operations B1–B7 | Tested, both builds, with injected failures | Untested, no provider | Untested, no provider | files, directories |

### 10. Release evidence

- [x] Candidate package installation and fresh-consumer DX. On both pinned builds, install and restore portable and checked-host clients from empty homes, verify the locked payload and run at default and -O. Compare all 29 public 0.1.0 procedure headers and run the unchanged compatibility client.
- [ ] Public delivery. Publish under a fresh version with migration notes for any incompatible changes. Repeat the clean install and frozen restore checks against the published capsule and verify its digest.
- [x] Run the [native suite](../oberon-ecosystem/TESTING.md) and reference applications on identical inputs with the pinned debug and release compilers. Each passed 60 runnable suites, 12 remapped status suites and 11 heap-free suites. Profiles overlap. The process suite now passes too. Repeat after any input or tool change.
- [x] Benchmark repeated-prefix searches, snapshot allocation, one-byte file transfers, lookup at increasing open-handle counts and steady-state arena reuse. Record workload, peak memory and median timings before optimizing.
  RC2 integrates PERF1 block decoding, bulk snapshots and indexed handle lookup. The [file guide](docs/IO.md#iofiles) covers Copy. RC1 measured both optimized compiler outputs on Linux x86-64. Each passed 560 timed search cases, plus allocation probes on both heaps, file transfers with one-byte and 512-byte caps, lookup through 4,096 handles and seven-round arena retention and rewind. Load varied. Use medians for workload characterization only. Preserve the earlier complexity gate and rerun affected measurements after changes.
- [x] **Release requirement: worst-case linear substring search.** Bytes.Find, Contains and FindRange, Text.Find, FindFrom, Contains and LastIndex (and through them Count, Cut, Replace and Fields), and Text.Strings.Find must do O(n + m) work in the worst case, including preprocessing and extent scans, with O(1) auxiliary words and unchanged signatures and results. Acceptance needs: a differential oracle over all short binary strings; comparison counts from an instrumented copy of the shipped code against a fixed linear bound, with the old repeated scan shown to fail it; both pinned builds at default and -O; and a rerun of the batch-17 adversarial grid. Contract, bound, proofs and acceptance: [Substring search](../oberon-ecosystem/specifications/SEARCH.md).
- [x] **Release requirement: runnable heap-free clients** (owner ruling C10). Every module advertised as heap-free needs a runnable `--heap none` client that exercises it, at default and -O on both builds. An unused import does not demonstrate the promise. See the [module inventory](README.md#heap-free-modules) and [native checks](../oberon-ecosystem/TESTING.md#heap-free-coverage-c10).
- [x] Reconcile [module navigation](README.md#modules), [signatures](docs/Signatures.md), examples, ownership, failure contracts and [tasks](TODO.md). The installed audit checks 39 modules, 441 procedure rows, 38 types and 196 constants. Five complete example programs are compiled. The other call fragments have static checks.

## Package boundaries

The [catalogue](../oberon-ecosystem/PACKAGES.md) tracks separate releases for Collections, Algorithms, Encoding, Unicode, DateTime, Decimal, Crypto, JSON, TOML, CBOR, COSE, HTTP, TLS, DNS, Reactor, Async and other specialized libraries. The [Residiuum programme](../oberon-ecosystem/specifications/RESIDIUUM.md) supplies integration requirements. The private driver and its authentication and retry policies stay with Residiuum.

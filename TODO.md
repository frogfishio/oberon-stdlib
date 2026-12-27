# Standard library · 1.1.0

The [1.0 completion plan](STDLIB-1.0.md) records the proposed release scope, decisions and acceptance gates. This file tracks the next implementation tasks.

## Source release

- [x] Prepare the MIT source package and update all 35 in-tree client pins to 1.0.0. The [migration guide](docs/Migration.md) covers earlier releases.
- [ ] Publish the reviewed source package to Gritpack and record the registry digest.

The [RC4 review](RC4.md) and [previous release checklist](STDLIB-1.0.md#10-release-evidence) preserve the original evidence. The owner deferred further qualification for this release.

## 1.2 · a stranger's path that stays in a folder

- [ ] Add a call to Path that joins a name from outside, such as from a request, an archive or a form, to a folder of ours and refuses
  to leave it. `Join` follows `..` out of the folder, which is right for paths of our own.

  The heading to agree on:

```oberon
PROCEDURE Inside*(flavor: INTEGER; folder, name: STRING; VAR result: STRING): INTEGER;
```

  - Ok, and `result` is the folder with the name behind it, without `.` and `..`. `result` changes only on Ok and Folder.
  - Folder, a new status, if the name means the folder itself, such as an empty one, `.` or `a/..`. `result` is the folder. A server
    asks for it in one line and sends its start page. A program that deletes or overwrites what a stranger names must not get its
    whole folder with Ok.
  - Outside, a new status, if the name climbs above the folder anywhere, also when it comes back: `a/../../data/b`.
  - AnchoredChild if the name starts at a root or names a drive. InvalidPath, InvalidFlavor, Unsupported, TooLarge and NoMemory as with
    `Join`. A `..` in the folder itself is allowed, since the folder is ours.
  - To decide: whether Windows also refuses names that the system reads in its own way, such as `NUL`, and names that end in a dot or
    a blank.

  What it cannot promise, because Path never looks at the disk:

  - A link inside the folder can lead out of it, and `result` goes through it. Only opening the path step by step without following
    links prevents that, which needs a call of the system that we do not have.
  - Somebody who can write in the folder can put a link there after the check.
  - It does not say that the file exists, or that two different names are not the same file, as with small and capital letters on a Mac.

  Tests: every place for `..`, both separators under both flavors, a drive and a share as the name, 0X, a folder that is `/`, `.` or
  `../data`, `result` unchanged after each refusal, and Folder for
  every name that means the folder.

## 1.2 · STOPGAP numbers

Each number stands in LIMITS.md, and nobody recorded why it is what it is. All of these must be additions: 1.x never changes what a
call does.

- [ ] STOPGAP, away in 1.2: `MaxPlaces` = 18 in Text.Real and Text.Fmt. 1.0E-20 becomes 0 with 18 zeros behind the point, and there is
  no way to ask for more. `MaxPlaces` and `FixedMaxBytes` are constants that programs size arrays with, so they stay and a new call
  takes more places. The smallest REAL has 1,074.
- [ ] STOPGAP, away in 1.2: `MaxLineBytes` = 4096 in IO.Files.Lines and IO.Memory.Lines. A longer line of data is refused. Add an
  opening call that takes the longest line, and keep 4096 for `Open`.
- [ ] STOPGAP, away in 1.2: blocks of 512 bytes in `ReadAll`, `Replace`, the line readers and the console, and 4096 in `Copy`. Each
  block is a call of the system. A copy of 32 MiB on a Mac took about 680 ms with 512,
  140 ms with 4096 and 62 ms with 32768 (28 December 2026, with other work running). Measure on Linux too, then choose one with its
  reason. No caller sees the change.
- [ ] `IO.Fmt.HexPrefix` ends at an offset of 2^32 - 1, and its -1 does not say why. Add a call that takes any offset and gives a status.

## 1.2 · wish: a clock that runs on while the computer sleeps

Nobody has promised this yet. It needs a new call in Host, so in the compiler.

- [ ] `Time.Now` stands still while the computer sleeps. A program that asks whether 15 minutes are over gets the wrong answer
  after a closed laptop: a login that should have ended still counts. `Wall` is no way out, since somebody can set it back.
  Both systems leave the sleep out today: Linux with CLOCK_MONOTONIC, the Mac with CLOCK_UPTIME_RAW. The text of `Time` says so
  since 1.1.0.
  - A second clock counts it: CLOCK_BOOTTIME on Linux, and on the Mac CLOCK_MONOTONIC_RAW or mach_continuous_time. The name
    CLOCK_MONOTONIC_RAW alone will not do for both: on Linux that clock leaves the sleep out too.
  - `Now` keeps its meaning. A time limit for work of the computer itself is right as it is.
  - An `Instant` of one clock must not be compared with one of the other. Decide whether the new clock gets a type of its own.
  - A wait of the system for so many milliseconds is a separate question: look at what it does
    during sleep before promising anything.

## 1.2 · wish: who can read an open file

Nobody has promised this yet. It needs support in Host.Files, so in the compiler.

- [ ] A program that reads a secret, such as a key file or a file with passwords, should be able to refuse one that other users can
  read. `IO.Files` tells the size of an open file, but not its mode or its owner. To ask about the name instead would say nothing
  sure: a moment later another file can have that name.

```oberon
TYPE Access* = RECORD mode*, owner*: INTEGER END;
PROCEDURE AccessOf*(VAR f: File; VAR access: Access): INTEGER;   (* in IO.Files *)
PROCEDURE EffectiveUser*(VAR user: INTEGER): INTEGER;            (* in Process *)
```

  - `mode` has the lowest 12 bits, so 180H stands for 0600. `owner` is the number of the user.
  - `AccessOf` asks about the open file and not its name, as `Size` does. IO.Ok, IO.Closed, or IO.Failed, with Unsupported as the reason
    on Windows. `access` changes only on IO.Ok.
  - `EffectiveUser` gives a status of Process, and Unsupported on Windows. `user` changes only on Ok.
  - The text must say that an access list beyond the mode, as on a Mac or over NFS, stays unseen.

## 1.2 · wish: lock an open file

Nobody has promised this yet. It needs a new call in Host.Files, so in the compiler. It comes from oberon-kv.

- [ ] A program that replaces a store wants to open a small file that is never deleted, lock it, check and replace the store, and
  close it.
  - An exclusive lock on an open `File`, in two forms: one waits until it has the lock, and one answers at once if somebody else has
    it, with a status or a reason of its own and not a plain IO.Failed.
  - The system frees the lock when the File is closed and when the program ends, also when it is killed. Nothing is left to clean up.
  - Two Files that the same program opened separately exclude each other too. `flock` on Linux and the Mac does this. The older record
    locks of `fcntl` belong to the whole process and do not. Windows has `LockFileEx`.
  - A file system that cannot lock gives Unsupported, never a silent success.
  - The text says that only programs that ask for the lock are kept out, and what is not promised on a network file system.
  - A shared lock for readers is not needed yet.

## 1.2 · wish: open for reading without waiting

Nobody has promised this yet. It needs support in Host.Files, so in the compiler. It comes from oberon-kv.

- [ ] `OpenRead`, and so `ReadAll`, waits on a named pipe until some program writes into it. A program can ask
  `IO.Directories.Inspect` first, but a pipe that takes the place in between still holds it up.
  - `ReadAll` opens without waiting, asks for the kind of the open file, and refuses what is not a regular file. On Linux and the Mac
    that is O_NONBLOCK and then `fstat`.
  - `OpenRead` goes on waiting, since somebody may read a pipe on purpose. Its text says so.
- [ ] `IO.Directories.Inspect` says Link and nothing about the file that the link names. A second form follows links, and gives
  Missing for a link that leads nowhere. With the point above, oberon-kv no longer needs this one.

## Later research

- [ ] Evaluate [typed, generation-checked record tokens](../oberon-bench/ARENA-LOOKUP.md) after 1.0. Preserve recoverable stale-handle results and the current trapping rules for stale pointers. Keep the indexed owner tree for RC4. No new compiler dependency or syntax is approved.

## Implemented foundations

- [x] Recover from explicit NEW refusal in Arena, Path, IO.Files, IO.Files.Lines, IO.Directories and Process.Children. See the [regression suite](tests/new-refusal/check.capt).

- [x] Add bounded [IO.Files.Copy](docs/IO.md#iofiles) with separate source and destination reports, atomic replacement and discard on overflow.

- [x] Add Binary.ReadU16LE, TakeU16LE and WriteU16LE, then the U32LE family. Test every short prefix, exact-end and unaligned access, stale tails and atomic refusal.
- [x] Add the U64BE and U64LE families using native UINT64. Verify all-ones and the little-endian generation field against independent vectors.
- [x] Complete all signed widths, single-byte fields and strict unsigned and ZigZag varints. See the [acceptance matrix](../oberon-ecosystem/specifications/BINARY-TESTS.md).
- [x] Extend integer parsing and formatting to UINT64 and explicit bases. Follow the [integer conversion plan](STDLIB-1.0.md#2-integer-conversions).
  Text covers both integer domains. The host-free suite exercises both with the compiler-provided RC pair. Retain the bounded Text.Unsigned API for byte fields.
- [x] Add [IO.Relay](docs/IO.md#iorelay) for bounded Copy, CopyN and Discard. The earlier relay-tcp example drove the same pump across all three jobs.
- [x] Run the negative compile probes of [proposal 0004](../oberon-ecosystem/proposals/0004-io-providers.md) case E: an omitted ReadSome, a wrong mode, a same-layout distinct state and a stored borrowed array.

Use the [historical review](../oberon-ecosystem/STDLIB-REVIEW-2026-12-18.md) for evidence and the [module guide](README.md) for the current API. Checked items have review or regression evidence. Preserve existing calls. Use compiler-provided modules for checked host operations.

## P0 · safe binary input

- [x] Add `src/Binary/TakeU32BE.ob` alongside TakeU16BE. Expose the same status constants and parameter order.

```oberon
PROCEDURE TakeU32BE*(src: ARRAY OF BYTE; VAR remaining: Bytes.Range;
                     VAR value: INTEGER): INTEGER;
```

- [x] Validate the range before testing availability, using subtraction to avoid overflowing start + count. InvalidRange leaves both outputs unchanged. For valid counts 0 through 3 return NeedMore. Otherwise decode unsigned big-endian into INTEGER, advance start by four, subtract four from count and return Ready. No allocation.
- [x] In tests/ranges use a nonzero start and prefill the entire unused tail with FF. Retry each short prefix with the same cursor and value 42. Test exact end, one extra sentinel, invalid negative and maximum INTEGER bounds, and two consecutive fields. FF FF FF FF yields 4294967295.
- [x] Test ReadU32BE and WriteU32BE independently against 01 02 03 04 → 16909060. Reject writes of -1 and 4294967296. Check short destinations, canaries and unchanged cursors. Extend the frames client with a split length and body. Enforce the application limit before reserving space.

## P0 · move between scratch and retained values

- [x] Implement [BYTES interop](../oberon-ecosystem/specifications/BYTES-INTEROP.md) in Bytes.Managed. Freeze(src, used, value) delegates to FreezeRange(src, used, part, value). CopyFrom(value, part, dst, dstStart) performs an exact copy. Require part to fit the live prefix even when capacity is larger. Document which calls allocate.
- [x] Test empty end slices, embedded zero and FF, a shorter second read, mutation after snapshot, invalid used and a destination short by one. Preserve the old value or entire destination on refusal. Keep raw BYTES independent of UTF-8 validation. If the compiler cannot construct the bounded snapshot, submit a minimal reproducer before accepting a fallback.
- [x] Migrate IO.Files.ReadAll, Replace and IO.Memory.Lines to Bytes.Managed.
- [x] Compare output and allocation counts on one-byte reads, 4095/4096/4097 bytes, limit and limit + 1. Inject read, write, close and rename failures. Keep the first failure and cleanup detail, remove temporary files and verify destination visibility.
  File conformance covers failure and the limit boundary. Both RC1 builds measured identical ReadAll allocation counts at one-byte and 512-byte caps, including 4,095, 4,096 and 4,097 bytes.
- [x] Compare Text.Encode, Text.Replace and Text.Builder against the same encoded-size boundary. Use reduced limits to force expansion with four-byte scalars. Check the last fitting append, refusal of the next scalar, retained snapshots and invalid UTF-8 at every split.
  Reduced-limit tests and the shared text boundary audit check the last fitting value, atomic refusal, scratch reuse and retained results.

## P1 · make the common path obvious

- [x] Compile three short clients from documentation. Read a bounded settings file and report byte offsets, stream arbitrary-length input with a bounded IO.Lines scanner, and drain an IO.Buffered ring to TCP across wrap and would-block. Show a complete cleanup path and what survives the next read.
- [x] Publish per-operation contracts for byte vs scalar offsets, borrowed vs retained data, exact vs partial consumption and output state on failure. Cover a zero-size request, no progress, EOF after a prefix and a provider returning an impossible count. Never retry an accepted prefix.
  [Guides](README.md#modules) document units, ownership, progress and failure outputs. [Runnable clients](docs/Examples.md) complement the call fragments.
- [x] Audit Arena.Release, IO.Files.Close and IO.Files.Lines.Close with copied handles and slot reuse. Force slot reuse and epoch change. A stale copy must never operate on the replacement. Measure oldest and newest handle lookup and bounded live memory under repeated open and close. Include page rounding and state overhead in examples.
  Stale identity tests passed. The handle grid measures the oldest and newest open handles independently. RC2 indexes file and line-reader identities by successive bits. Newest lookups cost more. Oldest lookups avoid a linear scan.
- [x] Install and restore portable and checked OS clients from empty projects. The compiler provides Host and SYSTEM. Consumers need one package. Keep typed socket registration available to AsyncIO.
- [x] Verify real Net.UDP on Linux, including zero-length datagrams, truncation and would-block. See [native evidence](../oberon-ecosystem/specifications/NET-UDP.md#native-evidence).

## Optional follow-ups

- [ ] Faithful Atan2 that carries the residual of y/x. The current bound is under 2 ulp. See [elementary functions](../oberon-ecosystem/specifications/MATH.md#elementary-functions).
- [ ] Evaluate a Math.Sqrt intrinsic if profiling justifies it. The compiler has the REAL and UINT64 bit view. Bits.FromReal and Bits.ToReal remain an isolated experiment outside the RC4 surface.
- [ ] Exact-result fast path for Text.Real parsing. Admit it only with bit-identical corpus results and a benchmark. See [Text.Real](../oberon-ecosystem/specifications/CONVERSIONS-REAL.md).

## P2 · release discipline

- [x] Check the [module guide](README.md#modules) against all exports, retain all 441 RC3 signatures and run the unchanged 0.1.0 client.
- [x] **1.0 requirement:** worst-case linear substring search in Bytes, Text and Text.Strings (see [STDLIB-1.0 §10](STDLIB-1.0.md#10-release-evidence)).
- [x] **1.0 requirement (C10):** a runnable `--heap none` client for every module advertised as heap-free. See the [module inventory](README.md#heap-free-modules) and [native checks](tests/heap-free/check.capt).
- [x] Benchmark large repeated-prefix misses in Bytes and Text, short-read allocation and file lookup before changing algorithms. Record compiler hash, heap mode, peak memory, sizes and median timings. Require the same answers on both builds.
- [x] Review [Bosun](bosun.capt) results for the working tree. All 33 suites have passing records, including process. The frozen replay remains open above.

## Residiuum · P10

- [x] [Net.TCP.SetNoDelay and ListenShared](../oberon-ecosystem/specifications/NET-TCP-TESTS.md#listener-groups-and-socket-options). Test pending, connected, closed and stale handles, refusal, peer reset and worker loss under both status profiles.

See the [dependency gates](../oberon-ecosystem/specifications/RESIDIUUM.md).

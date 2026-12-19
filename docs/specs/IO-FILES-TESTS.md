# IO.Files · acceptance cases

17 December 2026 · [File API](IO-FILES.md) · Native Linux read and write profiles

Run first with a deterministic intrinsic simulator recording calls, identities, byte ranges, progress
and failure stages. Replay applicable cases with independent importing clients in a private temporary
directory on each supported target. Use distinct old, new and sentinel contents. No user files.
Preseed counts, outputs and every Report field with unrelated values. Check exact file bytes,
ownership, remaining entries, status and reason after each step. All successful acquisitions require
exactly one logical close. Do not probe a stale native identifier directly.

## Native read profile

Run `bosun files` at the repository root (arguments as in the [README](../../README.md#running-the-tests)); its `native` entry covers this.
Linux x86-64, 17 December 2026, compiler SHA-256
`13bb9e06f857d712125d6b63514d6e31fd6b8d16ea4334e00323a74bd5bd4ad1`.
The harness copies the provisional Host.Files module into a disposable
stdlib tree and links a test-only Rust shared library. The OS fixture opens
existing regular files, provides bounded reads and closes the descriptor.
It can limit transfer size and inject separate read and close failures.
The array bridge copies live octets individually for this ABI. No test
binding, foreign declaration or fault injection is part of stdlib source.

Native checks cover absent, empty, directory, FIFO and UTF-8 paths, rejected
NUL, cursor sharing, independent opens, stale slot reuse, invalid ranges,
stable EOF, bounded binary reads, too-large rollback and independent read
and close errors. File and memory clients compile the same Replay.Check
loop for N02, N12, N15 and N18. Short-read caps are 1, 3 and 512 bytes for
the first three. N18 uses 512. N26–N29 exercise failed open, early close,
failure reporting and shared read-ahead. The runner verifies unchanged
fixture bytes and entries, equal acquisition and close counts and no second
close through an old alias. Both programs reported zero live records.
## Compiler handoff

Linux x86-64, 17 December 2026. Compiler SHA-256
`a35b3e0cbed23bc971955616e76147a96370f0b1e6f785b424205b1745c168c4`
passed both profiles of `bosun files`.

```sh
bosun files std=$CAPTAIN/std debug=$OBERON_DEBUG release=$OBERON_RELEASE \
  gritpack=$GRITPACK rustc=$RUSTC scratch=$TMPDIR
```

The `native` entry binds the deterministic fixture. The `provided` entry binds the compiler Host.Files. Please keep the `provided` entry in compiler regression coverage. It binds
oberon-host in a disposable three-package workspace without foreign test
objects. The client exercises missing files, exclusive create, truncation,
interleaved append, stale aliases, wrong modes, binary replacement with NUL,
bounded ReadAll and the N02, N12, N15 and N18 line loop. Keep Handle and
Stage opaque. CreateStage supplies the writer. Install reports publication
separately from the reason. Cleanup must retire only the owned stage even
after Unknown. The library never retries an uncertain install.

Both commands launch two writers. Exactly one creates an exclusive file.
Each publishes forty 4096-byte versions. A separate reader samples the
target, accepting only the original and either complete replacement.
The runner checks the final bytes and directory entries. This tests visibility
in a trusted local directory. It makes no crash-durability guarantee.

The second command runs the Linux fault fixture. It checks short writes
of 1, 2 and 1 bytes, exact progress on storage exhaustion and suffix retry,
broken providers, close and cleanup diagnostics, staging name collision,
old readers, symlink replacement and uncertain publication after rename.
It also repeats the read suite above. All clients reported zero live records.
Other targets and adversarial directory races remain unverified.

## Modes, paths and identity

| ID | Probe | Expected |
|---|---|---|
| F01 | OpenRead on absent path, empty file and populated file | Missing without creation, stable End, then exact bytes from offset zero respectively. |
| F02 | Race two Create operations for one missing name | Exactly one success, one Exists. Winner's bytes survive. No check-then-open sequence. |
| F03 | Create on existing file then OpenTruncate | Exists preserves old contents. Successful explicit truncation leaves length zero before first write. |
| F04 | OpenTruncate and OpenAppend separately on missing files | Each creates an empty writable file. Missing parent fails without creating directories. |
| F05 | Existing "a", two append handles. Alternate successful single writes b, c, d | Final "abcd" even though both opened before b. Verify every primitive append selects the current end. |
| F06 | Empty path, embedded NUL followed by suffix, unrepresentable path | InvalidPath without native open. No accidental access to the prefix preceding NUL. |
| F07 | A valid multibyte path with spaces, directory, denied file and unsupported special file | Exact name round-trips on supporting hosts. Remaining cases fail safely with IsDirectory, Denied and Unsupported under controlled fixtures. |
| F08 | Call OpenTruncate on an active reader using a different target | Busy before target mutation. Original next byte and identity unchanged. |
| F09 | Open the same file twice and interleave reads and closes | Independent positions. Closing one leaves the other usable. |
| F10 | Close fresh, close active, close again. Inject failure on first active close | Inactive returns Closed without a host call. Failed close retires ownership. No second host close even after identifier reuse. |
| F11 | Copy a live File, close original, reopen new file with recycled native slot. Attempt write and close via old copy | Either assignment is statically forbidden or stale operations cannot affect the new resource. Verify fresh identity. |
| F12 | Existing final symlink to a sentinel file in a trusted fixture | Exclusive Create fails. Replace changes only the link entry or rejects as unsupported. Referent bytes never change. |

## Transfers

| ID | Probe | Expected |
|---|---|---|
| F13 | Invalid range, valid zero length, positive count on inactive file | InvalidRange, Ok, Closed. Each n = 0 with no host access. |
| F14 | Read on append handle, write on read handle | Failed with WrongMode and n = 0. No changes to file or destination. |
| F15 | Request four bytes at offset 1. Script two data bytes then End | Ok with n = 2, only those two destination bytes changed. Next positive read gives End. Later append is invisible until reopen. |
| F16 | WriteAllRange of middle four bytes, scripted counts 1, 2, 1 | Three requests on remaining suffixes, sent = 4. Neither guard byte appears. No extra probe. |
| F17 | Same range, accept two then storage full | NoSpace, StorageFull, sent = 2. File contains exact prefix. Retry only remaining bytes. |
| F18 | Inject zero progress, excessive count and nonzero stop count separately | NoProgress or ProviderError per IO. No retries or use of invalid counts. |
| F19 | Successful write followed by close failure, then repeat with a prior write failure | Caller observes close failure independently. Earlier accepted bytes remain counted. Capture first Reason before Close. |

## Bounded whole-file reads

On every failure preserve the caller's BYTES sentinel. Every read report has publication NotApplicable.
Exercise with scratch sizes 1, 3 and 512, repeated short transfers and stale size hints.

| ID | Probe | Expected |
|---|---|---|
| F20 | Negative limit and an absent path | Failed, Validate, InvalidLimit. No open, read or close. |
| F21 | Limit zero with empty and one-byte files | One positive probe in each. Empty succeeds. Nonempty fails with Read and TooLarge. |
| F22 | Limit 4, payload 00 FF 0D 0A | Exact success after End probe. No text decoding, line conversion or terminator. |
| F23 | Limit 4, payload length 3, 5 and one million | Short file succeeds. Longer files stop at five observed bytes and close once. |
| F24 | Exactly four bytes then a failed limit probe | Failed read, never TooLarge or success. |
| F25 | Maximum INTEGER limit and a small file | No eager allocation proportional to limit and no overflow in probe arithmetic. |
| F26 | File advertised as 0 or huge, actual live bytes vary during reads | Decide from actual transfers alone. Never publish unwritten tail or claim a stable concurrent snapshot. |
| F27 | Fail open, mid-read, or close after clean EOF | No close after failed acquisition. Other paths close once. First failing stage Open, Read or Closing. Output unchanged. |
| F28 | Read error and close error, then a successful call reusing report | Primary Read and original reason survive with separate closeReason. Success clears stale errors and publishes only new bytes. |

## Atomic publication

Use old contents "old" and a distinct multi-chunk new payload. Repeat with the target initially
absent. Record only this operation's effects. A staged file may exist before installation.

| ID | Probe | Expected |
|---|---|---|
| F29 | Replace existing and absent paths with binary or empty payload | Ok and Published. Exact bytes at destination. No owned temporary entry remains. |
| F30 | Host lacks atomic install or private staging | Failed and Unsupported before target mutation. No destructive fallback. |
| F31 | Force a temporary name collision with unrelated sentinel entry | Never overwrite or remove it. Acquire a different private entry or fail cleanly. |
| F32 | Fail staging open, first write, later write or staging close | NotPublished. Target unchanged or absent. No publish call. Close acquired handle once and attempt owned cleanup. |
| F33 | Write fails, close fails and temporary removal fails | Report primary Write, both secondary reasons and NotPublished. Record surviving owned temporary entry. |
| F34 | Definite installation failure after successful close | Publish stage with NotPublished. Old target intact. Remove only owned staging entry. |
| F35 | Lose acknowledgement before or after actual install | Both return Failed, Publish, Unknown. Either old or new complete value possible. No blind retry, rollback or deletion of a reused temporary name. |
| F36 | Observe destination before and after every simulated operation and during repeated native replacements | Every successful fresh open returns a complete allowed version. No missing window for an existing target. Record unsupported host behavior separately. |
| F37 | Two writers interleave staging, then publish in controlled order | Last successful installation wins. Neither writer removes the other's staging file. |
| F38 | Force partial writes on every staging transfer | Publish once only after all bytes and successful close. No duplicate prefix or silent short success. |

## Integration gates

| ID | Probe | Expected |
|---|---|---|
| F39 | Replay [NextText file cases](IO-LINES-TEXT-TESTS.md) with short reads, split CRLF, invalid UTF-8, oversize recovery and early exit | Same values and diagnostics as memory input. Exactly one close per successful open. |
| F40 | Inject line-reader read failure followed by close failure | Save Lines.ReadStatus and Lines.FileReason before closing. Observe independent close reason afterward. Reader inactive even on failure. |
| F41 | Alternate reads on an admitted handle copy and the original before either closes | Shared progress, shared terminal condition and one retirement. Independent opens retain independent positions. |

Record revision, host profile, filesystem, capabilities and actual evidence level. Scripted models
exercise library decisions. Native integration must establish host behavior separately. A successful
visibility test cannot establish power-loss durability.

### Whole documents · 17 December 2026

Both compiler handoff commands passed F42–F46 on the Linux compiler above.
F47 uses the fault fixture. The harness independently compares disk bytes.

| Case | Input or action | Expected result |
|---|---|---|
| F42 | Negative limit on missing path, then zero limit | InvalidLimit before open, then Missing. Preserve output. |
| F43 | Invalid continuation at byte 3 after a lead at 1, then an incomplete four-byte sequence at 511 | Decode and InvalidUTF8 at 1 and 511. A smaller budget returns TooLarge and clears errorAt. |
| F44 | 511 ASCII bytes followed by a four-byte scalar | 515 bytes decode to 512 scalars across the read boundary. |
| F45 | Write café, a smiley, NUL and CRLF | Exact 12 bytes. Limit 11 fails unchanged, 12 succeeds. Empty file fits zero, nonempty fails. |
| F46 | Save the returned string, replace the file with empty text and read again | Original retained string can recreate the exact document. |
| F47 | Fail close on malformed input, read one byte at a time, exhaust storage midway through a scalar | Close wins over decode. Short reads succeed. Failed write cleans staging and preserves the old file. |

### Design checks · 17 December 2026

A reference model checked 324 combinations of payload length, limit, short-read size and
close outcome. A private temporary directory on the local host exercised exclusive creation,
alternating append handles, independent read positions and 14 staging scenarios with absent or
existing targets. The staging harness simulated failure points by stopping before or after real
filesystem operations. It did not inject kernel faults, test concurrent visibility, verify crash
recovery or run Oberon code. Full intrinsic and native acceptance remains pending.

### Streamed replacement and stale handles · 18 December 2026

Working tree, under review (batch W1-4). tests/files (its `native` and `provided` entries) passed on the pinned
debug and release compilers with the fixture and the real Linux host. An independent oracle supplies
expected reads and disk bytes. See [file management operations](FILES-OPERATIONS.md).

| Case | Input or action | Expected result |
|---|---|---|
| F48 | ReadAll of 0, 1, 511, 512, 513, 4095, 4096 and 4097 bytes at limit − 1, limit and limit + 1, with host reads capped at 1, 3 and 512 bytes | Status, every Report field and content match the oracle. One-byte reads make exactly min(size, limit) + 1 host reads and one close. Allocation counts are identical for every cap. |
| F49 | Retire a File, Lines.Reader or Replacement, then force the fixture to hand its native slot to a new handle | A stale copy returns Closed or Inactive with no host call. Its outputs and the new handle's bytes and position are unchanged. |
| F50 | Staged writes failing after 0, 1, 512, 4095 and 4096 bytes, early user Close, Finish and Cancel through copies, and writer close or cleanup failure | Any failed host write poisons the replacement and wins in Finish, then a writer close failure. Cancel reports Closing, then Cleanup. The old target stays intact. A second Finish or Cancel returns Closed, Validate and Inactive. |

# IO.Files · file management operations (§5)

18 December 2026 · Wave 1 review candidate · [File API](IO-FILES.md) · [Directories](IO-DIRECTORIES.md)

This page covers the [1.0 plan §5](../../STDLIB-1.0.md#5-filesystem-and-processes)
operations. Each one is either implemented with checked Host bindings that
already exist, or waiting for a named binding. Nothing is emulated. In
particular there is no copy-then-delete rename, no seek built from reopening,
no durable publication without a sync primitive and no recursive deletion.

## Inventory against the pinned platform

The pinned Linux x86-64 v1 profile (compiler `3256bfc4…` debug and `dfcebe75…` release)
registers these checked intrinsics. The `rename`, `unlink`, `truncate`,
`removeDirectory` and `status` trampolines exist only inside the runtime. Oberon code cannot call them.

| Module | Checked bindings |
|---|---|
| Host.Files | OpenRead, Create, OpenTruncate, OpenAppend, ReadSome, WriteSome, Close, CreateStage, Install, Cleanup |
| Host.Directories | Separator, IsSeparator, Create, Inspect, Open, Next, Kind, OpenChild, Close |

| Operation | Outcome | Basis |
|---|---|---|
| Exclusive temporary creation | **Implemented** as BeginReplace | Host.Files.CreateStage |
| Atomic publication of a streamed file | **Implemented** as FinishReplace and CancelReplace | Install and Cleanup |
| Position | **Implemented** for read, Create, OpenTruncate and staged writers | Exact Oberon accounting. No host call |
| Size of a path | Already available as Directories.Inspect | Final entry, link not followed |
| Size of an open file | Binding request B1 | Needs fstat |
| Seek | Binding request B2 | Needs lseek |
| Truncate an open file | Binding request B3 | Needs ftruncate |
| Sync | Binding request B4 | Needs fsync and directory fsync |
| Remove a file | Binding request B5 | Needs unlinkat |
| Rename | Binding request B6 | Needs renameat2 |
| Copy | Not added. Composable from existing calls, see below | No new binding needed |
| Directories.Remove | Binding request B7 | Needs unlinkat with AT_REMOVEDIR |
| Named temporary file outside a replacement | Not requested | BeginReplace covers the publishing use. A caller-visible temporary name needs its own review |

## Streamed replacement

```oberon
TYPE Replacement* = RECORD (* private checked identity *) END;

PROCEDURE BeginReplace*(VAR r: Replacement; VAR f: File; path: STRING;
                        VAR report: Report): INTEGER;
PROCEDURE FinishReplace*(VAR r: Replacement; VAR report: Report): INTEGER;
PROCEDURE CancelReplace*(VAR r: Replacement; VAR report: Report): INTEGER;
PROCEDURE Position*(VAR f: File; VAR offset: INTEGER): BOOLEAN;
CONST Cleanup* = 8; (* Report.stage *)
```

```oberon
status := Files.BeginReplace(r, f, path, report);
IF status = IO.Ok THEN
  WHILE (status = IO.Ok) & More(chunk, live) DO
    status := Files.WriteAllRange(f, chunk, live, sent)
  END;
  IF status = IO.Ok THEN status := Files.FinishReplace(r, report)
  ELSE closed := Files.CancelReplace(r, report)
  END
END;
IF (status # IO.Ok) & (report.publication = Files.Unknown) THEN Reconcile(path) END
```

Use it to publish output that is too large to hold as one BYTES value, for example a generated
file or a copy. Replace(path, value, report) is now exactly BeginReplace, one bounded write loop
and FinishReplace. It has the same contract as before.

**Acquisition.** BeginReplace exclusively creates a private staging entry beside the destination
through Host.Files.CreateStage. It never adopts, truncates or removes a colliding name. f becomes an
ordinary write-only File at position zero. It is not an append handle. If r or f is live the call
returns IO.Failed with stage Validate and Busy. It does not touch the target, either live handle
or its progress. An invalid path fails Validate with InvalidPath before host effects. Host refusal
returns stage Open with the host reason, for example Missing for an absent parent or Unsupported.
On failure both variables are inactive and Reason(f) holds the reason. Report.publication is
NotPublished on every BeginReplace return.

**Writing.** Use WriteSome or WriteAllRange on f. Any transfer that reaches the host and fails
poisons the replacement permanently, including NoSpace, even if a later suffix retry succeeds.
FinishReplace reports the first such failure as primary with stage Write and its original IO
status and reason. An InvalidRange or zero-length request makes no host call and does not poison.
The caller may Close f early. The close outcome is recorded in the replacement.

**Visibility.** FinishReplace closes f if it is still open, then decides in this order. A recorded
write failure wins. Then a failed writer close returns stage Closing. Then comes one atomic
installation by rename in the destination directory. Readers that open the path see the complete
old or new file, never a prefix. On success the result is Published and there are no later
fallible steps. A definite refusal gives Publish and NotPublished. An ambiguous or contradictory
host answer gives Publish and Unknown. Never retry or undo it automatically. Whenever the result is
not Published, the call attempts Host.Files.Cleanup once. Cleanup removes the staging entry only if
the host can still prove ownership. Its failure goes to cleanupReason.

**Durability is separate.** Published means visible, not durable. After a power loss the old
contents, the new contents or an empty file are all possible. A durable publish needs B4: sync the
staged file before installation, then sync the parent directory. Until then no API claims durability.

**Cancel.** CancelReplace closes f if needed, then cleans up the stage. A writer close failure is
primary with stage Closing. Otherwise a cleanup failure is primary with stage Cleanup. Success
returns IO.Ok with stage None. The destination is never touched.

**Ownership.** The live-owner rules for File apply. A copied Replacement shares one state. Finish
or Cancel through any copy retires every copy and the staged writer. Copies of f then return
IO.Closed. A second Finish or Cancel, or one through a stale copy, returns IO.Closed with stage
Validate and Inactive. It performs no host work, even if the fixture hands the retired native slot
to a new replacement. Every Report field is overwritten on every return. errorAt is -1. Exactly
one Finish or Cancel is required per successful BeginReplace. Abandoning a live replacement leaks
the staging entry and its handle.

**Links and devices.** The staging entry lives in the destination's directory, so installation
never crosses filesystems. A final symlink at the destination is replaced as an entry and its
referent is untouched. Parent directories are resolved normally and are trusted. The new file has
mode 0600 under the umask. Permissions, owner, ACLs, hard links and timestamps of the old file are
not preserved. Concurrent publishers race and the last successful install wins.

## Position

Position(f, offset) is an observational query. It makes no host call and never changes
Reason(f). It returns TRUE with the byte offset of the next transfer for an active reader, a
Create or OpenTruncate writer and a staged writer. The offset counts validated accepted bytes from
zero. This is exact because the handle is private, starts at zero and has no seek. It returns FALSE
and preserves offset in three cases: an inactive or stale File, an OpenAppend handle where the
kernel selects the end on every write, and a handle after IO.ProviderError, where a rejected count
leaves the native offset unknown. After B2 lands, Seek updates the same counter.

## Copy needs no new primitive

A file copy is OpenRead, BeginReplace, a ReadSome and WriteAllRange loop, then FinishReplace or
CancelReplace and Close. It crosses devices naturally because it streams bytes and never renames
across filesystems. It publishes atomically. The destination is replaced, and so is a final link
entry. The source follows links as OpenRead does. Mode is 0600 and metadata is not copied. It is
not added in this batch because one Report cannot say which of the two files failed to open or
close. The second question is whether Copy belongs to the Wave 2 reusable-I/O Copy loop. See
Decisions for review in the W1-4 report.

## Binding requests

Each request follows the Host.Files conventions. It returns a file reason from the
[FILES.md table](IO-FILES.md#transfer-and-diagnostics) or an IO status for transfers. An inactive
or stale handle gives Inactive or IO.Closed without a system call. Paths are validated UTF-8
without NUL. There are no raw descriptors.

| ID | Signature | Semantics | Errors |
|---|---|---|---|
| B1 | `Size(VAR h: Handle; VAR bytes: INTEGER): INTEGER` | fstat on the open file. Regular files only. Size is a hint for readers. ReadAll keeps deciding from transfers | Inactive, TooLarge (does not fit INTEGER), Other |
| B2 | `Seek(VAR h: Handle; offset: INTEGER): INTEGER` | Absolute lseek SEEK_SET, offset ≥ 0. Clears a latched End. Refused on append handles | InvalidLimit (negative), WrongMode (append), Inactive, TooLarge, Other |
| B3 | `Truncate(VAR h: Handle; length: INTEGER): INTEGER` | ftruncate on a writable non-append handle. Does not move the offset | InvalidLimit, WrongMode, Inactive, Denied, StorageFull, Other |
| B4 | `Sync(VAR h: Handle): INTEGER` and `SyncStage(VAR ticket: Stage): INTEGER` (fsync of the pinned parent directory after Install) | fdatasync or fsync before close. Directory fsync makes the installed name durable | Inactive, StorageFull, Unsupported (no durable sync on this filesystem), Other. A failed sync leaves durability unknown. Never retry it as success |
| B5 | `Remove(path: STRING): INTEGER` | unlinkat on the final entry. Never follows a final link and removes the link itself. Refuses directories | Missing, Denied, IsDirectory, InvalidPath, Other |
| B6 | `Rename(from, to: STRING; replace: BOOLEAN): INTEGER` | renameat2. replace FALSE uses RENAME_NOREPLACE and gives Exists on conflict. Unsupported if the kernel or filesystem lacks it, never check-then-rename. Final links are moved or replaced as entries. EXDEV gives a new reason CrossDevice. **No copy fallback** | Missing, Exists, Denied, IsDirectory, CrossDevice (new), Unsupported, Other |
| B7 | `Host.Directories.Remove(path: STRING): INTEGER` | unlinkat AT_REMOVEDIR of one empty directory. Never recursive. Refuses a final link | Missing, NotEmpty (new), NotDirectory, LinkRefused, Denied, Other |

When B5–B7 land, IO.Files.Remove, IO.Files.Rename and IO.Directories.Remove keep one call per host
operation. They return IO.Ok or IO.Failed with a reason and preserve the host's atomicity. Recursive
removal stays out of the default call. A future tree removal needs its own review with Walk limits,
no link traversal and explicit partial-failure reporting.

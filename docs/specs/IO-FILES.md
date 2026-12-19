# IO.Files · regular files

17 December 2026 · Design candidate · [Acceptance cases](IO-FILES-TESTS.md) · [IO contract](IO.md)

Use [Path](PATH.md) for explicit lexical operations. File calls never clean paths implicitly.
See [IO.Directories](IO-DIRECTORIES.md) for creation, metadata and bounded directory walks.

Use OpenRead to stream, ReadAll to load a bounded document and Replace to publish a complete
new version. Create never overwrites an existing entry. OpenTruncate makes destructive intent
visible at the call site. Binary operations preserve every byte. ReadText and WriteText use the Text codec without changing line endings.

## Current Linux profile

The surface below and IO.Files.Lines are implemented in Oberon. The
[compiler replay](IO-FILES-TESTS.md#compiler-handoff) uses the platform
Host.Files package. A separate test binding supplies deterministic faults.
The host owns opaque handles and staging identities. Oberon owns range
validation, progress accounting, close ordering and error precedence.

Each File and line Reader contains a private monotonic identity. The
single-threaded module owns a list of active records. Only those records
hold native state or buffered data. Lookup is linear in the number of
simultaneous acquisitions. Close unlinks before releasing state, including
on failure. No stale alias dereferences freed memory. The caller must
close the owner explicitly before losing its final copy. When the identity
space is exhausted, acquisition fails rather than reusing an old identity.

## Start with the caller

These fragments import Files := IO.Files and IO. Assume declared variables and application helpers.
Check the returned IO status. Inspect the operation's own diagnostic when it fails.

### Load a small configuration file

```oberon
status := Files.ReadAll(path, 65536, document, report);
IF status = IO.Ok THEN
  Parse(document)
ELSIF report.reason = Files.TooLarge THEN
  ReportLimit(path)
ELSE
  ReportFile(path, report)
END
```

document is managed BYTES. The limit counts payload bytes. An empty file succeeds, including at
limit zero. On any failure, even an unsuccessful close, document keeps its previous value.
For a large file use [IO.Files.Lines](IO-LINES-TEXT.md) to consume one STRING at a time.
For binary fields use [Bytes.CopyFrom](BYTES-INTEROP.md) on the selected interval of the retained document.

### Append one log entry

```oberon
status := Files.OpenAppend(f, path);
IF status = IO.Ok THEN
  status := Files.WriteAllRange(f, entry, live, sent);
  IF status # IO.Ok THEN ReportWrite(sent, Files.Reason(f)) END;
  closed := Files.Close(f);
  IF closed # IO.Ok THEN ReportClose(Files.Reason(f)) END
ELSE
  ReportOpen(Files.Reason(f))
END
```

entry is a byte array and live is its validated Bytes.Range. Only the live region is written.
ReportWrite returns normally. Close is attempted on both paths. sent counts accepted bytes, even
on failure. Retrying the entire entry can duplicate its prefix. A multi-write entry can interleave
with other writers. Serialize higher-level records when that matters.

### Publish a complete settings document

```oberon
status := Files.Replace(path, Text.Encode(settings), report);
IF status # IO.Ok THEN
  IF report.publication = Files.Unknown THEN
    Reconcile(path)
  ELSE
    ReportFile(path, report)
  END
END
```

A successful Replace installs the complete payload under the path. Readers opening that path see
an old or new file, never an in-progress copy. When the outcome is unknown, inspect application
state before retrying. Existing readers may retain the old file. No automatic newline or BOM.

## Public surface

```oberon
TYPE File* = RECORD (* private checked identity and diagnostic state *) END;
     Report* = RECORD
       stage*, reason*, closeReason*, cleanupReason*, publication*, errorAt*: INTEGER
     END;

PROCEDURE OpenRead*(VAR f: File; path: STRING): INTEGER;
PROCEDURE Create*(VAR f: File; path: STRING): INTEGER;
PROCEDURE OpenTruncate*(VAR f: File; path: STRING): INTEGER;
PROCEDURE OpenAppend*(VAR f: File; path: STRING): INTEGER;
PROCEDURE Close*(VAR f: File): INTEGER;
PROCEDURE Reason*(VAR f: File): INTEGER;

PROCEDURE ReadSome*(VAR f: File; VAR dst: ARRAY OF BYTE;
                    start, count: INTEGER; VAR n: INTEGER): INTEGER;
PROCEDURE WriteSome*(VAR f: File; src: ARRAY OF BYTE;
                     start, count: INTEGER; VAR n: INTEGER): INTEGER;
PROCEDURE WriteAllRange*(VAR f: File; src: ARRAY OF BYTE;
                    part: Bytes.Range; VAR sent: INTEGER): INTEGER;
PROCEDURE ReadExact*(VAR f: File; VAR dst: ARRAY OF BYTE; VAR n: INTEGER): INTEGER;
PROCEDURE ReadExactRange*(VAR f: File; VAR dst: ARRAY OF BYTE;
                          part: Bytes.Range; VAR n: INTEGER): INTEGER;
PROCEDURE ReadTransfer*(VAR f: File; VAR dst: ARRAY OF BYTE;
                        VAR t: Transfer.State; VAR n: INTEGER): INTEGER;
PROCEDURE WriteAll*(VAR f: File; src: ARRAY OF BYTE; VAR n: INTEGER): INTEGER;
PROCEDURE WriteTransfer*(VAR f: File; src: ARRAY OF BYTE;
                         VAR t: Transfer.State; VAR n: INTEGER): INTEGER;

PROCEDURE ReadText*(path: STRING; maxBytes: INTEGER; VAR value: STRING;
                    VAR report: Report): INTEGER;
PROCEDURE WriteText*(path, value: STRING; VAR report: Report): INTEGER;
PROCEDURE ReadAll*(path: STRING; maxBytes: INTEGER;
                   VAR value: BYTES; VAR report: Report): INTEGER;
PROCEDURE Replace*(path: STRING; value: BYTES; VAR report: Report): INTEGER;

TYPE Replacement* = RECORD (* private checked identity *) END;
PROCEDURE BeginReplace*(VAR r: Replacement; VAR f: File; path: STRING;
                        VAR report: Report): INTEGER;
PROCEDURE FinishReplace*(VAR r: Replacement; VAR report: Report): INTEGER;
PROCEDURE CancelReplace*(VAR r: Replacement; VAR report: Report): INTEGER;
PROCEDURE Position*(VAR f: File; VAR offset: INTEGER): BOOLEAN;
```

All operations except Reason and Position return [IO statuses](IO.md#primitive-contract). Reason
and Position are observational queries. WriteAllRange follows IO.WriteAllRange with a concrete File.
The exact forms, including WriteAllRange, drive ReadSome and WriteSome through
[IO.Transfer](IO-TRANSFER.md#iofiles). They are in the working tree, under review.
Stage Cleanup = 8. See [file management operations](FILES-OPERATIONS.md) for the streamed
replacement and Position contracts.

## Opening and ownership

| Operation | Missing final entry | Existing regular file | Access |
|---|---|---|---|
| OpenRead | Fail with Missing | Preserve, begin at byte zero | Read only |
| Create | Create exclusively | Fail with Exists, preserve bytes | Write only |
| OpenTruncate | Create | Truncate on successful open | Write only |
| OpenAppend | Create | Preserve | Write only, append on every primitive write |

The parent directory must already exist. Exclusive creation is one host operation. Never implement
it by checking existence then opening. Append requires the host to select the then-current end
for each write. Seeking once at open is insufficient. No whole-call atomicity across short writes.

- Accept STRING paths. Reject empty paths, embedded U+0000 and unrepresentable native names before
  host effects. No normalization, environment expansion, implicit directory creation or conversion
  through a trapping C string. Relative paths use the host's current directory. Use trusted parent
  directories. Lexical path cleanup alone cannot confine a caller to a directory.
- Target regular files only. Reject directories and unsupported special files without truncating
  them. OpenRead, OpenAppend and OpenTruncate follow ordinary host link resolution. Create treats
  any existing final entry as a conflict. Replace acts on the final directory entry and never writes
  through a final symlink. Reject unsupported entry or link behavior before modification. These
  operations provide no sandbox or protection against replacement of parent directories.
- A fresh File is inactive. Opening an active File fails with Busy before touching the target and
  leaves the existing stream usable. Failed acquisition into an inactive File leaves it inactive.
  Once acquired, one owner passes f by VAR and closes it exactly once, including early exits.
- Apply the live-owner contract. An admitted copy shares
  the entire open state, including cursor and pending EOF or error. Closing any copy retires all.
  Reject copies statically if the language instead supplies noncopyable ownership. An old copy must never operate
  on a reused native descriptor. Establish this capability before shipping. Do not expose integers
  as public handles or assume private fields alone prevent record assignment.
- Close consumes the logical handle even on failure. Never retry an ambiguous native close. The host
  owns any remaining cleanup. A second Close returns IO.Closed without another host close. Capture the
  previous Reason before closing. Reopening the inactive variable must use a fresh identity.
- EOF is stable on a reader until it is closed. Reopen to observe later appends after EOF. Independent
  opens have independent positions. No implicit seeking, buffering, locking or ownership transfer.

## Transfer and diagnostics

ReadSome and WriteSome obey IO byte ranges, positive progress, terminal latching and count checks.
Validate range first. A valid zero request returns IO.Ok and n = 0 without probing the handle.
For a positive request, inactive means IO.Closed. Wrong access mode means IO.Failed with WrongMode.
Read EOF returns IO.End. WriteAllRange validates part before writing, accumulates short successes and
stops at the first failure with the exact accepted count. No extra probe after completion. A successful
write may still be followed by a close failure. It is no promise of durable storage.

Use stable reason names None, InvalidPath, InvalidLimit, Missing, Exists, Denied, IsDirectory,
WrongMode, Busy, Inactive, TooLarge, StorageFull, Unsupported, Other, InvalidUTF8 and NoMemory. Compare named values.
Explicit allocation refusal gives IO.Failed with NoMemory before opening or staging.
Lines.Open exposes this through FileReason. BeginReplace reports Open and NotPublished.
Open and close return IO.Ok or IO.Failed except for inactive Close. IO.Failed has a non-None reason.
Use IO.NoSpace with StorageFull for a full write destination. Preserve the original IO status for
transfer errors. Files.Reason(f) describes the last operation on the shared live state. After Close retain the close reason on the closing variable. Clear it on success or End. An invalid range on ReadSome or WriteSome uses IO.InvalidRange with reason None. The exact forms make no file call for an invalid or zero-length request, so Reason keeps its previous value. This includes WriteAllRange, which earlier reset it to None. NoProgress and ProviderError
use reason Other. There is no process-global last error.

ReadAll, Replace, ReadText and WriteText overwrite every Report field on every return. Stages are None, Validate, Open,
Read, Write, Closing, Publish, Decode and Cleanup. Only CancelReplace reports Cleanup as the primary stage. Report the first failing stage and its reason. Preserve
the first IO status as the return value. Later failures never mask it. Record a close or temporary
removal failure independently in closeReason or cleanupReason, including a primary close failure.
Absent errors use None. Map a failed internal transfer without a more specific reason to Other.
Success clears all diagnostic fields. publication is NotApplicable for reads and one of NotPublished,
Published or Unknown for Replace. No additional host work is required to query a report.

## Whole UTF-8 documents

ReadText calls ReadAll with the exact byte budget, then Text.Decode after
successful close. Size and I/O failures take precedence over decoding.
A malformed or incomplete sequence returns IO.Failed, stage Decode and
reason InvalidUTF8. Report.errorAt is the zero-based byte offset of the
sequence start. All other outcomes of all four document operations set
errorAt to -1. Only success assigns the destination. The returned STRING
owns its value independently of later reads, closes and replacements.

WriteText accepts an existing STRING, encodes it with Text.Encode and
publishes through Replace. It has the same failure and publication rules.
Neither helper adds or strips a BOM, changes line endings or treats NUL
as a terminator. The read limit bounds input bytes, not total heap usage.
Both helpers materialize the full encoded document.

## Bounded ReadAll

1. Reject a negative limit with IO.Failed and InvalidLimit before opening. Validate the path.
   Open an independent reader. A reported file size is a hint only. Do not allocate maxBytes up front.
2. Accumulate into private storage in bounded chunks. Request at most the remaining budget. Count
   actual bytes and check room before addition. Never depend on a short transfer for EOF.
3. At the exact limit request one more byte into separate scratch. End means success. One byte
   means IO.Failed with TooLarge. A read error remains a read error. Never compute maxBytes + 1.
   This probe also distinguishes empty and nonempty files at zero limit.
4. On every normal path after acquisition attempt one close. Publish the managed BYTES only after
   clean EOF and successful close. Retain no unwritten tail. Handle a changing file according to
   bytes observed, without promising a snapshot across concurrent writes.

The payload limit excludes scratch, allocation overhead and transient copies. Require checked growth,
linear assembly and a representable final BYTES. Confirm allocation exhaustion and maximum object
size before release. A helper cannot turn an unrecoverable runtime trap into a normal IO failure.

## Atomic Replace

Replace is BeginReplace, a bounded write loop and FinishReplace.

Require a host profile with exclusive private staging in the destination directory and an atomic
install operation replacing an existing entry or creating a missing one. Otherwise return IO.Failed
with Unsupported. Never fall back to truncation, copying onto the target or deleting it first.

1. Validate path and capabilities before mutation. Acquire a distinct temporary file exclusively,
   with restrictive access. Never adopt, truncate or remove someone else's colliding entry.
2. Write the complete immutable value using bounded chunks and exact transfer accounting. Close
   successfully before publishing. An empty payload still creates and closes the temporary file.
3. On any failure before publication leave the destination untouched by this operation. Close any
   acquired handle once, then attempt to remove only the owned temporary entry. Preserve both
   cleanup errors. Report NotPublished. An interrupted process may leave an orphan.
4. Install in a single host operation. On success report Published and perform no later fallible
   steps. On definite failure report NotPublished and clean up owned staging. On an indeterminate
   result report IO.Failed, stage Publish and Unknown. Never undo a possible success or blindly
   delete a reused name. Remove a remaining temporary entry only if ownership can still be proven.

Concurrent writers have no compare-and-swap guarantee. The last successful install wins. Replacement
creates a new file identity and may change permissions, ownership, ACLs, timestamps and hard-link
relationships. Do not promise metadata preservation. Require an explicit policy for creation permissions
before release. Atomic visibility and power-loss durability are separate guarantees. This API makes
no crash-durability promise. A future durable operation needs file and directory persistence semantics.

## Host and integration gates

The language baseline §9 places file services behind safe
versioned intrinsics. Require checked acquisition, read, write, close, exclusive temporary creation,
atomic installation with definite or unknown outcome, and safe cleanup. Keep iteration, limits,
diagnostic precedence and text handling in Oberon. No EXTERN or raw descriptor escape.

IO.Files.Lines.Open uses OpenRead. Its Close consumes the file, clears buffered state and makes
the adapter inactive even on failure. Expose the last file reason with Lines.FileReason(reader)
after open, read or close. Capture it before the next operation. The adapter must use public
IO.Files calls because dotted modules share no private access. Test the [line loop](IO-LINES-TEXT.md)
with separate read and close failures. Verify each target's intrinsic guarantees independently.

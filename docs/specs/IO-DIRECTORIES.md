# IO.Directories · listing and bounded traversal

17 December 2026 · Implemented with test providers · [Acceptance cases](IO-DIRECTORIES-TESTS.md) · [IO.Files](IO-FILES.md)

Use Open to list immediate children. Use Walk with explicit limits to traverse a tree. Both deliver
one entry at a time through Next. Names and relative paths are managed STRING values that survive
cursor reuse and Close. The caller decides which entries to keep.

## Start with the caller

Import D := IO.Directories and IO. The examples assume declared variables and application procedures.
Inspect Status after a loop and preserve the first failure before closing.

### List a directory

```oberon
opened := D.Open(cursor, root);
IF opened = IO.Ok THEN
  WHILE D.Next(cursor, entry) DO
    Show(entry.name)
  END;
  stopped := D.Status(cursor);
  reason := D.Reason(cursor);
  closed := D.Close(cursor);
  IF stopped # IO.End THEN ReportList(stopped, reason) END;
  IF closed # IO.Ok THEN ReportClose(D.Reason(cursor)) END
ELSE
  ReportOpen(D.Reason(cursor))
END
```

An empty directory produces End on the first Next. A caller stopping early closes the cursor
directly. It need not drain the directory. Only a successful Open or Walk transfers ownership.

### Find source files and prune generated trees

```oberon
limits.maxDepth := 12;
limits.maxEntries := 50000;
limits.maxPathBytes := 4096;
opened := D.Walk(cursor, root, limits);
IF opened = IO.Ok THEN
  WHILE D.Next(cursor, entry) DO
    IF (entry.kind = D.Directory) & Text.Equal(entry.name, "build") THEN
      D.SkipChildren(cursor)
    ELSIF (entry.kind = D.Regular) & Text.EndsWith(entry.name, ".ob") THEN
      AddSource(entry.relative)
    END
  END;
  stopped := D.Status(cursor);
  reason := D.Reason(cursor);
  closed := D.Close(cursor);
  IF stopped # IO.End THEN ReportList(stopped, reason) END;
  IF closed # IO.Ok THEN ReportClose(D.Reason(cursor)) END
ELSE
  ReportOpen(D.Reason(cursor))
END
```

The suffix comparison is exact. A file named ".ob" also matches. Use [Path.Extension](PATH.md)
when hidden-file rules matter. Filtering uses ordinary Oberon conditions and requires no callbacks,
regular expressions or retained list. Skipping a directory prevents opening it. Ignoring its entry
alone allows descent. Inspecting an unselected entry still counts toward the limit.

### Create a directory and inspect it

```oberon
status := D.Ensure(path, why);
IF status = IO.Ok THEN
  status := D.Inspect(path, info, why);
  IF status = IO.Ok THEN ShowKind(info.kind) END
END;
IF status # IO.Ok THEN ReportDirectory(why) END
```

Create requires a new final entry. Ensure also succeeds if the final entry is already a directory.
Both require an existing parent. Neither creates a chain of parents, replaces a file or accepts a
link as the directory. Inspect is a fresh observation. A concurrent change can make it differ from
a preceding Ensure. Avoid an existence check before creation.

## Public interface

The [native replay](IO-DIRECTORIES-TESTS.md#native-replay) covers the Linux compiler platform and separate test bindings for fault injection.

```oberon
TYPE Cursor* = RECORD (* private traversal state and checked handles *) END;
     Limits* = RECORD
       maxDepth*, maxEntries*, maxPathBytes*: INTEGER
     END;
     Entry* = RECORD
       name*, relative*: STRING;
       kind*, depth*: INTEGER
     END;
     Info* = RECORD
       kind*: INTEGER;
       hasSize*: BOOLEAN;
       size*: INTEGER
     END;

PROCEDURE Create*(path: STRING; VAR why: INTEGER): INTEGER;
PROCEDURE Ensure*(path: STRING; VAR why: INTEGER): INTEGER;
PROCEDURE CheckExists*(path: STRING; VAR present: BOOLEAN; VAR why: INTEGER): INTEGER;
PROCEDURE Inspect*(path: STRING; VAR info: Info; VAR why: INTEGER): INTEGER;

PROCEDURE Open*(VAR c: Cursor; root: STRING): INTEGER;
PROCEDURE Walk*(VAR c: Cursor; root: STRING; limits: Limits): INTEGER;
PROCEDURE Next*(VAR c: Cursor; VAR entry: Entry): BOOLEAN;
PROCEDURE SkipChildren*(VAR c: Cursor);
PROCEDURE Status*(VAR c: Cursor): INTEGER;
PROCEDURE Reason*(VAR c: Cursor): INTEGER;
PROCEDURE Close*(VAR c: Cursor): INTEGER;
```

Use named [IO statuses](IO.md). Create, Ensure, CheckExists and Inspect return IO.Ok or IO.Failed and always
set why to None or a specific reason. Inspect preserves info on failure. The cursor queries
are observationally read-only. An operation's diagnostic belongs to the caller or cursor.
There is no shared last error.

CheckExists reports TRUE for any observed entry including a dangling link.
Missing becomes IO.Ok, FALSE and None. Other failures preserve present.
The name Exists is reserved for the exclusive creation conflict reason.
Use Create or Ensure directly when creating a directory.

### Paths, creation and metadata

- Follow the [file path contract](IO-FILES.md#opening-and-ownership) for STRING validation, host
  flavor and trusted parents. No implicit lexical cleaning. An existing root such as "/" is valid
  for listing. Creation requires an ordinary final name, excluding a root, "." or "..". For
  Ensure the same naming restriction applies. Reject an ambiguous final spelling if the host
  cannot honor the link policy, including a trailing separator that could force dereferencing.
- Create uses exclusive directory creation. When an entry exists return Exists. Ensure attempts
  creation first. On conflict inspect the existing entry without following its final link. Require
  Directory, otherwise return NotDirectory or LinkRefused. Propagate disappearance or denial.
  No indefinite retries. Directory permissions and inheritance follow the documented host profile.
- Entry kinds are Regular, Directory, Link and Other. Treat symbolic links, junctions and other
  redirections as Link or fail Unsupported when reliable classification is unavailable. A broken
  link is still a Link. Other covers known special entries and is never a fallback for failed
  classification. Obtain missing kind information without following the final link.
- Inspect returns the final entry's own kind. For regular files return the observed logical length
  in bytes, including zero, with hasSize TRUE. For other kinds return FALSE and size zero. Fail
  TooLarge if the length cannot fit INTEGER. No recursive directory size, implicit target lookup
  or portable timestamp precision is promised. A returned name is no guarantee of object identity.

### Ordering and filtering

Open emits depth-one children only. Walk uses depth-first preorder in the source's enumeration
order. Never yield the supplied root, "." or "..". Each name is one host component. relative is
the exact sequence of names from root to entry joined by the native separator, without a leading
separator. Preserve spelling, case, hidden entries and Unicode form. Fail UnrepresentableName
rather than losing bytes or substituting replacement characters. Reject empty or multi-component host entries as HostError. Results are unsorted. Do not infer
a stable order or snapshot under mutation. Sort explicitly in a collection if required.

After yielding a directory, defer opening it until the next Next. SkipChildren cancels that pending
descent. It is idempotent, has no host effect, preserves diagnostics and is a no-op without pending
descent. A filtered-out directory is still traversed unless skipped. No allocation proportional to
the entire tree is required. Closing immediately after a directory must never open it.

### Limits

Walk validates all limits before acquiring the root. Require maxDepth at least one and both other
limits nonnegative. No sentinel means unlimited. Open provides the single-level convenience case
without a total entry quota. Neither operation collects entries eagerly.

| Limit | Accounting and boundary |
|---|---|
| maxDepth | Direct children have depth 1. Emit a directory at the limit and never open it. This is an intentional cutoff, so a complete bounded walk returns End. |
| maxEntries | Count every emitted entry across the whole tree, including files the caller ignores and directory entries the caller prunes. Omitted dot entries and unseen descendants do not count. At the limit determine whether another eligible entry exists. End on exact fit, otherwise fail EntryLimit before delivering it. |
| maxPathBytes | Count UTF-8 bytes in relative including separators, excluding the supplied root. Exact fit succeeds. The first longer path fails PathLimit before delivery or descent. Never truncate. |

An empty tree can satisfy zero entries or zero path bytes. The entry-limit probe can require
descending into the last yielded directory or closing exhausted frames. An actual enumeration
failure during this probe remains an error. For a new candidate exclude dot entries first, then
check entry budget, name representation, path length and kind in that order where host data permits.
Check remaining bytes before adding a separator and name. Check depth before incrementing. Never
compute the limit plus one. The quotas bound output and live depth. One call can still block.

### Ownership, completion and errors

| State or operation | Status and next action |
|---|---|
| Fresh or retired cursor | IO.Closed and Inactive on Next. No host access. |
| Open or Walk succeeds | IO.Ok and None. One active owner. Limits are copied. |
| Acquisition fails | IO.Failed and a reason. Release partial acquisition internally. No caller Close. |
| Open or Walk on a live cursor | IO.Failed and Busy for the attempted operation. Existing position, pending descent and any latched terminal outcome survive. Next resumes or restores that outcome. |
| Next yields | TRUE with IO.Ok and None. Replace all Entry fields together. |
| Next exhausts | FALSE with IO.End and None. Stable until Close. |
| Enumeration, descent, limit or child-close failure | FALSE with IO.Failed and the first reason. Stable until Close. Never skip silently. |
| Close on active cursor | Close all remaining handles deepest first. Return IO.Ok or IO.Failed with first cleanup reason. Retire even on failure. |
| Repeated Close | IO.Closed and Inactive. No second host close. |

Every FALSE preserves the previous Entry. Status and Reason report the latest operation until
another call changes them. Save enumeration diagnostics before Close. On early exit, End or failure
the caller still owns the root and must close once. On ordinary ascent, retire each exhausted child
once. A child-close failure halts traversal. Close still attempts all remaining handles and never
retries a consumed handle. Reopening a retired cursor starts a fresh identity.

Use reasons None, Inactive, Busy, InvalidPath, InvalidLimit, Missing, Exists, Denied, NotDirectory,
LinkRefused, UnrepresentableName, EntryLimit, PathLimit, TooLarge, Unsupported, HostError and NoMemory.
Explicit allocation refusal gives IO.Failed with NoMemory. Open and Walk leave no
cursor to close. Failed descent leaves the existing cursor owned until Close.
Apply the live-owner contract. Any admitted cursor copy
shares the whole traversal stack, limits, pending descent and terminal state. Closing through
one copy retires all. Independent opens never advance one another. An Entry is an independent value.

## Symlinks, resources and host boundary

Open and Walk refuse a link at the supplied root's final component. They may resolve links in its
trusted ancestors. Within the tree report links as leaves. Require child opens relative to an
already open parent with link traversal disabled at acquisition. A metadata check followed by
opening a concatenated path is insufficient. On a detected link return LinkRefused.
If the protected open cannot distinguish a link from another non-directory, return NotDirectory.
Do not add a second lookup to guess what caused an earlier failure.
A vanished child fails Missing. If a host cannot provide the required semantics return Unsupported.
Never traverse an unchecked target. Replacement by a different ordinary directory remains possible.
No confinement guarantee, mount boundary, cycle-free filesystem or immutable snapshot is assumed.
Depth and entry limits remain mandatory for Walk. Following links is outside this first design.

Request versioned safe directory intrinsics under the language baseline
§9 for create, inspect, open, enumerate, checked child open and close. Keep filtering, traversal,
limit checks and assembly in Oberon. Use an explicit stack with at most maxDepth directory handles
including the root, one path buffer with saved prefix lengths, and bounded per-level metadata.
Do not preallocate maximum depth or recurse on the application call stack. Account separately
for host enumeration buffers, transient names and managed results retained by the client. Verify
checked growth, private cursor identity and cleanup before release. Defer creating parent chains,
deletion, permissions editing, sorted listings and link-following walks to separate reviews.

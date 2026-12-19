# IO.Directories · acceptance cases

17 December 2026 · [Directory contract](IO-DIRECTORIES.md) · Scripted and Linux test profiles

Use independent importing clients and a deterministic scripted host first. Record every acquisition,
next, inspect and close by identity. Save a distinct sentinel in every output field. On FALSE check
all Entry fields remain unchanged. Verify repeated Status and Reason queries have no host effects.
Repeat applicable cases in a private temporary tree on each supported platform. Never depend on
native enumeration order. Compare sets, parent-before-child ordering and subtree contiguity.

## Ordered fixture

The scripted root yields these children in the order shown. Inject dot entries into each listing.
Use slash in expected relative paths below and substitute the host separator in native assertions.
The arrows are links. No linked target is part of the traversal.

```text
src/
  a.ob                 2 bytes
  lib/
    b.ob               0 bytes
  back -> root
build/
  generated.ob         4 bytes
README                 7 bytes
.env                   0 bytes
broken -> missing
```

For Walk start with limits (depth 8, entries 100, path bytes 256). The full sequence has ten
entries. Open shows five. Depths are 1, 2, 2, 3, 2, 1, 2, 1, 1, 1. At most three handles are
simultaneously live for this tree. Run a second fixture containing only an empty root.

## Creation, metadata and ownership

| ID | Probe | Expected |
|---|---|---|
| D01 | Create a missing final directory then repeat Create and Ensure | Ok, Failed with Exists, Ok. No extra directory or replacement. |
| D02 | Ensure over a regular file, a link to a directory and a dangling link | NotDirectory, LinkRefused, LinkRefused. Preserve all objects and referents. |
| D03 | Missing parent, permission denial and conflict followed by disappearance | Missing, Denied and Missing respectively. No implicit parent chain or retry loop. |
| D04 | Empty path, embedded NUL, and Create with "." or ".." as final name | InvalidPath without host mutation. |
| D05 | Inspect a.ob, b.ob and README | Regular, hasSize TRUE and 2, 0, 7 bytes respectively. A zero-length file still has a size. |
| D06 | Inspect src, back, broken and a known special entry | Directory, Link, Link and Other. hasSize FALSE and size 0. No target lookup. |
| D07 | Inspect missing entry, inaccessible entry or unrepresentable size | Missing, Denied or TooLarge. Preserve all prior Info fields and overwrite why. |
| D08 | Open a regular file, a missing path or a final directory link | NotDirectory, Missing or LinkRefused respectively. Accept NotDirectory for an indistinguishable link refusal. No acquired handle escapes. Never follow a link via a trailing separator. |
| D09 | Fresh Next, fresh Close, successful Open and Close, then Close again | Inactive calls give Closed. Exactly one actual close. |
| D10 | Open two cursors on the same root, advance one, close the other | Independent positions and cleanup. First cursor continues normally. |
| D11 | Attempt Walk on an active cursor just after src is yielded | Busy without opening another root. Next still descends into src. |
| D12 | Copy an active cursor and reuse its native slot after closing the original | Either copy is rejected or stale operations cannot advance or close the new cursor. |

## Listing, pruning and links

| ID | Probe | Expected |
|---|---|---|
| D13 | Empty root with Open and Walk | First Next gives End. Repeats make no host calls. Close root once. |
| D14 | Open on ordered fixture | Exactly src, build, README, .env and broken. Every depth is 1 and name equals relative. No dot entries or child opens. |
| D15 | Walk full fixture | Ten entries in documented preorder. No root entry or traversal of back or broken. Peak three handles. |
| D16 | Retain the entry for b.ob, exhaust and close, then reopen elsewhere | Saved name b.ob, relative src/lib/b.ob, Regular and depth 3 survive. |
| D17 | Run source filter and prune build | Select src/a.ob and src/lib/b.ob only. Nine visible entries count against quota. No open of build. |
| D18 | Ignore build without SkipChildren | generated.ob remains visible. Filtering alone cannot suppress descent. |
| D19 | Skip src twice, call SkipChildren on README and after End | No extra host calls or diagnostic changes. Only src descendants disappear. |
| D20 | Stop immediately after receiving src and close | No child open. Exactly one close. |
| D21 | Swap src for a link after yielding it, before the next Next | Fail LinkRefused or NotDirectory if the checked open cannot distinguish the cause. No external target access. Preserve src as last Entry. |
| D22 | Remove or deny src before descent | Missing or Denied. Stop without silently continuing into build. |
| D23 | Host lacks safe child open or cannot distinguish a potential redirect | Fail Unsupported before unsafe descent. Never substitute an unchecked path open. |
| D24 | Missing kind hint and successful fallback, then failed fallback | Accurate kind from no-follow inspection. Failure remains visible rather than being classified Other. |
| D25 | Unrepresentable native name or malformed name returned by a faulty adapter | UnrepresentableName for encoding failure. Empty or multi-component name is HostError. Neither may be silently shortened. |

## Limits and cleanup

| ID | Probe | Expected |
|---|---|---|
| D26 | maxDepth 0 or either other limit negative | InvalidLimit before acquisition. Maximum INTEGER limits on a tiny tree require no proportional allocation. |
| D27 | maxDepth 1, 2 and 3 separately | 5, 9 and 10 entries respectively, then End. No opening a directory at the cutoff. |
| D28 | maxEntries 0 on empty and populated fixtures | Empty returns End. Populated fails EntryLimit without delivering a candidate. |
| D29 | maxEntries 9 and 10 on full fixture | Nine successful calls then EntryLimit preserving .env. Ten then End on exact fit. |
| D30 | Quota 9 while pruning build, then quota 8 with same filter | End on exact fit. EntryLimit one short despite only two selected files. |
| D31 | Root contains one empty child, quota 1. Repeat with inaccessible child | After yielding the child, exact fit requires probing it. End for empty, Denied for inaccessible. SkipChildren avoids either probe. |
| D32 | Single chain é then 🙂, limits 7 and 6 path bytes | Relative path é/🙂 needs seven bytes. Exact fit succeeds. One short fails PathLimit after é. Root spelling is excluded. |
| D33 | Empty and populated roots with zero path bytes. Repeat populated with zero entries too | End, PathLimit, EntryLimit in that order. |
| D34 | Change caller's Limits after successful Walk | Original quota and depth remain active. |
| D35 | Close while positioned on b.ob and inject failure on first two releases | Close lib, src and root in that order. Report first close failure, attempt all three once, retire cursor. |
| D36 | Fail normal child close on ascent from lib | Next returns FALSE with Failed. Later Close still releases src and root. Never retry lib. |
| D37 | Inject enumeration failure followed by root close failure | Capture first diagnostic before Close, then observe independent cleanup failure. Terminal Next never advances. |
| D38 | Walk 10,000 synthetic levels with small maxDepth and a wide flat fixture with a small quota | No recursive call-stack growth or full-tree materialization. Observe depth cap and exact overflow probe. |
| D39 | Compare a stable native tree to scripted expectations on each target | Verify entry set, names, kinds, nesting, link policy and open-handle cleanup without assuming sibling order. |
| D40 | Rename or mutate entries during native enumeration | No snapshot assumption. Check bounded termination on observed entries, no link descent, handle safety and explicit errors. |
| D41 | Copy a pending walk before descent, then prune through the copy | An admitted alias changes the original walk. |

Record host profile, capability gaps, compiler revision, native resource accounting and verification
stage. A local reference model cannot establish Oberon ownership or target support.

## Native replay

On 17 December 2026 the Linux x86-64 compiler with SHA-256
`47dbd1bce1cb49015f5861b45452370209843799361730a246785d08d772dc7d`
compiled and ran both test clients. Run `bosun directories` at the repository root (arguments as in the [README](../../README.md#running-the-tests)); its `native` entry covers this.

The clients cover D01–D41 across two providers. The scripted Oberon provider
fixes enumeration order, supplies dot entries, simulates denial and disappearance,
and counts descent, classification and release operations. It checks the
three-level close order, exact quota probes and terminal errors. A 10,000-level
source stops at 12 open levels. A 10,000-entry listing delivers four and
probes the fifth without classifying it.

The Linux test provider uses mkdir with mode 0700 subject to umask, lstat,
readdir, fstatat without link following and openat with O_DIRECTORY and
O_NOFOLLOW. A private tree includes a FIFO, a dangling link, a cycle, an
invalid UTF-8 name and a directory swapped for a symlink before descent.
The test checks the unordered entry set and retained values, byte limits,
independent cursors, live handles and untouched external sentinel. Both
clients finish with zero live records. The fixture uses a 4096-byte name
bridge and rejects non-root trailing separators. These are fixture limitations.

| Additional case | Expected |
|---|---|
| D42 CheckExists | Missing is successful FALSE. Created directory and broken link are TRUE. Invalid path and denial preserve the prior boolean and report a failure. |

The platform replay passed
with the compiler Host.Directories binding. Use
the `provided` entry of `bosun directories`.
The separate fixture replay retains injected failures and the mid-walk link swap.
Other platforms remain unverified.

### Design checks · 17 December 2026

A stack-based reference model matched a separately enumerated preorder fixture in 3,024 combinations
of depth, entry count, path byte limit and pruning, plus exact and short multibyte path limits.
A private local filesystem fixture confirmed the expected entry set, a zero-length file and links.
After enumeration, replacing a child directory with a symlink caused a no-follow directory open
relative to the parent handle to fail. These checks cover one host and a reference model. The native results above were collected separately.

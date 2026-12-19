# Text.Builder · incremental STRING construction

17 December 2026 · Implemented in src/Text/Builder.ob · [Acceptance cases](TEXT-BUILDER-TESTS.md) · [Text](TEXT.md)

Build text a piece at a time, then take an immutable STRING wherever a value is needed. Choose
a maximum UTF-8 payload size once. The builder tracks positions, formats scalars and keeps the text
valid between calls. The implementation may allocate. For a fixed memory budget use [Buf](BUF.md)
and [Text.UTF8](UTF8.md) with caller-owned storage.

For aligned fields, explicit bases and fixed decimals see [Text.Fmt](TEXT-FMT.md).

## Start with the caller

Import B := Text.Builder. These fragments assume a local b of type B.Builder and declared application
procedures. The examples use short-circuit evaluation so an error stops construction immediately.

### Format a log entry

```oberon
IF B.Init(b, 256) & B.Append(b, "port=") & B.AppendInt(b, port)
    & B.Append(b, " ready=") & B.AppendBool(b, ready) THEN
  Log(B.Snapshot(b))
ELSE
  ReportTooLong
END
```

For 443 and TRUE the result is "port=443 ready=true". No intermediate decimal STRING is required
from the caller. A failed append preserves earlier successful calls. Publish only after the whole
chain succeeds. For one pair of strings, Text.Concat is simpler.

### Keep a complete line or retry

```oberon
IF B.Init(b, 5) & B.Append(b, "> ") THEN
  IF ~B.AppendLine(b, "abc") THEN
    IF B.AppendLine(b, "é") THEN Emit(B.Snapshot(b)) END
  END
END
```

The first attempt needs four bytes including LF, with three available. The retry produces
"> é\n" in exactly five bytes. Append followed by a separate newline would leave "abc" committed.
AppendLine is one operation. It never adds a platform-specific carriage return.

### Reuse storage while retaining results

```oberon
IF B.Init(b, 4096) & B.Append(b, "first") THEN
  saved := B.Snapshot(b);
  B.Reset(b);
  IF B.Append(b, "ok") THEN
    Deliver(saved, B.Snapshot(b))
  END
END
```

Deliver receives "first" and "ok". Reset preserves the configured limit. A snapshot is usable
after the builder goes out of scope. Taking a snapshot at every iteration can make total work
quadratic. For streaming output use [IO](IO.md) and handle short transfers at the writer.

## Public surface

```oberon
TYPE Builder* = RECORD (* private state *) END;

PROCEDURE Init*(VAR b: Builder; maxBytes: INTEGER): BOOLEAN;
PROCEDURE Reset*(VAR b: Builder);
PROCEDURE Length*(VAR b: Builder): INTEGER;
PROCEDURE UTF8Length*(VAR b: Builder): INTEGER;
PROCEDURE Available*(VAR b: Builder): INTEGER;

PROCEDURE Append*(VAR b: Builder; s: STRING): BOOLEAN;
PROCEDURE AppendChar*(VAR b: Builder; ch: CHAR): BOOLEAN;
PROCEDURE AppendInt*(VAR b: Builder; value: INTEGER): BOOLEAN;
PROCEDURE AppendBool*(VAR b: Builder; value: BOOLEAN): BOOLEAN;
PROCEDURE AppendLine*(VAR b: Builder; s: STRING): BOOLEAN;
PROCEDURE Snapshot*(VAR b: Builder): STRING;
```

The empty record is schematic. Pass the builder as a variable to avoid implicit whole-record
copies. Length, UTF8Length, Available and Snapshot are observationally read-only. Revisit VAR on
queries if the dialect guarantees efficient read-only record passing. Keep representation private.

### State and limits

- The zero-initialized record is a valid empty builder with a zero-byte limit. Init accepts every
  nonnegative INTEGER, replaces the old state with empty text and sets the limit. A negative limit
  returns FALSE and preserves everything. Setting a ceiling never reserves that many bytes up front.
- Length counts Unicode scalars. UTF8Length is the exact byte count of Text.Encode on the snapshot.
  Available is the configured limit minus UTF8Length, including space that may require future growth.
  There is no implicit terminator. Empty input, embedded U+0000 and combining marks follow Text.
- Reset discards the content and may reuse private storage. It never erases a saved STRING or
  guarantees secure wiping. Init with zero relinquishes the builder's previous storage holdings.
  End of scope has the same release obligation. Other live values may still retain shared storage.
- A byte ceiling bounds the logical payload. Allocator overhead, spare storage, old snapshots,
  copies and temporary memory during growth or materialization must be accounted for separately.

### Appends and failure

| Call | Exact contribution |
|---|---|
| Append | All scalars of s, unchanged. An empty append succeeds even when full. |
| AppendChar | One CHAR, including 0X. Charge its UTF-8 width of one through four bytes. |
| AppendInt | Canonical signed decimal matching Text.FromInt, including minimum INTEGER. |
| AppendBool | Lowercase true or false matching Text.FromBool. |
| AppendLine | All of s followed by exactly one U+000A, even if s already ends in LF. Empty s adds one LF. |

Each call returns TRUE on a complete append. FALSE means the contribution would exceed the configured
limit. No sticky error. Preserve text, both lengths, available space and all snapshots on rejection.
No implicit normalization, escaping, separator insertion or locale-dependent formatting. Callers own
JSON escaping and protocol framing. Validate external bytes with Text.Decode or Text.DecodeField first.

Before any store check the required width against remaining room. For AppendLine first require at
least one free byte, then compare the payload with room minus one. Never compute an unchecked sum
or double a capacity past the limit. Check width before growing. Prepare any replacement storage
before publishing it. Growth failure must never expose partial text. The draft leaves runtime-sized
mutable storage open. Runtime exhaustion and unrepresentable STRING results need a language decision
before release. FALSE covers the caller's limit only. These guarantees cover sequential calls.

### Ownership and costs

Assignment gives independent builders with identical initial text and limits. Changes
through a VAR parameter reach the caller. An ordinary copy must never share mutable bytes behind
independent lengths. Snapshot returns the current STRING without clearing or sealing the builder.
Appending a saved snapshot to its source builder is legal. Later writes must preserve every earlier
value, including when storage was shared. Retain no borrowed array, stack address or foreign pointer.

### Implementation and release limits

The record holds an immutable STRING, its encoded byte count and a byte limit.
The empty record needs no initialization. Assignment copies the holding and
both counts. Reset releases the builder's holding. No manual allocation or
pointer cleanup is required.

Append measures scalars against the remaining room. AppendLine reserves
one byte for LF first. AppendInt and AppendBool use Text.FromInt and
Text.FromBool. Only a complete, accepted contribution reaches Commit.
The private Take procedure clears the builder's holding while transferring
the old value to the left operand of concatenation. There is no callback
or recoverable rejection between this transfer and publication.

The reference runtime can reuse a unique left operand. With a saved snapshot
or builder copy the next write may instead copy the prefix. On this target
length queries and Snapshot are constant time. A sequence of appends with
one final snapshot takes amortized linear work in the payload plus the call
count. This cost depends on runtime behavior. Recheck the [growth measurements](TEXT-BUILDER-TESTS.md#native-evidence)
when changing compiler or runtime. The logical UTF-8 limit is independent
of physical allocation sizes.

The language still needs a portable maximum materializable STRING size and
managed allocation failure policy. Do not infer either from the maximum
INTEGER accepted by Init. A process abort during growth is outside the
recoverable FALSE contract. The reference Snapshot retains existing storage.

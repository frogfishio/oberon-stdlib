# IO.Lines · bounded streaming line reader

17 December 2026 · Byte scanner written · Native checks pending · [Acceptance cases](IO-LINES-TESTS.md) · [IO](IO.md)

For a short loop over managed STRING values see [NextText](IO-LINES-TEXT.md).

Read one logical line at a time from arbitrary byte chunks. Keep read-ahead, recognize LF and
CRLF across reads, and recover after an oversized line. A caller can inspect bytes directly or
retain a checked [STRING](TEXT.md). Line numbering starts at one. A line can span any number of reads.

## Start with the caller

Import L := IO.Lines. Reset and Next are in the stdlib working tree. Managed text and provider examples remain proposals. The first example uses a complete byte array.
The second works unchanged on a line assembled from many chunks. The third shows the actual
connection to a concrete source. No provider interface, borrowed record field or generics are assumed.

### Walk a complete input

```oberon
L.Reset(scan);
IF Bytes.Prefix(data, LEN(data), pending) THEN
  status := L.Next(scan, data, pending, TRUE, scratch, line);
  WHILE (status = L.Ready) OR (status = L.TooLong) DO
    IF status = L.Ready THEN
      ProcessBytes(scratch, line.part, line.number)
    ELSE
      ReportLongLine(line.number)
    END;
    status := L.Next(scan, data, pending, TRUE, scratch, line)
  END;
  IF status # L.End THEN ReportScannerError(status) END
END
```

Here TRUE means data contains the final chunk. For a short live prefix use its exact byte count.
The scanner advances pending. A caller never searches for the next newline or shifts leftover bytes.

### Keep text past the next read

```oberon
IF status = L.Ready THEN
  decoded := Text.DecodeField(scratch, line.part, value, at);
  IF decoded = U.Ok THEN
    Save(line.number, value)
  ELSE
    ReportEncoding(line.number, at)
  END
END
```

Import U := Text.UTF8. Save receives a managed STRING independent of scratch. The diagnostic
position is a zero-based byte offset in this line because line.part starts at zero. U.NeedMore
means a truncated sequence at the line boundary. Never read the next line to finish it.
For an ASCII config reader, [Bytes.CutByte](BYTES.md) can split line.part at byte 61 before
decoding selected fields. Quoting, comments, BOM policy and grammar belong to the parser.

### Advance a stream by one bounded step

Use a nonempty read array chunk and distinct line scratch. Initialize pending to (0,0), final to
FALSE and call L.Reset once. Keep all four pieces of state with the same owner between steps.
Source.ReadSome denotes a concrete module procedure obeying [IO.ReadSome](IO.md).

```oberon
status := L.Next(scan, chunk, pending, final, scratch, line);
IF status = L.NeedInput THEN
  ioStatus := Source.ReadSome(reader, chunk, 0, LEN(chunk), n);
  IF ioStatus = IO.Ok THEN
    pending.start := 0;
    pending.count := n
  ELSIF ioStatus = IO.End THEN
    final := TRUE
  ELSIF ioStatus = IO.WouldBlock THEN
    WaitForInput
  ELSE
    StopWithReadError(ioStatus)
  END
ELSIF status = L.Ready THEN
  ProcessBytes(scratch, line.part, line.number)
ELSIF status = L.TooLong THEN
  ReportLongLine(line.number)
ELSIF status = L.End THEN
  Done
ELSE
  ReportScannerError(status)
END
```

The owner calls this step again after progress or readiness. Each step returns at most one event
and performs at most one read. A successful read fills the next step's input. On IO.End, call Next
again with final TRUE and the empty pending range. IO.WouldBlock suspends without losing a pending
CR or discard state. Schedule another step immediately for buffered work. Waiting for a new socket
event with unread input can stall the stream. Stop on IO.Closed, Failed, NoProgress or ProviderError.
Do not translate them into clean EOF or publish a partial final line. Keep IO and L statuses separate.

## Public interface

```oberon
TYPE Scanner* = RECORD (* private counters and flags *) END;
     Line* = RECORD
       number*: INTEGER;
       part*: Bytes.Range;
       ending*: INTEGER
     END;

PROCEDURE Reset*(VAR scan: Scanner);
PROCEDURE Next*(VAR scan: Scanner; src: ARRAY OF BYTE; VAR pending: Bytes.Range;
                final: BOOLEAN; VAR scratch: ARRAY OF BYTE; VAR line: Line): INTEGER;
```

Reset begins a new stream with no bytes, deferred CR or previous line number. Initialize explicitly.
It abandons partial work without changing either array, seeking the source or closing it. Reset the
owner's pending range and final flag separately when changing streams. Never resume with a copied
scanner over unrelated scratch.

| L status | What the owner does |
|---|---|
| Ready | Consume line.number, line.part = (0, payload bytes) in scratch, and line.ending = LF, CRLF or Unterminated. Resume with the remaining input. |
| TooLong | Report line.number once. part is (0,0) and ending is Unknown. No prefix is a usable line. Call Next again to drain and resume. |
| NeedInput | All supplied bytes were consumed and final was FALSE. Refill only now. Preserve scanner and scratch. |
| End | Final input exhausted with no more events. Repeated calls with empty final input are stable. |
| InvalidRange | Correct pending before retrying. Validate with Bytes.ValidRange even for zero length. |
| InvalidState | Correct a changed scratch capacity, a retracted final flag or new bytes after End. |
| NumberOverflow | Another line would exceed maximum INTEGER. Stop or reset for a new stream. No wrapped line number. |

Use named constants. Only Ready and TooLong overwrite line. Other outcomes preserve its fields,
which does not extend the lifetime of old scratch data. The first valid call binds the scratch
capacity until Reset. Validate pending first, then state, before any mutation. InvalidRange and
InvalidState preserve scanner, pending, scratch and line. A caller may retry after correcting the
argument. An exhausted scanner accepts only empty final input. Once final is TRUE, resubmit only
the remaining suffix with TRUE. Next checks the start and count of a nonempty final suffix.
It cannot detect substitution of a same-sized array.

## Framing and recovery

1. Process exactly pending.start through its live count. Every consumed byte advances start and
   reduces count by one. Stop at the first event. Never inspect a stale tail. Empty nonfinal input
   yields NeedInput. Never infer final from a short read, a delimiter or zero pending bytes.
2. Begin a line on its first byte, including an immediate LF. Allocate its one-based number once.
   If the previous number was maximum INTEGER, stop before consuming the next line's first byte.
   Already drained bytes stay consumed. A clean end after the last representable line is valid.
3. LF ends a line. Hold a possible CR in scanner state until the next byte. CR followed by LF
   forms one delimiter. Otherwise commit the held CR as payload before classifying the new byte.
   For CR CR LF only the second CR belongs to the delimiter. A bare CR at EOF is payload.
4. The payload limit is LEN(scratch) bytes, excluding the delimiter. A full scratch can still
   accept CRLF. Check room before every payload store. On the first proven excess byte report
   TooLong immediately, invalidate the partial prefix and enter discard mode. Consume an ordinary
   excess byte. If a held CR proves excessive, consume the non-LF byte that established this
   as discarded data too.
   If EOF establishes excess, report once and transition directly to exhausted.
5. In discard mode consume through the next LF or final input without storing or reporting that
   line again. Resume scanning after LF in the same call when possible. The next line has the
   next number. Never issue a provider read inside Next. A long unterminated stream therefore
   costs at most one supplied chunk per call and constant private storage.
6. At final exhaustion, emit a nonempty pending payload once as Unterminated. An empty stream
   and the position just after a delimiter produce no extra line. An explicit LF or CRLF can
   produce an empty Ready line, including at zero capacity. After the last event return End.

## Ownership, cost and release gates

The input array and writable scratch are disjoint. Keep scratch and its initialized prefix intact
between calls. The scanner retains counts and flags only. The owner preserves the exact pending
suffix and never refills over unread bytes. Reuse scratch only through the scanner until reset.
A returned range is valid until the next Next or Reset. Copy or decode before then. No terminator,
tail clearing, implicit UTF-8 validation, allocation or retained references in the framing core.
Never read an unwritten byte. A rejected oversized line may already have overwritten scratch.

Use constant auxiliary state and linear total work in supplied bytes plus calls. Carry a CR in a
flag without adding one to a full capacity. Discarded bytes need no cumulative counter. A caller
needing a smaller work budget should supply smaller chunks. No other consumer may read or reposition
the source during framing. A blocking convenience adapter may loop on progress later. First verify
the concrete provider boundary, private scanner fields, partial
initialization and forwarding of open arrays. Test scripted and memory readers before files and TCP.

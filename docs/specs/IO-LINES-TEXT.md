# IO.Lines · reading STRING values

17 December 2026 · Bounded scanner and memory adapter implemented · [Acceptance cases](IO-LINES-TEXT-TESTS.md) · [Byte scanner](IO-LINES.md)

Read one complete, strictly decoded STRING with NextText. Keep it as long as needed. Check Status
when the loop stops. Use the same loop for different concrete source modules by changing the import
alias and source setup. No generic reader, stored view or runtime dispatch is assumed.

## Start with the caller

### Read a configuration document from memory

```oberon
IMPORT Lines := IO.Memory.Lines;

VAR reader: Lines.Reader;
    line: STRING;

BEGIN
  Lines.Init(reader, document);
  WHILE Lines.NextText(reader, line) DO
    Process(Lines.Number(reader), line)
  END;
  IF Lines.Status(reader) # Lines.End THEN
    Report(Lines.Status(reader), Lines.Number(reader), Lines.ErrorAt(reader))
  END
END
```

Here document is a managed BYTES value. For a small literal fixture use
`Text.Encode("name=café\r\nport=443")`. The client receives two values with no delimiters.
An empty line returns TRUE with an empty STRING. Assign line to another STRING to retain it.
A FALSE return always preserves line. Never process that old value again on FALSE.

### Continue after a bad line

```oberon
REPEAT
  IF Lines.NextText(reader, line) THEN
    Process(Lines.Number(reader), line)
  END;
  reason := Lines.Status(reader);
  IF (reason = Lines.TooLong) OR (reason = Lines.InvalidUTF8) THEN
    Report(reason, Lines.Number(reader), Lines.ErrorAt(reader))
  END
UNTIL (reason # Lines.Ready) & (reason # Lines.TooLong) & (reason # Lines.InvalidUTF8)
```

Handle the final reason separately. A bad line produces one recoverable stop. Call NextText again
to continue. No separate Skip call is needed. Record diagnostics before advancing. A stop for
WouldBlock must return control to the caller until readiness. Never retry it in a tight loop.

### Read a file and close it once

For the checked-profile IO.Files.Lines adapter use the same Lines alias. Open and Close below return
[IO](IO.md) statuses. This example assumes an inactive reader and normal control flow.

```oberon
opened := Lines.Open(reader, path);
IF opened = IO.Ok THEN
  WHILE Lines.NextText(reader, line) DO
    Process(Lines.Number(reader), line)
  END;
  stopped := Lines.Status(reader);
  number := Lines.Number(reader);
  at := Lines.ErrorAt(reader);
  transfer := Lines.ReadStatus(reader);
  readReason := Lines.FileReason(reader);
  closed := Lines.Close(reader);
  IF stopped # Lines.End THEN ReportStop(stopped, number, at, transfer, readReason) END;
  IF closed # IO.Ok THEN ReportClose(closed, Lines.FileReason(reader)) END
ELSE
  ReportOpen(opened, Lines.FileReason(reader))
END
```

Open acquires an owned read handle to an existing file. It must never create or
truncate the path. On failure leave the reader inactive and release any partially acquired resource.
Close once after success, including early exit and read failure. Do not discard a close result or
hide the primary error behind it. Capture provider details before closing if needed. No automatic
close on EOF. Follow the [IO.Files ownership rules](IO-FILES.md). Save Lines.FileReason(reader)
before closing after a read error. Close consumes the handle even on failure. Query FileReason
again for a close error. Never repeat Close on the same acquisition.

## Bounded NextText

Import L := IO.Lines for caller-owned chunks and scratch. Pass the same
scanner and pending suffix as [Next](IO-LINES.md), plus two outputs.

```oberon
PROCEDURE NextText*(VAR scan: Scanner; src: ARRAY OF BYTE; VAR pending: Bytes.Range;
                    final: BOOLEAN; VAR scratch: ARRAY OF BYTE; VAR line: Line;
                    VAR value: STRING; VAR errorAt: INTEGER): INTEGER;
```

This call performs one scanner step. Ready, InvalidUTF8 and TooLong update
line. Only Ready replaces value. InvalidUTF8 leaves the framed byte range and
ending available, with errorAt relative to the start of the line. TooLong
reports the scratch capacity. Every other status sets errorAt to -1.
Use distinct source and scratch arrays. Preserve partial scratch on NeedInput.
Only a confirmed end of input should set final. Keep the unread suffix until
the next call, including after an invalid line.

## Concrete reader surface

Each adapter exports its own concrete Reader and these operations. The common names describe
source compatibility. A procedure expecting one adapter's Reader cannot accept another's record.

```oberon
TYPE Reader* = RECORD (* private source, scan state, fixed arrays and diagnostics *) END;

PROCEDURE NextText*(VAR r: Reader; VAR value: STRING): BOOLEAN;
PROCEDURE Status*(VAR r: Reader): INTEGER;
PROCEDURE Number*(VAR r: Reader): INTEGER;
PROCEDURE ErrorAt*(VAR r: Reader): INTEGER;
```

Queries are observationally read-only and never probe the source. The memory adapter adds

```oberon
PROCEDURE Init*(VAR r: Reader; source: BYTES);
PROCEDURE Clear*(VAR r: Reader);
```

Init retains the immutable source, rewinds to byte zero and abandons all previous state. The caller
can immediately overwrite its own BYTES variable. Clear releases the reader's source holding and
returns to inactive state. Neither operation changes previously returned STRING values. No manual
FREE or Close for memory. Existing IO.Memory.Read and Write keep their current contracts.

## Observable state

Status describes the most recent operation until the next transition. Use the names exported by the chosen adapter. Memory cannot report
WouldBlock or ReadError. Those names are reserved for stream adapters. Compare in the Lines namespace. Only Ready corresponds to TRUE.
Number is the most recently reported physical line, including rejected lines, or zero before any.
On a transport stop it stays at the last reported number. It never guesses a partial line number.

| Status | ErrorAt | Next call |
|---|---|---|
| Inactive | -1 | Fresh, cleared or closed reader. FALSE until initialized or opened. |
| Start | -1 | Immediately after successful setup. Number is zero. |
| Ready | -1 | One complete value, possibly empty. Advance normally. |
| TooLong | First excess payload byte offset, equal to the byte limit | Continue draining the rejected line, then seek the next event. |
| InvalidUTF8 | First byte of the first failing sequence in that line | Advance past the rejected line. |
| WouldBlock | -1 | Preserve private progress. Resume only after readiness. |
| End | -1 | Stable FALSE without further reads. |
| ReadError | -1 | Stable FALSE. Keep the original IO status and adapter diagnostic available. |
| NumberOverflow | -1 | Stable FALSE. Never wrap into a valid line number. |

For stream adapters add `ReadStatus(VAR r: Reader): INTEGER` to recover IO.Failed, IO.Closed,
IO.NoProgress or IO.ProviderError on ReadError. Return IO.WouldBlock on WouldBlock, IO.End on End
and IO.Ok otherwise. Clear or any close attempt on an active reader resets Number to zero and ErrorAt to -1.
Fail-fast clients must inspect Status after the loop. A bare WHILE cannot distinguish EOF from failure.

## From bytes to a managed value

1. Use a private IO.Lines.Scanner, pending Bytes.Range, final flag, input array and distinct payload
   array. Both arrays belong to the logical reader state. Memory and file readers use 512 bytes for reads
   and 4,096 payload bytes per line. Export MaxLineBytes = 4096. The limit excludes LF and CRLF.
   Use IO.Lines.Text.NextText for caller-selected limits and [IO.Lines.Next](IO-LINES.md) for bytes.
2. Consume pending bytes first. Only on NeedInput issue one positive read. Memory copies the smaller of the remaining length and the chunk capacity
   by indexing the retained BYTES value. Advance only after an exact copy. Mark final when
   the source is exhausted. For streams use the [primitive contract](IO.md#primitive-contract).
   Never drop a pending terminal condition or refill over an unread suffix.
3. Keep advancing on progress until one event or stop. Only IO.End finalizes the scanner. Preserve
   partial bytes, a held CR, discard state and buffered suffix across WouldBlock. Latch fatal
   failures without flushing a partial line. Internal InvalidRange or InvalidState indicates a
   broken adapter invariant and must be diagnosed separately from external input.
4. On scanner TooLong report immediately. Do not decode the prefix. Length rejection takes precedence
   over any UTF-8 error on the same line. On Ready call [Text.DecodeField](TEXT.md) on exactly the
   emitted part. Map both Malformed and NeedMore to InvalidUTF8 with the decoder's byte offset.
   A truncated sequence before EOF is a bad line even without a delimiter. BOM and U+0000 survive.
5. Replace value only on successful decoding. A STRING may allocate and outlive the reader. Count
   retained results and the input BYTES separately from the fixed scanner storage. The caller can
   avoid retaining the full document by choosing a streaming source.

## Boundaries to verify

A NextText call may block or drain arbitrarily many bytes after an oversized line. Use the bounded
scanner step for event-loop work. A memory reader copy has independent progress,
including its buffered suffix. For a file reader apply the live-owner contract.
Any admitted alias shares the complete reader state, including pending bytes, line count and
diagnostics. Close invalidates even unread buffered data on every alias. Never mix direct reads
with buffered reads or retain caller arrays. Prove copy and close behavior before release. The native memory client verifies BYTES indexing, embedded scanner state,
dotted imports and retained STRING results. The scripted provider lives in the
test suite. The [file client](IO-FILES-TESTS.md#native-read-profile) uses a separate Linux test binding. Socket adapters remain future work.

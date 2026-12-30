# Oberon standard library

`@oberon/stdlib` 1.2.0 is an [MIT-licensed](LICENSE) source library for Oberon-07z. It ships 41 modules with no external package dependencies. The compiler supplies SYSTEM and Host modules.

[Install and run](#install) · [Browse modules](#modules) · [Find a signature](docs/Signatures.md) · [Run examples](docs/Examples.md)

| I want to… | Start here |
|---|---|
| Search a short read, build a frame or keep a field | [Bytes, Buf, Binary and Arena](docs/Core.md) |
| Decode UTF-8, parse a number or format output | [Text and conversion](docs/Text.md) |
| Read lines, replace a file or resume a partial transfer | [Streams and files](docs/IO.md) |
| Work with paths, arguments, deadlines or sockets | [Platform and networking](docs/Platform.md) |

Use caller-owned arrays for scratch, managed STRING and BYTES for retained values,
and Arena for groups of allocations with one lifetime. Array bounds checks cannot
tell which bytes were filled by the last read. Pass the live range explicitly.
Close owned resources and discard blocks after their arena resets.

Checked OS examples target Linux x86-64. macOS and Windows have not been qualified. Path.Windows processes Windows syntax on any host.

## Which version to ask for

Version 1.x never removes a name and never changes what one does. A program
written for 1.0.0 builds with every later 1.x and behaves the same.

So ask for the first version that has what you use, and accept the later ones:
`"@oberon/stdlib" = "^1.2.0"`. `gritpack add @oberon/stdlib 1.2.0` writes it that
way. This matters most in a library. A project has one version of each package,
and a library that asks for exactly `=1.0.0` keeps every program that uses it
from taking a later one. The lock file still gives each project the same version
on every build until you update it.

## Heap-free modules

Use the heap-free group for programs that prohibit managed allocation.
This group runs with `--heap none` at default optimization and with `-O`.
Binary, Bits.U64 and Text.Unsigned use portable SYSTEM word operations.
IO supplies the shared status constants.

```text
heap-free    Binary Bits Bits.U64 Buf Bytes IO IO.Buffered IO.Fmt IO.Lines
heap-free    IO.Memory IO.Relay IO.Transfer Math Net.Status Random Text.ASCII Text.Format
heap-free    Text.Parse Text.Real Text.Strings Text.UTF8 Text.Unsigned
dynamic      Arena
managed      Bytes.Builder Bytes.Managed IO.Files.Lines IO.Lines.Text IO.Memory.Lines
managed      Net.IP Path Text Text.Builder Text.Fmt
host         IO.Console IO.Directories IO.Files Net.TCP Net.UDP Process Process.Children
host         Time
```

Only the heap-free group carries this build guarantee. Arena.Open creates
dynamic storage. Managed modules use STRING or BYTES, and host modules
depend on platform services. Classify every new module here and exercise
each heap-free addition in the client.

## Allocation refusal

Check the result of every acquisition. Explicit `NEW` can return `NIL`.
If storage is refused, `Arena.Open`, `Arena.OpenBounded` and `Arena.Mark` return
`Arena.NoMemory` with the previous state and outputs intact.
A refused path component returns `Path.NoMemory` and preserves the previous result.
File and directory acquisitions return `IO.Failed` with the module's `NoMemory`
reason. Check `IO.Files.Lines.FileReason` for a line reader. Close an existing
walk after a failed descent. A refused child allocation returns
`Process.Children.Exhausted` before spawning. Implicit allocation failures can still trap.

Rebuild libraries and clients together for compiler archive revision v5r6.
Use Gritpack 1.2.90 or later across a shared state directory. Isolate older
tools in a separate store.

## Migrating from RC3

See the [migration guide](docs/Migration.md) for 0.1.0 and all 1.0 release candidates.

- Rebuild dependent archives for v5r6 and update the exact dependency and lock together. An RC3 lock continues to select RC3.
- [Arena.Open](docs/Core.md#arena) now accepts caller-sized budgets and grows the owner index and mark storage. Choose Arena.OpenBounded to retain the old capacity, owner admission and nesting checks. Check Arena.NoMemory when opening or adding a mark.
- [Text.Fmt](docs/Text.md#building-and-laying-out-output) builder calls accept widths above 4096. Enforce a separate application width policy if needed. Direct STRING calls retain MaxWidth.
- [Line readers](docs/IO.md#iolines) keep the 4096-byte convenience budget. Use caller scratch for larger lines.
- [File operations](docs/IO.md#iofiles) now include explicit positioning, sync and durable replacement. [Process.Children](docs/Platform.md#processchildren) adds checked child ownership and waiting.

## Install

Gritpack shows you the [Oberon](https://oberonlang.org) compiler licence and asks you to accept it.
Use Oberon 1.0.0 and Gritpack 1.2.90 or later with Taxis. Both examples use the same source package. The compiler builds the modules your program imports.

```sh
oberon new sample
cd sample
```

Replace `src/main.ob` with this portable program. It checks the two bytes
of a big-endian integer and runs without a heap.

```oberon
MODULE Main;
IMPORT Fmt := IO.Fmt, Binary;
PROCEDURE main*(): INTEGER;
VAR buf: ARRAY 20 OF BYTE; pos: INTEGER;
BEGIN
  ASSERT(Fmt.Decimal(buf, -42) = 3);
  pos := 0;
  ASSERT(Binary.WriteU16BE(buf, pos, 513));
  ASSERT((pos = 2) & (buf[0] = 2) & (buf[1] = 1))
  RETURN 0
END main;
END Main.
```

```sh
gritpack add @oberon/stdlib 1.2.0
gritpack verify
oberon build . --heap none -o demo
./demo
```

A successful run exits silently with status zero. For a Linux file and
console example, use the following `src/main.ob` in a fresh sample and
repeat the install and verify steps. Use a writable test directory because
the example writes `roundtrip.txt` and prints the text it reads back.

```oberon
MODULE Main;
IMPORT IO, F := IO.Files, C := IO.Console;
PROCEDURE main*(): INTEGER;
VAR value: STRING; report: F.Report;
BEGIN
  ASSERT(F.WriteText("roundtrip.txt", "café", report) = IO.Ok);
  ASSERT(F.ReadText("roundtrip.txt", 5, value, report) = IO.Ok);
  ASSERT(value = "café");
  ASSERT(C.PrintLine(value) = IO.Ok)
  RETURN 0
END main;
END Main.
```

```sh
oberon build . -o demo
./demo
# café
```

Keep `src/`, `gritpack.toml` and `gritpack.lock` in version control. From
a clean checkout containing those three entries, restore the locked package
from its registry and repeat the build command for the example you chose.

```sh
gritpack sync --frozen
gritpack verify
```

An existing lock on 0.1.0 restores that release. To use newer modules,
update the dependency deliberately and review the lock change. Never edit
files under `packages/`. For applications from the development snapshot,
import `LT := IO.Lines.Text` and change `L.NextText(...)` to `LT.NextText(...)`.
Keep `L := IO.Lines` for the scanner, line and statuses. This move does
not affect callers of the published 0.1.0 API.

## Modules

| Module | What it provides |
|---|---|
| [`Bytes`](docs/Signatures.md#bytes) | Compare, search and split whole arrays or checked ranges. Exact `Copy` and overlap-safe `Move`. |
| [`Buf`](docs/Signatures.md#buf) | Fixed-capacity construction in caller storage. Append bytes, arrays or ranges, check remaining room, truncate and copy out the live prefix. |
| [`Bytes.Managed`](docs/Signatures.md#bytesmanaged) | Freeze a live prefix or field into immutable BYTES. Copy a checked interval back into writable storage. |
| [`Bytes.Builder`](docs/Signatures.md#bytesbuilder) | Collect bytes, UTF-8 text, numbers and hexadecimal digits one after the other, and hand them over as one BYTES value. An optional limit is answered once, by Finish. |
| [`Binary`](docs/Signatures.md#binary) | Signed and unsigned 8/16/32/64-bit fields, both byte orders, native UINT64 and canonical varints. |
| [`IO.Fmt`](docs/Signatures.md#iofmt) | ASCII output into byte arrays: `Decimal` (any INTEGER, including the minimum), `HexByte`, and hexdump rows (`HexRow`, `HexPrefix`). |
| [`IO`](docs/Signatures.md#io) | Named transfer statuses including Busy, NoProgress and ProviderError. |
| [`IO.Transfer`](docs/Signatures.md#iotransfer) | One exact-transfer state machine (Begin, Resume, Next, Step, Finish, Cancel, Limit) shared by every provider. Resumable after WouldBlock with the unsent suffix kept. Heap-free. |
| [`IO.Relay`](docs/Signatures.md#iorelay) | Bounded Copy, CopyN and Discard between caller-owned providers. Retains only coordinates. Heap-free. |
| [`IO.Console`](docs/Signatures.md#ioconsole) | Print UTF-8, send diagnostics to stderr and transfer byte ranges. Scripted provider available. |
| [`Process.Children`](docs/Signatures.md#processchildren) | Start a direct child with explicit arguments, wait with a timeout, signal and reap it. [Example](docs/Examples.md#run-and-collect-a-child) |
| [`Process`](docs/Signatures.md#process) | User arguments, invocation name and environment lookup. Scripted provider available. |
| [`Path`](docs/Signatures.md#path) | Clean, join, inspect and relativize POSIX and Windows paths on any host. |
| [`IO.Directories`](docs/Signatures.md#iodirectories) | Create, ensure, check existence, inspect metadata, remove one empty directory, list and walk with limits. |
| [`IO.Files`](docs/Signatures.md#iofiles) | Copy streams a bounded atomic replacement. ReadText, WriteText, ReadAll, Replace, exclusive Create, truncate, append and checked streaming transfers. BeginReplace, FinishReplace and CancelReplace stream an atomic replacement. FinishDurable adds durability. Position, Seek, Size, Truncate and Sync on open handles; Remove and Rename (atomic, with an optional no-replace). ReadExact, ReadExactRange, WriteAll and the resumable ReadTransfer and WriteTransfer. |
| [`IO.Files.Lines`](docs/Signatures.md#iofileslines) | Checked-profile UTF-8 iteration over regular files. |
| [`IO.Lines`](docs/Signatures.md#iolines) | Scan byte chunks with caller-owned scratch. Next returns a byte range. Heap-free: builds with `--heap none`. |
| [`IO.Lines.Text`](docs/Signatures.md#iolinestext) | NextText runs IO.Lines.Next and decodes a Ready line into a validated STRING. InvalidUTF8 reports a malformed line. |
| [`IO.Memory.Lines`](docs/Signatures.md#iomemorylines) | Iterate a managed BYTES document as UTF-8 lines with diagnostics and independent reader copies. |
| [`IO.Memory`](docs/Signatures.md#iomemory) | Reading from and writing to caller-owned byte arrays at an explicit cursor. Source and destination may be the same array. Source and Sink are stream cursors with ReadSome, WriteSome and exact transfers. Their storage must differ from the transfer array. |
| [`Text`](docs/Signatures.md#text) | Inspect, search, split at the first separator, iterate fields and lines, remove affixes, join, repeat, trim and convert managed STRING values, including UINT64 and binary64 REAL. |
| [`Text.Builder`](docs/Signatures.md#textbuilder) | Assemble managed text with a UTF-8 byte limit, atomic appends and immutable snapshots. |
| [`Text.UTF8`](docs/Signatures.md#textutf8) | Strict UTF-8 validation, scalar counting, incremental decoding and encoding. |
| [`Text.ASCII`](docs/Signatures.md#textascii) | Classification (`IsAlpha`, `IsDigit`, `IsSpace`) and ASCII case conversion (`Lower`, `Upper`). |
| [`Text.Strings`](docs/Signatures.md#textstrings) | Operations on 0X-terminated `ARRAY OF CHAR`: `Length`, `CharAt`, `Substr`, `Trim`, `TrimLeft`, `TrimRight`, `Concat`, `Find`, `StartsWith`, `EndsWith`. |
| [`Text.Format`](docs/Signatures.md#textformat) | `Integer`, `IntegerBase` and `IntegerBaseBytes` write canonical INTEGER text in bases 2–36 into CHAR or byte arrays (`IntegerMaxBytes` 20, `IntegerBaseMaxBytes` 65). |
| [`Text.Fmt`](docs/Signatures.md#textfmt) | Opt-in managed fields: checked width, fill and alignment for text, INTEGER in bases 2–36 and fixed decimal places rounded by Text.Real. Refusals leave the output and builder unchanged. Scientific notation and compile-time format strings are separate proposals. |
| [`Text.Parse`](docs/Signatures.md#textparse) | Signed INTEGER in decimal or bases 2–36, and strict BOOLEAN parsing from CHAR arrays, exact byte arrays or selected byte fields. |
| [`Text.Real`](docs/Signatures.md#textreal) | Binary64 REAL text: correctly rounded `ParseField` (and a streaming `Scanner`), shortest round-trip `FormatBytes` (`MaxBytes` 24) and exact `FixedBytes` (0–18 places). Heap-free, portable. Text.Parse statuses. |
| [`Text.Unsigned`](docs/Signatures.md#textunsigned) | UINT64 in bases 2–36: `ParseField` and bounded `FormatBytes` (`MaxBytes` 64). Heap-free. Uses portable SYSTEM. |
| [`Arena`](docs/Signatures.md#arena) | Caller-sized regions with checked handles and blocks, zeroed reservation (`Alloc`), `Fill`, overlap-safe `Copy`, nested `Mark`/`Rewind` scopes and reset. |
| [`Bits`](docs/Signatures.md#bits) | Bit operations on integer words. |
| [`Bits.U64`](docs/Signatures.md#bitsu64) | Native unsigned 64-bit words: checked and modular arithmetic, bit-view conversions. Uses portable SYSTEM. |
| [`Math`](docs/Signatures.md#math) | Checked integer arithmetic, real conversions and elementary functions. |
| [`Random`](docs/Signatures.md#random) | Seeded generation, bounded choices and shuffling for simulation. Unsuitable for secrets. |
| [`Time`](docs/Signatures.md#time) | Durations, deadlines, wall time and simulated clocks. |
| [`IO.Buffered`](docs/Signatures.md#iobuffered) | Caller-owned ring with readable and writable windows and partial transfers. ReadExact and WriteAll suspend on an empty or full ring and resume through IO.Transfer. |
| [`Net.IP`](docs/Signatures.md#netip) | IPv4 and IPv6 addresses, endpoints, prefixes and subnet membership. |
| [`Net.Status`](docs/Signatures.md#netstatus) | Normalize checked Host.Net and Host.Events results. TCP and AsyncIO.Net already do this for you. |
| [`Net.TCP`](docs/Signatures.md#nettcp) | Listeners, streams, readiness registration, partial transfers and shutdown. |
| [`Net.UDP`](docs/Signatures.md#netudp) | Atomic datagrams, sender endpoints and truncation. Verified on Linux IPv4 and IPv6. |

## Binary integer fields

Choose a suffix and prefix it with Read, Take or Write. Every operation is
heap-free. The byte order is explicit and positions are zero-based.

| Suffix | Oberon type | Encoding |
|---|---|---|
| U8, I8 | INTEGER | One byte |
| U16BE, U16LE, I16BE, I16LE | INTEGER | Two bytes |
| U32BE, U32LE, I32BE, I32LE | INTEGER | Four bytes |
| I64BE, I64LE | INTEGER | Eight bytes, two's complement |
| U64BE, U64LE | UINT64 | Eight bytes, full unsigned range |

Use Read for a fully live array, Take for a live range and Write for one
atomic field. Read and Write return BOOLEAN. Take returns Binary.Ready,
NeedMore or InvalidRange. A refusal preserves all outputs and the cursor.
For example, given a writable array, a position and a native UINT64 value,

```oberon
IF Binary.WriteU64LE(data, pos, generation) THEN
  (* Eight bytes committed. pos now points to the next field. *)
END
```

For variable-length integers use VarU64Size, WriteVarU64 and TakeVarU64,
or VarI64Size, WriteVarI64 and TakeVarI64 for ZigZag. Size is 1–10 bytes.
Take rejects redundant encodings with Binary.NonCanonical and a tenth
byte greater than one with Binary.Overflow. Retry only NeedMore with
additional input. The caller decides how to handle EOF.

See the [binary call table](docs/Core.md#binary).

## A short read into reusable scratch

Import `Bytes, M := Bytes.Managed, Binary`. Given a scratch array and the
number of bytes actually read, decode a four-byte big-endian payload length
and retain the first complete payload. Here live and field are Bytes.Range,
size is INTEGER and saved is BYTES. The caller sets its own payload limit.

```oberon
IF Bytes.Prefix(scratch, used, live) THEN
  IF Binary.TakeU32BE(scratch, live, size) = Binary.Ready THEN
    IF (size <= limit) & (Bytes.Take(live, size, field) = Bytes.Ready) THEN
      IF M.FreezeRange(scratch, used, field, saved) = M.Ok THEN
        Deliver(saved)
      END
    END
  END
END
```

Deliver stands for application code. Rebuild the local cursor from the
unconsumed prefix after refill. Commit the cursor only after the complete body arrives.
TakeU32BE returns Binary.NeedMore on 0–3 live bytes, even when capacity
is larger. A malformed range returns Binary.InvalidRange. Both preserve
the cursor and value. Use ReadU32BE only when the full extent is live.

Use M.Freeze(scratch, used, saved) for the whole live prefix. Snapshots
use managed storage and survive scratch reuse. Empty selections succeed.
Invalid ranges and unrepresentable lengths preserve saved. M.CopyFrom(saved,
field, dst, start) copies exactly the selected bytes without a new snapshot
and returns FALSE without writes if either interval is invalid. Compute field
relative to saved. Import only Bytes and Binary on heap-free paths.

## Command-line applications

Import `C := IO.Console, IO, Process`. The first user argument has index
zero. Use ProgramName separately to get the invocation spelling. Argument
and Environment replace their output only on Process.Ok. A missing variable
returns Process.Missing. An empty one succeeds with an empty STRING.

```oberon
IF Process.ArgumentCount() # 1 THEN
  code := 64;
  diagnostic := C.ErrorLine("usage: echo NAME")
ELSIF Process.Argument(0, name) # Process.Ok THEN
  code := 1
ELSIF C.PrintLine(name) # IO.Ok THEN
  code := 1
ELSE
  code := 0
END
```

Return code from Main.main. Print adds no newline. PrintLine and ErrorLine
append one LF to stdout and stderr respectively. Stop on a text output
failure. A prefix may already have been written. For resumable output use
WriteAllRange with Stdout or Stderr and advance only by the reported count.
ReadSome reads stdin. Standard streams are borrowed and never closed.

## Working with paths

Choose `Path.POSIX` or `Path.Windows` for the spelling you want to process.
To find a sibling file, declare `folder, config: STRING` and `status: INTEGER`.

```oberon
status := Path.Dir(Path.POSIX, "/srv/app/main.ob", folder);
IF status = Path.Ok THEN
  status := Path.Join(Path.POSIX, folder, "settings.toml", config)
END
```

The result is `/srv/app/settings.toml`. Base gives the filename and Extension
includes the last qualifying dot. Clean simplifies separators and dot
components. Kind distinguishes drives, shares and relative paths. Relative
takes a fully qualified origin directory and target on the same root.

Failures preserve the output. Join rejects rooted children, but a relative
child can escape via `..`. Path does no filesystem lookup or access checks.
IO.Files uses the spelling you pass it.

## Listing and walking directories

Import `IO, D := IO.Directories`. Use `D.Create` for exclusive creation or
`D.Ensure` to accept an existing directory. Both require an existing parent.
`D.CheckExists(path, present, why)` distinguishes absence from errors such
as denied access. A dangling link exists. `D.Inspect(path, info, why)`
reports the final entry itself and the byte length of a regular file.

Use `D.Open(c, root)` for one level. For a bounded walk, declare
`c: D.Cursor`, `entry: D.Entry` and `limits: D.Limits`.

`root` must be the directory itself. A link there is refused, with
`D.LinkRefused` or `D.NotDirectory` as the reason. `/dev/fd` on Linux and
`/tmp` on a Mac are such links: open `/proc/self/fd` and `/private/tmp`
instead. If you trust the link, `/tmp/.` opens what it points to.

```oberon
limits.maxDepth := 8;
limits.maxEntries := 10000;
limits.maxPathBytes := 4096;
IF D.Walk(c, root, limits) = IO.Ok THEN
  WHILE D.Next(c, entry) DO
    IF (entry.kind = D.Directory) & (entry.name = "build") THEN
      D.SkipChildren(c)
    ELSE
      Show(entry.relative)
    END
  END;
  stopped := D.Status(c);
  why := D.Reason(c);
  closed := D.Close(c);
  IF stopped # IO.End THEN ReportWalk(stopped, why) END;
  IF closed # IO.Ok THEN ReportClose(D.Reason(c)) END
ELSE
  ReportOpen(D.Reason(c))
END
```

Close after every successful acquisition, including early exits. Names and
relative paths survive close. A depth cutoff is normal. Extra entries and
overlong paths fail explicitly. Links are leaves. Ancestors of the supplied
root must be trusted.

## Reading files

For a whole UTF-8 document, import `IO, Files := IO.Files`. Declare
`document: STRING` and `report: Files.Report`.

```oberon
IF Files.ReadText(path, 1048576, document, report) = IO.Ok THEN
  Process(document)
ELSIF report.reason = Files.InvalidUTF8 THEN
  BadEncoding(report.errorAt)
ELSE
  ReadFailed(report.stage, report.reason)
END
```

The limit counts encoded bytes. The previous string survives any failure.
On success the string remains usable after the file is closed or replaced.
For line-by-line processing of larger files, use IO.Files.Lines.

Use `IO.Files.OpenRead` and `ReadSome` for binary transfers or
`IO.Files.ReadAll(path, maxBytes, data, report)` for a bounded BYTES
result. The latter publishes only after EOF and successful close. To
read text, import `IO, Lines := IO.Files.Lines` and declare a Lines.Reader.

```oberon
opened := Lines.Open(r, path);
IF opened = IO.Ok THEN
  WHILE Lines.NextText(r, line) DO
    Process(Lines.Number(r), line)
  END;
  stopped := Lines.Status(r);
  number := Lines.Number(r);
  at := Lines.ErrorAt(r);
  reason := Lines.FileReason(r);
  closed := Lines.Close(r);
  IF stopped # Lines.End THEN Report(stopped, number, at, reason) END;
  IF closed # IO.Ok THEN ReportClose(Lines.FileReason(r)) END
ELSE
  ReportOpen(Lines.FileReason(r))
END
```

Close exactly once after any successful open, including early exits.
Copies share the cursor and unread suffix. Closing one invalidates all
copies even if the OS reuses a slot. Save diagnostics before closing.
ReadStatus supplies the underlying transfer status on ReadError.

## Writing files

For a complete document, import `IO, Files := IO.Files` and declare
`report: Files.Report`. WriteText encodes UTF-8 and calls Replace, which writes and closes a sibling file before
publishing it atomically. An existing reader may still see the old version.

```oberon
IF Files.WriteText(path, document, report) # IO.Ok THEN
  IF report.publication = Files.Unknown THEN CheckDestination(path) END;
  ReportFailure(report.stage, report.reason, report.closeReason, report.cleanupReason)
END
```

Inspect an unknown outcome before retrying. Atomic publication does not
guarantee power-loss durability. For streaming, choose Create for a new
file, OpenAppend for per-write append, or OpenTruncate for immediate
destructive overwrite. WriteAllRange returns the accepted prefix in
`sent`, even on failure. Resume at that offset and check Close separately.
WriteTransfer keeps that state in an IO.Transfer.State and resumes after
WouldBlock or NoSpace without resending accepted bytes.

## Relaying a byte stream

Use `R := IO.Relay` with `T := IO.Transfer`. Start once with
`status := R.Copy(r, LEN(scratch))` for a stream through EOF.
Use `R.CopyN(r, LEN(scratch), count)` for an exact field or
`R.Discard(r, LEN(scratch), count)` to skip a field without writing.
After a successful start, one turn looks like this.

```oberon
R.Resume(r, LEN(scratch), 3);
WHILE R.Next(r, direction, start, count) DO
  IF direction = T.Read THEN
    status := Files.ReadSome(file, scratch, start, count, n)
  ELSE
    status := TCP.WriteSome(stream, scratch, start, count, n)
  END;
  R.Step(r, status, n)
END;
status := R.Finish(r, progress)
```

Keep the same scratch and endpoints until finished. The three-call budget
covers reads and writes together. On WouldBlock, wait for the last direction
before resuming. On budget exhaustion, Busy yields to the next turn.
Check the last provider result to distinguish provider Busy. After Cancel or
failure, Done counts confirmed output and Rest gives the unsent scratch range.
Discard counts consumed input. The caller closes both endpoints.
See [relay operations](docs/IO.md#iorelay).

## Reading managed lines

Import `Lines := IO.Memory.Lines, Text`. Declare `r: Lines.Reader` and
`line, saved: STRING`. The first line remains available after the next
read and after Clear.

```oberon
Lines.Init(r, Text.Encode("name=café\r\nport=443"));
WHILE Lines.NextText(r, line) DO
  IF Lines.Number(r) = 1 THEN saved := line END
END;
IF Lines.Status(r) # Lines.End THEN
  Report(Lines.Status(r), Lines.Number(r), Lines.ErrorAt(r))
END;
Lines.Clear(r)
```

TRUE delivers one line, including an empty one. FALSE preserves line.
Inspect Status before clearing. InvalidUTF8 and TooLong are recoverable.
Report the one-based line number and zero-based byte offset, then call
NextText again to continue. The reader consumes 512-byte chunks and
accepts up to Lines.MaxLineBytes (4096) payload bytes per line.
It retains the source until Clear, reinitialization or scope exit.
Use the bounded interface below for other limits or streaming sources.

## Reading lines without losing read-ahead

Import `L := IO.Lines, Bytes`. Start with a fresh stream and a complete byte
array. Here scan is an L.Scanner, pending is a Bytes.Range, line is an L.Line,
and scratch is a separate byte array. The two handlers belong to the caller.

```oberon
L.Reset(scan);
pending.start := 0; pending.count := LEN(data);
status := L.Next(scan, data, pending, TRUE, scratch, line);
WHILE (status = L.Ready) OR (status = L.TooLong) DO
  IF status = L.Ready THEN
    Process(scratch, line.part, line.number)
  ELSE
    ReportLongLine(line.number)
  END;
  status := L.Next(scan, data, pending, TRUE, scratch, line)
END;
ASSERT(status = L.End)
```

For streaming input, set final only when the source confirms EOF. Refill only
on NeedInput. Keep the same scanner, scratch and unread suffix between calls.
If a read fails, handle it at the source instead of passing a false EOF.
After final is set, keep passing TRUE and the remaining suffix until End.

Ready supplies a one-based line number, a live range starting at zero and
LF, CRLF or Unterminated. Only payload bytes count against LEN(scratch).
A bare CR is payload. TooLong identifies the line once, with no usable prefix.
Continue calling Next to drain it. Only Ready and TooLong replace line.
InvalidRange and InvalidState allow correction before retry. NumberOverflow
stops before consuming the next line. Reset starts another stream.

For raw bytes use Bytes.Copy to retain a field before the next call.
IO.Lines declares no STRING or BYTES, so a client that imports only IO.Lines
and Bytes builds with `--heap none`. For managed text also import
`LT := IO.Lines.Text`, keep the same variables and pass an additional STRING
and INTEGER to `LT.NextText(scan, data, pending, final, scratch, line, value, at)`.
It returns the IO.Lines statuses plus LT.InvalidUTF8.
Only Ready replaces value. LT.InvalidUTF8 reports the lead byte of a malformed
or truncated sequence. TooLong wins over UTF-8 errors and sets at to the
scratch capacity. Both report line.number once. Other statuses set at to -1.
After NeedInput keep scratch intact until the line is complete.
See [line scanning](docs/IO.md#iolines).

## Working with managed text

Import `Text`. With STRING variables key and value, split once and trim
the edges without discarding any later equals signs.

```oberon
IF Text.Cut("  name = é🙂=ok ", "=", key, value) THEN
  key := Text.Trim(key);
  value := Text.Trim(value)
END
```

The results are "name" and "é🙂=ok". Cut preserves both outputs on a
missing or empty separator. Use distinct output variables.

- Length, CharAt, Substr and search use zero-based Unicode scalar coordinates.
  UTF8Length counts bytes. For "Aé🙂Z" the lengths are 4 and 8.
  `Text.Substr(s, 1, 2, part)` selects "é🙂" from that input. CharAt and
  Substr return FALSE on an invalid interval and preserve their output.
- Find, FindFrom and LastIndex return -1 on absence. FindFrom includes its
  start. Contains, StartsWith and EndsWith accept an empty pattern.
  Count ignores overlap and returns zero for an empty pattern. Literal
  matching can take O(n × m) comparisons for n scalars and a pattern of m.
- Trim, TrimLeft, TrimRight and IsBlank recognize U+0009 through U+000D
  and space. IsEmpty tests length zero. Equal and Compare use exact scalar
  order. EqualFoldASCII, LowerASCII and UpperASCII change only ASCII letters.
  Concat and all other operations preserve embedded NULs.

Text.Lines(doc, scan) and Text.NextLine(scan, line) iterate LF or CRLF lines of a STRING with no
trailing empty line. A bare CR stays in the line. RemovePrefix and RemoveSuffix return the
remainder after a literal affix and preserve rest on a miss. Join(items, count, sep, result) and
Repeat(s, count, result) refuse invalid counts and results longer than MAX(INTEGER) DIV 4 scalars.
See [managed strings](docs/Text.md#managed-strings).

## Building bytes

Import `Out := Bytes.Builder` and declare `b: Out.Builder` and `data: BYTES`.
A new builder is empty and ready.

```oberon
Out.PutText(b, "size="); Out.PutInt(b, 42); Out.Put(b, 10);
IF Out.Finish(b, data) THEN Send(data) END
```

Finish hands the bytes over and leaves the builder empty for the next value.
There is no limit unless you set one. After `Out.Limit(b, 4096)` whatever would
go beyond is not taken, nor anything after it, and Finish answers FALSE. So one
question at the end is enough. See the [call table](docs/Core.md#bytesbuilder).

## Building text with a byte limit

Import `B := Text.Builder` and declare `b: B.Builder` and `saved: STRING`.
This example builds "port=443 ready=true" in exactly 19 bytes.

```oberon
IF B.Init(b, 19) & B.Append(b, "port=") & B.AppendInt(b, 443)
    & B.Append(b, " ready=") & B.AppendBool(b, TRUE) THEN
  saved := B.Snapshot(b);
  B.Reset(b)
END
```

Init accepts any nonnegative limit without reserving the payload. A fresh
builder has zero room. Length counts scalars, UTF8Length counts bytes and
Available reports the remaining byte budget. AppendChar accepts a single
scalar. AppendLine includes one LF in its capacity check. A rejected call
leaves earlier calls intact, so the caller can retry with a smaller input.

Reset keeps the limit. Copies advance independently. Saved STRINGs survive
all later mutations and owner scope exit. The runtime can reuse unique
storage. Holding a snapshot or copy may require copying the prefix on
the next append. Take one final snapshot when building large results.
The limit covers UTF-8 payload only. Runtime allocation failure can end
the process. For caller-owned fixed storage use Buf.

## Reading and writing numbers and flags

Import `Text, P := Text.Parse`. For a STRING field, parse directly and
check the status before using the result.

```oberon
status := Text.ParseInt(Text.Trim(field), port, at);
IF status = P.Ok THEN canonical := Text.FromInt(port) END;

status := Text.ParseBool("false", enabled, at);
IF status = P.Ok THEN flag := Text.FromBool(enabled) END;

status := Text.ParseIntBase(field, 16, mask, at);
IF status = P.Ok THEN shown := Text.FromIntBase(mask, 16) END;

status := Text.ParseReal(field, ratio, at);
IF status = P.Ok THEN shown := Text.FromReal(ratio) END
```

Signed decimal accepts one optional sign and leading zeros. FromInt emits
canonical decimal across the full signed 64-bit range. Boolean input and
output use exactly "true" and "false". Neither parser trims. The first
example trims explicitly, so at refers to the trimmed field.

Success sets at to -1. Failure preserves the previous value and reports
the first offending scalar, counting from zero. An incomplete token points
to the end. Check P.MissingDigits, P.InvalidDigit, P.Overflow or
P.InvalidBoolean. Embedded NUL is input and fails at its own position.

Explicit bases accept 2 through 36, either letter case and no prefix.
Output is lowercase. ParseIntBase returns P.InvalidBase with at = -1 for
another base. FromIntBase requires a base in 2–36 and traps otherwise.

ParseReal is correctly rounded and refuses overflow. FromReal gives the
shortest spelling that reads back exactly (`0.1`, `1e16`, `-0.0`) and traps
on infinities and NaN. For byte fields and fixed places use Text.Real.

## Replacing text and iterating fields

```oberon
VAR scan: Text.Scanner; item, result: STRING;
BEGIN
  IF Text.Replace("a::b::::", "::", ",", result) THEN
    IF Text.Fields(result, ",", scan) THEN
      WHILE Text.NextField(scan, item) DO
        Process(item)
      END
    END
  END
```

Process receives "a", "b", "" and "". Replace works left to right on the
original text. Matches never overlap. Use an empty replacement to delete.
An empty pattern or a result longer than MAX(INTEGER) DIV 4 scalars returns
FALSE and leaves result unchanged. A missing pattern succeeds and returns the original text.

Fields retains the immutable source and separator. NextField returns one
managed STRING at a time, including an empty final field after a trailing
separator. Empty input yields one empty field. A failed NextField preserves
item. Exhaustion releases the scanner's holdings. Call Text.Reset(scan)
when stopping early. Returned fields survive reset and scanner copies
advance independently. Starting again with an empty separator fails and
leaves any active scan intact.

## Converting STRING and BYTES

Import `Text, U := Text.UTF8`. Given a BYTES variable payload and a STRING
variable saved, use the complete immutable value directly.

```oberon
payload := Text.Encode("café");
status := Text.Decode(payload, saved, at);
IF status = U.Ok THEN Use(saved) END
```

Encode produces five bytes here. No terminator or BOM is added. Decode
returns U.Ok and sets at to -1 on success. U.Malformed and U.NeedMore
preserve saved and report the zero-based lead byte of the first invalid
or truncated sequence. No normalization or replacement takes place.

## Keeping a UTF-8 field

Import `Text, U := Text.UTF8, Bytes`. Given a Bytes.Range called part,
a STRING called saved and two INTEGER variables status and at, use

```oberon
status := Text.DecodeField(scratch, part, saved, at);
IF status = U.Ok THEN Use(saved) END
```

Only the selected bytes must be valid. Success replaces saved, even for an
empty field. You can immediately refill scratch. Embedded NUL and BOM survive.
Malformed and NeedMore identify the first failing sequence by its absolute
lead-byte offset in scratch. InvalidRange and Ok set at to -1. Every failure
preserves saved. Use U.Next for input that may continue in the next chunk.

## Reading UTF-8

Import `U := Text.UTF8, Bytes`. For a complete byte array, `U.Valid(data)`
checks validity and `U.Count(data)` counts Unicode scalars or returns -1 on
invalid or incomplete input. Count already checks validity. NUL and the BOM
are ordinary scalars. No normalization or substitution takes place.

For a live prefix of scratch, diagnose the field or traverse it directly.

```oberon
IF Bytes.Prefix(scratch, used, pending) THEN
  status := U.Next(scratch, pending, scalar);
  WHILE status = U.Ok DO
    Consume(scalar);
    status := U.Next(scratch, pending, scalar)
  END
END
```

Here pending is a Bytes.Range and Consume is the application's scalar handler.
Only Ok advances pending and sets scalar. Done exhausts this range. On NeedMore
keep the remaining one to three bytes for refill, or report truncation at EOF.
Malformed means further input cannot repair the sequence. InvalidRange means
the coordinates are outside the array.

For diagnostics use `U.Validate(scratch, part, errorAt)`. It preserves part
and reports the lead byte of the first bad or incomplete sequence in scratch
coordinates. Ok and InvalidRange set errorAt to -1.

`U.Width(scalar)` returns 1 through 4, or -1 for a surrogate or out-of-range
value. `U.Encode(dst, used, scalar)` shares the Buf write position. Check for
U.Ok. InvalidRange, InvalidScalar and NoSpace leave used and every byte intact.

## Building a byte buffer

Import Buf and keep one length alongside your array. Start at zero. Binary writers
can advance the same length. Each call commits independently.

```oberon
VAR data: ARRAY 16 OF BYTE; saved: ARRAY 16 OF BYTE;
    used, n: INTEGER; ok: BOOLEAN;
BEGIN
  used := 0;
  ok := Buf.AppendByte(data, used, 65) & Buf.AppendByte(data, used, 0);
  IF ok THEN
    n := Buf.CopyOut(data, used, saved);
    IF n >= 0 THEN ok := Buf.Truncate(data, used, 0) END
  END
END
```

Here saved retains both bytes, including the zero. Only the first n bytes are
live. Truncating changes the length without erasing storage.

| Call | Contract |
|---|---|
| `Available(data, used)` | Remaining capacity, or -1 if used is invalid. |
| `AppendByte(data, used, byte)` | Append one byte. |
| `Append(data, used, src)` | Append the entire source array. |
| `AppendRange(data, used, src, part)` | Append only the selected Bytes.Range. |
| `AppendPair(data, used, a, b)` | Append two complete arrays in one call. |
| `AppendParts(data, used, a, left, b, right)` | Append two selected intervals in one call. |
| `Truncate(data, used, length)` | Accept lengths from zero through used. |
| `CopyOut(data, used, dst)` | Copy exactly used bytes or return -1 with dst untouched. |

A failed append or truncation returns FALSE and preserves the length and all
bytes. Keep source and destination storage distinct. Read-only inputs may share
storage. Empty ranges must still have valid positions. Use AppendPair or
AppendParts when a header and payload must fit together.

## Finding a field in a reused buffer

With exact arrays, use Equal, Compare, StartsWith, EndsWith, Contains, FindByte
or Find. Compare returns -1, 0 or 1 in unsigned byte order. Find and FindByte
return the first zero-based index or -1. An empty pattern matches at zero.
Zero bytes are ordinary data. These comparisons can exit early.

When scratch holds a short read, limit every query to the live prefix.
For a line containing `port=443`, byte 61 is the equals sign.

```oberon
IF Bytes.Prefix(scratch, used, line) THEN
  status := Bytes.CutByte(scratch, line, 61, key, value);
  IF status = Bytes.Found THEN
    (* key spans bytes 0 through 3. value starts at 5 and contains 3 bytes. *)
  END
END
```

Declare line, key and value as distinct Bytes.Range variables. CutByte splits
at the first delimiter, so later equals signs stay in the value. Either side
may be empty. Missing and InvalidRange preserve both outputs. Consume or copy
the fields before overwriting scratch.

EqualRange, CompareRange, FindByteRange and FindRange return TRUE for valid
coordinates and write the answer separately. FALSE preserves the output.
A successful search can report -1 for absence. Matches use the source array's
coordinates, including the start of the selected range for an empty pattern.

## Parsing a setting without copying

Import `P := Text.Parse` and pass the value range from CutByte directly.
After identifying the key, use the parser for that setting.

```oberon
IF isPort THEN
  status := P.IntegerField(scratch, value, port, at)
ELSE
  status := P.BooleanField(scratch, value, enabled, at)
END
```

Check `status = P.Ok` before using the result. Both true and false are successful
lowercase spellings. Decimal accepts an optional sign and leading zeros. Neither
parser trims input. A failed parse preserves the previous value.

For `port=90x0` beginning at offset 12, the value starts at 17 and InvalidDigit
points to byte 19 in scratch. MissingDigits and incomplete Boolean words point
to the field end. Overflow points to the first overflowing digit. InvalidRange
and Ok both set at to -1. Keep at separate from the integer result.

| Input | Decimal | Base 2–36 | Boolean |
|---|---|---|---|
| Managed STRING | Text.ParseInt | Text.ParseIntBase | Text.ParseBool |
| Terminated CHAR array | Integer | IntegerBase | Boolean |
| Exact byte array | IntegerBytes | IntegerBaseBytes | BooleanBytes |
| Live byte interval | IntegerField | IntegerBaseField | BooleanField |

For a UINT64 in a STRING use Text.ParseUInt or Text.ParseUIntBase. For
a byte field use Text.Unsigned.ParseField. The status names are shared.
Use Text.FromUInt for decimal output or Text.FromUIntBase for bases 2–36.
Check a dynamic base first. An invalid output base traps.

```oberon
(* IMPORT Text, P := Text.Parse. generation is UINT64, at is INTEGER. *)
IF Text.ParseUInt("18446744073709551615", generation, at) = P.Ok THEN
  ASSERT(Text.FromUIntBase(generation, 16) = "ffffffffffffffff")
END
```

Only CHAR inputs stop at zero. IntegerBytesPrefix retains its original behavior
for invalid counts, returning InvalidDigit at zero. Use Bytes.Prefix and the
field calls for a live prefix of reusable scratch.

## Reading a frame from scratch

The new range operations require this working tree. A Range contains only start and
count. Keep it with its source and validate the live prefix before reading. A range
does not keep data alive or protect it against buffer reuse.

```oberon
IF Bytes.Prefix(scratch, used, trial) THEN
  IF Binary.TakeU16BE(scratch, trial, size) = Binary.Ready THEN
    IF Bytes.Take(trial, size, body) = Bytes.Ready THEN
      (* body selects the payload. trial now describes all unread bytes. *)
    END
  END
END
```

Use distinct Range variables for trial and body. Match each module's Ready, NeedMore
and InvalidRange by name. NeedMore preserves the inputs to that call. Retry the
whole frame from the original live prefix after refill. InvalidRange indicates bad
coordinates. Bytes.Take checks arithmetic bounds only. Binary.TakeU16BE also
validates the supplied array extent.

Use `Bytes.Copy(src, start, count, dst, dstStart)` between distinct arrays.
For positions in the same array use `Bytes.Move(data, start, count, dstStart)`.
Both validate the full transfer before writing. Empty intervals at the end are
valid. Move preserves the original source bytes during transfer even for overlap.
Vacated bytes are left alone.

## Conventions

Check each operation's return contract before consuming its outputs. Exact
writes preserve storage and position on failure. IO.Memory can transfer a
short prefix and reports the actual count. Binary Read and Write calls use BOOLEAN,
while bounded reads and UTF-8 calls return named statuses. Diagnostic outputs
such as errorAt are meaningful on the failures documented for each call.

Callers own their arrays. Files and directory cursors track live acquisitions. Console streams are borrowed and may remember a terminal stop. Copies of resource handles share one lifetime. Text conversions
may allocate managed values. Both decoders validate and count before
building the result. Decode uses a four-byte window over indexed BYTES.
Balanced joins use logarithmic stack depth and can copy O(n log n) units
if concatenation copies both operands. Indexing cost depends on the runtime.
Use Text.UTF8.Validate alone when you only need a validity check.

`INTEGER` is 64-bit two's complement in Oberon-07z, so there is no `LONGINT`. Where an earlier
Oberon library needed `LONGINT` (32-bit unsigned values, the full integer range), these modules
use `INTEGER`. Binary uses `UINT64` for the full unsigned 64-bit range.

## Current limits

Use caller storage for bounded buffers. [Process.Children](docs/Platform.md#processchildren)
manages direct children on Linux. The caller must collect each one with Wait.
Process pools and job pipes belong in Workers.

[File operations](docs/IO.md#iofiles) include open-file size, positioning,
truncation, sync, entry removal and atomic rename. FinishReplace provides
atomic visibility. Use FinishDurable to request file and parent directory
sync. If the report says Published after a directory sync failure, the new
file is visible and persistence is uncertain. Never retry publication on
that signal. Directories.Remove accepts only an empty directory.

With compiler 1.2.0 and its default heap, a program that keeps thousands of
values joined from pieces, for example by `Bytes.Managed.Freeze`, slows down
as their number grows. On a Mac, 2,000 values of 60 bytes, each kept in a new
record, took 0.24 seconds, and 16,000 took 8.8 seconds. There are two ways
out: build with `--heap native`, or use compiler 1.3.1. The 16,000 values then
took 15 and 68 milliseconds.

## Running the tests

```sh
git clone https://github.com/frogfishio/oberon-stdlib.git
cd oberon-stdlib
gritpack sync
oberon run --member tests/text
oberon run --member tests/utf8
oberon run --member tests/math
oberon run --member tests/bits
oberon run --member tests/real
oberon run --member tests/random
oberon run --member tests/path
oberon run --member tests/ranges
oberon run --member tests/builder
oberon run --member tests/arena-mark
oberon run --member tests/buffered
oberon run --member tests/lines
oberon run --member tests/ip
oberon run --member tests/tcp
oberon run --member tests/udp
oberon run --member tests/relay
```

Exit status 0 means that every test of that program passed. A failure names the
line that failed. `tcp` and `udp` use the loopback address only.

The other tests need files that Captain makes or a small C or Rust helper.
Captain and Bosun, version 1.0.1 or later, run them on Linux:
[docs/Testing.md](https://github.com/frogfishio/oberon-stdlib/blob/main/docs/Testing.md)
says how.

## Licence

MIT. See [LICENSE](LICENSE).

## Time

Pass a Clock into code that measures elapsed time. Its default value reads
the system. The compiler provides Host directly.

```oberon
VAR clock: Time.Clock; start: Time.Instant; elapsed: Time.Duration;
BEGIN
  Time.Now(clock, start);
  (* Work to measure *)
  ASSERT(Time.Since(clock, start, elapsed));
  (* Time.InNanoseconds(elapsed) gives the exact count. *)
```

For deterministic tests call `Time.Simulate(clock, epoch)` with a Timestamp,
then `Time.Advance(clock, step)` with a Duration. Use `Time.Wall` for Unix
timestamps and `Time.Deadline` with monotonic instants for timeouts.

Convert the time left before a bounded host wait with `Time.WaitMillis(left)`.
It rounds up and caps at `Time.MaxWaitMillis`. Recompute after every wake.

## Random

Use a local generator for reproducible tests, simulations and shuffling.
Never use it for passwords, tokens, keys or other secrets.

```oberon
VAR rng: Random.State; face: INTEGER; deck: ARRAY 52 OF INTEGER; i: INTEGER;
BEGIN
  Random.Seed(rng, 42);
  IF Random.Below(rng, 6, face) THEN INC(face) END;
  FOR i := 0 TO 51 DO deck[i] := i END;
  Random.Shuffle(rng, deck)
```

Below uses an exclusive upper bound. A nonpositive bound leaves both
the generator and the output untouched. ShuffleBytes accepts a writable
byte array. Record Random.Version, the seed and the order of calls to replay.

## Math

Use checked arithmetic when an input can exceed a numeric limit.
A failed call returns FALSE and leaves the destination unchanged.

```oberon
VAR bytes, workers, pixels: INTEGER;
BEGIN
  IF Math.Multiply(count, itemSize, bytes) THEN Reserve(bytes) END;
  IF Math.Clamp(requested, 1, available, workers) THEN Start(workers) END;
  IF Math.Round(width, pixels) THEN Resize(pixels) END
```

Clamp includes both bounds and rejects a reversed interval. Round chooses
the nearest integer with ties away from zero. Use ClampReal for finite REAL
values and Floor, Ceil or Trunc for directed conversion.

Sqrt, Exp, Log, Sin, Cos, Tan, Atan2(y, x) and Pow(x, y) follow IEEE
arithmetic. They never trap, and invalid operands give NaN. Sqrt is
correctly rounded, Atan2 is within 2 ulp and the others within 1 ulp.
`heading := Math.Atan2(dy, dx); d := Math.Sqrt(dx * dx + dy * dy)`

## Bits

Treat an INTEGER as a 64-bit word, with bit 0 at the right. Check the
Boolean status before using a result. A failed call preserves the output.

```oberon
VAR flags, mask: INTEGER; enabled: BOOLEAN;
BEGIN
  flags := 0;
  ASSERT(Bits.Set(flags, 63));
  ASSERT(Bits.Test(flags, 63, enabled));
  ASSERT(Bits.Mask(8, 4, mask));
  ASSERT(Bits.PopCount(mask) = 4)
```

Set, Clear and Toggle update the word in place. ShiftRight fills with
zeros. RotateLeft and RotateRight wrap bits around the word. Counts for
shifts and rotations must be in 0 through 63. LeadingZeros and
TrailingZeros both return 64 for a zero word.

Import `U64 := Bits.U64` for native UINT64 values. Add, Subtract,
Multiply, Divide and Modulo are checked. WrapAdd, WrapSubtract,
WrapMultiply and MultiplyHigh are modular. ToWord and FromWord keep the
64 bits so Bits operations apply to unsigned words. Bits.U64 imports
the same portable SYSTEM subset as Binary.

## Net.IP

Import `IP := Net.IP` for numeric addresses, endpoints and CIDR networks.
The module does no DNS lookup or socket I/O.

```oberon
VAR peer: IP.Endpoint; host: IP.Address; local: IP.Prefix;
BEGIN
  IF IP.ParseEndpoint("[2001:db8::42]:443", peer)
     & IP.ParsePrefix("2001:db8::/32", local) THEN
    IP.EndpointAddress(peer, host);
    IF IP.Contains(local, host) THEN HandleLocal(peer) END
  END
```

Use IP.Parse and IP.Format for bare addresses. IP.FormatEndpoint brackets
IPv6 addresses. IP.ParsePrefix clears host bits, so a prefix read from
`192.0.2.42/24` formats as `192.0.2.0/24`. Invalid input leaves the
destination unchanged.

## Net.TCP

The Linux profile supplies nonblocking sockets through Host.Net and
Host.Events. Use Net.IP endpoints for both listening and connecting.
For example, let the OS choose a loopback port.

```oberon
VAR local: IP.Endpoint; listener: TCP.Listener; port, status: INTEGER;
BEGIN
  ASSERT(IP.ParseEndpoint("127.0.0.1:0", local));
  status := TCP.Listen(listener, local, 32);
  IF status = IO.Ok THEN
    status := TCP.Port(listener, port);
    (* Accept connections while the listener is live. *)
    status := TCP.CloseListener(listener)
  END
```

Connect returning IO.WouldBlock leaves a pending Stream. Wait for writable
readiness and call Finish. Close each acquired stream, including one whose
Finish fails. ReadSome and WriteSome report progress separately from status.
Advance by that count alone. ShutdownWrite lets the peer see EOF while the
local reader continues. See [TCP ownership and readiness](docs/Platform.md#nettcp).

## IO.Buffered

Call `B.Init(buffer, storage)` with a caller-owned byte array. Keep that
array paired with its buffer. Use B.Writable to obtain a Bytes.Range,
read into the span with TCP.ReadSome and call B.Commit with the received
count. In the other direction use B.Readable, TCP.WriteSome and B.Consume.
Full and empty return IO.WouldBlock. The tests run with the heap disabled.

## Net.UDP

Bind with an IP.Endpoint and use Port to
query an ephemeral port. SendTo submits a whole datagram, including an
empty one. ReceiveFrom returns the peer and copied count for IO.Ok and
IO.Truncated. A zero-byte message is valid. A short destination discards
the remaining bytes of that message.

To wait for messages on many sockets at once, UDP.Watch adds a socket to a
Host.Events set. See [UDP ownership and readiness](docs/Platform.md#netudp).

# Streams and files

[Module index](../README.md#modules) · [Exact signatures](Signatures.md)

## IO

Use named IO statuses for byte streams. Read the provider's separate reason before cleanup. The line scanners have their own status sets. The examples are call fragments using the alias given for each module. Declare the arguments and capture each result before using outputs.

Byte offsets start at zero. A `Bytes.Range` gives a start and a count. The caller owns all arrays and keeps transfer arrays separate from backing storage. A valid zero-byte exact transfer needs no provider call. A positive partial request can return `IO.Ok` with fewer bytes than requested. Use only those bytes. On a stop, ReadSome and WriteSome report zero. Exact operations can report a committed prefix even on failure. Never replay it. ReadExact reports `IO.End` at immediate EOF and `IO.Truncated` after a prefix.

Wait for readiness on `IO.WouldBlock`. Resolve a capacity problem before retrying `IO.NoSpace`. Inspect the provider or call budget on `IO.Busy`. Correct an `IO.InvalidRange` before proceeding. Treat `IO.Closed`, `IO.Failed`, `IO.NoProgress` and `IO.ProviderError` as stops. A broken provider may have changed external state even though its count was rejected.

## IO.Transfer

Import `T := IO.Transfer`. One `T.State` tracks a single array request. It stores coordinates only. Keep the same provider and array, with live contents intact, until completion or cancellation. The provider-specific ReadTransfer and WriteTransfer procedures drive one round automatically.

| Operation | Example | Contract |
|---|---|---|
| `IO.Transfer.Begin` | `T.Begin(t, T.Read, LEN(dst), part)` | Start over with a checked range. A bad direction or range resets the state and returns IO.InvalidRange. |
| `IO.Transfer.Limit` | `T.Limit(t, 8)` | Set the provider-call budget per later round. Nonpositive values return FALSE without change. |
| `IO.Transfer.Resume` | `T.Resume(t, T.Read, LEN(dst))` | Start a round. Wrong direction or size causes IO.InvalidRange at Finish without losing progress. |
| `IO.Transfer.Next` | `T.Next(t, start, count)` | TRUE offers the outstanding suffix for one provider call. On FALSE leave the loop and call Finish. |
| `IO.Transfer.Outcome` | `T.Outcome(T.Read, count, status, got)` | Check a positive offer. An impossible count or response yields IO.ProviderError and successful zero progress yields IO.NoProgress. |
| `IO.Transfer.Step` | `T.Step(t, status, got)` | Submit exactly one response per offer. Only validated progress advances the cursor. |
| `IO.Transfer.Finish` | `T.Finish(t, n)` | Return IO status and round bytes. Repetition reports zero new bytes. IO.Busy can indicate a spent budget or provider contention. |
| `IO.Transfer.Done` | `T.Done(t)` | Total confirmed bytes across rounds. |
| `IO.Transfer.Rest` | `T.Rest(t, part)` | Retrieve the outstanding range in the original array. |
| `IO.Transfer.Active` | `T.Active(t)` | TRUE if the request is incomplete and resumable. Check status before scheduling another round. |
| `IO.Transfer.Cancel` | `T.Cancel(t)` | TRUE cancels active work. Later rounds report IO.Closed and confirmed progress remains available. |

## IO.Relay

Import `R := IO.Relay` and `T := IO.Transfer`. Use one `R.State`, a caller-owned scratch array and caller-managed endpoints. Each start refuses active state with IO.Busy. Negative extents or counts and positive requests without scratch yield IO.InvalidRange. Zero-length exact work completes immediately.

| Operation | Example | Contract |
|---|---|---|
| `IO.Relay.Copy` | `R.Copy(r, LEN(buf))` | Pump until EOF, which completes successfully. Exhausting the signed byte counter stops with IO.InvalidRange. |
| `IO.Relay.CopyN` | `R.CopyN(r, LEN(buf), 500)` | Forward exactly 500 bytes without reading ahead. Early EOF gives IO.End before progress or IO.Truncated after progress. |
| `IO.Relay.Discard` | `R.Discard(r, LEN(buf), 16)` | Consume 16 bytes without writing. The same early EOF rule applies. |
| `IO.Relay.Resume` | `R.Resume(r, LEN(buf), 4)` | Begin a round of at most four calls. Wrong extent or nonpositive budget gives IO.InvalidRange at Finish. |
| `IO.Relay.Next` | `R.Next(r, direction, start, count)` | On TRUE use T.Read or T.Write on this scratch interval. Drain pending output before refilling. On FALSE finish the round. |
| `IO.Relay.Step` | `R.Step(r, status, got)` | Report one outcome per offer. Only validated writes or discarded reads increase Done. |
| `IO.Relay.Finish` | `R.Finish(r, n)` | Obtain IO status and new confirmed bytes. IO.Busy may also mean the budget ran out. |
| `IO.Relay.Active` | `R.Active(r)` | Check whether more work is possible after a pause. |
| `IO.Relay.Done` | `R.Done(r)` | Cumulative sink bytes or discarded bytes. |
| `IO.Relay.Rest` | `R.Rest(r, part)` | Identify unread-by-sink scratch bytes. Keep them intact even across rounds. |
| `IO.Relay.Cancel` | `R.Cancel(r)` | Stop active work with IO.Closed. FALSE means inactive. Pending scratch stays inspectable and endpoints remain yours. |

## IO.Buffered

Import `B := IO.Buffered`. Pair each `B.Buffer` with one fixed caller array. Recompute windows after mutation. A window ends at the physical boundary, so a wrapped interval may take two operations. Uninitialized buffers return IO.Closed for windows and partial I/O.

| Operation | Example | Contract |
|---|---|---|
| `IO.Buffered.Init` | `B.Init(b, storage)` | Reset the ring to empty. Existing bytes are no longer queued. |
| `IO.Buffered.Pending` | `B.Pending(b)` | Count all queued bytes. |
| `IO.Buffered.Available` | `B.Available(b)` | Count all free bytes. |
| `IO.Buffered.Readable` | `B.Readable(b, part)` | Get the first contiguous readable span. Empty returns IO.WouldBlock without changing part. |
| `IO.Buffered.Writable` | `B.Writable(b, part)` | Get the next contiguous free span. Full returns IO.WouldBlock without changing part. |
| `IO.Buffered.Consume` | `B.Consume(b, n)` | Retire the bytes the sink accepted. Negative or out-of-span counts fail without change. |
| `IO.Buffered.Commit` | `B.Commit(b, n)` | Publish only initialized bytes of the writable span. Invalid counts fail without change. |
| `IO.Buffered.ReadSome` | `B.ReadSome(b, storage, dst, 0, LEN(dst), n)` | Consume at most one span. Empty can resume after a write. |
| `IO.Buffered.WriteSome` | `B.WriteSome(b, storage, src, 0, LEN(src), n)` | Queue at most one span. Full can resume after a read. |
| `IO.Buffered.ReadExact` | `B.ReadExact(b, storage, dst, n)` | Fill dst across wrap. Keep the prefix if the ring empties. |
| `IO.Buffered.ReadExactRange` | `B.ReadExactRange(b, storage, dst, part, n)` | Read into the selected range only. |
| `IO.Buffered.WriteAll` | `B.WriteAll(b, storage, src, n)` | Queue the whole source or report the prefix before IO.WouldBlock. |
| `IO.Buffered.WriteAllRange` | `B.WriteAllRange(b, storage, src, part, n)` | Queue only the live source range. |
| `IO.Buffered.ReadTransfer` | `B.ReadTransfer(b, storage, dst, t, n)` | Resume a T.Read request. Drain only the remaining request and report round bytes. |
| `IO.Buffered.WriteTransfer` | `B.WriteTransfer(b, storage, src, t, n)` | Resume T.Write after capacity returns. Count new bytes only. |

## IO.Memory

Import `M := IO.Memory`. For repeated transfers use a Source or Sink with separate storage. A live extent exceeding storage causes IO.InvalidRange on partial I/O. The two legacy cursor calls return counts directly.

| Operation | Example | Contract |
|---|---|---|
| `IO.Memory.Read` | `M.Read(src, pos, dst)` | Copy up to the remaining bytes and advance pos. Invalid position gives −1 without change. |
| `IO.Memory.Write` | `M.Write(dst, pos, src, count)` | Copy as much of the prefix as fits and advance pos. Bad position or source count gives −1 without change. |
| `IO.Memory.InitSource` | `M.InitSource(s, live)` | Start reading the live prefix from zero. Negative length returns FALSE without change. |
| `IO.Memory.InitSink` | `M.InitSink(k, LEN(storage))` | Start writing from zero. Negative capacity returns FALSE without change. |
| `IO.Memory.Offset` | `M.Offset(s)` | Bytes consumed so far. |
| `IO.Memory.Used` | `M.Used(k)` | Bytes committed since initialization. |
| `IO.Memory.ReadSome` | `M.ReadSome(s, storage, dst, 0, LEN(dst), n)` | Read available bytes. Positive requests at exhaustion give IO.End. |
| `IO.Memory.WriteSome` | `M.WriteSome(k, storage, src, 0, LEN(src), n)` | Write what fits. The next positive request after filling gives IO.NoSpace. |
| `IO.Memory.ReadExact` | `M.ReadExact(s, storage, dst, n)` | Fill dst or report EOF and the committed prefix. |
| `IO.Memory.ReadExactRange` | `M.ReadExactRange(s, storage, dst, part, n)` | Fill the destination interval or report short input. |
| `IO.Memory.WriteAll` | `M.WriteAll(k, storage, src, n)` | Copy the full source or report IO.NoSpace and the committed prefix. |
| `IO.Memory.WriteAllRange` | `M.WriteAllRange(k, storage, src, part, n)` | Copy the selected source range only. |
| `IO.Memory.ReadTransfer` | `M.ReadTransfer(s, storage, dst, t, n)` | Drive one T.Read round and count new bytes. |
| `IO.Memory.WriteTransfer` | `M.WriteTransfer(k, storage, src, t, n)` | Drive one T.Write round and count new bytes. |

## IO.Console

Import `C := IO.Console`. Standard streams are borrowed. Terminal stops persist independently on each stream. Select C.Stdout or C.Stderr for byte output. Another selector returns IO.Failed. Text helpers can stop after partial output without reporting a count. Use byte operations when retries matter.

| Operation | Example | Contract |
|---|---|---|
| `IO.Console.ReadSome` | `C.ReadSome(dst, 0, LEN(dst), n)` | Read stdin bytes. IO.End means input finished. |
| `IO.Console.WriteSome` | `C.WriteSome(C.Stdout, src, 0, live, n)` | Send one prefix. Advance only by n. |
| `IO.Console.WriteAllRange` | `C.WriteAllRange(C.Stderr, src, part, n)` | Send the selected diagnostic bytes and report the accepted count on a stop. |
| `IO.Console.Print` | `C.Print("ready")` | Emit UTF-8 on stdout without a newline. |
| `IO.Console.PrintLine` | `C.PrintLine("ready")` | Emit UTF-8 followed by LF on stdout. Check for failure even on the final LF. |
| `IO.Console.ErrorLine` | `C.ErrorLine("read failed")` | Emit UTF-8 and LF on stderr. |

## IO.Fmt

Import `F := IO.Fmt`. Write ASCII into caller arrays without a terminator. Count-returning calls leave the destination unchanged on −1. Use separate input and output buffers.

| Operation | Example | Contract |
|---|---|---|
| `IO.Fmt.Decimal` | `F.Decimal(dst, -42)` | Write three bytes or return −1 for insufficient space. Twenty bytes cover every INTEGER. |
| `IO.Fmt.HexByte` | `F.HexByte(255, hi, lo)` | Write two lowercase hexadecimal ASCII bytes to distinct BYTE variables. |
| `IO.Fmt.HexPrefix` | `F.HexPrefix(0, 4, src, dst)` | Format four bytes with an eight-digit hex offset and LF in 22 bytes. Require an unsigned 32-bit offset and a live count within 0–16. Zero writes nothing. Invalid or short buffers give −1. |
| `IO.Fmt.HexRow` | `F.HexRow(0, src, dst)` | Use the whole array as the prefix. More than 16 source bytes fails. |

## IO.Files

Explicit record refusal gives `IO.Failed` with `Files.NoMemory` before any host open. BeginReplace reports Open and NotPublished.

Import `F := IO.Files`. Choose bounded whole-file calls for retained BYTES or STRING. Their Report records the primary stage and reason, closeReason, cleanupReason, publication and errorAt separately. Inspect Unknown publication before any retry. FinishReplace provides atomic visibility without guaranteeing durability after power loss. FinishDurable requests file and directory sync. See the [runnable example](Examples.md#publish-a-file-with-explicit-sync).

For a bounded file copy declare `r: F.CopyReport`. The source is read progressively, including through a final symlink. The destination entry is replaced atomically, including a destination symlink. Same-path and hard-link copies read the opened file and install a new entry. Other links keep their original contents. Cross-filesystem copies stage beside the destination. There is no metadata preservation, snapshot of concurrent changes, no-clobber option or durability guarantee.

The byte limit is inclusive. A single extra byte detects overflow and aborts publication. Negative limits fail before opening. Scratch is fixed at 4 KiB. The operation closes the source before publication and cancels on transfer or source-close failure. A suspension ends the operation. Inspect `r.source` and `r.destination` separately for stage, reason, close and cleanup failures. Only `r.destination.publication` describes installation. `r.bytes` counts bytes accepted by the temporary writer even if discarded.

After a successful stream open, close once on every path. A File copy shares one identity, cursor and terminal state. Read Reason before another operation overwrites it. Pass inactive handles to open operations. Attempting to reuse a live one reports failure with F.Busy and leaves it live. Valid zero-byte partial operations bypass handle and mode checks.

| Operation | Example | Contract |
|---|---|---|
| `IO.Files.Copy` | `F.Copy(source, target, 1048576, r)` | Replace target with at most 1 MiB of source bytes. Check both reports. |
| `IO.Files.ReadAll` | `F.ReadAll(path, 4096, data, report)` | Read and close before assigning BYTES. A negative limit or extra byte gives InvalidLimit or TooLarge. Failure preserves data. |
| `IO.Files.ReadText` | `F.ReadText(path, 4096, text, report)` | Limit encoded bytes and validate UTF-8. Failure preserves text. Decode failures carry a zero-based byte errorAt. |
| `IO.Files.WriteText` | `F.WriteText(path, text, report)` | UTF-8 encode and replace the entire file. No LF is added. |
| `IO.Files.Replace` | `F.Replace(path, data, report)` | Stage managed BYTES and publish after successful write and close. |
| `IO.Files.BeginReplace` | `F.BeginReplace(ticket, f, path, report)` | Acquire an exclusive adjacent stage and writer. On success complete the ticket exactly once. Cancel on any application or transfer failure. |
| `IO.Files.FinishReplace` | `F.FinishReplace(ticket, report)` | Consume the ticket, close the writer if needed and attempt installation. A failed host write or truncation prevents publication even after a successful retry. |
| `IO.Files.CancelReplace` | `F.CancelReplace(ticket, report)` | Abandon publication, retire the writer and attempt cleanup. Check close and cleanup independently. A stale ticket returns IO.Closed. |
| `IO.Files.OpenRead` | `F.OpenRead(f, path)` | Acquire a read-only file. On failure inspect Reason. |
| `IO.Files.Create` | `F.Create(f, path)` | Create an exclusive new file. An existing entry prevents creation. |
| `IO.Files.OpenTruncate` | `F.OpenTruncate(f, path)` | Open for destructive output. Existing contents are discarded immediately. |
| `IO.Files.OpenAppend` | `F.OpenAppend(f, path)` | Append on each write. The kernel chooses the position. |
| `IO.Files.ReadSome` | `F.ReadSome(f, dst, 0, LEN(dst), n)` | Request one chunk. A terminal host stop including EOF persists. |
| `IO.Files.WriteSome` | `F.WriteSome(f, src, 0, live, n)` | Write at most the live prefix. IO.NoSpace on an ordinary file can resume after freeing space. |
| `IO.Files.ReadExact` | `F.ReadExact(f, dst, n)` | Read a fixed-size record. IO.Truncated leaves the confirmed prefix available. |
| `IO.Files.ReadExactRange` | `F.ReadExactRange(f, dst, part, n)` | Fill only the selected interval. Invalid bounds give IO.InvalidRange. |
| `IO.Files.WriteAll` | `F.WriteAll(f, src, n)` | Send all bytes or report how many were accepted before stopping. |
| `IO.Files.WriteAllRange` | `F.WriteAllRange(f, src, part, n)` | Write the selected interval. Advance its start by n before retrying. |
| `IO.Files.ReadTransfer` | `F.ReadTransfer(f, dst, t, n)` | Run one T.Read round against this file. Report newly read bytes. |
| `IO.Files.WriteTransfer` | `F.WriteTransfer(f, src, t, n)` | Run one T.Write round, resuming at the unsent suffix. |
| `IO.Files.Position` | `F.Position(f, offset)` | TRUE gives the tracked byte offset. FALSE preserves offset for append, inactive or unknown position. Reason stays intact. A successful Seek sets it again. |
| `IO.Files.Size` | `F.Size(f, bytes)` | Size of the open regular file. A hint only: ReadAll still decides from transfers. bytes changes only on IO.Ok. |
| `IO.Files.Seek` | `F.Seek(f, offset)` | Absolute offset, past the end allowed. Clears a latched End and sets Position. Append handles give WrongMode. |
| `IO.Files.Truncate` | `F.Truncate(f, length)` | Cut or zero-extend a writer that is not an append handle. The offset does not move. On a staged writer, a host failure blocks both finish modes. The report preserves the first write or truncation error at stage `F.Write`. Local validation errors leave the stage unchanged. |
| `IO.Files.Sync` | `F.Sync(f)` | Flush a writer to stable storage. A failure leaves durability unknown. Never treat a retry as success. |
| `IO.Files.FinishDurable` | `F.FinishDurable(ticket, report)` | As FinishReplace, but sync the writer if it changed, close it, install and sync the directory. An unsynced closed writer or a failed Sync gives stage Durability and nothing is published. Durability with Published means visible but not proven durable: never retry. |
| `IO.Files.Remove` | `F.Remove(path, why)` | Remove one entry. A final link is removed itself. Directories give IsDirectory: never recursive. |
| `IO.Files.Rename` | `F.Rename(from, to, replace, why)` | One atomic rename. Without replace an existing destination gives Exists, or Unsupported where the filesystem cannot refuse atomically. CrossDevice means nothing moved: copying is up to the caller. |
| `IO.Files.Reason` | `F.Reason(f)` | Get the latest file-specific reason such as Missing or WrongMode. |
| `IO.Files.Close` | `F.Close(f)` | Retire the acquisition even on cleanup failure. Stale copies give IO.Closed. |

## IO.Directories

Explicit record refusal gives `IO.Failed` with `Directories.NoMemory`. A failed descent retains the current stack for Close.

Import `D := IO.Directories`. Use existing parents. Inspect the final entry without following a link. Capture the D reason separately from the IO status. A successful Open or Walk owns one cursor shared by all copies. Close even after EOF or early exit. Names are retained STRING values. Enumeration order is host-dependent.

| Operation | Example | Contract |
|---|---|---|
| `IO.Directories.Create` | `D.Create(path, why)` | Create one directory exclusively. Existing entries give IO.Failed with D.Exists. |
| `IO.Directories.Ensure` | `D.Ensure(path, why)` | Create or accept an existing directory. A final link gives D.LinkRefused. |
| `IO.Directories.Remove` | `D.Remove(path, why)` | Remove one empty directory with one host call. Never recursive: entries give D.NotEmpty. A final link gives D.LinkRefused and is not followed; a non-directory gives D.NotDirectory. Trailing separators and dot entries give D.InvalidPath. |
| `IO.Directories.Inspect` | `D.Inspect(path, info, why)` | On IO.Ok read kind and use size in bytes only when hasSize is true. Failure preserves info. |
| `IO.Directories.CheckExists` | `D.CheckExists(path, present, why)` | Missing gives IO.Ok and FALSE. Other failures preserve present. |
| `IO.Directories.Open` | `D.Open(c, path)` | List direct children only. A path that is itself a link fails with D.LinkRefused or D.NotDirectory: see below. Reopening an active cursor fails with D.Busy. |
| `IO.Directories.Walk` | `D.Walk(c, path, limits)` | Traverse depth first. A link as the root is refused, as by Open. Direct children have depth 1. Set maxDepth ≥ 1 and nonnegative maxEntries and maxPathBytes. Excess entries or relative UTF-8 path bytes stop traversal. |
| `IO.Directories.Next` | `D.Next(c, entry)` | TRUE publishes name, relative path, kind and depth. FALSE preserves entry. Check Status before closing. |
| `IO.Directories.SkipChildren` | `D.SkipChildren(c)` | Suppress descent just after Next yields a directory. Otherwise harmless. |
| `IO.Directories.Status` | `D.Status(c)` | Distinguish IO.End from IO.Failed or IO.Closed. |
| `IO.Directories.Reason` | `D.Reason(c)` | Get the detailed cause such as EntryLimit or PathLimit. |
| `IO.Directories.Close` | `D.Close(c)` | Release all remaining frames and report the first close error. Closing a stale copy returns IO.Closed. |

Open and Walk never follow a link in the last part of the path. The reason is `D.LinkRefused`, or `D.NotDirectory`
where the host cannot tell the two apart, as on a Mac. Links earlier in the path are followed. So pass the path of the
directory itself: `/proc/self/fd` and not `/dev/fd` on Linux, `/private/tmp` and not `/tmp` on a Mac. If you trust the
link and only know its name, add `/.` to it, as in `/tmp/.`. Then the link is no longer the last part. A slash alone gives `D.InvalidPath`.

## IO.Lines

Choose the budget by reader. IO.Memory.Lines and IO.Files.Lines reserve 4096 payload bytes and 512 read-ahead bytes per reader so an unterminated input cannot grow their scratch. The memory reader also retains the source. Each returned STRING owns a separate snapshot. At the first excess payload byte both adapters report TooLong once with ErrorAt 4096 and preserve the last string. Keep calling NextText to discard the remaining bytes through LF or EOF and read the next line. Resume the same file reader on WouldBlock.

For larger lines, declare `scratch: ARRAY 8192 OF BYTE` for an 8192-byte payload budget, or choose another size. Use IO.Lines.Next for bytes or [IO.Lines.Text.NextText](#iolinestext) for retained text. Keep the same scanner and scratch throughout the stream. Refill the input chunk only on NeedInput. Process the unread suffix after Ready or TooLong before reading again.

Import `L := IO.Lines`. Preserve scratch across refills and keep it disjoint from the input chunk. Supply the remaining range before refilling. A final chunk seals its suffix, so repeat final TRUE with the updated range. Line numbers start at one. LF and CRLF terminate lines, a lone CR is data and an unterminated last line is emitted at EOF.

| Operation | Example | Contract |
|---|---|---|
| `IO.Lines.Reset` | `L.Reset(scan)` | Initialize before the first call or abandon a stream and restart numbering. |
| `IO.Lines.Next` | `L.Next(scan, chunk, pending, final, scratch, line)` | On Ready use line.part in scratch before the next scan. TooLong emits an empty part once. Subsequent calls discard through LF or EOF. Only these outcomes replace line. NeedInput requests refill. End finishes. Check InvalidRange, InvalidState and NumberOverflow before continuing. |

## IO.Lines.Text

Import `LT := IO.Lines.Text` together with L. Use the byte scanner's refill and final-chunk rules.

| Operation | Example | Contract |
|---|---|---|
| `IO.Lines.Text.NextText` | `LT.NextText(scan, chunk, pending, final, scratch, line, text, at)` | Only L.Ready assigns retained text. LT.InvalidUTF8 consumes the line and gives its zero-based byte offset. L.TooLong gives scratch capacity. Otherwise at is −1. |

## IO.Memory.Lines

Import `ML := IO.Memory.Lines`. The Reader retains managed BYTES and owns its scratch. Each line allows 4096 payload bytes. Compare statuses with ML constants.

| Operation | Example | Contract |
|---|---|---|
| `IO.Memory.Lines.Init` | `ML.Init(r, data)` | Restart with this document and release the previous source. |
| `IO.Memory.Lines.NextText` | `ML.NextText(r, text)` | TRUE assigns retained text. FALSE preserves text. Continue after TooLong or InvalidUTF8 to recover subsequent lines. |
| `IO.Memory.Lines.Status` | `ML.Status(r)` | Distinguish recoverable line errors from End, NumberOverflow and Inactive. |
| `IO.Memory.Lines.Number` | `ML.Number(r)` | Most recent reported line number, zero before the first. |
| `IO.Memory.Lines.ErrorAt` | `ML.ErrorAt(r)` | Byte offset in the current bad line, 4096 for TooLong or −1 without a diagnostic. |
| `IO.Memory.Lines.Clear` | `ML.Clear(r)` | Drop the document reference and return to Inactive. Previously returned strings survive. |

## IO.Files.Lines

If either record allocation fails, Open returns `IO.Failed` and FileReason returns `Files.NoMemory`.

Import `FL := IO.Files.Lines`. One successful acquisition owns a file, scanner and read-ahead shared by all copies. The payload limit is 4096 bytes per line. Inspect FL diagnostics before closing.

| Operation | Example | Contract |
|---|---|---|
| `IO.Files.Lines.Open` | `FL.Open(r, path)` | IO.Ok acquires the reader. On failure inspect FileReason. A live reader remains open on a busy refusal. |
| `IO.Files.Lines.NextText` | `FL.NextText(r, text)` | TRUE returns retained text. FALSE preserves text. Retry after WouldBlock when ready. Continue after TooLong or InvalidUTF8. A failed read never publishes an incomplete final line. |
| `IO.Files.Lines.Status` | `FL.Status(r)` | Check FL.End, FL.ReadError, FL.NumberOverflow or the recoverable statuses. A closed reader gives FL.Inactive. |
| `IO.Files.Lines.Number` | `FL.Number(r)` | Most recent reported line number, zero before a line or after close. |
| `IO.Files.Lines.ErrorAt` | `FL.ErrorAt(r)` | Line-relative byte diagnostic, 4096 for TooLong or −1 when absent. |
| `IO.Files.Lines.ReadStatus` | `FL.ReadStatus(r)` | Get the underlying IO transfer outcome, including IO.End or a failed read. |
| `IO.Files.Lines.FileReason` | `FL.FileReason(r)` | Get file-specific detail for open, read or close failures. |
| `IO.Files.Lines.Close` | `FL.Close(r)` | Retire once on all exit paths. Stale readers return IO.Closed. Returned strings remain usable. |


# Public signatures

[Module guide](../README.md#modules)

Import the module shown in each heading. Use its name or import alias before each call. Types declared in the same module appear unqualified in signatures. VAR marks a writable argument. Record descriptions list public fields only. Compare statuses by exported name.

## Arena

[Examples and contracts](Core.md#arena) · [All modules](../README.md#modules)

- `Block` — `opaque record`
- `Handle` — `opaque record`
- `Marker` — `opaque record`

Constants include `Busy`, `Closed`, `Full`, `IdentityExhausted`, `InvalidBlock`, `InvalidCapacity`, `InvalidMark`, `InvalidRange`, `MaxBytes`, `MaxMarks`, `MaxOpen`, `NoMemory`, `NoSlots`, `Ok`, `TooDeep`.

```oberon
Arena.Alloc(VAR h: Handle; count: INTEGER; VAR b: Block): INTEGER
Arena.Available(h: Handle): INTEGER
Arena.Capacity(h: Handle): INTEGER
Arena.Copy(VAR h: Handle; src: Block; offset, count: INTEGER; dst: Block; dstOffset: INTEGER): INTEGER
Arena.CopyOut(h: Handle; b: Block; offset, count: INTEGER; VAR dst: ARRAY OF BYTE; dstStart: INTEGER): INTEGER
Arena.Fill(VAR h: Handle; b: Block; offset, count: INTEGER; value: BYTE): INTEGER
Arena.Keep(VAR h: Handle; src: ARRAY OF BYTE; start, count: INTEGER; VAR b: Block): INTEGER
Arena.Length(h: Handle; b: Block): INTEGER
Arena.Mark(VAR h: Handle; VAR m: Marker): INTEGER
Arena.Open(VAR h: Handle; capacity: INTEGER): INTEGER
Arena.OpenBounded(VAR h: Handle; capacity: INTEGER): INTEGER
Arena.Release(VAR h: Handle): INTEGER
Arena.Reset(VAR h: Handle): INTEGER
Arena.Rewind(VAR h: Handle; m: Marker): INTEGER
Arena.Used(h: Handle): INTEGER
Arena.Write(VAR h: Handle; b: Block; offset: INTEGER; src: ARRAY OF BYTE; start, count: INTEGER): INTEGER
```

## Binary

[Examples and contracts](Core.md#binary) · [All modules](../README.md#modules)

Constants include `InvalidRange`, `NeedMore`, `NonCanonical`, `Overflow`, `Ready`.

```oberon
Binary.ReadI16BE(src: ARRAY OF BYTE; VAR pos: INTEGER; VAR value: INTEGER): BOOLEAN
Binary.ReadI16LE(src: ARRAY OF BYTE; VAR pos: INTEGER; VAR value: INTEGER): BOOLEAN
Binary.ReadI32BE(src: ARRAY OF BYTE; VAR pos: INTEGER; VAR value: INTEGER): BOOLEAN
Binary.ReadI32LE(src: ARRAY OF BYTE; VAR pos: INTEGER; VAR value: INTEGER): BOOLEAN
Binary.ReadI64BE(src: ARRAY OF BYTE; VAR pos: INTEGER; VAR value: INTEGER): BOOLEAN
Binary.ReadI64LE(src: ARRAY OF BYTE; VAR pos: INTEGER; VAR value: INTEGER): BOOLEAN
Binary.ReadI8(src: ARRAY OF BYTE; VAR pos: INTEGER; VAR value: INTEGER): BOOLEAN
Binary.ReadU16BE(src: ARRAY OF BYTE; VAR pos: INTEGER; VAR value: INTEGER): BOOLEAN
Binary.ReadU16LE(src: ARRAY OF BYTE; VAR pos: INTEGER; VAR value: INTEGER): BOOLEAN
Binary.ReadU32BE(src: ARRAY OF BYTE; VAR pos: INTEGER; VAR value: INTEGER): BOOLEAN
Binary.ReadU32LE(src: ARRAY OF BYTE; VAR pos: INTEGER; VAR value: INTEGER): BOOLEAN
Binary.ReadU64BE(src: ARRAY OF BYTE; VAR pos: INTEGER; VAR value: UINT64): BOOLEAN
Binary.ReadU64LE(src: ARRAY OF BYTE; VAR pos: INTEGER; VAR value: UINT64): BOOLEAN
Binary.ReadU8(src: ARRAY OF BYTE; VAR pos: INTEGER; VAR value: INTEGER): BOOLEAN
Binary.TakeI16BE(src: ARRAY OF BYTE; VAR remaining: Bytes.Range; VAR value: INTEGER): INTEGER
Binary.TakeI16LE(src: ARRAY OF BYTE; VAR remaining: Bytes.Range; VAR value: INTEGER): INTEGER
Binary.TakeI32BE(src: ARRAY OF BYTE; VAR remaining: Bytes.Range; VAR value: INTEGER): INTEGER
Binary.TakeI32LE(src: ARRAY OF BYTE; VAR remaining: Bytes.Range; VAR value: INTEGER): INTEGER
Binary.TakeI64BE(src: ARRAY OF BYTE; VAR remaining: Bytes.Range; VAR value: INTEGER): INTEGER
Binary.TakeI64LE(src: ARRAY OF BYTE; VAR remaining: Bytes.Range; VAR value: INTEGER): INTEGER
Binary.TakeI8(src: ARRAY OF BYTE; VAR remaining: Bytes.Range; VAR value: INTEGER): INTEGER
Binary.TakeU16BE(src: ARRAY OF BYTE; VAR remaining: Bytes.Range; VAR value: INTEGER): INTEGER
Binary.TakeU16LE(src: ARRAY OF BYTE; VAR remaining: Bytes.Range; VAR value: INTEGER): INTEGER
Binary.TakeU32BE(src: ARRAY OF BYTE; VAR remaining: Bytes.Range; VAR value: INTEGER): INTEGER
Binary.TakeU32LE(src: ARRAY OF BYTE; VAR remaining: Bytes.Range; VAR value: INTEGER): INTEGER
Binary.TakeU64BE(src: ARRAY OF BYTE; VAR remaining: Bytes.Range; VAR value: UINT64): INTEGER
Binary.TakeU64LE(src: ARRAY OF BYTE; VAR remaining: Bytes.Range; VAR value: UINT64): INTEGER
Binary.TakeU8(src: ARRAY OF BYTE; VAR remaining: Bytes.Range; VAR value: INTEGER): INTEGER
Binary.TakeVarI64(src: ARRAY OF BYTE; VAR remaining: Bytes.Range; VAR value: INTEGER): INTEGER
Binary.TakeVarU64(src: ARRAY OF BYTE; VAR remaining: Bytes.Range; VAR value: UINT64): INTEGER
Binary.VarI64Size(value: INTEGER): INTEGER
Binary.VarU64Size(value: UINT64): INTEGER
Binary.WriteI16BE(VAR dst: ARRAY OF BYTE; VAR pos: INTEGER; value: INTEGER): BOOLEAN
Binary.WriteI16LE(VAR dst: ARRAY OF BYTE; VAR pos: INTEGER; value: INTEGER): BOOLEAN
Binary.WriteI32BE(VAR dst: ARRAY OF BYTE; VAR pos: INTEGER; value: INTEGER): BOOLEAN
Binary.WriteI32LE(VAR dst: ARRAY OF BYTE; VAR pos: INTEGER; value: INTEGER): BOOLEAN
Binary.WriteI64BE(VAR dst: ARRAY OF BYTE; VAR pos: INTEGER; value: INTEGER): BOOLEAN
Binary.WriteI64LE(VAR dst: ARRAY OF BYTE; VAR pos: INTEGER; value: INTEGER): BOOLEAN
Binary.WriteI8(VAR dst: ARRAY OF BYTE; VAR pos: INTEGER; value: INTEGER): BOOLEAN
Binary.WriteU16BE(VAR dst: ARRAY OF BYTE; VAR pos: INTEGER; value: INTEGER): BOOLEAN
Binary.WriteU16LE(VAR dst: ARRAY OF BYTE; VAR pos: INTEGER; value: INTEGER): BOOLEAN
Binary.WriteU32BE(VAR dst: ARRAY OF BYTE; VAR pos: INTEGER; value: INTEGER): BOOLEAN
Binary.WriteU32LE(VAR dst: ARRAY OF BYTE; VAR pos: INTEGER; value: INTEGER): BOOLEAN
Binary.WriteU64BE(VAR dst: ARRAY OF BYTE; VAR pos: INTEGER; value: UINT64): BOOLEAN
Binary.WriteU64LE(VAR dst: ARRAY OF BYTE; VAR pos: INTEGER; value: UINT64): BOOLEAN
Binary.WriteU8(VAR dst: ARRAY OF BYTE; VAR pos: INTEGER; value: INTEGER): BOOLEAN
Binary.WriteVarI64(VAR dst: ARRAY OF BYTE; VAR pos: INTEGER; value: INTEGER): BOOLEAN
Binary.WriteVarU64(VAR dst: ARRAY OF BYTE; VAR pos: INTEGER; value: UINT64): BOOLEAN
```

## Bits

[Examples and contracts](Core.md#bits) · [All modules](../README.md#modules)

Constants include `Width`.

```oberon
Bits.Clear(VAR word: INTEGER; index: INTEGER): BOOLEAN
Bits.LeadingZeros(word: INTEGER): INTEGER
Bits.Mask(start, count: INTEGER; VAR result: INTEGER): BOOLEAN
Bits.PopCount(word: INTEGER): INTEGER
Bits.RotateLeft(word, count: INTEGER; VAR result: INTEGER): BOOLEAN
Bits.RotateRight(word, count: INTEGER; VAR result: INTEGER): BOOLEAN
Bits.Set(VAR word: INTEGER; index: INTEGER): BOOLEAN
Bits.ShiftLeft(word, count: INTEGER; VAR result: INTEGER): BOOLEAN
Bits.ShiftRight(word, count: INTEGER; VAR result: INTEGER): BOOLEAN
Bits.Test(word, index: INTEGER; VAR present: BOOLEAN): BOOLEAN
Bits.Toggle(VAR word: INTEGER; index: INTEGER): BOOLEAN
Bits.TrailingZeros(word: INTEGER): INTEGER
```

## Bits.U64

[Examples and contracts](Core.md#bitsu64) · [All modules](../README.md#modules)

Constants include `Max`.

```oberon
Bits.U64.Add(a, b: UINT64; VAR result: UINT64): BOOLEAN
Bits.U64.Divide(a, b: UINT64; VAR result: UINT64): BOOLEAN
Bits.U64.FromInteger(x: INTEGER; VAR value: UINT64): BOOLEAN
Bits.U64.FromWord(word: INTEGER): UINT64
Bits.U64.Modulo(a, b: UINT64; VAR result: UINT64): BOOLEAN
Bits.U64.Multiply(a, b: UINT64; VAR result: UINT64): BOOLEAN
Bits.U64.MultiplyHigh(a, b: UINT64): UINT64
Bits.U64.Subtract(a, b: UINT64; VAR result: UINT64): BOOLEAN
Bits.U64.ToInteger(value: UINT64; VAR x: INTEGER): BOOLEAN
Bits.U64.ToWord(value: UINT64): INTEGER
Bits.U64.WrapAdd(a, b: UINT64): UINT64
Bits.U64.WrapMultiply(a, b: UINT64): UINT64
Bits.U64.WrapSubtract(a, b: UINT64): UINT64
```

## Buf

[Examples and contracts](Core.md#buf) · [All modules](../README.md#modules)

```oberon
Buf.Append(VAR dst: ARRAY OF BYTE; VAR used: INTEGER; src: ARRAY OF BYTE): BOOLEAN
Buf.AppendByte(VAR dst: ARRAY OF BYTE; VAR used: INTEGER; value: BYTE): BOOLEAN
Buf.AppendPair(VAR dst: ARRAY OF BYTE; VAR used: INTEGER; first, second: ARRAY OF BYTE): BOOLEAN
Buf.AppendParts(VAR dst: ARRAY OF BYTE; VAR used: INTEGER; first: ARRAY OF BYTE; a: Bytes.Range; second: ARRAY OF BYTE; b: Bytes.Range): BOOLEAN
Buf.AppendRange(VAR dst: ARRAY OF BYTE; VAR used: INTEGER; src: ARRAY OF BYTE; part: Bytes.Range): BOOLEAN
Buf.Available(data: ARRAY OF BYTE; used: INTEGER): INTEGER
Buf.CopyOut(src: ARRAY OF BYTE; used: INTEGER; VAR dst: ARRAY OF BYTE): INTEGER
Buf.Truncate(VAR dst: ARRAY OF BYTE; VAR used: INTEGER; length: INTEGER): BOOLEAN
```

## Bytes

[Examples and contracts](Core.md#bytes) · [All modules](../README.md#modules)

- `Range` — `start, count: INTEGER`

Constants include `Found`, `InvalidRange`, `Missing`, `NeedMore`, `Ready`.

```oberon
Bytes.Compare(a, b: ARRAY OF BYTE): INTEGER
Bytes.CompareRange(a: ARRAY OF BYTE; left: Range; b: ARRAY OF BYTE; right: Range; VAR order: INTEGER): BOOLEAN
Bytes.Contains(src, needle: ARRAY OF BYTE): BOOLEAN
Bytes.Copy(src: ARRAY OF BYTE; start, count: INTEGER; VAR dst: ARRAY OF BYTE; dstStart: INTEGER): BOOLEAN
Bytes.CutByte(src: ARRAY OF BYTE; part: Range; delimiter: BYTE; VAR left, right: Range): INTEGER
Bytes.EndsWith(src, suffix: ARRAY OF BYTE): BOOLEAN
Bytes.Equal(a, b: ARRAY OF BYTE): BOOLEAN
Bytes.EqualRange(a: ARRAY OF BYTE; left: Range; b: ARRAY OF BYTE; right: Range; VAR same: BOOLEAN): BOOLEAN
Bytes.Find(src, needle: ARRAY OF BYTE): INTEGER
Bytes.FindByte(src: ARRAY OF BYTE; value: BYTE): INTEGER
Bytes.FindByteRange(src: ARRAY OF BYTE; part: Range; value: BYTE; VAR index: INTEGER): BOOLEAN
Bytes.FindRange(src: ARRAY OF BYTE; part: Range; needle: ARRAY OF BYTE; pattern: Range; VAR index: INTEGER): BOOLEAN
Bytes.Move(VAR data: ARRAY OF BYTE; start, count, dstStart: INTEGER): BOOLEAN
Bytes.Prefix(src: ARRAY OF BYTE; used: INTEGER; VAR part: Range): BOOLEAN
Bytes.StartsWith(src, prefix: ARRAY OF BYTE): BOOLEAN
Bytes.Take(VAR remaining: Range; count: INTEGER; VAR taken: Range): INTEGER
Bytes.ValidRange(size, start, count: INTEGER): BOOLEAN
```

## Bytes.Builder

[Examples and contracts](Core.md#bytesbuilder) · [All modules](../README.md#modules)

- `Builder` — `opaque record`

```oberon
Bytes.Builder.ByteAt(b: Builder; at: INTEGER): INTEGER
Bytes.Builder.Finish(VAR b: Builder; VAR data: BYTES): BOOLEAN
Bytes.Builder.Limit(VAR b: Builder; bytes: INTEGER)
Bytes.Builder.Put(VAR b: Builder; value: BYTE)
Bytes.Builder.PutArray(VAR b: Builder; data: ARRAY OF BYTE; start, count: INTEGER)
Bytes.Builder.PutBytes(VAR b: Builder; data: BYTES)
Bytes.Builder.PutChar(VAR b: Builder; c: CHAR)
Bytes.Builder.PutHex(VAR b: Builder; value, count: INTEGER)
Bytes.Builder.PutInt(VAR b: Builder; value: INTEGER)
Bytes.Builder.PutPart(VAR b: Builder; data: BYTES; start, count: INTEGER)
Bytes.Builder.PutText(VAR b: Builder; s: STRING)
Bytes.Builder.Reset(VAR b: Builder)
Bytes.Builder.Size(b: Builder): INTEGER
```

## Bytes.Managed

[Examples and contracts](Core.md#bytesmanaged) · [All modules](../README.md#modules)

Constants include `InvalidRange`, `Ok`, `TooLarge`.

```oberon
Bytes.Managed.CopyFrom(src: BYTES; part: Bytes.Range; VAR dst: ARRAY OF BYTE; dstStart: INTEGER): BOOLEAN
Bytes.Managed.Freeze(src: ARRAY OF BYTE; used: INTEGER; VAR value: BYTES): INTEGER
Bytes.Managed.FreezeRange(src: ARRAY OF BYTE; used: INTEGER; part: Bytes.Range; VAR value: BYTES): INTEGER
```

## IO

[Examples and contracts](IO.md) · [All modules](../README.md#modules)

Constants include `Busy`, `Closed`, `End`, `Failed`, `InvalidRange`, `NoProgress`, `NoSpace`, `Ok`, `ProviderError`, `Truncated`, `WouldBlock`.

## IO.Buffered

[Examples and contracts](IO.md#iobuffered) · [All modules](../README.md#modules)

- `Buffer` — `opaque record`

```oberon
IO.Buffered.Available(b: Buffer): INTEGER
IO.Buffered.Commit(VAR b: Buffer; count: INTEGER): BOOLEAN
IO.Buffered.Consume(VAR b: Buffer; count: INTEGER): BOOLEAN
IO.Buffered.Init(VAR b: Buffer; storage: ARRAY OF BYTE)
IO.Buffered.Pending(b: Buffer): INTEGER
IO.Buffered.ReadExact(VAR b: Buffer; storage: ARRAY OF BYTE; VAR dst: ARRAY OF BYTE; VAR n: INTEGER): INTEGER
IO.Buffered.ReadExactRange(VAR b: Buffer; storage: ARRAY OF BYTE; VAR dst: ARRAY OF BYTE; part: Bytes.Range; VAR n: INTEGER): INTEGER
IO.Buffered.ReadSome(VAR b: Buffer; storage: ARRAY OF BYTE; VAR dst: ARRAY OF BYTE; start, count: INTEGER; VAR n: INTEGER): INTEGER
IO.Buffered.ReadTransfer(VAR b: Buffer; storage: ARRAY OF BYTE; VAR dst: ARRAY OF BYTE; VAR t: IO.Transfer.State; VAR n: INTEGER): INTEGER
IO.Buffered.Readable(b: Buffer; VAR part: Bytes.Range): INTEGER
IO.Buffered.Writable(b: Buffer; VAR part: Bytes.Range): INTEGER
IO.Buffered.WriteAll(VAR b: Buffer; VAR storage: ARRAY OF BYTE; src: ARRAY OF BYTE; VAR n: INTEGER): INTEGER
IO.Buffered.WriteAllRange(VAR b: Buffer; VAR storage: ARRAY OF BYTE; src: ARRAY OF BYTE; part: Bytes.Range; VAR n: INTEGER): INTEGER
IO.Buffered.WriteSome(VAR b: Buffer; VAR storage: ARRAY OF BYTE; src: ARRAY OF BYTE; start, count: INTEGER; VAR n: INTEGER): INTEGER
IO.Buffered.WriteTransfer(VAR b: Buffer; VAR storage: ARRAY OF BYTE; src: ARRAY OF BYTE; VAR t: IO.Transfer.State; VAR n: INTEGER): INTEGER
```

## IO.Console

[Examples and contracts](IO.md#ioconsole) · [All modules](../README.md#modules)

Constants include `Stderr`, `Stdout`.

```oberon
IO.Console.ErrorLine(value: STRING): INTEGER
IO.Console.Print(value: STRING): INTEGER
IO.Console.PrintLine(value: STRING): INTEGER
IO.Console.ReadSome(VAR dst: ARRAY OF BYTE; start, count: INTEGER; VAR n: INTEGER): INTEGER
IO.Console.WriteAllRange(output: INTEGER; src: ARRAY OF BYTE; part: Bytes.Range; VAR sent: INTEGER): INTEGER
IO.Console.WriteSome(output: INTEGER; src: ARRAY OF BYTE; start, count: INTEGER; VAR n: INTEGER): INTEGER
```

## IO.Directories

[Examples and contracts](IO.md#iodirectories) · [All modules](../README.md#modules)

- `Cursor` — `opaque record`
- `Entry` — `name, relative: STRING; kind, depth: INTEGER`
- `Info` — `kind: INTEGER; hasSize: BOOLEAN; size: INTEGER`
- `Limits` — `maxDepth, maxEntries, maxPathBytes: INTEGER`

Constants include `Busy`, `Denied`, `Directory`, `EntryLimit`, `Exists`, `HostError`, `Inactive`, `InvalidLimit`, `InvalidPath`, `Link`, `LinkRefused`, `Missing`, `NoMemory`, `None`, `NotDirectory`, `NotEmpty`, `Other`, `PathLimit`, `Regular`, `TooLarge`, `UnrepresentableName`, `Unsupported`.

```oberon
IO.Directories.CheckExists(path: STRING; VAR present: BOOLEAN; VAR why: INTEGER): INTEGER
IO.Directories.Close(VAR c: Cursor): INTEGER
IO.Directories.Create(path: STRING; VAR why: INTEGER): INTEGER
IO.Directories.Ensure(path: STRING; VAR why: INTEGER): INTEGER
IO.Directories.Inspect(path: STRING; VAR info: Info; VAR why: INTEGER): INTEGER
IO.Directories.Next(VAR c: Cursor; VAR entry: Entry): BOOLEAN
IO.Directories.Open(VAR c: Cursor; root: STRING): INTEGER
IO.Directories.Reason(VAR c: Cursor): INTEGER
IO.Directories.Remove(path: STRING; VAR why: INTEGER): INTEGER
IO.Directories.SkipChildren(VAR c: Cursor)
IO.Directories.Status(VAR c: Cursor): INTEGER
IO.Directories.Walk(VAR c: Cursor; root: STRING; limits: Limits): INTEGER
```

## IO.Files

[Examples and contracts](IO.md#iofiles) · [All modules](../README.md#modules)

- `CopyReport` — `source, destination: Report; bytes: INTEGER`
- `File` — `opaque record`
- `Replacement` — `opaque record`
- `Report` — `stage, reason, closeReason, cleanupReason, publication, errorAt: INTEGER`

Constants include `Busy`, `Cleanup`, `Closing`, `CrossDevice`, `Decode`, `Denied`, `Durability`, `Exists`, `Inactive`, `InvalidLimit`, `InvalidPath`, `InvalidUTF8`, `IsDirectory`, `Missing`, `NoMemory`, `None`, `NotApplicable`, `NotPublished`, `Open`, `Other`, `Publish`, `Published`, `Read`, `StorageFull`, `TooLarge`, `Unknown`, `Unsupported`, `Validate`, `Write`, `WrongMode`.

```oberon
IO.Files.BeginReplace(VAR r: Replacement; VAR f: File; path: STRING; VAR report: Report): INTEGER
IO.Files.CancelReplace(VAR r: Replacement; VAR report: Report): INTEGER
IO.Files.Close(VAR f: File): INTEGER
IO.Files.Copy(source, destination: STRING; maxBytes: INTEGER; VAR report: CopyReport): INTEGER
IO.Files.Create(VAR f: File; path: STRING): INTEGER
IO.Files.FinishDurable(VAR r: Replacement; VAR report: Report): INTEGER
IO.Files.FinishReplace(VAR r: Replacement; VAR report: Report): INTEGER
IO.Files.OpenAppend(VAR f: File; path: STRING): INTEGER
IO.Files.OpenRead(VAR f: File; path: STRING): INTEGER
IO.Files.OpenTruncate(VAR f: File; path: STRING): INTEGER
IO.Files.Position(VAR f: File; VAR offset: INTEGER): BOOLEAN
IO.Files.ReadAll(path: STRING; maxBytes: INTEGER; VAR value: BYTES; VAR report: Report): INTEGER
IO.Files.ReadExact(VAR f: File; VAR dst: ARRAY OF BYTE; VAR n: INTEGER): INTEGER
IO.Files.ReadExactRange(VAR f: File; VAR dst: ARRAY OF BYTE; part: Bytes.Range; VAR n: INTEGER): INTEGER
IO.Files.ReadSome(VAR f: File; VAR dst: ARRAY OF BYTE; start, count: INTEGER; VAR n: INTEGER): INTEGER
IO.Files.ReadText(path: STRING; maxBytes: INTEGER; VAR value: STRING; VAR report: Report): INTEGER
IO.Files.ReadTransfer(VAR f: File; VAR dst: ARRAY OF BYTE; VAR t: IO.Transfer.State; VAR n: INTEGER): INTEGER
IO.Files.Reason(VAR f: File): INTEGER
IO.Files.Remove(path: STRING; VAR why: INTEGER): INTEGER
IO.Files.Rename(from, to: STRING; replace: BOOLEAN; VAR why: INTEGER): INTEGER
IO.Files.Replace(path: STRING; value: BYTES; VAR report: Report): INTEGER
IO.Files.Seek(VAR f: File; offset: INTEGER): INTEGER
IO.Files.Size(VAR f: File; VAR bytes: INTEGER): INTEGER
IO.Files.Sync(VAR f: File): INTEGER
IO.Files.Truncate(VAR f: File; length: INTEGER): INTEGER
IO.Files.WriteAll(VAR f: File; src: ARRAY OF BYTE; VAR n: INTEGER): INTEGER
IO.Files.WriteAllRange(VAR f: File; src: ARRAY OF BYTE; part: Bytes.Range; VAR sent: INTEGER): INTEGER
IO.Files.WriteSome(VAR f: File; src: ARRAY OF BYTE; start, count: INTEGER; VAR n: INTEGER): INTEGER
IO.Files.WriteText(path, value: STRING; VAR report: Report): INTEGER
IO.Files.WriteTransfer(VAR f: File; src: ARRAY OF BYTE; VAR t: IO.Transfer.State; VAR n: INTEGER): INTEGER
```

## IO.Files.Lines

[Examples and contracts](IO.md#iofileslines) · [All modules](../README.md#modules)

- `Reader` — `opaque record`

Constants include `End`, `Inactive`, `InvalidUTF8`, `MaxLineBytes`, `NumberOverflow`, `ReadError`, `Ready`, `Start`, `TooLong`, `WouldBlock`.

```oberon
IO.Files.Lines.Close(VAR r: Reader): INTEGER
IO.Files.Lines.ErrorAt(VAR r: Reader): INTEGER
IO.Files.Lines.FileReason(VAR r: Reader): INTEGER
IO.Files.Lines.NextText(VAR r: Reader; VAR value: STRING): BOOLEAN
IO.Files.Lines.Number(VAR r: Reader): INTEGER
IO.Files.Lines.Open(VAR r: Reader; path: STRING): INTEGER
IO.Files.Lines.ReadStatus(VAR r: Reader): INTEGER
IO.Files.Lines.Status(VAR r: Reader): INTEGER
```

## IO.Fmt

[Examples and contracts](IO.md#iofmt) · [All modules](../README.md#modules)

```oberon
IO.Fmt.Decimal(VAR dst: ARRAY OF BYTE; value: INTEGER): INTEGER
IO.Fmt.HexByte(value: BYTE; VAR high: BYTE; VAR low: BYTE)
IO.Fmt.HexPrefix(offset: INTEGER; count: INTEGER; src: ARRAY OF BYTE; VAR dst: ARRAY OF BYTE): INTEGER
IO.Fmt.HexRow(offset: INTEGER; src: ARRAY OF BYTE; VAR dst: ARRAY OF BYTE): INTEGER
```

## IO.Lines

[Examples and contracts](IO.md#iolines) · [All modules](../README.md#modules)

- `Line` — `number: INTEGER; part: Bytes.Range; ending: INTEGER`
- `Scanner` — `opaque record`

Constants include `CRLF`, `End`, `InvalidRange`, `InvalidState`, `LF`, `NeedInput`, `NumberOverflow`, `Ready`, `TooLong`, `Unknown`, `Unterminated`.

```oberon
IO.Lines.Next(VAR scan: Scanner; src: ARRAY OF BYTE; VAR pending: Bytes.Range; final: BOOLEAN; VAR scratch: ARRAY OF BYTE; VAR line: Line): INTEGER
IO.Lines.Reset(VAR scan: Scanner)
```

## IO.Lines.Text

[Examples and contracts](IO.md#iolinestext) · [All modules](../README.md#modules)

Constants include `InvalidUTF8`.

```oberon
IO.Lines.Text.NextText(VAR scan: IO.Lines.Scanner; src: ARRAY OF BYTE; VAR pending: Bytes.Range; final: BOOLEAN; VAR scratch: ARRAY OF BYTE; VAR line: IO.Lines.Line; VAR value: STRING; VAR errorAt: INTEGER): INTEGER
```

## IO.Memory

[Examples and contracts](IO.md#iomemory) · [All modules](../README.md#modules)

- `Sink` — `opaque record`
- `Source` — `opaque record`

```oberon
IO.Memory.InitSink(VAR k: Sink; limit: INTEGER): BOOLEAN
IO.Memory.InitSource(VAR s: Source; live: INTEGER): BOOLEAN
IO.Memory.Offset(s: Source): INTEGER
IO.Memory.Read(src: ARRAY OF BYTE; VAR pos: INTEGER; VAR dst: ARRAY OF BYTE): INTEGER
IO.Memory.ReadExact(VAR s: Source; storage: ARRAY OF BYTE; VAR dst: ARRAY OF BYTE; VAR n: INTEGER): INTEGER
IO.Memory.ReadExactRange(VAR s: Source; storage: ARRAY OF BYTE; VAR dst: ARRAY OF BYTE; part: Bytes.Range; VAR n: INTEGER): INTEGER
IO.Memory.ReadSome(VAR s: Source; storage: ARRAY OF BYTE; VAR dst: ARRAY OF BYTE; start, count: INTEGER; VAR n: INTEGER): INTEGER
IO.Memory.ReadTransfer(VAR s: Source; storage: ARRAY OF BYTE; VAR dst: ARRAY OF BYTE; VAR t: IO.Transfer.State; VAR n: INTEGER): INTEGER
IO.Memory.Used(k: Sink): INTEGER
IO.Memory.Write(VAR dst: ARRAY OF BYTE; VAR pos: INTEGER; src: ARRAY OF BYTE; count: INTEGER): INTEGER
IO.Memory.WriteAll(VAR k: Sink; VAR storage: ARRAY OF BYTE; src: ARRAY OF BYTE; VAR n: INTEGER): INTEGER
IO.Memory.WriteAllRange(VAR k: Sink; VAR storage: ARRAY OF BYTE; src: ARRAY OF BYTE; part: Bytes.Range; VAR n: INTEGER): INTEGER
IO.Memory.WriteSome(VAR k: Sink; VAR storage: ARRAY OF BYTE; src: ARRAY OF BYTE; start, count: INTEGER; VAR n: INTEGER): INTEGER
IO.Memory.WriteTransfer(VAR k: Sink; VAR storage: ARRAY OF BYTE; src: ARRAY OF BYTE; VAR t: IO.Transfer.State; VAR n: INTEGER): INTEGER
```

## IO.Memory.Lines

[Examples and contracts](IO.md#iomemorylines) · [All modules](../README.md#modules)

- `Reader` — `opaque record`

Constants include `End`, `Inactive`, `InvalidUTF8`, `MaxLineBytes`, `NumberOverflow`, `Ready`, `Start`, `TooLong`.

```oberon
IO.Memory.Lines.Clear(VAR r: Reader)
IO.Memory.Lines.ErrorAt(VAR r: Reader): INTEGER
IO.Memory.Lines.Init(VAR r: Reader; source: BYTES)
IO.Memory.Lines.NextText(VAR r: Reader; VAR value: STRING): BOOLEAN
IO.Memory.Lines.Number(VAR r: Reader): INTEGER
IO.Memory.Lines.Status(VAR r: Reader): INTEGER
```

## IO.Relay

[Examples and contracts](IO.md#iorelay) · [All modules](../README.md#modules)

- `State` — `opaque record`

```oberon
IO.Relay.Active(r: State): BOOLEAN
IO.Relay.Cancel(VAR r: State): BOOLEAN
IO.Relay.Copy(VAR r: State; size: INTEGER): INTEGER
IO.Relay.CopyN(VAR r: State; size, count: INTEGER): INTEGER
IO.Relay.Discard(VAR r: State; size, count: INTEGER): INTEGER
IO.Relay.Done(r: State): INTEGER
IO.Relay.Finish(VAR r: State; VAR n: INTEGER): INTEGER
IO.Relay.Next(VAR r: State; VAR direction, start, count: INTEGER): BOOLEAN
IO.Relay.Rest(r: State; VAR part: Bytes.Range)
IO.Relay.Resume(VAR r: State; size, calls: INTEGER)
IO.Relay.Step(VAR r: State; status, n: INTEGER)
```

## IO.Transfer

[Examples and contracts](IO.md#iotransfer) · [All modules](../README.md#modules)

- `State` — `opaque record`

Constants include `Read`, `Write`.

```oberon
IO.Transfer.Active(t: State): BOOLEAN
IO.Transfer.Begin(VAR t: State; direction, size: INTEGER; part: Bytes.Range): INTEGER
IO.Transfer.Cancel(VAR t: State): BOOLEAN
IO.Transfer.Done(t: State): INTEGER
IO.Transfer.Finish(VAR t: State; VAR n: INTEGER): INTEGER
IO.Transfer.Limit(VAR t: State; calls: INTEGER): BOOLEAN
IO.Transfer.Next(VAR t: State; VAR start, count: INTEGER): BOOLEAN
IO.Transfer.Outcome(direction, offered, status, n: INTEGER): INTEGER
IO.Transfer.Rest(t: State; VAR part: Bytes.Range)
IO.Transfer.Resume(VAR t: State; direction, size: INTEGER)
IO.Transfer.Step(VAR t: State; status, n: INTEGER)
```

## Math

[Examples and contracts](Core.md#math) · [All modules](../README.md#modules)

Constants include `MaxInt`, `MinInt`.

```oberon
Math.Abs(x: INTEGER; VAR result: INTEGER): BOOLEAN
Math.Add(a, b: INTEGER; VAR result: INTEGER): BOOLEAN
Math.Atan2(y, x: REAL): REAL
Math.Ceil(x: REAL; VAR result: INTEGER): BOOLEAN
Math.Clamp(x, low, high: INTEGER; VAR result: INTEGER): BOOLEAN
Math.ClampReal(x, low, high: REAL; VAR result: REAL): BOOLEAN
Math.Cos(x: REAL): REAL
Math.Divide(a, b: INTEGER; VAR result: INTEGER): BOOLEAN
Math.Exp(x: REAL): REAL
Math.Floor(x: REAL; VAR result: INTEGER): BOOLEAN
Math.IsFinite(x: REAL): BOOLEAN
Math.Log(x: REAL): REAL
Math.Max(a, b: INTEGER): INTEGER
Math.Min(a, b: INTEGER): INTEGER
Math.Modulo(a, b: INTEGER; VAR result: INTEGER): BOOLEAN
Math.Multiply(a, b: INTEGER; VAR result: INTEGER): BOOLEAN
Math.Pow(x, y: REAL): REAL
Math.Round(x: REAL; VAR result: INTEGER): BOOLEAN
Math.Sin(x: REAL): REAL
Math.Sqrt(x: REAL): REAL
Math.Subtract(a, b: INTEGER; VAR result: INTEGER): BOOLEAN
Math.Tan(x: REAL): REAL
Math.Trunc(x: REAL; VAR result: INTEGER): BOOLEAN
```

## Net.IP

[Examples and contracts](Platform.md#netip) · [All modules](../README.md#modules)

- `Address` — `opaque record`
- `Endpoint` — `opaque record`
- `Octets` — `ARRAY 16 OF BYTE`
- `Prefix` — `opaque record`

Constants include `IPv4`, `IPv6`.

```oberon
Net.IP.Contains(p: Prefix; a: Address): BOOLEAN
Net.IP.EndpointAddress(e: Endpoint; VAR a: Address)
Net.IP.Equal(a, b: Address): BOOLEAN
Net.IP.Family(a: Address): INTEGER
Net.IP.Format(a: Address): STRING
Net.IP.FormatEndpoint(e: Endpoint): STRING
Net.IP.FormatPrefix(p: Prefix): STRING
Net.IP.FromOctets(family: INTEGER; data: Octets; VAR a: Address): BOOLEAN
Net.IP.MakeEndpoint(a: Address; port: INTEGER; VAR result: Endpoint): BOOLEAN
Net.IP.Network(p: Prefix; VAR a: Address)
Net.IP.Parse(s: STRING; VAR result: Address): BOOLEAN
Net.IP.ParseEndpoint(s: STRING; VAR result: Endpoint): BOOLEAN
Net.IP.ParsePrefix(s: STRING; VAR result: Prefix): BOOLEAN
Net.IP.Port(e: Endpoint): INTEGER
Net.IP.PrefixLength(p: Prefix): INTEGER
Net.IP.PrefixOf(a: Address; length: INTEGER; VAR result: Prefix): BOOLEAN
Net.IP.ToOctets(a: Address; VAR data: Octets)
```

## Net.Status

[Examples and contracts](Platform.md#netstatus) · [All modules](../README.md#modules)

```oberon
Net.Status.FromHost(code: INTEGER): INTEGER
Net.Status.Transfer(code, requested: INTEGER; reading: BOOLEAN; VAR n: INTEGER): INTEGER
```

## Net.TCP

[Examples and contracts](Platform.md#nettcp) · [All modules](../README.md#modules)

- `Listener` — `opaque record`
- `Stream` — `opaque record`

Constants include `Both`, `Busy`, `Readable`, `Writable`.

```oberon
Net.TCP.Accept(VAR listener: Listener; VAR stream: Stream): INTEGER
Net.TCP.Close(VAR stream: Stream): INTEGER
Net.TCP.CloseListener(VAR listener: Listener): INTEGER
Net.TCP.Connect(VAR stream: Stream; remote: Net.IP.Endpoint): INTEGER
Net.TCP.Finish(VAR stream: Stream): INTEGER
Net.TCP.Listen(VAR listener: Listener; local: Net.IP.Endpoint; backlog: INTEGER): INTEGER
Net.TCP.ListenShared(VAR listener: Listener; local: Net.IP.Endpoint; backlog: INTEGER): INTEGER
Net.TCP.LocalPort(VAR stream: Stream; VAR port: INTEGER): INTEGER
Net.TCP.Modify(VAR events: Host.Events.Handle; VAR stream: Stream; interest, token: INTEGER): INTEGER
Net.TCP.Port(VAR listener: Listener; VAR port: INTEGER): INTEGER
Net.TCP.ReadSome(VAR stream: Stream; VAR dst: ARRAY OF BYTE; start, count: INTEGER; VAR n: INTEGER): INTEGER
Net.TCP.SetNoDelay(VAR stream: Stream; enabled: BOOLEAN): INTEGER
Net.TCP.ShutdownWrite(VAR stream: Stream): INTEGER
Net.TCP.Unwatch(VAR events: Host.Events.Handle; VAR stream: Stream): INTEGER
Net.TCP.UnwatchListener(VAR events: Host.Events.Handle; VAR listener: Listener): INTEGER
Net.TCP.Watch(VAR events: Host.Events.Handle; VAR stream: Stream; interest, token: INTEGER): INTEGER
Net.TCP.WatchListener(VAR events: Host.Events.Handle; VAR listener: Listener; token: INTEGER): INTEGER
Net.TCP.WriteSome(VAR stream: Stream; src: ARRAY OF BYTE; start, count: INTEGER; VAR n: INTEGER): INTEGER
```

## Net.UDP

[Examples and contracts](Platform.md#netudp) · [All modules](../README.md#modules)

- `Socket` — `opaque record`

Constants include `Both`, `Busy`, `Readable`, `TooLarge`, `Writable`, `WrongFamily`.

```oberon
Net.UDP.Bind(VAR socket: Socket; local: Net.IP.Endpoint): INTEGER
Net.UDP.Close(VAR socket: Socket): INTEGER
Net.UDP.Modify(VAR events: Host.Events.Handle; VAR socket: Socket; interest, token: INTEGER): INTEGER
Net.UDP.Port(VAR socket: Socket; VAR port: INTEGER): INTEGER
Net.UDP.ReceiveFrom(VAR socket: Socket; VAR dst: ARRAY OF BYTE; start, count: INTEGER; VAR peer: Net.IP.Endpoint; VAR n: INTEGER): INTEGER
Net.UDP.SendTo(VAR socket: Socket; peer: Net.IP.Endpoint; src: ARRAY OF BYTE; start, count: INTEGER): INTEGER
Net.UDP.Unwatch(VAR events: Host.Events.Handle; VAR socket: Socket): INTEGER
Net.UDP.Watch(VAR events: Host.Events.Handle; VAR socket: Socket; interest, token: INTEGER): INTEGER
```

## Path

[Examples and contracts](Platform.md#path) · [All modules](../README.md#modules)

Constants include `AnchoredChild`, `CurrentRoot`, `DifferentRoot`, `DriveRelative`, `DriveRoot`, `InvalidFlavor`, `InvalidPath`, `NoMemory`, `NotQualified`, `Ok`, `POSIX`, `Plain`, `PosixDoubleRoot`, `PosixRoot`, `ShareRoot`, `TooLarge`, `Unsupported`, `Windows`.

```oberon
Path.Base(flavor: INTEGER; path: STRING; VAR result: STRING): INTEGER
Path.Clean(flavor: INTEGER; path: STRING; VAR result: STRING): INTEGER
Path.Dir(flavor: INTEGER; path: STRING; VAR result: STRING): INTEGER
Path.Extension(flavor: INTEGER; path: STRING; VAR result: STRING): INTEGER
Path.Join(flavor: INTEGER; base, child: STRING; VAR result: STRING): INTEGER
Path.Kind(flavor: INTEGER; path: STRING; VAR kind: INTEGER): INTEGER
Path.Relative(flavor: INTEGER; fromDir, target: STRING; VAR result: STRING): INTEGER
```

## Process

[Examples and contracts](Platform.md#process) · [All modules](../README.md#modules)

Constants include `Failed`, `InvalidIndex`, `InvalidName`, `Missing`, `Ok`, `Unrepresentable`, `Unsupported`.

```oberon
Process.Argument(index: INTEGER; VAR value: STRING): INTEGER
Process.ArgumentCount(): INTEGER
Process.Environment(name: STRING; VAR value: STRING): INTEGER
Process.ProgramName(VAR value: STRING): INTEGER
```

## Process.Children

[Examples and contracts](Platform.md#processchildren) · [All modules](../README.md#modules)

- `Child` — `opaque record`
- `Outcome` — `opaque record`
- `Setup` — `input, output, error: INTEGER`

Constants include `Busy`, `Denied`, `Discard`, `Exhausted`, `Exited`, `Failed`, `Inactive`, `Inherit`, `Invalid`, `Missing`, `None`, `Ok`, `Pending`, `Signalled`, `TooLarge`, `Unexecutable`, `Unknown`, `Unsupported`.

```oberon
Process.Children.Active(VAR child: Child): BOOLEAN
Process.Children.Code(outcome: Outcome): INTEGER
Process.Children.Kill(VAR child: Child): INTEGER
Process.Children.Kind(outcome: Outcome): INTEGER
Process.Children.Start(VAR child: Child; program: STRING; args: ARRAY OF STRING; count: INTEGER): INTEGER
Process.Children.StartWith(VAR child: Child; program: STRING; args: ARRAY OF STRING; count: INTEGER; env: ARRAY OF STRING; variables: INTEGER; setup: Setup): INTEGER
Process.Children.Succeeded(outcome: Outcome): BOOLEAN
Process.Children.Terminate(VAR child: Child): INTEGER
Process.Children.Wait(VAR child: Child; timeoutMillis: INTEGER; VAR outcome: Outcome): INTEGER
```

## Random

[Examples and contracts](Core.md#random) · [All modules](../README.md#modules)

- `State` — `opaque record`

Constants include `Version`.

```oberon
Random.Below(VAR s: State; bound: INTEGER; VAR value: INTEGER): BOOLEAN
Random.Next(VAR s: State): INTEGER
Random.Seed(VAR s: State; seed: INTEGER)
Random.Shuffle(VAR s: State; VAR items: ARRAY OF INTEGER)
Random.ShuffleBytes(VAR s: State; VAR items: ARRAY OF BYTE)
```

## Text

[Examples and contracts](Text.md#managed-strings) · [All modules](../README.md#modules)

- `LineScanner` — `opaque record`
- `Scanner` — `opaque record`

```oberon
Text.CharAt(s: STRING; index: INTEGER; VAR ch: CHAR): BOOLEAN
Text.Compare(a, b: STRING): INTEGER
Text.Concat(left, right: STRING): STRING
Text.Contains(s, needle: STRING): BOOLEAN
Text.Count(s, needle: STRING): INTEGER
Text.Cut(s, separator: STRING; VAR left, right: STRING): BOOLEAN
Text.Decode(src: BYTES; VAR text: STRING; VAR errorAt: INTEGER): INTEGER
Text.DecodeField(src: ARRAY OF BYTE; part: Bytes.Range; VAR text: STRING; VAR errorAt: INTEGER): INTEGER
Text.Encode(s: STRING): BYTES
Text.EndsWith(s, suffix: STRING): BOOLEAN
Text.Equal(a, b: STRING): BOOLEAN
Text.EqualFoldASCII(a, b: STRING): BOOLEAN
Text.Fields(s, separator: STRING; VAR scan: Scanner): BOOLEAN
Text.Find(s, needle: STRING): INTEGER
Text.FindFrom(s, needle: STRING; start: INTEGER): INTEGER
Text.FromBool(value: BOOLEAN): STRING
Text.FromInt(value: INTEGER): STRING
Text.FromIntBase(value, base: INTEGER): STRING
Text.FromReal(value: REAL): STRING
Text.FromUInt(value: UINT64): STRING
Text.FromUIntBase(value: UINT64; base: INTEGER): STRING
Text.IsBlank(s: STRING): BOOLEAN
Text.IsEmpty(s: STRING): BOOLEAN
Text.Join(items: ARRAY OF STRING; count: INTEGER; separator: STRING; VAR result: STRING): BOOLEAN
Text.LastIndex(s, needle: STRING): INTEGER
Text.Length(s: STRING): INTEGER
Text.Lines(s: STRING; VAR scan: LineScanner)
Text.LowerASCII(s: STRING): STRING
Text.NextField(VAR scan: Scanner; VAR item: STRING): BOOLEAN
Text.NextLine(VAR scan: LineScanner; VAR line: STRING): BOOLEAN
Text.ParseBool(s: STRING; VAR value: BOOLEAN; VAR errorAt: INTEGER): INTEGER
Text.ParseInt(s: STRING; VAR value, errorAt: INTEGER): INTEGER
Text.ParseIntBase(s: STRING; base: INTEGER; VAR value, errorAt: INTEGER): INTEGER
Text.ParseReal(s: STRING; VAR value: REAL; VAR errorAt: INTEGER): INTEGER
Text.ParseUInt(s: STRING; VAR value: UINT64; VAR errorAt: INTEGER): INTEGER
Text.ParseUIntBase(s: STRING; base: INTEGER; VAR value: UINT64; VAR errorAt: INTEGER): INTEGER
Text.RemovePrefix(s, prefix: STRING; VAR rest: STRING): BOOLEAN
Text.RemoveSuffix(s, suffix: STRING; VAR rest: STRING): BOOLEAN
Text.Repeat(s: STRING; count: INTEGER; VAR result: STRING): BOOLEAN
Text.Replace(s, old, replacement: STRING; VAR result: STRING): BOOLEAN
Text.Reset(VAR scan: Scanner)
Text.ResetLines(VAR scan: LineScanner)
Text.StartsWith(s, prefix: STRING): BOOLEAN
Text.Substr(s: STRING; start, count: INTEGER; VAR part: STRING): BOOLEAN
Text.Trim(s: STRING): STRING
Text.TrimLeft(s: STRING): STRING
Text.TrimRight(s: STRING): STRING
Text.UTF8Length(s: STRING): INTEGER
Text.UpperASCII(s: STRING): STRING
```

## Text.ASCII

[Examples and contracts](Text.md#legacy-char-arrays) · [All modules](../README.md#modules)

```oberon
Text.ASCII.IsAlpha(ch: CHAR): BOOLEAN
Text.ASCII.IsDigit(ch: CHAR): BOOLEAN
Text.ASCII.IsSpace(ch: CHAR): BOOLEAN
Text.ASCII.Lower(src: ARRAY OF CHAR; VAR dst: ARRAY OF CHAR): INTEGER
Text.ASCII.Upper(src: ARRAY OF CHAR; VAR dst: ARRAY OF CHAR): INTEGER
```

## Text.Builder

[Examples and contracts](Text.md#building-and-laying-out-output) · [All modules](../README.md#modules)

- `Builder` — `opaque record`

```oberon
Text.Builder.Append(VAR b: Builder; s: STRING): BOOLEAN
Text.Builder.AppendBool(VAR b: Builder; value: BOOLEAN): BOOLEAN
Text.Builder.AppendChar(VAR b: Builder; ch: CHAR): BOOLEAN
Text.Builder.AppendInt(VAR b: Builder; value: INTEGER): BOOLEAN
Text.Builder.AppendLine(VAR b: Builder; s: STRING): BOOLEAN
Text.Builder.Available(VAR b: Builder): INTEGER
Text.Builder.Init(VAR b: Builder; maxBytes: INTEGER): BOOLEAN
Text.Builder.Length(VAR b: Builder): INTEGER
Text.Builder.Reset(VAR b: Builder)
Text.Builder.Snapshot(VAR b: Builder): STRING
Text.Builder.UTF8Length(VAR b: Builder): INTEGER
```

## Text.Fmt

[Examples and contracts](Text.md#building-and-laying-out-output) · [All modules](../README.md#modules)

- `Style` — `width, align: INTEGER; fill: CHAR`

Constants include `Center`, `InvalidAlign`, `InvalidBase`, `InvalidPrecision`, `InvalidWidth`, `Left`, `MaxPlaces`, `MaxWidth`, `NoSpace`, `NonFinite`, `Ok`, `Right`, `TooLarge`.

```oberon
Text.Fmt.AppendFixed(VAR b: Text.Builder.Builder; value: REAL; places: INTEGER; style: Style): INTEGER
Text.Fmt.AppendInt(VAR b: Text.Builder.Builder; value, base: INTEGER; style: Style): INTEGER
Text.Fmt.AppendText(VAR b: Text.Builder.Builder; value: STRING; style: Style): INTEGER
Text.Fmt.Default(VAR style: Style)
Text.Fmt.Fixed(value: REAL; places: INTEGER; style: Style; VAR result: STRING): INTEGER
Text.Fmt.Hex(value: INTEGER): STRING
Text.Fmt.Int(value, base: INTEGER; style: Style; VAR result: STRING): INTEGER
Text.Fmt.TextField(value: STRING; style: Style; VAR result: STRING): INTEGER
```

## Text.Format

[Examples and contracts](Text.md#integer-and-flag-conversions) · [All modules](../README.md#modules)

Constants include `IntegerBaseMaxBytes`, `IntegerMaxBytes`.

```oberon
Text.Format.Integer(VAR dst: ARRAY OF CHAR; value: INTEGER): INTEGER
Text.Format.IntegerBase(VAR dst: ARRAY OF CHAR; value, base: INTEGER): INTEGER
Text.Format.IntegerBaseBytes(VAR dst: ARRAY OF BYTE; value, base: INTEGER): INTEGER
```

## Text.Parse

[Examples and contracts](Text.md#integer-and-flag-conversions) · [All modules](../README.md#modules)

Constants include `InvalidBase`, `InvalidBoolean`, `InvalidDigit`, `InvalidRange`, `MissingDigits`, `Ok`, `Overflow`.

```oberon
Text.Parse.Boolean(src: ARRAY OF CHAR; VAR value: BOOLEAN; VAR errorAt: INTEGER): INTEGER
Text.Parse.BooleanBytes(src: ARRAY OF BYTE; VAR value: BOOLEAN; VAR errorAt: INTEGER): INTEGER
Text.Parse.BooleanField(src: ARRAY OF BYTE; part: Bytes.Range; VAR value: BOOLEAN; VAR errorAt: INTEGER): INTEGER
Text.Parse.Integer(src: ARRAY OF CHAR; VAR value: INTEGER; VAR errorAt: INTEGER): INTEGER
Text.Parse.IntegerBase(src: ARRAY OF CHAR; base: INTEGER; VAR value, errorAt: INTEGER): INTEGER
Text.Parse.IntegerBaseBytes(src: ARRAY OF BYTE; base: INTEGER; VAR value, errorAt: INTEGER): INTEGER
Text.Parse.IntegerBaseField(src: ARRAY OF BYTE; part: Bytes.Range; base: INTEGER; VAR value, errorAt: INTEGER): INTEGER
Text.Parse.IntegerBytes(src: ARRAY OF BYTE; VAR value: INTEGER; VAR errorAt: INTEGER): INTEGER
Text.Parse.IntegerBytesPrefix(src: ARRAY OF BYTE; count: INTEGER; VAR value: INTEGER; VAR errorAt: INTEGER): INTEGER
Text.Parse.IntegerField(src: ARRAY OF BYTE; part: Bytes.Range; VAR value, errorAt: INTEGER): INTEGER
```

## Text.Real

[Examples and contracts](Text.md#decimal-real-values) · [All modules](../README.md#modules)

- `Scanner` — `opaque record`

Constants include `FixedMaxBytes`, `MaxBytes`, `MaxPlaces`, `MaxUnits`.

```oberon
Text.Real.Feed(VAR s: Scanner; unit: INTEGER): BOOLEAN
Text.Real.Finish(VAR s: Scanner; VAR value: REAL; VAR errorAt: INTEGER): INTEGER
Text.Real.FixedBytes(VAR dst: ARRAY OF BYTE; value: REAL; places: INTEGER): INTEGER
Text.Real.FormatBytes(VAR dst: ARRAY OF BYTE; value: REAL): INTEGER
Text.Real.ParseField(src: ARRAY OF BYTE; part: Bytes.Range; VAR value: REAL; VAR errorAt: INTEGER): INTEGER
Text.Real.Start(VAR s: Scanner; origin: INTEGER)
```

## Text.Strings

[Examples and contracts](Text.md#legacy-char-arrays) · [All modules](../README.md#modules)

```oberon
Text.Strings.CharAt(src: ARRAY OF CHAR; index: INTEGER; VAR value: CHAR): BOOLEAN
Text.Strings.Concat(left: ARRAY OF CHAR; right: ARRAY OF CHAR; VAR dst: ARRAY OF CHAR): INTEGER
Text.Strings.EndsWith(src: ARRAY OF CHAR; suffix: ARRAY OF CHAR): BOOLEAN
Text.Strings.Find(src: ARRAY OF CHAR; needle: ARRAY OF CHAR): INTEGER
Text.Strings.Length(src: ARRAY OF CHAR): INTEGER
Text.Strings.StartsWith(src: ARRAY OF CHAR; prefix: ARRAY OF CHAR): BOOLEAN
Text.Strings.Substr(src: ARRAY OF CHAR; start: INTEGER; count: INTEGER; VAR dst: ARRAY OF CHAR): INTEGER
Text.Strings.Trim(src: ARRAY OF CHAR; VAR dst: ARRAY OF CHAR): INTEGER
Text.Strings.TrimLeft(src: ARRAY OF CHAR; VAR dst: ARRAY OF CHAR): INTEGER
Text.Strings.TrimRight(src: ARRAY OF CHAR; VAR dst: ARRAY OF CHAR): INTEGER
```

## Text.UTF8

[Examples and contracts](Text.md#utf-8-boundaries) · [All modules](../README.md#modules)

Constants include `Done`, `InvalidRange`, `InvalidScalar`, `Malformed`, `NeedMore`, `NoSpace`, `Ok`.

```oberon
Text.UTF8.Count(src: ARRAY OF BYTE): INTEGER
Text.UTF8.Encode(VAR dst: ARRAY OF BYTE; VAR pos: INTEGER; scalar: INTEGER): INTEGER
Text.UTF8.Next(src: ARRAY OF BYTE; VAR remaining: Bytes.Range; VAR scalar: INTEGER): INTEGER
Text.UTF8.Valid(src: ARRAY OF BYTE): BOOLEAN
Text.UTF8.Validate(src: ARRAY OF BYTE; part: Bytes.Range; VAR errorAt: INTEGER): INTEGER
Text.UTF8.Width(scalar: INTEGER): INTEGER
```

## Text.Unsigned

[Examples and contracts](Text.md#integer-and-flag-conversions) · [All modules](../README.md#modules)

Constants include `MaxBytes`.

```oberon
Text.Unsigned.FormatBytes(VAR dst: ARRAY OF BYTE; value: UINT64; base: INTEGER): INTEGER
Text.Unsigned.ParseField(src: ARRAY OF BYTE; part: Bytes.Range; base: INTEGER; VAR value: UINT64; VAR errorAt: INTEGER): INTEGER
```

## Time

[Examples and contracts](Platform.md#time) · [All modules](../README.md#modules)

- `Clock` — `opaque record`
- `Duration` — `opaque record`
- `Instant` — `opaque record`
- `Timestamp` — `opaque record`

Constants include `MaxWaitMillis`.

```oberon
Time.Add(a, b: Duration; VAR sum: Duration): BOOLEAN
Time.Advance(VAR clock: Clock; step: Duration): BOOLEAN
Time.Deadline(start: Instant; delay: Duration; VAR due: Instant): BOOLEAN
Time.Elapsed(start, finish: Instant; VAR d: Duration): BOOLEAN
Time.Expired(now, due: Instant): BOOLEAN
Time.FromUnixNanos(n: INTEGER; VAR stamp: Timestamp)
Time.InMilliseconds(d: Duration): INTEGER
Time.InNanoseconds(d: Duration): INTEGER
Time.InSeconds(d: Duration): INTEGER
Time.Milliseconds(n: INTEGER; VAR d: Duration): BOOLEAN
Time.Nanoseconds(n: INTEGER; VAR d: Duration): BOOLEAN
Time.Now(clock: Clock; VAR instant: Instant)
Time.Remaining(now, due: Instant; VAR d: Duration)
Time.Seconds(n: INTEGER; VAR d: Duration): BOOLEAN
Time.SetWall(VAR clock: Clock; stamp: Timestamp): BOOLEAN
Time.Simulate(VAR clock: Clock; initial: Timestamp)
Time.Since(clock: Clock; start: Instant; VAR d: Duration): BOOLEAN
Time.Subtract(a, b: Duration; VAR difference: Duration): BOOLEAN
Time.System(VAR clock: Clock)
Time.UnixNanos(stamp: Timestamp): INTEGER
Time.WaitMillis(d: Duration): INTEGER
Time.Wall(clock: Clock; VAR stamp: Timestamp)
```

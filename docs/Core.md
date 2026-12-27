# Bytes, storage and numbers

[Module index](../README.md#modules) · [Exact signatures](Signatures.md)

Use `Bytes` to scan borrowed arrays, `Buf` to build an array prefix and `Binary` to encode it. Keep a value past scratch reuse with `Bytes.Managed` for one immutable snapshot or `Arena` for a batch of mutable blocks. For arithmetic, choose `Bits` for bit positions, `Bits.U64` for unsigned words, `Math` for signed integers and reals, and `Random` for reproducible simulations.

The examples below are call fragments. Import the modules used, declare variables in the caller and inspect each status before using its outputs. Array indices and lengths count bytes unless otherwise specified. Boolean operations with output arguments leave those arguments unchanged on FALSE. Use separate variables for independent outputs.

## Bytes

Let `a` contain exactly the bytes of `x=42`, `key` the byte of `x`, `digits` the bytes of `42`, and `dst` a separate four-byte array. Every byte, including zero, is data. Whole-array operations inspect the full array, even after a short read.

| Call | Example and result |
|---|---|
| `Bytes.ValidRange` | `Bytes.ValidRange(4, 4, 0)` succeeds. Require nonnegative size, start and count with the end at or before size. |
| `Bytes.Prefix` | `Bytes.Prefix(a, 4, part)` sets a `Bytes.Range` with `start = 0` and `count = 4`. An invalid live length fails. |
| `Bytes.Take` | On a copy of part, `Bytes.Take(rest, 2, head)` consumes two bytes on `Bytes.Ready`. Negative or unrepresentable bounds give `Bytes.InvalidRange`, a short range gives `Bytes.NeedMore`. Neither changes either range. |
| `Bytes.Compare`, `Bytes.Equal` | `Bytes.Compare(a, key)` gives 1 because the shared prefix is followed by more bytes. Order is unsigned lexicographic −1, 0 or 1. `Bytes.Equal(a, key)` is FALSE. |
| `Bytes.StartsWith`, `Bytes.EndsWith` | `Bytes.StartsWith(a, key)` and `Bytes.EndsWith(a, digits)` are TRUE. |
| `Bytes.FindByte`, `Bytes.Find`, `Bytes.Contains` | `Bytes.FindByte(a, 61)` gives 1. `Bytes.Find(a, digits)` gives 2. `Bytes.Contains(a, digits)` is TRUE. Search returns the first match or −1. |
| `Bytes.CutByte` | `Bytes.CutByte(a, part, 61, k, v)` gives `Bytes.Found` and excludes the first equals sign from both fields. Empty fields are allowed. `Bytes.Missing` or `Bytes.InvalidRange` leaves both outputs intact. |
| `Bytes.CompareRange`, `Bytes.EqualRange` | After that split, `Bytes.CompareRange(a, k, a, v, order)` sets order to 1. `Bytes.EqualRange(a, k, a, v, same)` succeeds with same FALSE. |
| `Bytes.FindByteRange`, `Bytes.FindRange` | `Bytes.FindByteRange(a, v, 50, i)` sets i to 3. `Bytes.FindRange(a, part, a, v, i)` sets i to 2. Valid input succeeds even on a miss, setting i to −1. |
| `Bytes.Copy` | `Bytes.Copy(a, 2, 2, dst, 0)` transfers two bytes between distinct arrays. Both ranges must fit. |
| `Bytes.Move` | `Bytes.Move(a, 1, 3, 0)` slides an overlapping span left within a mutable array. Invalid bounds fail before writing. |

Ranges hold coordinates only. Keep the backing storage alive and do not reuse it until finished with the data. Take cannot check the array. Validate a live prefix first. Range comparisons and searches return FALSE for invalid array coordinates. Search indices are absolute in the supplied array. An empty pattern matches at the start of the search interval.

## Bytes.Managed

Import `M := Bytes.Managed`. Use a `BYTES` value called saved. A successful freeze owns an immutable snapshot independent of the source. Freezing may allocate. Retain the value as long as needed.

| Call | Example and result |
|---|---|
| `Bytes.Managed.Freeze` | `M.Freeze(a, 4, saved)` keeps all four live bytes. |
| `Bytes.Managed.FreezeRange` | `M.FreezeRange(a, 4, v, saved)` keeps just `42`. The range must fit the declared live prefix. |
| `Bytes.Managed.CopyFrom` | After `Bytes.Prefix(digits, 2, span)`, `M.CopyFrom(saved, span, dst, 1)` copies the snapshot into positions 1 and 2. Either invalid range gives FALSE. |

Freeze calls return `Bytes.Managed.Ok`. Invalid coordinates give `Bytes.Managed.InvalidRange`. The size guard reserves `Bytes.Managed.TooLarge` for a snapshot beyond the implementation limit. A reported error preserves saved. After extracting a field, address the snapshot starting at zero.

## Bytes.Builder

Import `Out := Bytes.Builder`. A new builder `b` is empty and ready. It has no limit until you set one. Every call costs the same however much has been collected.

| Call | Example and result |
|---|---|
| `Bytes.Builder.Put` | `Out.Put(b, 10)` adds one byte. |
| `Bytes.Builder.PutBytes`, `Bytes.Builder.PutPart` | `Out.PutBytes(b, saved)` adds all of a BYTES value. `Out.PutPart(b, saved, 2, 3)` adds three bytes of it from place 2 on. |
| `Bytes.Builder.PutArray` | `Out.PutArray(b, a, 0, 4)` adds the first four bytes of an array. |
| `Bytes.Builder.PutText`, `Bytes.Builder.PutChar` | `Out.PutText(b, "é")` and `Out.PutChar(b, "é")` each add the two bytes 195 and 169, which is UTF-8. |
| `Bytes.Builder.PutInt` | `Out.PutInt(b, -42)` adds the three bytes of `-42`. |
| `Bytes.Builder.PutHex` | `Out.PutHex(b, 48879, 4)` adds `beef`, the lowest four digits. The count is 1 through 16. A negative value gives the digits of its 64 bits. |
| `Bytes.Builder.Size`, `Bytes.Builder.ByteAt` | `Out.Size(b)` is the number of bytes so far. `Out.ByteAt(b, 0)` is the first of them. |
| `Bytes.Builder.Limit` | After `Out.Limit(b, 4)` a call that would go beyond four bytes adds nothing, and neither does any call after it. That holds until `Finish` or `Reset`, also if you set a higher limit in between. The limit stays for the next value. |
| `Bytes.Builder.Finish` | `Out.Finish(b, data)` hands the bytes over and empties the builder. FALSE, with data unchanged, if the limit was passed. |
| `Bytes.Builder.Reset` | `Out.Reset(b)` forgets all bytes and keeps the limit. |

A place or count outside the source, a place outside the builder, a negative limit and a count of digits outside 1 through 16 are mistakes of the program and stop it. A copy of a builder is a second builder with the same bytes. A finished value is independent of the builder.

## Buf

Use an array `out` and an INTEGER `used` initialized to zero. This pair belongs to the caller. No extra storage is retained. Inputs must be separate from out, though two inputs may overlap one another. Each append either extends the live prefix in full or returns FALSE without touching the bytes or used. Invalid ranges, invalid used and insufficient space all fail.

| Call | Example and result |
|---|---|
| `Buf.Available` | `Buf.Available(out, used)` returns remaining capacity, or −1 for invalid used. |
| `Buf.AppendByte` | `Buf.AppendByte(out, used, 10)` appends LF. |
| `Buf.Append`, `Buf.AppendRange` | `Buf.Append(out, used, digits)` copies a whole array. `Buf.AppendRange(out, used, a, v)` copies the selected field. |
| `Buf.AppendPair`, `Buf.AppendParts` | `Buf.AppendPair(out, used, header, body)` commits both whole arrays. `Buf.AppendParts(out, used, a, k, a, v)` commits the selected fields together. A full buffer never leaves a partial header. |
| `Buf.CopyOut` | `Buf.CopyOut(out, used, dst)` copies exactly used bytes to index zero and returns the count. Invalid length or insufficient space returns −1 and leaves dst intact. |
| `Buf.Truncate` | `Buf.Truncate(out, used, 0)` reuses the array without erasing its bytes. Only lengths from zero through used are accepted. |

## Arena

A live `Arena.Handle` owns all storage. A copy aliases the same owner. Release once on every exit after a successful Open. A copied `Arena.Block` observes writes to the same block. Treat handles, blocks and `Arena.Marker` values as opaque. All block offsets are relative to that block. No operation exposes an address.

| Call | Example and result |
|---|---|
| `Arena.Open` | `Arena.Open(h, 8192)` reserves two 4096-byte pages. Choose any nonnegative byte budget whose rounded page storage fits INTEGER and the available heap. The usable capacity is exact. A live handle gives `Arena.Busy`, an invalid size gives `Arena.InvalidCapacity`. |
| `Arena.OpenBounded` | `Arena.OpenBounded(h, 8192)` opts into the original budgets. Above `Arena.MaxBytes` (1 MiB) it returns `Arena.InvalidCapacity`. With at least `Arena.MaxOpen` (128) live owners across both modes it returns `Arena.NoSlots`. Ordinary Open remains independent of these limits. |
| `Arena.Capacity`, `Arena.Used`, `Arena.Available` | Immediately after opening, `Arena.Capacity(h)` is 8192, `Arena.Used(h)` is zero and `Arena.Available(h)` is 8192. Closed handles return −1. |
| `Arena.Keep`, `Arena.Length` | `Arena.Keep(h, a, 2, 2, b)` copies two bytes. `Arena.Length(h, b)` returns 2 or −1 for a stale, foreign or invalid block or closed owner. |
| `Arena.Mark` | `Arena.Mark(h, m)` remembers the current allocation boundary. The first 16 levels are inline. Further levels grow in groups of 16. Allocation failure returns `Arena.NoMemory` without consuming a stamp or changing m, depth or data. Only OpenBounded returns `Arena.TooDeep` at `Arena.MaxMarks` (16). |
| `Arena.Alloc` | `Arena.Alloc(h, 8, tmp)` issues eight zeroed bytes, even after reuse. Alloc and Keep accept a zero count. |
| `Arena.Write`, `Arena.Fill` | `Arena.Write(h, tmp, 0, a, 0, 4)` writes the four bytes of a. `Arena.Fill(h, tmp, 4, 4, 32)` pads with spaces. |
| `Arena.Copy`, `Arena.CopyOut` | `Arena.Copy(h, b, 0, 2, tmp, 0)` moves data within one owner, allowing overlap. `Arena.CopyOut(h, tmp, 0, 4, dst, 0)` gives the caller an independent copy. |
| `Arena.Rewind` | `Arena.Rewind(h, m)` retires tmp, m and all later blocks and marks. Earlier b remains valid. Earlier writes are not rolled back. Reused or foreign markers give `Arena.InvalidMark`. |
| `Arena.Reset`, `Arena.Release` | `Arena.Reset(h)` invalidates all blocks and marks while retaining capacity. `Arena.Release(h)` frees storage and invalidates every alias. |

Rewind and Reset retain mark storage for reuse. Release frees it with the payload. Code sizing arrays from the compatibility constants must check its own bounds or use OpenBounded.

Check status-returning calls against `Arena.Ok`. Refusal leaves state and outputs intact. A closed owner gives `Arena.Closed`, stale or foreign blocks give `Arena.InvalidBlock`, invalid spans give `Arena.InvalidRange`, and allocations beyond remaining capacity give `Arena.Full`. Open returns `Arena.NoMemory` if it cannot reserve the state or every page. It releases partial storage and consumes no identity. Open, Mark and Reset can refuse with `Arena.IdentityExhausted` to prevent reusing an identity.

## Binary

Use `Read` only with fully populated input. For fragmented input call `Bytes.Prefix(src, used, r)` first and use `Take` with the live range. A successful Read or Write advances the zero-based INTEGER cursor p in bytes. A successful Take returns `Binary.Ready` and consumes just that field from r. Invalid coordinates give `Binary.InvalidRange` and incomplete data gives `Binary.NeedMore`. Reads and writes return FALSE for invalid bounds or insufficient space. Writes also reject values outside the selected width. Every refusal preserves cursors, ranges, outputs and destination bytes. Nothing retains the arrays.

For each row start with p zero, reset it after writing, and set r to the written prefix before Take. Field widths are bits. BE sends the most significant byte first and LE the least. Signed fields use two’s complement. Use INTEGER for n and UINT64 for u. Import `U := Bits.U64` and initialize u with `U.FromWord(-1)` to try all 64 bits set.

| Write | Read | Take |
|---|---|---|
| `Binary.WriteU8` · `Binary.WriteU8(data, p, 42)` | `Binary.ReadU8` · `Binary.ReadU8(data, p, n)` | `Binary.TakeU8` · `Binary.TakeU8(data, r, n)` |
| `Binary.WriteI8` · `Binary.WriteI8(data, p, (-42))` | `Binary.ReadI8` · `Binary.ReadI8(data, p, n)` | `Binary.TakeI8` · `Binary.TakeI8(data, r, n)` |
| `Binary.WriteU16BE` · `Binary.WriteU16BE(data, p, 42)` | `Binary.ReadU16BE` · `Binary.ReadU16BE(data, p, n)` | `Binary.TakeU16BE` · `Binary.TakeU16BE(data, r, n)` |
| `Binary.WriteU16LE` · `Binary.WriteU16LE(data, p, 42)` | `Binary.ReadU16LE` · `Binary.ReadU16LE(data, p, n)` | `Binary.TakeU16LE` · `Binary.TakeU16LE(data, r, n)` |
| `Binary.WriteI16BE` · `Binary.WriteI16BE(data, p, (-42))` | `Binary.ReadI16BE` · `Binary.ReadI16BE(data, p, n)` | `Binary.TakeI16BE` · `Binary.TakeI16BE(data, r, n)` |
| `Binary.WriteI16LE` · `Binary.WriteI16LE(data, p, (-42))` | `Binary.ReadI16LE` · `Binary.ReadI16LE(data, p, n)` | `Binary.TakeI16LE` · `Binary.TakeI16LE(data, r, n)` |
| `Binary.WriteU32BE` · `Binary.WriteU32BE(data, p, 42)` | `Binary.ReadU32BE` · `Binary.ReadU32BE(data, p, n)` | `Binary.TakeU32BE` · `Binary.TakeU32BE(data, r, n)` |
| `Binary.WriteU32LE` · `Binary.WriteU32LE(data, p, 42)` | `Binary.ReadU32LE` · `Binary.ReadU32LE(data, p, n)` | `Binary.TakeU32LE` · `Binary.TakeU32LE(data, r, n)` |
| `Binary.WriteI32BE` · `Binary.WriteI32BE(data, p, (-42))` | `Binary.ReadI32BE` · `Binary.ReadI32BE(data, p, n)` | `Binary.TakeI32BE` · `Binary.TakeI32BE(data, r, n)` |
| `Binary.WriteI32LE` · `Binary.WriteI32LE(data, p, (-42))` | `Binary.ReadI32LE` · `Binary.ReadI32LE(data, p, n)` | `Binary.TakeI32LE` · `Binary.TakeI32LE(data, r, n)` |
| `Binary.WriteU64BE` · `Binary.WriteU64BE(data, p, u)` | `Binary.ReadU64BE` · `Binary.ReadU64BE(data, p, u)` | `Binary.TakeU64BE` · `Binary.TakeU64BE(data, r, u)` |
| `Binary.WriteU64LE` · `Binary.WriteU64LE(data, p, u)` | `Binary.ReadU64LE` · `Binary.ReadU64LE(data, p, u)` | `Binary.TakeU64LE` · `Binary.TakeU64LE(data, r, u)` |
| `Binary.WriteI64BE` · `Binary.WriteI64BE(data, p, (-42))` | `Binary.ReadI64BE` · `Binary.ReadI64BE(data, p, n)` | `Binary.TakeI64BE` · `Binary.TakeI64BE(data, r, n)` |
| `Binary.WriteI64LE` · `Binary.WriteI64LE(data, p, (-42))` | `Binary.ReadI64LE` · `Binary.ReadI64LE(data, p, n)` | `Binary.TakeI64LE` · `Binary.TakeI64LE(data, r, n)` |

Variable-width integers use one to ten bytes, least-significant seven-bit group first. Signed inputs use ZigZag. A short prefix may be retried after refill. A tenth byte above 1 gives `Binary.Overflow`, and a redundant terminal zero gives `Binary.NonCanonical`. Both preserve input coordinates and outputs. Discard or report malformed fields rather than waiting for more bytes.

| Call | Example and result |
|---|---|
| `Binary.VarU64Size`, `Binary.WriteVarU64`, `Binary.TakeVarU64` | With u at the unsigned maximum, `Binary.VarU64Size(u)` gives 10. Check `Binary.WriteVarU64(data, p, u)`, then use the written range for `Binary.TakeVarU64(data, r, u)`. |
| `Binary.VarI64Size`, `Binary.WriteVarI64`, `Binary.TakeVarI64` | `Binary.VarI64Size(-1)` gives 1. `Binary.WriteVarI64(data, p, -1)` emits byte 1 and `Binary.TakeVarI64(data, r, n)` recovers −1. |

## Bits

Use INTEGER for the word and result. Bit zero is least significant. Bit indices and shift or rotation counts must be 0 through 63 (`Bits.Width` is 64). Invalid arguments return FALSE before changing the caller's word or output.

| Call | Example and result |
|---|---|
| `Bits.Test` | `Bits.Test(8, 3, present)` succeeds and sets present TRUE. A clear bit also succeeds, setting present FALSE. |
| `Bits.Set`, `Bits.Clear`, `Bits.Toggle` | Starting with zero, `Bits.Set(word, 3)` gives 8, `Bits.Clear(word, 3)` restores zero and `Bits.Toggle(word, 0)` gives 1. |
| `Bits.Mask` | `Bits.Mask(4, 3, n)` gives 112. Require a nonnegative range ending at or before 64. Start 64 and count zero are valid. |
| `Bits.ShiftLeft`, `Bits.ShiftRight` | `Bits.ShiftLeft(3, 2, n)` gives 12. `Bits.ShiftRight(-1, 1, n)` gives the maximum positive INTEGER. Both insert zeroes. |
| `Bits.RotateLeft`, `Bits.RotateRight` | `Bits.RotateLeft(1, 63, n)` and `Bits.RotateRight(1, 1, n)` both select the sign bit. Bits wrap at the edges. |
| `Bits.PopCount`, `Bits.LeadingZeros`, `Bits.TrailingZeros` | `Bits.PopCount(12)` counts two set bits. `Bits.LeadingZeros(12)` gives 60, `Bits.TrailingZeros(12)` gives 2. Both zero counts give 64 on an all-zero word. |

## Bits.U64

Import `U := Bits.U64`. Let a and b hold unsigned 7 and 3 and let z be another UINT64. Checked calls preserve the output on refusal. Use wrap calls only when the low 64 bits alone are intended.

| Call | Example and result |
|---|---|
| `Bits.U64.FromWord`, `Bits.U64.ToWord` | `U.FromWord(-1)` gives `U.Max` and `U.ToWord(U.Max)` gives −1. All bits survive both conversions. |
| `Bits.U64.FromInteger`, `Bits.U64.ToInteger` | `U.FromInteger(7, a)` and `U.ToInteger(a, n)` preserve the value. A negative INTEGER or an unsigned value above the maximum INTEGER fails in the respective direction. |
| `Bits.U64.Add`, `Bits.U64.Subtract`, `Bits.U64.Multiply` | `U.Add(a, b, z)` yields 10, `U.Subtract(a, b, z)` yields 4 and `U.Multiply(a, b, z)` yields 21. Overflow and underflow give FALSE. |
| `Bits.U64.Divide`, `Bits.U64.Modulo` | `U.Divide(a, b, z)` gives 2 and `U.Modulo(a, b, z)` gives 1. A zero divisor fails. |
| `Bits.U64.WrapAdd`, `Bits.U64.WrapSubtract` | `U.WrapAdd(U.Max, b)` gives 2. `U.WrapSubtract(b, a)` gives 2⁶⁴ − 4. |
| `Bits.U64.WrapMultiply`, `Bits.U64.MultiplyHigh` | `U.WrapMultiply(U.Max, b)` gives 2⁶⁴ − 3. `U.MultiplyHigh(U.Max, b)` gives the upper half of that full product, 2. |

## Math

Use INTEGER result n and REAL result x. Checked operations return FALSE and preserve the result on failure. The INTEGER range is `Math.MinInt` through `Math.MaxInt`.

| Call | Example and result |
|---|---|
| `Math.Min`, `Math.Max` | `Math.Min(3, 7)` gives 3 and `Math.Max(3, 7)` gives 7. |
| `Math.Clamp`, `Math.Abs` | `Math.Clamp(12, 0, 9, n)` gives 9. Reversed limits fail. `Math.Abs(-7, n)` gives 7. The minimum INTEGER fails. |
| `Math.Add`, `Math.Subtract`, `Math.Multiply` | `Math.Add(7, 3, n)`, `Math.Subtract(7, 3, n)` and `Math.Multiply(7, 3, n)` give 10, 4 and 21. An unrepresentable result fails. |
| `Math.Divide`, `Math.Modulo` | `Math.Divide(7, 3, n)` and `Math.Modulo(7, 3, n)` use DIV and MOD, giving 2 and 1. Both reject a zero divisor. Division also rejects MinInt divided by −1. |
| `Math.IsFinite`, `Math.ClampReal` | `Math.IsFinite(x)` excludes NaN and infinities. `Math.ClampReal(1.5, 0.0, 1.0, x)` gives 1.0. Reversed limits or any nonfinite input fail. |
| `Math.Floor`, `Math.Ceil` | `Math.Floor(-1.5, n)` gives −2 and `Math.Ceil(-1.5, n)` gives −1. |
| `Math.Trunc`, `Math.Round` | `Math.Trunc(-1.5, n)` gives −1 toward zero. `Math.Round(-1.5, n)` gives −2, with ties away from zero. All four conversions require −2⁶³ ≤ input < 2⁶³. |

Elementary functions return IEEE binary64 values directly. Guard results with IsFinite when a finite output is required. Sqrt is correctly rounded. The accuracy targets are within two units in the last place for Atan2 and one for the others.

| Call | Example and result |
|---|---|
| `Math.Sqrt`, `Math.Pow` | `Math.Sqrt(9.0)` gives 3.0 and `Math.Pow(2.0, 3.0)` gives 8.0. Negative square roots and negative finite bases with finite fractional exponents give NaN. |
| `Math.Exp`, `Math.Log` | `Math.Exp(0.0)` gives 1.0 and `Math.Log(1.0)` gives 0.0. Natural log of zero gives negative infinity. Negative inputs to Log give NaN. |
| `Math.Sin`, `Math.Cos`, `Math.Tan` | In radians, `Math.Sin(0.0)`, `Math.Cos(0.0)` and `Math.Tan(0.0)` give 0.0, 1.0 and 0.0. Infinite inputs give NaN. |
| `Math.Atan2` | `Math.Atan2(1.0, 0.0)` gives π/2 radians. Pass y first. The signs of both arguments, including signed zeros, select the quadrant. |

## Random

Keep one caller-owned `Random.State` per sequence. A copy reproduces future draws independently. For repeatable simulations record `Random.Version` (1), seed and draw order. Never use this generator for secrets.

| Call | Example and result |
|---|---|
| `Random.Seed`, `Random.Next` | `Random.Seed(s, 42)` restarts a stream. `Random.Next(s)` advances it and returns an INTEGER from 0 through 2⁶³ − 1. A zero-initialized state starts with seed zero. |
| `Random.Below` | `Random.Below(s, 6, n)` gives 0 through 5 using rejection sampling. A nonpositive bound returns FALSE and preserves both n and the state. |
| `Random.Shuffle`, `Random.ShuffleBytes` | `Random.Shuffle(s, items)` permutes a whole INTEGER array in place. `Random.ShuffleBytes(s, data)` does the same for BYTE. Arrays shorter than two consume no draws. |

# Bytes · array operations

@oberon/stdlib · 17 December 2026 · All 17 procedures written · [Acceptance tests](BYTES-TESTS.md) awaiting native execution

Use **ordinary open arrays** when the entire argument is meaningful. Use **Range** when a reader has
filled only part of an array, when parsing untrusted coordinates, or when saving positions in a larger input.
Use **Copy** when the bytes must survive reuse of the original buffer.
For managed BYTES see [interoperability](BYTES-INTEROP.md). CopyFrom reads a selected interval
into mutable storage. Freeze and FreezeRange are the explicit allocating boundary. The no-allocation
guarantee below applies to the array operations in this document.

```oberon
IF Bytes.StartsWith(packet, magic) THEN
  marker := Bytes.Find(packet, delimiter)
END
```

Here packet, magic and delimiter are initialized byte arrays of their exact logical lengths.
No literal conversion, borrowed record, hidden cursor or proposed slice syntax is needed.
The same call should accept a bounded subrange once the language supports it.

## 1. Everyday operations

Use these queries when the full array is live.

```oberon
PROCEDURE Equal*(a, b: ARRAY OF BYTE): BOOLEAN;
PROCEDURE Compare*(a, b: ARRAY OF BYTE): INTEGER;
PROCEDURE StartsWith*(src, prefix: ARRAY OF BYTE): BOOLEAN;
PROCEDURE EndsWith*(src, suffix: ARRAY OF BYTE): BOOLEAN;
PROCEDURE Contains*(src, needle: ARRAY OF BYTE): BOOLEAN;
PROCEDURE FindByte*(src: ARRAY OF BYTE; value: BYTE): INTEGER;
PROCEDURE Find*(src, needle: ARRAY OF BYTE): INTEGER;
```

| Question | Contract |
|---|---|
| Equal | Same length and identical bytes. Two empty inputs are equal. |
| Compare | Exactly -1, 0 or 1. Compare unsigned bytes at the first difference. A proper prefix sorts first. |
| StartsWith, EndsWith | Match the entire prefix or suffix at the requested edge. An empty pattern matches either edge. A longer pattern fails. |
| Contains | Exactly equivalent to Find returning a nonnegative index. |
| FindByte | First index of the byte, or -1. Zero is ordinary data. |
| Find | First complete contiguous match, or -1. An empty needle matches at zero, including in empty input. |

Each query uses LEN of the supplied argument. A short read does not shrink scratch. Never pass the full
scratch array to these queries unless its entire extent is live. Every index is zero-based in the **array
argument the callee sees**. When a future subrange starts at backing position 10, a match at backing
position 13 returns 3. A missing result stays -1. Check for absence before translating coordinates.

## 2. Checked fields and partial buffers

```oberon
TYPE Range* = RECORD start*, count*: INTEGER END;

PROCEDURE ValidRange*(size, start, count: INTEGER): BOOLEAN;
PROCEDURE Prefix*(src: ARRAY OF BYTE; used: INTEGER; VAR part: Range): BOOLEAN;

PROCEDURE EqualRange*(a: ARRAY OF BYTE; left: Range;
                      b: ARRAY OF BYTE; right: Range; VAR same: BOOLEAN): BOOLEAN;
PROCEDURE CompareRange*(a: ARRAY OF BYTE; left: Range;
                        b: ARRAY OF BYTE; right: Range; VAR order: INTEGER): BOOLEAN;
PROCEDURE FindByteRange*(src: ARRAY OF BYTE; part: Range;
                         value: BYTE; VAR index: INTEGER): BOOLEAN;
PROCEDURE FindRange*(src: ARRAY OF BYTE; part: Range;
                     needle: ARRAY OF BYTE; pattern: Range; VAR index: INTEGER): BOOLEAN;
```

A Range is two integers. It describes positions in an array supplied separately. Copying one copies
coordinates only. It cannot identify its owner or detect scratch reuse. All reads must validate coordinates.
Use each range with the same array and coordinate origin from which it was derived.

- ValidRange accepts exactly size ≥ 0, 0 ≤ start ≤ size and 0 ≤ count ≤ size − start, checked in that order.
  Never add unchecked sizes. Empty ranges at the end are valid. Extreme signed inputs must not trap.
- Prefix validates used against LEN(src) and writes (0, used). FALSE leaves part untouched.
  The name describes a live prefix, while StartsWith tests content.
- The four Range queries validate all input ranges against their respective argument lengths **before**
  examining content, including empty patterns and unequal lengths. FALSE preserves every output.
  TRUE writes the answer, including FALSE for inequality and -1 for absence.
- Matching and ordering follow the everyday operations. A checked search returns an index in src,
  measured from src[0], even when part.start is nonzero. An empty pattern matches at part.start.
  This lets a parser reuse an index directly in src and report diagnostics without manual rebasing.
- Check untrusted offsets against the live count too. After Prefix succeeds, ValidRange(used, start, count)
  tests a proposed field in that prefix. Array bounds alone cannot reject stale tail data.

The range record replaces pairs of neighboring integers in multi-input queries. Keep the four checked
queries because a caller may need a recoverable failure before constructing a subrange or a position
in the original input. Do not multiply every predicate into two forms. Use FindRange for containment
in a checked region and test the resulting index when the call succeeds.

## 3. Splitting and consuming

```oberon
PROCEDURE CutByte*(src: ARRAY OF BYTE; part: Range; delimiter: BYTE;
                   VAR left, right: Range): INTEGER;
PROCEDURE Take*(VAR remaining: Range; count: INTEGER; VAR taken: Range): INTEGER;
```

Expose named INTEGER outcomes Found, Missing, Ready, NeedMore and InvalidRange.
The working tree assigns Ready 0, NeedMore 1, InvalidRange 2, Found 3 and Missing 4.
Clients compare names explicitly. No operation returns a borrowed array.

| Operation | Success | Other outcomes |
|---|---|---|
| CutByte | Found splits at the first delimiter, excludes it and writes two ranges in src coordinates. Either field may be empty. | Missing on valid input without the delimiter. InvalidRange on bad coordinates. Both outputs remain unchanged. |
| Take | Ready writes the requested leading interval and advances remaining by exactly count. Taking zero succeeds without progress. | NeedMore if count exceeds valid remaining length. InvalidRange for malformed remaining or negative count. Both records remain unchanged. |

Take performs arithmetic only. Validate remaining with ValidRange(MAX, start, count) where MAX is
the maximum INTEGER. The producer establishes the original extent. Do not drive a loop solely by zero-byte takes.
Use distinct storage for output records. No operation relies on an input also serving as a writable output.

## 4. Retaining and compacting bytes

```oberon
PROCEDURE Copy*(src: ARRAY OF BYTE; start, count: INTEGER;
                VAR dst: ARRAY OF BYTE; dstStart: INTEGER): BOOLEAN;
PROCEDURE Move*(VAR data: ARRAY OF BYTE; start, count, dstStart: INTEGER): BOOLEAN;
```

Both validate the complete source and destination intervals before writing. Return FALSE without mutation
on any invalid interval. TRUE writes exactly count bytes. Even a zero count requires valid positions.
Only the destination interval may change. No terminator is added and vacated positions remain intact.
These operations share one count across both sides. Use IO.Memory.Write when short progress is acceptable.

Copy requires distinct backing storage. This is a caller precondition. Two different parameters or future
slices can still share an owner. Use Move within a single array, including exact identity, adjacency,
disjoint intervals and overlap in either direction. The result must match copying from the pre-call contents.
No temporary payload allocation is permitted. Neither operation needs to inspect old destination bytes
outside the selected source range.

## 5. Three client walkthroughs

All fragments assume declared locals and initialized outputs. Named byte constants Equals and Colon
stand for decimal 61 and 58. Parsing policy and error reporting belong to the client.

### Configuration · preserve a value before the next read

The caller has an exact four-byte portKey and separate saved storage. Preserve the live length alongside
the retained data. A failed copy leaves the previous saved length and contents intact.

```oberon
IF Bytes.Prefix(scratch, used, line)
   & (Bytes.CutByte(scratch, line, Equals, key, field) = Bytes.Found)
   & Bytes.EqualRange(scratch, key, portKey, expected, matches)
   & matches
   & Bytes.Copy(scratch, field.start, field.count, saved, 0)
THEN
  savedCount := field.count
END
```

Prepare expected once with Bytes.Prefix(portKey, LEN(portKey), expected) and check it before entering the loop. This filtering example uses short-circuit evaluation. A diagnostic parser should handle missing separators and short destinations separately. With subranges the key comparison can become
a direct Equal call on the key subrange and portKey. No array slicing syntax is assumed here.

### HTTP · preserve later colons and distinguish an empty field

```oberon
split := Bytes.CutByte(scratch, line, Colon, name, value);
IF split = Bytes.Found THEN
  emptyName := name.count = 0;
  emptyValue := value.count = 0
END
```

For `Time: 12:30` the raw value includes its leading space and the second colon. HTTP handles
optional whitespace. Missing, an empty name and an empty value remain distinct outcomes.

### Frames · retry after a short read

Here payloadSize has already been decoded and validated from the two-byte header at pending.start.
The trial record lets a caller commit both steps together. A complete zero-length frame consumes its header.

```oberon
trial := pending;
IF Bytes.Take(trial, 2, header) = Bytes.Ready THEN
  IF Bytes.Take(trial, payloadSize, candidate) = Bytes.Ready THEN
    payload := candidate;
    pending := trial
  END
END
```

The caller validates pending against live data before decoding. Consume or copy payload before moving
the tail. A successful Move changes positions. Discard the old ranges and establish a new prefix.

## 6. Cost, safety and release boundaries

- Require constant auxiliary space, no heap allocation, no retained references and no hidden payload copies.
  ValidRange, Prefix and Take are constant work. Copy and Move are linear in count. FindByte and CutByte
  scan at most the selected length. Compare and Equal inspect at most the shorter length in byte pairs.
  StartsWith and EndsWith inspect at most the pattern length.
- Find and Contains may initially use up to (n − m + 1) × m byte comparisons for a nonempty pattern of
  length m fitting an input of length n. Test repeated prefixes before using this for large adversarial
  patterns. These bounds are descriptive. Never evaluate the product in unchecked machine arithmetic.
  Comparisons may exit early and are unsuitable for secrets.
- Read-only inputs can share storage. An owner write remains visible through a read-only argument.
  Keep selected bytes initialized and stable for the operation. Never retain scratch coordinates across
  reuse or async suspension as a substitute for retained data.
- The semantics assessment reports whole-array views pending checks.
  Confirm open-array forwarding, Range assignment, name resolution of Bytes versus BYTES, exported constants,
  fresh destinations and zero-copy lowering in Oberon. Text and then subranges need their own compiler checks.
  Stored and returned views depend on later lifetime work. The examples need neither.
- Defer a separate View type, overloaded query families, allocating Split and Join, mutable borrowed cursors,
  codecs, Unicode folding and secret comparisons. Revisit only with concrete clients and a suitable contract.

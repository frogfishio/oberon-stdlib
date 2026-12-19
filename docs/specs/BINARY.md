# Binary · portable integer fields and transactional decoding

18 December 2026 · Implemented integer API · [Acceptance tests](BINARY-TESTS.md)

For managed BYTES use [checked field copying or conditional read-only binding](BYTES-INTEROP.md).

Choose the call by what the caller knows about the buffer.

| Call | Use when | Success |
|---|---|---|
| ReadU16BE(src, pos, value) | The entire input is live | TRUE advances pos by two and sets value |
| TakeU16BE(src, remaining, value) | Only a range is live or a parser may need another read | Ready consumes two bytes from remaining and sets value |
| WriteU16BE(dst, pos, value) | Writing one complete field | TRUE writes two bytes and advances pos |
| Bytes.Take(remaining, n, payload) | A decoded length describes opaque bytes | Bytes.Ready returns coordinates and advances remaining |

Keep the existing ReadU16BE, WriteU16BE, ReadU32BE and WriteU32BE signatures and behavior.
Use [Bytes.Range](BYTES.md) as the bounded cursor. It replaces the earlier unshipped Read…Until
proposal and works with Bytes.Take. There is no additional cursor or stored reference to input.

## Three client sketches

### An exact packet

```oberon
pos := 0;
IF Binary.ReadU16BE(packet, pos, version) THEN
  AcceptVersion(version)
END
```

Read checks LEN(packet). Use it on a fully initialized logical input, including a future call-scoped
subrange. It cannot detect stale bytes in unused capacity. Positions are relative to the supplied array.

### A frame split across reads

Initialize pending with Bytes.Prefix(scratch, used, pending) and handle FALSE before parsing.
For a two-byte network-order length followed by the payload, the caller can try the following
without allocating a payload buffer. Here maxPayload is a nonnegative application limit.

```oberon
trial := pending;
header := Binary.TakeU16BE(scratch, trial, size);
IF header = Binary.Ready THEN
  IF size > maxPayload THEN
    RejectFrame()
  ELSE
    body := Bytes.Take(trial, size, candidate);
    IF body = Bytes.Ready THEN
      payload := candidate;
      pending := trial
    END
  END
END
```

size, candidate and trial are private temporaries. Publish payload and pending only on success.
NeedMore leaves the original frame available for retry. At EOF, no pending bytes at a frame
boundary means clean completion. A partial header or body means truncation. An excessive length
is an immediate policy failure even when its payload has not arrived. A zero-byte body still
consumes a header. Larger-than-scratch payloads require a streaming consumer or retained storage.

Pass scratch and payload together to a consumer. Once subranges land, the same consumer can accept
a bounded open-array argument. Process or copy the payload before storage changes. A read-only
view observes owner writes. Coordinates offer no protection against reuse or compaction.

### An atomic two-field write

```oberon
IF Bytes.ValidRange(LEN(dst), pos, 6)
   & (tag >= 0) & (tag <= 65535)
   & (size >= 0) & (size <= 4294967295)
THEN
  ok := Binary.WriteU16BE(dst, pos, tag)
        & Binary.WriteU32LE(dst, pos, size)
ELSE
  ok := FALSE
END
```

All possible field failures are checked before the first store. A temporary position alone cannot
undo a write. For variable-size records, measure and validate each field, check available space by
subtraction and commit only after the full record fits. Framing and reservation policy belong to the codec. For a separate header and payload, [Buf.AppendPair](BUF.md) preflights both fragments together.

## Fixed-width interface

The following signatures show the naming rule. Expand each suffix in the table for Read, Take
and Write with the indicated value type. The declarations below are examples of the public families.

```oberon
PROCEDURE ReadU16BE*(src: ARRAY OF BYTE; VAR pos: INTEGER; VAR value: INTEGER): BOOLEAN;
PROCEDURE TakeU16BE*(src: ARRAY OF BYTE; VAR remaining: Bytes.Range;
                     VAR value: INTEGER): INTEGER;
PROCEDURE WriteU16BE*(VAR dst: ARRAY OF BYTE; VAR pos: INTEGER; value: INTEGER): BOOLEAN;

PROCEDURE ReadU64LE*(src: ARRAY OF BYTE; VAR pos: INTEGER; VAR value: UINT64): BOOLEAN;
PROCEDURE TakeU64LE*(src: ARRAY OF BYTE; VAR remaining: Bytes.Range;
                     VAR value: UINT64): INTEGER;
PROCEDURE WriteU64LE*(VAR dst: ARRAY OF BYTE; VAR pos: INTEGER; value: UINT64): BOOLEAN;
```

| Suffixes | Bytes | Oberon value | Accepted write domain |
|---|---:|---|---|
| U8 | 1 | INTEGER | 0 through 255 |
| I8 | 1 | INTEGER | -128 through 127 |
| U16BE, U16LE | 2 | INTEGER | 0 through 65535 |
| I16BE, I16LE | 2 | INTEGER | -32768 through 32767 |
| U32BE, U32LE | 4 | INTEGER | 0 through 4294967295 |
| I32BE, I32LE | 4 | INTEGER | -2147483648 through 2147483647 |
| I64BE, I64LE | 8 | INTEGER | Entire signed 64-bit range |
| U64BE, U64LE | 8 | UINT64 | 0 through 18446744073709551615 |

BE places the most significant byte first. LE reverses the byte order of the whole field.
One-byte fields have no endian suffix. Signed wire values use two's complement. Support every
byte offset, including unaligned positions. No host-native layout, padding or alignment dependency.

**Full unsigned range.** Use the language's UINT64 for all unsigned
64-bit payloads. Positions, sizes and statuses remain INTEGER. SYSTEM.VAL
preserves all 64 bits without a signed numeric conversion. For example,
`SYSTEM.VAL(UINT64, -1)` represents the largest unsigned word. A plain
INTEGER argument is a type error. Negative bit patterns inside the codec
are handled by shifts and masks, never by overflowing signed arithmetic.

Binary imports the checked SYSTEM marker from the compiler platform.
Include the matching oberon-host package when resolving any Binary client.
The module contains no OS calls and runs with the heap disabled.

## Variable-length interface

```oberon
PROCEDURE VarU64Size*(value: UINT64): INTEGER;
PROCEDURE VarI64Size*(value: INTEGER): INTEGER;
PROCEDURE TakeVarU64*(src: ARRAY OF BYTE; VAR remaining: Bytes.Range;
                      VAR value: UINT64): INTEGER;
PROCEDURE TakeVarI64*(src: ARRAY OF BYTE; VAR remaining: Bytes.Range;
                      VAR value: INTEGER): INTEGER;
PROCEDURE WriteVarU64*(VAR dst: ARRAY OF BYTE; VAR pos: INTEGER; value: UINT64): BOOLEAN;
PROCEDURE WriteVarI64*(VAR dst: ARRAY OF BYTE; VAR pos: INTEGER; value: INTEGER): BOOLEAN;
```

Use bounded Take for varints because an incomplete sequence and a malformed one need different
responses. No Boolean ReadVar aliases. Size returns 1 through 10. Every native UINT64 bit pattern is valid.
The encoded size must equal a successful writer's position delta.

- VarU64 stores the lowest seven bits first. Bit 7 means another group follows. Use the shortest
  representation, including one zero byte for zero. Stop at the first terminator. Ignore subsequent fields.
- VarI64 maps a nonnegative n to 2n and a negative n to −2n−1 mathematically, then uses VarU64.
  This is ZigZag. Thus 0, -1, 1 and -2 encode as 00, 01, 02 and 03. Avoid negating MIN,
  doubling a large signed value or constructing an out-of-range INTEGER in either direction.
- The [Protocol Buffers encoding guide](https://protobuf.dev/programming-guides/encoding/) illustrates
  the wire mapping for unsigned and ZigZag integers. Strict rejection of non-minimal encodings is a
  library decision. Do not assume all protocols impose that rule or that signed LEB128 uses ZigZag.

## Failure and progress

Read and Write return FALSE on an invalid position, insufficient bytes or an out-of-domain value.
Every failed call preserves position, outputs and all destination bytes. Successful writes change only
the selected interval. Successful reads never modify input. Caller outputs must occupy distinct storage.

Take returns named INTEGER statuses. Validate remaining against LEN(src) first using the checked
range rule. Never add unchecked start and count. No reads outside the selected interval, even if
the backing array is larger. A failure leaves both range fields and the entire output untouched.

| Status | Meaning |
|---|---|
| Ready | Set value and advance start by the encoded width, reducing count by the same amount. |
| InvalidRange | Negative start or count, or interval outside the supplied extent. |
| NeedMore | Valid range with too few bytes, including empty input or up to nine continuation bytes without a terminator. |
| Overflow | Varint byte ten has a continuation bit or a payload greater than one. Fail immediately even if more bytes exist. |
| NonCanonical | A multi-byte varint terminates with a zero payload. A terminating tenth byte of 00 also has this result. |

For fixed widths only the first three outcomes apply. For varints validate the tenth byte for overflow
before checking minimality. At most ten bytes are inspected. No skipping, resynchronization or EOF
policy is hidden in Binary. Keep Binary and Bytes status names module-qualified.

## Verification

The [native client](../../tests/binary/check.capt) exercises each
public operation with the heap disabled, both unoptimized and optimized.
See the [test matrix](BINARY-TESTS.md) for coverage and exclusions.
All operations use constant auxiliary space and bounded work per field.
The enclosing codec decides protocol length limits, checksums and EOF.
Floating-point bit patterns and schema descriptions are outside this API.

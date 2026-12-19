# Text.UTF8 · strict scalar operations

17 December 2026 · Six procedures written · Native checks pending · [Acceptance tests](UTF8-TESTS.md) · [Bytes contract](BYTES.md)

Use Valid to check a complete message, Validate to diagnose a field, and Next to read one scalar at a time.
All three accept the same byte sequences. Width and Encode cover the reverse direction.
The grammar follows [RFC 3629, section 4](https://www.rfc-editor.org/rfc/rfc3629.html#section-4).

## Public interface

```oberon
IMPORT Bytes;

PROCEDURE Valid*(src: ARRAY OF BYTE): BOOLEAN;
PROCEDURE Validate*(src: ARRAY OF BYTE; part: Bytes.Range;
                    VAR errorAt: INTEGER): INTEGER;
PROCEDURE Next*(src: ARRAY OF BYTE; VAR remaining: Bytes.Range;
                VAR scalar: INTEGER): INTEGER;
PROCEDURE Count*(src: ARRAY OF BYTE): INTEGER;
PROCEDURE Width*(scalar: INTEGER): INTEGER;
PROCEDURE Encode*(VAR dst: ARRAY OF BYTE; VAR pos: INTEGER;
                  scalar: INTEGER): INTEGER;
```

Export distinct named INTEGER statuses Ok, Done, NeedMore, Malformed, InvalidRange, InvalidScalar and NoSpace.
The working tree assigns 0 through 6 in that order. Compare named statuses. Use a local import alias such as
`UTF8 := Text.UTF8`. These signatures require no stored views, allocation or literal conversion.

### Validate a complete input or diagnose a field

```oberon
IF UTF8.Valid(packet) THEN
  Accept(packet)
END
```

Valid covers exactly LEN(src). Empty input is valid. Count returns the number of scalars, zero for empty
input and -1 for malformed or incomplete input. A successful Count already establishes validity.
Pass a whole array only when all bytes are live. For a partially filled read buffer use a checked range.

```oberon
IF Bytes.Prefix(scratch, used, line) THEN
  status := UTF8.Validate(scratch, line, errorAt)
END
```

Validate leaves part unchanged. Ok sets errorAt to -1. Malformed and NeedMore set it to the first
byte of the first failing sequence, even when a later continuation reveals the error. InvalidRange
sets errorAt to -1 because there is no valid source position. Indices start at zero in the supplied array, including when part.start is nonzero.
A future subrange argument has its own index zero. Add the original base only to nonnegative offsets.
At a known boundary such as a complete field, NeedMore means truncated input. Never read into the next field.

### Traverse a stream

```oberon
status := UTF8.Next(scratch, pending, scalar);
WHILE status = UTF8.Ok DO
  Consume(scalar);
  status := UTF8.Next(scratch, pending, scalar)
END
```

Next decodes only the leading scalar. On Ok it writes scalar, increments pending.start by the encoded
width and decrements pending.count by the same amount. Every other result preserves both outputs.

| Status | Meaning and caller action |
|---|---|
| Done | The selected range is empty. Ask the producer whether more input exists. |
| NeedMore | Every available byte is a legal prefix of one scalar. Preserve the one to three remaining bytes and fetch more. At EOF report truncation. |
| Malformed | No extension can repair this sequence. Report pending.start. A retry with identical bytes cannot progress. |
| InvalidRange | The supplied coordinates fail Bytes.ValidRange against LEN(src). Correct the caller's range. |

For a reader with a buffer of at least four bytes, compact only after NeedMore using
`Bytes.Move(scratch, pending.start, pending.count, 0)`. After success advance the stream base by the
old pending.start, reset pending.start to zero and append newly read bytes after the retained prefix.
Update the live count by the actual transfer. Check arithmetic when tracking cumulative stream offsets.
A temporary zero-byte read does not establish EOF. No decoder state points into scratch.

### Encode without partial writes

```oberon
status := UTF8.Encode(output, pos, scalar)
```

Width returns 1 through 4 for a Unicode scalar and -1 otherwise. Encode checks, in order, that pos lies
in 0 through LEN(dst), scalar has valid Width, and the available capacity covers that width.
Failures return InvalidRange, InvalidScalar or NoSpace respectively. All preserve pos and the entire array.
On Ok write the shortest encoding at pos and advance by Width. Preserve every other byte. No terminator
is appended. This cursor follows Binary's advancing writes and allows several appends to one buffer.

## Strict decoding rules

A scalar is an INTEGER in U+0000 through U+10FFFF excluding U+D800 through U+DFFF.
Read the first byte, then check each available continuation in order. Any disallowed byte takes precedence
over needing more bytes for that same scalar. Stop inspecting at the selected boundary.

| Lead byte in hex | Second byte | Further bytes |
|---|---|---|
| 00–7F | None | None |
| C2–DF | 80–BF | None |
| E0 | A0–BF | One 80–BF |
| E1–EC or EE–EF | 80–BF | One 80–BF |
| ED | 80–9F | One 80–BF |
| F0 | 90–BF | Two 80–BF |
| F1–F3 | 80–BF | Two 80–BF |
| F4 | 80–8F | Two 80–BF |

Every other lead is malformed. Zero, U+FEFF, U+FFFD and noncharacters such as U+FFFF are ordinary
valid scalars. Never strip a BOM, stop at NUL, normalize, silently substitute or guess a legacy encoding.
A decomposed letter and combining mark count as two scalars. Grapheme segmentation, normalization and
locale behavior belong in the Unicode package. Protocols may impose narrower rules.

## Design and release checks

Use INTEGER for scalars until the full CHAR domain and conversion semantics are confirmed.
Keep one strict decoder behind Valid, Validate, Count and Next. Range validation precedes all reads.
Every query uses constant extra space. Next, Width and Encode do bounded work on at most four bytes.
Whole-input scans are linear. No hidden allocator, retained aliases or payload copies.
Confirm imports, scalar outputs, record passing, permission checks and initialized-prefix behavior on
the new toolchain. Repeat the whole-input tests on call-scoped subranges when available.

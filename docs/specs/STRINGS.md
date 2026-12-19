# Text.Strings · terminated CHAR buffers

**Compatibility surface.** Preserve all ten existing procedures. No additions are planned for the next release. The 14 additional procedures and their Part and Scanner types are deferred. For STRING use [Text](TEXT.md). See the [selection guide](TEXT-GUIDE.md).

16 December 2026 · API candidate and [acceptance tests](STRINGS-TESTS.md) · Design only

The first test of a string library is whether a caller can search, split and transform text without
tracking terminators, guessing index units or writing a loop for every delimiter. Keep the ten existing
array procedures compatible. Keep the value-oriented design
separate from the CHAR array API. **STRING is a first-class text object.** It is distinct from ARRAY OF CHAR and ARRAY OF BYTE. The language designer’s clarification takes precedence over draft §5.2 here.

## String literal extensions

UTF-8 is the default. `"hello world"` and `"hello world"::utf8` are equivalent. Oberon-07z uses the form `"text"::extension` to select a representation explicitly.

```oberon
"hello world"::utf8
"hello world"::cstr
```

The extension follows the closing quote. The characters in `"::"` alone are ordinary string content.
Prefer plain UTF-8 literals in everyday examples. Use `::utf8` to emphasize the encoding and `::cstr` to request the C string form.
Plain and utf8 literals produce STRING. cstr produces a distinct CSTRING. Section 6 specifies
chars and bytes as unterminated arrays, outside the initial registry. See the [literal checks](STRINGS-TESTS.md#literal-extensions).

## Three CHAR examples including deferred operations

The following fragments sketch proposed calls with declared locals, initialized outputs and
`IMPORT S := Text.Strings`. Quoted arguments below are shorthand for prepared CHAR arrays. Use explicit CHAR array fixtures for these procedures. They do not define the STRING object API.

### Read a setting without losing the second equals sign

```oberon
IF S.Cut(line, "=", key, field) THEN
  IF S.EqualPart(line, key, "port") THEN
    n := S.Substr(line, field.start, field.count, digits)
  END
END
```

Cut splits once. For `port=9000` it produces (0,4) and (5,4). For `token=a=b` the value is
`a=b`. For `port=` the value is empty. A missing delimiter leaves both outputs alone.
EqualPart lets a caller recognize a key without allocating a second string. If n is negative the
destination still contains its previous contents. Only use digits after success. For an actual TOML
document use a grammar-aware parser. This example is a simple delimiter format.

### Check a file name

```oberon
IF S.EndsWith(name, ".ob") & ~S.StartsWith(name, ".") THEN
  dot := S.LastIndex(name, ".")
END
```

Names are compared exactly. A caller looking for a case-insensitive ASCII command can use
`S.EqualFoldASCII(command, "help")`. No temporary lowercase copy is needed. Path rules belong to Path.

### Iterate a list, including empty fields

```oberon
S.Fields(line, scan);
WHILE S.NextField(line, ",", scan, item) DO
  ProcessField(line, item)
END
```

The input `a,,b,` yields four fields including the empty final field. No list, heap or retained pointer
is needed. The procedure advances even on an empty field. Use a CSV parser for quoting and escaping.
The separator is a nonempty literal sequence, so `"::"` works as well as a single character.

## Public surface for CHAR arrays

These are interface sketches. The existing ten names retain their parameter order and return conventions.
The first group already exists in the stdlib source.

```oberon
PROCEDURE Length*(src: ARRAY OF CHAR): INTEGER;
PROCEDURE CharAt*(src: ARRAY OF CHAR; index: INTEGER; VAR value: CHAR): BOOLEAN;
PROCEDURE Substr*(src: ARRAY OF CHAR; start, count: INTEGER; VAR dst: ARRAY OF CHAR): INTEGER;
PROCEDURE Trim*(src: ARRAY OF CHAR; VAR dst: ARRAY OF CHAR): INTEGER;
PROCEDURE TrimLeft*(src: ARRAY OF CHAR; VAR dst: ARRAY OF CHAR): INTEGER;
PROCEDURE TrimRight*(src: ARRAY OF CHAR; VAR dst: ARRAY OF CHAR): INTEGER;
PROCEDURE Concat*(left, right: ARRAY OF CHAR; VAR dst: ARRAY OF CHAR): INTEGER;
PROCEDURE Find*(src, needle: ARRAY OF CHAR): INTEGER;
PROCEDURE StartsWith*(src, prefix: ARRAY OF CHAR): BOOLEAN;
PROCEDURE EndsWith*(src, suffix: ARRAY OF CHAR): BOOLEAN;
```

### Deferred queries

```oberon
PROCEDURE IsEmpty*(src: ARRAY OF CHAR): BOOLEAN;
PROCEDURE IsBlank*(src: ARRAY OF CHAR): BOOLEAN;
PROCEDURE Equal*(a, b: ARRAY OF CHAR): BOOLEAN;
PROCEDURE EqualFoldASCII*(a, b: ARRAY OF CHAR): BOOLEAN;
PROCEDURE Compare*(a, b: ARRAY OF CHAR): INTEGER;
PROCEDURE Contains*(src, needle: ARRAY OF CHAR): BOOLEAN;
PROCEDURE FindFrom*(src, needle: ARRAY OF CHAR; start: INTEGER): INTEGER;
PROCEDURE LastIndex*(src, needle: ARRAY OF CHAR): INTEGER;
PROCEDURE Count*(src, needle: ARRAY OF CHAR): INTEGER;
```

| Operation | Decision |
|---|---|
| Length, CharAt | Count CHAR elements before the first 0X or array end. Index from zero. Negative or out-of-text indices fail and preserve value. Repeated CharAt can rescan the prefix. For traversal compute Length once and iterate the live elements. |
| IsEmpty, IsBlank | Empty means length zero. Blank means every character is ASCII whitespace, including the empty case. Use 09X through 0DX and 20X consistently with Text.ASCII.IsSpace and Trim. |
| Equal, Compare | Exact ordinal comparison by ORD, including case. Return -1, 0 or 1 from Compare. A proper prefix sorts first. No collation or normalization. |
| EqualFoldASCII | Fold only A–Z against a–z. Other elements must match exactly. This is for ASCII identifiers and protocols. |
| Find, FindFrom | First complete match, or -1. FindFrom includes start and returns an index in src. Invalid start returns -1. An empty needle matches at every valid boundary, including Length. |
| LastIndex | Greatest matching start, allowing overlapping candidates. Empty needle returns Length. Absence returns -1. |
| Contains, StartsWith, EndsWith | Exact sequence matching. All three accept an empty pattern as a match. Contains agrees with Find ≥ 0. |
| Count | Count non-overlapping matches from left to right. An empty needle returns 0. This operation counts occurrences, while Length counts CHAR elements. |

### Deferred fields and transformations

```oberon
TYPE Part* = RECORD start*, count*: INTEGER END;
     Scanner* = RECORD pos, limit: INTEGER END;

PROCEDURE Cut*(src, separator: ARRAY OF CHAR; VAR left, right: Part): BOOLEAN;
PROCEDURE Fields*(src: ARRAY OF CHAR; VAR scan: Scanner);
PROCEDURE NextField*(src, separator: ARRAY OF CHAR; VAR scan: Scanner;
                     VAR field: Part): BOOLEAN;
PROCEDURE EqualPart*(src: ARRAY OF CHAR; part: Part; text: ARRAY OF CHAR): BOOLEAN;
PROCEDURE Replace*(src, old, replacement: ARRAY OF CHAR; VAR dst: ARRAY OF CHAR): INTEGER;
```

Part contains CHAR coordinates. Keep it distinct from Bytes.Range, whose units are bytes.
A Part holds no reference, cannot guarantee the input is unchanged and must be discarded after scratch reuse.
A field can be copied with Substr or, once supported, passed as a call-scoped subrange. No returned view is required.

| Operation | Decision |
|---|---|
| Cut | First nonempty separator only. Omit it from both fields. Preserve empty sides. If absent or the separator is empty, return FALSE and preserve both distinct output records. |
| Fields | Initialize or restart scan with private pos 0 and limit Length(src). Retain only coordinates. Keep src unchanged and use the same source for the lifetime of the scan. Restart after any edit or refill. |
| NextField | Success writes the field and advances past the entire separator. When no separator remains, emit the final field once and mark the scanner exhausted. Even empty input emits one empty field. On exhaustion, an empty separator or a stored limit beyond LEN(src), return FALSE with both outputs unchanged. An empty separator can be retried with a valid one. |
| EqualPart | TRUE only for a valid part equal to the entire text argument. Invalid coordinates or a range crossing 0X give FALSE without trapping. Use only as a predicate. |
| Substr | Exact range. Permit an empty substring at Length. Reject negative inputs, overrun and insufficient destination space. |
| Trim, TrimLeft, TrimRight | Remove only the requested outer runs of ASCII whitespace. Preserve all internal characters. |
| Concat | Write left then right. An empty operand is valid. |
| Replace | Replace every left-to-right non-overlapping match. An empty replacement deletes matches. No match copies src. An empty old argument fails with -1. Never rescan inserted text. |

All destination procedures return the number of characters written excluding the final 0X, or -1 on
failure. Preflight the complete output including the terminator. Check growth against remaining capacity
before adding sizes. No partial output, no writes beyond the terminator and no reads beyond the
logical end of input. For a valid empty output reserve one CHAR for 0X.
Require separate output storage for Replace. Existing forward-copy trims and Substr and the backward
right-operand copy in Concat are candidates for whole-array in-place use. Verify compiler alias rules
before promising those cases. Do not assume arbitrary overlapping subranges work.

### Costs and two traps to avoid

All CHAR operations target constant extra space and no heap allocation. Queries can stop early.
FindFrom returns an absolute index, so subsequent searches can resume directly. Fields measures the input once. NextField must check the scanner bounds against LEN(src) before indexing
and search only from the saved position. Traversing a line with a fixed one-character separator should take
linear total work. A scanner cannot detect substitution of another same-sized array or edits to its input.
Call Fields again on reuse. Keep scanner fields private and confirm the language supports this across modules.
Bytes and IO.Lines remain the bounded interfaces for arbitrary streams.

Use Text.ASCII.Lower and Upper for array case conversion, Text.Parse.Integer for checked decimal input,
and Text.Format.Integer for output. Keep those names discoverable in the Strings documentation.
Unicode case folding, grapheme boundaries and normalization belong in the Unicode package.

## Immutable text design gate

For managed STRING values use the [Text proposal](TEXT.md) and [acceptance cases](TEXT-TESTS.md).

The approved sequence is whole arrays, text, subranges, allocation.
An incoming read-only byte-array literal does not by itself establish a CHAR array or immutable value ABI.
Do not silently bind a UTF-8 byte length to Length or pass a byte offset to CharAt.

Design the primary text API around STRING objects. The existing terminated CHAR array operations
remain a separate buffer API. Plain and explicit utf8 literals produce STRING objects. UTF-8 describes
the default text encoding. It does not specify object layout. Treat encoding, indexing, length, slicing
and conversion to arrays as distinct contracts. Do not infer any of them from CHAR array behavior.
Draft §5.2 needs reconciliation before using its sequence model to settle these questions.

Before adding Split returning a collection or Join accepting one, verify collection representation and
allocation limits. Test direct literals, a multibyte key, embedded NUL and a retained field after scratch
reuse before publishing a value API. No example above depends on a stored view.

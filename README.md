# oberon-stdlib

The standard library for Oberon-07z, an Oberon-07 dialect that is simpler than Rust and
unconditionally safe: integer overflow, out-of-range indexes and stores, and misuse of storage
all trap instead of producing undefined behaviour.

This is version 0.1. It is small on purpose. It holds only the modules that can be written in
the language as it is defined today, without guessing at parts of the definition that are still
open. Modules that need the operating system, or storage whose size is chosen at run time, come
later (see [Not here yet](#not-here-yet)).

## Install

```sh
gritpack add @oberon/stdlib
```

Then import the modules you need:

```oberon
MODULE Hello;
IMPORT Fmt := IO.Fmt, Binary;
VAR buf: ARRAY 20 OF BYTE; n, pos: INTEGER; ok: BOOLEAN;
BEGIN
  n := Fmt.Decimal(buf, -42);            (* buf holds "-42", n = 3 *)
  pos := 0;
  ok := Binary.WriteU16BE(buf, pos, 513)  (* buf[0] = 2, buf[1] = 1, pos = 2 *)
END Hello.
```

## Modules

| Module | What it provides |
|---|---|
| `Binary` | Big-endian unsigned integers in byte arrays: `ReadU16BE`, `WriteU16BE`, `ReadU32BE`, `WriteU32BE`. Each reads or writes at a cursor and advances it only on success. |
| `IO.Fmt` | ASCII output into byte arrays: `Decimal` (any INTEGER, including the minimum), `HexByte`, and hexdump rows (`HexRow`, `HexPrefix`). |
| `IO.Memory` | Reading from and writing to caller-owned byte arrays at an explicit cursor. Source and destination may be the same array. |
| `Text.ASCII` | Classification (`IsAlpha`, `IsDigit`, `IsSpace`) and ASCII case conversion (`Lower`, `Upper`). |
| `Text.Strings` | Operations on 0X-terminated `ARRAY OF CHAR`: `Length`, `CharAt`, `Substr`, `Trim`, `TrimLeft`, `TrimRight`, `Concat`, `Find`, `StartsWith`, `EndsWith`. |
| `Text.Format` | `Integer` writes an INTEGER as decimal text into an `ARRAY OF CHAR`. |
| `Text.Parse` | Decimal INTEGER parsing from characters (`Integer`) or ASCII bytes (`IntegerBytes`, `IntegerBytesPrefix`), with a status and the position where parsing stopped. |

## Conventions

Every operation states what happens when it cannot do its job, and a failed operation leaves its
destination and cursor exactly as they were. A procedure that produces output returns the number
of bytes or characters it wrote, or -1 when the destination is too small or an argument is out
of range. A procedure that reads at a cursor returns `TRUE` and advances the cursor, or returns
`FALSE` and leaves it alone. Parsers return a status (`0` for success) and the index where they
stopped, so a caller can tell an empty number, a stray character and an overflow apart.

The library holds no hidden state and allocates nothing. Callers own every array, and decide how
large it is and how long it lives.

`INTEGER` is 64-bit two's complement in Oberon-07z, so there is no `LONGINT`. Where an earlier
Oberon library needed `LONGINT` (32-bit unsigned values, the full integer range), these modules
use `INTEGER`.

## Not here yet

- **Console, files, directories, network, clock and process arguments.** In Oberon-07z these are
  intrinsics reached through standard modules, never foreign C functions. The names and
  signatures of those modules are not decided yet.
- **Byte buffers and storage that grows.** Oberon-07z decides memory with `NEW` and a checked
  `FREE`, but a mutable buffer whose length is chosen at run time is still open.
- **Text on the `STRING` and `BYTES` types.** Oberon-07z has immutable `STRING` and `BYTES`
  values. The text modules here still work on character and byte arrays; operations on the
  value types are planned.

## Status of checking

There is no complete Oberon-07z compiler yet. Every source file here is checked with the
Oberon-07z language pack's front end, which reads it and produces its semantic graph. Type
checking, name resolution across modules and code generation are not checked yet.

## Licence

MIT. See [LICENSE](LICENSE).

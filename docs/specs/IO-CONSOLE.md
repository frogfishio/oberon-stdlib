# IO.Console · standard streams

17 December 2026 · Implemented with scripted providers · [Acceptance cases](IO-CONSOLE-TESTS.md) · [Process](PROCESS.md)

A command should be easy to use in a pipeline. Write its result to stdout,
send diagnostics to stderr and return a status from Main.main. Both streams
may be redirected. The same calls work without an interactive terminal.

## Everyday output

```oberon
MODULE Main;
IMPORT IO, C := IO.Console;
PROCEDURE main*(): INTEGER;
VAR code: INTEGER;
BEGIN
  code := 0;
  IF C.PrintLine("hello, café") # IO.Ok THEN code := 1 END;
  RETURN code
END main;
END Main.
```

The public calls below run against scripted Oberon providers.

## Public interface

```oberon
CONST Stdout* = 1; Stderr* = 2;

PROCEDURE Print*(value: STRING): INTEGER;
PROCEDURE PrintLine*(value: STRING): INTEGER;
PROCEDURE ErrorLine*(value: STRING): INTEGER;

PROCEDURE ReadSome*(VAR dst: ARRAY OF BYTE;
                    start, count: INTEGER; VAR n: INTEGER): INTEGER;
PROCEDURE WriteSome*(output: INTEGER; src: ARRAY OF BYTE;
                     start, count: INTEGER; VAR n: INTEGER): INTEGER;
PROCEDURE WriteAllRange*(output: INTEGER; src: ARRAY OF BYTE;
                         part: Bytes.Range; VAR sent: INTEGER): INTEGER;
```

All results belong to IO. Stdout and Stderr are selectors private to this
API in meaning. They confer no access to arbitrary file descriptors. Input
always comes from stdin. There is no initialization step or Close.

### Text for a command

| Call | Destination | Exact bytes |
|---|---|---|
| Print(value) | stdout | Text.Encode(value) |
| PrintLine(value) | stdout | Text.Encode(value) followed by one 0AH |
| ErrorLine(value) | stderr | Text.Encode(value) followed by one 0AH |

An empty Print succeeds without touching the host. An empty line emits
one LF. Preserve embedded NUL, CR, LF and Unicode spelling. Never trim,
normalize, add a BOM, interpret formatting tokens or translate line endings.
Use Text.FromInt, Text.Builder or ordinary STRING composition before output.

**These three calls are for commands that stop on output failure.** They
complete short successful writes and return the first stop. A prefix,
possibly inside a UTF-8 scalar, can already have escaped. Never replay the
message automatically or try to finish the line after a stop. A failed
diagnostic must not replace a previous application error.

This is a deliberate convenience layer over the [transfer contract](IO.md#primitive-contract).
It returns status alone. For resumable output, keep the encoded bytes and
use WriteAllRange with an explicit cursor. Every byte transfer reports its
confirmed progress. No global last count or last error is exposed.

The implementation encodes complete scalars into 512 bytes of scratch
and drains each live prefix before reusing the buffer. It sends LF only
after the payload succeeds. No library
buffer survives the call. Successful completion means the host accepted
all bytes. It does not guarantee visibility to another process, durability,
or non-interleaving with other writers. No separate Flush is needed for
this unbuffered interface.

### Binary input and resumable output

ReadSome and WriteSome follow [IO](IO.md#primitive-contract). Offsets and
counts are bytes. Only an accepted read prefix changes the destination.
A short read is ordinary progress. A positive read returns End only when
the input ends. The caller can feed the live range into [IO.Lines](IO-LINES.md)
and signal final input only on End. There is no second reader silently
holding bytes that a raw read should receive.

For output, validate the selector first. Unknown values return IO.Failed
and zero progress with no host access. Then validate the range before
checking stream state. A valid zero request succeeds without host access,
even after a terminal stop. InvalidRange and a bad selector never poison
a stream. No data outside the selected range may be offered.

```oberon
status := C.WriteAllRange(C.Stdout, data, pending, sent);
pending.start := pending.start + sent;
pending.count := pending.count - sent
```

The example assumes a validated pending range. On WouldBlock, wait for
readiness outside this module, then offer only the remainder. No spin.
On NoSpace, retry only after the destination can accept more. A command
without a readiness policy may return failure. A failed pipe must never
terminate the process before the caller can handle the error.

| Event on a positive request | Required behavior |
|---|---|
| Short success | One primitive returns the actual count. WriteAllRange continues on the suffix only. |
| Last byte accepted | Return Ok immediately without another write or flush. |
| End, Closed or Failed | Latch on that direction. Stdout failure does not disable stderr. |
| WouldBlock or output NoSpace | Return immediately with progress so far. Recheck on a later request. |
| Ok with zero progress | Latch NoProgress and do not loop. |
| Invalid count, stop with bytes or direction mismatch | Latch ProviderError. Exclude the faulty count from confirmed progress. |

These states belong to the process streams. They are shared across imports.
Use one I/O abstraction per stream. Mixing raw Host operations with Console
on the same stream has no ordering guarantee. No stream ownership, stored
caller references, implicit reopening, terminal styling, prompts, passwords,
option parsing or line editing in this first surface.

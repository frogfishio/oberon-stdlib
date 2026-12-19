# Specifications

Contracts and acceptance cases for the modules in this library. Each specification has a `-TESTS` companion where one exists. Run the suites with `bosun` as described in the [README](../../README.md#running-the-tests).

| Specification | Acceptance cases | Description |
|---|---|---|
| [ARENA](ARENA.md) | [ARENA-TESTS](ARENA-TESTS.md) | Bounded temporary byte storage: many byte fields that expire together under one byte budget, with Mark and Rewind. |
| [BINARY](BINARY.md) | [BINARY-TESTS](BINARY-TESTS.md) | Portable integer fields and transactional decoding over byte arrays. |
| [BITS](BITS.md) | [BITS-TESTS](BITS-TESTS.md) | 64-bit bit operations on INTEGER words, with checked calls that leave the destination unchanged on failure. |
| [BUF](BUF.md) | [BUF-TESTS](BUF-TESTS.md) | Bounded byte construction in a caller-owned array; each append fits in full or changes nothing. |
| [BYTES-INTEROP](BYTES-INTEROP.md) | [BYTES-INTEROP-TESTS](BYTES-INTEROP-TESTS.md) | Immutable BYTES values and live buffers: checked copying, snapshots and read-only binding. |
| [BYTES](BYTES.md) | [BYTES-TESTS](BYTES-TESTS.md) | Array operations on bytes: ranges, copies and snapshots over ordinary open arrays. |
| [CONVERSIONS](CONVERSIONS.md) | [CONVERSIONS-TESTS](CONVERSIONS-TESTS.md) | Text.Parse and Text.Format: scalar conversions with a documented spelling and first-error reporting. |
| [CONVERSIONS-REAL](CONVERSIONS-REAL.md) | — | Text.Real: binary64 conversions with correctly rounded parsing and shortest round-trip formatting. |
| [FILES-OPERATIONS](FILES-OPERATIONS.md) | — | IO.Files management operations (1.0 plan section 5): implemented, or waiting for a named host binding. |
| [IO-BUFFERED](IO-BUFFERED.md) | — | IO.Buffered: a ring buffer over caller-owned storage with no allocation or hidden I/O. |
| [IO-CONSOLE](IO-CONSOLE.md) | [IO-CONSOLE-TESTS](IO-CONSOLE-TESTS.md) | IO.Console: standard streams for commands that work in pipelines. |
| [IO-DIRECTORIES](IO-DIRECTORIES.md) | [IO-DIRECTORIES-TESTS](IO-DIRECTORIES-TESTS.md) | IO.Directories: listing and bounded traversal of directories. |
| [IO-FILES](IO-FILES.md) | [IO-FILES-TESTS](IO-FILES-TESTS.md) | IO.Files: regular files, streaming reads, bounded loading and replacement. |
| [IO-LINES](IO-LINES.md) | [IO-LINES-TESTS](IO-LINES-TESTS.md) | IO.Lines: bounded streaming line reader over arbitrary byte chunks. |
| [IO-LINES-TEXT](IO-LINES-TEXT.md) | [IO-LINES-TEXT-TESTS](IO-LINES-TEXT-TESTS.md) | IO.Lines NextText: reading complete, strictly decoded STRING values line by line. |
| [IO](IO.md) | [IO-TESTS](IO-TESTS.md) | Readers and writers: the common IO contract and status conventions. |
| [IO-TRANSFER](IO-TRANSFER.md) | [IO-TRANSFER-TESTS](IO-TRANSFER-TESTS.md) | IO.Transfer: one exact-transfer algorithm for every provider. |
| [MATH](MATH.md) | [MATH-TESTS](MATH-TESTS.md) | Math: checked arithmetic that leaves the destination unchanged on failure, plus elementary functions. |
| [NET-IP](NET-IP.md) | [NET-IP-TESTS](NET-IP-TESTS.md) | Net.IP: opaque, copyable address, endpoint and prefix values with parsing and formatting. |
| [NET-TCP](NET-TCP.md) | [NET-TCP-TESTS](NET-TCP-TESTS.md) | Net.TCP: Linux nonblocking TCP over Net.IP. |
| [NET-UDP](NET-UDP.md) | — | Net.UDP: UDP sockets over the checked Host.UDP binding. |
| [PATH](PATH.md) | [PATH-TESTS](PATH-TESTS.md) | Path: lexical operations on STRING paths, with POSIX and Windows flavors chosen explicitly. |
| [PROCESS-CHILDREN](PROCESS-CHILDREN.md) | [PROCESS-CHILDREN-TESTS](PROCESS-CHILDREN-TESTS.md) | Process.Children: launch, wait, cancel and reap one child program. |
| [PROCESS](PROCESS.md) | [PROCESS-TESTS](PROCESS-TESTS.md) | Process: program arguments, invocation name and environment. |
| [RANDOM](RANDOM.md) | [RANDOM-TESTS](RANDOM-TESTS.md) | Random: repeatable pseudorandom streams for simulations and tests (not for secrets). |
| [STRINGS](STRINGS.md) | [STRINGS-TESTS](STRINGS-TESTS.md) | Text.Strings: terminated CHAR buffers; the existing ten procedures stay compatible. |
| [TEXT-BUILDER](TEXT-BUILDER.md) | [TEXT-BUILDER-TESTS](TEXT-BUILDER-TESTS.md) | Text.Builder: incremental STRING construction under a chosen byte limit. |
| [TEXT-EVERYDAY](TEXT-EVERYDAY.md) | — | Everyday text operations: four small operations and one line scanner, with the rejected candidates. |
| [TEXT-FMT](TEXT-FMT.md) | [TEXT-FMT-TESTS](TEXT-FMT-TESTS.md) | Text.Fmt: formatted fields with width, alignment and precision (deferred). |
| [TEXT-GUIDE](TEXT-GUIDE.md) | [TEXT-GUIDE-TESTS](TEXT-GUIDE-TESTS.md) | Choosing a text API: which text module to use for which data. |
| [TEXT](TEXT.md) | [TEXT-TESTS](TEXT-TESTS.md) | Text: everyday operations on immutable STRING objects. |
| [TIME](TIME.md) | [TIME-TESTS](TIME-TESTS.md) | Time: monotonic Instant, Duration, wall Timestamp and an injectable Clock. |
| [UTF8](UTF8.md) | [UTF8-TESTS](UTF8-TESTS.md) | Text.UTF8: strict scalar operations (Valid, Validate, Next, Width, Encode). |

CONVERSIONS-REAL has no companion of its own; its cases are in [CONVERSIONS-REAL](CONVERSIONS-REAL.md#acceptance-cases).

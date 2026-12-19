# IO.Lines · NextText acceptance cases

17 December 2026 · [Convenience API](IO-LINES-TEXT.md) · [Framing cases](IO-LINES-TESTS.md)

Use independent importing clients and compare named statuses. Seed the STRING output with "keep".
On every step record the Boolean, output, Status, Number and ErrorAt. Only Ready returns TRUE.
Every FALSE preserves the previous STRING. ErrorAt defaults to -1 except for the two line errors.
Repeat each diagnostic query and verify no source progress. Run every applicable case against
IO.Memory.Lines and a scripted adapter with the same loop body. Use exact byte fixtures for bad UTF-8.

## Application behavior

| ID | Probe | Expected |
|---|---|---|
| N01 | Fresh reader, then Init with empty BYTES | Inactive with number 0, then Start with 0. NextText returns End with 0 repeatedly. |
| N02 | Encode "name=café\r\nport=443" and run the simple loop | Ready 1 "name=café", Ready 2 "port=443", End 2. Two Process calls. |
| N03 | LF, CRLF, LF | Three TRUE returns with empty STRING, then End 3. |
| N04 | Bytes 61 00 62 0D at EOF | Four scalars including embedded NUL and a final CR. End 1 follows. |
| N05 | EF BB BF 61 0A | Preserve U+FEFF and a. No implicit BOM stripping. |
| N06 | Save the first value from "longer\nx\n", overwrite caller's source variable after Init, read again and Clear | Results remain longer and x. Reader returns Inactive with 0 and -1. No stale suffix. |
| N07 | Reinitialize during buffered read-ahead from "a\nb\n" with source "c" | Old b disappears. Status Start with number 0, then Ready 1 c. Saved a survives. |
| N08 | Interleave two readers over the same immutable BYTES | Each starts at line 1. Clearing one leaves the other usable. |
| N09 | Introduce invalid input after one valid line in the simple WHILE loop | Loop stops with the original error visible. Process never sees the previous value a second time. |

## Boundaries and recovery

| ID | Probe | Expected |
|---|---|---|
| N10 | 511 x bytes then CR, LF and y | CR at last byte of first 512-byte fill. Ready 1 with 511 x, Ready 2 y, End 2. |
| N11 | 511 x bytes followed by F0 9F 99 82 and LF | Ready 1 with 512 scalars and 515 bytes. No decoding of an incomplete chunk. |
| N12 | Memory and file replay with 4095, 4096 and 4097 x each followed by CRLF, then 4096 y at EOF | Ready, Ready, TooLong once at 4096, Ready and End. Saved text survives. Also test 8192-byte caller scratch with split CRLF, oversized input and a valid successor. |
| N13 | 4,095 x followed by C3 A9, LF and z | TooLong 1 at 4096, Ready 2 z, End 2. Length is in bytes. |
| N14 | 4,096 x followed by bare CR at EOF | TooLong 1 at 4096 once, then End 1. |
| N15 | 61 E2 82 0A FF 0A 7A 0A | InvalidUTF8 1 at 1, InvalidUTF8 2 at 0, Ready 3 z, End 3. |
| N16 | 61 C3 28 0D 0A 62 E2 82 at EOF | InvalidUTF8 at offset 1 on each line. Second failure is truncated final input. |
| N17 | FF then 4,096 x, LF, "ok" and LF | Only TooLong 1 at 4096 for the bad line. No UTF-8 error during discard. Ready 2 ok. |
| N18 | "a\n", one million x, LF, FF, LF, "b\n" | Recovering loop processes lines 1 and 4, reports TooLong 2 and InvalidUTF8 3, then End 4. |
| N19 | After TooLong, Init a new document before draining the old line | First line of new document delivered as number 1. No previous discard state. |

## Concrete stream adapter and lifecycle

| ID | Script or probe | Expected |
|---|---|---|
| N20 | Read "a\r", WouldBlock, read "\nb\n", End | WouldBlock 0, Ready 1 a, Ready 2 b without refill, End 2. Four provider calls. |
| N21 | Read C3, WouldBlock twice, read A9 0A, End | One stop per WouldBlock, no internal retry. Ready 1 é after readiness. |
| N22 | Read 4,097 x across positive transfers, WouldBlock, read "x\nok\n", End | TooLong 1 at 4096, WouldBlock 1 at -1, Ready 2 ok. No repeated warning. |
| N23 | Supply "ok\npartial", then each of IO.Failed, Closed, ProviderError and NoProgress in separate runs | Ready 1 ok, ReadError 1 carrying the original ReadStatus. Repeated calls do no I/O. No partial result. |
| N24 | Deliver "a\nb\n" before a latched IO.Failed | Both lines arrive before the error. Provider detail remains available until close. |
| N25 | Reduced line counter maximum 2 with "a\nb\nc\n" | Ready twice then stable NumberOverflow 2. No wrapped result or repeated read. |
| N26 | File Open fails, succeeds on an empty file, or succeeds and processing stops early | No Close after failed acquisition. Exactly one Close after each success. No path creation or truncation. |
| N27 | Inject both a read error and a close error | Capture the original read status first. Report both outcomes independently. No blind second close. |
| N28 | Recompile the same loop using the file alias after file support lands | Identical text, errors, offsets and line numbers for N02, N12, N15 and N18. Only setup and cleanup differ. |
| N29 | Copy after reading the first of three buffered lines in memory and file clients | Memory copies advance independently. Admitted file aliases deliver only one shared sequence. |

Repeat [scanner conformance](IO-LINES-TESTS.md) separately for pending ranges and early error timing.
Measure retained source, fixed working storage and live STRING results separately. Record compiler,
runtime, target, read sizes and fixture type. Scripted model results cannot establish native behavior.

## Native evidence · 17 December 2026

Run `bosun lines` at the repository root (arguments as in the [README](../../README.md#running-the-tests)). The default arena build passed N01–N25 and the memory
part of N29 on Linux x86-64. The [Linux file replay](IO-FILES-TESTS.md#native-read-profile) covers N26–N29 with a test-only OS binding.
The compiler SHA-256 was
`3e071f00a6fd262c316d24da3119cf70d170b0efd7eaefb1ba385d4faed52fc8`,
with runtime archive SHA-256
`557e194435ef14c2229f1550dd8bef2c636d9f3538e49acecdcf1fc7607cb51d`.

Managed.ob ran against IO.Memory.Lines (512-byte fills) and again against
a scripted provider (127-byte fills) by changing the import in a temporary
workspace. Both use 4096-byte payload scratch. Interruptions.ob injects
pauses and named test-only transport failures. Bounded.ob checks scratch
reuse, sealed suffixes, malformed lines and a result returned after local
arrays leave scope. Overflow.ob runs in a disposable copy with the scanner
counter maximum reduced to two. No test hooks ship in the library.

A separate warmed heap probe used the runtime statistics hook with
`longer\nx\n`. Relative to the 240-byte baseline, an empty Reader used
111,168 heap bytes on this runtime, including the aggregate representation
of 4,608 logical buffer bytes. Holding the nine-byte source added 128 bytes.
The two STRING results added 208 bytes. Clear released the 128-byte source
while both results remained usable. After reader scope exit only "longer"
remained, costing 112 bytes. Releasing it returned usage to baseline with
zero live records. These figures depend on the compiler and allocator.

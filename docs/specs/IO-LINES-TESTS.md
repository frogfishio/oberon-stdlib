# IO.Lines · acceptance cases

17 December 2026 · [Scanner contract](IO-LINES.md) · Byte scanner and public client written

Use independent importing clients. Quoted strings denote exact UTF-8 fixture bytes with escapes.
A slash between quoted strings marks a chunk boundary. Supply only live ranges. Unless specified,
provide sufficient scratch and finish with empty final input. Call Next repeatedly on remaining
input until NeedInput or End. Compare against a second run marking the last chunk final directly.

Record each status, pending range, number, ending, exact payload and upstream request. Seed line
with recognizable old values. Require unchanged metadata except on Ready and TooLong. TooLong has
empty part and Unknown ending. For Ready require start zero and exact byte count. Check source
guards and scratch bounds. Repeat with poisoned tails and with fresh output storage when supported.
Do not inspect uninitialized bytes. Numbers below advance once per physical line, including errors.

## Delimiters, EOF and read-ahead

| ID | Input or action | Expected |
|---|---|---|
| L01 | Empty nonfinal input twice, empty final input twice | NeedInput twice then End twice. No line or read from the input array. |
| L02 | `"\n\r\n\n"` | Three empty lines numbered 1, 2, 3 with LF, CRLF, LF. No fourth event. |
| L03 | `"a\r" / "\nb\n"` | NeedInput, then a with CRLF leaving b and LF unread. Next returns b with LF. |
| L04 | `"a\rb\r\r\n"` | One CRLF line containing a, CR, b, CR. |
| L05 | `"a\nb"` | LF line a then Unterminated b once. End stays stable. |
| L06 | `"\r"` and separately `"x\r"` | Unterminated CR and x followed by CR respectively. |
| L07 | `"a\nb\nc"` in one final chunk at offset 2 | Pending after each Ready is (4,3), (6,1), (7,0). Third line is Unterminated. |
| L08 | `"a\0b\n"` with scratch capacity 3 | Payload 61 00 62. No extra byte needed or written. |
| L09 | EF BB BF 61 C2 85 E2 80 A8 0A | Preserve BOM, a, U+0085 and U+2028 as nine payload bytes. Only LF delimits. |

## Limits and recovery

| ID | Input or action | Expected |
|---|---|---|
| L10 | Capacity 3, `"abc" / "\r" / "\n"` | No early overflow. Ready abc with CRLF. |
| L11 | Capacity 3, `"abc"` then End | Exactly one full Unterminated line. |
| L12 | Capacity 3, `"abcd\nok\n"` | TooLong 1 immediately after d with (4,4) pending. Next drains LF and emits ok as line 2. |
| L13 | Capacity 3, `"abc\r" / "x\nok\n"` | First chunk needs input. Held CR overflows on x. TooLong 1 leaves (1,4) in second chunk. Next yields ok as line 2. |
| L14 | Capacity 3, `"abc\r"` then End | EOF proves CR is excess. TooLong 1 then End. |
| L15 | Capacity 1, `"ab" / "cde" / "f"` then End | One TooLong 1 after b. No duplicate or partial final line during discard. |
| L16 | Capacity 1, `"ab\r\ncd\ne"` | TooLong 1, TooLong 2, Ready 3 with e and Unterminated. |
| L17 | Capacity 0, `"\n\r\nx\n\r"` | Two empty Ready lines, TooLong 3 for x, TooLong 4 for final CR, End. |
| L18 | Capacity 2, `"é\n🙂\nz\n"` | Ready é, TooLong 2 on third emoji byte, Ready z. No decoding of a discarded prefix. |
| L19 | Capacity 4, one million x bytes in 31-byte chunks then LF and `"yes\n"` | Report once at byte five. Linear drain with fixed storage, then Ready 2 with yes. |

## Streaming and ownership

| ID | Probe | Expected |
|---|---|---|
| L20 | Script `"a\r"`, WouldBlock, `"\nb\n"`, End | Preserve held CR while suspended. Produce a and b before probing End. Four upstream calls, no readiness wait between buffered lines. |
| L21 | Capacity 1, script `"ax"`, WouldBlock, `"y\nb"`, End | TooLong 1, suspend while discarding, then Ready 2 with b at EOF. No second overflow. |
| L22 | Script `"ok\npart"` followed separately by Failed, Closed, NoProgress and ProviderError | Emit ok first. Forward each terminal error to owner. Never return part as a line or manufacture End. |
| L23 | One short byte per read for `"a\nb\nlast"` | Three correct lines. Eight successful reads and one EOF probe. At most one upstream call per owner step. |
| L24 | Config `"name=café\r\nx=y\n"` through a three-byte read buffer and 12-byte scratch | First line has 10 bytes. CR and LF cross reads if split immediately after CR in a separate run. Save café, then decode only x=y. Retained value survives both reused arrays. |
| L25 | `"longer\nx\n"` in one read, then refill with poisoned stale tail | Second part is (0,1). Saved STRING longer survives. Old range alone confers no retention. |
| L26 | Split F0 9F 99 82 across four chunks then LF | Decode only after Ready. One scalar, four payload bytes, no transient UTF-8 errors. |
| L27 | 41 E2 82 0A FF 0A 7A 0A | Three Ready lines. Decode returns NeedMore at 1, Malformed at 0, then Ok with z. Preserve old STRING on both failures. |
| L28 | Two independent scanners with interleaved chunks, one discarding and one holding CR | No shared progress, numbers or scratch. Reset one without affecting the other. |

## State checks and release evidence

| ID | Probe | Expected |
|---|---|---|
| L29 | Negative start or count, empty beyond extent, maximum INTEGER count at nonzero start | InvalidRange with no changes even during pending CR. Correct the range and finish normally. |
| L30 | Begin a partial line, change scratch capacity, restore original storage | InvalidState before consumption, then normal completion. A different array of identical size is a caller violation. |
| L31 | Retract final while a suffix remains. After End offer fresh bytes without reset. | InvalidState in both cases. Correct the first call by restoring TRUE. Reset permits a new stream starting at 1. |
| L32 | Reset with partial payload, held CR, discard state and after End in separate runs | No old content, deferred delimiter or skipped line in the new stream. Owner clears pending separately. |
| L33 | Reduced counter maximum 2, input `"a\nb\nc\n"`, then repeat with only two lines | NumberOverflow before c with c and LF unread. Exact two-line input reaches clean End. |
| L34 | Exhaust every chunk partition of short sequences over x, CR and LF with capacities 0 through 3 | Same ordered events as the independent whole-input oracle below. No spin, duplicate delivery or read beyond the live range. |
| L35 | File and loopback adapters when available, replay L03, L12, L20 and L24 where applicable | Same lines and numbers under actual short reads. Adapter owns errors and close. Record platform and backend. |

### Independent oracle for L34

Split the complete byte fixture at LF. For every terminated segment remove exactly one trailing CR
if present. Keep a nonempty final tail unchanged. Compare each resulting byte length with the limit
and replace excess lines with one TooLong event each. Compare payload, ending and number independently
of the step on which each event arrived. Separately assert exact early error positions in L12–L14.
Exercise both final-input conventions and empty nonfinal chunks. Record the maximum enumerated length,
partitions, compiler revision and execution stage. A model check cannot establish native memory safety.

### Verification · 17 December 2026

Run `bosun lines` at the repository root (arguments as in the [README](../../README.md#running-the-tests)). The streaming model matched
the independent whole-input oracle in 223,952 runs. These cover lengths 0 through
6 over x, CR and LF, all nonempty chunk partitions, capacities 0 through 3,
both EOF conventions and empty nonfinal probes. The checker also exercises
early overflow positions, reduced numbering, a million-byte line and binary
and UTF-8 payloads. These are model results.

The Oberon client in tests/lines/src covers the partition matrix for fixed
capacities 1 through 3, retry and state validation, early recovery and a
three-byte IO.Memory reader. It retains café with Bytes.Copy and parses port
42 from the shorter next line. Native execution awaits multi-source support.
Zero-capacity execution, reduced native counter limits, managed STRING
retention and real file and network adapters remain separate checks.

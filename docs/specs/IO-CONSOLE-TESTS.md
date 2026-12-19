# IO.Console · acceptance cases

17 December 2026 · [API](IO-CONSOLE.md)

Use an independent importing client. In a scripted provider record stream,
range and bytes for every call. Run terminal scenarios in fresh processes.
Seed every count with -1. Assert byte sequences directly, including LF.

| ID | Probe | Required result |
|---|---|---|
| Q01 | Print empty text, PrintLine empty text, PrintLine on a value ending in LF | No call, one LF, then the original LF and one additional LF. |
| Q02 | Print a string containing café, NUL, CRLF, 🙂 and a decomposed accent | Exact UTF-8. No terminator, normalization or extra LF. |
| Q03 | Interleave Print, ErrorLine and PrintLine under separate redirections | Preserve each stream's own order. Never move diagnostics to stdout. |
| Q04 | Read three bytes at offset two into sentinel storage, with 1 then 2 then End | Only the offered prefix changes. A short read is not EOF. Stable End makes no further host call. |
| Q05 | Use negative or maximum INTEGER coordinates, valid empty suffix and invalid selector | InvalidRange or Failed as specified. Zero progress, no host access. Selector precedes range validation. |
| Q06 | Read into a range after End, then use valid zero and invalid ranges | End, Ok and InvalidRange respectively. No additional read. |
| Q07 | Write only the middle of a larger initialized buffer | Exact selected bytes. No stale prefix or suffix. Preserve source and range. |
| Q08 | Accept 5, WouldBlock, 1, 52 on the 58-byte first hexdump row | First call returns WouldBlock and 5. Resume with 53 bytes. Second call returns Ok and 53. Exactly three successful transfers. |
| Q09 | Short write then NoSpace, later resume on a recovered destination | Confirm the prefix once. No automatic retry on the stop. No duplicate bytes. |
| Q10 | Stop after a prefix inside 🙂 or immediately before the final LF | Text helper returns the first stop. No automatic replay or stray LF. Stderr remains usable. |
| Q11 | Positive request gets Ok with 0, negative or excessive progress, End on output, or a nonzero stop count | NoProgress for the first case. ProviderError for the rest. No retry. Preserve only earlier confirmed progress. |
| Q12 | Native read yields bytes and a pending terminal error | Return progress, then Failed on the next positive read, including after an intervening zero request. |
| Q13 | Feed IO.Lines from redirected stdin with CRLF and a four-byte scalar split across refills | Same decoded values and positions as memory. Final unterminated line delivered once. Do not finalize on WouldBlock. |
| Q14 | Redirect stdout to /dev/full, a closed pipe and a locally closed stream in separate Linux children | NoSpace, Failed and Closed. The client can still emit a diagnostic to stderr and return a chosen code. No signal termination. |
| Q15 | Write successful output with no LF, then wait for one input byte | Parent receives output before supplying input. No hidden buffer causes a deadlock. Use a bounded timeout. |
| Q16 | Stream the hexdump cases H01–H06 with plain and failing output | Exact golden bytes or only the accepted prefix. Nonzero result on failure. Never close borrowed streams. |

## Evidence

On Linux x86-64, 17 December 2026, compiler SHA-256
`4591a9eedbfb3eaf43d3ef84b6590df936d94372b4ebd8d209f70a5baa9b74b0`
ran `bosun console` (`native` entry).
The combined console and process client uses 36 fresh native processes.
The ordinary Host.Arg and Host.Write select a scenario and emit a completion
marker. The checked calls under test use only scripted Oberon providers.

Q01–Q13 exercise text, independent streams, selected byte ranges, latched
stops, bad provider results, application retry and line decoding. The
Q13 source splits a four-byte scalar and CRLF across one-byte reads and
pauses mid-scalar. Q14–Q15 check simulated full, failed and closed streams
and output before a read. Q16 exercises H01–H05 with scripted streams,
including a one-byte probe at the simulated 2^32 boundary. These tests
cannot establish OS redirection, broken-pipe handling or prompt timing.

The `provided` entry of the console suite (run by `bosun console`) holds the separate Linux child
tests of the actual platform. These include the unmodified greeting,
binary redirection, independent diagnostics, a full output device, a
broken pipe, closed stdout, prompt visibility and H06. The Linux replay passed.

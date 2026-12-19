# Text.Builder · acceptance cases

17 December 2026 · [Implementation](TEXT-BUILDER.md)

Run `bosun builder` at the repository root (arguments as in the [README](../../README.md#running-the-tests)). Without a compiler the check binds imports only.
The ordinary suite exercises B01–B25, the growth and ownership clients
and maximum limits. The instrumentation below was run separately.

Use an importing client with B := Text.Builder. Each row starts fresh unless stated otherwise.
For every ordinary call check Snapshot, Length, UTF8Length and Available against the expected
content, scalar count, UTF-8 byte count and limit minus byte count. Use independent byte fixtures.
For every FALSE compare the complete observable state and all previously saved snapshots with
their pre-call values. Exclude per-call snapshots from the performance runs.

## State and capacity

| ID | Probe | Expected |
|---|---|---|
| B01 | Fresh zero-initialized builder, then explicit Init with zero | Both are empty with zero room. Empty Append succeeds. AppendChar of 0X and AppendLine of empty text fail. |
| B02 | Init with 5, append "é", then Init with -1 and minimum INTEGER | Both attempts fail. Text remains "é", counts 1 and 2, room 3. |
| B03 | Init with 5, append "abc", Reset twice, then append "x" | Both resets leave five bytes free. Last result is just "x" with four free. |
| B04 | Reinitialize a full builder with a smaller limit of 1 | Empty with one free byte. Append "a" succeeds, another "a" fails, empty Append succeeds. |
| B05 | Init with maximum INTEGER, append "é" | No eager allocation proportional to the limit. Available equals maximum minus 2. |
| B06 | Limit 4, append "ab", attempt "xyz", then append "cd" | TRUE, FALSE, TRUE. Final "abcd". Rejection leaves room for the retry. |

## Text and formatting

| ID | Probe | Expected |
|---|---|---|
| B07 | Limit 8, append "Aé", append CHAR U+1F642, append "Z" | "Aé🙂Z", 4 scalars, 8 bytes, hex 41 C3 A9 F0 9F 99 82 5A. |
| B08 | AppendChar with U+007F, U+0080, U+07FF, U+0800, U+D7FF, U+E000, U+FFFF, U+10000 and U+10FFFF individually | Widths 1, 2, 2, 3, 3, 3, 3, 4, 4. Each succeeds at exact capacity and fails one byte short. |
| B09 | Limit 4, append "a", then attempt "🙂", then append "€" | Failed four-byte scalar leaves only "a". Final bytes 61 E2 82 AC. |
| B10 | Limit 3, append "a", CHAR 0X and "b" | Three scalars. Snapshot encodes to 61 00 62. |
| B11 | Append U+0065 then U+0301 then U+00E9 with limit 5 | Three scalars, bytes 65 CC 81 C3 A9. No normalization across calls. |
| B12 | AppendInt individually for 0, -1, 42, minimum and maximum signed 64-bit INTEGER | Exact texts "0", "-1", "42", "-9223372036854775808", "9223372036854775807". Check exact fit and one byte short for each. |
| B13 | AppendBool TRUE and FALSE individually | "true" requires 4, "false" requires 5. Check exact fit and one byte short for each. |
| B14 | Build the log example with 443 and TRUE at limits 19 and 18 | At 19 obtain "port=443 ready=true". At 18 the final call fails and "port=443 ready=" remains unpublished. |
| B15 | Limit 5, append "> ", AppendLine "abc", retry AppendLine "é" | First line fails despite the payload fitting. Retry yields 3E 20 C3 A9 0A. |
| B16 | Limit 4, AppendLine empty then AppendLine "x\n" then AppendLine empty | Two successes give 0A 78 0A 0A. Last call fails. No CR or platform variation. |
| B17 | Append a quote, backslash and LF using separate CHAR calls | Exact bytes 22 5C 0A. No JSON escaping. |

## Lifetime and application behavior

| ID | Probe | Expected |
|---|---|---|
| B18 | Save empty snapshot and two snapshots of "abc". Append "d", reset, append "x", reinitialize to zero | Saved texts remain empty, "abc" and "abc". Taking snapshots never changes remaining space. |
| B19 | At limit 6 snapshot "é", append that snapshot twice, then once more | Final attempt fails. Builder contains "ééé". Original snapshot still contains one é. |
| B20 | Copy a builder containing "ab" with limit 5. Append "c" to original and "é" to copy, then reset original | Before reset see "abc" and "abé". After reset copy still has "abé" and one free byte. Repeat across growth. |
| B21 | Pass a builder through two VAR helpers in separate modules. Return only a snapshot from the owner | Caller observes each append. Returned STRING survives owner scope exit and subsequent builder creation. |
| B22 | Decode 63 61 66 C3 A9 from scratch and append. Overwrite scratch, overwrite the decoded variable, append "!" | Snapshot is "café!". No dependency on reused input. |
| B23 | Two builders with different limits and interleaved calls. Reject an append on one | Other builder and its snapshots are unchanged. The failed builder can immediately accept a smaller input. |
| B24 | Try a mutable byte array as Append input and try direct access to private builder state from a client | Both fail type checking. Explicit Text.DecodeField followed by Append succeeds on valid data. |

## Implementation gates

| ID | Probe | Expected evidence |
|---|---|---|
| B25 | Compare mixed append sequences against an independent list of accepted fragments for limits 0 through 64 | Compare all four observations after each call. Include empty fragments, multibyte text, signed extrema, LF, resets, retries and saved snapshots. |
| B26 | Append "🙂" N times at limit 4N for N = 1,000, 10,000 and 100,000. Take one final snapshot | N scalars, 4N bytes. Instrument visits, allocations and copies. Show a linear bound on cumulative work including growth. Record peak live storage and snapshot work separately. |
| B27 | Exercise growth arithmetic with a small simulated maximum, then with boundaries near maximum INTEGER | A required size above the ceiling is rejected before allocation. Growth near the ceiling caps safely without overflowing. Test arithmetic independently of huge physical allocations. |
| B28 | Retain a snapshot and copy across growth, reset, Init with zero and owner scope exit. Drop the final holders | Runtime accounting shows no orphaned builder allocations, double release or stale access. Allow independently retained immutable storage. |
| B29 | Inject allocation failure on growth and snapshot creation after the runtime policy is settled | Verify the chosen failure signal. If control returns with failure, the builder and saved snapshots remain intact. Test a mandated trap in an isolated process. |

Record compiler and runtime revisions, target, allocation policy, measured work and strongest check
performed. Cross-check [Text](TEXT-TESTS.md) and [numeric vectors](CONVERSIONS-TESTS.md).

## Native evidence

17 December 2026, Linux x86-64, reference compiler SHA-256
`5a11ec403bffe0393c8cbf1fddd6aca9f971a29df40df2a446b9e9a01918f51d`,
linked runtime archive SHA-256
`02bb8990f77d5055987c41c27f7a3d1e9743883dfdf10864f6abdf3e3bbdb438`.

The public client passed. The negative clients rejected a BYTE array and
direct access to the text field. Matrix.ob compared 16 steps at every limit
0 through 64 with independent expected fragments and byte charges. Each
step checked both lengths, room, contents and the previous snapshot.

For B26 a temporary link-time observer counted runtime scalar reads, joins
and allocator calls during the append loop. It wrapped malloc, calloc,
realloc, free, rt_at and rt_concat. The input literal was evaluated on
each iteration. Peak is live usable allocator bytes including the test's
baseline, excluding allocator metadata and any transient internal realloc
storage. Requested bytes are cumulative, including full realloc requests.
The move bound sums the smaller of old usable size and new request on
reallocations that changed address. It is an upper bound on relocation
copies, separate from the one scalar contributed by each join.

| Appends | Scalar reads | Joins | Allocator requests incl. resize | Resizes | Requested bytes | Move bound in bytes | Peak live bytes |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | 1,000 | 999 | 3,007 | 8 | 104,120 | 24 | 4,432 |
| 10,000 | 10,000 | 9,999 | 30,011 | 12 | 1,091,000 | 24 | 65,872 |
| 100,000 | 100,000 | 99,999 | 300,014 | 15 | 10,648,504 | 466,944 | 528,696 |

Snapshot added zero allocator requests, reads and joins in each run.
The reference runtime extends a unique scalar vector geometrically.
The sum of prior capacities is bounded by a constant multiple of final
capacity, so relocation and append work stay linear with one final snapshot.
This does not describe repeated retained snapshots.

B27 used a disposable module part to set the byte counter near maximum
INTEGER without constructing a huge string. With zero through five bytes
remaining, an emoji needed four and its line needed five. Rejection left
room unchanged. No capacity doubling occurs in the library.

For B28 a warmed run of Owner.Grow kept a snapshot and a copied builder
across 1,024 appends to each, reset, reinitialization and scope exit.
After the final holders were dropped, observed live bytes returned to
the 120-byte baseline. This checks the measured path, not every allocator.

For B29 an isolated process injected failure into the next realloc during
growth. The runtime aborted with SIGABRT on a 160-byte request. Snapshot
did not allocate, so there was no snapshot allocation to fail. The portable
managed allocation policy remains open. The observed abort is not a
recoverable capacity rejection.
